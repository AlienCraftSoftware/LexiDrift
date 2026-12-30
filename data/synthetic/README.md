# Made-up typing

Right sentences, and how six **made-up** people would type them. Nothing here was typed by a real person. Use it to try
changes to the correction.

| File | Language | Lines | Without a mistake | Mistakes fixed in the test part | Right words spoiled |
|---|---|---|---|---|---|
| [en.tsv](en.tsv) | English | 1908 | 759 | 46 of 368 | 0 of 2728 |
| [ar.tsv](ar.tsv) | Arabic | 918 | 432 | 0 of 130 | 0 of 1022 |

The last two columns are today's corrector (2026-12-29, with the word lists of Windows).

> [!WARNING]
> Good results here do not prove that it helps real people. The mistakes follow rules we chose, so this can only show
> that something is broken, or better than before.

## The columns

Separated by tabs, saved as UTF-8.

| Column | Example | What |
|---|---|---|
| `person` | `swaps` | Who typed it |
| `part` | `learn` or `test` | Learn from one, try on the other. No sentence is in both |
| `typed` | `Teh dog ran.` | With the mistakes |
| `meant` | `The dog ran.` | Without |
| `mistakes` | `Teh>The swapped habit` | Typed, meant, kind, and `habit` or `slip`. Several are separated by `; ` |

`typed` and `meant` always have the same number of words.

## The people

| Person | Mostly |
|---|---|
| `fast_fingers` | Hits the key next to it, or a letter twice |
| `swaps` | Swaps two letters: `agian` |
| `leaves_out` | Leaves a letter out |
| `look_alikes` | Takes a letter that looks alike: `b` and `d`, or two Arabic letters with other dots |
| `sound_alikes` | Writes what it sounds like: `ie` and `ei` |
| `mixes_words` | Types another real word: `form` for `from` |

These are typing patterns, not kinds of people, and no diagnosis.

About 1 in 5 words is hard for a person. It goes wrong 7 out of 10 times, always in the same way: a **habit**. Any other
word goes wrong 3 in 200 times: a **slip**. We chose these numbers; they are not measured.

## Its limits

- The corrector never changes real words, so it misses almost everything `mixes_words` does.
- It needs a mistake 4 times before it fixes it. In so few sentences, most Arabic words do not come back that often.
- No missing or extra spaces, no skipped words, no timing.
- The Arabic sentences have not been checked by a fluent reader.

## Make it again

    cargo run -p lexidrift-synthetic

Never edit the `.tsv` files here: a test compares them with the tool. The sentences are the practice texts of the app and
those in `tools/synthetic/texts`. All were written for this project.
