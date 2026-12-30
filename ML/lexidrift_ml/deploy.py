"""Turns a checkpoint into the model that comes with the app, if it is good enough."""

import json
import re
import shutil
import statistics
import time
from dataclasses import asdict
from datetime import date
from pathlib import Path

import torch

from .data import Example, examples, rows
from .download import base
from .evaluate import NONE, Gate, Score, Swaps, decide, nearest, nearest_gate, score, set_gate
from .model import load, save
from .places import RELEASED, SYNTHETIC, recipe, sha256, version
from .texts import sources
from .train import checking

WEIGHTS, ABOUT = "model.safetensors", "model.toml"
NEEDED = ("config.json", "vocab.txt")
CHECK = "check.json"  # the app is tested on giving the same answers


def today(lang: str) -> Score:
    """What the corrector without a model reaches on the test part. `tools/synthetic` writes these numbers."""
    line = next(x for x in (SYNTHETIC / "README.md").read_text("utf-8").splitlines() if x.startswith(f"| [{lang}.tsv]"))
    (fixed, mistakes), (spoiled, right) = [map(int, pair) for pair in re.findall(r"(\d+) of (\d+)", line)]
    return Score(mistakes=mistakes, fixed=fixed, right_words=right, spoiled=spoiled)


def tested(model, gate: Gate, lang: str, person: str | None = None, own: Swaps = NONE) -> Score:
    """On the test part, of everyone or of one made-up person."""
    test = [r for r in rows(lang) if r["part"] == "test" and person in (None, r["person"])]
    return score(model, decide(model, examples(test, after=0), gate), gate, own)


def simple(model, wanted: dict, lang: str) -> Score:
    """What a simple fixer without machine learning reaches on the test part."""
    test = [r for r in rows(lang) if r["part"] == "test"]
    return score(model, nearest(model, examples(test, after=0)), nearest_gate(model, wanted, lang))


def milliseconds(model, lang: str) -> float:
    """The middle time for one word, on one thread of the processor."""
    threads, times = torch.get_num_threads(), []
    torch.set_num_threads(1)
    for e in examples([r for r in rows(lang) if r["part"] == "test"], after=0)[:200]:
        started = time.perf_counter()
        decide(model, [e])
        times.append((time.perf_counter() - started) * 1000)
    torch.set_num_threads(threads)
    return statistics.median(times)


def toml(tables: dict[str, dict]) -> str:
    lines = []
    for name, table in tables.items():
        lines += [f"[{name}]"] if name else []
        lines += [f"{json.dumps(k) if '.' in k else k} = {json.dumps(v)}" for k, v in table.items()] + [""]
    return "\n".join(lines)


def check(model, lang: str, folder: Path) -> None:
    """Words with their choices and scores. A test compares the Rust code with them."""
    asked = examples([r for r in rows(lang) if r["part"] == "test" and r["mistakes"]], after=0)[::6]
    odd = [("Caf\u00e9 (na\u00efve), it's 3:45 \u2014 \u201cwell\u201d", "tehre"), ("word " * 90, "recieve"), ("", "x"), ("", "qzxqzx")]
    asked += [Example(before, typed, typed) for before, typed in odd]
    decide(model, asked)
    found = []
    with torch.no_grad():
        for e in asked:
            scores = model.score([e])[0][: len(e.choices)].tolist()
            found.append({"before": e.before, "typed": e.typed, "choices": e.choices, "scores": [round(s, 4) for s in scores]})
    lines = ",\n".join(json.dumps(x) for x in found)
    (folder / CHECK).write_text(f"[\n{lines}\n]\n", "utf-8", newline="\n")


def write(model, gate: Gate, about: dict, folder: Path, vocab_from: Path) -> None:
    """Puts everything the app needs into one folder, with the version of the app and the hash of every file."""
    folder.mkdir(parents=True, exist_ok=True)
    save(model, folder / WEIGHTS, half=True)
    for name in NEEDED:
        if vocab_from.resolve() != folder.resolve():
            shutil.copyfile(vocab_from / name, folder / name)
    made = about["recipe"]
    texts = made["data"].get("texts")
    tables = {
        "": {"version": version(), "recipe": made["name"], "lang": made["lang"], "made": date.today().isoformat()},
        "base": {k: made["base"][k] for k in ("from", "revision", "licence")},
        "model": made["model"],
        **({"trained_on": {"sentences": made["data"]["sentences"], "credit": sources()[texts]["credit"]}} if texts else {}),
        "gate": {k: v for k, v in asdict(gate).items() if v is not None},
        **{k: v for k, v in about.items() if k != "recipe"},
        "files": {name: sha256(folder / name) for name in (WEIGHTS, *NEEDED)},
    }
    text = "# Made by ML/lexi.py. Do not edit. The app must refuse a model with another version.\n" + toml(tables)
    (folder / ABOUT).write_text(text, "utf-8", newline="\n")


def read(folder: Path) -> tuple[dict, Gate]:
    """What is in a deployed folder. Refuses changed files and another version."""
    import tomllib

    if not (folder / ABOUT).is_file():
        raise SystemExit(f"There is no model in {folder} yet.")
    about = tomllib.loads((folder / ABOUT).read_text("utf-8"))
    for name, expected in about["files"].items():
        if sha256(folder / name) != expected:
            raise SystemExit(f"{folder / name} was changed after it was deployed.")
    if about["version"] != version():
        raise SystemExit(f"The model is for version {about['version']}, the app is {version()}. Run: deploy --stamp")
    return about, Gate(**about["gate"])


def opened(folder: Path):
    about, gate = read(folder)
    return load(recipe(about["recipe"]), folder, folder / WEIGHTS), gate, about


def deploy(made: dict, weights: Path) -> bool:
    before, model = today(made["lang"]), load(made, base(made), weights)
    gate = set_gate(model, checking(made), made["gate"], made["lang"])
    work = RELEASED.with_name("released.part")
    shutil.rmtree(work, ignore_errors=True)
    # The stored numbers are rounded, so the test runs on what the app will really get.
    write(model, gate, {"recipe": made}, work, base(made))
    model = load(made, work, work / WEIGHTS)
    result = tested(model, gate, made["lang"])
    print(f"without a model: {before}\nwith this model:  {result}")
    if (result.mistakes, result.right_words) != (before.mistakes, before.right_words):
        print("note: the two count slightly different words, because the model skips words such as don't")
    if result.fixed <= before.fixed or result.spoiled > before.spoiled:
        shutil.rmtree(work)
        print("Not deployed: it has to fix more and may not spoil more right words.")
        return False
    speed = round(milliseconds(model, made["lang"]), 1)
    write(model, gate, {"recipe": made, "test": {**result.dict(), "milliseconds": speed}}, work, base(made))
    check(model, made["lang"], work)
    RELEASED.mkdir(parents=True, exist_ok=True)
    for path in work.iterdir():
        path.replace(RELEASED / path.name)
    work.rmdir()
    print(f"Deployed to {RELEASED} for version {version()}. {speed} ms for a word on one processor thread.")
    return True


def stamp() -> None:
    """The app got a new version and the model stays the same."""
    path = RELEASED / ABOUT
    text = path.read_text("utf-8")
    path.write_text(re.sub(r'(?m)^version = ".*"$', f'version = "{version()}"', text, count=1), "utf-8", newline="\n")
    read(RELEASED)
    print(f"The model is now for version {version()}.")
