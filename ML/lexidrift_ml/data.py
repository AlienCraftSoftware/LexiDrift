"""Training examples: right sentences, with mistakes made up on the spot."""

import csv
import random
import re
from dataclasses import dataclass, field
from itertools import accumulate

from .places import ML, SYNTHETIC
from .words import KEYS, NEAR, Words

WORD = re.compile(r"^(\W*)([A-Za-z]+)(\W*)$")


@dataclass
class Example:
    before: str
    typed: str
    right: str
    after: str = ""
    refused: str | None = None
    hidden: bool = False  # the list of words does not have what was typed, yet it may be right
    choices: tuple[str, ...] = field(default=())


def bare(piece: str) -> str | None:
    """The word without punctuation, in small letters. `None` when it is not a plain word."""
    found = WORD.match(piece)
    return found and found[2].lower()


def rows(lang: str) -> list[dict]:
    with open(SYNTHETIC / f"{lang}.tsv", encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE))


def examples(rows: list[dict], after: int) -> list[Example]:
    """Every word of these rows as the keyboard sees it: the words before are already right."""
    found = []
    for row in rows:
        typed, meant = row["typed"].split(" "), row["meant"].split(" ")
        for i, (t, m) in enumerate(zip(typed, meant, strict=True)):
            if bare(t) and bare(m):
                found.append(Example(" ".join(meant[:i]), bare(t), bare(m), " ".join(meant[i + 1 : i + 1 + after])))
    return found


def sentences(lang: str) -> tuple[list[str], list[str], list[str]]:
    """For learning, for choosing how careful to be, and for the final test. None is in two of them."""
    parts = {"learn": set(), "test": set()}
    for row in rows(lang):
        parts[row["part"]].add(row["meant"])
    learn = sorted(parts["learn"] - parts["test"])
    random.Random(7).shuffle(learn)
    cut = len(learn) // 5
    extra = ML / f"sentences-{lang}.txt"
    own = [s for s in extra.read_text("utf-8").splitlines() if s and s[0] != "#"] if extra.is_file() else []
    check, test = set(learn[:cut]), parts["test"]
    return sorted({*learn[cut:], *own} - check - test), sorted(check), sorted(test)


RARE = (1500, 1000)  # for learning and for checking


def rare_pool(words: Words) -> list[str]:
    return [w for w in words.order[4000:] if len(w) > 3 and sum(map(ord, w)) % 5 == 0]


def rare(words: Words, part: int) -> list[Example]:
    """Right words the list is made to forget, to see whether they are left alone. Two parts, for learning and checking."""
    return [Example("", w, w, hidden=True) for w in random.Random(part).sample(rare_pool(words)[part::2], RARE[part])]


def rare_unused(words: Words) -> list[Example]:
    """Those in neither part, for testing."""
    used = {e.typed for part in (0, 1) for e in rare(words, part)}
    return [Example("", w, w, hidden=True) for w in rare_pool(words) if w not in used]


def slip(word: str, rng: random.Random) -> str:
    """One mistake, like the ones people make. The first letter mostly stays right."""
    if len(word) < 3:
        return word
    i = rng.randrange(0 if rng.random() < 0.05 else 1, len(word))
    letter = word[i]
    kind = rng.random()
    if kind < 0.3 and i + 1 < len(word):
        return word[:i] + word[i + 1] + letter + word[i + 2 :]
    if kind < 0.5:
        return word[:i] + word[i + 1 :]
    if kind < 0.65:
        return word[:i] + letter + word[i:]
    if kind < 0.85:
        return word[:i] + rng.choice([c for c in KEYS if (c, letter) in NEAR] or [letter]) + word[i + 1 :]
    if kind < 0.9:
        return word[:i] + rng.choice("aeiou") + word[i + 1 :]
    pairs = [p for p in SOUNDS if p[0] in word]
    return word.replace(*rng.choice(pairs), 1) if pairs else word


SOUNDS = [
    ("ie", "ei"), ("ei", "ie"), ("ph", "f"), ("ck", "k"), ("ea", "ee"), ("ee", "ea"), ("ou", "ow"), ("ai", "ay"),
    ("er", "ur"), ("wh", "w"), ("kn", "n"), ("ght", "t"), ("tion", "shun"), ("ance", "ence"), ("ible", "able"),
    ("b", "d"), ("d", "b"), ("p", "q"), ("n", "u"), ("u", "n"), ("m", "w"),
]  # fmt: skip


def slips(texts: list[str], words: Words, most: int, how_many: int) -> list[Example]:
    """Words of these sentences, each with a made-up slip that is not a real word."""
    options = {"wrong": 1.0, "mixed_up": 0.0, "alone": 0.0, "word_after": 0.0, "rare": 0.0}
    maker = Maker(texts, words, options, most, random.Random(5))
    made = [maker.one() for _ in range(how_many)]
    return [e for e in made if e.typed not in words.rank]


class Maker:
    """Makes an endless stream of examples."""

    def __init__(self, texts: list[str], words: Words, options: dict, most: int, rng: random.Random,
                 out: set[str] = frozenset(), real: list[tuple[str, str, str]] = ()):  # fmt: skip
        """`out`: words that may never be the right answer. The texts must not have them either.
        `real`: slips of real people, as `fair.edit` gives them. The recipe says how often one of them is used."""
        self.out, self.real = out if options.get("kept_out_not_offered") else frozenset(), real
        self.places = [(split, i) for split in (t.split(" ") for t in texts) for i, w in enumerate(split) if bare(w)]
        self.words, self.options, self.most, self.rng = words, options, most, rng
        self.rare = [e for e in rare(words, 0) if e.right not in out]
        self.weights = list(accumulate(0 if w in out else 1 / (rank + 20) for rank, w in enumerate(words.order)))

    def one(self) -> Example:
        while True:
            example = self._try()
            if self.out:  # else the model learns that these words are always wrong
                example.choices = tuple(w for w in example.choices if w == example.typed or w not in self.out)
            if example.right in example.choices:
                return example

    def _slip(self, right: str) -> str:
        if self.real and self.rng.random() < self.options["real_slips"]:
            fits = [(i, m, t) for b, m, t in self.real for i in range(1, len(right) + 1) if right[i - 1] == b and right.startswith(m, i)]
            if fits:
                i, meant, typed = self.rng.choice(fits)
                return right[:i] + typed + right[i + len(meant) :]
        return slip(right, self.rng)

    def _try(self) -> Example:
        rng, options = self.rng, self.options
        if rng.random() < options["rare"]:
            e = rng.choice(self.rare)
            pieces, i = rng.choice(self.places)
            before = "" if rng.random() < 0.5 else " ".join(pieces[:i])
            return Example(before, e.typed, e.right, hidden=True, choices=self.words.candidates(e.typed, self.most))
        before = after = ""
        if rng.random() < options["alone"]:
            right = rng.choices(self.words.order, cum_weights=self.weights)[0]
        else:
            pieces, i = rng.choice(self.places)
            right = bare(pieces[i])
            before = " ".join(pieces[rng.randrange(i + 1) if rng.random() < 0.3 else 0 : i])
            after = pieces[i + 1] if rng.random() < options["word_after"] and i + 1 < len(pieces) else ""
        typed = right
        if rng.random() < options["wrong"]:
            real = [w for w in self.words.candidates(right, self.most)[1:7] if self.words.rank[w] < 8000]
            if before and real and rng.random() < options["mixed_up"]:
                typed = rng.choice(real)
            else:
                typed = self._slip(right)
                typed = slip(typed, rng) if len(right) > 6 and rng.random() < 0.15 else typed
        return Example(before, typed, right, after, choices=self.words.candidates(typed, self.most))
