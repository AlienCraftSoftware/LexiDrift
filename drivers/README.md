# Drivers

One folder for each system that LexiDrift can fix typing in.

| Folder | System | State |
|---|---|---|
| [windows](windows/) | Windows 10 and later | Built; see its README for what was tried |

macOS, Linux, Android and iOS each get a folder when work on them starts.

## What a driver does

The thinking is shared, in `crates/lexidrift-core/src/live.rs`. A driver only:

1. Tells `Live` when Space or Backspace is pressed, with the text around the cursor.
2. Makes the change that comes back.
3. Reads `profile.json`, and supplies a list of real words for the language.

## Rules for every driver

- Never save or send what someone types.
- Do nothing in a password box.
- When anything is unsure or fails, let the key do what it always does.
