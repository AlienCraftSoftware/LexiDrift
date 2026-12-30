# LexiDrift keyboard for Windows

Fixes your usual mistakes in other programs.

> [!WARNING]
> New. Tried in tests with real Windows text boxes, but not yet installed and used day to day.

## Add it

1. Run `install.cmd`. It builds the keyboard and asks for an administrator.
2. Start your programs again.
3. Press **Windows + Space** and choose LexiDrift.

To take it away, run `uninstall.cmd`.

## Use it

| Key | What happens |
|---|---|
| Space | Fixes a word you often get wrong |
| Backspace, right after | Brings your word back, and it stays that way |
| Tab, while a suggestion shows | Takes the suggestion |

Choose what it does in the app, under "Fix my typing in other programs":

| Choice | Fixes by itself | Suggests | Learns |
|---|---|---|---|
| Off | no | no | no |
| Learning | no | no | yes |
| Suggest | no | yes | no |
| Assistive (at the start) | yes | spelling only | no |
| Both | yes | spelling only | yes |

You can also list programs where it is always off.

## Spelling

Words that are not one of your usual mistakes are only ever suggested, never changed. The words come from Windows,
for each language you added there. For another language, put its Hunspell files, such as `fa.aff` and `fa.dic`, in
the `dictionaries` folder in your data folder.

## Privacy

It looks at the word before the cursor only when you press Space or Backspace. It never saves or sends your typing.
Learning and Both save the word pairs you fixed yourself, such as `teh` and `the`, in `noticed.json` on your
computer. Password, sign-in, address and email boxes are left alone.

## Limits

- 64-bit programs only.
- Not tried yet: browsers, Word, terminals and Microsoft Store apps. In Store apps it may only type.
- The suggestion always has light colours, and screen readers do not read it out.
- No Chinese, Japanese or Korean, which need another kind of keyboard.

## For developers

| File | Job |
|---|---|
| `service.rs` | Answers Windows when a key is pressed |
| `text.rs` | Reads and changes the text in a box |
| `files.rs` | The settings and what was learned |
| `bubble.rs` | The suggestion under the word |
| `server.rs`, `setup.rs` | Loading, adding and removing it |

`tests/boxes.rs` types into real Windows text boxes without installing anything.
