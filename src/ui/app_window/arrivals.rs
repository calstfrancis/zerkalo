//! Writing that arrives from outside: after a sync brings newer files down
//! from GitHub, or when something else changes an open document's file.
//! Split out of `AppWindow::new`.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use libadwaita as adw;

use super::super::editor_pane::EditorPane;
use super::super::snapshot_dialog::save_snapshot;
use super::file_list;
use crate::config::Config;
use crate::ui::notify::Say;

/// After anything that may have brought files down from GitHub (the sync
/// button, Get Latest, replacing with GitHub's copy, the quiet auto
/// backup), an open document's file can be newer than what's on screen.
/// Without this an open document kept showing its old text — so "Get
/// Latest" looked as if it had done nothing.
///
/// Text doesn't change under the writer's eyes unless they chose that
/// in Settings → Comfort: by default Zerkalo asks first. Either way,
/// what arrived is kept as a saved version before anything else
/// happens, so a later save of the old text can't lose it.
pub(super) fn watch_arriving_writing(
    editor_pane: &EditorPane,
    toast_overlay: &adw::ToastOverlay,
    config: &Rc<RefCell<Config>>,
    project_root: &Path,
) {
    let ep = editor_pane.clone();
    let toasts = toast_overlay.clone();
    let cfg = config.clone();
    let root = project_root.to_path_buf();
    let pending: Rc<RefCell<Option<adw::Toast>>> = Rc::new(RefCell::new(None));
    let seen = Rc::new(Cell::new(crate::git_sync::syncs_finished()));
    glib::timeout_add_local(Duration::from_millis(1000), move || {
        if crate::git_sync::sync_active() {
            return glib::ControlFlow::Continue;
        }
        let now = crate::git_sync::syncs_finished();
        if now == seen.get() {
            // No sync of Zerkalo's own since the last look: check for a
            // file changed by something else (a sync folder, another
            // editor, a terminal), which would otherwise be written over.
            let outside = ep.outside_changes();
            for (path, text) in outside.arrived.iter().chain(&outside.under_typing) {
                save_snapshot(&root, path, text);
            }
            if !outside.arrived.is_empty() {
                let names = file_list(outside.arrived.iter().map(|(p, _)| p).collect());
                let t = if cfg.borrow().comfort.arriving_writing
                    == crate::config::ArrivingWriting::Update
                {
                    for (path, text) in &outside.arrived {
                        ep.take_arrival(path, text);
                    }
                    adw::Toast::new(&format!(
                        "{names} changed outside Zerkalo, so it now shows the newer \
                         writing. Ctrl+Z brings back what was there."
                    ))
                } else {
                    let t = adw::Toast::new(&format!(
                        "{names} changed outside Zerkalo. What's on screen hasn't \
                         changed, and the newer writing is kept in ☰ → Recover…."
                    ));
                    let ep = ep.clone();
                    let arrived = outside.arrived.clone();
                    t.set_button_label(Some("Show it"));
                    t.connect_button_clicked(move |_| {
                        for (path, text) in &arrived {
                            if !ep.is_modified(path) {
                                ep.take_arrival(path, text);
                            }
                        }
                    });
                    t
                };
                t.set_timeout(0);
                toasts.say(t);
            }
            if !outside.under_typing.is_empty() {
                let t = adw::Toast::new(&format!(
                    "{} changed outside Zerkalo while you were writing. Your version \
                     stays on screen; the other one is kept in ☰ → Recover….",
                    file_list(outside.under_typing.iter().map(|(p, _)| p).collect())
                ));
                t.set_timeout(0);
                toasts.say(t);
            }
            return glib::ControlFlow::Continue;
        }
        seen.set(now);
        let (arrived, skipped) = ep.arrivals();
        for path in &skipped {
            if let Ok(text) = std::fs::read_to_string(path) {
                save_snapshot(&root, path, &text);
            }
        }
        for (path, text) in &arrived {
            save_snapshot(&root, path, text);
        }
        tracing::info!(
            "After a sync: {} open document(s) have newer writing, {} with unsaved typing",
            arrived.len(),
            skipped.len()
        );
        if !arrived.is_empty() {
            let names = file_list(arrived.iter().map(|(p, _)| p).collect());
            if let Some(old) = pending.borrow_mut().take() {
                old.dismiss();
            }
            if cfg.borrow().comfort.arriving_writing == crate::config::ArrivingWriting::Update {
                for (path, text) in &arrived {
                    ep.take_arrival(path, text);
                }
                let t = adw::Toast::new(&format!(
                    "Updated {names} with what arrived from your online backup. \
                     Ctrl+Z in a document brings back what was there."
                ));
                t.set_timeout(10);
                toasts.say(t);
            } else {
                // What's on screen now, so "Show it" can tell whether the
                // person has written since and must not be overwritten.
                let before: Vec<(PathBuf, String, String)> = {
                    let on_screen = ep.all_tab_texts();
                    arrived
                        .iter()
                        .filter_map(|(path, text)| {
                            on_screen
                                .iter()
                                .find(|(p, _)| p == path)
                                .map(|(_, now)| (path.clone(), now.clone(), text.clone()))
                        })
                        .collect()
                };
                let t = adw::Toast::new(&format!(
                    "Newer writing for {names} arrived from your online backup. \
                     What's on screen hasn't changed."
                ));
                t.set_button_label(Some("Show it"));
                t.set_timeout(0);
                let (ep, toasts_c, pending_c) = (ep.clone(), toasts.clone(), pending.clone());
                t.connect_button_clicked(move |_| {
                    pending_c.borrow_mut().take();
                    let on_screen = ep.all_tab_texts();
                    let mut kept = Vec::new();
                    for (path, was, arrived) in &before {
                        let same = on_screen.iter().any(|(p, now)| p == path && now == was);
                        if same {
                            ep.take_arrival(path, arrived);
                        } else {
                            kept.push(path);
                        }
                    }
                    let msg = if kept.is_empty() {
                        "Done. Ctrl+Z in a document brings back what was there.".to_string()
                    } else {
                        format!(
                            "You've written in {} since, so it was left as it is. What \
                             arrived is kept as a saved version in ☰ → Recover….",
                            file_list(kept)
                        )
                    };
                    let t = adw::Toast::new(&msg);
                    t.set_timeout(10);
                    toasts_c.say(t);
                });
                *pending.borrow_mut() = Some(t.clone());
                toasts.say(t);
            }
        }
        if !skipped.is_empty() {
            let t = adw::Toast::new(&format!(
                "Newer writing arrived for {}, which has typing here that isn't saved, \
                 so it was left as it is. What arrived is kept as a saved version in \
                 ☰ → Recover….",
                file_list(skipped.iter().collect())
            ));
            t.set_timeout(12);
            toasts.say(t);
        }
        // Everything that arrived is handled (and kept as a version), so
        // the outside-change check starts again from the files as they are.
        ep.restamp_all();
        glib::ControlFlow::Continue
    });
}
