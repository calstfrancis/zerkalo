<!-- zerkalo-release: 0.82.1 -->
### What's new

Moving into your Fond folder again now works.

**Moving in again picks up the copy already there.** After *Use old folder again*, moving in used to stop because the Fond folder already had a copy of your work folder. Now Zerkalo picks that copy up at the next start: files changed in the old folder since come in, files changed only in the copy stay, and if a file changed in both places nothing is copied and Zerkalo names it. The old folder is never changed.

**Skrizhal's CV elements file stays where it is.** Zerkalo reads it from its own place, so the move no longer copies it into the Fond folder, where nothing read it.

**Other backup locations are named first.** Backup locations other than origin keep everything up to the move but can't take the Fond folder's one backup; the move dialog now names them, and they start again if you switch back.

---

### Full changelog

See [CHANGELOG.md](CHANGELOG.md).
