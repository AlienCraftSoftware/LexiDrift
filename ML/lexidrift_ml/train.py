"""Trains a model from its recipe. Saves checkpoints, and goes on from the last one when it was stopped."""

import random
import time
from pathlib import Path

import torch

from .data import Example, Maker, examples, rows, sentences
from .download import base
from .evaluate import decide, score, set_gate
from .fair import PRACTICE, bare_text, edit, kept_out, part, share, training, treebank
from .model import new, save
from .places import CHECKPOINTS
from .ways import WAYS


def device() -> str:
    return "cuda" if torch.cuda.is_available() else "cpu"


def checking(recipe: dict) -> list[Example]:
    """The words used to choose the gate. No model is trained on these sentences."""
    _, check, _ = sentences(recipe["lang"])
    return examples([r for r in rows(recipe["lang"]) if r["meant"] in check], after=0)


def learning(recipe: dict, words) -> tuple[list[str], set[str]]:
    """The sentences to learn from, and the words that are kept out of them for the fair test."""
    own, wanted = sentences(recipe["lang"])[0], recipe["data"]
    if "texts" not in wanted:
        return own, set()
    if wanted["texts"] != "tatoeba":
        raise SystemExit(f"There is no training text named {wanted['texts']}.")
    out, found = kept_out(words), training(words)
    if len(found) < wanted["sentences"]:
        raise SystemExit(f"There are only {len(found)} sentences to learn from.")
    own = [s for s in own if out.isdisjoint(bare_text(s).split(" "))]
    return own + random.Random(recipe["train"]["seed"]).sample(found, wanted["sentences"]), out


def taught(document: str) -> bool:
    """Half of the practice texts may give slips to learn from. The other half shows whether that helps on new ones."""
    return part(document) == PRACTICE and share(f"slips {document}") < 0.5


def real_slips(recipe: dict) -> list[tuple[str, str, str]]:
    if not recipe["data"].get("real_slips"):
        return []
    return [e for c in treebank() if c.typed != c.right and taught(c.document) and (e := edit(c.typed, c.right))]


def train(recipe: dict, again: bool = False, steps: int | None = None) -> None:
    options, folder = recipe["train"], CHECKPOINTS / recipe["name"]
    folder.mkdir(parents=True, exist_ok=True)
    steps, last = steps or options["steps"], folder / "last.pt"
    torch.manual_seed(options["seed"])
    model = new(recipe, base(recipe)).to(device())
    learner = torch.optim.AdamW(model.parameters(), lr=options["rate"], weight_decay=0.01)
    slower = torch.optim.lr_scheduler.LambdaLR(learner, lambda s: min((s + 1) / 100, 1 - 0.95 * min(s / steps, 1)))
    texts, out = learning(recipe, model.words)
    print(f"learning from {len(texts)} sentences")
    maker = Maker(texts, model.words, recipe["data"], model.most, random.Random(options["seed"]), out, real_slips(recipe))
    done = 0
    if last.is_file() and not again:
        saved = torch.load(last, map_location=device(), weights_only=False)
        if saved["recipe"] != recipe:
            raise SystemExit("The recipe changed since the last checkpoint. Start over with: train --again")
        model.load_state_dict(saved["model"])
        learner.load_state_dict(saved["learner"])
        slower.load_state_dict(saved["slower"])
        maker.rng.setstate(saved["maker"])
        done = saved["done"]
        print(f"going on from step {done}")
    way, check, started = WAYS[options["way"]], checking(recipe), time.time()
    while done < steps:
        model.train()
        batch = [maker.one() for _ in range(options["batch"])]
        loss = way(model.score(batch), batch)
        learner.zero_grad()
        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        learner.step()
        slower.step()
        done += 1
        if done % options["save_every"] == 0 or done == steps:
            gate = set_gate(model, check, recipe["gate"], recipe["lang"])
            result = score(model, decide(model, check), gate)
            print(f"step {done}: loss {loss.item():.3f}, gate {gate.not_a_word:.2f} / {gate.real_word:.2f}, {result}, "
                  f"{time.time() - started:.0f} s", flush=True)  # fmt: skip
            state = {"recipe": recipe, "done": done, "model": model.state_dict(), "learner": learner.state_dict(),
                     "slower": slower.state_dict(), "maker": maker.rng.getstate()}  # fmt: skip
            torch.save(state, folder / "last.part")
            (folder / "last.part").replace(last)
            save(model, folder / f"step-{done}.safetensors")


def newest(recipe: dict) -> Path:
    """The newest checkpoint."""
    found = sorted((CHECKPOINTS / recipe["name"]).glob("step-*.safetensors"), key=lambda p: int(p.stem.split("-")[1]))
    if not found:
        raise SystemExit("There is no trained model yet. First run: python ML/lexi.py train")
    return found[-1]
