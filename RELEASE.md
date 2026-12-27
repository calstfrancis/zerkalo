<!-- zerkalo-release: 0.80.1 -->
### What's new

A small fix for a library that opens from two places at once.

**Both openings wait their turn.** When two connections opened a brand-new library at the same moment, one of them could be refused with "database is locked". If that was the Library's background worker, saves stopped reaching the Library for the rest of the session. Now each waits for the other.

---

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
