# Slides, 2026-12-30: the model

Slides to share on why LexiDrift has a small ML model, how it learns, and what came out: `ml.pdf`. To change them, edit the
words in `ml.html`, then run:

```powershell
python make.py --preview
```

`make.py` uses the script and the look of [the first slides](../20261229/README.md). `_preview.png` shows all slides in one
picture; git ignores it.

| Slides | Where the facts come from |
|---|---|
| Shape and score | [The model](../../systems/model.md) |
| Training data and RLHF | [How the model learns](../../systems/model-training.md) |
| Times | [Benchmarks](../../systems/benchmarks.md) |
| Outcome | [Results](../../../ML/README.md#results) |

The `form` and `from` examples are tested in `crates/lexidrift-model/src/lib.rs`. The numbers are those of 2026-12-29. After new
training, change them here too.

## Charts

[charts/ml_results.embedded.html](charts/ml_results.embedded.html) is an interactive page with eight charts on the same model. It is
one file that loads nothing, so it opens with a double click. GitHub shows only its code: download it first, or put it on a web page.

| File in `charts` | What it is |
|---|---|
| `ml_results.html` | The page, without numbers. Change words and charts here |
| `ml_results.json` | The numbers. Made by `make.py --measure`, never by hand |
| `ml_results.embedded.html` | Both together. Made by `make.py` |

```powershell
python charts/make.py
```

`--measure` runs the model on the test again, in about a minute. It needs what [ML](../../../ML/README.md) needs, and the checkpoints
from training. It stops when the result is not the one in `ML/model/released/model.toml`. The times come from
[Benchmarks](../../systems/benchmarks.md).
