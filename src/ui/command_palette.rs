use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use adw::prelude::*;
use gtk4::prelude::*;
use gtk4::{
    Box as GtkBox, Entry, EventControllerKey, Label, ListBox, Orientation, PolicyType,
    PropagationPhase, ScrolledWindow, SelectionMode,
};
use libadwaita as adw;

#[derive(Clone)]
pub struct PaletteItem {
    pub id: String,
    pub label: String,
    pub subtitle: String,
}

#[derive(Clone)]
pub struct CommandPalette {
    window: adw::Window,
    entry: Entry,
    list: ListBox,
    items: Rc<RefCell<Vec<PaletteItem>>>,
    on_activate: Rc<RefCell<Option<Box<dyn Fn(&str)>>>>,
}

impl CommandPalette {
    pub fn new(parent: &impl IsA<gtk4::Window>) -> Self {
        let window = adw::Window::builder()
            .transient_for(parent)
            .modal(true)
            .default_width(520)
            .default_height(420)
            .title("Command palette")
            .resizable(false)
            .build();
        window.set_hide_on_close(true);

        let header = adw::HeaderBar::new();
        header.add_css_class("fond-chrome");
        header.set_show_end_title_buttons(false);
        header.set_show_start_title_buttons(false);

        let entry = Entry::new();
        entry.set_placeholder_text(Some("Search commands, headings, files…"));
        entry.set_hexpand(true);
        header.set_title_widget(Some(&entry));

        let list = ListBox::new();
        list.set_selection_mode(SelectionMode::Browse);
        list.add_css_class("navigation-sidebar");

        let scroll = ScrolledWindow::new();
        scroll.set_policy(PolicyType::Never, PolicyType::Automatic);
        scroll.set_child(Some(&list));
        scroll.set_vexpand(true);

        let toolbar = adw::ToolbarView::new();
        toolbar.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
        toolbar.add_top_bar(&header);
        toolbar.set_content(Some(&scroll));
        window.set_content(Some(&toolbar));

        let items: Rc<RefCell<Vec<PaletteItem>>> = Rc::new(RefCell::new(Vec::new()));
        let on_activate: Rc<RefCell<Option<Box<dyn Fn(&str)>>>> = Rc::new(RefCell::new(None));

        // Filter list as user types
        {
            let list_c = list.clone();
            let items_c = items.clone();
            entry.connect_changed(move |e| {
                let query = e.text().to_lowercase();
                rebuild_list(&list_c, &items_c.borrow(), &query);
            });
        }

        // Activate on Enter
        {
            let win_c = window.clone();
            let list_c = list.clone();
            let on_act = on_activate.clone();
            entry.connect_activate(move |_| {
                activate_selected(&list_c, &on_act, &win_c);
            });
        }

        // Activate on row click
        {
            let win_c = window.clone();
            let on_act = on_activate.clone();
            list.connect_row_activated(move |_, row| {
                let id = row.widget_name().to_string();
                if !id.is_empty() {
                    if let Some(f) = on_act.borrow().as_ref() {
                        f(&id);
                    }
                    win_c.close();
                }
            });
        }

        // Arrow keys navigate the list
        {
            let list_c = list.clone();
            let kc = EventControllerKey::new();
            kc.set_propagation_phase(PropagationPhase::Capture);
            kc.connect_key_pressed(move |_, key, _, _| {
                use gtk4::gdk::Key;
                match key {
                    Key::Down => {
                        move_selection(&list_c, 1);
                        glib::Propagation::Stop
                    }
                    Key::Up => {
                        move_selection(&list_c, -1);
                        glib::Propagation::Stop
                    }
                    _ => glib::Propagation::Proceed,
                }
            });
            entry.add_controller(kc);
        }

        // Escape closes
        {
            let win_c = window.clone();
            let kc2 = EventControllerKey::new();
            kc2.connect_key_pressed(move |_, key, _, _| {
                if key == gtk4::gdk::Key::Escape {
                    win_c.close();
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            });
            window.add_controller(kc2);
        }

        Self {
            window,
            entry,
            list,
            items,
            on_activate,
        }
    }

    pub fn set_on_activate(&self, f: impl Fn(&str) + 'static) {
        *self.on_activate.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_close(&self, f: impl Fn() + 'static) {
        self.window.connect_hide(move |_| f());
    }

    pub fn set_items(&self, items: Vec<PaletteItem>) {
        *self.items.borrow_mut() = items;
    }

    pub fn show(&self) {
        let query = self.entry.text().to_lowercase();
        rebuild_list(&self.list, &self.items.borrow(), &query);
        self.window.present();
        self.entry.grab_focus();
        // Select first item
        if let Some(row) = self.list.row_at_index(0) {
            self.list.select_row(Some(&row));
        }
    }
}

fn rebuild_list(list: &ListBox, items: &[PaletteItem], query: &str) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    let mut first = true;
    for item in items {
        if !query.is_empty()
            && !item.label.to_lowercase().contains(query)
            && !item.subtitle.to_lowercase().contains(query)
        {
            continue;
        }

        let row = make_row(item, query);
        list.append(&row);

        if first {
            list.select_row(Some(&row));
            first = false;
        }
    }
}

fn highlight_match(text: &str, query: &str) -> String {
    if query.is_empty() {
        return glib::markup_escape_text(text).to_string();
    }
    let lower_text = text.to_lowercase();
    if let Some(start) = lower_text.find(query) {
        let end = start + query.len();

        // `start`/`end` are byte offsets into `lower_text`, not `text` — case
        // folding can change a character's byte length (Turkish İ, Kelvin
        // sign K, German ß, …), so they aren't guaranteed to land on char
        // boundaries in the original (or even be in range) when such
        // characters appear before or within the match. Clamp into range,
        // then snap outward to the nearest valid boundary — slicing at a
        // non-boundary offset panics.
        let mut start = start.min(text.len());
        let mut end = end.min(text.len());
        while start > 0 && !text.is_char_boundary(start) {
            start -= 1;
        }
        while end < text.len() && !text.is_char_boundary(end) {
            end += 1;
        }
        if end < start {
            end = start;
        }

        let prefix = glib::markup_escape_text(&text[..start]);
        let matched = glib::markup_escape_text(&text[start..end]);
        let suffix = glib::markup_escape_text(&text[end..]);
        format!("{}<b>{}</b>{}", prefix, matched, suffix)
    } else {
        glib::markup_escape_text(text).to_string()
    }
}

fn make_row(item: &PaletteItem, query: &str) -> gtk4::ListBoxRow {
    let row = gtk4::ListBoxRow::new();
    row.set_widget_name(&item.id);

    let hbox = GtkBox::new(Orientation::Horizontal, 8);
    hbox.set_margin_top(6);
    hbox.set_margin_bottom(6);
    hbox.set_margin_start(12);
    hbox.set_margin_end(12);

    let vbox = GtkBox::new(Orientation::Vertical, 2);
    vbox.set_hexpand(true);

    let lbl = Label::new(None);
    lbl.set_use_markup(true);
    lbl.set_markup(&highlight_match(&item.label, query));
    lbl.set_xalign(0.0);
    vbox.append(&lbl);

    if !item.subtitle.is_empty() {
        let sub = Label::new(None);
        sub.set_use_markup(true);
        sub.set_markup(&highlight_match(&item.subtitle, query));
        sub.set_xalign(0.0);
        sub.add_css_class("dim-label");
        sub.add_css_class("caption");
        vbox.append(&sub);
    }

    hbox.append(&vbox);
    row.set_child(Some(&hbox));
    row
}

fn activate_selected(
    list: &ListBox,
    on_act: &Rc<RefCell<Option<Box<dyn Fn(&str)>>>>,
    win: &adw::Window,
) {
    if let Some(row) = list.selected_row() {
        let id = row.widget_name().to_string();
        if !id.is_empty() {
            if let Some(f) = on_act.borrow().as_ref() {
                f(&id);
            }
        }
        win.close();
    }
}

fn move_selection(list: &ListBox, delta: i32) {
    let current = list.selected_row().map(|r| r.index()).unwrap_or(0);
    let next = (current + delta).max(0);
    if let Some(row) = list.row_at_index(next) {
        list.select_row(Some(&row));
        row.grab_focus();
    }
}

// ── Default command items ─────────────────────────────────────────────────────

pub fn default_commands() -> Vec<PaletteItem> {
    vec![
        PaletteItem {
            id: "new_file".into(),
            label: "New blank document…".into(),
            subtitle: "Create a new document in the work folder".into(),
        },
        PaletteItem {
            id: "open_file".into(),
            label: "Open file…".into(),
            subtitle: "Browse to open a file".into(),
        },
        PaletteItem {
            id: "save".into(),
            label: "Save".into(),
            subtitle: crate::keybindings::shown("Save the open document ({save})").into(),
        },
        PaletteItem {
            id: "export".into(),
            label: "Export…".into(),
            subtitle: "Export to PDF, HTML, Word (to hand in, for InDesign or for Canva), LaTeX or EPUB".into(),
        },
        PaletteItem {
            id: "print".into(),
            label: "Print…".into(),
            subtitle: "Page range, layout and printer (Ctrl+P)".into(),
        },
        PaletteItem {
            id: "toggle_find".into(),
            label: "Find".into(),
            subtitle: crate::keybindings::shown("Find in this document ({find}; again for the next match)").into(),
        },
        PaletteItem {
            id: "find_replace".into(),
            label: "Find & replace".into(),
            subtitle: crate::keybindings::shown("Find and replace in this document ({replace})").into(),
        },
        PaletteItem {
            id: "find_in_files".into(),
            label: "Find in files\u{2026}".into(),
            subtitle: "Search across all project files (Ctrl+Shift+F)".into(),
        },
        PaletteItem {
            id: "project_outline".into(),
            label: "Project outline".into(),
            subtitle: "Jump to any heading in the current document".into(),
        },
        PaletteItem {
            id: "git_sync".into(),
            label: "Save a version and back up".into(),
            subtitle: crate::keybindings::shown("Save this version and send it to every backup location ({git_sync})").into(),
        },
        PaletteItem {
            id: "note_for_next_time".into(),
            label: "Note for next time\u{2026}".into(),
            subtitle: "A short note to yourself, shown when this document opens".into(),
        },
        PaletteItem {
            id: "check_spelling".into(),
            label: "Check spelling now".into(),
            subtitle: "Underline every misspelled word in the open documents (F7). Shift+F7 goes through them one by one".into(),
        },
        PaletteItem {
            id: "spell_walk".into(),
            label: "Spell check\u{2026}".into(),
            subtitle: "Go through each misspelled word and decide what to do with it (Shift+F7)".into(),
        },
        PaletteItem {
            id: "writing_history".into(),
            label: "Export writing history…".into(),
            subtitle: "A file showing each saved version of your writing, to show a teacher how it grew".into(),
        },
        PaletteItem {
            id: "recent_messages".into(),
            label: "Recent messages".into(),
            subtitle: "Read again anything Zerkalo said that has gone from the screen".into(),
        },
        PaletteItem {
            id: "text_bigger".into(),
            label: "Make text bigger".into(),
            subtitle: "Enlarge the writing (Ctrl+=)".into(),
        },
        PaletteItem {
            id: "text_smaller".into(),
            label: "Make text smaller".into(),
            subtitle: "Shrink the writing (Ctrl+-)".into(),
        },
        PaletteItem {
            id: "text_reset".into(),
            label: "Reset text size".into(),
            subtitle: "Back to the usual size (Ctrl+0)".into(),
        },
        PaletteItem {
            id: "recover".into(),
            label: "Recover\u{2026}".into(),
            subtitle: "Get back an earlier version, a saved copy, a deleted document or the latest from another computer".into(),
        },
        PaletteItem {
            id: "get_latest".into(),
            label: "Get latest from GitHub".into(),
            subtitle: "Bring everything backed up online down to this computer".into(),
        },
        PaletteItem {
            id: "toggle_profile".into(),
            label: "Draft or final preview".into(),
            subtitle: "Switch the preview between Final (full quality) and Draft (fast)".into(),
        },
        PaletteItem {
            id: "browse_snapshots".into(),
            label: "Saved versions\u{2026}".into(),
            subtitle: "Local backups saved automatically every time you save".into(),
        },
        PaletteItem {
            id: "browse_history".into(),
            label: "Online change history\u{2026}".into(),
            subtitle: "Backed-up history of earlier versions and what changed".into(),
        },
        PaletteItem {
            id: "settings".into(),
            label: "Settings…".into(),
            subtitle: "Open the settings dialog".into(),
        },
        PaletteItem {
            id: "toggle_preview".into(),
            label: "Show or hide the preview".into(),
            subtitle: "Show or hide the live preview pane".into(),
        },
        PaletteItem {
            id: "show_in_preview".into(),
            label: "Show cursor in preview".into(),
            subtitle: "Scroll the preview to the cursor's spot (or Ctrl+click in the text)".into(),
        },
        PaletteItem {
            id: "toggle_sidebar".into(),
            label: "Show or hide the sidebar".into(),
            subtitle: "Show or hide the sidebar".into(),
        },
        PaletteItem {
            id: "template".into(),
            label: "New from template…".into(),
            subtitle: "Choose a document template".into(),
        },
        PaletteItem {
            id: "insert_poem".into(),
            label: "Insert poem".into(),
            subtitle: "A titled poem with stanzas, set with verseatile".into(),
        },
        PaletteItem {
            id: "insert_verse_quote".into(),
            label: "Insert verse quotation".into(),
            subtitle: "Quote lines of verse in a block quote, keeping their line breaks".into(),
        },
        PaletteItem {
            id: "help".into(),
            label: "Help & shortcuts".into(),
            subtitle: "Open the help window (Ctrl+?)".into(),
        },
        PaletteItem {
            id: "focus_mode".into(),
            label: "Focus mode on or off".into(),
            subtitle: "Dim the sidebar for distraction-free writing".into(),
        },
    ]
}

pub fn heading_items(content: &str, path: &Path) -> Vec<PaletteItem> {
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("document");
    content
        .lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let trimmed = line.trim_start_matches('=');
            if trimmed.len() < line.len() && line.starts_with('=') {
                let level = line.len() - trimmed.len();
                let title = trimmed.trim().to_string();
                if !title.is_empty() {
                    return Some(PaletteItem {
                        id: format!("heading:{}:{}", i + 1, path.display()),
                        label: format!("{} {}", "=".repeat(level), title),
                        subtitle: format!("Line {} · {}", i + 1, filename),
                    });
                }
            }
            None
        })
        .collect()
}

// Builds palette rows from a file list but has no caller — the command palette currently
// surfaces `default_commands()` and heading_items only, not recently-opened files, even though
// `config.recent_files` (a separate, populated list — see the Ctrl+K palette's sibling "recent
// files" popover in app_window/mod.rs) would be the natural input. Plausible small feature gap,
// not abandoned code.
#[allow(dead_code)]
pub fn recent_file_items(files: &[PathBuf]) -> Vec<PaletteItem> {
    files
        .iter()
        .filter_map(|p| {
            let name = p.file_name()?.to_str()?.to_string();
            let parent = p
                .parent()
                .and_then(|d| d.to_str())
                .unwrap_or("")
                .to_string();
            Some(PaletteItem {
                id: format!("file:{}", p.display()),
                label: name,
                subtitle: parent,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_match_wraps_the_match_in_bold() {
        // Callers always lowercase `query` before calling this (see filter_items).
        let out = highlight_match("hello world", "world");
        assert_eq!(out, "hello <b>world</b>");
    }

    #[test]
    fn highlight_match_does_not_panic_when_lowercasing_shifts_byte_offsets_mid_character() {
        // Same scenario as search_panel's equivalent test: "İ" lowercases to
        // a longer byte sequence, so a naive byte-offset reuse against the
        // original string can slice mid-character and panic.
        let text = "stanİ日";
        let out = highlight_match(text, "stan");
        assert!(
            out.contains("<b>"),
            "should still produce a highlighted result: {out}"
        );
    }

    #[test]
    fn highlight_match_returns_escaped_text_unchanged_when_no_match() {
        let out = highlight_match("<tag> hello", "zzz");
        assert_eq!(out, "&lt;tag&gt; hello");
    }
}
