//! Git sync, the GitHub token prompt, and the backup-remote manager.
//! Split out of `app_window.rs`.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Label, Orientation};
use libadwaita as adw;

use super::show_alert;
use crate::config::Config;
use crate::git_sync;
use crate::ui::notify::Say;

/// What the small dot overlaid on the header's sync icon shows: nothing
/// waiting to back up, work waiting to be backed up, or the last attempt
/// failing outright. Driven from every path that changes sync state — the
/// manual button, the quiet periodic auto-backup, and the on-quit backup —
/// so the badge can never read "all backed up" while a push has actually
/// failed.
pub(super) enum SyncBadge {
    Clear,
    Pending,
    Failed,
}

/// The badge's look and words for each state. Waiting and failed differ by
/// shape (a dot, an exclamation mark) as well as colour, so they can be told
/// apart without seeing colour.
fn badge_parts(state: &SyncBadge) -> Option<(&'static str, &'static str, &'static str)> {
    match state {
        SyncBadge::Clear => None,
        SyncBadge::Pending => Some((
            "\u{25cf}",
            "warning",
            "Changes here that aren't backed up online yet",
        )),
        SyncBadge::Failed => Some((
            "!",
            "error",
            "Not backed up online yet \u{2014} your work is safe on this computer",
        )),
    }
}

pub(super) fn set_sync_badge(badge: &Label, state: SyncBadge) {
    let was_failed = badge.is_visible() && badge.has_css_class("error");
    badge.remove_css_class("warning");
    badge.remove_css_class("error");
    let Some((mark, class, words)) = badge_parts(&state) else {
        badge.set_visible(false);
        return;
    };
    badge.set_text(mark);
    badge.add_css_class(class);
    badge.set_tooltip_text(Some(words));
    badge.update_property(&[gtk4::accessible::Property::Label(words)]);
    badge.set_visible(true);
    if matches!(state, SyncBadge::Failed) && !was_failed {
        super::super::a11y::announce(badge, words);
    }
}

/// Recomputes "is there anything waiting to back up" from the working
/// tree's actual git status and updates the badge accordingly. Never
/// downgrades a known `Failed` state to `Pending` on its own — that only
/// clears once an actual sync attempt (`do_sync`/`auto_sync_quiet`)
/// succeeds — but does clear it back to `Pending`/`Clear` once nothing's
/// dirty, since "failed to back up something that no longer exists" isn't
/// worth staying red over.
///
/// Called from three places so the badge never lags behind reality by more
/// than an idle main-loop turn: once at startup, every 30s from the quiet
/// auto-backup poll, and immediately after every save (`editor_extras.rs`'s
/// `on_file_dirty` hook) — that last one is what makes the badge light up
/// the moment you save, rather than up to 30s later.
/// Whether Zerkalo may back this folder up without being asked: the work
/// folder's own repository, or one the person agreed to earlier. Any other
/// git folder a file happens to sit in is left alone.
pub(super) fn auto_sync_allowed(root: &std::path::Path) -> bool {
    let cfg = crate::config::shared();
    let cfg = cfg.borrow();
    git_sync::repo_allowed(root, &cfg.work_dir, &cfg.sync_repos)
}

/// Remembers that this folder may be backed up on its own from now on.
pub(super) fn allow_auto_sync(root: &std::path::Path) {
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let _ = crate::config::update(|c| {
        if !c.sync_repos.contains(&root) {
            c.sync_repos.push(root);
        }
    });
}

/// What a look at the folder found, gathered off the main thread: `git`
/// can take a while on a big folder or a slow disk, and the keyring can hang.
pub(super) struct Probe {
    pub root: PathBuf,
    /// Something is waiting to be backed up, and Zerkalo may back it up.
    pub pending: bool,
    pub token: Option<String>,
}

static PROBING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Finds the git folder for `dir` (or `fallback`), whether it is waiting to
/// be backed up, and — only if `want_token` and something is — the GitHub
/// token. `None` if a previous look is still running.
pub(super) async fn probe(
    dir: Option<PathBuf>,
    fallback: PathBuf,
    want_token: bool,
) -> Option<Probe> {
    use std::sync::atomic::Ordering;
    if PROBING.swap(true, Ordering::SeqCst) {
        return None;
    }
    let (work_dir, listed) = {
        let cfg = crate::config::shared();
        let cfg = cfg.borrow();
        (cfg.work_dir.clone(), cfg.sync_repos.clone())
    };
    let found = gtk4::gio::spawn_blocking(move || {
        let root = dir
            .and_then(|d| git_sync::git_repo_root(&d))
            .unwrap_or(fallback);
        let pending = git_sync::repo_allowed(&root, &work_dir, &listed)
            && git_sync::has_remote(&root)
            && !git_sync::changed_files(&root).is_empty();
        let token = (want_token && pending)
            .then(crate::secret_store::load_github_token)
            .flatten();
        Probe {
            root,
            pending,
            token,
        }
    })
    .await;
    PROBING.store(false, Ordering::SeqCst);
    found.ok()
}

pub(super) fn apply_badge(badge: &Label, pending: bool) {
    if pending {
        if !badge.has_css_class("error") {
            set_sync_badge(badge, SyncBadge::Pending);
        }
    } else {
        set_sync_badge(badge, SyncBadge::Clear);
    }
}

pub(super) fn refresh_badge(root: &std::path::Path, badge: &Label) {
    let (root, badge) = (root.to_path_buf(), badge.clone());
    glib::spawn_future_local(async move {
        if let Some(p) = probe(None, root, false).await {
            apply_badge(&badge, p.pending);
        }
    });
}

pub(super) fn do_sync(
    root: PathBuf,
    window: adw::ApplicationWindow,
    overlay: adw::ToastOverlay,
    btn: Button,
    badge: Label,
    token: Option<String>,
    current_config: Rc<RefCell<Config>>,
) {
    use std::sync::mpsc::TryRecvError;

    btn.set_sensitive(false);

    let root_for_thread = root.clone();
    let (tx, rx) = std::sync::mpsc::sync_channel::<git_sync::SyncResult>(1);
    std::thread::spawn(move || {
        tx.send(git_sync::sync(&root_for_thread, token.as_deref()))
            .ok();
    });

    let rx = Rc::new(rx);
    glib::timeout_add_local(Duration::from_millis(100), move || match rx.try_recv() {
        Ok(result) => {
            btn.set_sensitive(true);
            show_sync_result(
                &window,
                &overlay,
                &badge,
                result,
                root.clone(),
                current_config.clone(),
            );
            glib::ControlFlow::Break
        }
        Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(TryRecvError::Disconnected) => {
            btn.set_sensitive(true);
            glib::ControlFlow::Break
        }
    });
}

/// "Get latest from GitHub": brings everything backed up online down to this
/// computer, sending nothing back — for sitting down at another machine and
/// picking up work in progress. Edits made here and not yet backed up are
/// saved as a version first, so nothing is lost.
pub(super) fn do_pull(
    root: PathBuf,
    window: adw::ApplicationWindow,
    overlay: adw::ToastOverlay,
    badge: Label,
    token: Option<String>,
    current_config: Rc<RefCell<Config>>,
) {
    use std::sync::mpsc::TryRecvError;

    overlay.say({
        let t = adw::Toast::new("Getting the latest from GitHub…");
        t.set_timeout(2);
        t
    });
    let root_for_thread = root.clone();
    let (tx, rx) = std::sync::mpsc::sync_channel::<git_sync::PullResult>(1);
    std::thread::spawn(move || {
        tx.send(git_sync::pull(&root_for_thread, token.as_deref()))
            .ok();
    });

    let rx = Rc::new(rx);
    glib::timeout_add_local(Duration::from_millis(150), move || match rx.try_recv() {
        Ok(result) => {
            show_pull_result(
                &window,
                &overlay,
                &badge,
                result,
                root.clone(),
                current_config.clone(),
            );
            glib::ControlFlow::Break
        }
        Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(TryRecvError::Disconnected) => glib::ControlFlow::Break,
    });
}

fn show_pull_result(
    window: &adw::ApplicationWindow,
    overlay: &adw::ToastOverlay,
    badge: &Label,
    result: git_sync::PullResult,
    root: PathBuf,
    current_config: Rc<RefCell<Config>>,
) {
    if result.saved_local_edits {
        // The edits made here are safe, but still not backed up online.
        set_sync_badge(badge, SyncBadge::Pending);
    }
    if let Some(err) = result.error {
        if result.auth_failed {
            show_github_token_dialog(
                window,
                overlay,
                badge.clone(),
                root,
                current_config,
                "Zerkalo's sign-in to GitHub has stopped working, so it can't get your writing. \
                 Paste an access code below to reconnect.\n\nTo get one: on github.com, go to \
                 Settings → Developer settings → Personal access tokens, and create one there.",
            );
        } else {
            show_alert(
                window,
                "Couldn't get the latest",
                &nothing_changed_message(&err),
            );
        }
        return;
    }
    if result.conflict {
        let dlg = crate::ui::confirm::Alert::new(
            Some(window),
            Some("Online and this computer disagree"),
            Some(
                "The same part of a document was changed here and online, so Zerkalo hasn't \
                 combined them. Nothing was lost or changed — what's on this computer is still \
                 here, and the online copy is untouched.\n\nIf the online version is the one \
                 you want, you can use it instead; what's only on this computer is kept in a \
                 saved copy first.",
            ),
        );
        dlg.add_response("leave", "Leave as it is");
        dlg.add_response("force", "Use GitHub's Version…");
        dlg.set_response_appearance("force", adw::ResponseAppearance::Destructive);
        dlg.set_default_response(Some("leave"));
        dlg.set_close_response("leave");
        let (w, o, b, r, c) = (
            window.clone(),
            overlay.clone(),
            badge.clone(),
            root.clone(),
            current_config.clone(),
        );
        dlg.connect_response(None, move |dlg, response| {
            dlg.close();
            if response == "force" {
                confirm_force_pull(&w, &o, &b, r.clone(), c.clone());
            }
        });
        dlg.present();
        return;
    }
    if result.nothing_online {
        overlay.say(adw::Toast::new(
            "Nothing has been backed up online from this folder yet",
        ));
        return;
    }
    if result.new_commits == 0 {
        overlay.say(adw::Toast::new("You already have the latest"));
        return;
    }
    let names = {
        let shown: Vec<&str> = result
            .changed_files
            .iter()
            .take(3)
            .map(String::as_str)
            .collect();
        let more = result.changed_files.len().saturating_sub(3);
        match (shown.is_empty(), more) {
            (true, _) => String::new(),
            (false, 0) => format!(": {}", shown.join(", ")),
            (false, n) => format!(": {} and {n} more", shown.join(", ")),
        }
    };
    let what = if result.new_commits == 1 {
        "1 change".to_string()
    } else {
        format!("{} changes", result.new_commits)
    };
    let t = adw::Toast::new(&format!("Got {what} from GitHub{names}"));
    t.set_timeout(6);
    overlay.say(t);
}

/// Asks before replacing this computer's copy with the online one — the one
/// destructive thing here, so it's two steps and says exactly what is kept.
pub(super) fn confirm_force_pull(
    window: &adw::ApplicationWindow,
    overlay: &adw::ToastOverlay,
    badge: &Label,
    root: PathBuf,
    current_config: Rc<RefCell<Config>>,
) {
    let dlg = crate::ui::confirm::Alert::new(
        Some(window),
        Some("Replace this computer's copy with GitHub's?"),
        Some(
            "Everything here will match what's online. Anything on this computer that isn't \
             backed up online — unsaved edits, versions never sent, files that exist only here — \
             is first kept in a saved copy, so nothing is lost, but it will no longer appear in \
             your documents.\n\nNothing is sent to GitHub.",
        ),
    );
    dlg.add_response("cancel", "Cancel");
    dlg.add_response("replace", "Replace with GitHub's");
    dlg.set_response_appearance("replace", adw::ResponseAppearance::Destructive);
    dlg.set_default_response(Some("cancel"));
    dlg.set_close_response("cancel");
    let (w, o, b) = (window.clone(), overlay.clone(), badge.clone());
    dlg.connect_response(None, move |dlg, response| {
        dlg.close();
        if response == "replace" {
            let (root, w, o, b, cfg) = (
                root.clone(),
                w.clone(),
                o.clone(),
                b.clone(),
                current_config.clone(),
            );
            crate::secret_store::with_token(move |token| {
                do_force_pull(root, w, o, b, token, cfg);
            });
        }
    });
    dlg.present();
}

fn do_force_pull(
    root: PathBuf,
    window: adw::ApplicationWindow,
    overlay: adw::ToastOverlay,
    badge: Label,
    token: Option<String>,
    current_config: Rc<RefCell<Config>>,
) {
    use std::sync::mpsc::TryRecvError;

    let root_for_thread = root.clone();
    let (tx, rx) = std::sync::mpsc::sync_channel::<git_sync::ForceResult>(1);
    std::thread::spawn(move || {
        tx.send(git_sync::force_pull(&root_for_thread, token.as_deref()))
            .ok();
    });
    let rx = Rc::new(rx);
    glib::timeout_add_local(Duration::from_millis(150), move || match rx.try_recv() {
        Ok(result) => {
            if let Some(err) = result.error {
                if result.auth_failed {
                    show_github_token_dialog(
                        &window,
                        &overlay,
                        badge.clone(),
                        root.clone(),
                        current_config.clone(),
                        "Zerkalo's sign-in to GitHub has stopped working. Paste an access code \
                         below to reconnect.",
                    );
                } else {
                    show_alert(
                        &window,
                        "Couldn't replace with GitHub's copy",
                        &nothing_changed_message(&err),
                    );
                }
            } else if result.nothing_online {
                overlay.say(adw::Toast::new(
                    "Nothing has been backed up online from this folder yet",
                ));
            } else {
                set_sync_badge(&badge, SyncBadge::Clear);
                match result.saved_as {
                    Some(name) => show_alert(
                        &window,
                        "This computer now matches GitHub",
                        &format!(
                            "What was only on this computer is kept in a saved copy called \
                             “{name}” in this folder's history, so it can be brought back. \
                             For example, to get one file back:\n\n    git checkout {name} -- yourfile.typ"
                        ),
                    ),
                    None => overlay.say(adw::Toast::new(
                        "This computer already matched GitHub — nothing was different",
                    )),
                }
            }
            glib::ControlFlow::Break
        }
        Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(TryRecvError::Disconnected) => glib::ControlFlow::Break,
    });
}

/// When Zerkalo starts, quietly asks GitHub whether newer writing is waiting
/// — typically from another computer. If this folder is simply behind (nothing
/// of its own waiting to be backed up) it catches up straight away; otherwise it
/// offers. Silent when offline, signed out, or already up to date.
pub(super) fn offer_waiting_work(
    project_root: PathBuf,
    window: adw::ApplicationWindow,
    overlay: adw::ToastOverlay,
    badge: Label,
    current_config: Rc<RefCell<Config>>,
) {
    use std::sync::mpsc::TryRecvError;

    type Found = (PathBuf, Option<String>, Option<git_sync::Waiting>);
    let (tx, rx) = std::sync::mpsc::sync_channel::<Option<Found>>(1);
    std::thread::spawn(move || {
        let root = git_sync::git_repo_root(&project_root).unwrap_or(project_root);
        if !git_sync::has_remote(&root) {
            tx.send(None).ok();
            return;
        }
        let token = crate::secret_store::load_github_token();
        let waiting = git_sync::waiting_online(&root, token.as_deref());
        tx.send(Some((root, token, waiting))).ok();
    });
    let rx = Rc::new(rx);
    glib::timeout_add_local(Duration::from_millis(300), move || match rx.try_recv() {
        Ok(Some((root, token, Some(waiting)))) if waiting.changes > 0 => {
            // A folder that is simply behind, with nothing of its own waiting to
            // be backed up, is brought up to date on the spot: there is nothing
            // that could disagree. Anything else is offered, never forced.
            if waiting.plain_catch_up {
                let (r, w, o, b, t, c) = (
                    root.clone(),
                    window.clone(),
                    overlay.clone(),
                    badge.clone(),
                    token.clone(),
                    current_config.clone(),
                );
                super::super::calm::when_calm(&window, move || do_pull(r, w, o, b, t, c));
                return glib::ControlFlow::Break;
            }
            let n = waiting.changes;
            let t = adw::Toast::new(&format!(
                "Newer writing is waiting on GitHub ({n} {})",
                if n == 1 { "change" } else { "changes" }
            ));
            t.set_button_label(Some("Get it"));
            t.set_timeout(0);
            let (root_c, window_c, overlay_c, badge_c, token_c, cfg_c) = (
                root.clone(),
                window.clone(),
                overlay.clone(),
                badge.clone(),
                token.clone(),
                current_config.clone(),
            );
            t.connect_button_clicked(move |_| {
                do_pull(
                    root_c.clone(),
                    window_c.clone(),
                    overlay_c.clone(),
                    badge_c.clone(),
                    token_c.clone(),
                    cfg_c.clone(),
                );
            });
            let overlay_c = overlay.clone();
            super::super::calm::when_calm(&window, move || overlay_c.say(t));
            glib::ControlFlow::Break
        }
        Ok(_) => glib::ControlFlow::Break,
        Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(TryRecvError::Disconnected) => glib::ControlFlow::Break,
    });
}

/// A background sync with no button to disable and no blocking dialogs —
/// used by the periodic auto-backup and the on-quit backup. Both are silent
/// by design: an offline user shouldn't get a modal popup every few minutes,
/// so failures surface as a toast (or nothing at all, for the on-quit case,
/// since the window is already on its way out).
pub(super) fn auto_sync_quiet(
    root: PathBuf,
    overlay: Option<adw::ToastOverlay>,
    badge: Option<Label>,
    token: Option<String>,
    on_done: impl FnOnce() + 'static,
) {
    use std::sync::mpsc::TryRecvError;

    let (tx, rx) = std::sync::mpsc::sync_channel::<git_sync::SyncResult>(1);
    std::thread::spawn(move || {
        tx.send(git_sync::sync(&root, token.as_deref())).ok();
    });

    let rx = Rc::new(rx);
    let on_done = Rc::new(RefCell::new(Some(on_done)));
    glib::timeout_add_local(Duration::from_millis(200), move || match rx.try_recv() {
        Ok(result) => {
            let failed = result.error.is_some() || !result.push_errors.is_empty();
            if let Some(badge) = &badge {
                set_sync_badge(
                    badge,
                    if failed {
                        SyncBadge::Failed
                    } else {
                        SyncBadge::Clear
                    },
                );
            }
            // Quiet means quiet: a backup that worked says nothing (the status
            // bar's "backed up just now" already does), and one that didn't is
            // said once, not again every 5 minutes while the person is offline.
            if failed {
                if let Some(overlay) = &overlay {
                    if !QUIET_TROUBLE_TOLD.with(|t| t.replace(true)) {
                        let t = adw::Toast::new(crate::keybindings::shown(
                            "Your work is saved on this computer. The online backup didn't go \
                             through — Zerkalo keeps trying every 5 minutes, or press the backup \
                             button ({git_sync}).",
                        ));
                        t.set_timeout(12);
                        overlay.say(t);
                    }
                }
            } else {
                QUIET_TROUBLE_TOLD.with(|t| t.set(false));
            }
            if let Some(f) = on_done.borrow_mut().take() {
                f();
            }
            glib::ControlFlow::Break
        }
        Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(TryRecvError::Disconnected) => {
            if let Some(f) = on_done.borrow_mut().take() {
                f();
            }
            glib::ControlFlow::Break
        }
    });
}

/// What a person reads when a backup doesn't go through: that their work is
/// safe, the plain cause when we know it, and the raw detail last.
fn backup_message(detail: &str) -> String {
    let cause = crate::friendly::reason(detail)
        .map(|c| format!(" {c}"))
        .unwrap_or_default();
    format!(
        "Your work is saved on this computer.{cause} Try again in a little while.\n\nDetails for a helper:\n{detail}"
    )
}

/// For a pull that stopped: nothing here was touched, the cause if known, and
/// the raw text last.
fn nothing_changed_message(detail: &str) -> String {
    let cause = crate::friendly::reason(detail)
        .map(|c| format!(" {c}"))
        .unwrap_or_default();
    format!(
        "Nothing on this computer was changed.{cause} You can try again in a little while.\n\nDetails for a helper:\n{detail}"
    )
}

thread_local! {
    /// Whether the automatic backup has already said it couldn't get through,
    /// since the last time a backup worked.
    static QUIET_TROUBLE_TOLD: Cell<bool> = const { Cell::new(false) };
    /// The strip above the editor that says a backup didn't go through. It
    /// replaces a pop-up box: nothing stops the person's writing, and it goes
    /// away by itself the next time a backup works.
    static BACKUP_BANNER: RefCell<Option<(adw::Banner, Rc<RefCell<String>>)>> =
        const { RefCell::new(None) };
}

pub(super) fn register_backup_banner(banner: &adw::Banner, window: &adw::ApplicationWindow) {
    let detail: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    banner.set_button_label(Some("Details"));
    let (d, w) = (detail.clone(), window.clone());
    banner.connect_button_clicked(move |_| {
        show_alert(
            &w,
            "The online backup didn't go through",
            &backup_message(&d.borrow()),
        );
    });
    BACKUP_BANNER.with(|b| *b.borrow_mut() = Some((banner.clone(), detail)));
}

fn show_backup_trouble(window: &adw::ApplicationWindow, detail: &str) {
    let shown = BACKUP_BANNER.with(|b| {
        if let Some((banner, slot)) = b.borrow().as_ref() {
            *slot.borrow_mut() = detail.to_string();
            let cause = crate::friendly::reason(detail).unwrap_or("");
            banner.set_title(&format!(
                "Your work is saved on this computer. The online backup didn't go through. {cause}"
            ));
            banner.set_revealed(true);
            true
        } else {
            false
        }
    });
    if !shown {
        show_alert(
            window,
            "The online backup didn't go through",
            &backup_message(detail),
        );
    }
}

fn clear_backup_trouble() {
    QUIET_TROUBLE_TOLD.with(|t| t.set(false));
    BACKUP_BANNER.with(|b| {
        if let Some((banner, _)) = b.borrow().as_ref() {
            banner.set_revealed(false);
        }
    });
}

fn show_sync_result(
    window: &adw::ApplicationWindow,
    overlay: &adw::ToastOverlay,
    badge: &Label,
    result: git_sync::SyncResult,
    root: PathBuf,
    current_config: Rc<RefCell<Config>>,
) {
    if let Some(err) = result.error {
        set_sync_badge(badge, SyncBadge::Failed);
        show_alert(
            window,
            "The online backup didn't go through",
            &backup_message(&err),
        );
        return;
    }
    if !result.push_errors.is_empty() {
        set_sync_badge(badge, SyncBadge::Failed);
        let detail = result.push_errors.join("\n");
        if result.auth_failed {
            show_github_token_dialog(
                window,
                overlay,
                badge.clone(),
                root,
                current_config,
                "Zerkalo's sign-in to GitHub has stopped working, so backups can't go through. \
                 Paste an access code below to reconnect.\n\nTo get one: on github.com, go to \
                 Settings → Developer settings → Personal access tokens, and create one there.",
            );
            return;
        }
        let is_conflict = detail.contains("CONFLICT") || detail.contains("Pull failed");
        if result.pushed {
            let summary = result
                .commit_message
                .lines()
                .next()
                .unwrap_or("your changes")
                .to_string();
            overlay.say(adw::Toast::new(&format!("Backed up — {summary}")));
            show_alert(
                window,
                "Some backups didn't go through",
                &backup_message(&detail),
            );
        } else if is_conflict {
            show_alert(
                window,
                "This computer and GitHub both have changes",
                "Your work here is safe and unchanged. The online copy has changes that \
                 don't match what's on this computer, so Zerkalo hasn't mixed them. Choose \
                 which to keep in Recover\u{2026}, or ask someone to look at both versions.",
            );
        } else {
            show_backup_trouble(window, &detail);
        }
        return;
    }
    if result.pushed {
        clear_backup_trouble();
        set_sync_badge(badge, SyncBadge::Clear);
        let summary = result
            .commit_message
            .lines()
            .next()
            .unwrap_or("your changes")
            .to_string();
        overlay.say(adw::Toast::new(&format!("Backed up — {summary}")));
    } else if result.committed {
        // Committed locally but nothing pushed (e.g. no network) — still
        // waiting to actually reach the backup, so the badge stays lit.
        set_sync_badge(badge, SyncBadge::Pending);
        overlay.say(adw::Toast::new(
            "Saved a version — not backed up online yet",
        ));
    } else {
        set_sync_badge(badge, SyncBadge::Clear);
        overlay.say(adw::Toast::new("Nothing new to back up"));
    }
}

fn show_github_token_dialog(
    window: &adw::ApplicationWindow,
    overlay: &adw::ToastOverlay,
    badge: Label,
    root: PathBuf,
    current_config: Rc<RefCell<Config>>,
    message: &str,
) {
    let dialog = adw::Window::builder()
        .title("GitHub sign-in")
        .transient_for(window)
        .modal(true)
        .default_width(480)
        .default_height(300)
        .build();

    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    header.set_show_end_title_buttons(false);

    let label = gtk4::Label::new(Some(message));
    label.set_wrap(true);
    label.set_margin_top(12);
    label.set_margin_bottom(8);
    label.set_margin_start(16);
    label.set_margin_end(16);
    label.set_xalign(0.0);

    let entry = gtk4::Entry::new();
    entry.set_placeholder_text(Some("ghp_xxxxxxxxxxxxxxxxxxxx"));
    entry.set_visibility(false);
    entry.set_margin_start(16);
    entry.set_margin_end(16);
    entry.set_margin_bottom(12);

    let hint = gtk4::Label::new(Some("Your token is stored locally and never shared."));
    hint.add_css_class("caption");
    hint.add_css_class("dim-label");
    hint.set_margin_start(16);
    hint.set_margin_end(16);
    hint.set_margin_bottom(16);
    hint.set_xalign(0.0);

    let save_btn = Button::with_label("Save & back up");
    save_btn.add_css_class("suggested-action");
    save_btn.set_margin_start(16);
    save_btn.set_margin_end(16);
    save_btn.set_margin_bottom(16);

    let cancel_btn = Button::with_label("Cancel");
    cancel_btn.add_css_class("flat");
    header.pack_start(&cancel_btn);

    let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    vbox.append(&header);
    vbox.append(&label);
    vbox.append(&entry);
    vbox.append(&hint);
    vbox.append(&save_btn);
    dialog.set_content(Some(&vbox));

    let dialog_cancel = dialog.clone();
    cancel_btn.connect_clicked(move |_| dialog_cancel.close());

    let dialog_save = dialog.clone();
    let entry_save = entry.clone();
    let overlay_retry = overlay.clone();
    let window_retry = window.clone();
    let badge_retry = badge.clone();
    save_btn.connect_clicked(move |btn| {
        let tok = entry_save.text().to_string();
        if tok.is_empty() {
            return;
        }

        crate::secret_store::save_in_background(tok.clone());

        btn.set_sensitive(false);
        dialog_save.close();

        // Auto-retry the sync with the new token — no need to click again.
        let root_thread = root.clone();
        let root_result = root.clone();
        let win2 = window_retry.clone();
        let ov2 = overlay_retry.clone();
        let badge2 = badge_retry.clone();
        let cfg2 = current_config.clone();
        let (tx, rx) = std::sync::mpsc::sync_channel::<git_sync::SyncResult>(1);
        std::thread::spawn(move || {
            tx.send(git_sync::sync(&root_thread, Some(&tok))).ok();
        });
        let rx = Rc::new(rx);
        glib::timeout_add_local(Duration::from_millis(100), move || {
            use std::sync::mpsc::TryRecvError;
            match rx.try_recv() {
                Ok(result) => {
                    show_sync_result(
                        &win2,
                        &ov2,
                        &badge2,
                        result,
                        root_result.clone(),
                        cfg2.clone(),
                    );
                    glib::ControlFlow::Break
                }
                Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(TryRecvError::Disconnected) => glib::ControlFlow::Break,
            }
        });
    });

    dialog.present();
}

pub(super) fn show_backup_remote_dialog(
    window: &adw::ApplicationWindow,
    repo_path: &std::path::Path,
) {
    let dialog = adw::Window::builder()
        .title("Backup locations")
        .transient_for(window)
        .modal(true)
        .default_width(520)
        .default_height(600)
        .build();

    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    header.set_show_end_title_buttons(false);
    let close_btn = Button::with_label("Close");
    close_btn.add_css_class("flat");
    header.pack_start(&close_btn);

    let page = adw::PreferencesPage::new();

    // ── The shared Fond folder, once a Fond name exists ──────────────────────
    let fond = super::fond_folder::group(window, &dialog, repo_path);
    let in_fond = fond.as_ref().is_some_and(|(_, in_fond)| *in_fond);
    if let Some((group, _)) = &fond {
        page.add(group);
    }

    // ── Primary remote (origin / GitHub) ─────────────────────────────────────
    let origin_group = adw::PreferencesGroup::new();
    origin_group.set_title("Main backup");
    origin_group.set_description(Some(
        "Every save goes here first. Paste its GitHub address.",
    ));

    let origin_entry = adw::EntryRow::new();
    origin_entry.set_title("Address");
    if let Some(url) = git_sync::get_remote_url(repo_path, "origin") {
        origin_entry.set_text(&url);
    }

    let origin_status = Label::new(None);
    origin_status.set_xalign(0.0);
    origin_status.set_margin_top(4);
    origin_status.add_css_class("dim-label");

    let origin_apply = Button::with_label("Apply");
    origin_apply.add_css_class("suggested-action");
    origin_apply.set_halign(Align::End);
    {
        let entry = origin_entry.clone();
        let lbl = origin_status.clone();
        let root = repo_path.to_path_buf();
        origin_apply.connect_clicked(move |_| {
            let url = entry.text().to_string();
            if url.is_empty() {
                lbl.set_label("Paste an address first.");
                return;
            }
            let _ = git_sync::remove_remote(&root, "origin");
            match git_sync::add_named_remote(&root, "origin", &url) {
                Ok(()) => {
                    lbl.set_label(&format!("✓ Main backup set: {url}"));
                    lbl.remove_css_class("error");
                    lbl.add_css_class("success");
                }
                Err(e) => {
                    lbl.set_label(&format!("That didn't work: {e}"));
                    lbl.remove_css_class("success");
                    lbl.add_css_class("error");
                }
            }
        });
    }

    let origin_suffix = GtkBox::new(Orientation::Vertical, 6);
    origin_suffix.set_margin_top(8);
    origin_suffix.set_margin_bottom(4);
    origin_suffix.append(&origin_status);
    origin_suffix.append(&origin_apply);

    origin_group.add(&origin_entry);
    origin_group.add(&{
        let row = adw::PreferencesRow::new();
        row.set_child(Some(&origin_suffix));
        row
    });
    page.add(&origin_group);

    // ── Additional remotes ────────────────────────────────────────────────────
    let current_group = adw::PreferencesGroup::new();
    current_group.set_title("Other backup locations");

    let root_for_rebuild = repo_path.to_path_buf();
    // Track only the rows we explicitly added so we can safely remove them
    // without touching PreferencesGroup's internal header widgets.
    let tracked_rows: Rc<RefCell<Vec<adw::ActionRow>>> = Rc::new(RefCell::new(Vec::new()));

    let rebuild_current = {
        let group = current_group.clone();
        let root = root_for_rebuild.clone();
        let tracked = tracked_rows.clone();
        move || {
            for row in tracked.borrow().iter() {
                group.remove(row);
            }
            tracked.borrow_mut().clear();

            let remotes = git_sync::list_backup_remotes(&root);
            if remotes.is_empty() {
                let row = adw::ActionRow::new();
                row.set_title("No other backup locations added yet");
                row.add_css_class("dim-label");
                group.add(&row);
                tracked.borrow_mut().push(row);
            } else {
                for (name, url) in remotes {
                    let row = adw::ActionRow::new();
                    row.set_title(&name);
                    row.set_subtitle(&url);
                    let rm_btn = Button::from_icon_name("user-trash-symbolic");
                    rm_btn.add_css_class("flat");
                    rm_btn.add_css_class("destructive-action");
                    rm_btn.set_valign(Align::Center);
                    rm_btn.set_tooltip_text(Some("Remove this backup location"));
                    rm_btn.update_property(&[gtk4::accessible::Property::Label(
                        "Remove this backup location",
                    )]);
                    let root2 = root.clone();
                    let tracked2 = tracked.clone();
                    let group2 = group.clone();
                    rm_btn.connect_clicked(move |_| {
                        let _ = git_sync::remove_remote(&root2, &name);
                        for r in tracked2.borrow().iter() {
                            group2.remove(r);
                        }
                        tracked2.borrow_mut().clear();
                        let remotes2 = git_sync::list_backup_remotes(&root2);
                        if remotes2.is_empty() {
                            let ph = adw::ActionRow::new();
                            ph.set_title("No other backup locations added yet");
                            ph.add_css_class("dim-label");
                            group2.add(&ph);
                            tracked2.borrow_mut().push(ph);
                        } else {
                            for (n, u) in remotes2 {
                                let r = adw::ActionRow::new();
                                r.set_title(&n);
                                r.set_subtitle(&u);
                                group2.add(&r);
                                tracked2.borrow_mut().push(r);
                            }
                        }
                    });
                    row.add_suffix(&rm_btn);
                    group.add(&row);
                    tracked.borrow_mut().push(row);
                }
            }
        }
    };
    let rebuild_current = Rc::new(rebuild_current);
    rebuild_current();
    page.add(&current_group);

    // ── Add a new backup remote ───────────────────────────────────────────────
    let add_group = adw::PreferencesGroup::new();
    add_group.set_title("Add another backup location");
    add_group.set_description(Some(
        "Saves also go here, in addition to the main backup. Give it a name and an address or folder.",
    ));

    let name_row = adw::EntryRow::new();
    name_row.set_title("Name");
    name_row.set_text("backup");

    let url_row = adw::EntryRow::new();
    url_row.set_title("Address or folder");

    // Folder-picker button
    let pick_btn = Button::from_icon_name("document-open-symbolic");
    pick_btn.set_valign(Align::Center);
    pick_btn.add_css_class("flat");
    pick_btn.set_tooltip_text(Some("Browse for a local folder"));
    pick_btn.update_property(&[gtk4::accessible::Property::Label(
        "Browse for a local folder",
    )]);
    {
        let row_c = url_row.clone();
        let win_c = window.clone();
        pick_btn.connect_clicked(move |_| {
            let fd = gtk4::FileDialog::new();
            let row2 = row_c.clone();
            fd.select_folder(
                Some(&win_c),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            row2.set_text(path.to_str().unwrap_or(""));
                        }
                    }
                },
            );
        });
    }
    url_row.add_suffix(&pick_btn);

    let status_lbl = Label::new(None);
    status_lbl.set_xalign(0.0);
    status_lbl.set_margin_top(4);
    status_lbl.add_css_class("dim-label");

    let add_btn = Button::with_label("Add");
    add_btn.add_css_class("suggested-action");
    add_btn.set_halign(Align::End);

    let btn_box = gtk4::Box::new(Orientation::Vertical, 6);
    btn_box.set_margin_top(8);
    btn_box.set_margin_bottom(4);
    btn_box.append(&status_lbl);
    btn_box.append(&add_btn);
    let btn_wrapper = adw::ActionRow::new();
    btn_wrapper.set_activatable(false);
    btn_wrapper.add_suffix(&btn_box);

    add_group.add(&name_row);
    add_group.add(&url_row);
    add_group.add(&btn_wrapper);
    page.add(&add_group);

    {
        let root_c = repo_path.to_path_buf();
        let lbl_c = status_lbl.clone();
        let name_r = name_row.clone();
        let url_r = url_row.clone();
        let rebuild_c = rebuild_current.clone();
        add_btn.connect_clicked(move |_| {
            let name = name_r.text().trim().to_string();
            let url = url_r.text().trim().to_string();
            if name.is_empty() || url.is_empty() {
                lbl_c.set_text("Enter both a name and an address.");
                return;
            }
            if name == "origin" {
                lbl_c.set_text("\"origin\" is reserved for the main backup.");
                return;
            }
            match git_sync::add_named_remote(&root_c, &name, &url) {
                Ok(()) => {
                    lbl_c.set_text(&format!("✓ Added «{name}»"));
                    url_r.set_text("");
                    rebuild_c();
                }
                Err(e) => lbl_c.set_text(&format!("That didn't work: {e}")),
            }
        });
    }

    // ── Disroot: privacy-respecting git hosting ───────────────────────────────
    let disroot_group = adw::PreferencesGroup::new();
    disroot_group.set_title("Disroot (git.disroot.org)");
    disroot_group.set_description(Some(
        "Disroot is a non-profit, privacy-respecting community hosting Gitea at \
         git.disroot.org. Free to use. Good for a second off-site copy of your work.",
    ));
    for (title, subtitle) in [
        (
            "1. Create account",
            "Register at https://disroot.org/en/register",
        ),
        (
            "2. Create repository",
            "Log in to git.disroot.org → New repository",
        ),
        (
            "3. Copy the clone URL",
            "Use HTTPS or SSH — shown on the repo page",
        ),
        (
            "4. Add it below",
            "Name it \"disroot\", paste the URL above, click Add",
        ),
    ] {
        let row = adw::ActionRow::new();
        row.set_title(title);
        row.set_subtitle(subtitle);
        disroot_group.add(&row);
    }
    // Quick-fill button for Disroot
    let disroot_fill_btn = Button::with_label("Set name to \"disroot\"");
    disroot_fill_btn.add_css_class("flat");
    disroot_fill_btn.set_halign(Align::Start);
    disroot_fill_btn.set_margin_top(4);
    {
        let nr = name_row.clone();
        disroot_fill_btn.connect_clicked(move |_| nr.set_text("disroot"));
    }
    disroot_group.add(&adw::ActionRow::new()); // spacer
                                               // Can't add a plain Button to PreferencesGroup, so wrap in ActionRow suffix
    let fill_row = adw::ActionRow::new();
    fill_row.set_title("Quick-fill name");
    fill_row.set_activatable(true);
    let nr2 = name_row.clone();
    fill_row.connect_activated(move |_| nr2.set_text("disroot"));
    fill_row.add_suffix(&Button::from_icon_name("go-next-symbolic"));
    // Re-use disroot_fill_btn logic via action row activation
    disroot_group.add(&fill_row);
    page.add(&disroot_group);

    // ── Examples ─────────────────────────────────────────────────────────────
    let hint_group = adw::PreferencesGroup::new();
    hint_group.set_title("Other URL examples");
    for (name, hint) in [
        (
            "Local / NAS",
            "/mnt/backup/my-project  or  /run/media/you/usb/project",
        ),
        (
            "pCloud / Nextcloud",
            "Mount the drive, then use the mount path above",
        ),
        ("Codeberg", "git@codeberg.org:username/project.git"),
        ("GitLab", "git@gitlab.com:username/project.git"),
        (
            "Self-hosted Gitea",
            "git@my-server.example.com:username/project.git",
        ),
    ] {
        let row = adw::ActionRow::new();
        row.set_title(name);
        row.set_subtitle(hint);
        hint_group.add(&row);
    }
    page.add(&hint_group);
    // The Fond folder keeps one backup for every Fond app; its remotes aren't set here.
    if in_fond {
        for g in [
            &origin_group,
            &current_group,
            &add_group,
            &disroot_group,
            &hint_group,
        ] {
            g.set_visible(false);
        }
    }

    let toolbar = adw::ToolbarView::new();
    toolbar.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&page));
    dialog.set_content(Some(&toolbar));

    let dlg_close = dialog.clone();
    close_btn.connect_clicked(move |_| dlg_close.close());

    dialog.present();
}
