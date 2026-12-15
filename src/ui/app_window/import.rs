//! Document import: pandoc-backed conversion (LaTeX, DOCX, Markdown, …), PDF
//! text extraction, the batch/folder queue, and the dialogs that front them.
//! Split out of `app_window.rs`, which was 8,302 lines.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Entry, Label, Orientation, ScrolledWindow};
use libadwaita as adw;

use super::super::editor_pane::EditorPane;
use super::show_alert;
use crate::config::Config;
use crate::ui::notify::Say;

// ── Document import via pandoc (LaTeX, Word, Markdown, OpenDocument Text) ──────

pub(super) struct ImportFormat {
    pub(super) label: &'static str,
    pub(super) icon: &'static str,
    /// File-glob patterns, e.g. `&["*.html", "*.htm"]`.
    pub(super) patterns: &'static [&'static str],
    /// Bare extensions (no dot), used to match dropped files — kept separate
    /// from `patterns` since drop-matching compares against `Path::extension()`.
    pub(super) extensions: &'static [&'static str],
    pub(super) filter_name: &'static str,
    pub(super) pandoc_from: &'static str,
}

pub(super) const IMPORT_FORMATS: &[ImportFormat] = &[
    ImportFormat {
        label: "LaTeX (.tex)",
        icon: "text-x-generic-symbolic",
        patterns: &["*.tex"],
        extensions: &["tex"],
        filter_name: "LaTeX files (*.tex)",
        pandoc_from: "latex",
    },
    ImportFormat {
        label: "Word (.docx)",
        icon: "x-office-document-symbolic",
        patterns: &["*.docx"],
        extensions: &["docx"],
        filter_name: "Word documents (*.docx)",
        pandoc_from: "docx",
    },
    ImportFormat {
        label: "Markdown (.md)",
        icon: "text-x-generic-symbolic",
        patterns: &["*.md", "*.markdown"],
        extensions: &["md", "markdown"],
        filter_name: "Markdown files (*.md)",
        pandoc_from: "markdown",
    },
    ImportFormat {
        label: "OpenDocument text (.odt)",
        icon: "x-office-document-symbolic",
        patterns: &["*.odt"],
        extensions: &["odt"],
        filter_name: "OpenDocument Text (*.odt)",
        pandoc_from: "odt",
    },
    ImportFormat {
        label: "HTML (.html)",
        icon: "text-x-generic-symbolic",
        patterns: &["*.html", "*.htm"],
        extensions: &["html", "htm"],
        filter_name: "HTML files (*.html)",
        pandoc_from: "html",
    },
    ImportFormat {
        label: "EPUB (.epub)",
        icon: "x-office-document-symbolic",
        patterns: &["*.epub"],
        extensions: &["epub"],
        filter_name: "EPUB files (*.epub)",
        pandoc_from: "epub",
    },
    ImportFormat {
        label: "Rich text (.rtf)",
        icon: "x-office-document-symbolic",
        patterns: &["*.rtf"],
        extensions: &["rtf"],
        filter_name: "Rich Text files (*.rtf)",
        pandoc_from: "rtf",
    },
];

/// Read-only list of past import attempts (`ImportLog`), reached from the
/// history icon in the Import picker dialog.
/// Find the `ImportFormat` a history record's stored label refers to, so
/// "Retry" can re-run the same pipeline without the user re-picking a format.
fn find_import_format_by_label(label: &str) -> Option<&'static ImportFormat> {
    IMPORT_FORMATS.iter().find(|f| f.label == label)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn show_import_history_dialog(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    work_dir: &std::path::Path,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
) {
    show_import_history_dialog_filtered(window, editor, work_dir, cfg, toast_overlay, false);
}

#[allow(clippy::too_many_arguments)]
fn show_import_history_dialog_filtered(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    work_dir: &std::path::Path,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
    initial_failed_only: bool,
) {
    let log = crate::import_log::ImportLog::load();

    let dlg = adw::Window::new();
    dlg.set_title(Some("Import history"));
    dlg.set_default_size(480, 460);
    dlg.set_transient_for(Some(window));
    dlg.set_modal(true);

    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    let title_lbl = gtk4::Label::new(Some("Import history"));
    title_lbl.add_css_class("heading");
    header.set_title_widget(Some(&title_lbl));

    if log.records.is_empty() {
        let empty = adw::StatusPage::new();
        empty.set_icon_name(Some("document-open-recent-symbolic"));
        empty.set_title("No imports yet");
        empty.set_description(Some("Documents you import will be listed here."));
        empty.set_vexpand(true);
        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
        toolbar_view.add_top_bar(&header);
        toolbar_view.set_content(Some(&empty));
        dlg.set_content(Some(&toolbar_view));
        dlg.present();
        return;
    }

    let clear_btn = Button::from_icon_name("user-trash-symbolic");
    clear_btn.add_css_class("flat");
    clear_btn.set_tooltip_text(Some("Clear History"));
    clear_btn.update_property(&[gtk4::accessible::Property::Label("Clear History")]);
    header.pack_end(&clear_btn);
    {
        let win_c = window.clone();
        let ep_c = editor.clone();
        let work_dir_c = work_dir.to_path_buf();
        let cfg_c = cfg.clone();
        let toast_c = toast_overlay.clone();
        let dlg_c = dlg.clone();
        clear_btn.connect_clicked(move |_| {
            let mut log = crate::import_log::ImportLog::load();
            log.clear();
            dlg_c.close();
            show_import_history_dialog(&win_c, &ep_c, &work_dir_c, &cfg_c, &toast_c);
        });
    }

    let failed_only_btn = gtk4::ToggleButton::new();
    failed_only_btn.set_icon_name("dialog-warning-symbolic");
    failed_only_btn.set_tooltip_text(Some("Show only failed imports"));
    failed_only_btn.update_property(&[gtk4::accessible::Property::Label(
        "Show only failed imports",
    )]);
    failed_only_btn.add_css_class("flat");
    failed_only_btn.set_active(initial_failed_only);
    header.pack_end(&failed_only_btn);

    let search_entry = gtk4::SearchEntry::new();
    search_entry.set_placeholder_text(Some("Filter by filename, format, or message…"));
    search_entry.set_margin_start(12);
    search_entry.set_margin_end(12);
    search_entry.set_margin_top(8);

    let outer_box = GtkBox::new(Orientation::Vertical, 0);
    outer_box.append(&search_entry);

    let list_box = gtk4::ListBox::new();
    list_box.add_css_class("boxed-list");
    list_box.set_selection_mode(gtk4::SelectionMode::None);

    let total = log.records.len();
    for (display_idx, record) in log.records.iter().rev().enumerate() {
        let record_idx = total - 1 - display_idx;
        let row = adw::ActionRow::new();
        let name = record
            .source
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?");
        row.set_title(name);
        row.set_subtitle(&format!(
            "{} · {} · {}",
            record.date, record.format, record.message
        ));
        row.set_widget_name(
            &format!(
                "{}|{} {} {}",
                if record.success { "ok" } else { "fail" },
                name,
                record.format,
                record.message
            )
            .to_lowercase(),
        );

        let prefix = if record.success {
            let img = gtk4::Image::from_icon_name("emblem-ok-symbolic");
            img.add_css_class("success");
            img
        } else {
            let img = gtk4::Image::from_icon_name("dialog-warning-symbolic");
            img.add_css_class("warning");
            img
        };
        row.add_prefix(&prefix);

        if let Some(output) = &record.output {
            if output.exists() {
                let reveal_btn = Button::from_icon_name("folder-open-symbolic");
                reveal_btn.add_css_class("flat");
                reveal_btn.set_valign(Align::Center);
                reveal_btn.set_tooltip_text(Some("Show containing folder"));
                reveal_btn.update_property(&[gtk4::accessible::Property::Label(
                    "Show containing folder",
                )]);
                let output_dir = output.parent().map(|p| p.to_path_buf());
                reveal_btn.connect_clicked(move |_| {
                    if let Some(dir) = &output_dir {
                        gtk4::FileLauncher::new(Some(&gtk4::gio::File::for_path(dir))).launch(
                            None::<&gtk4::Window>,
                            gtk4::gio::Cancellable::NONE,
                            |_| {},
                        );
                    }
                });
                row.add_suffix(&reveal_btn);
            }
        }

        if !record.success && record.source.exists() {
            let retry_btn = Button::from_icon_name("view-refresh-symbolic");
            retry_btn.add_css_class("flat");
            retry_btn.set_valign(Align::Center);
            retry_btn.set_tooltip_text(Some("Retry"));
            retry_btn.update_property(&[gtk4::accessible::Property::Label("Retry")]);
            let win_c = window.clone();
            let ep_c = editor.clone();
            let work_dir_c = work_dir.to_path_buf();
            let cfg_c = cfg.clone();
            let toast_c = toast_overlay.clone();
            let dlg_c = dlg.clone();
            let source = record.source.clone();
            let format_label = record.format.clone();
            retry_btn.connect_clicked(move |_| {
                dlg_c.close();
                if format_label == "PDF (.pdf)" {
                    run_pdf_import(&win_c, &ep_c, source.clone());
                } else if let Some(fmt) = find_import_format_by_label(&format_label) {
                    run_pandoc_import(
                        &win_c,
                        &ep_c,
                        &cfg_c,
                        &toast_c,
                        &work_dir_c,
                        source.clone(),
                        fmt,
                    );
                } else {
                    // Matches this history record's stored format string
                    // against today's IMPORT_FORMATS by exact label text —
                    // if a label is ever renamed, older records still carry
                    // the old one and this falls through here. That used to
                    // be a silent no-op (the button did nothing, with no
                    // clue why); surfacing it means a future rename gets
                    // noticed instead of quietly breaking old history entries.
                    let t = adw::Toast::new(&format!(
                        "Can't retry — unrecognized import format \"{format_label}\". \
                         Use Import… to pick the format again.",
                    ));
                    t.set_timeout(6);
                    toast_c.say(t);
                }
            });
            row.add_suffix(&retry_btn);
        }

        let delete_btn = Button::from_icon_name("edit-delete-symbolic");
        delete_btn.add_css_class("flat");
        delete_btn.set_valign(Align::Center);
        delete_btn.set_tooltip_text(Some("Remove from history"));
        delete_btn.update_property(&[gtk4::accessible::Property::Label("Remove from history")]);
        let win_c = window.clone();
        let ep_c = editor.clone();
        let work_dir_c = work_dir.to_path_buf();
        let cfg_c = cfg.clone();
        let toast_c = toast_overlay.clone();
        let dlg_c = dlg.clone();
        delete_btn.connect_clicked(move |_| {
            let mut log = crate::import_log::ImportLog::load();
            log.remove(record_idx);
            dlg_c.close();
            show_import_history_dialog(&win_c, &ep_c, &work_dir_c, &cfg_c, &toast_c);
        });
        row.add_suffix(&delete_btn);

        list_box.append(&row);
    }

    let search_text: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    {
        let search_text_c = search_text.clone();
        let failed_only_c = failed_only_btn.clone();
        list_box.set_filter_func(move |row| {
            let wn = row.widget_name().to_string();
            let Some((status, text)) = wn.split_once('|') else {
                return true;
            };
            if failed_only_c.is_active() && status != "fail" {
                return false;
            }
            let query = search_text_c.borrow();
            query.is_empty() || text.contains(query.as_str())
        });
    }
    {
        let lb = list_box.clone();
        let search_text_c = search_text.clone();
        search_entry.connect_search_changed(move |e| {
            *search_text_c.borrow_mut() = e.text().to_lowercase();
            lb.invalidate_filter();
        });
    }
    {
        let lb = list_box.clone();
        failed_only_btn.connect_toggled(move |_| {
            lb.invalidate_filter();
        });
    }

    let scroll = ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_child(Some(&list_box));
    scroll.set_margin_start(12);
    scroll.set_margin_end(12);
    scroll.set_margin_top(8);
    scroll.set_margin_bottom(12);
    outer_box.append(&scroll);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&outer_box));
    dlg.set_content(Some(&toolbar_view));
    dlg.present();
}

/// If `path` already exists, find the next free "`stem` (N).typ" instead of
/// silently overwriting it — mirrors the "Untitled 2.typ" collision-avoidance
/// convention in `library_window.rs::create_new_from_template`.
fn unique_typ_path(path: std::path::PathBuf) -> std::path::PathBuf {
    if !path.exists() {
        return path;
    }
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output")
        .to_string();
    let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let mut n = 1;
    loop {
        let candidate = dir.join(format!("{stem} ({n}).typ"));
        if !candidate.exists() {
            return candidate;
        }
        n += 1;
    }
}

/// Translate a couple of common pandoc failure signatures into a plain-language
/// message; anything else falls back to the raw stderr (first 5 lines).
fn describe_pandoc_failure(stderr: &str) -> String {
    let lower = stderr.to_lowercase();
    if lower.contains("unknown writer")
        || lower.contains("unrecognized output format")
        || lower.contains("unknown output format")
    {
        return format!(
            "Your pandoc is too old to write Typst files — version 3.1 or later \
             is required.\n\n{}",
            pandoc_install_hint(),
        );
    }
    // Inside the flatpak the spawn succeeds even with no pandoc installed,
    // because what gets spawned is flatpak-spawn. A missing pandoc arrives
    // here as a shell "not found" on stderr instead of a spawn error, and used
    // to be shown raw.
    if lower.contains("command not found")
        || lower.contains("no such file or directory")
        || lower.contains("failed to execute")
        || lower.contains("executable file not found")
    {
        return pandoc_install_hint();
    }
    if lower.contains("permission denied") {
        return "Zerkalo wasn't allowed to read that file, or to write next to \
                it. Check the file's permissions, or copy it somewhere in your \
                home folder and import it from there."
            .to_string();
    }
    if lower.contains("does not exist")
        || lower.contains("cannot decode")
        || lower.contains("parse error")
    {
        return format!(
            "The file couldn't be read as the format it was imported as. If it \
             was picked with the wrong format, try again with the right one.\n\n\
             pandoc said:\n{}",
            stderr.lines().take(4).collect::<Vec<_>>().join("\n"),
        );
    }
    format!(
        "pandoc couldn't convert this file.\n\n{}",
        stderr.lines().take(5).collect::<Vec<_>>().join("\n")
    )
}

/// Best-effort detection of Zotero/Mendeley/EndNote field codes inside a
/// `.docx`'s `word/document.xml` — these citation managers store citations as
/// proprietary custom-XML field codes that pandoc's docx reader doesn't
/// understand, so such citations silently convert to nothing rather than a
/// Typst `@key`, unlike plain typed citations. Requires `unzip`; if it's
/// missing or the file can't be read, this just reports no signatures found
/// rather than blocking the import on a missing optional tool.
fn docx_has_citation_manager_fields(path: &std::path::Path) -> bool {
    let Ok(output) = crate::git_sync::host_command("unzip")
        .arg("-p")
        .arg(path)
        .arg("word/document.xml")
        .output()
    else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    let xml = String::from_utf8_lossy(&output.stdout).to_lowercase();
    xml.contains("zotero") || xml.contains("mendeley") || xml.contains("endnote")
}

/// Reads a child's pipe to completion on its own thread, handing back a buffer
/// the caller collects once the process has exited.
///
/// A child whose stdout/stderr are captured but never read blocks as soon as it
/// fills the pipe buffer (64 KiB on Linux) and never exits — so waiting for
/// exit before reading, as this used to, can hang forever on exactly the
/// documents most likely to produce warnings.
fn drain_pipe<R: std::io::Read + Send + 'static>(
    pipe: Option<R>,
) -> std::sync::Arc<std::sync::Mutex<String>> {
    let buf = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    if let Some(mut pipe) = pipe {
        let buf_c = buf.clone();
        std::thread::spawn(move || {
            let mut s = String::new();
            let _ = std::io::Read::read_to_string(&mut pipe, &mut s);
            if let Ok(mut guard) = buf_c.lock() {
                *guard = s;
            }
        });
    }
    buf
}

fn take_drained(buf: &std::sync::Arc<std::sync::Mutex<String>>) -> String {
    buf.lock().map(|g| g.clone()).unwrap_or_default()
}

/// Guidance for installing pandoc, correct for how Zerkalo is actually running.
///
/// Inside the flatpak, pandoc is run on the host through `flatpak-spawn`, so it
/// has to be installed on the computer rather than into the sandbox — the old
/// message listed distro commands without saying where to run them.
fn pandoc_install_hint() -> String {
    let where_ = if crate::git_sync::in_flatpak() {
        "Zerkalo converts documents using pandoc, which runs outside the \
         sandbox — install it on your computer, not into Zerkalo:"
    } else {
        "Zerkalo converts documents using pandoc. Install it with your \
         package manager:"
    };
    format!(
        "{where_}\n\
         \n  sudo zypper install pandoc\
         \n  sudo apt install pandoc\
         \n  sudo dnf install pandoc\
         \n  brew install pandoc\
         \n\nVersion 3.1 or later is required for Typst output."
    )
}

/// Checks pandoc is present and new enough *before* a conversion starts.
///
/// Returns `None` when it can be used, or a ready-to-show explanation when it
/// can't. Previously the only check was whether the process could be spawned,
/// which inside the flatpak is a check on `flatpak-spawn` rather than on pandoc
/// — so for the app's primary distribution a missing pandoc produced a raw
/// shell error instead of instructions, and too old a pandoc produced an
/// "unknown writer" message from deep inside the conversion.
fn pandoc_unavailable_reason() -> Option<String> {
    let output = crate::git_sync::host_command("pandoc")
        .arg("--version")
        .output();
    let Ok(output) = output else {
        return Some(pandoc_install_hint());
    };
    if !output.status.success() {
        return Some(pandoc_install_hint());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    match parse_pandoc_version(&text) {
        Some((major, minor)) if (major, minor) < (3, 1) => Some(format!(
            "Your pandoc is version {major}.{minor}, which can't write Typst \
             files. Version 3.1 or later is required.\n\n{}",
            pandoc_install_hint(),
        )),
        // Unparseable version: let the conversion try rather than refuse over a
        // banner we didn't recognise.
        _ => None,
    }
}

/// Pulls `(major, minor)` out of `pandoc --version`'s first line, e.g.
/// `pandoc 3.1.11.1` -> `(3, 1)`.
fn parse_pandoc_version(text: &str) -> Option<(u32, u32)> {
    let first = text.lines().next()?;
    let version = first.split_whitespace().nth(1)?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().and_then(|m| m.parse().ok()).unwrap_or(0);
    Some((major, minor))
}

/// A private directory to convert into, so nothing is written beside the
/// user's source file until they accept the result in the preview.
///
/// Deliberately under `~/.cache`, **not** `std::env::temp_dir()`: in the
/// flatpak, pandoc runs on the host via `flatpak-spawn`, and `/tmp` inside the
/// sandbox is not the host's `/tmp` — output written there would be invisible
/// to the app. `--filesystem=home` makes a path under the real home resolve to
/// the same file on both sides.
fn import_staging_dir() -> std::io::Result<std::path::PathBuf> {
    let base = shellexpand::tilde("~/.cache/zerkalo/import").into_owned();
    // Nanosecond stamp plus pid: enough to keep concurrent batch workers and a
    // second window out of each other's staging directories.
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::path::PathBuf::from(base).join(format!("{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Retires staging directories left behind by a crash or a kill. Anything still
/// present from a previous run is finished with — a live import holds its own
/// directory for the length of one conversion, not across launches.
pub fn prune_import_staging() {
    let base = shellexpand::tilde("~/.cache/zerkalo/import").into_owned();
    let Ok(entries) = std::fs::read_dir(&base) else {
        return;
    };
    let cutoff = std::time::SystemTime::now() - Duration::from_secs(60 * 60 * 6);
    for entry in entries.flatten() {
        let modified = entry.metadata().and_then(|m| m.modified()).ok();
        if modified.map(|m| m < cutoff).unwrap_or(false) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Rewrites the absolute media paths pandoc emits into ones relative to the
/// document, so the extracted images resolve once the document is saved.
///
/// `--extract-media` given an absolute directory makes pandoc write
/// `#image("/abs/staging/foo_media/image1.png")`. Typst resolves a `/`-rooted
/// path against the project root rather than the filesystem, so those would not
/// load even before the staging directory is deleted.
fn rewrite_media_paths(content: &str, staging_media: &std::path::Path, media_name: &str) -> String {
    let abs = staging_media.display().to_string();
    if abs.is_empty() {
        return content.to_string();
    }
    content.replace(&abs, media_name)
}

/// Build the base pandoc invocation for converting `input_name` (a bare
/// filename, relative to `input_dir`) to Typst. `.current_dir()` on the outer
/// Command only moves `flatpak-spawn`'s own cwd inside the sandbox, not the
/// host pandoc process's — flatpak-spawn needs an explicit `--directory=`,
/// the same reason git_sync's `git_cmd` uses `-C <repo>` instead of relying
/// on `.current_dir()`.
///
/// The working directory stays the *input's* folder even though the output goes
/// elsewhere: pandoc resolves a source's own relative references (LaTeX
/// `\includegraphics{fig.png}`, HTML `<img src="fig.png">`) against the working
/// directory, so converting from somewhere else would silently lose every
/// sibling image. Only `-o` and `--extract-media` are redirected, as absolute
/// paths into the staging directory.
fn build_pandoc_command(
    input_dir: &std::path::Path,
    input_name: &str,
    pandoc_from: &str,
    out_path: &std::path::Path,
    media_dir: &std::path::Path,
) -> std::process::Command {
    let mut cmd = if crate::git_sync::in_flatpak() {
        let mut c = std::process::Command::new("flatpak-spawn");
        c.arg("--host")
            .arg(format!("--directory={}", input_dir.display()))
            .arg("pandoc");
        c
    } else {
        let mut c = std::process::Command::new("pandoc");
        c.current_dir(input_dir);
        c
    };
    // `./` so a file whose name starts with `-` is read as a file, not an option
    // (`--lua-filter=…` would otherwise run a script).
    let input_arg = if input_name.starts_with('/') {
        input_name.to_string()
    } else {
        format!("./{input_name}")
    };
    cmd.arg(input_arg)
        .arg("-f")
        .arg(pandoc_from)
        .arg("-t")
        .arg("typst")
        .arg("--standalone")
        .arg(format!("--extract-media={}", media_dir.display()))
        .arg("-o")
        .arg(out_path)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    cmd
}

/// Recursively copy a directory (used to relocate pandoc's `--extract-media`
/// output when the user chooses a different destination than the source's
/// own folder in the import-preview dialog).
fn copy_dir_recursive(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), &dest)?;
        }
    }
    Ok(())
}

/// Recursively collect files under `dir` matching any of `extensions`, for
/// "Include subfolders" in batch import. Skips hidden directories (`.git`
/// and similar) and any `*_media` directory — pandoc's own `--extract-media`
/// output, not a source document folder.
fn scan_files_recursive(
    dir: &std::path::Path,
    extensions: &[&str],
    out: &mut Vec<std::path::PathBuf>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if name.starts_with('.') || name.ends_with("_media") {
                continue;
            }
            scan_files_recursive(&path, extensions, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .map(|ext| extensions.iter().any(|want| want.eq_ignore_ascii_case(ext)))
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
}

/// First `.bib`/`.yaml`/`.yml` file directly inside `dir`, if any — the same
/// matching rule as the project-root auto-detect at startup (`app_window.rs`,
/// "Auto-detect .bib when no bib is configured"), reused here to offer the
/// same convenience right after importing a document that likely cites one.
fn find_bib_like_file(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    std::fs::read_dir(dir).ok()?.find_map(|e| {
        let path = e.ok()?.path();
        let ext = path.extension().and_then(|x| x.to_str())?;
        if ext.eq_ignore_ascii_case("bib")
            || ext.eq_ignore_ascii_case("yaml")
            || ext.eq_ignore_ascii_case("yml")
        {
            Some(path)
        } else {
            None
        }
    })
}

/// If `cfg.bib_path` isn't already set, look for a bibliography file next to
/// the just-imported source and offer to use it via a toast action.
/// Returns `true` if a bibliography-like file was found next to the import
/// (whether or not a toast ended up being shown for it), so callers can
/// decide whether a *different* nudge (see `warn_if_citations_without_bib`)
/// still applies.
fn offer_bib_autodetect(
    toast_overlay: &adw::ToastOverlay,
    cfg: &Rc<RefCell<Config>>,
    input_dir: &std::path::Path,
) -> bool {
    let Some(bib_path) = find_bib_like_file(input_dir) else {
        return false;
    };
    if cfg.borrow().bib_path.is_some() {
        return true;
    }
    let name = bib_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("bibliography file")
        .to_string();
    let toast = adw::Toast::new(&format!("Found {name} — use it as your bibliography?"));
    toast.set_button_label(Some("Set"));
    toast.set_timeout(6);
    let cfg_c = cfg.clone();
    toast.connect_button_clicked(move |_| {
        let mut c = cfg_c.borrow_mut();
        c.bib_path = Some(bib_path.clone());
        let _ = c.save();
    });
    toast_overlay.say(toast);
    true
}

/// Shown after a successful pandoc conversion, before anything is written
/// permanently: a read-only preview of the generated Typst (matching the
/// "Preview Code" window in `template_dialog.rs`) plus a destination choice.
/// "Import" writes the chosen destination and opens it; "Discard" deletes the
/// temporary files pandoc already wrote and does nothing further.
#[allow(clippy::too_many_arguments)]
/// A rough, at-a-glance read of what pandoc produced, shown above the preview
/// text so a user can judge conversion fidelity before committing — especially
/// useful for math-heavy sources, where LaTeX-to-Typst equation syntax
/// sometimes needs manual cleanup that a silent word count wouldn't hint at.
/// Counts probable Typst `@key` citations — an `@` not preceded by a word
/// character and followed by an identifier-starting letter, which excludes
/// email addresses and other incidental `@` uses.
fn count_citations(text: &str) -> usize {
    let bytes = text.as_bytes();
    bytes
        .iter()
        .enumerate()
        .filter(|(i, &b)| {
            if b != b'@' {
                return false;
            }
            let prev_is_wordchar = *i > 0 && (bytes[*i - 1] as char).is_alphanumeric();
            let next_is_ident_start = text[*i + 1..]
                .chars()
                .next()
                .map(|c| c.is_alphabetic())
                .unwrap_or(false);
            !prev_is_wordchar && next_is_ident_start
        })
        .count()
}

/// If the converted document cites sources but no bibliography is configured
/// and none was found next to it, nudge the user. This is deliberately just a
/// nudge, not extraction: DOCX/ODT documents with Zotero/Mendeley-managed
/// citations carry that data in proprietary field codes, not something
/// pandoc's CLI can export as a standalone `.bib` file.
fn warn_if_citations_without_bib(
    toast_overlay: &adw::ToastOverlay,
    cfg: &Rc<RefCell<Config>>,
    processed: &str,
    found_nearby_bib: bool,
) {
    if found_nearby_bib || cfg.borrow().bib_path.is_some() {
        return;
    }
    if count_citations(processed) == 0 {
        return;
    }
    let toast = adw::Toast::new(
        "This document cites sources but no bibliography is set. If it used \
         Zotero, Mendeley, or EndNote, export your library to a .bib file and \
         place it alongside this document.",
    );
    toast.set_timeout(8);
    toast_overlay.say(toast);
}

fn summarize_import_content(text: &str) -> String {
    let words = crate::writing_log::count_words(text);
    let headings = text
        .lines()
        .filter(|l| l.trim_start().starts_with('='))
        .count();
    let images = text.matches("image(").count();
    let citations = count_citations(text);

    // Rough: Typst inline/block math is `$...$`; count paired delimiters.
    let equations = text.matches('$').count() / 2;

    let mut parts = vec![format!("{words} word{}", if words == 1 { "" } else { "s" })];
    if headings > 0 {
        parts.push(format!(
            "{headings} heading{}",
            if headings == 1 { "" } else { "s" }
        ));
    }
    if images > 0 {
        parts.push(format!(
            "{images} image{}",
            if images == 1 { "" } else { "s" }
        ));
    }
    if citations > 0 {
        parts.push(format!(
            "{citations} citation{}",
            if citations == 1 { "" } else { "s" }
        ));
    }
    if equations > 0 {
        parts.push(format!(
            "~{equations} equation{} — review math syntax",
            if equations == 1 { "" } else { "s" }
        ));
    }
    parts.join(" · ")
}

// Each argument is a distinct widget or piece of state this flow needs; a
// struct here would just be a bag with one caller.
#[allow(clippy::too_many_arguments)]
fn show_import_preview_dialog(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
    input_path: std::path::PathBuf,
    fmt_label: &'static str,
    processed: String,
    tracked_changes: Vec<crate::doc_import::TrackedChange>,
    staging: std::path::PathBuf,
    media_name: String,
    work_dir: std::path::PathBuf,
    pandoc_warnings: String,
) {
    let input_dir = input_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document")
        .to_string();
    let out_name = format!("{stem}.typ");

    let dlg = adw::Window::new();
    dlg.set_title(Some("Import Preview"));
    dlg.set_default_size(680, 560);
    dlg.set_transient_for(Some(window));
    dlg.set_modal(false);

    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    let discard_btn = Button::with_label("Don't keep it");
    discard_btn.add_css_class("flat");
    header.pack_start(&discard_btn);
    let import_btn = Button::with_label("Import");
    import_btn.add_css_class("suggested-action");
    header.pack_end(&import_btn);

    let outer = GtkBox::new(Orientation::Vertical, 0);

    let dest_group = adw::PreferencesGroup::new();
    dest_group.set_margin_start(12);
    dest_group.set_margin_end(12);
    dest_group.set_margin_top(8);
    dest_group.set_margin_bottom(8);
    let dest_row = adw::ComboRow::new();
    dest_row.set_title("Save to");
    let same_as_project = input_dir == work_dir;
    dest_row.set_model(Some(&gtk4::StringList::new(&[
        "This project",
        "Same folder as source file",
    ])));
    dest_row.set_selected(if same_as_project { 0 } else { 1 });
    dest_group.add(&dest_row);
    outer.append(&dest_group);

    let summary_lbl = gtk4::Label::new(Some(&summarize_import_content(&processed)));
    summary_lbl.add_css_class("dim-label");
    summary_lbl.add_css_class("caption");
    summary_lbl.set_halign(Align::Start);
    summary_lbl.set_margin_start(16);
    summary_lbl.set_margin_bottom(6);
    summary_lbl.set_wrap(true);
    outer.append(&summary_lbl);

    let warning_lines: Vec<&str> = pandoc_warnings
        .lines()
        .filter(|l| !l.trim().is_empty())
        .collect();
    if !warning_lines.is_empty() {
        // Neutral wording: this dialog now serves both the in-process readers
        // and the pandoc hand-off, and "pandoc reported…" is wrong for the
        // formats Zerkalo converts itself.
        let warn_lbl = gtk4::Label::new(Some(&format!(
            "{} note{} about this conversion:\n{}",
            warning_lines.len(),
            if warning_lines.len() == 1 { "" } else { "s" },
            warning_lines
                .iter()
                .take(5)
                .copied()
                .collect::<Vec<&str>>()
                .join("\n"),
        )));
        warn_lbl.add_css_class("warning");
        warn_lbl.add_css_class("caption");
        warn_lbl.set_halign(Align::Start);
        warn_lbl.set_xalign(0.0);
        warn_lbl.set_margin_start(16);
        warn_lbl.set_margin_end(16);
        warn_lbl.set_margin_bottom(6);
        warn_lbl.set_wrap(true);
        outer.append(&warn_lbl);
    }

    let is_docx = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("docx"))
        .unwrap_or(false);
    // The in-process .docx reader already reports this in its notes above, so
    // only fall back to the external check when it hasn't.
    let already_flagged = pandoc_warnings.contains("reference manager");
    if is_docx
        && !already_flagged
        && count_citations(&processed) == 0
        && docx_has_citation_manager_fields(&input_path)
    {
        let zotero_lbl = gtk4::Label::new(Some(
            "This document appears to use Zotero/Mendeley/EndNote-linked citations, \
             which pandoc can't read directly — that's likely why no citations \
             converted. In Word, use your citation manager's \"Unlink Citations\" \
             (or equivalent) first, then re-import.",
        ));
        zotero_lbl.add_css_class("warning");
        zotero_lbl.add_css_class("caption");
        zotero_lbl.set_halign(Align::Start);
        zotero_lbl.set_xalign(0.0);
        zotero_lbl.set_margin_start(16);
        zotero_lbl.set_margin_end(16);
        zotero_lbl.set_margin_bottom(6);
        zotero_lbl.set_wrap(true);
        outer.append(&zotero_lbl);
    }

    let tv = gtk4::TextView::new();
    tv.set_editable(false);
    tv.set_monospace(true);
    tv.set_left_margin(12);
    tv.set_right_margin(12);
    tv.set_top_margin(8);
    tv.set_bottom_margin(8);
    tv.buffer().set_text(&processed);
    let scroll = ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll.set_child(Some(&tv));
    outer.append(&scroll);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&outer));
    dlg.set_content(Some(&toolbar_view));

    // Discard and closing the window are the same thing: both throw the
    // conversion away. Only the Discard button used to clean up, so closing the
    // preview with the window controls orphaned the staged files.
    let accepted = Rc::new(std::cell::Cell::new(false));
    {
        let dlg_c = dlg.clone();
        discard_btn.connect_clicked(move |_| dlg_c.close());
    }
    {
        let staging_c = staging.clone();
        let input_path_c = input_path.clone();
        let accepted_c = accepted.clone();
        dlg.connect_close_request(move |_| {
            if !accepted_c.get() {
                let _ = std::fs::remove_dir_all(&staging_c);
                let mut log = crate::import_log::ImportLog::load();
                log.record(
                    input_path_c.clone(),
                    fmt_label,
                    None,
                    false,
                    "Discarded by user",
                );
            }
            glib::Propagation::Proceed
        });
    }

    {
        let dlg_c = dlg.clone();
        let editor_c = editor.clone();
        let cfg_c = cfg.clone();
        let toast_overlay_c = toast_overlay.clone();
        let input_path_c = input_path.clone();
        let input_dir_c = input_dir.clone();
        let staging_c = staging.clone();
        let accepted_c2 = accepted.clone();
        let win_c = window.clone();
        let out_name_c = out_name.clone();
        let media_name_c = media_name.clone();
        let dest_row_c = dest_row.clone();
        let processed_c = processed.clone();
        let tracked_changes_c = tracked_changes.clone();
        let stem_c = stem.clone();
        import_btn.connect_clicked(move |_| {
            let final_dir = if dest_row_c.selected() == 0 {
                work_dir.clone()
            } else {
                input_dir_c.clone()
            };
            let final_path = unique_typ_path(final_dir.join(&out_name_c));

            // Sources from the file's citations that the bibliography didn't
            // have go beside the document, never over a file already there.
            let staged_sources = staging_c.join(format!("{stem_c}-sources.bib"));
            let mut sources_dst = None;
            let mut processed_c = processed_c.clone();
            if staged_sources.is_file() {
                let mut dst = final_dir.join(format!("{stem_c}-sources.bib"));
                let mut n = 2;
                while dst.exists() {
                    dst = final_dir.join(format!("{stem_c}-sources-{n}.bib"));
                    n += 1;
                }
                if n > 2 {
                    let name = dst.file_name().and_then(|n| n.to_str()).unwrap_or_default();
                    processed_c = processed_c
                        .replace(&format!("\"{stem_c}-sources.bib\""), &format!("\"{name}\""));
                }
                sources_dst = Some(dst);
            }

            // First write anything into the destination the user chose. A
            // failure here is reported rather than swallowed — writing to a
            // folder that turns out not to be writable used to look exactly
            // like a successful import of an empty document.
            if let Err(e) = std::fs::write(&final_path, &processed_c) {
                show_alert(
                    &win_c,
                    "Couldn't bring that file in",
                    &format!(
                        "Couldn't save the converted document to {}:\n{e}",
                        final_dir.display(),
                    ),
                );
                return;
            }

            if let Some(dst) = &sources_dst {
                if let Err(e) = std::fs::copy(&staged_sources, dst) {
                    let t = adw::Toast::new(&format!(
                        "The document was saved, but the sources from its citations weren't — {}.",
                        crate::error::io_reason(&e)
                    ));
                    t.set_timeout(6);
                    toast_overlay_c.say(t);
                }
            }

            let staged_media = staging_c.join(&media_name_c);
            if staged_media.is_dir() {
                let dst_media = final_dir.join(&media_name_c);
                if let Err(e) = copy_dir_recursive(&staged_media, &dst_media) {
                    let t = adw::Toast::new(&format!(
                        "The document was saved, but its images weren't — {}.",
                        crate::error::io_reason(&e)
                    ));
                    t.set_timeout(6);
                    toast_overlay_c.say(t);
                }
            }
            accepted_c2.set(true);
            let _ = std::fs::remove_dir_all(&staging_c);

            if !tracked_changes_c.is_empty() {
                record_tracked_changes_as_suggestions(
                    &final_path,
                    &processed_c,
                    &tracked_changes_c,
                );
            }

            editor_c.open_file(final_path.clone(), &processed_c);
            let found_bib = offer_bib_autodetect(&toast_overlay_c, &cfg_c, &input_dir_c);
            warn_if_citations_without_bib(&toast_overlay_c, &cfg_c, &processed_c, found_bib);

            let mut log = crate::import_log::ImportLog::load();
            log.record(
                input_path_c.clone(),
                fmt_label,
                Some(final_path.clone()),
                true,
                "Imported successfully",
            );

            let name = final_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("document")
                .to_string();
            let imported_toast = adw::Toast::new(&format!("Imported {name}"));
            imported_toast.set_button_label(Some("Undo"));
            imported_toast.set_timeout(6);
            let ep_undo = editor_c.clone();
            let final_path_undo = final_path.clone();
            imported_toast.connect_button_clicked(move |_| {
                ep_undo.close_file_if_open(&final_path_undo);
                let _ = std::fs::remove_file(&final_path_undo);
                let mut log = crate::import_log::ImportLog::load();
                log.record(
                    final_path_undo.clone(),
                    fmt_label,
                    None,
                    false,
                    "Undone by user",
                );
            });
            toast_overlay_c.say(imported_toast);

            dlg_c.close();
        });
    }

    dlg.present();
}

/// Turns each of a DOCX's `<w:ins>`/`<w:del>` runs into a pending
/// `Suggestion` comment anchored to its line in the just-written `.typ` —
/// `KILLER-APP-PLAN.md` Phase 12's "receives a track-changes-marked DOCX
/// back from a journal or co-author" case.
///
/// Both a change's own text and the escaping `doc_import`'s Typst emitter
/// applies to it (`escape_text`) are searched for as a substring of `body`
/// (the exact text just saved to disk), advancing the search position past
/// each match found so repeated identical changes anchor to their own line
/// rather than all collapsing onto the first occurrence. A change whose
/// escaped text can't be found (post-processing altered it in some way this
/// search doesn't account for) is silently skipped rather than mis-anchored
/// — a known, narrow gap, not a silent majority-case failure.
fn record_tracked_changes_as_suggestions(
    typ_path: &std::path::Path,
    body: &str,
    tracked_changes: &[crate::doc_import::TrackedChange],
) {
    let mut thread = crate::comments::CommentThread::load(typ_path);
    let mut search_from = 0usize;
    for tc in tracked_changes {
        let escaped = crate::doc_import::escape_text(&tc.text);
        let Some(rel_pos) = body[search_from..].find(&escaped) else {
            continue;
        };
        let pos = search_from + rel_pos;
        let line = body[..pos].matches('\n').count() as u32 + 1;
        let anchor_snippet = body
            .lines()
            .nth((line - 1) as usize)
            .unwrap_or("")
            .to_string();
        thread.add_suggestion(
            line,
            anchor_snippet,
            tc.kind.clone(),
            tc.text.clone(),
            String::new(),
        );
        search_from = pos + escaped.len();
    }
    thread.save(typ_path);
}

/// Shared entry point for all pandoc-based document import (LaTeX/DOCX/
/// Markdown/ODT/HTML/EPUB). Runs pandoc as a killable child process polled
/// from the main thread (no background thread/channel needed, since `Child`
/// isn't shared across threads), extracts embedded media instead of silently
/// dropping it, and never overwrites an existing `.typ` file.
pub(super) fn import_via_pandoc(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    work_dir: &std::path::Path,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
    fmt: &'static ImportFormat,
) {
    let dialog = gtk4::FileDialog::new();
    dialog.set_title(&format!("Import {}", fmt.label));
    let filter = gtk4::FileFilter::new();
    filter.set_name(Some(fmt.filter_name));
    for p in fmt.patterns {
        filter.add_pattern(p);
    }
    let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
    filters.append(&filter);
    dialog.set_filters(Some(&filters));
    dialog.set_initial_folder(Some(&gtk4::gio::File::for_path(work_dir)));

    let win = window.clone();
    let ep = editor.clone();
    let cfg = cfg.clone();
    let toast_overlay = toast_overlay.clone();
    let work_dir = work_dir.to_path_buf();
    let win_ref = win.clone();
    // Multi-select: a single file keeps the interactive preview flow below;
    // several files route through the same sequential batch queue folder
    // import uses (same-folder-as-source destination, no per-file preview —
    // reviewing N files individually would defeat the point of multi-select).
    dialog.open_multiple(
        Some(&win_ref),
        None::<&gtk4::gio::Cancellable>,
        move |result| {
            let Ok(list) = result else { return };
            let paths: Vec<std::path::PathBuf> = (0..list.n_items())
                .filter_map(|i| list.item(i))
                .filter_map(|obj| obj.downcast::<gtk4::gio::File>().ok())
                .filter_map(|f| f.path())
                .collect();
            match paths.len() {
                0 => {}
                1 => {
                    run_pandoc_import(
                        &win,
                        &ep,
                        &cfg,
                        &toast_overlay,
                        &work_dir,
                        paths.into_iter().next().unwrap(),
                        fmt,
                    );
                }
                n => {
                    let queue: std::collections::VecDeque<std::path::PathBuf> =
                        paths.into_iter().collect();
                    run_batch_import_queue(
                        win.clone(),
                        ep.clone(),
                        cfg.clone(),
                        toast_overlay.clone(),
                        work_dir.clone(),
                        false,
                        queue,
                        fmt,
                        n,
                    );
                }
            }
        },
    );
}

/// Entry point for single-file pandoc import (from the picker, drag-drop,
/// multi-select, or Retry). Warns first if this exact source was already
/// imported successfully before, in case the user picked the wrong file or
/// forgot they'd already converted it; otherwise proceeds immediately.
pub(super) fn run_pandoc_import(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
    work_dir: &std::path::Path,
    input_path: std::path::PathBuf,
    fmt: &'static ImportFormat,
) {
    let log = crate::import_log::ImportLog::load();
    let prior = log
        .records
        .iter()
        .rev()
        .find(|r| r.success && r.source == input_path)
        .cloned();

    let Some(prior) = prior else {
        run_pandoc_import_confirmed(
            window,
            editor,
            cfg,
            toast_overlay,
            work_dir,
            input_path,
            fmt,
        );
        return;
    };

    let dlg = crate::ui::confirm::Alert::new(
        Some(window),
        Some("Already Imported"),
        Some(&format!(
            "You already imported this file on {}. Import it again?",
            prior.date
        )),
    );
    dlg.add_response("cancel", "Cancel");
    dlg.add_response("ok", "Import Anyway");
    dlg.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
    dlg.set_default_response(Some("cancel"));
    dlg.set_close_response("cancel");

    let win = window.clone();
    let ep = editor.clone();
    let cfg = cfg.clone();
    let toast_overlay = toast_overlay.clone();
    let work_dir = work_dir.to_path_buf();
    dlg.connect_response(None, move |_, resp| {
        if resp == "ok" {
            run_pandoc_import_confirmed(
                &win,
                &ep,
                &cfg,
                &toast_overlay,
                &work_dir,
                input_path.clone(),
                fmt,
            );
        }
    });
    dlg.present();
}

/// Converts a document Zerkalo can read itself, then hands the result to the
/// same preview dialog the pandoc path uses — so the two routes are identical
/// from the user's point of view.
///
/// Everything is written into a staging directory first, exactly as the pandoc
/// path does, so nothing appears beside the source until the preview is
/// accepted.
fn run_native_import(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
    work_dir: &std::path::Path,
    input_path: std::path::PathBuf,
    fmt: &'static ImportFormat,
) {
    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output")
        .to_string();
    let media_name = format!("{stem}_media");

    let mut imported = match crate::doc_import::import(&input_path) {
        Some(Ok(doc)) => doc,
        Some(Err(e)) => {
            show_alert(window, "Couldn't bring that file in", &e);
            let mut log = crate::import_log::ImportLog::load();
            log.record(input_path, fmt.label, None, false, &e);
            return;
        }
        None => return,
    };

    let staging = match import_staging_dir() {
        Ok(dir) => dir,
        Err(e) => {
            show_alert(
                window,
                "Couldn't bring that file in",
                &format!(
                    "Your original file is untouched. Zerkalo couldn't make a temporary folder for the conversion because {}.\n\nDetails: {e}",
                    crate::friendly::io_reason(&e)
                ),
            );
            return;
        }
    };

    // Images travel with the document, written into the staging media folder
    // and copied to the destination alongside the .typ.
    if !imported.media.is_empty() {
        let media_dir = staging.join(&media_name);
        if std::fs::create_dir_all(&media_dir).is_ok() {
            for item in &imported.media {
                let _ = std::fs::write(media_dir.join(&item.name), &item.bytes);
            }
        }
    }

    let bib_path = cfg.borrow().bib_path.clone();
    // Citations a reference manager left in a Word file come back as
    // citations, keyed to the person's own bibliography where it has them.
    let library = bib_path
        .as_deref()
        .and_then(|p| crate::word_cites::read_library(&crate::bibliography::bib_target_path(p)));
    let cites = crate::doc_import::zotero::prepare(&mut imported, library.as_ref());
    let sources_name = format!("{stem}-sources.bib");

    let body = crate::doc_import::to_typst(&imported);
    let processed =
        assemble_native_import(body, cites.as_ref(), bib_path.as_deref(), &sources_name);
    if let Some(c) = cites.as_ref().filter(|c| !c.resolved.added.is_empty()) {
        let _ = std::fs::write(staging.join(&sources_name), &c.resolved.bib);
    }
    // Image paths are already relative to the document, so nothing to rewrite.
    let mut notes = imported.notes.clone();
    if let Some(c) = &cites {
        notes.extend(c.notes(&sources_name));
    }
    let notes = notes.join("\n");
    let tracked_changes = imported.tracked_changes;

    show_import_preview_dialog(
        window,
        editor,
        cfg,
        toast_overlay,
        input_path,
        fmt.label,
        processed,
        tracked_changes,
        staging,
        media_name,
        work_dir.to_path_buf(),
        notes,
    );
}

/// The finished document for an in-process import: the pandoc route's
/// post-processing, plus the bibliography a Word file's citations need, in the
/// style the file used, reading the person's own bibliography and, where it
/// didn't have every source, `sources_name` beside the document.
fn assemble_native_import(
    mut body: String,
    cites: Option<&crate::doc_import::zotero::Prepared>,
    bib_path: Option<&std::path::Path>,
    sources_name: &str,
) -> String {
    if let Some(c) = cites {
        if c.style.is_some() || !c.resolved.added.is_empty() {
            body.push_str(&format!(
                "\n#bibliography(\"{sources_name}\", style: \"{}\")\n",
                c.style.as_deref().unwrap_or("chicago-author-date")
            ));
        }
    }
    // Reuses the pandoc path's post-processing so both routes produce a
    // document with the same template markers and bibliography handling.
    let mut processed = post_process_latex_import(&body, bib_path);
    if cites.is_some_and(|c| !c.resolved.added.is_empty()) {
        if let Some(bp) = bib_path {
            // Their own bibliography and the sources it didn't have, together.
            let target = crate::bibliography::bib_target_path(bp)
                .display()
                .to_string();
            processed = processed.replacen(
                &format!("#bibliography(\"{target}\""),
                &format!("#bibliography((\"{target}\", \"{sources_name}\")"),
                1,
            );
        }
    }
    processed
}

/// Spawns pandoc for a single input file and wires up progress/cancel/result
/// handling. Split out from `import_via_pandoc` so batch/folder import (which
/// already has its file list, no picker dialog needed) can call it directly.
fn run_pandoc_import_confirmed(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
    work_dir: &std::path::Path,
    input_path: std::path::PathBuf,
    fmt: &'static ImportFormat,
) {
    // .docx, .odt and .md are read in-process — no pandoc, so these work with
    // nothing installed outside Zerkalo. Everything else still hands off.
    if crate::doc_import::handles(&input_path) {
        run_native_import(
            window,
            editor,
            cfg,
            toast_overlay,
            work_dir,
            input_path,
            fmt,
        );
        return;
    }

    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output")
        .to_string();
    // Conversion happens in a staging directory, so a source folder that is
    // read-only, on a shared drive, or simply not somewhere the user wants
    // Zerkalo writing is never touched — and an import that is cancelled,
    // discarded, or interrupted leaves nothing behind next to the original.
    // Nothing lands beside the source until the preview is accepted.
    let staging = match import_staging_dir() {
        Ok(dir) => dir,
        Err(e) => {
            show_alert(
                window,
                "Couldn't bring that file in",
                &format!(
                    "Your original file is untouched. Zerkalo couldn't make a temporary folder for the conversion because {}.\n\nDetails: {e}",
                    crate::friendly::io_reason(&e)
                ),
            );
            return;
        }
    };
    let out_name = format!("{stem}.typ");
    let media_name = format!("{stem}_media");
    let staged_out = staging.join(&out_name);
    let staged_media = staging.join(&media_name);
    let input_dir = input_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let input_name = input_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("input")
        .to_string();

    if let Some(problem) = pandoc_unavailable_reason() {
        show_alert(window, "Couldn't bring that file in", &problem);
        let mut log = crate::import_log::ImportLog::load();
        log.record(input_path, fmt.label, None, false, "pandoc not available");
        let _ = std::fs::remove_dir_all(&staging);
        return;
    }

    let mut cmd = build_pandoc_command(
        &input_dir,
        &input_name,
        fmt.pandoc_from,
        &staged_out,
        &staged_media,
    );
    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            show_alert(
                window,
                "Couldn't bring that file in",
                &format!(
                    "Couldn't start the conversion: {e}\n\n{}",
                    pandoc_install_hint(),
                ),
            );
            let mut log = crate::import_log::ImportLog::load();
            log.record(input_path, fmt.label, None, false, "pandoc not found");
            let _ = std::fs::remove_dir_all(&staging);
            return;
        }
    };
    let child = Rc::new(RefCell::new(Some(child)));
    // Drained on background threads rather than after exit: both pipes are
    // captured, and a conversion that emits more warnings than the pipe buffer
    // holds (a messy .docx easily does) would otherwise block writing to a pipe
    // nobody is reading, never exit, and hang the import indefinitely.
    let stderr_buf = drain_pipe(child.borrow_mut().as_mut().and_then(|c| c.stderr.take()));
    let stdout_buf = drain_pipe(child.borrow_mut().as_mut().and_then(|c| c.stdout.take()));

    let toast = adw::Toast::new(&format!("Importing {}…", fmt.label));
    toast.set_priority(adw::ToastPriority::High);
    toast.set_timeout(0);
    toast.set_button_label(Some("Cancel"));
    {
        // Killing the local `flatpak-spawn` client process does not always
        // guarantee the host-side pandoc process it launched also terminates
        // immediately — best-effort, but this is the only cancellation lever
        // available without a portal-level process-tracking API.
        let child_for_cancel = child.clone();
        let toast_for_cancel = toast.clone();
        let toast_overlay_for_cancel = toast_overlay.clone();
        let input_path_for_cancel = input_path.clone();
        let staging_for_cancel = staging.clone();
        toast.connect_button_clicked(move |_| {
            if let Some(mut c) = child_for_cancel.borrow_mut().take() {
                let _ = c.kill();
            }
            toast_for_cancel.dismiss();
            let cancelled = adw::Toast::new("Import cancelled");
            cancelled.set_timeout(3);
            toast_overlay_for_cancel.say(cancelled);
            // Whatever pandoc had written so far goes with it; a cancelled
            // import used to leave a half-converted .typ beside the source.
            let _ = std::fs::remove_dir_all(&staging_for_cancel);
            let mut log = crate::import_log::ImportLog::load();
            log.record(
                input_path_for_cancel.clone(),
                fmt.label,
                None,
                false,
                "Cancelled by user",
            );
        });
    }
    toast_overlay.say(toast.clone());

    let started = std::time::Instant::now();
    let child_poll = child.clone();
    let win = window.clone();
    let ep = editor.clone();
    let cfg = cfg.clone();
    let toast_overlay = toast_overlay.clone();
    let work_dir = work_dir.to_path_buf();
    let staged_out_poll = staged_out.clone();
    let staged_media_poll = staged_media.clone();
    let staging_poll = staging.clone();
    glib::timeout_add_local(Duration::from_millis(150), move || {
        let mut guard = child_poll.borrow_mut();
        let Some(c) = guard.as_mut() else {
            // Already taken (and killed) by the Cancel button above.
            return glib::ControlFlow::Break;
        };
        match c.try_wait() {
            Ok(Some(status)) => {
                drop(guard);
                toast.dismiss();
                let stderr_text = take_drained(&stderr_buf);
                let _ = take_drained(&stdout_buf);

                if status.success() {
                    if let Ok(raw) = std::fs::read_to_string(&staged_out_poll) {
                        let bib_path = cfg.borrow().bib_path.clone();
                        // The media paths pandoc wrote point into the staging
                        // directory; make them relative before the text is ever
                        // shown, so the preview matches what gets saved.
                        let relocated = rewrite_media_paths(&raw, &staged_media_poll, &media_name);
                        let processed = post_process_latex_import(&relocated, bib_path.as_deref());
                        show_import_preview_dialog(
                            &win,
                            &ep,
                            &cfg,
                            &toast_overlay,
                            input_path.clone(),
                            fmt.label,
                            processed,
                            Vec::new(),
                            staging_poll.clone(),
                            media_name.clone(),
                            work_dir.clone(),
                            stderr_text.clone(),
                        );
                    } else {
                        show_alert(
                            &win,
                            "Couldn't bring that file in",
                            "Your original file is untouched. The conversion finished, but Zerkalo couldn't read what it made. Trying again sometimes helps.",
                        );
                        let mut log = crate::import_log::ImportLog::load();
                        log.record(
                            input_path.clone(),
                            fmt.label,
                            None,
                            false,
                            "Output file unreadable",
                        );
                        let _ = std::fs::remove_dir_all(&staging_poll);
                    }
                } else {
                    let description = describe_pandoc_failure(&stderr_text);
                    show_alert(&win, "Couldn't bring that file in", &description);
                    let mut log = crate::import_log::ImportLog::load();
                    log.record(input_path.clone(), fmt.label, None, false, &description);
                    let _ = std::fs::remove_dir_all(&staging_poll);
                }
                glib::ControlFlow::Break
            }
            Ok(None) => {
                let secs = started.elapsed().as_secs();
                if secs > 0 {
                    toast.set_title(&format!("Importing {}… ({secs}s)", fmt.label));
                }
                glib::ControlFlow::Continue
            }
            Err(_) => {
                drop(guard);
                toast.dismiss();
                show_alert(
                    &win,
                    "Couldn't bring that file in",
                    "Your original file is untouched. Zerkalo lost track of the conversion partway through. Please try again.",
                );
                let _ = std::fs::remove_dir_all(&staging_poll);
                glib::ControlFlow::Break
            }
        }
    });
}

/// Small picker for batch import: choose a format, a folder, and a destination,
/// then convert every matching file in that folder one at a time (not in
/// parallel — avoids launching many concurrent pandoc processes). Unlike the
/// single-file flow, batch import skips the per-file preview dialog; the
/// dialog says so up front.
/// "Paste as document": reads plain text off the clipboard (not rich HTML —
/// that would need mime-type negotiation via `read_value_async`, out of scope
/// here) and runs it through the same markdown pandoc path as a file import,
/// via stdin instead of a saved file.
pub(super) fn paste_as_document(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    work_dir: &std::path::Path,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
) {
    let clipboard = window.clipboard();
    let win = window.clone();
    let editor = editor.clone();
    let work_dir = work_dir.to_path_buf();
    let cfg = cfg.clone();
    let toast_overlay = toast_overlay.clone();
    clipboard.read_text_async(None::<&gtk4::gio::Cancellable>, move |result| {
        let Ok(Some(text)) = result else {
            show_alert(
                &win,
                "Nothing to Paste",
                "The clipboard doesn't contain any text.",
            );
            return;
        };
        prompt_paste_filename(
            &win,
            &editor,
            &work_dir,
            &cfg,
            &toast_overlay,
            text.to_string(),
        );
    });
}

fn prompt_paste_filename(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    work_dir: &std::path::Path,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
    text: String,
) {
    let has_open_doc = editor.get_active_path().is_some();

    let dlg = crate::ui::confirm::Alert::new(Some(window), Some("Paste as document"), None);
    dlg.add_response("cancel", "Cancel");
    dlg.add_response("ok", "Import");
    dlg.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
    dlg.set_default_response(Some("ok"));
    dlg.set_close_response("cancel");

    let container = GtkBox::new(Orientation::Vertical, 10);

    let dest_row = adw::ComboRow::new();
    let entry = Entry::new();
    entry.set_placeholder_text(Some("Untitled"));

    if has_open_doc {
        dest_row.set_title("Destination");
        dest_row.set_model(Some(&gtk4::StringList::new(&[
            "Insert into the current document",
            "Create a new document",
        ])));
        dest_row.set_selected(0);
        container.append(&dest_row);
        entry.set_visible(false);
        {
            let entry_c = entry.clone();
            dest_row.connect_selected_notify(move |row| {
                entry_c.set_visible(row.selected() == 1);
            });
        }
    } else {
        let lbl = Label::new(Some("Name the new document:"));
        lbl.set_halign(Align::Start);
        container.append(&lbl);
    }
    container.append(&entry);
    dlg.set_extra_child(Some(&container));

    let win = window.clone();
    let editor = editor.clone();
    let work_dir_c = work_dir.to_path_buf();
    let cfg = cfg.clone();
    let toast_overlay = toast_overlay.clone();
    let entry_c = entry.clone();
    dlg.connect_response(None, move |_, resp| {
        if resp != "ok" {
            return;
        }
        let insert_at_cursor = has_open_doc && dest_row.selected() == 0;
        let name = entry_c.text().to_string();
        let stem = if name.trim().is_empty() {
            "Untitled".to_string()
        } else {
            name.trim().to_string()
        };
        run_paste_import(
            &win,
            &editor,
            &cfg,
            &toast_overlay,
            &work_dir_c,
            text.clone(),
            &stem,
            insert_at_cursor,
        );
    });
    dlg.present();
}

/// Like `run_pandoc_import`, but for content that isn't a file on disk yet.
/// Pasted text is read as Markdown, which Zerkalo converts in-process — so
/// this needs no pandoc and no subprocess, and can't deadlock on its pipes the
/// way feeding a large paste to pandoc's stdin could.
#[allow(clippy::too_many_arguments)]
fn run_paste_import(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
    work_dir: &std::path::Path,
    text: String,
    stem: &str,
    insert_at_cursor: bool,
) {
    let imported = crate::doc_import::markdown::read(&text);
    let body = crate::doc_import::to_typst(&imported);
    let source_label = std::path::PathBuf::from(format!("Pasted text ({stem})"));
    let mut log = crate::import_log::ImportLog::load();

    // There is no preview step for a paste, so anything the conversion
    // couldn't carry across is said here instead of being dropped in silence.
    for note in &imported.notes {
        let toast = adw::Toast::new(note);
        toast.set_timeout(8);
        toast_overlay.say(toast);
    }

    if insert_at_cursor {
        // Body only — no Zerkalo preamble, since this is going into a document
        // that (if templated) already has one.
        editor.insert_at_cursor(&body);
        log.record(
            source_label,
            "Paste as document",
            None,
            true,
            "Inserted at cursor",
        );
        return;
    }

    let out_path = unique_typ_path(work_dir.join(format!("{stem}.typ")));
    let bib_path = cfg.borrow().bib_path.clone();
    let processed = post_process_latex_import(&body, bib_path.as_deref());
    if let Err(e) = std::fs::write(&out_path, &processed) {
        let description = format!("Couldn't write the new document:\n{e}");
        show_alert(window, "Couldn't bring that file in", &description);
        log.record(source_label, "Paste as document", None, false, &description);
        return;
    }
    editor.open_file(out_path.clone(), &processed);
    log.record(
        source_label,
        "Paste as document",
        Some(out_path),
        true,
        "Imported successfully",
    );
}

pub(super) fn import_folder_via_pandoc(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    work_dir: &std::path::Path,
    cfg: &Rc<RefCell<Config>>,
    toast_overlay: &adw::ToastOverlay,
) {
    let dlg = adw::Window::new();
    dlg.set_title(Some("Import folder"));
    dlg.set_default_width(340);
    dlg.set_modal(true);
    dlg.set_transient_for(Some(window));

    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    let title_lbl = gtk4::Label::new(Some("Import folder"));
    title_lbl.add_css_class("heading");
    header.set_title_widget(Some(&title_lbl));

    let group = adw::PreferencesGroup::new();
    group.set_margin_start(12);
    group.set_margin_end(12);
    group.set_margin_top(8);
    group.set_description(Some("Every matching file is converted one at a time; each is opened without an individual preview step."));

    let format_row = adw::ComboRow::new();
    format_row.set_title("Format");
    let labels: Vec<&str> = IMPORT_FORMATS.iter().map(|f| f.label).collect();
    format_row.set_model(Some(&gtk4::StringList::new(&labels)));
    group.add(&format_row);

    let folder_row = adw::ActionRow::new();
    folder_row.set_title("Folder");
    folder_row.set_subtitle("Not selected");
    folder_row.set_activatable(true);
    folder_row.add_suffix(&gtk4::Image::from_icon_name("folder-open-symbolic"));
    group.add(&folder_row);

    let dest_row = adw::ComboRow::new();
    dest_row.set_title("Save to");
    dest_row.set_model(Some(&gtk4::StringList::new(&[
        "This project",
        "Same folder as each source file",
    ])));
    group.add(&dest_row);

    let recursive_row = adw::SwitchRow::new();
    recursive_row.set_title("Include subfolders");
    recursive_row.set_active(false);
    group.add(&recursive_row);

    let selected_folder: Rc<RefCell<Option<std::path::PathBuf>>> = Rc::new(RefCell::new(None));
    {
        let win_c = window.clone();
        let folder_row_c = folder_row.clone();
        let selected_folder_c = selected_folder.clone();
        folder_row.connect_activated(move |_| {
            let fd = gtk4::FileDialog::new();
            let folder_row2 = folder_row_c.clone();
            let selected_folder2 = selected_folder_c.clone();
            fd.select_folder(
                Some(&win_c),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            folder_row2.set_subtitle(&path.display().to_string());
                            *selected_folder2.borrow_mut() = Some(path);
                        }
                    }
                },
            );
        });
    }

    let import_btn = Button::with_label("Import folder");
    import_btn.add_css_class("suggested-action");
    import_btn.set_margin_start(12);
    import_btn.set_margin_end(12);
    import_btn.set_margin_top(12);
    import_btn.set_margin_bottom(12);
    import_btn.set_halign(Align::End);

    let vbox = GtkBox::new(Orientation::Vertical, 0);
    vbox.append(&header);
    vbox.append(&group);
    vbox.append(&import_btn);
    dlg.set_content(Some(&vbox));

    {
        let dlg_c = dlg.clone();
        let win_c = window.clone();
        let ep_c = editor.clone();
        let cfg_c = cfg.clone();
        let toast_overlay_c = toast_overlay.clone();
        let work_dir_c = work_dir.to_path_buf();
        let format_row_c = format_row.clone();
        let dest_row_c = dest_row.clone();
        let recursive_row_c = recursive_row.clone();
        let selected_folder_c = selected_folder.clone();
        import_btn.connect_clicked(move |_| {
            let Some(folder) = selected_folder_c.borrow().clone() else {
                return;
            };
            let idx = format_row_c.selected() as usize;
            let Some(fmt) = IMPORT_FORMATS.get(idx) else {
                return;
            };
            let dest_this_project = dest_row_c.selected() == 0;
            dlg_c.close();

            let mut files: Vec<std::path::PathBuf> = Vec::new();
            if recursive_row_c.is_active() {
                scan_files_recursive(&folder, fmt.extensions, &mut files);
            } else {
                files.extend(
                    std::fs::read_dir(&folder)
                        .into_iter()
                        .flatten()
                        .filter_map(|e| e.ok())
                        .map(|e| e.path())
                        .filter(|p| {
                            p.is_file()
                                && p.extension()
                                    .and_then(|e| e.to_str())
                                    .map(|ext| {
                                        fmt.extensions
                                            .iter()
                                            .any(|want| want.eq_ignore_ascii_case(ext))
                                    })
                                    .unwrap_or(false)
                        }),
                );
            }
            files.sort();

            if files.is_empty() {
                show_alert(
                    &win_c,
                    "Nothing to Import",
                    &format!("No {} files were found in that folder.", fmt.label),
                );
                return;
            }

            let total = files.len();
            let queue: std::collections::VecDeque<std::path::PathBuf> = files.into_iter().collect();
            run_batch_import_queue(
                win_c.clone(),
                ep_c.clone(),
                cfg_c.clone(),
                toast_overlay_c.clone(),
                work_dir_c.clone(),
                dest_this_project,
                queue,
                fmt,
                total,
            );
        });
    }

    dlg.present();
}

/// Processes one file from the batch queue, then recurses for the next once
/// pandoc exits — sequential by design, to avoid many concurrent pandoc
/// processes and many simultaneous "Importing…" toasts.
/// Entry point for batch import: starts up to `cfg.batch_import_concurrency`
/// workers pulling from a shared queue, each recursing into the next file on
/// its own completion — bounded parallelism rather than strictly one-at-a-time,
/// with one shared progress toast updated as files finish.
#[allow(clippy::too_many_arguments)]
fn run_batch_import_queue(
    window: adw::ApplicationWindow,
    editor: EditorPane,
    cfg: Rc<RefCell<Config>>,
    toast_overlay: adw::ToastOverlay,
    work_dir: std::path::PathBuf,
    dest_this_project: bool,
    queue: std::collections::VecDeque<std::path::PathBuf>,
    fmt: &'static ImportFormat,
    total: usize,
) {
    let queue = Rc::new(RefCell::new(queue));
    let done = Rc::new(std::cell::Cell::new(0usize));
    let failed = Rc::new(std::cell::Cell::new(0usize));
    let active = Rc::new(std::cell::Cell::new(0usize));
    let written: Rc<RefCell<Vec<std::path::PathBuf>>> = Rc::new(RefCell::new(Vec::new()));

    let progress = adw::Toast::new(&format!("Importing… (0 of {total} done)"));
    progress.set_priority(adw::ToastPriority::High);
    progress.set_timeout(0);
    toast_overlay.say(progress.clone());
    let progress = Rc::new(progress);

    let concurrency = cfg.borrow().batch_import_concurrency.max(1) as usize;
    let n_workers = concurrency.min(total.max(1));
    for _ in 0..n_workers {
        run_next_batch_worker(
            window.clone(),
            editor.clone(),
            cfg.clone(),
            toast_overlay.clone(),
            work_dir.clone(),
            dest_this_project,
            queue.clone(),
            fmt,
            done.clone(),
            failed.clone(),
            active.clone(),
            total,
            progress.clone(),
            written.clone(),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn run_next_batch_worker(
    window: adw::ApplicationWindow,
    editor: EditorPane,
    cfg: Rc<RefCell<Config>>,
    toast_overlay: adw::ToastOverlay,
    work_dir: std::path::PathBuf,
    dest_this_project: bool,
    queue: Rc<RefCell<std::collections::VecDeque<std::path::PathBuf>>>,
    fmt: &'static ImportFormat,
    done: Rc<std::cell::Cell<usize>>,
    failed: Rc<std::cell::Cell<usize>>,
    active: Rc<std::cell::Cell<usize>>,
    total: usize,
    progress: Rc<adw::Toast>,
    written: Rc<RefCell<Vec<std::path::PathBuf>>>,
) {
    let Some(input_path) = queue.borrow_mut().pop_front() else {
        // No more work for this worker slot. Once every worker has reached
        // this point (none still active), the batch is finished.
        if active.get() == 0 {
            progress.dismiss();
            let has_failures = failed.get() > 0;
            let has_successes = done.get() > 0;
            let summary = if has_failures {
                format!(
                    "Imported {} of {} files ({} failed)",
                    done.get(),
                    total,
                    failed.get()
                )
            } else {
                format!("Imported {} of {} files", done.get(), total)
            };
            let toast = adw::Toast::new(&summary);
            toast.set_timeout(5);
            if has_successes {
                // Only one action button fits on a toast — undoing the batch is
                // the more time-sensitive action when there's something to undo.
                toast.set_button_label(Some("Undo All"));
                let editor_c = editor.clone();
                let written_c = written.clone();
                let fmt_label = fmt.label;
                toast.connect_button_clicked(move |_| {
                    let mut log = crate::import_log::ImportLog::load();
                    for path in written_c.borrow().iter() {
                        editor_c.close_file_if_open(path);
                        let _ = std::fs::remove_file(path);
                        log.record(
                            path.clone(),
                            fmt_label,
                            None,
                            false,
                            "Undone by user (batch)",
                        );
                    }
                });
            } else if has_failures {
                toast.set_button_label(Some("View Failures"));
                let win_c = window.clone();
                let ep_c = editor.clone();
                let work_dir_c = work_dir.clone();
                let cfg_c = cfg.clone();
                let toast_overlay_c = toast_overlay.clone();
                toast.connect_button_clicked(move |_| {
                    show_import_history_dialog_filtered(
                        &win_c,
                        &ep_c,
                        &work_dir_c,
                        &cfg_c,
                        &toast_overlay_c,
                        true,
                    );
                });
            }
            toast_overlay.say(toast);
        }
        return;
    };
    active.set(active.get() + 1);

    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output")
        .to_string();
    let out_name = format!("{stem}.typ");
    let media_name = format!("{stem}_media");
    // Same staging rule as single-file import: nothing is written next to the
    // source, so a read-only or unwanted source folder isn't a failure and an
    // interrupted batch leaves no half-converted files across the tree.
    let staging = match import_staging_dir() {
        Ok(dir) => dir,
        Err(_) => {
            let mut log = crate::import_log::ImportLog::load();
            log.record(
                input_path,
                fmt.label,
                None,
                false,
                "Couldn't create a working folder",
            );
            failed.set(failed.get() + 1);
            active.set(active.get() - 1);
            run_next_batch_worker(
                window,
                editor,
                cfg,
                toast_overlay,
                work_dir,
                dest_this_project,
                queue,
                fmt,
                done,
                failed,
                active,
                total,
                progress,
                written,
            );
            return;
        }
    };
    let staged_out = staging.join(&out_name);
    let staged_media = staging.join(&media_name);
    let input_dir = input_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let input_name = input_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("input")
        .to_string();

    let mut cmd = build_pandoc_command(
        &input_dir,
        &input_name,
        fmt.pandoc_from,
        &staged_out,
        &staged_media,
    );
    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(_) => {
            let mut log = crate::import_log::ImportLog::load();
            log.record(input_path, fmt.label, None, false, "pandoc not found");
            failed.set(failed.get() + 1);
            active.set(active.get() - 1);
            let _ = std::fs::remove_dir_all(&staging);
            show_alert(
                &window,
                "Couldn't bring that file in",
                &pandoc_install_hint(),
            );
            run_next_batch_worker(
                window,
                editor,
                cfg,
                toast_overlay,
                work_dir,
                dest_this_project,
                queue,
                fmt,
                done,
                failed,
                active,
                total,
                progress,
                written,
            );
            return;
        }
    };
    let child = Rc::new(RefCell::new(Some(child)));
    let stderr_buf = drain_pipe(child.borrow_mut().as_mut().and_then(|c| c.stderr.take()));
    let stdout_buf = drain_pipe(child.borrow_mut().as_mut().and_then(|c| c.stdout.take()));

    glib::timeout_add_local(Duration::from_millis(150), move || {
        let mut guard = child.borrow_mut();
        let Some(c) = guard.as_mut() else {
            return glib::ControlFlow::Break;
        };
        match c.try_wait() {
            Ok(Some(status)) => {
                drop(guard);
                let stderr_text = take_drained(&stderr_buf);
                let _ = take_drained(&stdout_buf);

                if status.success() {
                    if let Ok(raw) = std::fs::read_to_string(&staged_out) {
                        let bib_path = cfg.borrow().bib_path.clone();
                        let relocated = rewrite_media_paths(&raw, &staged_media, &media_name);
                        let processed = post_process_latex_import(&relocated, bib_path.as_deref());
                        let final_dir = if dest_this_project {
                            work_dir.clone()
                        } else {
                            input_dir.clone()
                        };
                        let final_path = unique_typ_path(final_dir.join(&out_name));
                        let written_ok = std::fs::write(&final_path, &processed).is_ok();
                        if staged_media.is_dir() {
                            let _ = copy_dir_recursive(&staged_media, &final_dir.join(&media_name));
                        }
                        let _ = std::fs::remove_dir_all(&staging);
                        let mut log = crate::import_log::ImportLog::load();
                        if written_ok {
                            log.record(
                                input_path.clone(),
                                fmt.label,
                                Some(final_path.clone()),
                                true,
                                "Imported successfully (batch)",
                            );
                            written.borrow_mut().push(final_path);
                            done.set(done.get() + 1);
                        } else {
                            // A destination that can't be written to is a real
                            // failure, not a silent no-op that still counts as
                            // an import.
                            log.record(
                                input_path.clone(),
                                fmt.label,
                                None,
                                false,
                                "Couldn't write to the destination folder",
                            );
                            failed.set(failed.get() + 1);
                        }
                    } else {
                        let mut log = crate::import_log::ImportLog::load();
                        log.record(
                            input_path.clone(),
                            fmt.label,
                            None,
                            false,
                            "Output file unreadable",
                        );
                        failed.set(failed.get() + 1);
                    }
                } else {
                    let description = describe_pandoc_failure(&stderr_text);
                    let mut log = crate::import_log::ImportLog::load();
                    log.record(input_path.clone(), fmt.label, None, false, &description);
                    failed.set(failed.get() + 1);
                }

                progress.set_title(&format!(
                    "Importing… ({} of {} done)",
                    done.get() + failed.get(),
                    total
                ));
                active.set(active.get() - 1);
                run_next_batch_worker(
                    window.clone(),
                    editor.clone(),
                    cfg.clone(),
                    toast_overlay.clone(),
                    work_dir.clone(),
                    dest_this_project,
                    queue.clone(),
                    fmt,
                    done.clone(),
                    failed.clone(),
                    active.clone(),
                    total,
                    progress.clone(),
                    written.clone(),
                );
                glib::ControlFlow::Break
            }
            Ok(None) => glib::ControlFlow::Continue,
            Err(_) => glib::ControlFlow::Break,
        }
    });
}

/// Post-process a pandoc-converted Typst file:
///
/// 1. Insert `#pagebreak()` between the title block and the body
///    (just before the first top-level `= Heading`).
/// 2. Insert `#pagebreak()` before the `#bibliography(...)` call.
/// 3. Fix the bibliography path to the configured `.bib` file if supplied;
///    add a commented-out bibliography stub if none exists.
fn post_process_latex_import(content: &str, bib_path: Option<&std::path::Path>) -> String {
    // ── Phase 1: single-pass classifier ───────────────────────────────────────
    //
    // Every line in the pandoc-converted content falls into one of three buckets:
    //
    //  DISCARDED  — formatting rules that Zerkalo's template block controls:
    //               #set page(...)  #set text(...)  #set par(...)
    //               #show heading*  #set heading(...)
    //
    //  MACROS     — definitions the body may depend on; placed after the template:
    //               #import "..."   #let name = ...
    //
    //  BODY       — all actual document content (headings, paragraphs, citations,
    //               #page(...) content blocks, #figure, #footnote, etc.)
    //
    // This approach handles content scattered throughout the file, not just at the
    // top, which is what pandoc produces for complex LaTeX sources.

    enum Scan {
        Body,
        SkipSet(i32),
        SkipShow(i32),
        CollectLet(i32),
    }

    let lines: Vec<&str> = content.lines().collect();
    let mut macro_defs: Vec<String> = Vec::new();
    let mut body: Vec<String> = Vec::new();
    let mut scan = Scan::Body;
    let mut let_buf = String::new();

    // Combined depth counting for all delimiter types
    let paren_depth = |s: &str| -> i32 {
        s.chars().fold(0i32, |d, c| match c {
            '(' => d + 1,
            ')' => d - 1,
            _ => d,
        })
    };
    // For #show heading blocks, which use block(...)[\n...\n] syntax, we must
    // track ALL delimiters together: the `(` opens before the `[` does.
    let total_depth = |s: &str| -> i32 {
        s.chars().fold(0i32, |d, c| match c {
            '(' | '[' | '{' => d + 1,
            ')' | ']' | '}' => d - 1,
            _ => d,
        })
    };
    for &line in &lines {
        let t = line.trim();
        scan = match scan {
            // ── Continuation: discarding a multi-line #set block ────────────────
            Scan::SkipSet(d) => {
                let d = d + paren_depth(t);
                if d > 0 {
                    Scan::SkipSet(d)
                } else {
                    Scan::Body
                }
            }

            // ── Continuation: discarding a multi-line #show heading block ────────
            // Uses total_depth (all delimiters) because show rules use block(...)[\n...\n]
            // where the `(` opens before the `[` does.
            Scan::SkipShow(d) => {
                let d = d + total_depth(t);
                if d > 0 {
                    Scan::SkipShow(d)
                } else {
                    Scan::Body
                }
            }

            // ── Continuation: collecting a multi-line #let definition ────────────
            Scan::CollectLet(d) => {
                let_buf.push('\n');
                let_buf.push_str(line);
                let d = d + total_depth(t);
                if d <= 0 {
                    macro_defs.push(std::mem::take(&mut let_buf));
                    Scan::Body
                } else {
                    Scan::CollectLet(d)
                }
            }

            // ── Normal body scan ─────────────────────────────────────────────────
            Scan::Body => {
                if t.starts_with("#set ") {
                    // Strip all #set rules pandoc generates (page, text, par, heading,
                    // list, table, math.equation, etc.); track depth for multi-line blocks.
                    let d = paren_depth(t);
                    if d > 0 {
                        Scan::SkipSet(d)
                    } else {
                        Scan::Body
                    }
                } else if t.starts_with("#show") {
                    // Strip all #show rules (#show heading:, #show:, #show terms:, etc.).
                    // Uses total_depth because show rules mix (), [], {} delimiters.
                    let d = total_depth(t);
                    if d > 0 {
                        Scan::SkipShow(d)
                    } else {
                        Scan::Body
                    }
                } else if t.starts_with("#import ") {
                    macro_defs.push(line.to_string());
                    Scan::Body
                } else if t.starts_with("#let ") {
                    // Use total_depth: pandoc's #let conf(...) = {...} uses () for
                    // function params before {} for the body.
                    let d = total_depth(t);
                    let_buf = line.to_string();
                    if d > 0 {
                        Scan::CollectLet(d)
                    } else {
                        macro_defs.push(std::mem::take(&mut let_buf));
                        Scan::Body
                    }
                } else {
                    body.push(line.to_string());
                    Scan::Body
                }
            }
        };
    }

    // ── Phase 2: process body — insert pagebreaks, fix bibliography ───────────

    // Trim leading blank lines from the body
    let skip = body
        .iter()
        .position(|l| !l.trim().is_empty())
        .unwrap_or(body.len());
    let body = body[skip..].to_vec();

    let first_heading = body.iter().position(|l| {
        let t = l.trim();
        t.starts_with("= ") && !t.starts_with("==")
    });

    let bib_idx = body
        .iter()
        .position(|l| l.trim().starts_with("#bibliography"));

    let bib_style = bib_idx
        .and_then(|bi| {
            let s = body[bi].trim();
            let start = s.find("style:")? + 6;
            let after = s[start..].trim_start().trim_start_matches('"');
            let end = after.find('"')?;
            Some(after[..end].to_string())
        })
        .unwrap_or_else(|| "chicago-author-date".to_string());

    let bib_call = match bib_path {
        Some(bp) => {
            let target = crate::bibliography::bib_target_path(bp);
            format!(
                "#bibliography(\"{}\", style: \"{}\")",
                target.display(),
                bib_style
            )
        }
        None if bib_idx.is_some() => body[bib_idx.unwrap()].trim().to_string(),
        None => format!("// #bibliography(\"refs.bib\", style: \"{}\")", bib_style),
    };

    let trim_trailing = |v: &mut Vec<String>| {
        while v
            .last()
            .map(|l: &String| l.trim().is_empty())
            .unwrap_or(false)
        {
            v.pop();
        }
    };

    let mut processed: Vec<String> = Vec::with_capacity(body.len() + 8);
    let mut pb_done = false;

    for (i, line) in body.iter().enumerate() {
        // Pagebreak before first top-level heading (separates title block from body)
        if Some(i) == first_heading && !pb_done && i > 0 {
            trim_trailing(&mut processed);
            processed.push(String::new());
            processed.push("#pagebreak()".to_string());
            processed.push(String::new());
            pb_done = true;
        }

        // Replace bibliography line with a clean, properly-placed version
        if Some(i) == bib_idx {
            trim_trailing(&mut processed);
            processed.push(String::new());
            processed.push("#pagebreak()".to_string());
            processed.push(String::new());
            processed.push(bib_call.clone());
            continue;
        }

        processed.push(line.clone());
    }

    if bib_idx.is_none() {
        processed.push(String::new());
        processed.push(
            "// ── Bibliography ────────────────────────────────────────────────────".to_string(),
        );
        processed.push(bib_call);
    }

    // ── Phase 3: assemble a well-formed Zerkalo document ─────────────────────

    let preamble = super::super::template_dialog::default_import_preamble();
    let mut out = preamble;
    out.push('\n');

    if !macro_defs.is_empty() {
        out.push_str(
            "// ── Imported macros ─────────────────────────────────────────────────────\n",
        );
        for def in &macro_defs {
            out.push_str(def);
            out.push('\n');
        }
        out.push('\n');
    }

    out.push_str("// ── Document body ───────────────────────────────────────────────────────\n\n");
    out.push_str(&processed.join("\n"));
    if !out.ends_with('\n') {
        out.push('\n');
    }

    out
}

/// A line extracted from a PDF is treated as a probable section heading (and
/// promoted to `== Heading`) when it's short, starts with a capital or a digit, doesn't
/// end in sentence punctuation, follows a blank line, and is followed by a blank line
/// or a new sentence — the closest signal `pdftotext`'s plain-text output gives us to
/// the source PDF's actual heading styling, which is lost entirely once text is
/// extracted. Requiring the capital keeps fragments of a widely-spaced line ("or",
/// a URL) from being promoted.
fn is_probable_pdf_heading(line: &str, prev_blank: bool, next: Option<&str>) -> bool {
    let t = line.trim();
    if t.is_empty() || !prev_blank || t.chars().count() > 60 || bullet_text(t).is_some() {
        return false;
    }
    if matches!(t.chars().last(), Some('.' | ',' | ';' | ':')) {
        return false;
    }
    if !t
        .chars()
        .next()
        .is_some_and(|c| c.is_uppercase() || c.is_ascii_digit())
    {
        return false;
    }
    match next.map(str::trim) {
        None | Some("") => true,
        Some(n) => n.chars().next().is_some_and(char::is_uppercase),
    }
}

/// The text of a bulleted line, without its bullet.
fn bullet_text(line: &str) -> Option<&str> {
    ["• ", "◦ ", "▪ ", "‣ ", "– ", "·  "]
        .iter()
        .find_map(|b| line.strip_prefix(b))
        .map(str::trim_start)
}

/// Escapes a line of extracted PDF text so Typst reads it as plain text. Real PDF
/// text is full of characters that are Typst markup — `@` in an email is a citation,
/// `$` opens math, `*`/`_` open bold/italic, `//` in a URL starts a comment — and one
/// unbalanced delimiter made the whole imported document fail to compile, leaving a
/// blank preview. A marker Typst would read as a list, heading or numbered item at
/// the start of a line is escaped too.
fn escape_pdf_text(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + 8);
    let mut chars = line.chars().peekable();
    let mut at_start = true;
    while let Some(c) = chars.next() {
        match c {
            '\\' | '#' | '$' | '*' | '_' | '@' | '<' | '>' | '[' | ']' | '`' | '~' => {
                out.push('\\');
                out.push(c);
            }
            '/' if matches!(chars.peek(), Some('/') | Some('*')) => out.push_str("\\/"),
            '=' | '-' | '+' | '/' if at_start => {
                out.push('\\');
                out.push(c);
            }
            d if at_start && d.is_ascii_digit() => {
                out.push(d);
                while let Some(&n) = chars.peek() {
                    if !n.is_ascii_digit() {
                        break;
                    }
                    out.push(n);
                    chars.next();
                }
                if chars.peek() == Some(&'.') {
                    chars.next();
                    out.push_str("\\.");
                }
            }
            c => out.push(c),
        }
        at_start = false;
    }
    out
}

/// Reflow pdftotext output, promoting probable headings (see
/// `is_probable_pdf_heading`) to `== Heading` lines. Runs of spaces are collapsed and
/// page breaks (form feeds) dropped.
fn format_pdf_body(text: &str) -> String {
    let text = text.replace('\u{c}', "\n");
    let lines: Vec<String> = text
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    let mut out = String::new();
    let mut prev_blank = true;
    let mut in_list = false;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            out.push('\n');
            prev_blank = true;
            in_list = false;
            continue;
        }
        if let Some(item) = bullet_text(trimmed) {
            if !in_list && !prev_blank {
                out.push('\n');
            }
            out.push_str("- ");
            out.push_str(&escape_pdf_text(item));
            out.push('\n');
            in_list = true;
            prev_blank = false;
            continue;
        }
        let next = lines.get(i + 1).map(String::as_str);
        if in_list {
            // A wrapped list item continues indented; a new sentence ends the list.
            if trimmed.chars().next().is_some_and(char::is_uppercase) {
                out.push('\n');
                in_list = false;
            } else {
                out.push_str("  ");
            }
        } else if is_probable_pdf_heading(trimmed, prev_blank, next) {
            out.push_str("== ");
        }
        out.push_str(&escape_pdf_text(trimmed));
        out.push('\n');
        prev_blank = false;
    }
    out
}

/// Runs the pdftotext-based PDF import pipeline for `input_path`, shared by
/// the ☰ → Import → PDF file picker and drag-and-drop.
pub(super) fn run_pdf_import(
    window: &adw::ApplicationWindow,
    editor: &EditorPane,
    input_path: std::path::PathBuf,
) {
    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output")
        .to_string();
    let out_path = unique_typ_path(input_path.with_file_name(format!("{stem}.typ")));
    // Plain reading-order extraction, not `-layout`: that pads lines out to their
    // page positions and prints a two-column page's columns side by side.
    let output = crate::git_sync::host_command("pdftotext")
        .arg(&input_path)
        .arg("-")
        .output();
    let mut log = crate::import_log::ImportLog::load();
    match output {
        Ok(o) if o.status.success() && String::from_utf8_lossy(&o.stdout).trim().is_empty() => {
            show_alert(
                window,
                "No Text in This PDF",
                "This PDF has no text to import — it's most likely a scan, stored as \
                 pictures of pages. Run it through a text-recognition (OCR) tool first, \
                 then import the result.",
            );
            log.record(
                input_path,
                "PDF (.pdf)",
                None,
                false,
                "No text layer (scanned PDF?)",
            );
        }
        Ok(o) if o.status.success() => {
            let extracted = String::from_utf8_lossy(&o.stdout).to_string();
            let typst_doc = post_process_pdf_import(&extracted, stem.as_str());
            let _ = std::fs::write(&out_path, &typst_doc);
            editor.open_file(out_path.clone(), &typst_doc);
            log.record(
                input_path,
                "PDF (.pdf)",
                Some(out_path),
                true,
                "Imported successfully",
            );
        }
        Ok(_) => {
            show_alert(
                window,
                "Couldn't bring that file in",
                "This PDF doesn't seem to contain text Zerkalo can pick up. If it's a scan of a page, it's a picture of text rather than text itself. Your original file is untouched.",
            );
            log.record(
                input_path,
                "PDF (.pdf)",
                None,
                false,
                "pdftotext could not extract text",
            );
        }
        Err(_) => {
            show_alert(
                window,
                "Couldn't bring that file in",
                "pdftotext was not found. Install poppler-utils to use PDF import:\n\
                 \n  zypper install poppler-tools\
                 \n  apt   install poppler-utils\
                 \n  brew  install poppler\
                 \n  dnf   install poppler-utils",
            );
            log.record(input_path, "PDF (.pdf)", None, false, "pdftotext not found");
        }
    }
}

fn post_process_pdf_import(text: &str, title: &str) -> String {
    let escaped_title = title.replace('"', "\\\"");
    let preamble = super::super::template_dialog::default_import_preamble();
    let mut out = format!(
        "{preamble}\n\
         // ── Document body ───────────────────────────────────────────────────────\n\
         // Imported from PDF — plain text only. Section headings are guessed from\n\
         // short, isolated lines; review them, and other formatting (tables, math,\n\
         // images) is not preserved at all.\n\
         \n\
         = {escaped_title}\n\
         \n"
    );

    out.push_str(&format_pdf_body(text));

    // Bibliography stub so Zerkalo can locate it
    out.push_str(
        "\n// ── Bibliography ────────────────────────────────────────────────────\n\
         // #bibliography(\"refs.bib\", style: \"chicago-author-date\")\n",
    );

    out
}

#[cfg(test)]
mod tests {
    use super::{
        assemble_native_import, describe_pandoc_failure, format_pdf_body, parse_pandoc_version,
        post_process_latex_import, record_tracked_changes_as_suggestions, rewrite_media_paths,
        scan_files_recursive, summarize_import_content, unique_typ_path,
    };
    use crate::comments::{CommentThread, SuggestionKind, SuggestionStatus};
    use crate::doc_import::TrackedChange;

    #[test]
    fn media_paths_are_made_relative_to_the_document() {
        // --extract-media with an absolute directory makes pandoc emit absolute
        // #image paths. Typst resolves a /-rooted path against the project
        // root, not the filesystem, so these would not load even if the
        // staging directory still existed.
        let staging_media = std::path::Path::new("/home/me/.cache/zerkalo/import/12-99/doc_media");
        let content =
            "#figure(image(\"/home/me/.cache/zerkalo/import/12-99/doc_media/media/image1.png\"))\n";
        let out = rewrite_media_paths(content, staging_media, "doc_media");
        assert_eq!(out, "#figure(image(\"doc_media/media/image1.png\"))\n");
        assert!(
            !out.contains("/home/me"),
            "no absolute path should survive: {out}"
        );
    }

    #[test]
    fn rewriting_media_paths_leaves_a_document_without_images_alone() {
        let staging_media = std::path::Path::new("/tmp/staging/doc_media");
        let content = "= Heading\n\nJust text.\n";
        assert_eq!(
            rewrite_media_paths(content, staging_media, "doc_media"),
            content
        );
    }

    #[test]
    fn pandoc_version_is_read_from_its_banner() {
        assert_eq!(
            parse_pandoc_version("pandoc 3.1.11.1\nFeatures..."),
            Some((3, 1))
        );
        assert_eq!(parse_pandoc_version("pandoc 2.19.2"), Some((2, 19)));
        assert_eq!(parse_pandoc_version("pandoc 3"), Some((3, 0)));
        assert_eq!(parse_pandoc_version(""), None);
        assert_eq!(parse_pandoc_version("something else entirely"), None);
    }

    #[test]
    fn a_pandoc_too_old_for_typst_output_is_recognised_by_version() {
        // 3.1 is the first release that can write Typst. Below it, the old code
        // only found out mid-conversion, via an "unknown writer" message.
        for (v, want_ok) in [
            ("pandoc 2.19.2", false),
            ("pandoc 3.0.1", false),
            ("pandoc 3.1.0", true),
            ("pandoc 3.5", true),
        ] {
            let parsed = parse_pandoc_version(v).unwrap();
            assert_eq!(parsed >= (3, 1), want_ok, "for {v}");
        }
    }

    // ── document import helpers ───────────────────────────────────────────────

    #[test]
    fn a_word_files_citations_get_their_style_and_their_new_sources() {
        use crate::doc_import::zotero::{Prepared, Resolved};
        let cites = |added: Vec<String>| Prepared {
            resolved: Resolved {
                citations: 1,
                added,
                ..Default::default()
            },
            style: Some("chicago-notes".into()),
        };
        let body = "Text @a.\n".to_string();
        let lib = std::path::Path::new("/home/me/refs.bib");

        let out = assemble_native_import(
            body.clone(),
            Some(&cites(vec![])),
            Some(lib),
            "x-sources.bib",
        );
        assert!(
            out.contains("#bibliography(\"/home/me/refs.bib\", style: \"chicago-notes\")"),
            "{out}"
        );

        let out = assemble_native_import(
            body.clone(),
            Some(&cites(vec!["a".into()])),
            Some(lib),
            "x-sources.bib",
        );
        assert!(
            out.contains("#bibliography((\"/home/me/refs.bib\", \"x-sources.bib\"), style: \"chicago-notes\")"),
            "{out}"
        );

        let out =
            assemble_native_import(body, Some(&cites(vec!["a".into()])), None, "x-sources.bib");
        assert!(
            out.lines()
                .any(|l| l == "#bibliography(\"x-sources.bib\", style: \"chicago-notes\")"),
            "{out}"
        );
    }

    #[test]
    fn unique_typ_path_passes_through_when_free() {
        let dir = std::env::temp_dir().join(format!("zerkalo-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("nonexistent.typ");
        assert_eq!(unique_typ_path(path.clone()), path);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unique_typ_path_suffixes_on_collision() {
        let dir = std::env::temp_dir().join(format!("zerkalo-test-collide-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let taken = dir.join("essay.typ");
        std::fs::write(&taken, "").unwrap();
        let result = unique_typ_path(taken.clone());
        assert_eq!(result, dir.join("essay (1).typ"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn describe_pandoc_failure_recognizes_unknown_writer() {
        let msg = describe_pandoc_failure("Error: Unknown writer: typst");
        assert!(msg.contains("3.1 or later"), "got: {msg}");
        assert!(msg.contains("install"), "should say how to fix it: {msg}");
    }

    #[test]
    fn a_missing_pandoc_reported_on_stderr_gives_install_instructions() {
        // Inside the flatpak the spawn succeeds regardless — what is spawned is
        // flatpak-spawn — so a missing pandoc arrives as a shell error on
        // stderr rather than a spawn failure, and used to be shown raw.
        for raw in [
            "bash: line 1: pandoc: command not found",
            "flatpak-spawn: Failed to execute child process \"pandoc\"",
            "execvp: No such file or directory",
        ] {
            let msg = describe_pandoc_failure(raw);
            assert!(msg.contains("install"), "for {raw:?} got: {msg}");
            assert!(!msg.contains("command not found"), "raw text leaked: {msg}");
        }
    }

    #[test]
    fn describe_pandoc_failure_falls_back_to_the_compilers_own_words() {
        let msg = describe_pandoc_failure("some other pandoc error\nline two");
        assert!(msg.contains("some other pandoc error"), "got: {msg}");
        assert!(
            !msg.starts_with("pandoc error:"),
            "should lead with plain language: {msg}"
        );
    }

    // ── format_pdf_body ────────────────────────────────────────────────────────

    #[test]
    fn format_pdf_body_promotes_isolated_short_line_to_heading() {
        let input = "\nIntroduction\n\nSome body text here that goes on.\n";
        let result = format_pdf_body(input);
        assert!(result.contains("== Introduction"), "got: {result}");
    }

    #[test]
    fn format_pdf_body_does_not_promote_long_lines() {
        let long = "This is a much longer line of text that runs well past sixty characters total.";
        let input = format!("\n{long}\n\nMore text.\n");
        let result = format_pdf_body(&input);
        assert!(!result.contains(&format!("== {long}")), "got: {result}");
        assert!(result.contains(long));
    }

    #[test]
    fn format_pdf_body_does_not_promote_sentence_ending_lines() {
        let input = "\nThis looks short.\n\nMore text.\n";
        let result = format_pdf_body(input);
        assert!(!result.contains("== This looks short."), "got: {result}");
    }

    #[test]
    fn format_pdf_body_does_not_promote_lines_without_blank_neighbors() {
        let input = "Some heading\nfollowed immediately by body text.\n";
        let result = format_pdf_body(input);
        assert!(!result.contains("== Some heading"), "got: {result}");
    }

    #[test]
    fn format_pdf_body_skips_lowercase_fragments_and_accepts_heading_before_new_sentence() {
        let input = "\nor\n\nhttps://example.org/x\n\nFaith and Practice\nThe study begins.\n";
        let result = format_pdf_body(input);
        assert!(!result.contains("== or"), "got: {result}");
        assert!(!result.contains("== https"), "got: {result}");
        assert!(result.contains("== Faith and Practice"), "got: {result}");
    }

    #[test]
    fn format_pdf_body_escapes_typst_markup_in_the_text() {
        let input = "Mail jane@example.org, pay $25 for *this* and_that <tag> #1 at http://x.org\n";
        let result = format_pdf_body(input);
        assert!(result.contains(r"jane\@example.org"), "got: {result}");
        assert!(
            result.contains(r"\$25") && result.contains(r"\*this\*"),
            "got: {result}"
        );
        assert!(
            result.contains(r"and\_that") && result.contains(r"\<tag\>"),
            "got: {result}"
        );
        assert!(
            result.contains(r"\#1") && result.contains(r"http:\//x.org"),
            "got: {result}"
        );
    }

    #[test]
    fn format_pdf_body_escapes_markers_at_the_start_of_a_line() {
        let result = format_pdf_body("- not a list\n= not a heading\n12. not numbered\n");
        assert!(result.contains(r"\- not a list"), "got: {result}");
        assert!(result.contains(r"\= not a heading"), "got: {result}");
        assert!(result.contains(r"12\. not numbered"), "got: {result}");
    }

    #[test]
    fn format_pdf_body_turns_bullets_into_a_list() {
        let result =
            format_pdf_body("Points:\n• first point\nwraps here\n• second\nNext sentence.\n");
        assert!(
            result.contains("\n- first point\n  wraps here\n- second\n\nNext sentence."),
            "got: {result}"
        );
    }

    /// The whole imported document compiles, whatever the PDF text contained — an
    /// unescaped `@` or `$` used to make it fail, leaving a blank preview.
    #[test]
    fn imported_pdf_text_compiles() {
        let text = "Heading\n\nContact jane@example.org; costs $5 *or* _more_ <x> [1] `c` ~ #2.\n\
                    https://example.org/a_b // not a comment\n- dash line\n= equals\n";
        let doc = super::post_process_pdf_import(text, "Title");
        let dir = std::env::temp_dir().join(format!("zerkalo_pdf_import_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("imported.typ");
        std::fs::write(&path, &doc).unwrap();
        let result = crate::compiler::compile_to_pdf_bytes(
            &path,
            &Default::default(),
            &Default::default(),
            None,
        );
        assert!(result.is_ok(), "{:?}\n{doc}", result.err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── scan_files_recursive ──────────────────────────────────────────────────

    #[test]
    fn scan_files_recursive_finds_nested_matches_and_skips_media_dirs() {
        let dir = std::env::temp_dir().join(format!("zerkalo-scan-test-{}", std::process::id()));
        let sub = dir.join("chapter1");
        let media = dir.join("essay_media");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(&media).unwrap();
        std::fs::write(dir.join("essay.tex"), "").unwrap();
        std::fs::write(sub.join("notes.tex"), "").unwrap();
        std::fs::write(sub.join("readme.txt"), "").unwrap();
        std::fs::write(media.join("stray.tex"), "").unwrap();

        let mut found = Vec::new();
        scan_files_recursive(&dir, &["tex"], &mut found);
        found.sort();

        assert_eq!(found.len(), 2, "got: {found:?}");
        assert!(found.iter().any(|p| p.ends_with("essay.tex")));
        assert!(found.iter().any(|p| p.ends_with("chapter1/notes.tex")));
        assert!(!found
            .iter()
            .any(|p| p.to_string_lossy().contains("essay_media")));

        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── summarize_import_content ──────────────────────────────────────────────

    #[test]
    fn summarize_counts_words_headings_images_citations() {
        let text =
            "= Title\n\nSome words here today @smith2020 and more.\n\n#figure(image(\"a.png\"))\n";
        let summary = summarize_import_content(text);
        assert!(summary.contains("heading"), "got: {summary}");
        assert!(summary.contains("1 image"), "got: {summary}");
        assert!(summary.contains("1 citation"), "got: {summary}");
    }

    #[test]
    fn summarize_ignores_email_like_at_signs() {
        let text = "Contact me at name@example.com for details.";
        let summary = summarize_import_content(text);
        assert!(!summary.contains("citation"), "got: {summary}");
    }

    #[test]
    fn summarize_omits_zero_counts() {
        let text = "Just plain prose with nothing special in it at all.";
        let summary = summarize_import_content(text);
        assert!(!summary.contains("heading"));
        assert!(!summary.contains("image"));
        assert!(!summary.contains("citation"));
        assert!(!summary.contains("equation"));
        assert!(summary.contains("word"));
    }

    // ── post_process_latex_import ─────────────────────────────────────────────

    #[test]
    fn import_discards_formatting_rules() {
        // Simulates a complex pandoc output with set/show rules throughout the file
        let input = "\
#set page(paper: \"a4\", margin: 1in)\n\
#set text(font: \"Arial\", size: 12pt)\n\
#set par(leading: 1em)\n\
#set heading(numbering: \"1.1.\")\n\
#show heading: it => block[#it.body]\n\
\n\
= Introduction\n\
\n\
Some text.\n\
\n\
#bibliography(\"refs.bib\", style: \"apa\")\n";

        let result = post_process_latex_import(input, None);

        // Template block is present
        assert!(
            result.contains("// ZERKALO-TEMPLATE-BEGIN"),
            "template block present"
        );
        assert!(
            result.contains("// ZERKALO-TEMPLATE-END"),
            "template block closed"
        );

        // Check only the section AFTER the template markers — that's where the
        // user's formatting rules would appear if they weren't discarded.
        // (The template block itself legitimately contains these directives.)
        let after_template = result.split("// ZERKALO-TEMPLATE-END").nth(1).unwrap_or("");
        assert!(
            !after_template.contains("#set page("),
            "set page not in body"
        );
        assert!(
            !after_template.contains("#set text("),
            "set text not in body"
        );
        assert!(!after_template.contains("#set par("), "set par not in body");
        assert!(
            !after_template.contains("#set heading("),
            "set heading not in body"
        );
        assert!(
            !after_template.contains("#show heading"),
            "show heading not in body"
        );

        // Body content is preserved
        assert!(result.contains("= Introduction"), "heading preserved");
        assert!(result.contains("Some text."), "body text preserved");

        // Bibliography is present
        assert!(
            after_template.contains("#bibliography("),
            "bibliography present"
        );
    }

    #[test]
    fn import_moves_macros_to_section() {
        let input = "\
#set text(font: \"Arial\")\n\
#import \"@preview/droplet:0.3.1\": dropcap\n\
#let essay-par(body) = block(width: 100%, body)\n\
\n\
= Heading\n\
\n\
#essay-par[Some text.]\n";

        let result = post_process_latex_import(input, None);

        // Macros are placed after the template block, not discarded
        assert!(
            result.contains("#import \"@preview/droplet:0.3.1\""),
            "import preserved"
        );
        assert!(
            result.contains("#let essay-par"),
            "let definition preserved"
        );

        // Macros come AFTER the template block
        let template_end = result.find("// ZERKALO-TEMPLATE-END").unwrap();
        let import_pos = result.find("#import").unwrap();
        assert!(import_pos > template_end, "import is after template block");

        // Body content is preserved
        assert!(result.contains("= Heading"), "heading preserved");
        assert!(
            result.contains("#essay-par[Some text.]"),
            "macro usage preserved"
        );
    }

    #[test]
    fn import_multiline_show_heading_discarded() {
        let input = "\
#show heading.where(level: 1): it => block(\n\
  width: 100%,\n\
  above: 1em,\n\
)[\n\
  #align(center)[#it.body]\n\
]\n\
\n\
= Body\n";

        let result = post_process_latex_import(input, None);
        let after_template = result.split("// ZERKALO-TEMPLATE-END").nth(1).unwrap_or("");
        // The user's custom show rule should not appear in the body
        assert!(
            !after_template.contains("#show heading"),
            "multi-line show heading discarded from body"
        );
        // The body inside the show rule should also be gone
        assert!(
            !after_template.contains("#align(center)[#it.body]"),
            "show heading body discarded"
        );
        // Actual document content is kept
        assert!(result.contains("= Body"), "actual content kept");
    }

    #[test]
    fn import_inserts_pagebreak_before_first_heading() {
        // When there is content before the first heading (a title block), a
        // pagebreak must be inserted between them.
        let input = "\
#set text(font: \"Arial\")\n\
\n\
Title material here\n\
\n\
= Introduction\n\
\n\
Body.\n";

        let result = post_process_latex_import(input, None);
        let pb = result.find("#pagebreak()").unwrap();
        let h1 = result.find("= Introduction").unwrap();
        assert!(pb < h1, "pagebreak before first heading");
    }

    #[test]
    fn import_body_marker_present() {
        let input = "= Heading\n\nText.\n";
        let result = post_process_latex_import(input, None);
        assert!(
            result.contains("// ── Document body"),
            "body marker present"
        );
    }

    #[test]
    fn tracked_changes_become_pending_suggestions_anchored_to_their_line() {
        let dir = tempfile::tempdir().unwrap();
        let typ_path = dir.path().join("doc.typ");
        let body = "= Title\n\nBefore added text after.\n\nOld phrase stays visible.\n";
        std::fs::write(&typ_path, body).unwrap();

        let tracked = vec![
            TrackedChange {
                kind: SuggestionKind::Insertion,
                text: "added text".into(),
            },
            TrackedChange {
                kind: SuggestionKind::Deletion,
                text: "Old phrase".into(),
            },
        ];
        record_tracked_changes_as_suggestions(&typ_path, body, &tracked);

        let loaded = CommentThread::load(&typ_path);
        assert_eq!(loaded.comments.len(), 2);

        let ins = &loaded.comments[0];
        assert_eq!(ins.anchor_line, 3);
        let s = ins.suggestion.as_ref().unwrap();
        assert_eq!(s.kind, SuggestionKind::Insertion);
        assert_eq!(s.text, "added text");
        assert_eq!(s.status, SuggestionStatus::Pending);

        let del = &loaded.comments[1];
        assert_eq!(del.anchor_line, 5);
        assert_eq!(
            del.suggestion.as_ref().unwrap().kind,
            SuggestionKind::Deletion
        );
    }

    #[test]
    fn duplicate_tracked_text_anchors_to_successive_occurrences_not_the_first_one_twice() {
        let dir = tempfile::tempdir().unwrap();
        let typ_path = dir.path().join("doc.typ");
        let body = "repeated word here.\n\nrepeated word here again.\n";
        std::fs::write(&typ_path, body).unwrap();

        let tracked = vec![
            TrackedChange {
                kind: SuggestionKind::Insertion,
                text: "repeated word".into(),
            },
            TrackedChange {
                kind: SuggestionKind::Insertion,
                text: "repeated word".into(),
            },
        ];
        record_tracked_changes_as_suggestions(&typ_path, body, &tracked);

        let loaded = CommentThread::load(&typ_path);
        assert_eq!(loaded.comments.len(), 2);
        assert_eq!(loaded.comments[0].anchor_line, 1);
        assert_eq!(loaded.comments[1].anchor_line, 3);
    }

    #[test]
    fn a_tracked_change_whose_escaped_text_cannot_be_found_is_skipped_not_mis_anchored() {
        let dir = tempfile::tempdir().unwrap();
        let typ_path = dir.path().join("doc.typ");
        let body = "Nothing matching here.\n";
        std::fs::write(&typ_path, body).unwrap();

        let tracked = vec![TrackedChange {
            kind: SuggestionKind::Insertion,
            text: "not present anywhere".into(),
        }];
        record_tracked_changes_as_suggestions(&typ_path, body, &tracked);

        assert!(CommentThread::load(&typ_path).comments.is_empty());
    }

    #[test]
    fn special_typst_characters_in_tracked_text_are_matched_against_their_escaped_form() {
        let dir = tempfile::tempdir().unwrap();
        let typ_path = dir.path().join("doc.typ");
        // escape_text turns "$5" into "\$5" in the rendered output.
        let body = "Costs \\$5 today.\n";
        std::fs::write(&typ_path, body).unwrap();

        let tracked = vec![TrackedChange {
            kind: SuggestionKind::Insertion,
            text: "$5".into(),
        }];
        record_tracked_changes_as_suggestions(&typ_path, body, &tracked);

        let loaded = CommentThread::load(&typ_path);
        assert_eq!(
            loaded.comments.len(),
            1,
            "should find the escaped form, not fail to match"
        );
        assert_eq!(loaded.comments[0].suggestion.as_ref().unwrap().text, "$5");
    }
}
