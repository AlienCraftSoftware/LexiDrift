# Contributing to LexiDrift

LexiDrift is a free, open-source, multilingual Windows keyboard that learns how you mistype, made with dyslexia and ADHD in mind. Typing stays on the local computer. There is no LexiDrift server and no account.

Contributions are welcome: bug reports, accessibility reports, translations, documentation, and code.

## Before opening an issue

1. Search the open issues first. The problem may already be reported, or fixed on `main`.
2. State the LexiDrift version, Windows version, keyboard language/layout, and the program you were typing in.
3. Give steps to reproduce, what you expected, and what happened instead.
4. Remove private data before attaching a screenshot, profile, or log. Never attach real typing sessions; use made-up examples like `teh -> the`.

## Before writing code

1. Fork the repository, work on a branch, never on `main`. Name it `<type>/<name>`, for example `fix/window-position`.
2. One branch holds one change. Keep the scope small.
3. Behaviour changes need discussion first: open an issue before changing defaults, correction rules, data locations, or anything that changes what the keyboard does to people's words. Custom or automatic behaviours should be a user-controlled preference, off by default.
4. A wrong correction is worse than none. Changes that make LexiDrift change more words need evidence: a locked test, numbers before and after, and the harmful-change count, not only the fixed count.

## Build and check

```
cargo run --release -p lexidrift-desktop
cargo fmt
cargo clippy
cargo test
```

Run the smallest useful check while working, and the focused test for the changed behaviour before pushing. For a bug fix, add a regression test whenever the behaviour is testable.

## Opening a pull request

1. Open the pull request against `main`. Say what the change is and why, how it was checked, and what was not checked.
2. Keep documentation in step with the change.
3. Address review findings, or explain why a finding does not apply.

## Privacy and safety rules

- No telemetry, no accounts, no sending typing anywhere. Ever.
- No residential-proxy, bandwidth-sharing, paid-per-device, or background-relay SDKs, even framed as opt-in. These are treated as spyware-class and will not be merged.
- Never copy code, assets, or text from another application.

## Licence

By contributing, you agree that your contribution is licensed under the same terms as the project.
