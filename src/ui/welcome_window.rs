use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Label, Orientation, ScrolledWindow, Separator};
use libadwaita as adw;

const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASE_NAME: &str = "Pencilled Note";

pub struct WelcomeWindow {
    window: adw::Window,
    on_dismissed: Rc<RefCell<Option<Box<dyn Fn()>>>>,
    on_blank: Rc<RefCell<Option<Box<dyn Fn()>>>>,
}

impl WelcomeWindow {
    /// True when no marker exists — the very first launch.
    pub fn is_first_run() -> bool {
        !crate::config::zerkalo_data_dir()
            .join(".welcome_version")
            .exists()
    }

    /// The version recorded the last time this window was shown, if any.
    pub fn last_seen() -> Option<String> {
        std::fs::read_to_string(crate::config::zerkalo_data_dir().join(".welcome_version"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    /// `last_seen` is the version recorded before this launch, so a person who
    /// skipped releases is shown each one they missed.
    pub fn new(
        parent: &impl IsA<gtk4::Window>,
        is_first_run: bool,
        last_seen: Option<String>,
    ) -> Self {
        let on_dismissed: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));

        let title = if is_first_run {
            "Welcome to Zerkalo"
        } else {
            "What's new"
        };
        let window = adw::Window::builder()
            .title(title)
            .transient_for(parent)
            .modal(true)
            .default_width(480)
            .default_height(580)
            .build();

        let header = adw::HeaderBar::new();
        header.add_css_class("fond-chrome");

        let outer = GtkBox::new(Orientation::Vertical, 0);

        let scroll = ScrolledWindow::new();
        scroll.set_vexpand(true);
        scroll.set_hscrollbar_policy(gtk4::PolicyType::Never);

        let body = GtkBox::new(Orientation::Vertical, 12);
        body.set_margin_start(24);
        body.set_margin_end(24);
        body.set_margin_top(20);
        body.set_margin_bottom(20);

        // Clamp caps the natural-width request so labels wrap within the window width
        // rather than forcing the window to expand to fit unwrapped text.
        let clamp = adw::Clamp::new();
        clamp.set_maximum_size(460);
        clamp.set_child(Some(&body));

        let app_title = Label::new(Some("Zerkalo"));
        app_title.add_css_class("title-1");
        app_title.set_halign(Align::Center);

        let sub_lbl = Label::new(Some(&format!("Version {VERSION} \"{RELEASE_NAME}\"")));
        sub_lbl.add_css_class("dim-label");
        sub_lbl.set_halign(Align::Center);
        sub_lbl.set_margin_bottom(4);

        body.append(&app_title);
        body.append(&sub_lbl);
        body.append(&Separator::new(Orientation::Horizontal));

        if is_first_run {
            body.append(&section_label("Why Zerkalo"));
            let why = Label::new(Some(
                "Typst is a modern alternative to Word and LaTeX: plain markup that compiles to a \
                 properly typeset PDF, without Word's formatting fights or LaTeX's steep learning \
                 curve. Zerkalo wraps that compiler in an editor built for writing prose — live \
                 preview, citations, academic styles, and git-backed history — so you get \
                 typesetting quality without leaving a familiar editing flow.",
            ));
            why.set_wrap(true);
            why.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
            why.set_xalign(0.0);
            why.set_hexpand(true);
            why.set_halign(Align::Fill);
            body.append(&why);

            body.append(&Separator::new(Orientation::Horizontal));
            body.append(&section_label("How Zerkalo works"));
            let intro = Label::new(Some(
                "Zerkalo is a Typst editor with a live preview pane. You write in Typst markup \
                 on the left and see the formatted PDF on the right. Your document is saved and \
                 compiled automatically as you type.",
            ));
            intro.set_wrap(true);
            intro.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
            intro.set_xalign(0.0);
            intro.set_hexpand(true);
            intro.set_halign(Align::Fill);
            body.append(&intro);

            // ASCII layout diagram
            let diagram = Label::new(Some(
                "┌─────────────────┬──────────────────┐\n\
                 │  File tree  ≡   │  Live preview    │\n\
                 ├─────────────────┤                  │\n\
                 │                 │  ┌────────────┐  │\n\
                 │   Editor        │  │  PDF page  │  │\n\
                 │   (light markup)│  │            │  │\n\
                 │                 │  └────────────┘  │\n\
                 ├─────────────────┴──────────────────┤\n\
                 │  Status bar  (word count, cursor)   │\n\
                 └────────────────────────────────────┘",
            ));
            diagram.add_css_class("monospace");
            diagram.add_css_class("dim-label");
            diagram.add_css_class("caption");
            diagram.set_xalign(0.0);
            diagram.set_margin_top(4);
            diagram.set_margin_bottom(4);
            body.append(&diagram);

            let diagram_note = Label::new(Some(
                "You type short instructions like *bold* — the preview on the right shows \
                 the real formatting.",
            ));
            diagram_note.add_css_class("dim-label");
            diagram_note.add_css_class("caption");
            diagram_note.set_wrap(true);
            diagram_note.set_xalign(0.0);
            diagram_note.set_margin_bottom(4);
            body.append(&diagram_note);

            body.append(&Separator::new(Orientation::Horizontal));
            body.append(&section_label("Getting started"));
            for item in [
                "Open or create a .typ file from the title-bar dropdown",
                crate::keybindings::shown("Press {save} to save — the preview on the right updates straight away"),
                "Use the formatting bar above the editor for Bold, Italic, and Headings",
                "Use Change document style, under Document tools in the ≡ menu, to change title, author, and style",
                "The Outline panel on the left shows your document structure — click to navigate",
            ] {
                body.append(&bullet_row(item));
            }

            body.append(&Separator::new(Orientation::Horizontal));
            body.append(&section_label("When you're ready"));
            for item in [
                "Type @ to insert a citation, once you've added a bibliography from the Citations panel",
                "Type # to see suggestions for tables, figures, and other building blocks",
                "Zerkalo hides the technical setup lines at the top of the file — change them from Change document style (≡ → Document tools), not by scrolling up",
                "Click \"show template\" in the status bar at the bottom if you ever want to see that setup section directly",
                crate::keybindings::shown("Forgot what a button does? Press {help_overlay} to label everything on screen, or replay this walkthrough anytime from ≡ → Help & about → Take the tour"),
            ] {
                body.append(&bullet_row(item));
            }
        } else {
            // Read from CHANGELOG.md, so it can never fall behind the release.
            let releases = crate::whats_new::for_dialog(last_seen.as_deref());
            for (n, rel) in releases.iter().enumerate() {
                if n > 0 {
                    body.append(&Separator::new(Orientation::Horizontal));
                }
                let heading = if rel.name.is_empty() {
                    format!("What's new in {}", rel.version)
                } else {
                    format!("What's new in {} \u{201c}{}\u{201d}", rel.version, rel.name)
                };
                body.append(&section_label(&heading));
                if !rel.subtitle.is_empty() {
                    let sub = Label::new(Some(&rel.subtitle));
                    sub.set_xalign(0.0);
                    sub.add_css_class("dim-label");
                    body.append(&sub);
                }
                for item in rel.items.iter().take(8) {
                    body.append(&bullet_row(item));
                }
            }
            if releases.iter().all(|r| r.items.is_empty()) {
                body.append(&bullet_row(
                    "See the changelog for what changed in this version.",
                ));
            }
        }

        body.append(&Separator::new(Orientation::Horizontal));
        body.append(&section_label("Keyboard shortcuts"));
        for (key, desc) in [
            (
                crate::keybindings::shown("{save}"),
                "Save and keep a version",
            ),
            (crate::keybindings::shown("{compile}"), "Update the preview"),
            (crate::keybindings::shown("{palette}"), "Command palette"),
            (crate::keybindings::shown("{find}"), "Find in document"),
            ("Ctrl+= / Ctrl+-", "Bigger / smaller text (Ctrl+0 resets)"),
            (crate::keybindings::shown("{next_tab}"), "Next open file"),
            (
                crate::keybindings::shown("{git_sync}"),
                "Save a version and back up",
            ),
        ] {
            body.append(&shortcut_row(key, desc));
        }

        scroll.set_child(Some(&clamp));
        outer.append(&scroll);
        outer.append(&Separator::new(Orientation::Horizontal));

        let footer = GtkBox::new(Orientation::Horizontal, 0);
        footer.set_margin_start(16);
        footer.set_margin_end(16);
        footer.set_margin_top(8);
        footer.set_margin_bottom(12);
        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        footer.append(&spacer);
        let on_blank: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        if is_first_run {
            let blank_btn = Button::with_label("Start with a blank page");
            blank_btn.add_css_class("flat");
            blank_btn.set_tooltip_text(Some(
                "Skips the choices. You can pick a look, add a title page or set up backup any time from ☰.",
            ));
            let (win_b, cb_b) = (window.clone(), on_blank.clone());
            blank_btn.connect_clicked(move |_| {
                win_b.close();
                if let Some(f) = cb_b.borrow().as_ref() {
                    f();
                }
            });
            footer.append(&blank_btn);
        }
        let btn_label = if is_first_run { "Get Started" } else { "Close" };
        let ok_btn = Button::with_label(btn_label);
        ok_btn.add_css_class("suggested-action");
        ok_btn.add_css_class("pill");
        footer.append(&ok_btn);
        outer.append(&footer);

        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
        toolbar_view.add_top_bar(&header);
        toolbar_view.set_content(Some(&outer));
        window.set_content(Some(&toolbar_view));

        let win_c = window.clone();
        let cb = on_dismissed.clone();
        ok_btn.connect_clicked(move |_| {
            win_c.close();
            if let Some(f) = cb.borrow().as_ref() {
                f();
            }
        });

        Self {
            window,
            on_dismissed,
            on_blank,
        }
    }

    /// Called after "Get Started" is clicked (after the window closes).
    pub fn set_on_blank(&self, f: impl Fn() + 'static) {
        *self.on_blank.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_dismissed(&self, f: impl Fn() + 'static) {
        *self.on_dismissed.borrow_mut() = Some(Box::new(f));
    }

    pub fn present(&self) {
        self.window.present();
    }

    /// Returns true when the welcome window should be shown (new install or version upgrade).
    pub fn should_show() -> bool {
        let marker = crate::config::zerkalo_data_dir().join(".welcome_version");
        std::fs::read_to_string(&marker)
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
            != VERSION
    }

    /// Record that the welcome window has been shown for this version.
    pub fn mark_shown() {
        let marker = crate::config::zerkalo_data_dir().join(".welcome_version");
        if let Some(parent) = marker.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(marker, VERSION);
    }
}

fn section_label(text: &str) -> Label {
    let lbl = Label::new(Some(text));
    lbl.set_xalign(0.0);
    lbl.add_css_class("heading");
    lbl
}

fn bullet_row(text: &str) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.set_margin_start(4);
    row.set_hexpand(true);
    let dot = Label::new(Some("•"));
    dot.set_valign(Align::Start);
    dot.add_css_class("dim-label");
    let lbl = Label::new(Some(text));
    lbl.set_xalign(0.0);
    lbl.set_wrap(true);
    lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    lbl.set_hexpand(true);
    lbl.set_halign(Align::Fill);
    row.append(&dot);
    row.append(&lbl);
    row
}

fn shortcut_row(key: &str, desc: &str) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.set_margin_start(4);
    row.set_hexpand(true);
    let key_lbl = Label::new(Some(key));
    key_lbl.set_width_chars(16);
    key_lbl.set_xalign(0.0);
    key_lbl.add_css_class("monospace");
    let desc_lbl = Label::new(Some(desc));
    desc_lbl.set_xalign(0.0);
    desc_lbl.set_hexpand(true);
    desc_lbl.set_halign(Align::Fill);
    desc_lbl.set_wrap(true);
    desc_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    desc_lbl.add_css_class("dim-label");
    row.append(&key_lbl);
    row.append(&desc_lbl);
    row
}
