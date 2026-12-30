"""The models. A recipe names one of SHAPES, so another shape can be added without changing the rest."""

from functools import lru_cache
from pathlib import Path

import torch
from safetensors.torch import load_file, save_file
from torch import nn
from transformers import AutoConfig, AutoModelForMaskedLM, BertTokenizer

from .data import Example
from .words import FEATURES, Words

NOWHERE = -1e4


class FillTheGap(nn.Module):
    """Reads the sentence once, with a gap for the word, and scores every candidate for that gap.

    What it reads: the words before, a gap, the word after, and what was typed.
    A score = how well the word fits the gap + how likely this slip is.
    """

    def __init__(self, folder: Path, recipe: dict, fresh: bool):
        super().__init__()
        self.pieces, self.most = recipe["model"]["pieces"], recipe["model"]["candidates"]
        self.words = Words(folder / "vocab.txt")
        self.tokenizer = BertTokenizer(str(folder / "vocab.txt"), do_lower_case=True)
        if fresh:
            self.reader = AutoModelForMaskedLM.from_pretrained(folder)
        else:
            self.reader = AutoModelForMaskedLM.from_config(AutoConfig.from_pretrained(folder))
        self.slips = nn.Sequential(nn.Linear(FEATURES, 32), nn.GELU(), nn.Linear(32, 1))
        self.trust = nn.Parameter(torch.tensor(0.5))
        self.unknown = nn.Parameter(torch.tensor(-8.0))

    @lru_cache(maxsize=1 << 16)  # noqa: B019
    def _ids(self, text: str) -> list[int]:
        return self.tokenizer.convert_tokens_to_ids(self.tokenizer.tokenize(text))

    def tensors(self, batch: list[Example]) -> tuple[torch.Tensor, ...]:
        """What the network reads. The order of the candidates is the order in `choices`."""
        t, ids_of = self.tokenizer, self._ids
        read, ids, features, there = [], [], [], []
        for e in batch:
            typed = ids_of(e.typed)[:8]
            after = ids_of(e.after)[:8]
            room = self.pieces - len(typed) - len(after) - 4
            before = ids_of(e.before)[-room:]
            line = [t.cls_token_id, *before, t.mask_token_id, *after, t.sep_token_id, *typed, t.sep_token_id]
            read.append(line + [t.pad_token_id] * (self.pieces - len(line)))
            empty = self.most - len(e.choices)
            ids.append([0 if e.hidden and w == e.typed else self.words.ids.get(w, 0) for w in e.choices] + [0] * empty)
            features.append([self.words.features(e.typed, w, e.hidden) for w in e.choices] + [[0.0] * FEATURES] * empty)
            there.append([True] * len(e.choices) + [False] * empty)
        device = self.trust.device
        return tuple(torch.tensor(x, device=device) for x in (read, ids, features, there))

    def forward(self, read, ids, features, there):
        t = self.tokenizer
        second = (read == t.sep_token_id).cumsum(1) - (read == t.sep_token_id).long()
        kinds = second.clamp(max=1) * (read != t.pad_token_id)
        out = self.reader(input_ids=read, attention_mask=(read != t.pad_token_id).long(), token_type_ids=kinds)
        gap = out.logits[read == t.mask_token_id].log_softmax(-1)
        fits = torch.where(ids > 0, gap.gather(1, ids), self.unknown)
        scores = self.trust * fits + self.slips(features).squeeze(-1)
        return scores.masked_fill(~there, NOWHERE)

    def score(self, batch: list[Example]) -> torch.Tensor:
        return self(*self.tensors(batch))


SHAPES = {"fill_the_gap": FillTheGap}


def new(recipe: dict, base: Path) -> nn.Module:
    return SHAPES[recipe["model"]["shape"]](base, recipe, fresh=True)


def load(recipe: dict, folder: Path, weights: Path) -> nn.Module:
    model = SHAPES[recipe["model"]["shape"]](folder, recipe, fresh=False)
    missing, extra = model.load_state_dict(load_file(weights), strict=False)
    # The word list is used twice in the network and saved once.
    if extra or any("decoder" not in name for name in missing):
        raise SystemExit(f"{weights} does not belong to this kind of model: {missing} {extra}")
    model.reader.tie_weights()
    return model.eval()


def save(model: nn.Module, path: Path, half: bool = False) -> None:
    """`half` stores 16 bits for each number instead of 32, for a file half as big."""
    seen, state = set(), {}
    for name, value in model.state_dict().items():
        if value.data_ptr() in seen:
            continue
        seen.add(value.data_ptr())
        state[name] = value.detach().cpu().half() if half and value.is_floating_point() else value.detach().cpu()
    save_file({k: v.contiguous() for k, v in state.items()}, path)
