//! The "Fond folder" group at the top of Backup locations: move the work folder into the
//! shared Fond folder (`Documents/fond-<name>/Zerkalo`), or switch back to the old one.
//!
//! The move itself happens at Zerkalo's next start (`fond_home::apply_pending_move`), so
//! nothing is typed or saved into the old folder between the copy and the switch: choosing
//! it closes Zerkalo, after the usual save and backup on quit. Nothing is ever deleted.

use std::path::{Path, PathBuf};

use adw::prelude::*;
use gtk4::prelude::*;
use gtk4::{Align, Button};
use libadwaita as adw;

use crate::fond_home;

/// A path as people see it: `~/Documents/…` for their own home.
fn shown(path: &Path) -> String {
    match std::env::var_os("HOME").map(PathBuf::from) {
        Some(home) => match path.strip_prefix(&home) {
            Ok(rest) => format!("~/{}", rest.display()),
            Err(_) => path.display().to_string(),
        },
        None => path.display().to_string(),
    }
}

/// The group, or `None` until a Fond name exists (chosen in Porog). `in_fond` tells the
/// caller to hide the other backup locations, which the Fond folder doesn't use.
pub(super) fn group(
    window: &adw::ApplicationWindow,
    dialog: &adw::Window,
    repo_path: &Path,
) -> Option<(adw::PreferencesGroup, bool)> {
    let profile = fond_home::profile()?;
    let work_dir = crate::config::shared().borrow().work_dir.clone();
    let in_fond = fond_home::folder_holding(repo_path).is_some();

    let group = adw::PreferencesGroup::new();
    group.set_title("Fond folder");
    let row = adw::ActionRow::new();
    row.set_title("Your Fond folder");
    row.set_subtitle_lines(0);
    let repo = match &profile.repo {
        Some(url) => url
            .trim_end_matches(".git")
            .rsplit('/')
            .next()
            .unwrap_or(url)
            .to_string(),
        None => profile.repo_name(),
    };
    let button = if in_fond {
        row.set_subtitle(&format!(
            "Your work folder is in {}, backed up with your other Fond work to one private \
             repository, {repo}. Backups bring in another computer's changes only where \
             nothing changed here.",
            shown(&work_dir)
        ));
        let b = Button::with_label("Use old folder again");
        b.set_sensitive(fond_home::old_work_dir().is_some());
        b
    } else {
        row.set_subtitle(&format!(
            "Keep your work folder in {} with your other Fond work, backed up to one \
             private repository, {repo}, made at the first backup. It is copied and \
             checked; the old folder and its backup stay as they are.",
            shown(&profile.folder.join(fond_home::APP))
        ));
        let b = Button::with_label("Move into Fond folder");
        b.add_css_class("suggested-action");
        b
    };
    button.set_valign(Align::Center);
    row.add_suffix(&button);
    group.add(&row);

    let window = window.clone();
    let dialog = dialog.clone();
    button.connect_clicked(move |_| {
        if in_fond {
            ask_back(&window, &dialog, &work_dir);
        } else {
            ask_in(&window, &dialog, &work_dir);
        }
    });
    Some((group, in_fond))
}

fn ask_in(window: &adw::ApplicationWindow, dialog: &adw::Window, work_dir: &Path) {
    let target = fond_home::profile().map(|p| p.folder.join(fond_home::APP));
    let target = target.as_deref().map(shown).unwrap_or_default();
    let mut body = if fond_home::copy_waiting() {
        format!(
            "{target} already has a copy of your work folder, from an earlier move. Zerkalo \
             saves your documents, closes, and when you open it again picks that copy up: \
             files changed in {} since come in, files changed only in the copy stay as they \
             are, and if a file changed in both places nothing is copied. The old folder is not \
             changed or deleted.",
            shown(work_dir)
        )
    } else {
        format!(
            "Zerkalo saves your documents, closes, and when you open it again copies {} into \
             {target}, checks every file, and works from there. The old folder is not changed \
             or deleted.",
            shown(work_dir)
        )
    };
    let left_behind = fond_home::backups_left_behind(work_dir);
    if !left_behind.is_empty() {
        let names: Vec<String> = left_behind
            .iter()
            .map(|(name, url)| format!("{name} ({url})"))
            .collect();
        body.push_str(&format!(
            "\n\nYour other backup locations, {}, keep everything up to now but get no new \
             backups: the Fond folder keeps one backup for every Fond app. They take backups \
             again if you switch back to the old folder.",
            names.join(", ")
        ));
    }
    let ask = crate::ui::confirm::Alert::new(
        Some(dialog.upcast_ref::<gtk4::Window>()),
        Some("Move your work folder into your Fond folder?"),
        Some(&body),
    );
    ask.add_response("cancel", "Keep as is");
    ask.add_response("move", "Move and close Zerkalo");
    ask.set_response_appearance("move", adw::ResponseAppearance::Suggested);
    ask.set_default_response(Some("cancel"));
    ask.set_close_response("cancel");
    let (window, dialog, work_dir) = (window.clone(), dialog.clone(), work_dir.to_path_buf());
    ask.connect_response(None, move |_, response| {
        if response != "move" {
            return;
        }
        match fond_home::request_move_in(&work_dir) {
            Ok(_) => {
                dialog.close();
                window.close();
            }
            Err(e) => super::show_alert(&window, "The work folder can't move", &e),
        }
    });
    ask.present();
}

fn ask_back(window: &adw::ApplicationWindow, dialog: &adw::Window, work_dir: &Path) {
    let old = fond_home::old_work_dir();
    let ask = crate::ui::confirm::Alert::new(
        Some(dialog.upcast_ref::<gtk4::Window>()),
        Some("Use the old work folder again?"),
        Some(&format!(
            "Zerkalo saves your documents, closes, and when you open it again works from {}. \
             Changes made in the Fond folder since the move stay there and aren't copied back. \
             Nothing is deleted.",
            old.as_deref().map(shown).unwrap_or_default()
        )),
    );
    ask.add_response("cancel", "Keep as is");
    ask.add_response("back", "Switch and close Zerkalo");
    ask.set_default_response(Some("cancel"));
    ask.set_close_response("cancel");
    let (window, dialog, work_dir) = (window.clone(), dialog.clone(), work_dir.to_path_buf());
    ask.connect_response(None, move |_, response| {
        if response != "back" {
            return;
        }
        match fond_home::request_move_back(&work_dir) {
            Ok(_) => {
                dialog.close();
                window.close();
            }
            Err(e) => super::show_alert(&window, "Zerkalo can't switch back", &e),
        }
    });
    ask.present();
}
