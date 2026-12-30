"""The fair test: does the model add something to a simple fixer, on mistakes of real people?

The English Web Treebank marks typos and the right word. Whole documents go to the practice part or to the locked part.
Only the practice part may be looked at while the model is being changed."""

import bz2
import hashlib
import json
import math
import random
import re
import subprocess
from collections import Counter, defaultdict
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path

import numpy as np
import torch

from .data import Example, sentences
from .places import ROOT, TEXTS, TEXTS_KEPT, sha256
from .texts import text
from .words import Words, distance

PRACTICE, LOCKED = "practice", "locked"
CAUTION = 1 / 1000  # at most this share of right words may be changed. The others also not more than the simple fixer
GOAL, PROMISING = 15, 8  # more fixed than the simple fixer, of 100 mistakes
LOCK, RUNS = TEXTS / "fair-lock.json", TEXTS / "fair-runs.jsonl.txt"


def share(name: str) -> float:
    """A number from 0 to 1 that is always the same for this name."""
    return int(hashlib.sha256(name.encode()).hexdigest()[:8], 16) / 16**8


@dataclass
class Case(Example):
    document: str = ""
    kind: str = "real"  # typed by a real person, or "made": a real slip put into another word
    known: bool = False  # a real word, to the model or to the word list of the computer


def part(document: str) -> str:
    return PRACTICE if share(document) < 1 / 3 else LOCKED


def known(typed: set[str], words: Words) -> set[str]:
    """The real words among these. The app asks the word list of the computer, so the test does too. The answers are kept."""
    kept = TEXTS_KEPT / "known-en.json"
    answers = json.loads(kept.read_text("utf-8")) if kept.exists() else {}
    if ask := sorted(typed - answers.keys()):
        run = ["cargo", "run", "-q", "-p", "lexidrift-words", "--example", "known", "en"]
        told = subprocess.run(run, input="\n".join(ask), cwd=ROOT, capture_output=True, check=True, encoding="utf-8")
        yes = set(told.stdout.split())
        answers |= {w: w in yes for w in ask}
        kept.write_text(json.dumps(answers, sort_keys=True, indent=0), "utf-8", newline="\n")
    return {w for w in typed if answers[w] or w in words.rank}


def plain(word: str) -> bool:
    """Small letters only. The app leaves words with a capital alone: they may be names."""
    return word.isascii() and word.isalpha() and word.islower()


def pieces(lines: list[str]):
    """What stands between two spaces: the text, the typed word in it, and the right one. Those are None when it is no plain word."""
    rows = [line.split("\t") for line in lines if line and line[0] != "#"]
    split_words = {r[6] for r in rows if r[7] == "goeswith"} | {r[0] for r in rows if r[7] == "goeswith"}
    inside, whole, words = 0, "", []
    for r in rows:
        if "." in r[0]:
            continue
        if "-" in r[0]:
            inside = int(r[0].split("-")[1])
        elif int(r[0]) <= inside:
            continue
        whole += r[1]
        if any(c.isalnum() for c in r[1]):
            fixed = re.search(r"CorrectForm=([^|]+)", r[9])
            typo = "Typo=Yes" in r[5] or fixed
            right = fixed[1] if fixed else None if typo else r[1]
            words.append((r[1], right if r[0] not in split_words and "-" not in r[0] else None))
        if "SpaceAfter=No" not in r[9]:
            yield whole, *(words[0] if len(words) == 1 else (None, None))
            whole, words = "", []
    if whole:
        yield whole, *(words[0] if len(words) == 1 else (None, None))


def treebank() -> list[Case]:
    """Every plain word in the treebank, as the keyboard sees it: only what stands before it in the sentence."""
    found, document = [], ""
    for file in sorted(text("ewt").glob("*.conllu")):
        for block in file.read_text("utf-8").split("\n\n"):
            lines = block.split("\n")
            document = next((line.split("= ")[1] for line in lines if line.startswith("# newdoc id")), document)
            before = []
            for whole, typed, right in pieces(lines):
                if typed and right and plain(typed) and plain(right):
                    found.append(Case(" ".join(before), typed, right, document=document))
                before.append(whole)
    return found


def kept_out(words: Words) -> set[str]:
    """Words that may be in no training sentence, to see whether the model can fix words it was not trained on."""
    return {w for w in words.order[300:12000] if len(w) > 3 and share(f"kept out {w}") < 0.2}


def edit(typed: str, right: str) -> tuple[str, str, str] | None:
    """The one place where the two differ: the letter before it, what was meant, what was typed."""
    a = next((i for i, (t, r) in enumerate(zip(typed, right, strict=False)) if t != r), min(len(typed), len(right)))
    b = 0
    while b < min(len(typed), len(right)) - a and typed[-1 - b] == right[-1 - b]:
        b += 1
    meant, got = right[a : len(right) - b], typed[a : len(typed) - b]
    return (right[a - 1], meant, got) if a and max(len(meant), len(got)) <= 2 else None


def made(cases: list[Case], slips: list[tuple[str, str, str]], out: set[str], seed: str) -> list[Case]:
    """Kept-out words of these documents, each with a slip that real people made after the same letter."""
    rng, found, seen = random.Random(seed), [], set()
    for c in cases:
        if c.typed != c.right or c.right not in out or c.right in seen:
            continue
        fits = [(i, m, t) for b, m, t in slips for i in range(1, len(c.right) + 1) if c.right[i - 1] == b and c.right.startswith(m, i)]
        if fits:
            i, meant, got = rng.choice(fits)
            typed = c.right[:i] + got + c.right[i + len(meant) :]
            if typed != c.right:
                seen.add(c.right)
                found.append(Case(c.before, typed, c.right, document=c.document, kind="made"))
    return found


def test(which: str, words: Words) -> list[Case]:
    cases = treebank()
    slips = [e for c in cases if c.typed != c.right and part(c.document) == PRACTICE and (e := edit(c.typed, c.right))]
    own = [c for c in cases if part(c.document) == which]
    found = own + made(own, slips, kept_out(words), which)
    real = known({c.typed for c in found}, words)
    for c in found:
        c.known = c.typed in real
    return [c for c in found if c.kind == "real" or not c.known]


def fingerprint(cases: list[Case]) -> str:
    return hashlib.sha256("\n".join("\t".join((c.before, c.typed, c.right, c.kind, str(c.known))) for c in cases).encode()).hexdigest()


# Training text


def bare_text(sentence: str) -> str:
    return " ".join(re.findall(r"[a-z']+", sentence.lower()))


def training(words: Words) -> list[str]:
    """Tatoeba without the kept-out words, and without any sentence that sets a gate or is in a test."""
    tests = {bare_text(s) for part in sentences("en")[1:] for s in part}
    for file in text("ewt").glob("*.conllu"):
        tests |= {bare_text(line[9:]) for line in file.read_text("utf-8").split("\n") if line.startswith("# text = ")}
    out, found = kept_out(words), {}
    with bz2.open(text("tatoeba") / "eng_sentences.tsv.bz2", "rt", encoding="utf-8") as file:
        for line in file:
            sentence = line.rstrip("\n").split("\t")[2]
            small = bare_text(sentence)
            if 4 <= small.count(" ") + 1 <= 25 and small not in tests and small not in found and out.isdisjoint(small.split(" ")):
                found[small] = sentence
    return list(found.values())


# The ways to compare. Each gives every choice a number: how much better it is than leaving the word alone.


def simple(cases: list[Case], words: Words, trust: float) -> list[np.ndarray]:
    """B: the closest word, and the more common the better. It never changes a real word."""
    return [np.full(len(g), -1e9) if c.known else g for c, g in zip(cases, close(cases, words, trust), strict=True)]


def close(cases: list[Case], words: Words, trust: float) -> list[np.ndarray]:
    """How close each choice is to what was typed, and how common it is. `trust`: how much the second counts."""
    # A little always counts, so that no two words are equally good.
    return [
        np.array([-distance(c.typed, w) - (trust + 1e-4) * math.log(words.rank[w] + 1) for w in c.choices[1:]]) for c in cases
    ]


class Neighbours:
    """C: counts of which word follows which. The sentence, without a model."""

    def __init__(self, texts: list[str], words: Words):
        self.one, self.two = Counter(), defaultdict(Counter)
        for sentence in texts:
            before = ""
            for word in bare_text(sentence).split(" "):
                self.one[word] += 1
                self.two[before][word] += 1
                before = word
        self.all, self.after = self.one.total(), {w: c.total() for w, c in self.two.items()}
        # How common a word is, from its place in the list. The simple fixer knows that too, also for the kept-out words.
        weight = sum(1 / (i + 20) for i in range(len(words.order)))
        self.place = {w: 1 / (i + 20) / weight for w, i in words.rank.items()}

    def fits(self, before: str, word: str) -> float:
        alone = 0.5 * self.one[word] / self.all + 0.5 * self.place.get(word, 1e-8)
        seen = self.after.get(before, 0)
        return math.log((self.two[before][word] if seen else 0) + 50 * alone) - math.log(seen + 50)

    def __call__(self, cases: list[Case]) -> list[np.ndarray]:
        given = []
        for c in cases:
            last = bare_text(c.before).split(" ")[-1] if re.search(r"[A-Za-z']$", c.before) else ""
            alone = self.fits(last, c.typed)
            given.append(np.array([self.fits(last, w) - alone for w in c.choices[1:]]))
        return given


def fast(model):
    return model.cuda() if torch.cuda.is_available() else model


@torch.no_grad()
def asked(model, cases: list[Case]) -> list[np.ndarray]:
    """The model alone."""
    model.eval()
    order, given = sorted(range(len(cases)), key=lambda i: len(cases[i].before)), [None] * len(cases)
    for start in range(0, len(order), 512):
        some = order[start : start + 512]
        for i, scores in zip(some, model.score([cases[i] for i in some]).float().cpu().numpy(), strict=True):
            given[i] = scores[1 : len(cases[i].choices)] - scores[0]
    return given


def together(fixer: list[np.ndarray], more: list[np.ndarray], trust: float) -> list[np.ndarray]:
    """The simple fixer, and something that knows the sentence. With no trust it is only the fixer."""
    return [f + trust * m for f, m in zip(fixer, more, strict=True)]


# Counting


@dataclass
class Answers:
    """What one way would do with each case: the number of its best word, and whether that word is right."""

    better: np.ndarray
    right: np.ndarray

    @staticmethod
    def of(cases: list[Case], given: list[np.ndarray]) -> "Answers":
        best = [int(g.argmax()) if len(g) else -1 for g in given]
        return Answers(
            np.array([g[b] if b >= 0 else -1e9 for g, b in zip(given, best, strict=True)]),
            np.array([b >= 0 and c.choices[1 + b] == c.right for c, b in zip(cases, best, strict=True)]),
        )


@dataclass
class Groups:
    real_word: np.ndarray  # what was typed is a real word
    mistake: np.ndarray
    made: np.ndarray

    @staticmethod
    def of(cases: list[Case]) -> "Groups":
        return Groups(*(np.array(x) for x in zip(
            *[(c.known, c.typed != c.right, c.kind == "made") for c in cases], strict=True)))  # fmt: skip


def careful(a: Answers, g: Groups, budget: int) -> tuple[float, float]:
    """The two gates, for words that are not in the list and for real words. They fix the most without spoiling more
    right words than `budget`."""
    use = ~g.made
    paths = []
    for group in (~g.real_word & use, g.real_word & use):
        at = np.flatnonzero(group & (a.better > -1e8))
        at = at[np.argsort(-a.better[at], kind="stable")]
        spoiled = np.cumsum(~g.mistake[at])
        gain = np.cumsum(np.where(g.mistake[at], np.where(a.right[at], 1, -1), 0))
        # A gate lets all words with the same number through, or none of them.
        ends = np.append(a.better[at][1:] < a.better[at][:-1] - 2e-6, True)[: len(at)]
        gain = np.where(ends, gain, -1)
        path = []  # for each number of spoiled words: the best gain, and the gate for it
        for most in range(budget + 1):
            n = int(np.searchsorted(spoiled, most, side="right"))
            k = int(gain[:n].argmax()) if n else -1
            path.append((int(gain[k]), a.better[at[k]] - 1e-6) if n and gain[k] > 0 else (0, float("inf")))
        paths.append(path)
    first = max(range(budget + 1), key=lambda i: paths[0][i][0] + paths[1][budget - i][0])
    return float(paths[0][first][1]), float(paths[1][budget - first][1])


def fixed(a: Answers, g: Groups, gates: tuple[float, float]) -> np.ndarray:
    """1 for fixed, -1 for changed into something wrong, 0 for left alone."""
    changed = a.better > np.where(g.real_word, gates[1], gates[0])
    return np.where(changed, np.where(a.right & g.mistake, 1, -1), 0)


def between(more: np.ndarray, documents: np.ndarray) -> tuple[float, float]:
    """The 95% range of a difference, in 100 mistakes. Whole documents are drawn, because one writer repeats mistakes."""
    names, at = np.unique(documents, return_inverse=True)
    total, count = np.bincount(at, more, len(names)), np.bincount(at, minlength=len(names))
    draw = np.random.default_rng(1).integers(0, len(names), (4000, len(names)))
    low, high = np.percentile(100 * total[draw].sum(1) / count[draw].sum(1), [2.5, 97.5])
    return round(float(low), 1), round(float(high), 1)


TRUST = (0.0, 0.03, 0.06, 0.1, 0.15, 0.2, 0.3, 0.5, 0.8, 1.2, 2.0, 3.0, 5.0)


def compare(model, which: str = PRACTICE) -> dict:
    """All ways on one part. How much to trust each half, and the gates, always come from the practice part."""
    words = model.words
    parts = {name: test(name, words) for name in dict.fromkeys((PRACTICE, which))}
    neighbours = Neighbours(training(words), words)
    made_ways, common = {}, 0.0
    for name, cases in parts.items():
        for c in cases:
            c.choices = words.candidates(c.typed, model.most)
        alone, counts = asked(model, cases), neighbours(cases)
        made_ways[name] = {
            "simple fixer": lambda t, cases=cases: simple(cases, words, t),
            "with neighbour counts": lambda t, cases=cases, counts=counts: together(close(cases, words, common), counts, t),
            "with the model": lambda t, cases=cases, alone=alone: together(close(cases, words, common), alone, t),
            "the model alone": lambda _, alone=alone: alone,
        }
    cases, practice = parts[which], parts[PRACTICE]
    g, learn = Groups.of(cases), Groups.of(practice)
    results, marks, budget = {}, {}, int(CAUTION * (~learn.mistake).sum())
    for way in made_ways[which]:
        best = None
        for trust in (0.0,) if way == "the model alone" else TRUST:
            a = Answers.of(practice, made_ways[PRACTICE][way](trust))
            gates = careful(a, learn, budget)
            gain = int(fixed(a, learn, gates)[learn.mistake & ~learn.made].sum())
            if best is None or gain > best[0]:
                best = (gain, trust, gates)
        _, trust, gates = best
        if way == "simple fixer":  # the others build on it, and may not spoil more than it does
            common = trust
            budget = int((fixed(Answers.of(practice, made_ways[PRACTICE][way](trust)), learn, gates)[~learn.mistake] != 0).sum())
        marks[way] = fixed(Answers.of(cases, made_ways[which][way](trust)), g, gates)
        results[way] = {"trust": trust, "gates": [round(x, 4) if math.isfinite(x) else None for x in gates]}
    documents = np.array([c.document for c in cases])
    groups = {
        "real mistakes": g.mistake & ~g.made,
        "of these, not a word": g.mistake & ~g.made & ~g.real_word,
        "of these, another real word": g.mistake & ~g.made & g.real_word,
        "words kept out of training": g.made,
    }
    for way, mark in marks.items():
        for name, group in groups.items():
            done = {"of": int(group.sum()), "fixed": int((mark[group] == 1).sum()), "wrong": int((mark[group] == -1).sum())}
            if way != "simple fixer":
                more = (mark[group] == 1).astype(int) - (marks["simple fixer"][group] == 1)
                done |= {"more in 100": round(100 * float(more.mean()), 1), "range": between(more, documents[group])}
            results[way][name] = done
        results[way]["right words"] = {"of": int((~g.mistake).sum()), "changed": int((mark[~g.mistake] != 0).sum())}
    return {"part": which, "test": fingerprint(cases), "documents": len(set(documents)), "ways": results}


def show(result: dict) -> str:
    lines = [f"{result['part']} part, {result['documents']} documents"]
    for way, found in result["ways"].items():
        lines.append(f"\n{way}")
        for name, x in found.items():
            if isinstance(x, dict) and "fixed" in x:
                more = f", {x['more in 100']:+} in 100 (95%: {x['range'][0]} to {x['range'][1]})" if "range" in x else ""
                lines.append(f"  {name}: fixed {x['fixed']} of {x['of']}, wrong word {x['wrong']}{more}")
        lines.append(f"  right words changed: {found['right words']['changed']} of {found['right words']['of']}")
    return "\n".join(lines)


# The lock


def rules() -> dict:
    """What decides the result. None of it may change after locking."""
    here = Path(__file__).parent
    return {name: sha256(here / name) for name in ("fair.py", "words.py")} | {"sources.toml": sha256(TEXTS / "sources.toml")}


def lock(words: Words) -> dict:
    if LOCK.exists():
        raise SystemExit(f"Already locked, see {LOCK}.")
    made_lock = {"locked": datetime.now().isoformat(timespec="minutes"), "test": fingerprint(test(LOCKED, words)), "rules": rules()}
    LOCK.write_text(json.dumps(made_lock, indent=1) + "\n", "utf-8", newline="\n")
    return made_lock


def final(model, model_hash: str) -> dict:
    """The locked part. Every run is written down, so a second try can be seen."""
    if not LOCK.exists():
        raise SystemExit("Lock the test first: python ML/lexi.py fair --lock")
    locked = json.loads(LOCK.read_text("utf-8"))
    if locked["rules"] != rules() or locked["test"] != fingerprint(test(LOCKED, model.words)):
        raise SystemExit("The test or its rules changed after locking. This would not be the locked test.")
    with open(RUNS, "a", encoding="utf-8", newline="\n") as file:
        file.write(json.dumps({"started": datetime.now().isoformat(timespec="seconds"), "model": model_hash}) + "\n")
        file.flush()
        result = compare(model, LOCKED)
        file.write(json.dumps(result) + "\n")
    return result
