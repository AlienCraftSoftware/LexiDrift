# Testing the keyboard in real programs

Types in a real program through the **installed** LexiDrift keyboard, checks the text, and films it. So far: Notepad.

| Program | Result | Where |
|---|---|---|
| Notepad | PASS, 2027-01-01 | Windows 11, in a virtual machine |

## Run it

Use a test computer or a virtual machine. The test takes over the keyboard for about half a minute and films the
**whole screen**.

1. Build it with `tools\programs\build.cmd`. It makes one file, `target\lexidrift-programs.exe`.
2. Copy that file to the test computer. LexiDrift has to be installed there; Rust does not.
3. Close Notepad and anything private.
4. Start `lexidrift-programs.exe` in a terminal, and leave mouse and keyboard alone until it says PASS or FAIL.

`lexidrift-programs.exe --check` presses no keys and films only its own Notepad window. Start with that one.

Keep the screen unlocked. A virtual machine often locks when you close its Remote Desktop window.

## What it does

| Step | Must be in Notepad |
|---|---|
| Types `i stay becuase` with the plain keyboard | `i stay becuase`. Otherwise Notepad corrects by itself, and the test proves nothing |
| Chooses LexiDrift and types it again | `i stay because` |
| Presses Backspace | `i stay becuase`, the typed word is back |

The results are in `lexidrift-tests`, in the folder you started it from: `film.mp4`, `film.png` and `result.txt`. They
stay when a test fails. Without a film the test still counts, and `result.txt` says why there is none.

## Good to know

- It presses keys by their place on the keyboard, as a real one does. Many test tools send finished letters or fill in the
  text directly, and then the keyboard under test never hears of it.
- Before each key it checks that its own Notepad is in front. If not, it stops.
- It counts LexiDrift as chosen only when Notepad has loaded it. If that takes too long, it asks you to press
  **Windows + Space**.
- It uses a `.log` file, because Notepad on Windows 11 corrects by itself in `.txt` files.
- It uses the settings of the person who is signed in, and stops when they leave mistakes alone. In the modes that learn,
  LexiDrift counts these words too.
- The keyboard from before comes back at the end.
