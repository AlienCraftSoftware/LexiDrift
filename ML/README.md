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

After `deploy`, build the app again and run `cargo test -p lexidrift-model`: it checks that Rust gives the same answers.

## How it works

- [The model](../docs/systems/model.md): what it reads, its shape, its score and its gate.
- [How it learns](../docs/systems/model-training.md): both workflows, step by step.

## Results

Tested 2026-12-29 on the made-up typing in `data/synthetic`, English, on sentences it was not trained on.

| | Mistakes fixed | Changed to a wrong word | Right words spoiled |
|---|---|---|---|
| Corrector without a model | 46 of 368 | 0 | 0 of 2728 |
| With this model | 164 of 368 | 21 | 0 of 2728 |

How fast it is: [benchmarks](../docs/systems/benchmarks.md).

> [!WARNING]
> This does not prove that it helps real people: the mistakes are made up. The test was also not blind. The first try spoiled
> 30 words there, all real words, and the gate was changed twice after seeing results. A fair answer needs new, real
> sentences.

It knows only English, and only the 21,721 words in its list. Names and rare words are mostly left alone, not always.

## Folders

| Path | What | In git |
|---|---|---|
| `recipes` | One file for each model: base, training, gate | yes |
| `lexidrift_ml` | The code | yes |
| `RLHF` | Learning from corrections | yes |
| `sentences-en.txt`, `mixed-up.txt` | Written for this project | yes |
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
