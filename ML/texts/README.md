# Texts of others

    python ML/lexi.py texts

downloads what [sources.toml](sources.toml) names into `data/download`, and stops when a file is not exactly the named one
(SHA-256). Git ignores the texts. **The released model has not been trained on them.**

| Name | What | For | Sentences | Licence |
|---|---|---|---|---|
| `tatoeba` | Everyday sentences from [Tatoeba](https://tatoeba.org/en/downloads), file of 2026-12-26 | Training | 2,044,152 | [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/) |
| `ewt` | [English Web Treebank](https://github.com/UniversalDependencies/UD_English-EWT) r2.19: blogs, forums, emails, reviews, answers | Testing | 16,622 | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) |

A third one, `gum`, stands in [proof-sources.toml](proof-sources.toml): [English GUM](https://github.com/UniversalDependencies/UD_English-GUM) r2.19, letters, talks, news,
fiction and more, [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Not for commercial use, so **only for testing**.

All licences ask to name the source: use the `credit` line. 149 of the treebank's sentences are in Tatoeba too, not counting capitals and signs,
so leave those out of a test.

> [!WARNING]
> Tatoeba replaces its file every Saturday. **Keep a copy of `eng_sentences.tsv.bz2`** (25 MB): only that brings back the same
> training. Put it back in `data/download/tatoeba` and the script checks it.

To take a newer one: move the old files away, then `python ML/lexi.py texts --new tatoeba`. That writes the new date and SHA-256
into `sources.toml`. Results made with the old text do not count for the new one.
