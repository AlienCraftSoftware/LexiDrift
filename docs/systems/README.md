# How LexiDrift is built

One page for each system: what goes in, what comes out, and which code does it. Only what is built is described here.

| System | What it does |
|---|---|
| [Correction](correction.md) | Learns your mistakes and fixes them while you type |
| [The model](model.md) | A small network that chooses the word you meant. Off by default |
| [How the model learns](model-training.md) | Training, and refining with your corrections (RLHF) |
| [Benchmarks](benchmarks.md) | How fast it all is, and how that is measured while you type |

Why it works this way, and the numbers: [docs/science](../science/README.md).

## Adding a page

Start with a block diagram, then one table with the blocks and their files. Add the page to the list above.
