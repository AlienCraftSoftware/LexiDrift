"""Measures a model: mistakes fixed, and right words spoiled."""

import math
from dataclasses import asdict, dataclass

import torch

from .data import Example, rare, sentences, slips
from .words import distance

Swaps = frozenset[tuple[str, str]]
NONE: Swaps = frozenset()


@dataclass
class Score:
    mistakes: int = 0
    fixed: int = 0
    wrong: int = 0  # changed into a word that was not meant either
    right_words: int = 0
    spoiled: int = 0

    def __str__(self) -> str:
        return (
            f"fixed {self.fixed} of {self.mistakes}, wrong word {self.wrong}, "
            f"right words spoiled {self.spoiled} of {self.right_words}"
        )

    def dict(self) -> dict:
        return asdict(self)


COMMON = 0.2001  # how much it counts for the simple fixer that a word is common. The same as in `proof.py`


@torch.no_grad()
def decide(model, examples: list[Example], gate: "Gate | None" = None) -> list[tuple[Example, str, float]]:
    """For each word: the best other word, and how much better it is than leaving the word alone.

    With a gate that has `together`, the simple fixer and the model choose together for what is no word, as in the app."""
    model.eval()
    for e in examples:
        e.choices = model.words.candidates(e.typed, model.most)
    decided = []
    for start in range(0, len(examples), 512):
        batch = examples[start : start + 512]
        for e, scores in zip(batch, model.score(batch).float().tolist(), strict=True):
            other = [(s, w) for s, w in zip(scores[1:], e.choices[1:], strict=False)]
            if gate and gate.together is not None and (e.typed not in model.words.rank or e.hidden):
                close = lambda w: -distance(e.typed, w) - COMMON * math.log(model.words.rank[w] + 1)  # noqa: B023, E731
                both, word = max(((close(w) + gate.share * (s - scores[0]), w) for s, w in other), default=(-1e9, e.typed))
                decided.append((e, word, both - gate.together + gate.not_a_word))  # so that `lets` compares the right numbers
                continue
            best, word = max(other, default=(-1e9, e.typed))
            decided.append((e, word, best - scores[0]))
    return decided


@dataclass
class Gate:
    """The safety gate: how much better another word must be before anything is changed."""

    not_a_word: float  # what was typed is not in the list of words
    real_word: float  # it is. Then the person must also have made this swap before
    together: float | None = None  # not in the list: the gate for the simple fixer and `share` of the model. None: the model alone
    share: float | None = None
    suggest: float | None = None  # it is, and they have not. Then the app only suggests the other word. None: never

    def lets(self, e: Example, word: str, better: float, words, own: Swaps = NONE) -> bool:
        if e.typed in words.rank and not e.hidden:
            return (e.typed, word) in own and better > self.real_word
        return better > self.not_a_word


def score(model, decided: list[tuple[Example, str, float]], gate: Gate, own: Swaps = NONE) -> Score:
    """`own`: the real words this person has typed for each other before."""
    s = Score()
    for e, word, better in decided:
        after = word if gate.lets(e, word, better, model.words, own) else e.typed
        if e.typed == e.right:
            s.right_words += 1
            s.spoiled += after != e.right
        else:
            s.mistakes += 1
            s.fixed += after == e.right
            s.wrong += after not in (e.right, e.typed)
    return s


def nearest(model, examples: list[Example]) -> list[tuple[Example, str, float]]:
    """A simple fixer without machine learning, to compare with: the closest common word. Closer is better."""
    decided = []
    for e in examples:
        e.choices = model.words.candidates(e.typed, model.most)
        word = e.choices[1] if len(e.choices) > 1 else e.typed
        decided.append((e, word, -distance(e.typed, word) if word != e.typed else float("-inf")))
    return decided


def nearest_gate(model, wanted: dict, lang: str) -> Gate:
    """The furthest distance at which enough of its changes are right, on the slips that also set the gate of the model.
    It never changes a real word. How often it changes right words outside the list is not limited, unlike for the model."""
    decided = nearest(model, slips(sentences(lang)[1], model.words, model.most, 2000))
    gate = float("inf")
    for limit in sorted({better for *_, better in decided}, reverse=True):
        changed = [word == e.right for e, word, better in decided if better >= limit]
        if sum(changed) / len(changed) >= wanted["right_changes"]:
            gate = limit - 1e-6
    return Gate(not_a_word=gate, real_word=float("inf"))


def set_gate(model, check: list[Example], wanted: dict, lang: str) -> Gate:
    """The lowest gate that keeps what the recipe wants, on sentences the model was not trained on."""
    decided = decide(model, check)
    strange = [d for d in decided if d[0].typed not in model.words.rank]
    texts = sentences(lang)[1]
    wrong = decide(model, slips(texts, model.words, model.most, 2000))
    missing = sorted((better for _, _, better in decide(model, rare(model.words, 1))), reverse=True)
    lowest = max([0.0, missing[int(wanted["rare_words_changed"] * len(missing))],
                  *[better for e, _, better in strange if e.typed == e.right]])  # fmt: skip
    # Surest first: go down as long as enough of the changes are right.
    gate, right = float("inf"), 0
    for n, (e, word, better) in enumerate(sorted(wrong, key=lambda d: -d[2]), 1):
        right += word == e.right
        if better <= lowest:
            break
        if right / n >= wanted["right_changes"]:
            gate = better - 1e-3
    return Gate(not_a_word=max(gate, lowest), real_word=wanted["real_word"],
                **{name: wanted.get(name) for name in ("together", "share", "suggest")})  # fmt: skip
