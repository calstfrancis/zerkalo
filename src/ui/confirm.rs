//! Shared message dialogs.
//!
//! Every small "are you sure?" and "here's what happened" box in the app goes
//! through here or through [`Alert`]. They are libadwaita's `AlertDialog`
//! (1.5), which shows inside the window it belongs to, fits a narrow window
//! as a sheet from the bottom, and replaces the older `MessageDialog`, a
//! separate window that libadwaita has since retired.

use crate::i18n::tr;
use adw::prelude::*;
use gtk4::prelude::*;
use libadwaita as adw;

/// A message box over `parent`: an `adw::AlertDialog` that remembers the
/// window it belongs to, so it can be built in one place and shown in
/// another with a plain `present()`. Everything else is the dialog's own
/// (responses, appearance, extra child), reached through `Deref`.
#[derive(Clone)]
pub struct Alert {
    dialog: adw::AlertDialog,
    parent: Option<gtk4::Widget>,
}

impl Alert {
    pub fn new(
        parent: Option<&impl IsA<gtk4::Window>>,
        heading: Option<&str>,
        body: Option<&str>,
    ) -> Self {
        Self {
            dialog: adw::AlertDialog::new(heading, body),
            parent: parent.map(|p| p.upcast_ref::<gtk4::Window>().clone().upcast()),
        }
    }

    /// Shows the dialog over its window (or on its own when it has none).
    pub fn present(&self) {
        self.dialog.present(self.parent.as_ref());
    }
}

impl std::ops::Deref for Alert {
    type Target = adw::AlertDialog;
    fn deref(&self) -> &adw::AlertDialog {
        &self.dialog
    }
}

/// A confirmation whose accept button is styled destructive. `on_confirm` runs
/// only when that button is chosen; Escape and the close button cancel.
pub fn confirm_destructive(
    parent: Option<&gtk4::Window>,
    heading: &str,
    body: &str,
    action_label: &str,
    on_confirm: impl Fn() + 'static,
) {
    let dlg = crate::ui::confirm::Alert::new(parent, Some(heading), Some(body));
    // Says what choosing it means, not a bare "Cancel" (docs/VOICE.md rule 3).
    dlg.add_response("cancel", &tr("dialog-keep-as-is"));
    dlg.add_response("confirm", action_label);
    dlg.set_response_appearance("confirm", adw::ResponseAppearance::Destructive);
    dlg.set_default_response(Some("cancel"));
    dlg.set_close_response("cancel");
    dlg.connect_response(None, move |_, response| {
        if response == "confirm" {
            on_confirm();
        }
    });
    dlg.present();
}

/// A plain acknowledgement, with a Copy button alongside OK so the message —
/// often a raw error — can be pasted elsewhere instead of retyped by hand.
/// The dialog's body label isn't selectable, so without this the
/// only way to get an error out of the dialog was a screenshot.
pub fn notice(parent: Option<&gtk4::Window>, heading: &str, body: &str) {
    let dlg = crate::ui::confirm::Alert::new(parent, Some(heading), Some(body));
    dlg.add_response("copy", &tr("dialog-copy"));
    dlg.add_response("ok", &tr("dialog-ok"));
    dlg.set_default_response(Some("ok"));
    dlg.set_close_response("ok");
    let text = body.to_string();
    dlg.connect_response(None, move |_, response| {
        if response == "copy" {
            if let Some(display) = gtk4::gdk::Display::default() {
                display.clipboard().set_text(&text);
            }
        }
    });
    dlg.present();
}

/// Moves `path` to the system trash after confirming, then runs `after`.
///
/// The file tree's row menu and the open-dropdown's per-row delete button both
/// offer this and had grown separate copies of the same dialog.
pub fn confirm_trash(
    parent: Option<&gtk4::Window>,
    path: std::path::PathBuf,
    after: impl Fn(&std::path::Path) + 'static,
) {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("this file")
        .to_string();
    confirm_destructive(
        parent,
        &tr("dialog-trash-heading"),
        &crate::i18n::tr_args("dialog-trash-body", &[("name", &name)]),
        &tr("dialog-trash-action"),
        move || {
            let _ = gtk4::gio::File::for_path(&path).trash(None::<&gtk4::gio::Cancellable>);
            after(&path);
        },
    );
}
