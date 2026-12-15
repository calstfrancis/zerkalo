//! Document tools → Check before handing in: runs [`crate::hand_in_check`]
//! on the open document and lists what it finds, worst first. A finding with
//! a line takes you there.

use std::path::PathBuf;
use std::time::Duration;

use adw::prelude::*;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Label, ListBox, Orientation, ScrolledWindow, SelectionMode};
use libadwaita as adw;

use super::editor_pane::EditorPane;
use super::preview_pane::PreviewPane;
use crate::hand_in_check::{self, Finding, Level};
use crate::ui::notify::Say;

/// Checks the open document and shows what it finds. The text checks are
/// instant; the laid-out pages are checked on a worker, the way printing
/// compiles them, so the window opens once both are done.
pub fn run(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    preview: &PreviewPane,
    toast: &adw::ToastOverlay,
) {
    let (Some(text), Some(path)) = (editor.active_text(), editor.get_active_path()) else {
        return;
    };
    let mut findings = hand_in_check::check_text(&text);
    let inputs = preview.compile_inputs();
    if let Some(bib) = inputs.as_ref().and_then(|i| i.3.clone()) {
        if bib.extension().is_some_and(|e| e == "bib") {
            if let Ok(bib_text) = std::fs::read_to_string(&bib) {
                let cited = crate::citation_keys::keys_in(&text);
                findings.extend(hand_in_check::check_bib(&bib_text, &cited));
            }
        }
    }
    let Some((root, overrides, sys_inputs, bib_path)) = inputs else {
        present(window, editor, path, findings, None);
        return;
    };
    toast.say(adw::Toast::new("Checking the document…"));
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let result =
            crate::compiler::compile_document(&root, &overrides, &sys_inputs, bib_path.as_deref())
                .map(|doc| hand_in_check::check_layout(&doc));
        let _ = tx.send(result);
    });
    let (window_ok, editor_ok, path_ok, findings_ok) = (
        window.clone(),
        editor.clone(),
        path.clone(),
        findings.clone(),
    );
    let (window_err, editor_err) = (window.clone(), editor.clone());
    super::async_poll::poll_result(
        rx,
        Duration::from_millis(100),
        move |layout| {
            let mut all = findings_ok;
            all.extend(layout);
            present(&window_ok, &editor_ok, path_ok, all, None);
        },
        move |_err| {
            present(
                &window_err,
                &editor_err,
                path,
                findings,
                Some("The document has errors, so its pages weren't checked. Fix what the Problems list shows, then check again."),
            );
        },
    );
}

fn present(
    parent: &adw::ApplicationWindow,
    editor: &EditorPane,
    path: PathBuf,
    findings: Vec<Finding>,
    note: Option<&str>,
) {
    let findings = hand_in_check::sorted(findings);
    let win = adw::Window::builder()
        .title("Check before handing in")
        .transient_for(parent)
        .modal(true)
        .default_width(540)
        .default_height(560)
        .build();
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());

    let body = GtkBox::new(Orientation::Vertical, 12);
    body.set_margin_top(12);
    body.set_margin_bottom(18);
    body.set_margin_start(18);
    body.set_margin_end(18);

    let fix = findings.iter().filter(|f| f.level == Level::Fix).count();
    let look = findings.len() - fix;
    let summary = summary_line(fix, look);
    let heading = Label::new(Some(&summary));
    heading.add_css_class("title-3");
    heading.set_wrap(true);
    heading.set_xalign(0.0);
    body.append(&heading);
    if let Some(note) = note {
        let l = Label::new(Some(note));
        l.set_wrap(true);
        l.set_xalign(0.0);
        l.add_css_class("dim-label");
        body.append(&l);
    }

    if !findings.is_empty() {
        let list = ListBox::new();
        list.set_selection_mode(SelectionMode::None);
        list.add_css_class("boxed-list");
        list.set_valign(Align::Start);
        for f in &findings {
            let row = adw::ActionRow::new();
            row.set_use_markup(false);
            row.set_title(&f.text);
            row.set_title_lines(0);
            if let Some(line) = f.line {
                row.set_subtitle(&format!("Line {line}"));
                row.set_activatable(true);
                row.add_suffix(&gtk4::Image::from_icon_name("go-next-symbolic"));
                let (editor, path, win) = (editor.clone(), path.clone(), win.clone());
                row.connect_activated(move |_| {
                    editor.jump_to_line(&path, line);
                    win.close();
                });
            }
            let (icon, label) = match f.level {
                Level::Fix => ("dialog-warning-symbolic", "Fix"),
                Level::Check => ("dialog-information-symbolic", "Worth a look"),
            };
            let image = gtk4::Image::from_icon_name(icon);
            image.update_property(&[gtk4::accessible::Property::Label(label)]);
            if f.level == Level::Fix {
                image.add_css_class("warning");
            }
            row.add_prefix(&image);
            list.append(&row);
        }
        body.append(&list);
    }

    let scroll = ScrolledWindow::new();
    scroll.set_hscrollbar_policy(gtk4::PolicyType::Never);
    scroll.set_vexpand(true);
    scroll.set_child(Some(&body));
    view.set_content(Some(&scroll));
    win.set_content(Some(&view));
    win.present();
    super::a11y::announce(&win, &summary);
}

fn summary_line(fix: usize, look: usize) -> String {
    let things = |n: usize| {
        if n == 1 {
            "1 thing".to_string()
        } else {
            format!("{n} things")
        }
    };
    match (fix, look) {
        (0, 0) => "Nothing to fix. It's ready to hand in.".into(),
        (0, l) => format!("Nothing to fix, and {} worth a look.", things(l)),
        (f, 0) => format!("{} to fix before you hand it in.", things(f)),
        (f, l) => format!("{} to fix, and {} worth a look.", things(f), things(l)),
    }
}

#[cfg(test)]
mod tests {
    use super::summary_line;

    #[test]
    fn the_summary_reads_as_a_sentence() {
        assert_eq!(summary_line(0, 0), "Nothing to fix. It's ready to hand in.");
        assert_eq!(summary_line(1, 0), "1 thing to fix before you hand it in.");
        assert_eq!(
            summary_line(2, 1),
            "2 things to fix, and 1 thing worth a look."
        );
        assert_eq!(
            summary_line(0, 3),
            "Nothing to fix, and 3 things worth a look."
        );
    }
}
