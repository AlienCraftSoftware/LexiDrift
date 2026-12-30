# How the model learns

Two workflows. **Training** makes the model that comes with the app. **Refining** adapts it to one person, from their
corrections (RLHF). Both train on a graphics card when there is one and on the processor when not. The result is the same kind
of file, and the app runs it on the processor. What the model looks like: [model.md](model.md).

| | Training | Refining |
|---|---|---|
| Learns from | Right sentences with made-up mistakes | One person's own corrections |
| Starts from | BERT-Mini | The model that came with the app |
| Result | `ML/model/released`, in git | The person's data folder, never in git |
| Who runs it | A developer | By hand, for now. The app does not start it |

## Training

```mermaid
flowchart TB
    D["1 download<br>BERT-Mini, checked by hash"] --> M
    S["2 sentences<br>split in three"] --> M["3 make examples<br>new mistakes every time"]
    M --> T["4 train<br>10,000 steps of 128"]
    T --> C["checkpoint<br>every 1,000 steps"]
    C -.->|"stopped? goes on here"| T
    C --> G["5 set the gate<br>on sentences it never saw"]
    G --> E{"6 final test:<br>fixes more, spoils no more?"}
    E -->|yes| R["7 released<br>with version, test and hashes"]
    E -->|no| X["not deployed"]
    R --> B["built into the app"]
```

    python ML/lexi.py texts
    python ML/lexi.py --recipe bert-mini-tatoeba download
    python ML/lexi.py --recipe bert-mini-tatoeba train
    python ML/lexi.py --recipe bert-mini-tatoeba deploy --after 8000

**1. Download.** The exact version and the hash of every file stand in `ML/recipes/bert-mini-tatoeba.toml`. Another file is refused.

**2. Sentences.** From `data/synthetic/en.tsv` and `ML/sentences-en.txt`. 100,000 from
[Tatoeba](../../ML/texts/README.md) are added to the learning part. No sentence is in two parts:

| Part | For |
|---|---|
| Learning | 4 of 5 learning sentences, and all of `sentences-en.txt` |
| Checking | 1 of 5 learning sentences. Only sets the gate |
| Test | The test sentences. Only for the final test |

**3. Examples.** Made on the spot, so the model hardly ever sees the same one twice:

| | How often |
|---|---|
| The word is typed wrong | 50% |
| ...of those with words before it: as another real word | 25% |
| The word comes without a sentence | 35% |
| It also sees the next word | 30% |
| A right word that the word list is made to forget, to learn to leave names alone | 10% |

A made-up slip is: two letters swapped 30%, a letter missing 20%, a letter doubled 15%, a key beside it 20%, a wrong vowel 5%,
letters that sound or look alike 10%. Half of the time it is
instead one of 109 slips that real people made, from [marked typos](../../ML/texts/README.md).

**4. Train.** The loss is cross-entropy over the candidates: the right word should get the highest score. All numbers of the
network are trained, also those of BERT.

| Setting | Value |
|---|---|
| Method | AdamW, weight decay 0.01 |
| Rate | Up to 0.0001 in 100 steps, then slowly down to 5% of that |
| Longest step | Gradients are cut at length 1.0 |
| Amount | 10,000 steps × 128 = 1,280,000 examples. The app has the one after 8,000, which did best on [typos of real people](../../ML/README.md#on-mistakes-of-real-people) |

**5. Set the gate.** The lowest value for which all of this holds on the checking sentences:

- at least 90% of the changed words become the right word
- at most 1% of right words outside the list are changed
- no right word in the checking sentences is spoiled

**6. Final test.** On what is really shipped, with 16 bits for each number. It has to fix more than the corrector without a model,
and may not spoil more right words.

**7. Released.** `model.toml` gets the version of the app from `Cargo.toml`, the test and the hashes. `check.json` gets the
answers that the Rust code must repeat.

## Refining with corrections (RLHF)

```mermaid
flowchart TB
    Y["You type teh"] --> K["Keyboard makes it<br>ten"]
    K --> U["You press Backspace<br>and type the"]
    U --> F["1 saved: typed teh,<br>right the, refused ten"]
    F --> N{"2 at least 20<br>different ones?"}
    N -->|no| W["wait"]
    N -->|yes| H["3 one in four<br>is kept apart"]
    H --> T["4 train 300 steps<br>half yours, half general"]
    T --> E{"5 better on those<br>kept apart?"}
    E -->|yes| O["6 your own model"]
    E -->|no| X["thrown away"]
    O --> K
```

    python ML/lexi.py refine --data <folder>

**1. What is saved.** Only in Learning and Both, in `feedback.jsonl` in the data folder:

| What happened | Saved |
|---|---|
| You took a fix back, then kept your word or typed another real one | always |
| You replaced a real word by another one, such as `form` by `from` | when ML is chosen |
| You fixed a word that is no word | in `noticed.json`; here too when the words before are kept |

    {"lang": "en", "before": "see you", "typed": "teh", "right": "the", "refused": "ten"}

`before` is saved only when **Words around a correction** is switched on. It starts off, and keeps at most 64
characters. Without it the model learns the word pair,
but not the sentence.

**2. Enough?** It needs 20 different corrections. Fewer would teach it chance.

**3. Kept apart.** One in four is never trained on. It shows whether the new model really got better.

**4. Train.** Always from the model that came with the app and with all corrections, so errors cannot pile up. In each batch 64
examples are yours and 64 are general, so that it does not forget. The rate is 0.00003, for 300 steps.

    loss = cross-entropy(right word) + softplus(score of refused − score of right + 1)

The second part asks that the right word clearly beats the one you refused.

> [!NOTE]
> Is this RLHF? It learns from human feedback. The usual RLHF first trains a second model to guess what people like. Here you
> already gave the right answer, so the model learns from it directly, close to a method called DPO. That is simpler, and works
> with far fewer corrections.

**5. Better?** It gets its own gate, set as above. It is kept only when all of this holds:

- more right on your corrections that were kept apart, counting spoiled words against it
- no more right words spoiled, in yours or in general text
- still at least 97% as many general mistakes fixed

**6. Your own model.** Saved as `model/1`, `model/2` and so on in the data folder; `current.txt` says which one is used. The app
takes it the next time ML is switched on or the app starts. A damaged one, or one for another version, is skipped and the built-in
one is used.

    python ML/lexi.py back --data <folder>
    python ML/lexi.py forget --data <folder>

`back` returns to the one before, `forget` deletes them all. **Delete what the keyboard collected** in the options does too.

> [!IMPORTANT]
> A refined model can give away your words. `refine` refuses to write into the repo.

### Something works without refining too

A real word is only changed when you typed it for that same word at least twice before. The app reads that from the saved
corrections itself, so it counts right after the second time.

### Not shown yet

That refining helps. Six made-up people tried it on 2026-12-29: four gave too few corrections, and for two the new model was no
better, so it was thrown away.

## Changing it

A recipe in `ML/recipes` decides the base model, sizes, amounts, the way of training and the gate. See
[ML](../../ML/README.md#another-model-later). For another kind of network, `crates/lexidrift-model` has to learn it too; until then
the app refuses such a model.
