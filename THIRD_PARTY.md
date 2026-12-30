# Third-party code

## spellbook

<https://github.com/helix-editor/spellbook>, under MPL-2.0. Used unchanged as a library, to read Hunspell word lists.
No word lists come with LexiDrift.

## tray-icon

<https://github.com/tauri-apps/tray-icon>, under MIT or Apache-2.0. Used unchanged for the icon by the clock.

## BERT-Mini

The model in `ML/model/released` started from <https://huggingface.co/google/bert_uncased_L-4_H-256_A-4> by Google, under
Apache-2.0 (`ML/model/released/LICENSE`). It was changed: trained further to choose between words, and stored in 16 bits.
`vocab.txt` and `config.json` are unchanged.

## Tatoeba

The model was trained on 100,000 sentences from [Tatoeba](https://tatoeba.org) and its contributors, under
[CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/). The sentences do not come with LexiDrift.

## English Web Treebank

109 typing slips, such as a missing letter, were copied from typos marked in the
[English Web Treebank](https://github.com/UniversalDependencies/UD_English-EWT), under CC BY-SA 4.0, to train the model. Its texts do not come with
LexiDrift.

## NoteCraft

`crates/lexidrift-core/src/theme/` is adapted from `crates/ui-egui/src/theme.rs` in
<https://github.com/AlienTechSoftware/notecraft> (commit f139b84), offered under MIT or Apache-2.0.
`crates/lexidrift-i18n` and `i18n/` follow its translation setup and file format.
The header in `crates/lexidrift-desktop/src/screens/header.rs` follows its layout.
Used here under MIT:

MIT License

Copyright (c) 2026 AlienTech Software and the NoteCraft contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
