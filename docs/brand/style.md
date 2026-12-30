# LexiDrift style

Calm, warm and easy to read. One strong colour: the coral from the logo.

For anything with the LexiDrift name on it: web pages, documents, pictures, and new screens.

## Colours

| Role | Light: warm paper | Dark: calm charcoal | Use it for |
|---|---|---|---|
| `bg` | `#F7F3EC` | `#141312` | The page |
| `surface` | `#EFE9DF` | `#1E1C1A` | Cards, panels, quiet buttons |
| `ink` | `#1E1B18` | `#EFEAE2` | All reading text |
| `accent` | `#B83B1E` | `#FF886B` | Main button, links, focus ring, chosen item |
| `on-accent` | `#FFFDF9` | `#19110E` | Text on `accent` |
| `accent-soft` | `#F7DDD5` | `#3A211B` | Highlight behind a word, such as one just corrected |
| `accent-base` | `#E65938` | `#E65938` | Logo and large decoration only |

## Rules

1. **No pure white or pure black.** Not for backgrounds, not for text. They glare. The one exception is the
   High Contrast theme in the app, for people who need the strongest difference.
2. **Reading text is `ink`.** Coral is for things to press or notice, never for a paragraph.
3. **One coral button on a screen**: the next step. Everything else stays quiet.
4. **A button is filled with `accent`, not `accent-base`.** The logo coral is too light behind small text.
5. **On `accent-soft`, write in `ink`.** In light mode, `accent` text there is just too faint.
6. **Coral does not mean "wrong".** It is close to red, so a mistake also needs a word or a sign, never colour alone.
7. **Say it with words too.** Someone who cannot see the colour must miss nothing.
8. **`surface` and `bg` are nearly the same.** Where an edge matters, draw a line; do not count on the fill.

## Contrast

Measured with the WCAG formula. Small text needs 4.5. Large text, edges and focus rings need 3.

| Pair | Light | Dark |
|---|---|---|
| `ink` on `bg` | 15.5 | 15.5 |
| `ink` on `surface` | 14.2 | 14.2 |
| `ink` on `accent-soft` | 13.3 | 12.4 |
| `accent` on `bg` | 5.2 | 7.9 |
| `accent` on `surface` | 4.7 | 7.3 |
| `accent` on `accent-soft` | **4.4, large text only** | 6.4 |
| `on-accent` on `accent` | 5.6 | 8.0 |
| `accent-base` on `bg` | **3.3, large only** | 5.2 |
| `accent-base` on `surface` | **3.0, just under: decoration only** | 4.7 |

Changed a colour? Measure again and update this table.

## Text and layout

- Large type, short lines, room between lines. Text starts at one side; never stretch it to both edges.
- One idea in a sentence. Everyday words. The answer first.
- No long text in capitals or italics.
- Nothing blinks or moves on its own.
- Arabic and other right-to-left languages run from the right.

## Logo

Files are in [logo](logo/). Use `logo-face` at 48 pixels and smaller; the whole picture is unreadable there.
Do not recolour or stretch it. The files are made by `tools/logo`.

## Banner

`banner/light.jpeg` and `banner/dark.jpeg`, for the top of a page. Show the one that suits the reader's mode.

## Names in code

On the web, write each role as `--ld-` and its name: `--ld-bg`, `--ld-accent-soft`. Follow the system's light or
dark setting until the user picks one.

The desktop app opens in this palette, called Coral, and has 8 other themes. All are in
`crates/lexidrift-core/src/theme`, where a test compares Coral with the table above.
