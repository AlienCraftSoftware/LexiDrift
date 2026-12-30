"""Measures a model: mistakes fixed, and right words spoiled."""

from dataclasses import asdict, dataclass

import torch

from .data import Example, rare, sentences, slips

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


@torch.no_grad()
def decide(model, examples: list[Example]) -> list[tuple[Example, str, float]]:
    """For each word: the best other word, and how much better it is than leaving the word alone."""
    model.eval()
    for e in examples:
        e.choices = model.words.candidates(e.typed, model.most)
    decided = []
    for start in range(0, len(examples), 512):
        batch = examples[start : start + 512]
        for e, scores in zip(batch, model.score(batch).float().tolist(), strict=True):
            other = [(s, w) for s, w in zip(scores[1:], e.choices[1:], strict=False)]
            best, word = max(other, default=(-1e9, e.typed))
            decided.append((e, word, best - scores[0]))
    return decided


@dataclass
class Gate:
    """The safety gate: how much better another word must be before anything is changed."""

    not_a_word: float  # what was typed is not in the list of words
    real_word: float  # it is. Then the person must also have made this swap before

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


def set_gate(model, check: list[Example], wanted: dict, lang: str) -> Gate:
    """The lowest gate that keeps what the recipe wants, on sentences the model was not trained on."""
    decided = decide(model, check)
    strange = [d for d in decided if d[0].typed not in model.words.rank]
    texts = sentences(lang)[1]
    wrong = decide(model, slips(texts, model.words, model.most, 2000))
    missing = sorted((better for _, _, better in decide(model, rare(model.words, 1000, 1))), reverse=True)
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
    return Gate(not_a_word=max(gate, lowest), real_word=wanted["real_word"])
