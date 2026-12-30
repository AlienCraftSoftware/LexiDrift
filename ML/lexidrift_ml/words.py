"""The words that may have been meant, and how far each is from what was typed.

The app has to do exactly the same, so this stays simple and has no machine learning in it.
"""

import math
from collections import defaultdict
from functools import lru_cache
from pathlib import Path

from .places import ML

LONGEST = 24
FEATURES = 9


def keys() -> dict[str, tuple[float, float]]:
    rows = [("qwertyuiop", 0.0, 0), ("asdfghjkl", 0.25, 1), ("zxcvbnm", 0.75, 2)]
    return {c: (x + i, y) for letters, x, y in rows for i, c in enumerate(letters)}


KEYS = keys()
NEAR = {(a, b) for a, p in KEYS.items() for b, q in KEYS.items() if a != b and math.dist(p, q) < 1.2}


@lru_cache(maxsize=1 << 18)
def distance(typed: str, word: str) -> float:
    """How many slips turn `word` into `typed`. Common slips count for less than one."""
    n, m = len(typed), len(word)
    d = [[0.0] * (m + 1) for _ in range(n + 1)]
    for i in range(1, n + 1):
        d[i][0] = i
    for j in range(1, m + 1):
        d[0][j] = j
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            t, w = typed[i - 1], word[j - 1]
            change = 0.0 if t == w else 0.7 if (t, w) in NEAR else 1.0
            extra = 0.6 if i > 1 and typed[i - 2] == t else 1.0
            best = min(d[i - 1][j - 1] + change, d[i - 1][j] + extra, d[i][j - 1] + 0.8)
            if i > 1 and j > 1 and t != w and t == word[j - 2] and typed[i - 2] == w:
                best = min(best, d[i - 2][j - 2] + 0.6)
            d[i][j] = best
    return d[n][m]


def shorter(word: str, by: int) -> set[str]:
    found, last = {word}, {word}
    for _ in range(by):
        last = {w[:i] + w[i + 1 :] for w in last for i in range(len(w))}
        found |= last
    return found


class Words:
    """Whole words of the base model, the most common first."""

    def __init__(self, vocab: Path):
        pieces = vocab.read_text("utf-8").split("\n")
        self.ids = {w: i for i, w in enumerate(pieces) if w.isascii() and w.isalpha() and (len(w) > 1 or w in "ai")}
        self.order = sorted(self.ids, key=self.ids.get)
        self.rank = {w: i for i, w in enumerate(self.order)}
        self._near = defaultdict(list)
        for word in self.order:
            for key in shorter(word, self.reach(word)):
                self._near[key].append(word)
        self._mixed, self._same_letters = defaultdict(set), defaultdict(set)
        for word in self.order:
            self._same_letters["".join(sorted(word))].add(word)
        for line in (ML / "mixed-up.txt").read_text("utf-8").splitlines():
            group = [] if line.startswith("#") else line.split()
            for word in group:
                self._mixed[word].update(group)

    @staticmethod
    def reach(word: str) -> int:
        """Short words have too many neighbours."""
        return 1 if len(word) < 5 else 2

    @lru_cache(maxsize=1 << 16)
    def candidates(self, typed: str, most: int) -> tuple[str, ...]:
        """What was typed always comes first: leaving a word alone is always a choice."""
        if len(typed) > LONGEST:
            return (typed,)
        found = {w for key in shorter(typed, self.reach(typed)) for w in self._near.get(key, ())} - {typed}
        mixed = (self._mixed.get(typed, set()) | self._same_letters.get("".join(sorted(typed)), set())) - {typed}
        found |= {w for w in mixed if w in self.rank}
        close = [
            (min(distance(typed, w), 1.0 if w in mixed else 9.0) + 0.12 * math.log(self.rank[w] + 1), w)
            for w in found
        ]
        return (typed, *[w for _, w in sorted(close)[: most - 1]])

    @lru_cache(maxsize=1 << 18)
    def features(self, typed: str, word: str, hidden: bool = False) -> list[float]:
        """`hidden`: act as if what was typed is not in the list, like a name or a rare word."""
        rank = None if hidden and word == typed else self.rank.get(word)
        return [
            float(word == typed),
            float(typed in self.rank and not hidden),
            float(word == typed and rank is None),
            distance(typed, word),
            math.log(rank + 1) / 10 if rank is not None else 1.2,
            float(typed[:1] == word[:1]),
            float(sorted(typed) == sorted(word)),
            (len(word) - len(typed)) / 3,
            min(len(typed), 12) / 12,
        ]
