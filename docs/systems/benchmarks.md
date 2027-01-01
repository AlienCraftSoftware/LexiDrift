# Benchmarks

Measured on 2026-12-29, and using the model on 2026-12-30, on Windows 10, with an AMD Ryzen 9 7900X (12 cores) and an NVIDIA RTX 4090. A slower computer needs
longer; none was tried.

## Using the model

In Rust, on the processor, one thread, no graphics card. 3,096 words of the made-up test sentences.

| Part | Middle | 95 of 100 within | Slowest |
|---|---|---|---|
| The model, one word | 4.3 ms | 7.3 ms | 10.9 ms |
| Asking the app over the pipe, without the model | 1.5 ms | 2.0 ms | 2.5 ms |
| **Asking the app, with the model** | **5.2 ms** | **8.7 ms** | **13.5 ms** |
| Loading the model, once | 90 ms | 135 ms | 157 ms |
| The simple rule, one misspelled word, measured on 2026-12-31 | 0.15 ms | 0.3 ms | 0.7 ms |

The simple rule was timed on the 368 mistakes in them. It needs 6 to 8 ms for the first word, because it reads its word list then. On typos of real people it
needed 0.24 ms in the middle and 0.94 ms at most.

The keyboard waits at most 40 ms. The same model in Python needs 16 to 26 ms for a word.

Rust gives the same result as Python: 232 of 368 mistakes fixed, 24 changed to a wrong word, 0 of 2,728 right words spoiled. What
that does and does not prove: [ML](../../ML/README.md#results).

    cargo run --release -p lexidrift-bench

## Training

The recipe `bert-tiny`. The model in the app, `bert-mini-tatoeba`, took 316 seconds for 10,000 steps on the RTX 4090.

| | RTX 4090 | Processor, 12 threads |
|---|---|---|
| Steps a second | 34 | 1.7 |
| Without making the examples, which the processor does | 52 | 1.8 |
| All 4,000 steps | about 2 minutes | about 40 minutes, worked out from 20 steps |
| Words a second when testing, 256 at once | 24,000 | 930 |

    python ML/lexi.py bench

## While you type

LexiDrift also measures itself in daily use, and shows it in **All reports**:

| Part | What is timed |
|---|---|
| The keyboard | Everything at a Space, with waiting for the model |
| Asking the app | The question and the answer. Questions without an answer are counted apart |
| The model | One word |
| The app | Starting, and learning from your rounds |

The keyboard can run for months, so nothing may pile up. It keeps **no single times**, only twelve counters for each part and day:
how many took under 0.25 ms, under 0.5 ms, under 1 ms, and so on, up to over 256 ms. That is why the screen says "under 2 ms" and
not "1.3 ms".

| | |
|---|---|
| In memory | A few hundred bytes for a day |
| On disk | `speed.json`, under 15 KB. After 30 days the oldest day is dropped |
| Written | At most every 20 seconds while you type, and when you leave a program |
| Saved | Only in Learning and Both. The app's own start and learning always |

Code: `crates/lexidrift-core/src/speed.rs`. No text is in it, and the options delete it with the rest.
