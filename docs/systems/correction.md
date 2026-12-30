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
| Candidates | First your own mistakes, then your letter habits, such as `d` for `b` | `correct.rs` |
| Safety gate | Stops everything that is not sure enough. See below | `correct.rs`, `live.rs` |
| Output | The word is fixed, a spelling is suggested, or nothing happens | `live.rs` |
| Collection | Your practice rounds, and words you went back to and fixed | `record.rs`, `live.rs` |
| Analysis | Lays the typed text beside the right one and counts the differences | `align.rs`, `analyze.rs`, `map.rs` |
| Profile | Keeps only the mistakes that are habits | `profile.rs` |

The Windows keyboard only passes keys and text on to this code: [drivers/windows](../../drivers/windows/README.md).

## The safety gate

A wrong fix is worse than none. So a word stays as you typed it when:

- it is a real word, even if another one was meant
- it holds digits or signs, like an address or a file name
- it is no known mistake of yours and starts with a capital, because it may be a name
- a letter habit leads to more than one real word
- you took this fix back with Backspace, until that program closes

A mistake must also come back often enough before it gets into the profile. The numbers:
[method.md](../science/method.md).

Other misspelled words are only **suggested**. They change when you press Tab.

## When it learns

| Mode | Fixes | Collects your own fixes |
|---|---|---|
| Off | no | no |
| Learning | no | yes |
| Assistive | yes | no |
| Both | yes | yes |

Practice rounds are always collected. The app makes a new profile when it opens and after each round, so a fix you make
in another program counts from then on.

## The files

They are in the `LexiDrift` folder in your home folder.

| File | Holds | Written by |
|---|---|---|
| `sessions` | Your practice rounds, key by key | the app |
| `noticed.json` | Pairs such as `teh` and `the`, how often and on how many days. Never the text around them | the keyboard |
| `profile.json` | What to fix | the app |
| `keyboard.json` | The mode and other choices | the app |
