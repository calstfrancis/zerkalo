<!-- zerkalo-release: 0.68.1 -->
### What's new

Spell check and word count that know what is writing.

**Spell check leaves code alone.** Spell check now starts where your writing starts, so the template's setup, title details and helpers are no longer underlined. It also skips lines of Typst code (`#let`, `#set`, `#show`, `#import`, `#include`) and the conditions of `#if`, `#for` and `#while`, while still checking the text inside their brackets.

**Scratch notes don't pad the word count.** Notes to yourself in `#scratch[…]` are left out of every word count: the status bar, sections, your word-count goal, the outline and the Library.

**Cite right after a word.** Typing `@` brings up citation suggestions even with no space before it, as in `claim@smith2020`, so citing no longer means typing a space and deleting it afterwards. To write a plain at-sign, such as in an email address, type `\@`.

---

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
