// Nearly every UI struct stores its callbacks as
// `Rc<RefCell<Option<Box<dyn Fn(..)>>>>` slots. Clippy counts each of those as a
// complex type; naming ~90 one-use aliases would add indirection without making
// anything clearer, and the shape is uniform enough to read at a glance.
#![allow(clippy::type_complexity)]

mod activity;
mod ancient;
mod apostrophes;
mod assets;
mod authors;
mod auto_save;
mod bib_live;
mod bib_mirror;
mod bib_sanitize;
mod bib_source;
mod bibliography;
mod citation_keys;
mod cite_search;
mod cited_refs;
mod comments;
mod compile_stats;
mod compiler;
mod config;
mod crash_flush;
mod cv_mode;
mod diagnostic_catalog;
mod doc_import;
mod docx_export;
mod error;
mod file_watcher;
mod fond_home;
mod fonts;
mod friendly;
mod git_sync;
mod github_auth;
mod hand_in_check;
mod i18n;
mod import_log;
mod kartoteka_link;
mod keybindings;
mod library;
mod library_export;
mod library_restore;
mod library_worker;
mod lsp;
mod new_document;
mod page_parts;
mod poetry;
mod porog_status;
mod preview_text;
mod print_layout;
mod project;
mod project_model;
mod quotations;
mod recover;
mod resume;
mod sbl;
mod scratch_notes;
mod scripture;
mod search_helper;
mod secret_store;
mod session;
mod spellcheck;
mod style_spec;
mod styles;
mod templates;
mod text_search;
mod typst_text;
mod typst_universe;
mod ui;
mod user_templates;
mod web_export;
mod whats_new;
mod word_cites;
mod writing_history;
mod writing_log;
mod zotero;

use std::cell::RefCell;
use std::env;
use std::path::PathBuf;
use std::rc::Rc;

use glib::ExitCode;
use gtk4::gio::ApplicationFlags;
use gtk4::prelude::*;
use libadwaita as adw;

use ui::app_window::AppWindow;

fn main() -> ExitCode {
    // `--search-json` is a command-line helper, not the app: answer and leave before logging
    // or GTK start.
    let args: Vec<String> = env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--search-json") {
        search_helper::run(&args[1..]);
        return ExitCode::SUCCESS;
    }

    if args.first().map(String::as_str) == Some("--whats-new-json") {
        println!("{}", whats_new::porog_reply());
        return ExitCode::SUCCESS;
    }

    // `--new-document=TITLE` makes the file, then starts as if that file had been the argument.
    let mut argv: Vec<String> = env::args().collect();
    if let Some(title) = args
        .first()
        .and_then(|a| a.strip_prefix(new_document::FLAG))
    {
        let Some(path) = new_document::create(title) else {
            eprintln!("zerkalo: could not create a document for {title:?}");
            return ExitCode::FAILURE;
        };
        argv = vec![argv[0].clone(), path.to_string_lossy().into_owned()];
    }

    // ── Logging: persistent file + stderr ────────────────────────────────────
    let log_dir = crate::config::zerkalo_data_dir();
    std::fs::create_dir_all(&log_dir).ok();

    // One kept-back copy once the log passes 5 MB, so it can't grow without end.
    let log_file = log_dir.join("zerkalo.log");
    if std::fs::metadata(&log_file).is_ok_and(|m| m.len() > 5 * 1024 * 1024) {
        let _ = std::fs::rename(&log_file, log_dir.join("zerkalo.log.old"));
    }
    let file_appender = tracing_appender::rolling::never(&log_dir, "zerkalo.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    // Libraries log at TRACE by the thousand (an HTTP poll every 15 s, every git
    // index.lock), which buried the lines before a crash; keep them to INFO.
    let filter = tracing_subscriber::filter::Targets::new()
        .with_default(tracing::Level::INFO)
        .with_target("zerkalo", tracing::Level::DEBUG);
    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(non_blocking),
        )
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .init();

    tracing::info!(
        "Zerkalo starting — log: {}",
        log_dir.join("zerkalo.log").display()
    );

    crash_flush::install_panic_hook();

    // ── CLI help ─────────────────────────────────────────────────────────────
    if env::args().any(|a| a == "--help" || a == "-h") {
        println!(
            "Zerkalo — a Typst editor\n\
             \n\
             Usage: zerkalo [OPTIONS] [FILE]\n\
             \n\
             Arguments:\n\
               FILE           .typ file to open on startup\n\
             \n\
             Options:\n\
               --new-document=TITLE
                              Create a blank document named TITLE in the work folder and open it\n\
               -h, --help     Print this help message\n\
               --version      Print version\n\
             \n\
             Configuration: ~/.config/zerkalo/config.toml\n\
             Log file:       ~/.local/share/zerkalo/zerkalo.log\n\
             Crash reports:  ~/.local/share/zerkalo/crash.log\n\
             Work folder:    set via config.toml work_dir key"
        );
        return ExitCode::SUCCESS;
    }
    if env::args().any(|a| a == "--version") {
        println!("zerkalo {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    fonts::ensure_gost_font();

    let initial_file: Option<PathBuf> = argv
        .get(1)
        .cloned()
        .map(|arg| {
            let path_str = if let Some(rest) = arg.strip_prefix("file://") {
                percent_decode_uri(rest)
            } else {
                arg
            };
            PathBuf::from(path_str)
        })
        .filter(|p| p.is_file() && p.extension().map(|e| e == "typ").unwrap_or(false));

    // ── Application ──────────────────────────────────────────────────────────
    let app = adw::Application::new(
        Some("io.github.calstfrancis.Zerkalo"),
        ApplicationFlags::HANDLES_OPEN,
    );

    // Shared handle so connect_open can reach the already-running window.
    let shared_window: Rc<RefCell<Option<AppWindow>>> = Rc::new(RefCell::new(None));

    let sw_activate = shared_window.clone();
    app.connect_activate(move |app| {
        if crate::config::shared().borrow().single_window {
            if let Some(existing) = app.windows().into_iter().next() {
                existing.present();
                return;
            }
        }
        let window = new_window(app);
        window.open_initial_file(initial_file.clone());
        window.present();
        *sw_activate.borrow_mut() = Some(window);
    });

    // Fired instead of `activate` whenever GLib's default command-line
    // handling sees file arguments — both when the app is already running
    // (Nautilus/xdg-open handing a file to the running instance) and, less
    // obviously, on the very first launch with a file argument, since
    // HANDLES_OPEN routes that through `open` too and `activate` never fires
    // at all. Previously only the already-running case was handled here, so
    // `zerkalo somefile.typ` from a cold start opened no window and exited.
    let sw_open = shared_window.clone();
    app.connect_open(move |app, files, _hint| {
        let paths: Vec<PathBuf> = files
            .iter()
            .filter_map(|f| f.path())
            .filter(|p| p.extension().map(|e| e == "typ").unwrap_or(false))
            .collect();

        let mut borrow = sw_open.borrow_mut();
        if borrow.is_none() {
            let window = new_window(app);
            window.open_initial_file(paths.first().cloned());
            window.present();
            if paths.len() > 1 {
                window.open_external(&paths[1..]);
            }
            *borrow = Some(window);
            return;
        }
        if let Some(w) = borrow.as_ref() {
            w.open_external(&paths);
        }
    });

    // _guard is kept alive here until app.run() returns, ensuring logs are flushed.
    app.run_with_args(&argv)
}

/// Migrates the old config-dir location, retires stale recovery copies, and
/// constructs a fresh `AppWindow` — the setup shared by `activate` and the
/// first-launch-with-a-file branch of `open` (see `main`), which needs its
/// own window since GLib never fires `activate` when there are file
/// arguments to open.
fn new_window(app: &adw::Application) -> AppWindow {
    crate::auto_save::prune();
    crate::ui::app_window::prune_import_staging();
    // A work folder that moved into the Fond folder (or back) takes Zerkalo's settings,
    // open documents and Library with it, before anything opens a file.
    crate::fond_home::apply_pending_move();
    let config = crate::config::shared().borrow().clone();
    let window = AppWindow::new(app, config);
    window.setup_keybindings();
    window
}

fn percent_decode_uri(s: &str) -> String {
    // Decode into raw bytes first so multi-byte UTF-8 sequences (non-ASCII
    // filenames) are reassembled correctly before converting to String.
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && bytes[i + 1].is_ascii_hexdigit()
            && bytes[i + 2].is_ascii_hexdigit()
        {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    out.push(byte);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
