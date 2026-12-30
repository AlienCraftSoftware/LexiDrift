"""Measures how fast training and asking are. Trains a throwaway copy: no file is written."""

import random
import time

import torch

from .data import Maker, examples, rows, sentences
from .deploy import milliseconds, opened
from .download import base
from .model import new
from .places import RELEASED
from .ways import WAYS

STEPS = {"cuda": 300, "cpu": 20}
WARM = {"cuda": 300, "cpu": 5}  # words that were cut into pieces before are remembered


def steps_a_second(recipe: dict, device: str) -> tuple[float, float]:
    """With making the examples, and only the network. The first steps are not counted: they are slower."""
    options = recipe["train"]
    model = new(recipe, base(recipe)).to(device).train()
    learner = torch.optim.AdamW(model.parameters(), lr=options["rate"])
    maker = Maker(sentences(recipe["lang"])[0], model.words, recipe["data"], model.most, random.Random(1))
    way, making, started = WAYS[options["way"]], 0.0, 0.0
    for step in range(-WARM[device], STEPS[device]):
        if step == 0:
            making, started = 0.0, time.perf_counter()
        before = time.perf_counter()
        batch = [maker.one() for _ in range(options["batch"])]
        making += time.perf_counter() - before
        loss = way(model.score(batch), batch)
        learner.zero_grad()
        loss.backward()
        learner.step()
        loss.item()  # waits for the graphics card
    all_of_it = time.perf_counter() - started
    return STEPS[device] / all_of_it, STEPS[device] / (all_of_it - making)


@torch.no_grad()
def words_a_second(model, lang: str, device: str) -> float:
    """Many words at once, as in testing."""
    asked = examples([r for r in rows(lang) if r["part"] == "test"], after=0)[:1024]
    for e in asked:
        e.choices = model.words.candidates(e.typed, model.most)
    model.to(device).score(asked[:256]).sum().item()
    started = time.perf_counter()
    for start in range(0, len(asked), 256):
        model.score(asked[start : start + 256]).sum().item()
    return len(asked) / (time.perf_counter() - started)


def bench(recipe: dict) -> None:
    devices = {"cpu": f"processor, {torch.get_num_threads()} threads"}
    if torch.cuda.is_available():
        devices["cuda"] = torch.cuda.get_device_name(0)
    model, _, about = opened(RELEASED)
    print(f"One word, processor, 1 thread: {milliseconds(model, about['lang']):.1f} ms")
    for device, name in devices.items():
        whole, network = steps_a_second(recipe, device)
        minutes = recipe["train"]["steps"] / whole / 60
        print(f"{name}: {whole:.1f} training steps a second, {network:.1f} without making the examples, "
              f"so all {recipe['train']['steps']} steps take {minutes:.1f} minutes. "
              f"{words_a_second(model, about['lang'], device):.0f} words a second, 256 at once")  # fmt: skip
