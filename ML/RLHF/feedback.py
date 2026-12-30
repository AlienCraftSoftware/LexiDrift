"""Reads the corrections of a person, and makes up some to try things with."""

import json
from pathlib import Path

from lexidrift_ml.data import Example, examples, rows, sentences
from lexidrift_ml.evaluate import Gate, decide

FILE = "feedback.jsonl"


def read(data: Path, words, most: int, lang: str) -> list[Example]:
    """`feedback.jsonl` has what happened, `noticed.json` the pairs the keyboard already saves, without a sentence."""
    found: dict[tuple, Example] = {}

    def add(before: str, typed: str, right: str, refused: str | None) -> None:
        plain = [w.lower() for w in (typed, right, refused or "a")]
        if not all(w.isascii() and w.isalpha() for w in plain):
            return
        typed, right = plain[:2]
        refused = plain[2] if refused and plain[2] != right else None
        choices = list(words.candidates(typed, most))
        for needed in filter(None, (right, refused)):
            if needed not in choices:
                choices[most - 1 :] = []
                choices.append(needed) if len(choices) < 2 else choices.insert(1, needed)
        found[(before, typed, right, refused)] = Example(before, typed, right, refused=refused, choices=tuple(choices))

    if (data / "noticed.json").is_file():
        for pair in json.loads((data / "noticed.json").read_text("utf-8"))["words"]:
            if pair["lang"] == lang:
                add("", pair["typed"], pair["word"], None)
    if (data / FILE).is_file():
        for line in (data / FILE).read_text("utf-8").splitlines():
            e = json.loads(line)
            if e["lang"] == lang:
                add(e.get("before", ""), e["typed"], e["right"], e.get("refused"))
    return list(found.values())


def make_up(model, gate: Gate, lang: str, person: str, data: Path) -> int:
    """A made-up person from data/synthetic uses the model, and corrects everything it gets wrong."""
    # Without the check sentences: they show whether it still does well on text nobody corrected.
    check = sentences(lang)[1]
    theirs = [r for r in rows(lang) if r["person"] == person and r["part"] == "learn" and r["meant"] not in check]
    typed = examples(theirs, after=0)
    lines = []
    for e, word, better in decide(model, typed, gate):
        after = word if gate.lets(e, word, better, model.words) else e.typed
        if after != e.right:
            refused = after if after != e.typed else None
            lines.append({"lang": lang, "before": e.before, "typed": e.typed, "right": e.right, "refused": refused})
    data.mkdir(parents=True, exist_ok=True)
    (data / FILE).write_text("".join(json.dumps(x) + "\n" for x in lines), "utf-8")
    return len(lines)
