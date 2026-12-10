<!-- zerkalo-release: 0.72.0 -->
### What's new

Hide every citation-needed marker at once.

**A clean copy, with one switch.** The **CITATION NEEDED** markers are meant to stand out while you draft, but sometimes you want to see or print the piece without them: to read it through as a reader would, or to send a draft to someone before every source is found. New documents now have a `#let rem-hidden = false` line in their setup, right beside the `#rem` definition. Change `false` to `true` and every marker disappears from the preview, the PDF and print. Change it back and they all return.

The sentences close up around the hidden markers, so `founded #rem[].` reads "founded." and not "founded .", and words on either side of a marker keep a single space between them. Your markers and the notes inside them stay in the document the whole time; only the printed page changes.

Documents made before this release don't have the switch.

---

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
