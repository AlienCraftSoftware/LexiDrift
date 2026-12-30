"""Ways to train. Each gives one number for a batch: lower is better. A recipe names one of WAYS."""

import torch
import torch.nn.functional as F

from .data import Example


def right_word(scores: torch.Tensor, batch: list[Example]) -> torch.Tensor:
    """The right word should get the highest score."""
    right = torch.tensor([e.choices.index(e.right) for e in batch], device=scores.device)
    return F.cross_entropy(scores, right)


def right_not_refused(scores: torch.Tensor, batch: list[Example]) -> torch.Tensor:
    """The same, and the right word should also clearly beat the one the person took back.

    This learns from preferences directly (as in DPO). The usual RLHF first trains a second model to guess what people
    like; here the person already gave the right answer.
    """
    loss = right_word(scores, batch)
    pairs = [(i, e.choices.index(e.right), e.choices.index(e.refused)) for i, e in enumerate(batch) if e.refused]
    if pairs:
        i, right, refused = torch.tensor(pairs, device=scores.device).T
        loss = loss + F.softplus(scores[i, refused] - scores[i, right] + 1.0).mean()
    return loss


WAYS = {"right_word": right_word, "right_not_refused": right_not_refused}
