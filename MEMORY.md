# Project Memory

Lessons learned, distilled from JOURNAL.md. Not new information - a summary
of it. Remove a row once it stops being useful.

| Date | Time | Area | What: Impact | Why | Action taken: So What | Learning |
|---|---|---|---|---|---|---|
| 2026-12-29 | n/a | Screens | Arabic typing screen was blank while every test passed | Tests check the state, not the picture | Aligned the container, not the text | After any screen change, look at the real window in both languages. Signal it was skipped: a screen change with no picture taken |
| 2026-12-29 | n/a | Statistics | "Not enough typing yet" hid a bug, and "keeps happening" flagged noise | An empty answer looks like caution | Tests now plant a habit for each answer, and require silence on noise | For every new comparison, add one simulated habit it must find and check it on noise. Signal it was skipped: a comparison no test has seen succeed |
| 2026-12-30 | n/a | ML | Slides called the model 3.5 times as good, while a simple rule did better | It was compared only with our own weakest way, not with the simplest thing that could work | `ML/lexi.py eval` prints a simple fixer beside the model | Before saying that something is better, compare it with the simplest rule, and on what it has never seen. Signal it was skipped: a result with no simple rule next to it |
