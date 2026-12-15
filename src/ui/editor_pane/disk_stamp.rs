//! Noticing when an open document's file is changed by something other than
//! Zerkalo: a sync folder (pCloud, Nextcloud, Syncthing), another editor, a
//! `git pull` in a terminal, Kartoteka.
//!
//! Each open tab remembers what its file looked like the last time Zerkalo
//! read or wrote it: the modification time, the size and a hash of the text.
//! A file whose time or size has moved and whose text no longer matches is
//! one that changed underneath Zerkalo. Without this, the text on screen was
//! written straight over the newer file at the next autosave, and nothing kept
//! what had arrived.

use super::*;
use std::hash::{Hash, Hasher};
use std::time::SystemTime;

/// What an open document's file looked like when Zerkalo last read or wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DiskStamp {
    mtime: Option<SystemTime>,
    len: u64,
    hash: u64,
}

pub(crate) fn text_hash(text: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

impl DiskStamp {
    /// The stamp for `path` as it is now, taking the text's hash from `known`
    /// when the caller already holds exactly what is on disk.
    pub(crate) fn now(path: &std::path::Path, known: Option<&str>) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        let hash = match known {
            Some(text) => text_hash(text),
            None => text_hash(&std::fs::read_to_string(path).ok()?),
        };
        Some(Self {
            mtime: meta.modified().ok(),
            len: meta.len(),
            hash,
        })
    }

    /// Whether the file's time or size has moved since this stamp. Cheap: no read.
    pub(crate) fn metadata_moved(&self, path: &std::path::Path) -> bool {
        match std::fs::metadata(path) {
            Ok(meta) => meta.modified().ok() != self.mtime || meta.len() != self.len,
            // A file that disappeared isn't "newer writing"; deletion is handled
            // by the missing-file paths.
            Err(_) => false,
        }
    }
}

/// What `outside_changes` found.
#[derive(Debug, Default)]
pub struct OutsideChanges {
    /// Documents with no unsaved typing whose file now holds other text.
    pub arrived: Vec<(PathBuf, String)>,
    /// Documents with unsaved typing whose file changed underneath them, with
    /// the file's text.
    pub under_typing: Vec<(PathBuf, String)>,
}

/// Sorts one changed file: `None` if nothing really changed (the same text was
/// written again, or the file now holds exactly what's on screen).
pub(crate) fn classify(
    stamp_hash: u64,
    disk: &str,
    on_screen: &str,
    modified: bool,
) -> Option<bool /* has unsaved typing */> {
    let disk_hash = text_hash(disk);
    if disk_hash == stamp_hash || disk == on_screen {
        return None;
    }
    Some(modified)
}

impl EditorPane {
    /// Records what `path`'s file looks like now. `known` is its exact text if
    /// the caller has it (just written or just read); otherwise the file is read.
    pub(crate) fn restamp(&self, path: &std::path::Path, known: Option<&str>) {
        let stamp = DiskStamp::now(path, known);
        if let Some(tab) = self.state.borrow_mut().tabs.get_mut(path) {
            tab.disk_stamp = stamp;
        }
    }

    /// Records every open document's file as it is now, without reporting
    /// anything: used after something Zerkalo itself did (a sync, a restore)
    /// has been handled.
    pub fn restamp_all(&self) {
        let paths: Vec<PathBuf> = self.state.borrow().tabs.keys().cloned().collect();
        for p in paths {
            self.restamp(&p, None);
        }
    }

    /// Open documents whose file was changed by something other than Zerkalo
    /// since Zerkalo last read or wrote it. Each one found is restamped, so it
    /// is reported once.
    pub fn outside_changes(&self) -> OutsideChanges {
        let candidates: Vec<(PathBuf, u64, String, bool)> = {
            let state = self.state.borrow();
            state
                .tabs
                .iter()
                .filter_map(|(path, tab)| {
                    let stamp = tab.disk_stamp.as_ref()?;
                    if !stamp.metadata_moved(path) {
                        return None;
                    }
                    let (s, e) = tab.buffer.bounds();
                    Some((
                        path.clone(),
                        stamp.hash,
                        tab.buffer.text(&s, &e, true).to_string(),
                        tab.modified,
                    ))
                })
                .collect()
        };
        let mut found = OutsideChanges::default();
        for (path, stamp_hash, on_screen, modified) in candidates {
            let Ok(disk) = std::fs::read_to_string(&path) else {
                continue;
            };
            self.restamp(&path, Some(&disk));
            match classify(stamp_hash, &disk, &on_screen, modified) {
                None => {}
                Some(true) => found.under_typing.push((path, disk)),
                Some(false) => found.arrived.push((path, disk)),
            }
        }
        found
    }

    /// Before writing `path`: if its file was changed by something else since
    /// Zerkalo last read or wrote it, hands that text to the listener (which
    /// keeps it as a saved version) so the save below can't lose it.
    pub(super) fn guard_outside_change(&self, path: &std::path::Path, about_to_write: &str) {
        let stamp = self
            .state
            .borrow()
            .tabs
            .get(path)
            .and_then(|t| t.disk_stamp.clone());
        let Some(stamp) = stamp else { return };
        if !stamp.metadata_moved(path) {
            return;
        }
        let Ok(disk) = std::fs::read_to_string(path) else {
            return;
        };
        if classify(stamp.hash, &disk, about_to_write, true).is_none() {
            return;
        }
        if let Some(f) = self.on_overwrite_outside_change.borrow().as_ref() {
            f(path.to_path_buf(), disk);
        }
    }

    /// Called with a document's path and the text its file held, just before a
    /// save replaces writing that arrived from outside Zerkalo.
    pub fn set_on_overwrite_outside_change(&self, f: impl Fn(PathBuf, String) + 'static) {
        *self.on_overwrite_outside_change.borrow_mut() = Some(Box::new(f));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_text_written_again_is_not_a_change() {
        let h = text_hash("words");
        assert_eq!(classify(h, "words", "words and more", true), None);
    }

    #[test]
    fn a_file_that_now_matches_the_screen_is_not_a_change() {
        let h = text_hash("old");
        assert_eq!(classify(h, "new", "new", false), None);
    }

    #[test]
    fn other_text_is_a_change_sorted_by_unsaved_typing() {
        let h = text_hash("old");
        assert_eq!(classify(h, "from pcloud", "old", false), Some(false));
        assert_eq!(
            classify(h, "from pcloud", "old plus typing", true),
            Some(true)
        );
    }

    #[test]
    fn a_stamp_notices_a_rewrite_by_size_or_time() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.typ");
        std::fs::write(&p, "one").unwrap();
        let stamp = DiskStamp::now(&p, Some("one")).unwrap();
        assert!(!stamp.metadata_moved(&p));
        std::fs::write(&p, "one two").unwrap();
        assert!(stamp.metadata_moved(&p));
        assert_ne!(stamp.hash, text_hash("one two"));
    }
}
