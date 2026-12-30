# The science behind LexiDrift

What research says, what LexiDrift does with it, and what nobody knows yet. How the numbers are worked out:
[method.md](method.md).

> [!IMPORTANT]
> LexiDrift shows typing patterns. It does not test for or diagnose dyslexia or ADHD.

The numbers, such as [1], are papers. Each has a short summary and a link in [references](references/README.md). We read
their **abstracts** (short summaries) only, not the full texts. Checked 2026-12-29.

## The two fields it stands on

**Applied psycholinguistics**: how people read, spell and write language. LexiDrift looks at:

- swapped, wrong, missing and extra letters
- spelling habits, such as `teh` for `the`
- the same person typing in two scripts, English and Arabic
- seeing a line compared with hearing it

**Computational HCI** (human-computer interaction): measuring what people do at a computer, and making the computer
adapt to them. LexiDrift measures:

- the time between keys
- drift to a nearby key. It knows which key was pressed, not where on the key the finger landed
- how sure it can be that a slip is a habit

It then adapts: it fixes or suggests a word, and one key takes that back or accepts it.

## Research LexiDrift builds on

| What was found | What LexiDrift does |
|---|---|
| Students with learning disorders made more wrong-letter mistakes than others. They also left out more letters in dictation, and typed slower when copying. [1] | Compares **See it** with **Hear it**, and counts wrong and missing letters apart |
| Many typing mistakes are one wrong, missing or extra letter, or two swapped. A 1964 method built on this found the right word for over 95% of such mistakes in its test. [2] | Sorts mistakes into these same kinds |
| Typists differ a lot. A study of 168,000 people found eight groups that differ in speed, accuracy and use of the fingers. [3] | Learns from one person only, not from an average |
| A tool that corrected Arabic text by people with dyslexia used the words around each mistake. When it made a change, 89% were right, and it found 43% of the mistakes. [4] | Treats Arabic as a full language. Does not look at the sentence yet |

## Does correction help?

| What was found | What LexiDrift does |
|---|---|
| With spellcheck on, students with dyslexia left almost no misspelled words. The texts were not better in other ways. [19] | Fixes spelling. Does not promise better writing |
| Students with dyslexia understood a dictated text better with autocorrect on. [20] | Can fix words while you type |
| Spelling tools can take attention and break the flow. [21] | **Suggest** is a switch you can turn off |
| Nearly 20% of the mistakes people with dyslexia make are real words, such as `form` for `from`. [13] | **Not built.** It leaves real words alone |
| A corrector that knew key positions and mistake patterns made typing more accurate, but slower. [24] | Its effect on speed is **not tested** |

## Easy to read

| What was found | What LexiDrift does |
|---|---|
| Plain letters without small strokes (sans serif) were easier to read than letters with them or slanted ones, for 97 people with and without dyslexia. [5] | Uses Verdana, a sans serif font |
| The OpenDyslexic font did not make reading faster or more accurate in a small study of children with dyslexia. [6] | Does not include it |
| Wider letter spacing helped children with dyslexia [7], and adults in a small study [8]. | **Not built.** Worth adding |
| Hearing text while reading helped understanding a little, over many studies. [9] | Reads the practice lines aloud |

## What we do not know

- **Does LexiDrift help?** Nobody has tested it with a group of people.
- The corrector was tested on made-up typing only. It fixed 53 of 156 mistyped words, changed 2 into another wrong
  word, and spoiled none of 1302 right words. Real typing may differ.
- Study [1] compared groups of students. It cannot say what is true for one person.
- We found no study of **typing** mistakes with ADHD. In dictation, children with ADHD symptoms made more spelling mistakes
  than others [17], but that says nothing about their typing.
- Do people with dyslexia learn to type more slowly? Two studies disagree. [11] [12]

## Adding a paper

The papers and the rules for adding one are in [references](references/README.md#adding-a-paper).
