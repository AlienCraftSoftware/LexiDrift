"""Refines the deployed model with one person's corrections, and keeps the result only when it is better."""

import random
import shutil
from collections import Counter
from pathlib import Path

import torch

from lexidrift_ml.data import Example, Maker, sentences
from lexidrift_ml.deploy import opened, write
from lexidrift_ml.evaluate import Gate, Score, Swaps, decide, score, set_gate
from lexidrift_ml.places import RELEASED, in_repo, recipe
from lexidrift_ml.train import checking, device
from lexidrift_ml.ways import WAYS

from . import feedback

CURRENT = "current.txt"


def split(found: list[Example]) -> tuple[list[Example], list[Example]]:
    """Every fourth correction is kept apart, to test on."""
    mixed = sorted(found, key=lambda e: (e.before, e.typed, e.right))
    random.Random(3).shuffle(mixed)
    return [e for i, e in enumerate(mixed) if i % 4], mixed[::4]


def swaps(found: list[Example]) -> Swaps:
    """What this person typed for what, at least twice. Once may be chance."""
    times = Counter((e.typed, e.right) for e in found if e.typed != e.right)
    return frozenset(pair for pair, n in times.items() if n > 1)


def measure(model, gate: Gate, held: list[Example], check: list[Example], own: Swaps) -> tuple[Score, Score]:
    return score(model, decide(model, held, gate), gate, own), score(model, decide(model, check, gate), gate)


def better(old: tuple[Score, Score], new: tuple[Score, Score]) -> bool:
    """On corrections it has not seen, and without getting worse at ordinary text."""
    (old_own, old_all), (new_own, new_all) = old, new
    gained = new_own.fixed - new_own.spoiled > old_own.fixed - old_own.spoiled
    spoils = new_own.spoiled > old_own.spoiled or new_all.spoiled > old_all.spoiled
    return gained and not spoils and new_all.fixed >= 0.97 * old_all.fixed


def refine(data: Path) -> bool:
    """Always starts from the model that came with the app and uses all corrections, so errors cannot pile up."""
    if in_repo(data) and not data.resolve().is_relative_to(RELEASED.parents[2] / "data"):
        raise SystemExit("A model refined on somebody's typing may not be put in the repo.")
    model, gate, about = opened(RELEASED)
    made = recipe(about["recipe"])
    options = made["refine"]
    model.to(device())
    found = feedback.read(data, model.words, model.most, made["lang"])
    if len(found) < options["fewest"]:
        print(f"Not yet: {len(found)} corrections, and it needs {options['fewest']}.")
        return False
    own, held = split(found)
    check = checking(made)
    old = measure(model, gate, held, check, swaps(own))

    rng = random.Random(made["train"]["seed"])
    torch.manual_seed(made["train"]["seed"])
    maker = Maker(sentences(made["lang"])[0], model.words, made["data"], model.most, rng)
    learner = torch.optim.AdamW(model.parameters(), lr=options["rate"], weight_decay=0.0)
    way, size = WAYS[options["way"]], made["train"]["batch"]
    general = int(size * options["general"])
    for _ in range(options["steps"]):
        model.train()
        batch = [maker.one() for _ in range(general)] + rng.choices(own, k=size - general)
        loss = way(model.score(batch), batch)
        learner.zero_grad()
        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        learner.step()

    new_gate = set_gate(model, check, made["gate"], made["lang"])
    new = measure(model, new_gate, held, check, swaps(own))
    for name, (a, b) in {"before": old, "after": new}.items():
        print(f"{name:>6}: own corrections: {a}\n        ordinary text:   {b}")
    if not better(old, new):
        print("Not kept: it is not better on corrections it has not seen, or worse at ordinary text.")
        return False
    store = data / "model"
    number = 1 + max((int(p.name) for p in store.glob("[0-9]*") if p.name.isdigit()), default=0)
    write(model, new_gate, {"recipe": made, "own": {"corrections": len(found), **new[0].dict()}},
          store / str(number), RELEASED)  # fmt: skip
    (store / CURRENT).write_text(str(number), "utf-8")
    print(f"Kept as {store / str(number)}")
    return True


def current(data: Path) -> Path:
    """The refined model in use, or the one that came with the app."""
    path = data / "model" / CURRENT
    number = path.read_text("utf-8").strip() if path.is_file() else ""
    return data / "model" / number if number else RELEASED


def back(data: Path) -> None:
    """Uses the refined model before this one again, or the one that came with the app."""
    now = current(data)
    if now == RELEASED:
        raise SystemExit("Nothing to go back to: this is the model that came with the app.")
    older = [int(p.name) for p in (data / "model").glob("[0-9]*") if p.name.isdigit() and int(p.name) < int(now.name)]
    (data / "model" / CURRENT).write_text(str(max(older)) if older else "", "utf-8")
    print(f"Now in use: {current(data)}")


def forget(data: Path) -> None:
    shutil.rmtree(data / "model", ignore_errors=True)
    print("The refined models are deleted.")
