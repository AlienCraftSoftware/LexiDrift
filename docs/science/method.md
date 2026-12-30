# How LexiDrift works out its numbers

## Finding the mistakes

The typed line is laid beside the right one, letter by letter. Each difference gets one kind: wrong letter, missing,
extra, doubled, swapped, wrong capital, or a skipped word. Mistakes you erased count too, because they show habits.

## One slip or a habit?

Everybody slips. So LexiDrift does not trust a simple percentage: 4 out of 4 is a much weaker sign than 100 out of
100. It uses the **Wilson score interval** (1927), the range the true rate probably lies in, and takes the **low end**.

| Seen | Simple rate | Low end |
|---|---|---|
| 3 of 3 | 100% | 44% |
| 4 of 4 | 100% | 51% |
| 10 of 10 | 100% | 72% |

A word is corrected when the low end is at least 50% **and** the mistake came back in another round or on another
day. That is why it takes 4 times: 3 is not enough.

A **letter habit**, such as `d` for `b`, counts after 3 times in at least two rounds, when the low end is at least 1%.
It corrects a word only when exactly one real word fits.

These limits are our own choices, not research results.

## Words it leaves alone

- Real words. `strait` may be meant, and only the sentence could tell.
- A mistake that has stood for different words.
- Any word, when there is no word list for the language.

## Testing itself

Your rounds are cut into parts, up to 10, in the order you typed them. Each part is corrected using only what was
learned **before** it, so it never sees the answers first. The number to keep at zero is right words changed.

## Colours

Contrast follows WCAG, the web's accessibility standard: at least 7 to 1 for the main text, and 4.5 to 1 for small
text. High Contrast uses 7 to 1 for small text too.

## Source

Wilson (1927). *Probable Inference, the Law of Succession, and Statistical Inference.* Journal of the American
Statistical Association. [doi](https://doi.org/10.1080/01621459.1927.10502953)

The code: `stats.rs`, `align.rs`, `profile.rs` and `theme/` in `crates/lexidrift-core/src`.
