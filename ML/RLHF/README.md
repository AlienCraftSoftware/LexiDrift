# Learning from corrections

When you correct a correction, that is feedback. This refines the model with it, on your own computer.

Step by step, with everything that decides whether the result is kept:
[How the model learns](../../docs/systems/model-training.md#refining-with-corrections-rlhf).

## Use it

    python ML/lexi.py refine --data <folder>
    python ML/lexi.py back --data <folder>
    python ML/lexi.py forget --data <folder>

`refine` makes a new version, `back` returns to the one before, `forget` deletes them all. To try it with a made-up person:

    python ML/lexi.py try --person mixes_words --data target/try

## What it reads

| File | What | Written by |
|---|---|---|
| `noticed.json` | Word pairs you fixed, without a sentence | the keyboard, today |
| `feedback.jsonl` | One correction a line, as below | the keyboard, in Learning and Both |

    {"lang": "en", "before": "see you", "typed": "teh", "right": "the", "refused": "ten"}

`before` and `refused` may be left out.

> [!IMPORTANT]
> A refined model can give away your words. It stays in your data folder. `refine` refuses to write into the repo.
