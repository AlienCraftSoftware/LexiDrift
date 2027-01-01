# Machine learning

A small model that helps choose the word you meant. In the app it is **off by default**: choose **My habits + ML (trial)** in
the options. This folder trains it, tests it, and puts it where the app is built from. Python is used here because PyTorch is; the app itself stays Rust.

```mermaid
flowchart LR
    B[Base model<br>downloaded] --> T[Train] --> C[Checkpoint] --> E{Better, and spoils<br>no more words?}
    S[Sentences with<br>made-up mistakes] --> T
    E -->|yes| R[released]
    E -->|no| X[Not deployed]
    R --> F[Refine with your<br>own corrections] --> O[Your own model<br>only on your computer]
```

## Use it

    pip install -r ML/requirements.txt
    python ML/lexi.py download
    python ML/lexi.py train
    python ML/lexi.py deploy
    python ML/lexi.py eval

`train` goes on from the last checkpoint when it was stopped. `train --again` starts over. It takes about 2 minutes on a
large graphics card, about 40 on a processor. `bench` measures that on your computer. Learning from corrections:
[RLHF](RLHF/README.md).

**With more sentences:** the recipe `bert-tiny-tatoeba` learns from 100,000 sentences of [Tatoeba](texts/README.md) and our own.
**The model in the app comes from `bert-mini-tatoeba`**, after 8,000 steps:

    python ML/lexi.py --recipe bert-mini-tatoeba train
    python ML/lexi.py --recipe bert-mini-tatoeba deploy --after 8000

    python ML/lexi.py --recipe bert-tiny-tatoeba train
    python ML/lexi.py --recipe bert-tiny-tatoeba fair --checkpoint

`fair --all` compares every checkpoint, `--after 5000` takes one. `bert-tiny-tatoeba-2` trains shorter, and copies slips of real people from half of
the practice texts. The first recipe takes about 16 minutes on a large graphics card, the second 5. `bert-mini-tatoeba` is the same as the second with a
larger base model, and takes 6. None of them learns from a sentence that sets a gate or is in a test, nor from the 2,205 words that `fair` keeps out.

After `deploy`, build the app again and run `cargo test -p lexidrift-model`: it checks that Rust gives the same answers.

## How it works

- [The model](../docs/systems/model.md): what it reads, its shape, its score and its gate.
- [How it learns](../docs/systems/model-training.md): both workflows, step by step.

## Results

Tested 2026-12-29 on the made-up typing in `data/synthetic`, English, on sentences it was not trained on.

| | Mistakes fixed | Changed to a wrong word | Right words spoiled |
|---|---|---|---|
| Corrector without a model | 46 of 368 | 0 | 0 of 2728 |
| Simple fixer: the closest common word, if it is close enough | 194 of 368 | 25 | 0 of 2728 |
| First model, BERT-Tiny | 164 of 368 | 21 | 0 of 2728 |
| **Model in the app, BERT-Mini**, with the fixer, 2026-12-30 | 232 of 368 | 24 | 0 of 2728 |

`eval` prints them. Made-up mistakes say little about real ones: see [below](#on-mistakes-of-real-people). More on the first model:

| | Simple fixer | Model |
|---|---|---|
| Fixed, when this person never made that mistake before | 123 of 208 | 87 of 208 |
| Fixed, when the word is not in the training sentences | 74 of 112 | 15 of 112 |
| Changed, of right words that were hidden from the list | 210 of 784 | 4 of 784 |

The last row was measured on single words of the model's own list, without a sentence. The gate of the model is set to spare such words;
the simple fixer has no such rule. "0 of 2728" says little: only 16 of those words could be changed at all, and all 16 are "plums".

### On mistakes of real people

`python ML/lexi.py fair` compares on typos that the [English Web Treebank](texts/README.md) marks, with the right word. All ways may change
the same number of right words. Practice part, 2026-12-30:

| | Real mistakes fixed, of 260 | Changed to a wrong word | Right words changed, of 59,333 |
|---|---|---|---|
| Simple fixer: a close and common word | 89 | 19 | 59 |
| It, and counts of neighbouring words | 90 | 19 | 59 |
| It, and BERT-Tiny | 86 | 9 | 55 |
| It, and BERT-Mini | 107 | 9 | 59 |

These numbers are for trying things out: the settings were chosen on the same part. Another part, twice as big, was locked before
training and used once, on 2026-12-30:

| Locked part | Real mistakes fixed, of 497 | Changed to a wrong word | Right words changed, of 113,591 |
|---|---|---|---|
| Simple fixer | 162 | 26 | 139 |
| It, and BERT-Mini | 169 | 19 | 145 |

**So it is not shown that the model fixes more:** 1.4 in 100, and the 95% range is -1.4 to 4.5. That is why ML
stays off by default, and common typos are fixed without it. The model does find some real words in the wrong place, which the simple fixer never does: 16 of 248.
It is too often wrong to change those by itself, so the app only [suggests](../docs/systems/model.md#5-the-gate) them. This simple fixer is stronger than the one above,
because it also uses how common a word is. Needs Rust and an English word list on the computer, like the app.

**Deciding together does less harm.** A second locked test, on new texts, was run once on 2026-12-30 (`python ML/lexi.py proof`). The fixer and the model decide
together, instead of the fixer first. Harm is a right word that is changed, or a typo that becomes another wrong word:

| 175,466 right words and 33 misspelled ones | Harm | Misspelled words fixed |
|---|---|---|
| Fixer first, as in the app with ML off | 97 | 13 |
| Together, as in the app with ML on | 62 | 14 |

That is 36% less: 35 fewer, 95% range 21 to 51. Whether as many typos are fixed is not shown: 33 are too few.

The weak spot is still a word that the model never learned: of 839 such slips in the practice part, 386 are fixed together, and 728 by the fixer alone. The app suggests
what is held back.

How fast it is: [benchmarks](../docs/systems/benchmarks.md).

> [!WARNING]
> The first tables do not prove that it helps real people: the mistakes are made up. That test was also not blind. The first try spoiled
> 30 words there, all real words, and the gate was changed twice after seeing results. The locked part has now been seen too: the next fair
> test needs new texts.

It knows only English, and only the 21,721 words in its list. Names and rare words are mostly left alone, not always.

## Folders

| Path | What | In git |
|---|---|---|
| `recipes` | One file for each model: base, training, gate | yes |
| `lexidrift_ml` | The code | yes |
| `RLHF` | Learning from corrections | yes |
| `sentences-en.txt`, `mixed-up.txt` | Written for this project | yes |
| `texts` | Where texts of others come from, and [how to get them](texts/README.md) | yes, without the texts |
| `model/download` | The base model, checked by hash | no |
| `model/checkpoints` | Saved while training | no |
| `model/released` | The model for the app, with its version, test and hashes in `model.toml` | yes |

## The version

It stands in one place: `Cargo.toml` in the main folder. `deploy` writes it into `model.toml`, and a model with another
version is refused. For a new app version with the same model: `python ML/lexi.py deploy --stamp`.

## Another model later

| To change | Do |
|---|---|
| The base model, sizes, amounts | Copy a recipe and run with `--recipe <name>`. The base must be a BERT-like model with a `vocab.txt` |
| How it is trained | Add a function to `WAYS` in `lexidrift_ml/ways.py` and name it in the recipe |
| The kind of network | Add a class to `SHAPES` in `lexidrift_ml/model.py`, name it in the recipe, and add it to `crates/lexidrift-model` |

Every new model has to pass the same test to replace the old one.
