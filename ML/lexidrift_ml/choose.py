"""Compares every checkpoint of a recipe on the practice part of the fair test, to see when to stop training."""

import numpy as np

from .download import base
from .fair import CAUTION, PRACTICE, TRUST, Answers, Groups, asked, careful, close, fast, fixed, simple, test, together
from .model import load
from .places import CHECKPOINTS
from .train import taught


def best(cases, g, ways: dict, budget: int):
    """The trust and the gates that fix the most. The same choice as in `fair.compare`."""
    found = None
    for trust, given in ways.items():
        a = Answers.of(cases, given)
        gates = careful(a, g, budget)
        marks = fixed(a, g, gates)
        gain = int(marks[g.mistake & ~g.made].sum())
        if found is None or gain > found[0]:
            found = (gain, trust, marks)
    return found[1:]


def choose(recipe: dict) -> list[dict]:
    files = sorted((CHECKPOINTS / recipe["name"]).glob("step-*.safetensors"), key=lambda p: int(p.stem.split("-")[1]))
    if not files:
        raise SystemExit("There is no trained model yet. First run: train")
    cases, words, rows = None, None, []
    for file in files:
        model = fast(load(recipe, base(recipe), file))
        if cases is None:
            words = model.words
            cases = test(PRACTICE, words)
            for c in cases:
                c.choices = words.candidates(c.typed, model.most)
            g, new = Groups.of(cases), np.array([not taught(c.document) for c in cases])
            limit = int(CAUTION * (~g.mistake).sum())
            common, marks = best(cases, g, {t: simple(cases, words, t) for t in TRUST}, limit)
            limit, fixer = int((marks[~g.mistake] != 0).sum()), close(cases, words, common)
            rows.append(row("simple fixer", marks, g, new))
        alone = asked(model, cases)
        _, marks = best(cases, g, {t: together(fixer, alone, t) for t in TRUST}, limit)
        rows.append(row(file.stem, marks, g, new))
        print(show(rows[-1]), flush=True)
    return rows


def row(name: str, marks, g: Groups, new) -> dict:
    real = g.mistake & ~g.made
    count = lambda group, mark: int((marks[group] == mark).sum())  # noqa: E731
    return {"name": name, "of": int(real.sum()), "fixed": count(real, 1), "wrong": count(real, -1), "real words": count(real & g.real_word, 1),
            "new of": int((real & new).sum()), "new fixed": count(real & new, 1), "new wrong": count(real & new, -1),
            "kept out of": int(g.made.sum()), "kept out": count(g.made, 1), "spoiled": int((marks[~g.mistake] != 0).sum())}  # fmt: skip


def show(r: dict) -> str:
    return (f"{r['name']}: fixed {r['fixed']} of {r['of']}, wrong word {r['wrong']}, real words fixed {r['real words']}; texts that gave no slips: "
            f"fixed {r['new fixed']} of {r['new of']}, wrong {r['new wrong']}; kept-out words {r['kept out']} of {r['kept out of']}; "
            f"right words changed {r['spoiled']}")  # fmt: skip
