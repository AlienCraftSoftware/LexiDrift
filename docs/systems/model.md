# The model

A small network that chooses which word you meant, from the sentence before it. It is **off by default**, knows only
English, and runs on an ordinary processor. How it learns: [model-training.md](model-training.md). How fast it is:
[benchmarks.md](benchmarks.md).

```mermaid
flowchart LR
    T["Typed<br>teh"] --> C["Candidates<br>up to 12 words"]
    S["Words before<br>I saw"] --> R["Reader<br>BERT, 4 layers"]
    T --> R
    R -->|"how well each word<br>fits the gap"| A["Score"]
    C --> F["9 facts about<br>each slip"] --> L["Slip part<br>2 small layers"]
    L -->|"how likely<br>this slip is"| A
    A --> G{"Gate<br>clearly better?"}
    G -->|yes| O["the"]
    G -->|"a real word,<br>and much better"| H["only suggest"]
    G -->|no| K["leave teh alone"]
```

It can only pick one of the candidates, so it cannot invent a word. What you typed is always the first candidate.

## 1. Candidates

Up to 12 words: what was typed, then the 11 closest from the word list of the model (21,721 English words).

| A word is close when | Example |
|---|---|
| Both become equal by leaving out 1 letter on either side, or 2 in words of 5 letters or more | `becuse`, `because` |
| It has the same letters in another order | `form`, `from` |
| Both are on one line of `ML/mixed-up.txt` | words that sound alike |

They are sorted by **distance + 0.12 × ln(place in the word list)**, so common words win a tie. Distance adds up the slips:

| Slip | Costs |
|---|---|
| Two letters swapped | 0.6 |
| A letter pressed twice | 0.6 |
| A key beside the right one | 0.7 |
| A letter missing | 0.8 |
| Another wrong or extra letter | 1.0 |

## 2. What it reads

At most 48 word pieces, in one line:

    [CLS] i saw [MASK] [SEP] te ##h [SEP]

`[MASK]` is the gap where the word belongs. The typed word comes after it, at most 8 pieces. When there is too
much text, its beginning is left out. The keyboard passes on at most 64 characters from before the cursor; on the made-up test that
gives the same result as whole sentences. In training it sometimes also sees the next word; while you type there is none yet.

## 3. The network

The base is [BERT-Mini](https://huggingface.co/google/bert_uncased_L-4_H-256_A-4) by Google (Apache 2.0).

| Part | Shape | Numbers |
|---|---|---|
| Word pieces, places, and part 1 or 2 | 30,522 × 256, 512 × 256, 2 × 256, and a norm | 7,945,728 |
| Layer 1: attention with 4 heads, then 256 → 1,024 → 256 | 256 wide, GELU | 789,760 |
| Layers 2, 3 and 4: the same | | 2,369,280 |
| Filling the gap | 256 → 256, a norm, then compared with all 30,522 pieces | 96,826 |
| Slip part | 9 → 32 → 1, GELU | 353 |
| Trust, and the score of an unknown word | 2 single numbers | 2 |
| **Together** | | **11,201,949** |

The file holds 16 bits for each number: 22.4 MB. The app turns them into 32 bits when it loads.

The table of word pieces is used twice, at the start and at the gap, and saved once.

**The 9 facts about a slip**, for each candidate:

1. It is what was typed
2. What was typed is in the word list
3. It is what was typed, and not in the word list
4. The distance
5. How common it is: ln(place) / 10, or 1.2 when it is not in the list
6. The same first letter
7. The same letters in any order
8. How much longer it is, in letters / 3
9. How long the typed word is, up to 12 letters / 12

## 4. The score

    score = trust × ln(chance that the word fits the gap) + slip part(9 facts)

The sentence is read **once** for all 12 candidates. That is why it is fast.

## 5. The gate

`better` = the score of the best other word − the score of what was typed.

| What was typed | It is changed when |
|---|---|
| Not a word | [Common typos](correction.md#common-typos) and the model decide together: closeness + half of `better` is over -1.411 |
| A real word, to the computer or to the model | `better` is over 1.0, **and** this person typed it for that same word at least twice before |

Closeness is what common typos use too: 0 or less, and lower for more slips and for rarer words. In a locked test, on 257 new texts, this made 62 harmful
changes instead of the 97 of common typos alone. See [the results](../../ML/README.md#on-mistakes-of-real-people). Words such as `dont` get their apostrophe back without the
model.

It has a price: when the word you meant is one that the model never learned, it is fixed less often. In our practice test with such words, 386 of 839 instead of 728.
So what common typos would have changed is then still **suggested**.

Any other real word is never changed. When `better` is over 6.26, the other word is **suggested**, such as `than` for `then`, and Tab takes
it. In texts of real people about 1 in 3 of these suggestions was right: 14 of 40, in 59,334 words with 129 such mistakes. So it
finds only a few of them, and seldom bothers. The limit was chosen on those same texts.

The numbers stand in `ML/model/released/model.toml` and are set anew for each model. Then the
[same rules as always](correction.md#the-safety-gate) apply, and the word list of the computer has to know the new word too.

## In the app

```mermaid
sequenceDiagram
    participant P as Any program
    participant K as Keyboard
    participant A as LexiDrift app
    P->>K: Space after "teh"
    K->>K: One of your habits? Then fix it, done
    K->>A: The words before, and "teh"
    A->>A: Model, about 4 ms
    A-->>K: Change it to "the", suggest it, or leave it
    K-->>P: "the "
```

- The model is loaded **once**, in the app, not in every program you type in. The app has to be open, also when it is only by
  the clock. When it is closed or needs more than 40 ms, your habits and common typos still work and nothing waits.
- They talk over a named pipe. Other computers cannot reach it, and the keyboard checks that the other end belongs to the
  same sign-in. Nothing that passes is saved.
- Assistive and Both fix with it. Learning only suggests it, when **Suggest** is on.
- A word with a capital is only looked at when it starts a sentence: it may be a name.
- A word whose fix you took back is not asked about again until that program closes.

| Block | Code |
|---|---|
| Candidates and facts | `crates/lexidrift-model/src/words.rs`, `ML/lexidrift_ml/words.py` |
| Cutting text into pieces | `crates/lexidrift-model/src/pieces.rs` |
| The network | `crates/lexidrift-model/src/network.rs`, `ML/lexidrift_ml/model.py` |
| The gate | `crates/lexidrift-model/src/lib.rs`, `ML/lexidrift_ml/evaluate.py` |
| When to ask | `crates/lexidrift-core/src/live.rs` |
| The pipe | `crates/lexidrift-link` |
| Loading it, and answering | `crates/lexidrift-desktop/src/app/model.rs` |

The network is written twice: in Python to train, in Rust to use. Each deployed model brings `check.json`, 350 words with their
candidates and scores from Python. A Rust test compares them and fails when one score is off by 0.01.

## What it cannot do

- Only English. Names and rare words are mostly left alone, not always.
- On typos of real people it is not shown to fix more than common typos alone. What it does is make fewer wrong changes. See [the results](../../ML/README.md#results).
