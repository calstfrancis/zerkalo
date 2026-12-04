<!-- zerkalo-release: 0.68.0 -->
### What's new

Notes to yourself, on the page.

**Scratch notes.** A place to think on the page without touching your writing: what a paragraph still needs, a source to track down, a question for your supervisor. Write `#scratch[…]` beside the paragraph or section it's about, and it prints small, grey and bulleted between two thin rules, so you see it as you read your draft back but never mistake it for the text. Give it several brackets for several bullets, or write a list inside one.

**One key to make a note.** Select some text and press Ctrl+Shift+N, or click the new pencil button on the format bar, and it becomes a scratch note; do it again to turn it back into text. Older documents get the definition added for you the first time. When the work is ready to hand in, one line in the document's setup (`#let scratch(..notes) = none`) leaves every note out of the PDF while keeping them in your file. The Typst cheatsheet has a new section on when and how to use them.

**Verbatim documents survive a style change.** Changing the citation style of a Verbatim document used to remove the helpers that lay out the numbered script, so the document stopped compiling. They now stay where they are.

---

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
