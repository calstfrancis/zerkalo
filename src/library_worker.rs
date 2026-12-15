//! The Library's housekeeping, done on a thread of its own.
//!
//! Every few seconds the Library brings in labels, projects and notes that
//! arrived in the Zerkalo folder (a sync from another machine) and writes out
//! what changed here; after a save it reads the saved file again for its
//! title, word count and search text. All of that used to run on the window's
//! own thread, between keystrokes. On a fast disk nobody noticed; on a USB
//! stick, a network home folder or a large folder the window stuttered. The
//! worker has its own connection to the same library file, so the window never
//! waits for it.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use crate::library::Library;
use crate::library_export::ExportReport;

/// How often the folder is looked at.
const TICK: Duration = Duration::from_secs(3);

enum Job {
    Saved(PathBuf, Option<PathBuf>),
    Settings { export: bool, notes: bool },
}

/// The window's handle on the worker. Dropping every handle stops it.
#[derive(Clone)]
pub struct LibraryWorker {
    tx: Sender<Job>,
}

impl LibraryWorker {
    /// Starts the worker. `open` runs on the worker's thread and gives it its
    /// own connection to the library; if that fails the worker ends at once,
    /// and the window carries on without it.
    pub fn start(
        open: impl FnOnce() -> Option<Library> + Send + 'static,
        folder: PathBuf,
        backups: Option<PathBuf>,
        export: bool,
        notes: bool,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("library".into())
            .spawn(move || {
                let Some(mut lib) = open() else {
                    tracing::warn!("Library worker: couldn't open the library");
                    return;
                };
                let mut work = Housekeeping::new(folder, backups, export, notes);
                let mut next_tick = Instant::now();
                loop {
                    let wait = next_tick.saturating_duration_since(Instant::now());
                    match rx.recv_timeout(wait) {
                        Ok(Job::Saved(path, bib)) => {
                            // The bibliography Settings points at now, so the
                            // document's author tags follow a change to it.
                            lib.set_bibliography(bib);
                            if let Err(e) = lib.touch_saved(&path) {
                                tracing::warn!("Library: couldn't note a save: {e}");
                            }
                        }
                        Ok(Job::Settings { export, notes }) => {
                            work.export = export;
                            work.notes = notes;
                        }
                        Err(RecvTimeoutError::Timeout) => {
                            work.tick(&mut lib);
                            next_tick = Instant::now() + TICK;
                        }
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            })
            .ok();
        Self { tx }
    }

    /// A document was saved: index it again and note when. `bib` is the
    /// bibliography Settings points at, for the document's author tags.
    pub fn saved(&self, path: &Path, bib: Option<PathBuf>) {
        self.tx.send(Job::Saved(path.to_path_buf(), bib)).ok();
    }

    /// The Settings for writing the library out to the folder.
    pub fn settings(&self, export: bool, notes: bool) {
        self.tx.send(Job::Settings { export, notes }).ok();
    }
}

/// What the folder housekeeping remembers between ticks. The first tick of a
/// session also checks the files on disk; later ones trust what they last
/// wrote, which keeps them cheap.
struct Housekeeping {
    folder: PathBuf,
    backups: Option<PathBuf>,
    export: bool,
    notes: bool,
    last: Option<i64>,
    verified: bool,
    ticks: u32,
    tree: (usize, Option<std::time::SystemTime>),
    waiting: bool,
    syncs_seen: usize,
    notes_seen: Option<bool>,
    /// Whether a sync is running now, and how many have finished: the
    /// writing history's own, except in tests.
    sync_state: fn() -> (bool, usize),
}

fn git_sync_state() -> (bool, usize) {
    (
        crate::git_sync::sync_active(),
        crate::git_sync::syncs_finished(),
    )
}

impl Housekeeping {
    fn new(folder: PathBuf, backups: Option<PathBuf>, export: bool, notes: bool) -> Self {
        Self {
            tree: crate::library_restore::tree_stamp(&folder),
            folder,
            backups,
            export,
            notes,
            last: None,
            verified: false,
            ticks: 0,
            waiting: false,
            syncs_seen: crate::git_sync::syncs_finished(),
            notes_seen: None,
            sync_state: git_sync_state,
        }
    }

    /// One pass: merge in what the folder holds that the library hasn't
    /// agreed to yet, then write out anything in the library that isn't in
    /// the folder. Returns the export's report when it ran.
    fn tick(&mut self, lib: &mut Library) -> Option<ExportReport> {
        if !self.folder.is_dir() {
            return None;
        }
        // A sync is committing and pulling: a file changing now would make the
        // pull refuse and hold up the push of the writing. Wait it out.
        let (sync_running, syncs) = (self.sync_state)();
        if sync_running {
            return None;
        }
        self.ticks = self.ticks.wrapping_add(1);
        // Right after a sync (files may have arrived), and otherwise about once
        // a minute, look for files that have changed or arrived.
        let just_synced = syncs != self.syncs_seen;
        self.syncs_seen = syncs;
        let files_changed = just_synced
            || (self.ticks.is_multiple_of(20)
                && (crate::library_restore::tree_stamp(&self.folder) != self.tree || self.waiting));
        // Documents that arrived with the sync (a project started on another
        // machine) aren't in the library until it looks for them; their labels
        // and projects can only be merged in once they are.
        let arrived = just_synced
            && lib
                .refresh_directory(&self.folder)
                .map(|n| n > 0)
                .unwrap_or(false);
        if !self.export {
            return None;
        }
        let restore_now = !self.verified || files_changed || arrived;
        if restore_now {
            let r = crate::library_restore::restore(lib, &self.folder, self.backups.as_deref());
            self.waiting = r.waiting_for_document > 0;
            if r.changed_anything() || r.unreadable > 0 {
                tracing::info!(
                    "Library restore: {} documents, {} projects, {} labels added; {} unreadable, {} waiting",
                    r.documents,
                    r.projects,
                    r.labels_created,
                    r.unreadable,
                    r.waiting_for_document
                );
            }
            if r.changed_anything() {
                lib.set_note("restore_notice", &restore_notice(&r)).ok();
            }
        }

        let stamp = lib.change_stamp();
        if !restore_now
            && self.verified
            && self.last == Some(stamp)
            && self.notes_seen == Some(self.notes)
        {
            return None;
        }
        let report = crate::library_export::export(lib, &self.folder, restore_now, self.notes);
        self.notes_seen = Some(self.notes);
        self.verified = true;
        // Exporting records what it wrote, which moves the stamp itself.
        self.last = Some(lib.change_stamp());
        self.tree = crate::library_restore::tree_stamp(&self.folder);
        if report.written > 0 || report.left_alone > 0 || !report.errors.is_empty() {
            tracing::info!(
                "Library export: {} written, {} left alone (changed elsewhere), {} outside the folder",
                report.written,
                report.left_alone,
                report.outside_folder
            );
        }
        for e in &report.errors {
            tracing::warn!("Library export: {e}");
        }
        Some(report)
    }
}

fn restore_notice(r: &crate::library_restore::RestoreReport) -> String {
    let plural = |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    let mut text = format!(
        "Brought in labels, projects and notes from your Zerkalo folder: {}, {}, {} added. \
         A copy of the library from just before is in Zerkalo's data folder.",
        plural(r.documents, "document"),
        plural(r.projects, "project"),
        plural(r.labels_created, "label"),
    );
    if r.archived > 0 {
        text.push_str(&format!(
            " {} of the documents {} archived there, so {} in Archive, not All Documents.",
            r.archived,
            if r.archived == 1 { "was" } else { "were" },
            if r.archived == 1 { "it is" } else { "they are" },
        ));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    /// Housekeeping that sees no syncs, whatever other tests are doing.
    fn housekeeping(folder: &Path, export: bool) -> Housekeeping {
        let mut work = Housekeeping::new(folder.into(), None, export, false);
        work.sync_state = || (false, 0);
        work.syncs_seen = 0;
        work
    }

    fn doc(folder: &Path, name: &str) -> PathBuf {
        let path = folder.join(name);
        std::fs::write(&path, "= A heading\nSome words here.\n").unwrap();
        path
    }

    #[test]
    fn a_change_made_in_the_window_is_written_out_by_the_worker() {
        let data = TempDir::new().unwrap();
        let folder = TempDir::new().unwrap();
        let path = doc(folder.path(), "paper.typ");
        let mut window = Library::open_in(data.path()).unwrap();
        let id = window.upsert_document(&path).unwrap();
        let mut worker_lib = Library::open_in(data.path()).unwrap();
        let mut work = housekeeping(folder.path(), true);

        assert!(
            work.tick(&mut worker_lib).is_some(),
            "the first pass writes"
        );
        let after_first = worker_lib.change_stamp();
        assert_eq!(work.last, Some(after_first));
        window.set_pinned(id, true).unwrap();
        assert_ne!(
            worker_lib.change_stamp(),
            after_first,
            "a pin made through the window's connection moves the worker's stamp"
        );
        let report = work
            .tick(&mut worker_lib)
            .expect("the worker writes the pin out");
        assert!(report.written > 0, "{:?}", report.errors);
    }

    #[test]
    fn nothing_is_written_with_the_setting_off() {
        let folder = TempDir::new().unwrap();
        doc(folder.path(), "paper.typ");
        let mut lib = Library::open_in_memory();
        let mut work = housekeeping(folder.path(), false);
        assert!(work.tick(&mut lib).is_none());
        assert!(!folder.path().join(crate::library_export::DIR).exists());
    }

    #[test]
    fn a_save_is_indexed_on_the_worker() {
        let data = TempDir::new().unwrap();
        let folder = TempDir::new().unwrap();
        let path = doc(folder.path(), "sermon.typ");
        let dir = data.path().to_path_buf();
        let worker = LibraryWorker::start(
            move || Library::open_in(&dir).ok(),
            folder.path().into(),
            None,
            false,
            false,
        );
        worker.saved(&path, None);
        let window = Library::open_in(data.path()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let found = window
                .documents(
                    crate::library::LibraryFilter::All,
                    "",
                    crate::library::SortOrder::Title,
                )
                .unwrap()
                .iter()
                .any(|d| Path::new(&d.path) == path);
            if found {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the save never reached the library: {:?}",
                window
                    .documents(
                        crate::library::LibraryFilter::All,
                        "",
                        crate::library::SortOrder::Title
                    )
                    .unwrap()
                    .iter()
                    .map(|d| (d.title.clone(), d.path.clone()))
                    .collect::<Vec<_>>()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
