# Project Journal

Newest entry first.

## 2027-01-01 - The film failed on a virtual machine

First run on Windows 11 in a virtual machine: error 0xC00D6D60 before any key was pressed. `windows-capture` makes HEVC unless told otherwise, and Windows
has no HEVC encoder without a graphics card (counted: 0, and 1 for H.264). Now it makes H.264, and a film that fails no longer stops the test.

Run again the same day by the owner, on the same virtual machine: **PASS**. The plain keyboard left `becuase`, LexiDrift made it `because`, and Backspace
brought it back. So pressed keys reach the installed keyboard, and the test can choose it without help. No trouble with the film was reported; nobody here has
looked at it. Which build of LexiDrift was installed was not written down. Next: browsers.

## 2027-01-01 - A test that types in Notepad and films it

Asked by the owner: the keyboard has to be proven in real programs, with pictures and video. `tools/programs` presses real keys, first with the plain
keyboard, where `becuase` must stay, then with LexiDrift. `uiautomation` reads the text and `windows-capture` films.

Tried on Windows 10 without the keyboard installed: Notepad opened, its text was read and its window filmed. **Not tried:** the whole test, so also not
whether choosing the keyboard from another program works. If it does not, the test asks for Windows + Space. Next: run it on Windows 11 with LexiDrift.

## 2026-12-31 - Where five numbers on the round 2 slides come from

A reviewer called them unverified. Checked against the data:

- **212 sentences**: right. `sentences("en")` gives 212 for learning, 16 for checking, 22 for testing.
- **22 MB**: right. The file has 22,413,322 bytes.
- **Eleven charts**: right, counted in the page.
- **100, 99, 107 of 260**: right, and each is the best save of its try, so a bit too good. The slide does not say "best save".
- **0.24 ms** for the simple rule: measured once, with a test that was not kept. Now `lexidrift-bench` times it: 0.14 to 0.16 ms in the middle and 0.7 ms at most, on made-up
  mistakes. The 0.24 was on real typos, so it is not the same test. "Under 1 ms" holds for both.

`benchmarks.md` still had the made-up score from before the rule and the model decide together: now 232 of 368, 24 wrong.

Another agent changed slide 9: "31 right words spoiled" is now "31 real words changed", with a note that 28 other right words changed too, 59 in all. Checked: the
practice run of 2026-12-30 gave 31 and 28. The owner also asked for no more leftovers: finished work had waited here without a commit. The rule is in `AGENTS.md`.

## 2026-12-31 - The maker in the installers is AlienTech Software

Asked by the owner. It was "AlienCraft Software". Changed for the Windows setup, the Linux, macOS and FreeBSD packages, and the macOS identifier. A test setup shows the
new name. The upgrade code stays, so Windows should still replace an older LexiDrift; an update was not tried. The released 0.0.2 keeps the old name.

## 2026-12-30 - Version 0.0.2 is released

Asked by the owner. The Windows setup of `aabcc00` is the first GitHub release, `v0.0.2`. The public download was compared with the file: the same SHA-256.
The setup is not signed.

## 2026-12-30 - The home screen shows which build is running

Asked by the owner: two setups of 0.0.2 looked the same. The version is now `0.0.2 (#b173041)`, the version and the commit it was built from, at the bottom of the
home screen and in `last-problem.txt`. A `+` marks changes that were not committed, so build the setup after the commit. `build.rs` of the desktop app asks git.
The version itself stays plain in the setup and the model: Windows Installer takes only numbers.

## 2026-12-30 - Setup: desktop shortcut and start, and a message when the app has to stop

Asked by the owner after the first try of 0.0.2, on a Windows 11 test computer. The keyboard was installed; the app seemed not to start, and then opened after about 10 minutes. A later start took one second. The cause is **not known**: perhaps Windows checking a new, unsigned program, or a busy computer.

- The setup has two boxes, both ticked: a shortcut on the desktop, and "Start LexiDrift now" on the last page. Before, nothing started the app after the setup.
- A box without its tick has no value, and Windows Installer then uses the default again. So the default is set by an action, not in `Property`.
- An app that could not start closed without a word. Now it shows a message and writes `last-problem.txt` (`outside/trouble.rs`). A crash inside a graphics driver still leaves none.
- Ruled out: a missing Windows file. On the development computer the app starts with DirectX, Vulkan, OpenGL, and without a graphics card.
- Tried: the page with the first box, and the message. Not checked one by one: the shortcut and the start after a whole setup. The version stays 0.0.2, which is not published.

## 2026-12-30 - The README tells the ML result

Asked by the owner: the front page did not mention the second locked test (97 to 62 harmful changes) or link to the slides. Now it does, with what is not shown.
Only in the English README, below the part that `tools/readme` makes. No code changed.

## 2026-12-30 - Version 0.0.2

Asked by the owner. New since 0.0.1: common typos are fixed by default, the bigger model, suggestions for real words, and the simple rule and the model deciding
together. The same model was marked for this version, without training. The app and the keyboard have to be of the same version: the answer that passes between them
changed. A model that someone refined for 0.0.1 is not used until it is refined again. Nothing is published, and the new behaviour was not yet tried on a real keyboard.

## 2026-12-30 - Second locked test, passed: together they do less harm

Until now the simple fixer goes first and the model never checks it. Tried on the practice part: add half of the model's score to the score of the fixer, and let
both decide together (`ML/lexidrift_ml/proof.py`). Then tested once on new texts, UD English-GUM r2.19, with the rules locked before anything was scored.

| 257 documents, 175,466 right words, 33 misspelled | Fixer first | Together |
|---|---|---|
| Right words changed | 87 | 56 |
| Typos changed to a wrong word | 10 | 6 |
| **Harm, both added** | 97 | 62 |
| Misspelled words fixed | 13 | 14 |

- 36% less harm: 35 fewer, 95% range 21 to 51 fewer. The goal was at least a third less, and a range below zero.
- On the practice part it was 56% less. So practice was too good again, but this time the gain held.
- It does not prove that as many typos are fixed: 33 are too few. On the practice part it was 90 instead of 88, of 131.
- In the app since the same day: with ML on, both decide together (`live.rs`, `Answer` is now change, suggest or leave). ML off is as before.
- The price: for words the model never learned, 386 of 839 slips are fixed instead of 728 (practice part). What is held back is now suggested.
- The slides and charts in `docs/promos/20261230_2` tell it too: 17 slides, 11 charts.
- GUM is for testing only: its licence does not allow commercial use.

## 2026-12-30 - Correction: round 1 had seen the kept-out words

The first version of the round 2 charts said that the model got worse on words kept out of training, 381 instead of 573. That was not a fair comparison. Only
round 2 kept those words out. The model of round 1 trained on single words from the whole list, these included. So the dot of round 1 is gone from that
line. Whether round 2 got worse there is not known. What stays true: on words it never trained on, the simple fixer is far ahead of the model of round 2.

## 2026-12-30 - Charts for round 2

`docs/promos/20261230_2/charts/`: ten interactive charts in one file, the first one comparing round 1 and round 2. New measurements, on the practice part:

- The model alone tells a real word in the wrong place from a right one better than in round 1: AUC 0.88 instead of 0.82.
- With ML on, the simple fixer does nearly all the work: it fixes 88 of 260 typos, the model 4 more, and it suggests the right word for 14.
- All 28 saves of the three trainings are in one chart. The locked test was not run again.

## 2026-12-30 - Slides for round 2

`docs/promos/20261230_2/`: what the locked test showed, and what it changed in the app. Round 1 stays as it was, and links to it.

- The simple fixer corrects 162 of the 249 misspelled words, about 2 in 3. The 162 of 497 (1 in 3) also counts real words in the wrong place, which it cannot see.
- Half of the practice texts gave slips to train on, so the practice numbers of tries 2 and 3 were also too good for that reason.

## 2026-12-30 - ML suggests real words, with BERT-Mini in the app

With ML on, a real word that looks wrong in its sentence gets a suggestion, such as `than` for `then`. It is never changed by itself, unless the person
made that swap before. ML stays off by default.

- An answer now says whether it is sure (`Answer` in `live.rs`). Not sure means: only suggest, and only when Suggest is on.
- Practice part, the 60 surest suggestions: BERT-Tiny was right 5 times, BERT-Mini 17 times. So BERT-Mini (`bert-mini-tatoeba`, step 8,000) is now the
  released model. The limit 6.26 gives 40 suggestions in 59,334 words, 14 of them right. It was chosen on that same part, so expect a little less.
- The file grew from 8.8 to 22.4 MB. One word takes 4.3 ms instead of 1.0, through the pipe at most 13.5 ms. The keyboard waits 40 ms.
- On the made-up test it fixes 220 of 368, BERT-Tiny 164. On real typos the locked test stays a draw.
- The slides of 2026-12-30 still describe BERT-Tiny.

## 2026-12-30 - The simple fixer is in the app

The locked test was a draw, so the simple fixer goes in: a common typo that is no habit becomes the closest common word, at Space. **On by default**, also for
people who already have settings, with a switch in the options. Backspace brings the word back. English only. Order: habits, common typos, the model.

- One place for the rule: `crates/lexidrift-model/src/typos.rs`. The keyboard and "Try it" both use it, and it works while the app is closed.
- Rust gives the same numbers as `fair.py` with these settings on the practice part: 88 of 260 fixed, 19 wrong, 59 of 59,333 right words changed. 0.24 ms
  for a word, 10 ms the first time.
- `dont` and `im` get their apostrophe back. The word list has no such words, so it would have made another word of them. The fair test did not cover this.
- The options said that ML fixes more. The locked test does not show that, so the text now says that it helped only a little in our tests.

## 2026-12-30 - The locked test: most of the gain did not hold

Run once, at 07:52, with the save named below. 497 real typos and 113,591 right words from texts not used before. The run is in
`ML/texts/fair-runs.jsonl.txt`.

| | Simple fixer | It, and BERT-Mini | Difference in 100 (95% range) |
|---|---|---|---|
| Real typos fixed, of 497 | 162 | 169 | 1.4 (-1.4 to 4.5) |
| ...not a word, of 249 | 162 | 153 | -3.6 (-8.4 to 1.3) |
| ...another real word, of 248 | 0 | 16 | 6.5 (3.6 to 9.3) |
| Changed to a wrong word | 26 | 19 | |
| Kept-out words fixed, of 1,089 | 949 | 480 | -43.1 (-47.1 to -39.2) |
| Right words changed | 139 | 145 | |

- **It does not show that ML fixes more.** The goal was 15 in 100. On the practice part it was 6.9: choosing among saves and settings there made it look
  better.
- On words kept out of training the simple fixer is much better. With the model, slightly more right words were changed as well.
- What did hold: some real words in the wrong place, which the simple fixer never fixes. But that has a price. On the practice part it fixed 17 of them,
  changed 2 to a wrong word, and changed 31 right words. So the rule stays that a real word only changes when the person made that swap before.

Nothing was deployed. The released model is still `bert-tiny`, and ML is off by default.

## 2026-12-30 - Third training, with BERT-Mini: a larger gain, from real words

Recipe `bert-mini-tatoeba`: the same as `bert-tiny-tatoeba-2`, with a base model of 11.2 million numbers instead of 4.4. Practice part, together with the
simple fixer:

| | Fixed of 260 | Wrong word | Real words fixed, of 129 | In texts that gave no slips, of 121 |
|---|---|---|---|---|
| Simple fixer | 89 | 19 | 0 | 43 |
| BERT-Tiny, try 2, after 10,000 steps | 99 | 13 | 11 | 48 |
| BERT-Mini, after 8,000 steps | 107 | 9 | 17 | 51 |

That is 6.9 in 100 above the simple fixer (95% range 2.4 to 11.4). The save was picked on this part, so it is a bit too good: from step 3,000 on, all
saves fix 100 to 107. Nearly all of the gain is in real words. Kept-out words stay weak: 381 of 839, the simple fixer 728.

Speed in Rust, one thread: middle 3.8 ms (BERT-Tiny 1.0), slowest of 1,050 words 15.8 ms, with the longest text 24.6 ms. The keyboard waits 40 ms at most.
The file is 22 MB. Rust gave the same answer as Python for 339 of 349 words. The other 10 are real words, which the app leaves alone unless
the person made that swap before. **So the app as it is would not show most of this gain.** Nothing was deployed.

If the locked test is run, it is with this save: `step-8000.safetensors`, SHA-256 `da8cf3e9f84b79635d7b44b245fc5f0dee5670236539914b7156384475e3b181`.

## 2026-12-30 - Second training on Tatoeba: the same small gain, steadier

Recipe `bert-tiny-tatoeba-2`: 10,000 steps, half of the slips copied from real people (from half of the practice texts), and kept-out words no longer
offered as wrong choices. `fair --all` compares every checkpoint. Practice part, each together with the simple fixer:

| | Fixed of 260 | Wrong word | Real words fixed, of 129 | In texts that gave no slips, of 121 |
|---|---|---|---|---|
| Simple fixer | 89 | 19 | 0 | 43 |
| Try 1, best save (5,000 steps) | 100 | 14 | 4 | 47 |
| Try 2, after 10,000 steps | 99 | 13 | 11 | 48 |

From step 3,000 on, all saves of try 2 fix 93 to 99. So the gain is about 4 in 100 and does not grow. It shows in
nearly every save, and in texts that gave no slips too. But it is not proven: for the last save the 95% range is 0.0 to 7.5. At that save the whole
gain is in real words, 11 of 129 where the simple fixer has none (8.5 in 100, range 4.4 to 13.5). Correction to the entry below: try 1 was still good after 15,000 steps (99, 9 wrong), so "too long" starts later than it said.
Kept-out words are still weak in most saves (287 to 680 of 839). Nothing was deployed, and the locked part was not used.

## 2026-12-30 - First training on Tatoeba: a small gain, early in the training

The test was locked at 01:13 (`ML/texts/fair-lock.json`), then `bert-tiny-tatoeba` was trained for all 40,000 steps. Practice part, 260 real typos:

| | Fixed | Changed to a wrong word |
|---|---|---|
| Simple fixer | 89 | 19 |
| It, and the released model | 86 | 9 |
| It, and the new one after 40,000 steps | 89 | 10 |
| It, and the new one after 5,000 steps | 100 | 14 |

After 5,000 steps it is 4.2 in 100 better than the simple fixer (95% range 1.2 to 7.5). That save was picked after looking at this same part, so the
number is a bit too good. More steps made it worse on real typos, while the loss on made-up mistakes stayed low: it learned our made-up mistakes too
well. It does badly on the words kept out of training (464 of 839, the simple fixer 728). Likely cause, not shown: those words still
came by as wrong choices, so it learned that they are never right. Nothing was deployed, and the locked part was not used.

## 2026-12-30 - The repo moved

The owner moved it to <https://github.com/AlienTechSoftware/LexiDrift>. Links, slides, charts and installers use the new address. The old one
forwards. The maker named in the installers is still "AlienCraft Software".

## 2026-12-30 - Fairer words for the same results

The owner found "not better yet" and "no gain shown" harsh. The slides, charts and `ML/README.md` now also say what the model does well: about as
many real typos fixed, with half the wrong changes. No number changed.

## 2026-12-30 - Training can use Tatoeba

New recipe `bert-tiny-tatoeba`: 100,000 more sentences and ten times the steps, nothing else different. `learning()` in `train.py` leaves out
sentences that set a gate or are in a test, and the words that the fair test keeps out, also where words are taught without a sentence.
Checked on the real text: none of either is left. Tried for 1,000 steps only (about 35 a second). Not trained for real, and the test is not
locked yet. The model released now did learn single words that are kept out, so "kept out" only counts for models from the new recipe.

## 2026-12-30 - A fair test, on typos of real people

`ML/lexidrift_ml/fair.py` and `python ML/lexi.py fair`. The treebank marks 757 usable typos: 260 to practise on, 497 locked away.
On the practice part the model adds nothing to a simple fixer that knows how common words are (86 against 89 of 260), and makes fewer
wrong changes (9 against 19). Found on the way: a fixer that only counts letters is too weak to compare with. It made the model look 7 in 100
better. The test asks the word list of the computer, as the app does (`crates/lexidrift-words/examples/known.rs`). Not locked yet, nothing
trained. The texts moved to `data/download`. The charts page and `ml.pdf` of `docs/promos/20261230` show this test and name the datasets.

## 2026-12-30 - Texts for more training and a better test

`python ML/lexi.py texts` gets Tatoeba (training) and the English Web Treebank r2.19 (testing) and checks them by SHA-256. Sources and
licences: `ML/texts/sources.toml`. A second download into an empty folder gave the same files. Nothing was trained on them yet. Tatoeba
replaces its file every week, so a copy has to be kept.

## 2026-12-30 - Correction: the model is not shown to be better

The owner asked whether the numbers are sound. They were counted right, but a comparison was missing. A simple fixer without ML, that takes
the closest common word, fixes 194 of 368 where the model fixes 164. The slides, the charts and `ML/README.md` said or suggested that the
model was the better choice; corrected. `python ML/lexi.py eval` now prints the simple fixer too (`nearest` in `evaluate.py`).
Also found: the model fixes only 15 of 112 when the word is not in its training sentences, likely because there are only 212 of them.
It is far better at leaving right words alone that it does not know: 4 of 784 changed, the simple fixer 210.
Decided by the owner: no claims that ML is better, in slides or charts, before that can be shown.

## 2026-12-30 - Charts on the model

`docs/promos/20261230/charts/ml_results.embedded.html`: eight interactive charts in one file, beside the slides and not in them, as
the owner asked. Made with the skill visual-analytics, but without D3: that would have to be loaded from the internet, and the
page should work without. All numbers are measured again from the released model, and must match `model.toml`.
Learned from it: the model puts the right word first for 292 of 368 mistakes, and the gate holds 128 of those back. For real words in
the wrong place the sentence alone reaches an AUC of 0.94, the slip alone 0.78. The test has only 22 different sentences.

## 2026-12-30 - Taken away means quiet, and slides on the model

The owner took the keyboard away with `install.cmd off` and still saw suggestions. Programs that were open kept the loaded
keyboard, and it went on working. Now it looks at its own registry entry before it does anything, and only types once that is
gone (`setup.rs`, `is_gone`). Tested in a text box with a stand-in for the registry, not yet with the installed keyboard.

`docs/promos/20261230/ml.pdf` is eleven slides on why there is a model, its shape, the training data, RLHF, the times and the
outcome. They also say what is not shown yet: refining has brought no gain, and all tests are on made-up typing. The picture of the
options was cut off at the bottom, so it is taller now.

## 2026-12-30 - The ML model goes to GitHub

The owner asked to commit and push the work of 2026-12-29: the entries below on the model, the speed counters and the tests.
Seen on the way: the pre-commit hook really runs. It refused the commit because no entry had the new date.

## 2026-12-29 - LexiDrift times itself, and benchmarks

Asked by the owner: speed at runtime from the keyboard, the app and the model, without filling memory or the disk. No single
times are kept, only twelve counters for each part and day, for 30 days (`speed.rs`, `speed.json`). **All reports** shows them.
Numbers and how to repeat them: `docs/systems/benchmarks.md`. The model needs about 1 ms for a word in Rust, 6 to 8 in Python.

## 2026-12-29 - The keyboard tests that fail together: found

It was the test, in two ways. Windows did not always give the hidden test box the focus, so there was no box to type in; the
tests also took it from each other. And they saw keys really held down on this computer: the Windows key was caught once, and
with it the keyboard rightly fixes nothing. Now the tests take turns, ask for the focus again, and ignore real keys.
Before: up to 11 of 12 failed in a run. After: 14 of 14 runs passed. No sign that the real keyboard is affected.

## 2026-12-29 - The model in the app, off by default

Asked by the owner. The options have **My habits only**, chosen at the start, and **My habits + ML (trial)**, for English. The model
runs in Rust in `crates/lexidrift-model`, once, in the app; the keyboard asks it over a pipe and waits at most 40 ms. Rust repeats
350 answers from Python, and the whole made-up test: 164 of 368 fixed, 21 wrong, 0 of 2728 spoiled.
Fixes that are taken back are saved in the modes that learn, in `feedback.jsonl`. The words before them have a switch, also off.
The text "Your typing is never saved" was no longer true with that switch on, and was changed in all languages.
A slip in `words.py` was found on the way: words with the same letters as a *sorted* word counted as mixed up. Fixed, and the
model deployed again without new training; the test result is the same.
How the model is built and learns: `docs/systems/model.md` and `model-training.md`.
Not tried yet: the installed keyboard with the model in everyday programs. Open for the owner: how many refusals should switch
a fix off for good.

## 2026-12-29 - The keyboard tests that fail together, again

The tests in `drivers/windows/tests/boxes.rs` failed together again, with no Rust changed: 9 of 10, in 0.2 s. New facts:
one at a time they mostly pass, but once all 10 failed (0.4 s), and then passed three times. With tracing added they passed
every time. That points to timing, or to something else on the computer at that moment. No key was held when looked at. Cause
unknown, still open. It may also touch the real keyboard: watch for moments when it stops fixing.

## 2026-12-29 - A first model, trained but not used yet

Asked by the owner: PyTorch, off by default, open to other base models and other training. `ML` has the download, training,
test, deploy and learning from corrections. Everything that decides a model is in `ML/recipes`.
BERT-Tiny reads the sentence once with a gap and scores up to 12 words for it. On the made-up test: 164 of 368 mistakes fixed,
against 46 without a model, and 0 of 2728 right words spoiled.
How it got there: with one gate it was timid. With two it fixed 230 but spoiled `them` and `slid`, both real words, and was
refused. Now a real word changes only when the person made that swap before. The gate was set anew after seeing the test, so
that test is no longer blind.
Refining works and refuses what is not better, but the made-up people give too few corrections to show that it helps.
Open: the switch in the app, saving refused fixes, and running the model in Rust.

## 2026-12-29 - `install.cmd` works in the main folder again

After the move to `install`, typing `install.cmd off` in the main folder ran the `install.cmd` of another program, found through
the PATH. That one asks for a path and tries to change system settings; Windows refused. A small `install.cmd` in the main folder
now starts the real one. The scripts themselves did not change.

## 2026-12-29 - The keyboard counts, beside the rounds

Asked by the owner: speed, typos, and corrections by the person or by the keyboard, to stand beside the results of the app.
Learning and Both now save numbers for each day in `usage.json`; Off and Assistive still save nothing. **All reports** shows them
above the rounds. A key press only moves a clock: what was typed is read once, at Space, as before.
Misspelled words themselves can be kept too, behind a switch that starts off, because names may be among them. Nothing
learns from those: the meaning is only a guess.
The options can open the folder, and delete everything the keyboard collected after asking once more. The rounds stay.
Tested in real Windows text boxes, not yet in daily use. Not counted: a word ended with Enter, and fixes made with the mouse,
the arrows or Ctrl + Backspace. The PDF reports do not have these numbers yet.

## 2026-12-29 - `models` stays out of git

Asked by the owner. `/models/`, common model files anywhere, and coverage files are ignored. `AGENTS.md` now says that
`.gitignore` is kept up to date with each change.

## 2026-12-29 - Made-up typing in `data/synthetic`

Asked by the owner. `tools/synthetic` makes it from our own sentences and six made-up people, always the same. `/data/` was
ignored by git to protect real typing; only `data/synthetic` is let through, and `*.jsonl` stays blocked there too.
Today's corrector fixes 46 of 368 English and 0 of 130 Arabic mistakes in the test part and spoils no right word. A mistake
seen fewer than 4 times is not fixed, and real words never are. A test fails when a right word is spoiled.

## 2026-12-29 - A place for how each system is built

Asked by the owner: `docs/systems`, one page per system. The first is `correction.md`, with a block diagram of typing and
learning as one loop. It describes only what the code does now. Why and the numbers stay in `docs/science`.

**Open:** 7 of the 8 tests in `drivers/windows/tests/boxes.rs` failed for some minutes while they ran together, and
always passed one at a time. No code had changed, and later they passed together again. The keyboard only typed, as if it
had nothing to fix. No cause found. Not seen: a held key, or a word list that does not open. If it returns, run them with
`--test-threads=1`, and look at what differs before changing code.

## 2026-12-29 - Version 0.0.1, and packages for four systems

Asked by the owner. The version went from 0.1.0 to 0.0.1; nothing had been released. `install/windows/release.cmd` makes an
`.msi` with the app and the keyboard. Nothing is published, signed or installed yet, and the repo has no licence.
Found on the way: the built files held folder names with the user name, and needed a Microsoft runtime that some computers
lack. The tool now removes the first, builds in the second, and refuses a file where either is left.
Each version puts its keyboard in a folder of its own, because every open program holds the file. For the same reason the
installer has no "files in use" page; Windows Installer's own check (ICE20) complains about that, and only that.
The licences of all libraries come along in `THIRD_PARTY.txt`.

**Other systems.** The icon by the clock, the second start and the system keyboard are left out outside Windows
(`HAS_KEYBOARD`), and the voice is a feature, off for FreeBSD. The `.deb` was built on Ubuntu 24.04 without a voice; the
app from it started and kept running, but its window was not looked at. The macOS and FreeBSD parts, the Linux voice and the
GitHub workflow itself have never run.

## 2026-12-29 - Nothing hidden, and who decides on commits

Two rules from the owner are now in `AGENTS.md`: commit only when asked for that commit, and keep rules, decisions and
open work in the shared files, not in `.claude` or an assistant's private memory.

## 2026-12-29 - ld-style lives in SKILLS

The owner looked for the skill in `SKILLS` and found that folder empty. The skill moved there. `.claude/skills/ld-style`
keeps a pointer with the same name and description, so Claude Code still finds it by itself.

## 2026-12-29 - The install scripts have their own folder

Asked by the owner. `install.cmd` moved from the main folder to `install`, and the two Windows scripts it calls moved from
`drivers/windows` to `install/windows`. The command is now `install\install.cmd on` or `off`; the guides say so in every
language. An installed keyboard is not affected: it sits in the same place in Windows.
Installers belong in `target`, which git already ignored. `.gitignore` now names their file types too. None is built yet.

## 2026-12-29 - The intro says it is a real keyboard

Asked by the owner. The keyboard is installed and was seen in the Windows list, for English and for Arabic. The README intro
said "still being built" in every language; it now says "early version", because typing in everyday programs is not
confirmed yet. The slides have a new page with a picture of that list.

## 2026-12-29 - Reports as PDF

Asked by the owner, who said yes to the plan. **Save as PDF** is on a round's report and on All reports. The file goes to
`reports` in the data folder and opens. Always light, in the person's own accent colour.
The app writes one page (`print/`), and Microsoft Edge turns it into a PDF, because Edge comes with Windows and sets Arabic
right. No new library. The page may load nothing, and its temporary folder is removed. Without Edge, the page opens in the
browser; that path was not tried, as this computer has Edge.
Charts: the gauges, right first time and speed over time, the keyboard, and the most common mistakes. Rounds of different
kinds are never in one line. A mistake made once is not "common", so it is not in that chart.
The appendix says how results are collected, the science, the tests and what is not known. A test compares its numbers
and papers with `docs/science`. Looked at in English and Arabic; the other six languages are only checked by tests.

## 2026-12-29 - Gauges after a round, reports, and slides to share

Asked by the owner. A round now ends with three gauges: right first time, words a minute, and mistakes fixed. A star marks
a new best. From there: the report of that round, and all reports, old rounds too.
A round is compared only with the person's own earlier rounds with the same keyboard, text and way of asking
(`core/src/score.rs`), because hearing a line is harder to compare with seeing it. Rounds under three lines neither get nor
set a best. A star means "best when typed", so a later round never takes it away. The speed gauge is full at the
person's own best, as there is no right speed. No streaks, no ranking, no movement, no red gauge.
The report colours a key after one try, the map after five: one round asks for most letters only once or twice.
The how-to guide shows both pages in every language. In the pictures, most mistakes are marked as fixed by hand,
because the made-up typist never goes back.
Rows of buttons now wrap, and the gauges fit, in the smallest window (720 wide), looked at in English, German and French.
`docs/promos/20261229/intro.pdf` is eight slides for sharing. `make.py` makes it from `intro.html`; Python, as the owner asked. Its test numbers come from
`docs/science/README.md`, with their limits beside them.

## 2026-12-29 - Closing goes to the tray, a fuller menu, and a playground start

Asked by the owner. Closing the window now hides it by the clock from the start; the option turns this off. The setting
is `close_to_tray`, a new name, because old files hold `"tray": false` from the old default, not from a choice.
Minimizing is unchanged: the taskbar. Without an icon, closing ends the app, so it can never be lost.
The menu now opens a round, the map, Try it or the options (`app/go.rs`), and its last line really quits. A left click
opens the window. A round on its way is finished, not thrown away, when a menu line or Quit interrupts it.
`run.cmd --playground` opens Try it, also when LexiDrift runs already. Tests never make a real icon.

## 2026-12-29 - More research, in docs/science/references

Asked by the owner. 17 more papers, and the 9 old ones moved there, so the list has one home. Each has a summary in our own
words; no copies of papers. Only abstracts were read, and each title and doi was checked.
It shows a gap: nearly 20% of dyslexic mistakes are real words [13], which the corrector leaves alone. Two studies of
learning to type disagree [11] [12]; both are kept.

## 2026-12-29 - The two fields behind LexiDrift

The owner named them: applied psycholinguistics and computational HCI. They now open `docs/science/README.md`, not a
page of their own. Changed from the owner's text to match the app: nearby keys instead of X/Y positions, no running
statistics (numbers are worked out again from the saved keys), and letter swaps without calling them dyslexia.

## 2026-12-29 - The how-to pictures keep up with the app

The owner found them old: the options and the gear were missing. They had been taken by hand with a script outside the
repo, and nothing checked them. Now a test draws them from the real screens with made-up typing, in software, and fails
when one no longer matches; the tests gate then stops the commit. The guides now explain the gear and Try it in all 23
languages (machine-written). Not covered: `bubble.png`, which the Windows keyboard draws.
The pictures leave out the data folder line, which would show a user name. The rule against words in the code now skips
folders of tests too.

## 2026-12-29 - Try it: a test pad

Asked by the owner, to tune faster. What Space and Backspace do moved from the Windows driver to the core
(`Live::on_space`, `Live::on_backspace`), so the pad and the keyboard cannot drift apart. `correct::reason` says why.
The pad saves nothing and has its own mode and Suggest.
One difference: the pad opens the list of the language, the keyboard that of its country too, such as en-GB.

**Tests crashed now and then** (heap corruption) once more of them ran together. The cause is somewhere in drawing on the
graphics card from several test threads at once: that crashed in 5 of 10 full runs, drawing in software in 0 of 10, and
one test at a time in 0 of 5. The app draws from one thread, and closed cleanly 6 of 6 times. `.cargo/config.toml` now
makes tests draw in software. A first guess, the Windows voices, was wrong: it came from too few runs.

## 2026-12-29 - Options page, icon by the clock, Suggest as a switch

Asked by the owner. A gear in the header opens the options. **Suggest is no mode any more** but a switch beside them
(`KeyboardSettings::suggest`), because it goes with both learning and fixing; off is off for everything. An old file
that says `suggest` counts as off.
The icon by the clock (`tray.rs`, library `tray-icon`) is off at the start, because closing the window then only hides
it. Starting LexiDrift again with the same data folder shows the window that is running (`outside.rs`).

Tried in the real window: close hides, a second start shows it again, every menu line, and Quit.
Not tried: a real mouse on the icon.

## 2026-12-29 - Back arrow, six more app languages, language menu

Asked by the owner. The map and keyboard screens have an arrow before the title (`ui/title.rs`); Home stays.
The app is now also in German, Spanish, French, Italian, Portuguese (Brazil) and Turkish, translated by machine and
not checked by fluent readers. The language menu follows NoteCraft: a globe and code in the header, a code before each
name, and "Automatic" with the language it means. The codes were the same already. 15 languages still have only the
README and the how-to. The how-to pictures were taken again.

## 2026-12-29 - docs/science

The owner asked for it. Titles, years and authors were checked with OpenAlex and Crossref, and the abstracts were
read; no full texts. Letter spacing has the best support of what is not built yet.

## 2026-12-29 - First install: only English and Arabic

The owner installed the keyboard and Windows listed it in all 21 languages, not only the two they had added. It was
wrong to assume Windows would hide the rest. Now it registers English and Arabic, and installing first removes every
earlier entry. The owner's own Windows language list was not changed. Removing the old entries needs an administrator,
so it is not tested until the owner installs again.

## 2026-12-29 - One install.cmd, on or off

The owner asked for one command in the main folder. `install.cmd on` and `install.cmd off` call the scripts in
`drivers/windows`, which still do the work. The guides name the new command.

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
