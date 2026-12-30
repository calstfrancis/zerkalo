//! The work folder in the shared Fond folder (`Documents/fond-<name>/Zerkalo`), through
//! fond-core's `fond-backup`.
//!
//! There the work folder has no repository of its own: the Fond folder's one repository
//! holds it, beside the other Fond apps' folders, and backs up to one private GitHub
//! repository, `fond-<name>`. Zerkalo commits only its own subfolder and brings in another
//! computer's changes only where nothing changed here, never rebasing, resetting or
//! force-pushing. `git_sync` hands its backups here whenever the folder is a Fond folder,
//! so nothing in Zerkalo can stage another app's files.
//!
//! Moving in copies the work folder, checks every file, and records the move; the old folder
//! and its repository are left as they are. Zerkalo then closes, and on the next start
//! ([`apply_pending_move`]) its settings, open documents and Library follow the folder, before
//! anything has opened a file from the old place.

use std::path::{Path, PathBuf};

use fond_backup::{Author, BackupError, CommitOptions, FondFolder, Profile, Remote};

use crate::git_sync::{PullResult, SyncResult};

/// Zerkalo's subfolder in the Fond folder.
pub const APP: &str = "Zerkalo";
/// Skrizhal's subfolder, where its `cv-elements.yaml` goes when Skrizhal moves in.
const SKRIZHAL: &str = "Skrizhal";

/// The Fond folder holding `path` (a file, a folder in it, or the Fond folder itself).
pub fn folder_holding(path: &Path) -> Option<FondFolder> {
    let lock_dir = fond_backup::fond_dir()?;
    path.ancestors()
        .filter(|dir| dir.join(".git").exists())
        .find_map(|dir| FondFolder::open(dir, &lock_dir).ok())
}

/// The person's Fond profile, if they have chosen a Fond name (in Porog).
pub fn profile() -> Option<Profile> {
    Profile::load(&fond_backup::fond_dir()?).ok().flatten()
}

/// Where the work folder was before it moved in, if it did.
pub fn old_work_dir() -> Option<PathBuf> {
    profile()?.moved_from.get(APP).cloned()
}

/// Who a commit is from: git's own settings, as a commit in `root` (the Fond folder, when
/// there is one yet) would read them, so a name set for that folder alone counts too.
fn author(root: Option<&Path>) -> Result<Author, String> {
    let cfg = match root.and_then(|r| git2::Repository::open(r).ok()) {
        Some(repo) => repo.config(),
        None => git2::Config::open_default(),
    }
    .map_err(|e| e.message().to_string())?;
    let get = |k: &str| cfg.get_string(k).ok().filter(|v| !v.trim().is_empty());
    match (get("user.name"), get("user.email")) {
        (Some(name), Some(email)) => Ok(Author { name, email }),
        _ => Err(
            "git doesn't know your name and email yet, so a backup can't say who \
                  made it"
                .to_string(),
        ),
    }
}

/// The Fond folder's backup repository: the one the profile records, or a new private
/// `fond-<name>` made now (and recorded) on the first backup.
fn repo_url(token: &str) -> Result<String, BackupError> {
    let fond_dir = fond_backup::fond_dir()
        .ok_or_else(|| BackupError::Profile("there's no home folder".into()))?;
    let profile = Profile::load(&fond_dir)?
        .ok_or_else(|| BackupError::Profile("there's no Fond name yet".into()))?;
    if let Some(url) = profile.repo.clone() {
        return Ok(url);
    }
    let url = fond_github::ensure_private_repo(APP, token, &profile.repo_name()).map_err(|e| {
        if e.is_unauthorized() {
            BackupError::SignInExpired
        } else if e.is_offline() {
            BackupError::Offline(e.to_string())
        } else {
            BackupError::PushRejected(e.to_string())
        }
    })?;
    // Read again before saving, so a change another app made meanwhile isn't lost.
    let mut latest = Profile::load(&fond_dir)?
        .ok_or_else(|| BackupError::Profile("there's no Fond name yet".into()))?;
    latest.repo = Some(url.clone());
    latest.save(&fond_dir)?;
    Ok(url)
}

/// A fond-backup error as a sentence.
pub fn explain(e: &BackupError) -> String {
    match e {
        BackupError::FolderMissing(p) => format!(
            "Your Fond folder isn't at {} any more. Zerkalo won't make a new one in its place.",
            p.display()
        ),
        BackupError::MassDeletion {
            deleted, tracked, ..
        } => format!(
            "{deleted} of the {tracked} files in your work folder are gone since the last \
             backup, so nothing was backed up, in case that was a mistake."
        ),
        BackupError::BothChanged(files) => format!(
            "The same files changed here and on another computer ({}). Nothing was \
             overwritten.",
            files.join(", ")
        ),
        BackupError::LocalEditsInTheWay(files) => format!(
            "Another computer changed files that have changes here not yet backed up ({}). \
             Nothing was overwritten.",
            files.join(", ")
        ),
        BackupError::NestedRepo(p) => format!(
            "{} has a git repository of its own inside the Fond folder, so nothing was \
             backed up.",
            p.display()
        ),
        BackupError::SignInExpired => "GitHub turned the sign-in away; sign in again.".into(),
        BackupError::Offline(_) => "GitHub can't be reached; you may be offline.".into(),
        BackupError::LockBusy => "Another Fond app is backing up; try again shortly.".into(),
        BackupError::ChangedInBoth(files) => format!(
            "These files changed both in the old work folder and in the Fond folder's copy \
             since the move: {}. Nothing was copied; make each the same in both places, then \
             try again.",
            files.join(", ")
        ),
        other => other.to_string(),
    }
}

fn is_auth(e: &BackupError) -> bool {
    matches!(e, BackupError::SignInExpired)
}

/// Commit the work folder's own files, then, with a sign-in, back the whole Fond folder up.
pub fn sync(folder: &FondFolder, token: Option<&str>) -> SyncResult {
    let mut result = SyncResult {
        committed: false,
        pushed: false,
        commit_message: String::new(),
        error: None,
        push_errors: Vec::new(),
        auth_failed: false,
    };
    let author = match author(Some(folder.root())) {
        Ok(a) => a,
        Err(e) => {
            result.error = Some(e);
            return result;
        }
    };
    match folder.commit_app(APP, &author, &CommitOptions::default()) {
        Ok(done) => {
            result.committed = done.commit.is_some();
            if !done.too_large.is_empty() {
                result.push_errors.push(format!(
                    "(fond) Left out, too large for GitHub: {}",
                    done.too_large.join(", ")
                ));
            }
        }
        Err(e) => {
            result.error = Some(explain(&e));
            return result;
        }
    }
    let Some(token) = token.filter(|t| !t.is_empty()) else {
        result.auth_failed = true;
        result
            .push_errors
            .push("(fond) Not signed in to GitHub".to_string());
        return result;
    };
    let synced = repo_url(token).and_then(|url| {
        folder.sync(
            &Remote {
                url,
                token: Some(token.to_string()),
            },
            &author,
        )
    });
    match synced {
        Ok(out) => result.pushed = out.pushed,
        Err(e) => {
            result.auth_failed = is_auth(&e);
            result.push_errors.push(format!("(fond) {}", explain(&e)));
        }
    }
    result
}

/// "Get latest": commit what changed here, then bring in (and send) the Fond folder's
/// changes. Only files unchanged on this side are written.
pub fn pull(folder: &FondFolder, token: Option<&str>) -> PullResult {
    let mut result = PullResult::default();
    let author = match author(Some(folder.root())) {
        Ok(a) => a,
        Err(e) => {
            result.error = Some(e);
            return result;
        }
    };
    match folder.commit_app(APP, &author, &CommitOptions::default()) {
        Ok(done) => result.saved_local_edits = done.commit.is_some(),
        Err(e) => {
            result.error = Some(explain(&e));
            return result;
        }
    }
    let Some(token) = token.filter(|t| !t.is_empty()) else {
        result.auth_failed = true;
        result.error = Some("Not signed in to GitHub.".into());
        return result;
    };
    let synced = repo_url(token).and_then(|url| {
        folder.sync(
            &Remote {
                url,
                token: Some(token.to_string()),
            },
            &author,
        )
    });
    match synced {
        Ok(out) => {
            let prefix = format!("{APP}/");
            let ours: Vec<String> = out
                .brought_in
                .iter()
                .filter_map(|p| p.strip_prefix(&prefix).map(str::to_string))
                .collect();
            result.new_commits = usize::from(!ours.is_empty());
            result.changed_files = ours.into_iter().take(8).collect();
        }
        Err(BackupError::BothChanged(_)) | Err(BackupError::LocalEditsInTheWay(_)) => {
            result.conflict = true;
        }
        Err(e) => {
            result.auth_failed = is_auth(&e);
            result.error = Some(explain(&e));
        }
    }
    result
}

/// A CV elements file that Skrizhal has since moved into the Fond folder is read from
/// there: the path in Zerkalo's settings still names the old file, which Skrizhal no
/// longer writes.
pub fn cv_elements_path(configured: &Path) -> PathBuf {
    let Some(profile) = profile() else {
        return configured.to_path_buf();
    };
    if profile.moved_from.get(SKRIZHAL).map(PathBuf::as_path) != Some(configured) {
        return configured.to_path_buf();
    }
    let Some(name) = configured.file_name() else {
        return configured.to_path_buf();
    };
    let moved = profile.folder.join(SKRIZHAL).join(name);
    if moved.is_file() {
        moved
    } else {
        configured.to_path_buf()
    }
}

// ── Moving in and back ──────────────────────────────────────────────────────
//
// Both directions happen at the next start, before the window opens anything: Zerkalo
// closes, and nothing can be typed into a document or saved into the old folder between
// the copy and the switch.

/// Ask for the work folder `old` to move into the Fond folder at the next start. Nothing is
/// copied yet. Returns where it will be.
pub fn request_move_in(old: &Path) -> Result<PathBuf, String> {
    let profile = profile().ok_or("choose your Fond name in Porog first (menu, Your Fond)")?;
    if profile.moved_from.contains_key(APP) || folder_holding(old).is_some() {
        return Err("this work folder is already in your Fond folder".into());
    }
    // A copy already there (an earlier move, or another computer's) is picked up at the
    // start-up move, by fond-backup's three-way rule; nothing in it is overwritten that isn't
    // already in its backup.
    let to = profile.folder.join(APP);
    set_pending(old, &to)?;
    Ok(to)
}

/// Whether the Fond folder already holds a copy of the work folder, which moving in picks up.
pub fn copy_waiting() -> bool {
    profile()
        .map(|p| p.folder.join(APP))
        .is_some_and(|to| std::fs::read_dir(to).is_ok_and(|mut d| d.next().is_some()))
}

/// The CV elements files in the work folder `old` that stay out of its move, relative to it.
/// Zerkalo reads the CV elements file by its own path, which a move doesn't change (see
/// `cv_elements_path`), and Skrizhal writes it there, so a copy in the Fond folder would be a
/// stale duplicate nothing reads: the file named in Zerkalo's settings, the file Skrizhal
/// moved in from, and Skrizhal's default file (`~/Documents/Zerkalo/cv-elements.yaml`).
pub fn left_out_of_move(old: &Path) -> Vec<PathBuf> {
    let configured = crate::config::shared().borrow().cv_elements_path.clone();
    let skrizhal = profile().and_then(|p| p.moved_from.get(SKRIZHAL).cloned());
    let default = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Documents/Zerkalo/cv-elements.yaml"));
    cv_files_inside(old, [configured, skrizhal, default])
}

fn cv_files_inside(old: &Path, candidates: [Option<PathBuf>; 3]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = candidates
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let rel = p.strip_prefix(old).ok()?;
            (!rel.as_os_str().is_empty()).then(|| rel.to_path_buf())
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The work folder's other backup locations (every remote but `origin`), which stay with the
/// old folder after a move: the Fond folder keeps one backup for every Fond app, and those
/// locations hold the old folder's history, so they can't take the Fond folder's.
pub fn backups_left_behind(work_dir: &Path) -> Vec<(String, String)> {
    let Some(root) = crate::git_sync::git_repo_root(work_dir) else {
        return Vec::new();
    };
    let same = |a: &Path, b: &Path| match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    };
    if !same(&root, work_dir) {
        return Vec::new();
    }
    crate::git_sync::list_backup_remotes(&root)
}

/// Ask to switch back, at the next start, to the work folder as it was before it moved in.
/// Nothing is deleted: the copy in the Fond folder stays, and so does its backup.
pub fn request_move_back(current: &Path) -> Result<PathBuf, String> {
    let fond_dir = fond_backup::fond_dir().ok_or("there's no home folder")?;
    let old = old_work_dir().ok_or("the work folder didn't move in from another folder")?;
    if !old.is_dir() {
        return Err(format!(
            "the old work folder isn't at {} any more",
            old.display()
        ));
    }
    fond_backup::move_app_back(&fond_dir, APP).map_err(|e| explain(&e))?;
    set_pending(current, &old)?;
    Ok(old)
}

fn set_pending(from: &Path, to: &Path) -> Result<(), String> {
    crate::config::update(|c| c.fond_pending_move = Some((from.to_path_buf(), to.to_path_buf())))
        .map_err(|e| e.to_string())
}

/// `path` with the folder `from` swapped for `to`, if it is in `from`.
fn moved(path: &Path, from: &Path, to: &Path) -> Option<PathBuf> {
    path.strip_prefix(from).ok().map(|rest| to.join(rest))
}

thread_local! {
    static STARTUP_NOTE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// What the start-up move did, to tell the person once the window is up.
pub fn take_startup_note() -> Option<String> {
    STARTUP_NOTE.with(|n| n.borrow_mut().take())
}

fn note(text: String) {
    STARTUP_NOTE.with(|n| *n.borrow_mut() = Some(text));
}

/// At start-up, before the window opens anything: carry out a requested move. Moving in
/// copies the work folder into the Fond folder and checks every file (the old folder is
/// only read); either way Zerkalo's settings, open documents and Library then follow the
/// folder, so nothing opens the copy left behind. If the copy fails, nothing switches.
pub fn apply_pending_move() {
    let shared = crate::config::shared();
    let Some((from, to)) = shared.borrow().fond_pending_move.clone() else {
        return;
    };
    let profile = profile();
    let copy_in = profile
        .as_ref()
        .is_some_and(|p| p.folder.join(APP) == to && !p.moved_from.contains_key(APP));
    if copy_in {
        let fond_dir = fond_backup::fond_dir();
        let done = author(None).and_then(|who| {
            let fond_dir = fond_dir.ok_or("there's no home folder")?;
            let opts = fond_backup::MoveOptions {
                leave_out: left_out_of_move(&from),
                ..Default::default()
            };
            fond_backup::move_app_in_with(&fond_dir, APP, &from, &who, &opts).map_err(|e| match e {
                BackupError::TargetNotEmpty(p) => format!(
                    "{} already has files, from an earlier move; nothing was copied over them",
                    p.display()
                ),
                other => explain(&other),
            })
        });
        match done {
            Ok(fond_backup::Moved {
                picked_up: Some(p),
                dir,
                files,
                ..
            }) => {
                let kept = p.kept.len() + p.kept_newer.len();
                let mut text = format!(
                    "Zerkalo picked up your work folder already in {}, with {} {} changed in the \
                     old folder since.",
                    dir.display(),
                    files,
                    if files == 1 { "file" } else { "files" }
                );
                if kept > 0 {
                    text.push_str(&format!(
                        " {kept} {} that only the Fond copy had or changed {} kept.",
                        if kept == 1 { "file" } else { "files" },
                        if kept == 1 { "was" } else { "were" }
                    ));
                }
                text.push_str(&format!(
                    " The old folder is still at {}, unchanged.",
                    from.display()
                ));
                note(text)
            }
            Ok(m) => note(format!(
                "Your work folder is now in {} ({} files copied and checked). The old folder \
                 is still at {}, unchanged.",
                m.dir.display(),
                m.files,
                from.display()
            )),
            Err(e) => {
                note(format!(
                    "Your work folder wasn't moved into the Fond folder: {e} Zerkalo is working \
                     from {} as before.",
                    from.display()
                ));
                let _ = crate::config::update(|c| c.fond_pending_move = None);
                return;
            }
        }
    }
    if !to.is_dir() {
        tracing::warn!(
            "The work folder {} isn't there; not switching to it",
            to.display()
        );
        note(format!(
            "Zerkalo didn't switch to {}, because it isn't there.",
            to.display()
        ));
        let _ = crate::config::update(|c| c.fond_pending_move = None);
        return;
    }
    if !copy_in {
        note(format!("Zerkalo is working from {} again.", to.display()));
    }
    match crate::library::Library::open() {
        Ok(lib) => match lib.relocate_folder(&from, &to) {
            Ok(n) => tracing::info!("Library: {n} documents follow the work folder"),
            Err(e) => tracing::warn!("Library couldn't follow the work folder: {e}"),
        },
        Err(e) => tracing::warn!("Library couldn't be opened to follow the work folder: {e}"),
    }
    let mut session = crate::session::Session::load();
    let swap = |p: &PathBuf| moved(p, &from, &to).unwrap_or_else(|| p.clone());
    session.open_files = session.open_files.iter().map(swap).collect();
    session.active_file = session.active_file.as_ref().map(swap);
    session.cursor_positions = session
        .cursor_positions
        .iter()
        .map(|(p, pos)| (swap(p), *pos))
        .collect();
    session.save();
    let _ = crate::config::update(|c| {
        c.work_dir = to.clone();
        c.recent_files = c.recent_files.iter().map(swap).collect();
        c.recent_projects = c.recent_projects.iter().map(swap).collect();
        c.output_dir = c.output_dir.as_ref().map(swap);
        c.bib_path = c.bib_path.as_ref().map(swap);
        c.last_export_dir = c.last_export_dir.as_ref().map(swap);
        // The CV elements file stays where Skrizhal writes it; see `cv_elements_path`.
        c.fond_pending_move = None;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_follows_its_folder_and_others_stay() {
        let from = Path::new("/home/a/Documents/Zerkalo");
        let to = Path::new("/home/a/Documents/fond-svoboda/Zerkalo");
        assert_eq!(
            moved(
                Path::new("/home/a/Documents/Zerkalo/essays/a.typ"),
                from,
                to
            ),
            Some(PathBuf::from(
                "/home/a/Documents/fond-svoboda/Zerkalo/essays/a.typ"
            ))
        );
        assert_eq!(
            moved(Path::new("/home/a/Documents/Zerkalo2/a.typ"), from, to),
            None
        );
        assert_eq!(moved(Path::new("/home/a/notes.typ"), from, to), None);
    }

    #[test]
    fn only_cv_files_inside_the_work_folder_stay_out_of_the_move() {
        let old = Path::new("/home/a/Documents/Zerkalo");
        assert_eq!(
            cv_files_inside(
                old,
                [
                    Some(PathBuf::from("/home/a/Documents/Zerkalo/cv-elements.yaml")),
                    Some(PathBuf::from("/home/a/cv/cv-elements.yaml")),
                    Some(PathBuf::from("/home/a/Documents/Zerkalo/cv-elements.yaml")),
                ]
            ),
            vec![PathBuf::from("cv-elements.yaml")]
        );
        assert!(cv_files_inside(old, [None, None, Some(old.to_path_buf())]).is_empty());
    }
}
