# Project Journal

Newest entry first.

## 2026-12-29 - Step 4: Windows keyboard, spelling, High Contrast and the how-to

Built, **not installed**: adding it to Windows needs the owner and an administrator. Decisions:

- `drivers/<system>/` holds one folder per system. The thinking stays in the core (`live.rs`, `keyboard.rs`), so the
  next driver only passes on keys and text.
- It is a Windows text service, not a key logger: it reads only the text around the cursor, when Space or Backspace
  is pressed.
- **Spelling is only suggested.** Windows' own list comes first, `spellbook` with the person's Hunspell files second.
  Only proven habits are fixed without asking.
- Coral is the first theme. High Contrast was added, light and dark, with thick edges instead of colour alone.
- `docs/howto/` is made by `lexidrift-readme`: 23 languages share 8 pictures (about 300 KB) of simulated typing.

A `\` in a catalogue must be written twice; a wrong row is skipped without a word and English shows instead. A test
now catches it.

Tested with real Edit and RichEdit boxes: fix, undo, Tab, Learning, skipped programs, passwords. Not tested: the
installed keyboard, browsers, Word, Store apps, terminals. 32-bit programs are not covered.
Accessibility gaps, from iced 0.14: no screen reader support, and Tab does not reach buttons.

## 2026-12-29 - Step 3: the corrector and profile.json

`core/profile.rs` learns, `core/correct.rs` corrects, and `correct.cmd` runs it on any text. The app writes
`profile.json` when it opens and after each round. The rules are in the README. Decisions:

- **A real word is never changed.** The practice texts are far too few words to know what is real, so the
  computer's own spelling list decides (`lexidrift-words`). Without a list, nothing is corrected.
- Windows accepts `teh` as a word, so that one is listed as an exception.
- **Tested on typing it had not seen**, simulated, with the Windows list: 53 of 156 mistyped words fixed, 2 changed
  into another wrong word, 0 of 1302 right words changed. Most of the rest were random slips or real words.
- No real person's habits have been learned yet: that needs several rounds.

## 2026-12-29 - Our own header, with language and theme

Laid out as in NoteCraft and rebuilt for iced: logo, name, language, theme and the window's buttons in one strip.
Windows draws no frame, so `app/frame.rs` moves, resizes, maximizes and closes the window, and
`screens/header.rs` draws it. The language and theme rows left the start screen. The logo is the window icon too.
Opening a menu pauses the line being typed, so menu time never counts as typing time. Escape closes only the menu.

Checked in the real window: maximize, restore, and that Windows treats it as resizable and snappable.
Not checked: dragging, edge resizing, double-click and the window's buttons with a real mouse.

## 2026-12-29 - Brand style and the ld-style skill

`docs/brand/style.md` holds the owner's coral palette and the rules for it. Measured before writing: in light mode
the coral text on its soft tint (4.4) and the logo coral on a card (2.97) fall just short, so the guide limits them.
`.claude/skills/ld-style` points to the guide and repeats none of it. The app does not have this palette yet.

## 2026-12-29 - Translations, and correct keys a second

**Translations**, set up as in NoteCraft: `i18n/<language>.tsv`, stable ids, `craft-i18n` for plurals, numbers
and text direction. That library needs Rust 1.95, so the workspace now does too. The app is in English and
Arabic; the other 21 languages have the product texts only, used in `docs/readme`. All translations were written
by a machine and no fluent reader has checked them.

- The core no longer builds sentences. `lexidrift-i18n` does, for every interface. `map.json` stays in English.
- `tools/readme` writes the top of `README.md` and the other languages' pages; a test fails when they are old.
- Tests also fail on a missing place such as `{word}`, an unused text, or words written straight into a screen.
- Arabic sentences made only of filled places were laid out from the left, which swapped their parts. Fixed with
  a right-to-left mark. Still open: in Arabic the screens are not mirrored; only the text runs from the right.

**Correct keys a second** on the start and results screens: letters right first time, divided by the time from
the first key to the last, fixing included. Worked out from saved key times, so older rounds have it too.

**Fixed:** "right first time" on the results screen counted a skipped word as one wrong letter, so it was too
high. It now counts every letter of the word, as the start screen did.

## 2026-12-29 - run.cmd and .gitignore

`run.cmd` builds if needed and starts the app; it stays open with the reason when the build fails.
`.gitignore` now also covers typing data (`/data/`, `/LexiDrift/`, `*.jsonl`), secrets and personal settings.

## 2026-12-29 - Logo files, 14 themes, and a modular desktop app

**Logo.** `tools/logo` makes everything in `docs/brand/logo` from `source.jpeg`: `cargo run --release -p
lexidrift-logo`. There are two drawings, the whole picture and the face alone, because the whole picture is
not readable at 48 pixels and below. Pixels up to 1024 come from the source; 2048 is drawn from the vector.
Grey fur first traced as orange specks, since orange lies between ink and cream; `vector.rs` now allows orange
only for colourful pixels.

**Themes.** Adapted from NoteCraft (`THIRD_PARTY.md`): light and dark, each with an accent, and contrast
enforced where the colours are made. They live in `lexidrift-core/src/theme` so mobile and web can use them.
Cream is LexiDrift's own and stays the standard. Unlike NoteCraft, mode and accent are separate choices.

**Structure.** Screens are built only from the parts in `ui/`; one file per screen in `screens/`; app state is
split by job in `app/`. No colour is named outside the core's `tokens.rs`.

**Checked.** `tests/theme.rs` checks 18 colour pairs in all 14 themes. All four screens were looked at in the
real window in all 14, one of them in Arabic. A test (`iced_test`) presses the real theme, map and home buttons.
Mouse messages posted to the window from outside do nothing, so they cannot be used to test clicks.

**Not checked.** "Same as Windows" while Windows is dark or changes: only a unit test covers it.

## 2026-12-29 - Step 2: the mistake map

`lexidrift-core/src/map.rs` builds the map from the sessions; the desktop app shows it (button or M) and writes
`map.json` with the numbers and the graph for every keyboard. Nothing in it is typed by hand or kept: it is
rebuilt each time.

**How it stays honest.** Every count has its number of tries. "Keeps happening" needs 3 times, 2 rounds and a
likely rate of at least 1%. Comparisons need enough lines, compare like with like, and must be 3 standard
errors apart. These limits were chosen, not fitted to real people.

**Checked.** Only on a simulated typist (`tests/typist`), as no real sessions existed. It finds the planted
habits (the as teh, b as d, a slow q, dropped last letters). On plain noise it made 2 false claims in 700
comparisons. Both map screens were looked at in the real window.

**Found on the way.** Middle letters were counted as first letters, so "place in the word" never had a result;
seen on screen, not by a test. Tests now cover it. A forgotten word is now one mistake, not many letters.

**Not checked.** Scrolling and clicking the map by hand. Whether the limits suit a real person's typing.

**Next.** Step 3, the corrector. It needs real sessions.

## 2026-12-29 - Step 1: the typing test

Built `lexidrift-core` and the Windows app. Rounds mix paragraphs, words and random letters with seeing,
hearing or both, always choosing the least practised mix. English US and Arabic 101 layouts.

**Checked.** Unit and end-to-end tests pass; the core builds for `wasm32-unknown-unknown`. The real window
was driven with key messages in English and Arabic and looked at. English and Arabic voices were played by
an ignored test (`cargo test -p lexidrift-desktop -- --ignored`).

**Found on the way.** iced 0.14 draws right-aligned Arabic text off screen; `view.rs` aligns the container
instead. Erased mistakes were first labelled wrongly (`bred` for `bread`, `dogg`); see `align.rs`.

**Not checked.** The Paste button and Caps Lock by hand. The voice start time is when Windows is told to
play, so real sound begins slightly later. Key times are taken when the app receives the key.

**Next.** Step 2: the mistake map. Mobile and web are not started.
