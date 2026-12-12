<!-- zerkalo-release: 0.73.1 -->
### What's new

A safer JSON reader.

The library Zerkalo uses to read JSON files is updated to its latest version, which closes three security advisories against the old one: a crash on deeply nested input from an untrusted source, a crash on one kind of malformed key, and a check that was skipped when reading raw values. Nothing you see in the app changes.

---

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
