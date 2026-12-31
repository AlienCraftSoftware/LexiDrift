<!-- Made from i18n by tools/readme. Do not edit here. -->
<p align="center">
  <b>English</b> ·
  <a href="docs/readme/README.ar.md">العربية</a> ·
  <a href="docs/readme/README.de.md">Deutsch</a> ·
  <a href="docs/readme/README.es.md">Español</a> ·
  <a href="docs/readme/README.fa.md">فارسی</a> ·
  <a href="docs/readme/README.fi.md">Suomi</a> ·
  <a href="docs/readme/README.fr.md">Français</a> ·
  <a href="docs/readme/README.he.md">עברית</a> ·
  <a href="docs/readme/README.hi.md">हिन्दी</a> ·
  <a href="docs/readme/README.hu.md">Magyar</a> ·
  <a href="docs/readme/README.it.md">Italiano</a> ·
  <a href="docs/readme/README.ja.md">日本語</a> ·
  <a href="docs/readme/README.ka.md">ქართული</a> ·
  <a href="docs/readme/README.ko.md">한국어</a> ·
  <a href="docs/readme/README.nl.md">Nederlands</a> ·
  <a href="docs/readme/README.pl.md">Polski</a> ·
  <a href="docs/readme/README.pt-br.md">Português (Brasil)</a> ·
  <a href="docs/readme/README.ru.md">Русский</a> ·
  <a href="docs/readme/README.sv.md">Svenska</a> ·
  <a href="docs/readme/README.tr.md">Türkçe</a> ·
  <a href="docs/readme/README.uk.md">Українська</a> ·
  <a href="docs/readme/README.ur.md">اردو</a> ·
  <a href="docs/readme/README.zh.md">中文（简体）</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/banner/dark.jpeg">
    <img src="docs/brand/banner/light.jpeg" width="800" alt="LexiDrift is an ADHD- and dyslexia-friendly Rust typing runner that quietly learns your latency, accuracy, and spatial drift across layouts so you can write legibly.">
  </picture>
</p>

<h1 align="center">LexiDrift</h1>

<p align="center"><b>Write flawlessly and legibly—Rust dictation telemetry that learns your drift and powers personal autocorrect.</b></p>

LexiDrift helps people write flawlessly and legibly by turning continuous visual and audio dictation into an incremental profile of how they actually type across layouts like QWERTY and Arabic Windows. It separates positional drift from letter swaps and recurring habits like teh → the, then exports a confidence-gated JSON profile ready to plug into a system keyboard.

Working today, on Windows: the typing test, the mistake map, and a corrector that learns from your rounds and saves what it learned as a JSON profile. Early version: a keyboard you pick in Windows like any other, in English or Arabic. It is still being tested in everyday programs. Everything you type stays on your computer.

**[How to use LexiDrift](docs/howto/en.md)**
<!-- The end of the part made by tools/readme. -->

A typing test that learns how *you* mistype. It shows or speaks a short line, you type it, and it records
which letters you swap, miss or double, and how far your finger was from the right key.

Made for people with dyslexia. It shows patterns; it is not a medical test.

## Run

Double-click `run.cmd`, or:

```
cargo run --release -p lexidrift-desktop
```

`run.cmd --playground` opens straight on **Try it**, where you can test the corrections.

Closing the window keeps LexiDrift by the clock. Right-click its icon to quit, or turn this off in the options.

Windows, with Rust 1.95 or newer. Listening rounds use the voices installed in Windows.

- **Enter** next line, **Tab** hear it again, **Esc** stop.
- Keyboards: English (US QWERTY) and Arabic (Windows 101). The app maps keys itself, so you do not need to
  switch the Windows keyboard.

## Mistake map

Press **M** or "My mistake map". It shows which mistakes keep happening, on which keys and words, and whether
they depend on hearing or seeing, words or random letters, the place in the word, or the hand. It says so when
there is not enough typing yet.

## Your data

Everything stays in the `LexiDrift` folder in your home folder (or the one given with `--data <folder>`).
Each session is a text file with every key press and its time.
`map.json` holds the mistake map for other programs. It is made again from the sessions each time.

## Corrector

LexiDrift learns from your rounds and saves `profile.json` in your data folder, for other programs to use. The
mistake map shows what it can fix now. To correct text yourself:

    .\correct.cmd teh dog

A whole file, in Command Prompt (PowerShell has no `<`):

    .\correct.cmd < letter.txt > fixed.txt

It changes little on purpose, because a wrong correction is worse than none:

- A word is corrected after the same mistake came back at least 4 times, in more than one round.
- A letter habit, such as `d` for `b`, also corrects words you never practised, when exactly one real word fits.
- A real word is never changed. `strait` for `straight` stays, because only the sentence could tell.
- Unknown words with a capital, addresses and codes are left alone.

It asks Windows which words are real, on your computer. After two rounds it also tests itself: each part of your
typing is corrected with only what was learned before it.

**With ML (a trial, off by default), LexiDrift makes about a third fewer harmful changes:** 62 instead of 97, on new
English texts, with the rules locked first. Not shown: that it also fixes more typos.
[See the slides](docs/promos/20261230_2/ml_round2.pdf).

## In other programs

A Windows keyboard uses the same profile while you type anywhere. It is new and only tried in tests.

    .\install\install.cmd on
    .\install\install.cmd off

### One file to install

    .\install\windows\release.cmd

makes `target\LexiDrift-0.0.2-x64.msi`, with the app and the keyboard. It needs [WiX 5](https://wixtoolset.org).
The file is not signed, so Windows warns about an unknown maker. Your rounds stay when you uninstall.
The setup can put a shortcut on the desktop and start LexiDrift when it is done. Both are on; untick what you do not want.

The home screen shows which build is running, such as `0.0.2 (#b173041)`: the version and the commit. A `+` after it
means changes that were not committed.

If LexiDrift cannot start, it says why and writes `last-problem.txt` in your data folder.

`cargo run -p lexidrift-release` makes a `.deb` on Linux, a `.dmg` on macOS and a `.pkg` on FreeBSD. On GitHub, the
**Packages** workflow under Actions makes them all when you press **Run workflow**. Outside Windows there is only the
app: no system keyboard, no icon by the clock, and on FreeBSD no voice. The macOS and FreeBSD packages are untested.

What it does and its limits: [drivers/windows](drivers/windows/README.md).

Press the gear at the top for the options, and **Try it** there to see what it does with a word, and why.

It also suggests spelling in the languages you added to Windows, or from Hunspell files you add yourself.

## Easy to read and use

There is a High Contrast theme, light and dark, and three letter sizes. Still missing: screen readers cannot read the
app, Tab does not reach its buttons, and the Arabic layout is not mirrored.

## The science

The research behind it, and what is not known yet: [docs/science](docs/science/README.md).

## How it is built

A block diagram of how it learns and corrects: [docs/systems](docs/systems/README.md).

## Languages

The app is in English, Arabic, German, Spanish, French, Italian, Portuguese (Brazil) and Turkish; it follows Windows until you pick one. The words are in `i18n/`, one file for
each language. A language shows up in the app when its file has every text. Machine-written translations, not yet
checked by fluent readers: corrections are welcome.

After changing a product text, run `cargo run -p lexidrift-readme`.

## Status

The typing test, the mistake map and the corrector work. The Windows keyboard is built but not yet proven in daily
use. Mobile and web versions will share the same core.
