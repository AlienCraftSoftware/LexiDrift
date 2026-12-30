"""The second locked test: does the app do less harm when the simple fixer and the model decide together?

Today the simple fixer goes first and nobody checks it. "Together" adds half of the model's score to the score of the fixer.
Both only change words that no word list knows. All settings come from the practice part of the first test (`fair.py`).

What passes, written down before anything was scored:
  Harm is a right word that is changed, or a typo that becomes another wrong word. It must be at least a third less, and the
  95% range of the difference, drawing whole documents, must be below zero.
Not a claim: that it fixes as many typos. These texts have only 33 misspelled words, too few to tell. The number is shown."""

import json
import math
from datetime import datetime

import numpy as np

from .fair import Case, asked, bare_text, close, fingerprint, known, pieces, plain, training
from .places import TEXTS, sha256
from .texts import text

SOURCES = TEXTS / "proof-sources.toml"
LOCK, RUNS = TEXTS / "proof-lock.json", TEXTS / "proof-runs.jsonl.txt"
TRUST = 0.2  # how much it counts that a word is common. As in the app
RULE = -2.883  # the gate of the simple fixer. As in the app
HALF, TOGETHER = 0.5, -1.411  # how much the model counts, and the gate for both together
LESS = 1 / 3


def cases(words) -> list[Case]:
    """Every plain word of GUM, without the sentences that the model may have learned from."""
    learned, found, document = {bare_text(s) for s in training(words)}, [], ""
    for file in sorted(text("gum", SOURCES).glob("*.conllu")):
        for block in file.read_text("utf-8").split("\n\n"):
            lines, before = block.split("\n"), []
            document = next((line.split("= ")[1] for line in lines if line.startswith("# newdoc id")), document)
            sentence = next((line[9:] for line in lines if line.startswith("# text = ")), "")
            if bare_text(sentence) in learned:
                continue
            for whole, typed, right in pieces(lines):
                if typed and right and plain(typed) and plain(right):
                    found.append(Case(" ".join(before), typed, right, document=document))
                before.append(whole)
    real = known({c.typed for c in found}, words)
    for c in found:
        c.known = c.typed in real
    return found


def changed(given: list[np.ndarray], some: list[Case], gate: float) -> np.ndarray:
    """1 for a typo that is fixed, -1 for harm, 0 for a word that stays."""
    marks = np.zeros(len(some), int)
    for i, (c, g) in enumerate(zip(some, given, strict=True)):
        if len(g) and g.max() > gate:
            marks[i] = 1 if c.typed != c.right and c.choices[1 + int(g.argmax())] == c.right else -1
    return marks


def compare(model, found: list[Case]) -> dict:
    some = [c for c in found if not c.known]
    for c in some:
        c.choices = model.words.candidates(c.typed, model.most)
    fixer = close(some, model.words, TRUST)
    both = [f + HALF * m for f, m in zip(fixer, asked(model, some), strict=True)]
    marks = {"rule first": changed(fixer, some, RULE), "together": changed(both, some, TOGETHER)}
    typo = np.array([c.typed != c.right for c in some])
    ways = {way: {"misspelled": int(typo.sum()), "fixed": int((m == 1).sum()), "to a wrong word": int((m[typo] == -1).sum()),
                  "right words": sum(c.typed == c.right for c in found), "right words changed": int((m[~typo] == -1).sum())}
            for way, m in marks.items()}  # fmt: skip
    names = sorted({c.document for c in found})
    at = {name: i for i, name in enumerate(names)}
    more = (marks["together"] == -1).astype(float) - (marks["rule first"] == -1)
    each = np.bincount([at[c.document] for c in some], more, len(names))
    draws = each[np.random.default_rng(1).integers(0, len(names), (10000, len(names)))].sum(1)
    low, high = np.percentile(draws, [2.5, 97.5])
    before, after = (int((marks[way] == -1).sum()) for way in ("rule first", "together"))
    return {"documents": len(names), "ways": ways, "harm": [before, after], "difference": after - before,
            "range": [round(float(low), 1), round(float(high), 1)],
            "passed": bool(before and after <= before * (1 - LESS) + 1e-9 and math.ceil(high * 10) < 0)}  # fmt: skip


def rules(model_hash: str) -> dict:
    here = TEXTS.parent / "lexidrift_ml"
    return {n: sha256(here / n) for n in ("proof.py", "fair.py", "words.py")} | {SOURCES.name: sha256(SOURCES), "model": model_hash}


def lock(words, model_hash: str) -> dict:
    if LOCK.exists():
        raise SystemExit(f"Already locked, see {LOCK}.")
    made = {"locked": datetime.now().isoformat(timespec="minutes"), "test": fingerprint(cases(words)), "rules": rules(model_hash)}
    LOCK.write_text(json.dumps(made, indent=1) + "\n", "utf-8", newline="\n")
    return made


def final(model, model_hash: str) -> dict:
    """Meant for one time. Every run is written down before its result is known."""
    if not LOCK.exists():
        raise SystemExit("Lock the test first: python ML/lexi.py proof --lock")
    locked, found = json.loads(LOCK.read_text("utf-8")), cases(model.words)
    if locked["rules"] != rules(model_hash) or locked["test"] != fingerprint(found):
        raise SystemExit("The test, its rules or the model changed after locking. This would not be the locked test.")
    with open(RUNS, "a", encoding="utf-8", newline="\n") as file:
        file.write(json.dumps({"started": datetime.now().isoformat(timespec="seconds"), "model": model_hash}) + "\n")
        file.flush()
        result = compare(model, found)
        file.write(json.dumps(result) + "\n")
    return result
