---
name: ld-style
description: LexiDrift's look and wording. Use before making or changing anything people see with the LexiDrift name on it, such as a screen, web page, README, document, picture or logo, and when choosing a colour, button, highlight or text size for it.
---

# ld-style

1. Read `docs/brand/style.md` from the top of this repo. It is the only home of the colours and rules; do not
   repeat them here or work from memory.
2. Pick colours by role (`ink`, `accent`), never by a new hex value. If no role fits, ask before adding one.
3. In the desktop app, colours come only from `crates/lexidrift-core/src/theme`, and words only from `i18n/`.
4. Before saying it is done, look at the real result in light and in dark, and check:
   - no pure white or black
   - one coral button at most
   - every text and background pair is allowed by the contrast table
   - nothing is told by colour alone
