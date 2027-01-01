# LexiDrift keyboard for Windows

Fixes your usual mistakes in other programs.

> [!WARNING]
> New. Tested in real Windows text boxes, and installed in Notepad on Windows 11, but not yet used day to day.

## Add it

1. In the main LexiDrift folder, run `.\install\install.cmd on`. It builds the keyboard and asks for an administrator.
2. Start your programs again.
3. Press **Windows + Space** and choose LexiDrift.

To take it away, run `.\install\install.cmd off`.

The `.msi` installs it together with the app, and replaces the one `install.cmd` added. Take that one away in the
Windows list of installed apps.

## Use it

| Key | What happens |
|---|---|
| Space | Fixes a word you often get wrong |
| Backspace, right after | Brings your word back, and it stays that way |
| Tab, while a suggestion shows | Takes the suggestion |

Choose what it does in the app: press the gear at the top. It counts from the next key you press:

| Mode | Fixes by itself | Learns |
|---|---|---|
| Off | no | no |
| Learning | no | yes |
| Assistive (at the start) | yes | no |
| Both | yes | yes |

**Suggest** is a switch of its own, on at the start. It shows the right spelling under any other word that looks
wrong, in every mode but Off.

**How it decides** is a choice of its own too: only your habits, as at the start, or also [a small model](../../docs/systems/model.md)
that guesses from the sentence. That works for English, while the LexiDrift app is open.

**Try it** in the options is a test pad. It makes the same decisions as this keyboard, and says why for each word. Try
changes to the correction there first: no reinstall needed. The box itself is ours, so test real programs too.

**Icon by the clock:** turn it on in the options to change the mode or Suggest from any program. LexiDrift then keeps
running when you close its window; Quit is in the icon's menu.

You can also list programs where it is always off.

## Spelling

Words that are not one of your usual mistakes are only ever suggested, never changed. The words come from Windows.
For a language Windows has no words for, put its Hunspell files, such as `fa.aff` and `fa.dic`, in the
`dictionaries` folder in your data folder.

The keyboard itself is offered in English and Arabic, because Windows lists every language it is registered for.

## Privacy

It looks at the text before the cursor only when you press Space, Backspace or Tab. Nothing is sent to another computer. With ML on it
asks the LexiDrift app on this computer about a word, with at most 64 characters from before the cursor; the app does not save them.
Learning and Both save on your computer, and only there:

| File | What |
|---|---|
| `noticed.json` | The word pairs you fixed yourself, such as `teh` and `the` |
| `feedback.jsonl` | Fixes you took back, and which word was right. The words before it only if you turn that on in the options |
| `speed.json` | How long the keyboard took, only as counts for 30 days |
| `usage.json` | Numbers for each day and language: words, characters, typing time, misspelled words, and what you or the keyboard fixed |
| `misspelled.json` | Misspelled words with a guess. Only if you turn that on in the options; words with a capital are left out |

A word counts when you press Space. Pauses of more than 2 seconds are not typing time. The options have a button that
opens the folder, and one that deletes these files. A program may still add numbers it had not
saved yet.

 Password, sign-in, address and email boxes are left alone.

## Limits

- 64-bit programs only.
- Not tested yet: browsers, Word, terminals and Microsoft Store apps. In Store apps it may only type.
- The suggestion always has light colours, and screen readers do not read it out.
- English and Arabic only. More languages: `LANGUAGES` in `src/setup.rs`.

## For developers

| File | Job |
|---|---|
| `service.rs` | Answers Windows when a key is pressed |
| `text.rs` | Reads and changes the text in a box |
| `files.rs` | The settings and what was learned |
| `counter.rs` | Counts words, speed and corrections |
| `model.rs` | Asks the app about a word, for at most 40 ms |
| `bubble.rs` | The suggestion under the word |
| `server.rs`, `setup.rs` | Loading, adding and removing it |

`tests/boxes.rs` types into real Windows text boxes without installing anything.
[`tools/programs`](../../tools/programs/README.md) tests the installed keyboard in Notepad, with a film.
