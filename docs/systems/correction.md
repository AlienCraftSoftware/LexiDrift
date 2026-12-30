# Correction

From a typed word to a fixed one, and how it learns from you. Everything happens on your computer.

```mermaid
flowchart TB
    subgraph typing["While you type: at every Space"]
        direction LR
        input["Input<br>teh"] --> candidates["Candidates<br>which words could it be?"]
        candidates --> gate["Safety gate<br>sure enough?"]
        gate --> output["Output<br>the"]
    end
    subgraph learning["Learning"]
        direction LR
        collection["Collection<br>rounds and your own fixes"] --> analysis["Analysis<br>compare and count"]
        analysis --> profile["Profile<br>your usual mistakes"]
    end
    typing -->|"you fix a word yourself"| learning
    learning -->|"what to look for"| typing
```

It is a loop: what you fix teaches it what to fix next time.

## The blocks

| Block | What happens | Code in `crates/lexidrift-core/src` |
|---|---|---|
| Input | The word before the cursor, when you press Space | `live.rs` |
| Candidates | First your own mistakes, then your letter habits, such as `d` for `b`. Then [common typos](#common-typos). If you turned on [the model](model.md), it decides on those together with the sentence | `correct.rs`, `live.rs`, and `typos.rs` in `crates/lexidrift-model/src` |
| Safety gate | Stops everything that is not sure enough. See below | `correct.rs`, `live.rs` |
| Output | The word is fixed, a spelling is suggested, or nothing happens | `live.rs` |
| Collection | Your practice rounds, and words you went back to and fixed | `record.rs`, `live.rs` |
| Analysis | Lays the typed text beside the right one and counts the differences | `align.rs`, `analyze.rs`, `map.rs` |
| Profile | Keeps only the mistakes that are habits | `profile.rs` |

The Windows keyboard only passes keys and text on to this code: [drivers/windows](../../drivers/windows/README.md).

## The safety gate

A wrong fix is worse than none. These rules are for your habits; common typos have [their own](#common-typos), and so has [the model](model.md#5-the-gate). A word
stays as you typed it when:

- it is a real word, even if another one was meant
- it holds digits or signs, like an address or a file name
- it is no known mistake of yours and starts with a capital, because it may be a name
- a letter habit leads to more than one real word
- you took this fix back with Backspace, until that program closes

A mistake must also come back often enough before it gets into the profile. The numbers:
[method.md](../science/method.md).

## Common typos

A misspelled word that is no habit of yours becomes the closest common word, such as `becuase` → `because`. It does not look
at the sentence, and it uses no machine learning. On by default; the switch is in the options.

- English only. A real word always stays.
- Closest: the fewest slips, where common slips count for less. A common word wins from a rare one. Too far away means no fix.
- Both the word list of LexiDrift and the one of your computer must know the new word.
- Words such as `dont` and `im` get their apostrophe back: `don't`, `I'm`.
- Backspace right after it brings your word back.
- With [the model](model.md#5-the-gate) on, the two decide together. That makes fewer wrong changes. What they hold back is still suggested.

In the [fair test](../../ML/README.md) it fixed 162 of 497 typos of real people and made another wrong word of 26. It also changed
139 of 113,591 right words, about 1 in 800: rare words that the lists do not know. Short forms such as `dont` were added later.

Other misspelled words are only **suggested**. They change when you press Tab.

## When it learns

| Mode | Fixes | Collects your own fixes |
|---|---|---|
| Off | no | no |
| Learning | no | yes |
| Assistive | yes | no |
| Both | yes | yes |

The modes that learn also count how much and how fast you type, and who fixed the mistakes (`usage.rs`). The app shows
that above your rounds in **All reports**. It uses the same measure, five characters for a word, but keeps the two apart:
a round has a right answer, everyday typing only has a word list.

Practice rounds are always collected. The app makes a new profile when it opens and after each round, so a fix you make
in another program counts from then on.

## The files

They are in the `LexiDrift` folder in your home folder.

| File | Holds | Written by |
|---|---|---|
| `sessions` | Your practice rounds, key by key | the app |
| `noticed.json` | Pairs such as `teh` and `the`, how often and on how many days. Never the text around them | the keyboard |
| `feedback.jsonl` | Fixes you took back, and which word was right. [When and what](model-training.md#refining-with-corrections-rlhf) | the keyboard, in the modes that learn |
| `speed.json` | How long things took, only as counts. [More](benchmarks.md#while-you-type) | the keyboard and the app |
| `model` | Your own refined model, if you made one | `ML/lexi.py refine` |
| `usage.json` | Numbers for each day: speed, misspelled words, and who fixed what. Never the text | the keyboard, in the modes that learn |
| `misspelled.json` | Misspelled words with a guess, only if you want that. Nothing learns from them yet | the keyboard, in the modes that learn |
| `profile.json` | What to fix | the app |
| `keyboard.json` | The mode and other choices | the app |
