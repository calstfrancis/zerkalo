use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use adw::prelude::*;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, Label, Notebook, Orientation, Paned, Separator, Stack,
    ToggleButton,
};
use libadwaita as adw;

use super::command_palette::{default_commands, heading_items, CommandPalette};
use super::diagnostics_model::DiagMark;
use super::editor_pane::{EditorPane, FixOutcome};
use super::error_panel::{parse_typst_errors, ErrorPanel, Severity};
use super::file_tree::FileTree;
use super::help_window::HelpWindow;
use super::last_working::LastWorking;
use super::library_window::LibraryWindow;
use super::outline_panel::OutlinePanel;
use super::preview_pane::PreviewPane;
use super::snapshot_dialog::save_snapshot;
use crate::config::{CompileProfile, Config, Theme};
use crate::keybindings::{matches_binding, Keybindings};
use crate::library::Library;
use crate::lsp::LspClient;
use crate::session::Session;
use crate::writing_log::{count_words, FileStartWords, WritingLog};

use crate::cv_mode::CV_HELPERS_TYPST;

mod bib_manager;
mod citations;
mod dialogs;
mod editor_extras;
use editor_extras::{wire_editor_extras, wire_sidebar_toolbar, EditorExtrasCtx, SidebarToolbarCtx};
mod file_tree_wiring;
use citations::{wire_citations, CitationCtx};
use file_tree_wiring::{wire_file_tree, FileTreeCtx};
mod header;
mod lifecycle;
mod menus;
use lifecycle::{autosave_now, wire_startup, LifecycleCtx};
use menus::{wire_app_menus, wire_document_menus, MenuCtx};
mod pane_cycle;
mod panels;
use header::{build_header, HeaderWidgets};
use panels::{build_panels, Panels};
mod import;
pub use import::prune_import_staging;
mod startup;
mod sync;
use crate::ui::notify::Say;
use dialogs::{show_changelog, show_doc_stats};
use import::{
    import_folder_via_pandoc, import_via_pandoc, paste_as_document, show_import_history_dialog,
    IMPORT_FORMATS,
};
use startup::{wire_file_watcher, wire_pane_persistence, PanePersistCtx, WatcherCtx};

/// A new problem waits this long after the last keystroke before it is shown, so half-typed code isn't flagged mid-thought.
const ERROR_GRACE: Duration = Duration::from_millis(1500);

/// Menu buttons the command palette forwards to, so every palette entry runs
/// exactly the handler its hamburger row runs.
#[derive(Clone)]
struct PaletteTargets {
    new_file: Button,
    open_file: Button,
    export: Button,
    settings: Button,
    template: Button,
    save: Button,
    sidebar: Button,
    get_latest: Button,
    recover: Button,
}

/// "a.typ", "a.typ, b.typ", or "a.typ, b.typ and 3 more".
fn file_list(paths: Vec<&PathBuf>) -> String {
    let shown: Vec<String> = paths
        .iter()
        .take(2)
        .map(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
        .collect();
    let more = paths.len().saturating_sub(2);
    if more > 0 {
        format!("{} and {more} more", shown.join(", "))
    } else {
        shown.join(", ")
    }
}

pub struct AppWindow {
    window: adw::ApplicationWindow,
    editor_pane: EditorPane,
    preview_pane: PreviewPane,
    error_panel: ErrorPanel,
    outline_panel: OutlinePanel,
    help_overlay: Rc<super::help_overlay::HelpOverlay>,
    tour: Rc<super::tour::Tour>,
    project_root: PathBuf,
    sync_btn: Button,
    sync_badge: Label,
    search_panel: super::search_panel::SearchPanel,
    toast_overlay: adw::ToastOverlay,
    file_tree: FileTree,
    writing_log: Rc<RefCell<WritingLog>>,
    file_start_words: FileStartWords,
    session_start: Rc<RefCell<std::time::Instant>>,
    // Must stay alive for the life of the window or file-change notifications stop —
    // `notify::RecommendedWatcher` stops watching when dropped. Never read via `self.file_watcher`
    // because nothing needs to; it's held purely for this Drop-timing side effect, not because the
    // value itself is used. This is the one field in this cluster that must not be deleted.
    #[allow(dead_code)]
    file_watcher: Option<notify::RecommendedWatcher>,
    compile_btn: Button,
    /// The ⟳ "update preview" button — what the compile shortcut presses.
    refresh_btn: Button,
    library: Rc<RefCell<Library>>,
    library_window: LibraryWindow,
    menu_import_item: Button,
    /// The hamburger rows the command palette and keyboard shortcuts dispatch
    /// through. Routing to the real menu button rather than duplicating each
    /// action keeps the two surfaces from drifting — half the palette's
    /// commands used to be unhandled and silently did nothing.
    menu_actions: PaletteTargets,
    /// Shared with every handler that persists a preference. Held on the
    /// window so keyboard shortcuts, which are wired in a separate pass from
    /// the menu items, reach the same instance rather than a stale clone.
    config: Rc<RefCell<Config>>,
}

impl AppWindow {
    pub fn new(app: &adw::Application, config: Config) -> Self {
        let project_root = config.work_dir.clone();

        // Start with an in-memory placeholder so the window can open immediately.
        // The real DB is opened and scanned on a background thread; the RefCell
        // contents are swapped in when the thread finishes.
        let library = Rc::new(RefCell::new(Library::open_in_memory()));
        // Some(true) once loading finished with only a stand-in library.
        let library_is_standin: Rc<Cell<Option<bool>>> = Rc::new(Cell::new(None));
        {
            let library_bg = library.clone();
            let standin_flag = library_is_standin.clone();
            let work_dir_bg = config.work_dir.clone();
            let global_bib_bg = config.bib_path.clone();
            let folder_bg = config.work_dir.clone();
            // Plain mpsc polled from the main loop, matching every other
            // worker handoff in this file. `MainContext::channel` was
            // deprecated in favour of an async channel, and this codebase has
            // no async runtime on the GTK side to host one.
            let (sender, receiver) = std::sync::mpsc::sync_channel::<(Library, bool)>(1);
            std::thread::spawn(move || {
                // `persistent` is false when the real library couldn't be opened
                // and this is a throwaway stand-in; nothing is exported from one.
                let (mut lib, persistent) = match Library::open() {
                    Ok(lib) => (lib, true),
                    Err(e) => {
                        tracing::warn!("Failed to open library DB: {e}");
                        (Library::open_in_memory(), false)
                    }
                };
                lib.set_bibliography(crate::authors::configured_bibliography(
                    &work_dir_bg,
                    global_bib_bg.as_deref(),
                ));
                lib.import_directory(&work_dir_bg).ok();
                lib.prune_index();
                lib.fix_created_dates_from_fs();
                match lib.reconcile_trash_state() {
                    Ok(notes) => {
                        for note in notes {
                            tracing::info!("Trash reconciliation: {note}");
                        }
                    }
                    Err(e) => tracing::warn!("Trash reconciliation failed: {e}"),
                }
                sender.send((lib, persistent)).ok();
            });
            glib::timeout_add_local(Duration::from_millis(100), move || {
                match receiver.try_recv() {
                    Ok((lib, persistent)) => {
                        *library_bg.borrow_mut() = lib;
                        standin_flag.set(Some(!persistent));
                        tracing::info!("Library DB ready");
                        // Only now: before this the library is an empty
                        // placeholder with nothing to export.
                        if persistent {
                            start_folder_export(library_bg.clone(), folder_bg.clone());
                        }
                        glib::ControlFlow::Break
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
                }
            });
        }

        let window = adw::ApplicationWindow::new(app);
        window.set_title(Some("Zerkalo"));
        window.set_default_width(1600);
        window.set_default_height(1000);
        window.maximize();

        // ── Application-wide accent CSS ─────────────────────────────────────
        load_app_css();

        // ── Per-project config ──────────────────────────────────────────────

        let proj_cfg = crate::config::ProjectConfig::load(&project_root).unwrap_or_default();
        let effective_bib = proj_cfg
            .bib_path
            .clone()
            .or_else(|| config.bib_path.clone());
        // CV mode: resolved cv_elements_path wins over bib_path for this document
        // (a CV isn't also a cited academic paper) — see cv_helpers.rs.
        let effective_cv_elements = proj_cfg
            .cv_elements_path
            .clone()
            .or_else(|| config.cv_elements_path.clone());
        // Project config wins, but the global Settings → Folders value is the
        // fallback — without the `or_else` that setting saved and did nothing.
        let effective_output_dir = proj_cfg
            .output_dir
            .clone()
            .or_else(|| config.output_dir.clone());
        let extra_compiler_args = proj_cfg.compiler_args.clone();

        // ── Runtime-configurable values ─────────────────────────────────────

        let debounce_ms: Rc<RefCell<u64>> = Rc::new(RefCell::new(config.debounce_ms));
        let auto_compile: Rc<RefCell<bool>> = Rc::new(RefCell::new(config.auto_compile));
        let auto_save_idle_ms: Rc<RefCell<u64>> = Rc::new(RefCell::new(config.auto_save_idle_ms));
        // The process-wide instance, not a copy — dialogs that change settings
        // mutate this same one, so nothing silently reverts anyone else's edit.
        let current_config: Rc<RefCell<Config>> = crate::config::shared();
        let last_edit_instant: Rc<RefCell<Option<std::time::Instant>>> =
            Rc::new(RefCell::new(None));
        let has_compile_errors: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));

        let HeaderWidgets {
            menus,
            compile_btn,
            compile_mode_slot,
            draft_toggle,
            file_title_widget,
            gost_menu_slot,
            header,
            library_btn,
            menu_btn,
            menu_popover,
            preview_label,
            print_header_btn,
            recompile_header_btn,
            sidebar_btn,
            style_box,
            style_btn,
            style_popover,
            sync_btn,
            sync_badge,
            title_extras,
        } = build_header();
        let Panels {
            citation_panel,
            comments_panel,
            dep_graph,
            editor_pane,
            file_start_words,
            library_window,
            outline_panel,
            package_browser,
            popout_pane,
            popout_window,
            ref_manager,
            session_start,
            writing_log,
        } = build_panels(
            app,
            &window,
            &config,
            &current_config,
            &library,
            &project_root,
            &library_btn,
            &style_btn,
            &style_box,
            &style_popover,
        );
        let preview_pane = PreviewPane::new(None, effective_output_dir, extra_compiler_args);
        // CV mode: make #cv-entry/#cv-section available at compile time.
        // cv-helpers.typ's content is static (embedded), so a one-time
        // virtual-file override is correct; the actual data path is stored
        // and re-read fresh on every compile (see set_cv_elements_path) so
        // edits made in Skrizhal while Zerkalo is open aren't stale. Injected
        // unconditionally (not gated on a Skrizhal file being configured)
        // since CV templates now unconditionally `#import` it — cv-data
        // degrades to an empty dict, and cv-section shows "No entries yet."
        preview_pane.set_buffer_snapshot(
            project_root.join("cv-helpers.typ"),
            CV_HELPERS_TYPST.to_string(),
        );
        preview_pane.set_cv_elements_path(effective_cv_elements.clone());
        preview_pane.set_bib_path(effective_bib.clone());
        let error_panel = ErrorPanel::new();
        {
            let panel = error_panel.clone();
            editor_pane.set_on_diag_click(move || {
                panel.widget().set_visible(true);
                panel.expand();
            });
        }
        error_panel.set_show_technical(config.show_technical_details);
        {
            let cfg = current_config.clone();
            error_panel.set_on_technical_toggle(move |on| {
                cfg.borrow_mut().show_technical_details = on;
                let _ = cfg.borrow().save();
            });
        }
        error_panel.widget().set_visible(false);
        let problems = super::problems::Problems::new(error_panel.clone(), editor_pane.clone());

        // ── LSP client ──────────────────────────────────────────────────────

        let lsp_client: Rc<RefCell<Option<LspClient>>> = Rc::new(RefCell::new(None));

        // Created here rather than inside the Print menu section: the doc
        // font/size wiring below needs it, the menu wiring does too, and so do
        // several later sections.
        let toast_overlay = adw::ToastOverlay::new();
        {
            // Say so if the Library's file couldn't be opened: labels, projects
            // and pins set this session would otherwise vanish without a word.
            let toasts = toast_overlay.clone();
            let flag = library_is_standin.clone();
            glib::timeout_add_local(Duration::from_millis(500), move || match flag.get() {
                None => glib::ControlFlow::Continue,
                Some(false) => glib::ControlFlow::Break,
                Some(true) => {
                    let t = adw::Toast::new(
                        "Your documents are fine, but the Library's list couldn't be opened, \
                         so labels, projects and pins changed now won't be kept.",
                    );
                    t.set_timeout(0);
                    toasts.say(t);
                    glib::ControlFlow::Break
                }
            });
        }

        // ── Apply initial settings ──────────────────────────────────────────

        editor_pane.apply_font_size(config.editor_font_size);
        editor_pane.apply_font_family(&config.editor_font_family);
        editor_pane.apply_show_whitespace(config.editor_show_whitespace);
        editor_pane.apply_tab_width(config.editor_tab_width);
        editor_pane.apply_line_spacing(config.editor_line_spacing);
        editor_pane.apply_typewriter_scroll(config.typewriter_scrolling);
        editor_pane.apply_word_count_goal(config.word_count_goal);
        preview_pane.apply_page_limit(config.page_limit);
        editor_pane.set_spell_enabled(config.spell_enabled);
        editor_pane.set_spell_autocorrect(config.spell_autocorrect);
        editor_pane.set_spell_languages(config.spell_languages.clone());
        {
            let cfg = current_config.clone();
            editor_pane.set_on_autocorrect_toggle(move |enabled| {
                cfg.borrow_mut().spell_autocorrect = enabled;
                let _ = cfg.borrow().save();
            });
        }
        editor_pane.set_format_bar_visible(config.format_bar_visible);
        editor_pane.set_autosave(config.autosave_document);
        {
            let cfg = current_config.clone();
            let ep = editor_pane.clone();
            editor_pane.set_on_autosave_toggle(move |enabled| {
                cfg.borrow_mut().autosave_document = enabled;
                let _ = cfg.borrow().save();
                if enabled {
                    autosave_now(&ep);
                }
            });
        }
        {
            let cfg = current_config.clone();
            editor_pane.set_on_format_bar_toggle(move |visible| {
                cfg.borrow_mut().format_bar_visible = visible;
                let _ = cfg.borrow().save();
            });
        }
        // ── Doc font/size callbacks — edit the one line that holds the value ──
        {
            let ep = editor_pane.clone();
            let preview_for_font = preview_pane.clone();
            let toast_for_font = toast_overlay.clone();
            editor_pane.set_on_doc_font(move |font_name| {
                let edited = super::template_dialog::set_template_font(
                    &ep.get_active_content().unwrap_or_default(),
                    &font_name,
                );
                let applied =
                    apply_doc_font_edit(&ep, &preview_for_font, &toast_for_font, edited, |sc| {
                        sc.font = font_name.clone()
                    });
                if applied {
                    ep.set_doc_font_label(&font_name);
                }
            });
        }
        {
            let ep = editor_pane.clone();
            let preview_for_size = preview_pane.clone();
            let toast_for_size = toast_overlay.clone();
            editor_pane.set_on_doc_font_size(move |size| {
                let edited = super::template_dialog::set_template_font_size(
                    &ep.get_active_content().unwrap_or_default(),
                    &size,
                );
                let applied =
                    apply_doc_font_edit(&ep, &preview_for_size, &toast_for_size, edited, |sc| {
                        sc.font_size = size.clone()
                    });
                if applied {
                    ep.set_doc_size_label(&size);
                }
            });
        }
        {
            let ep = editor_pane.clone();
            let preview_for_spacing = preview_pane.clone();
            let toast_for_spacing = toast_overlay.clone();
            editor_pane.set_on_doc_spacing(move |leading| {
                let edited = super::template_dialog::set_template_spacing(
                    &ep.get_active_content().unwrap_or_default(),
                    &leading,
                );
                let applied = apply_doc_font_edit(
                    &ep,
                    &preview_for_spacing,
                    &toast_for_spacing,
                    edited,
                    |sc| sc.spacing = leading.clone(),
                );
                if applied {
                    if let Some(content) = ep.get_active_content() {
                        ep.set_doc_spacing_label(&super::template_dialog::spacing_label(&content));
                    }
                }
            });
        }
        {
            let preview_for_scratch = preview_pane.clone();
            editor_pane.set_on_scratch_visibility(move |hidden| {
                preview_for_scratch.set_hide_scratch(hidden);
            });
        }
        {
            let preview_for_rubrics = preview_pane.clone();
            editor_pane.set_on_rubric_visibility(move |hidden| {
                preview_for_rubrics.set_hide_rubrics(hidden);
            });
        }
        {
            let win = window.clone();
            editor_pane.set_on_version_click(move || {
                show_changelog(&win);
            });
        }
        {
            let win = window.clone();
            let ep = editor_pane.clone();
            editor_pane.set_on_word_count_click(move || {
                if let Some(text) = ep.active_text() {
                    let session_start = ep.session_start_words();
                    let project_root = ep.project_root();
                    let cites = ep.get_active_path().and_then(|p| {
                        super::editor_pane::cites_for(&text, &p, project_root.as_deref())
                    });
                    show_doc_stats(
                        &win,
                        &text,
                        session_start,
                        project_root.as_deref(),
                        cites.as_deref(),
                    );
                }
            });
        }
        preview_pane.set_zoom(config.preview_zoom);
        crate::activity::begin(&project_root);
        glib::timeout_add_local(Duration::from_secs(20), || {
            crate::activity::flush();
            glib::ControlFlow::Continue
        });

        // ── Compilation profile wiring ──────────────────────────────────────
        {
            let initial_draft = config.active_profile == CompileProfile::Draft;
            preview_pane.set_draft_mode(initial_draft);
            draft_toggle.set_active(initial_draft);
            update_draft_toggle_label(&draft_toggle, initial_draft);
        }
        {
            let pp = preview_pane.clone();
            let cfg = current_config.clone();
            draft_toggle.connect_toggled(move |btn| {
                let is_draft = btn.is_active();
                pp.set_draft_mode(is_draft);
                update_draft_toggle_label(btn, is_draft);
                cfg.borrow_mut().active_profile = if is_draft {
                    CompileProfile::Draft
                } else {
                    CompileProfile::Final
                };
                let _ = cfg.borrow().save();
            });
        }

        // Style dropdown goes in the breadcrumb/toolbar bar on the right side
        editor_pane.breadcrumb_bar_append(&style_btn);
        // Draft toggle hidden for now — functionality preserved but not shown
        draft_toggle.set_visible(false);
        editor_pane.status_bar_insert_after_goal(&draft_toggle);

        {
            let label = gtk4::Label::new(Some("writing history"));
            label.add_css_class("caption");
            let btn = Button::new();
            btn.set_child(Some(&label));
            btn.add_css_class("flat");
            btn.add_css_class("status-toggle");
            btn.set_tooltip_text(Some(
                "Writing history — saves a file listing every saved version of the \
                 document you have open, with the date and exactly what changed. Hand it to a teacher \
                 to show how your writing grew over time.\n\nIt only goes back as far \
                 as your first backup.",
            ));
            btn.update_property(&[gtk4::accessible::Property::Label(
                "Save writing history, a record of how this was written",
            )]);
            let (win, toasts, root, ep) = (
                window.clone(),
                toast_overlay.clone(),
                project_root.clone(),
                editor_pane.clone(),
            );
            let backup = backup_now(&sync_btn);
            btn.connect_clicked(move |_| {
                super::history_export::run(
                    &win,
                    &toasts,
                    &root,
                    ep.get_active_path(),
                    backup.clone(),
                );
            });
            editor_pane.status_bar_insert_after_safety(&btn);
            editor_pane.status_bar_place_search_after(&btn);
        }

        editor_pane.add_spelling_button(window.upcast_ref());
        editor_pane.set_completion_picks(proj_cfg.completion_picks.clone());

        // The header held twelve controls, mixing six text buttons with six
        // icons. What reports a mode — Simple, focus, notes — moves to
        // the status bar, which is a line of plain words and already carries the
        // other mode toggles. What acts occasionally goes to the menu, and
        // compiling moves next to the editor it compiles. The header keeps the
        // sidebar toggle, Library, the title, Save, Preview and the menu.
        //
        // status_bar_append_left inserts directly after the first toggle, so the
        // last one added ends up leftmost: add them in reverse reading order.
        gost_menu_slot.append(&editor_pane.gost_button_for_menu());
        gost_menu_slot.append(&editor_pane.autocorrect_button_for_menu());

        editor_pane.status_bar_append_left(&editor_pane.focus_button_for_header());
        editor_pane.status_bar_append_left(&editor_pane.simple_mode_button_for_header());

        // Sync stays in the header, not folded into the status bar's row of
        // quiet name-as-label toggles: whether your work is backed up is a
        // data-safety question, not a minor view preference, so it keeps an
        // icon at eye level with a colour badge (see update_sync_badge) that
        // announces itself rather than waiting to be found.

        header.remove(&print_header_btn);
        header.remove(&recompile_header_btn);
        header.remove(&compile_mode_slot);
        editor_pane.breadcrumb_bar_append(&compile_mode_slot);
        editor_pane.breadcrumb_bar_append(&recompile_header_btn);

        compile_btn.add_css_class("fond-pill");
        compile_btn.set_valign(gtk4::Align::Center);

        // ── Simple mode wiring ──────────────────────────────────────────────
        {
            let cfg = current_config.clone();
            let initial_simple = config.simple_mode;
            editor_pane.apply_simple_mode(initial_simple);
            editor_pane.set_on_simple_mode_toggle(move |on| {
                cfg.borrow_mut().simple_mode = on;
                let _ = cfg.borrow().save();
            });
        }

        // ── Compile mode status bar toggle ──────────────────────────────────
        let compile_mode_label = Label::new(None);
        compile_mode_label.add_css_class("caption");
        compile_mode_label.set_text(compile_mode_label_str(config.auto_compile));
        let compile_mode_btn = {
            let btn = Button::new();
            btn.set_child(Some(&compile_mode_label));
            btn.add_css_class("flat");
            btn.add_css_class("status-toggle");
            apply_compile_mode_css(&btn, config.auto_compile);

            // Beside the compile buttons in the header — it says what those
            // buttons will do, so it belongs with them rather than at the far
            // end of the status bar.
            compile_mode_slot.append(&btn);

            let auto_cm = auto_compile.clone();
            let cfg_cm = current_config.clone();
            let cm_lbl = compile_mode_label.clone();
            btn.connect_clicked(move |b| {
                let new_auto = !*auto_cm.borrow();
                *auto_cm.borrow_mut() = new_auto;
                cm_lbl.set_text(compile_mode_label_str(new_auto));
                apply_compile_mode_css(b, new_auto);
                let mut cfg = cfg_cm.borrow_mut();
                cfg.auto_compile = new_auto;
                let _ = cfg.save();
            });
            btn
        };

        apply_theme(&config.theme);
        super::a11y::apply_comfort(&config.comfort);
        super::a11y::apply_high_contrast(&window, config.high_contrast);
        {
            // Follow the system's own high-contrast preference as it changes.
            let (w, cfg) = (window.clone(), current_config.clone());
            adw::StyleManager::default().connect_high_contrast_notify(move |_| {
                super::a11y::apply_high_contrast(&w, cfg.borrow().high_contrast);
            });
        }
        let editor_for_dark = editor_pane.clone();
        let window_for_dark = window.clone();
        // Zerkalo's own fixed teal/amber identity colors (fond-accent-*,
        // compile-mode-*) are literal hex, deliberately not @accent_color —
        // but a single fixed value still can't be both dark enough to read
        // on a light background and light enough to read on a dark one. This
        // toggles which of the two variants styles.rs's CSS uses for them;
        // set once for the window's starting scheme, then again on every
        // later change.
        let apply_dark_accents = {
            let window = window_for_dark.clone();
            move |dark: bool| {
                if dark {
                    window.add_css_class("fond-dark-accents");
                } else {
                    window.remove_css_class("fond-dark-accents");
                }
            }
        };
        apply_dark_accents(adw::StyleManager::default().is_dark());
        adw::StyleManager::default().connect_dark_notify(move |mgr| {
            editor_for_dark.apply_style_scheme(mgr.is_dark());
            apply_dark_accents(mgr.is_dark());
        });

        let bib_manager = bib_manager::BibManager::new(
            editor_pane.clone(),
            citation_panel.clone(),
            ref_manager.clone(),
            preview_pane.clone(),
            current_config.clone(),
            project_root.clone(),
        );
        {
            let (preview, auto) = (preview_pane.clone(), auto_compile.clone());
            bib_manager.connect_changed(move || {
                if *auto.borrow() {
                    preview.trigger_compile();
                }
            });
        }
        let auto_detected_bib = wire_citations(&CitationCtx {
            window: window.clone(),
            editor_pane: editor_pane.clone(),
            citation_panel: citation_panel.clone(),
            ref_manager: ref_manager.clone(),
            current_config: current_config.clone(),
            project_root: project_root.clone(),
            bib_manager: bib_manager.clone(),
            effective_cv_elements: effective_cv_elements.clone(),
        });
        // ── Sidebar toggle (item 1) ─────────────────────────────────────────
        // (left_paned is set up in the layout section below; we capture it via Rc)
        let focus_active: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));
        let preview_vis_holder: Rc<RefCell<Option<GtkBox>>> = Rc::new(RefCell::new(None));
        let sidebar_visible: Rc<RefCell<bool>> = Rc::new(RefCell::new(true));
        let sidebar_visible_c = sidebar_visible.clone();
        // left_paned_ref set after layout — closure reads it through the Rc
        let left_paned_holder: Rc<RefCell<Option<GtkBox>>> = Rc::new(RefCell::new(None));
        let lpane_for_btn = left_paned_holder.clone();
        sidebar_btn.connect_clicked(move |_| {
            let mut v = sidebar_visible_c.borrow_mut();
            *v = !*v;
            if let Some(lp) = lpane_for_btn.borrow().as_ref() {
                lp.set_visible(*v);
            }
        });

        // ── Focus mode toggle — status bar button, dims sidebar, hides preview
        {
            let focus_active_c = focus_active.clone();
            let preview_vis_for_focus = preview_vis_holder.clone();
            let window_for_focus = window.clone();
            let editor_for_focus = editor_pane.clone();
            editor_pane.set_on_focus_toggle(move |focused| {
                *focus_active_c.borrow_mut() = focused;
                if focused {
                    window_for_focus.add_css_class("zen-writing");
                } else {
                    window_for_focus.remove_css_class("zen-writing");
                }
                editor_for_focus.set_zen_width(focused);
                if let Some(pc) = preview_vis_for_focus.borrow().as_ref() {
                    pc.set_visible(!focused);
                }
            });
        }

        let what_things_do_action: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let take_tour_action: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let menu_ctx = MenuCtx {
            window: window.clone(),
            editor_pane: editor_pane.clone(),
            preview_pane: preview_pane.clone(),
            error_panel: error_panel.clone(),
            citation_panel: citation_panel.clone(),
            dep_graph: dep_graph.clone(),
            ref_manager: ref_manager.clone(),
            toast_overlay: toast_overlay.clone(),
            current_config: current_config.clone(),
            project_root: project_root.clone(),
            writing_log: writing_log.clone(),
            menu_popover: menu_popover.clone(),
            auto_compile: auto_compile.clone(),
            debounce_ms: debounce_ms.clone(),
            compile_mode_btn: compile_mode_btn.clone(),
            compile_mode_label: compile_mode_label.clone(),
            effective_cv_elements: effective_cv_elements.clone(),
            bib_manager: bib_manager.clone(),
            effective_bib: effective_bib.clone(),
            auto_detected_bib: auto_detected_bib.clone(),
            print_header_btn: print_header_btn.clone(),
            sync_btn: sync_btn.clone(),
            sync_badge: sync_badge.clone(),
            what_things_do_action: what_things_do_action.clone(),
            take_tour_action: take_tour_action.clone(),
            library_window: library_window.clone(),
            get_latest_btn: menus.menu_get_latest_item.clone(),
        };

        wire_app_menus(&menu_ctx, &menus);
        // ── Menu: Import (picker dialog) ───────────────────────────────────

        // ── Citation panel: "Skrizhal" button launches the actual app ────────
        {
            let toast_for_skrizhal = toast_overlay.clone();
            citation_panel.set_on_open_skrizhal(move || {
                let installed = crate::git_sync::host_command("flatpak")
                    .args(["info", "io.github.calstfrancis.Skrizhal"])
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false);
                if !installed {
                    toast_for_skrizhal.say(adw::Toast::new(
                        "Skrizhal isn't installed — see calstfrancis.github.io/flatpak",
                    ));
                    return;
                }
                let result = crate::git_sync::host_command("flatpak")
                    .args(["run", "io.github.calstfrancis.Skrizhal"])
                    .spawn();
                if let Err(e) = result {
                    tracing::warn!("Couldn't launch Skrizhal: {e}");
                    toast_for_skrizhal.say(adw::Toast::new("Couldn't open Skrizhal"));
                }
            });
        }

        // ── Citation panel: "K" button launches Kartoteka ─────────────────

        {
            let toast_for_kartoteka = toast_overlay.clone();
            citation_panel.set_on_open_kartoteka(move || {
                let installed = crate::git_sync::host_command("flatpak")
                    .args(["info", "io.github.calstfrancis.Kartoteka"])
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false);
                if !installed {
                    toast_for_kartoteka.say(adw::Toast::new(
                        "Kartoteka isn't installed — see calstfrancis.github.io/flatpak",
                    ));
                    return;
                }
                // Kartoteka is single-instance (default GApplication flags), so this either
                // launches a fresh process or activates the existing one over D-Bus.
                let result = crate::git_sync::host_command("flatpak")
                    .args(["run", "io.github.calstfrancis.Kartoteka"])
                    .spawn();
                if let Err(e) = result {
                    tracing::warn!("Couldn't launch Kartoteka: {e}");
                    toast_for_kartoteka.say(adw::Toast::new("Couldn't open Kartoteka"));
                }
            });
        }

        let window_for_import = window.clone();
        let editor_for_import = editor_pane.clone();
        let menu_popover_for_import = menu_popover.clone();
        let work_dir_for_import = project_root.clone();
        let config_for_import = current_config.clone();
        let toast_overlay_for_import = toast_overlay.clone();
        let pdf_item_for_dlg = menus.menu_import_pdf_item.clone();
        menus.menu_import_item.connect_clicked(move |_| {
            menu_popover_for_import.popdown();

            let dlg = adw::Window::new();
            dlg.set_title(Some("Import"));
            dlg.set_default_width(280);
            dlg.set_modal(true);
            dlg.set_transient_for(Some(&window_for_import));
            dlg.set_deletable(true);

            let header_dlg = adw::HeaderBar::new();
            header_dlg.add_css_class("fond-chrome");
            let title_lbl = gtk4::Label::new(Some("Import"));
            title_lbl.add_css_class("heading");
            header_dlg.set_title_widget(Some(&title_lbl));

            let row_box = GtkBox::new(Orientation::Vertical, 0);
            row_box.set_margin_top(8);
            row_box.set_margin_bottom(8);

            let make_row = |icon: &str, label: &str| -> adw::ActionRow {
                let row = adw::ActionRow::new();
                row.set_title(label);
                row.set_activatable(true);
                row.add_prefix(&gtk4::Image::from_icon_name(icon));
                row.add_suffix(&gtk4::Image::from_icon_name("go-next-symbolic"));
                row
            };

            let group = adw::PreferencesGroup::new();
            group.set_margin_start(12);
            group.set_margin_end(12);

            // One row per pandoc-based format, all routed through import_via_pandoc.
            for fmt in IMPORT_FORMATS {
                let row = make_row(fmt.icon, fmt.label);
                group.add(&row);
                let dlg_c = dlg.clone();
                let win_c = window_for_import.clone();
                let ep_c = editor_for_import.clone();
                let work_dir_c = work_dir_for_import.clone();
                let cfg_c = config_for_import.clone();
                let toast_c = toast_overlay_for_import.clone();
                row.connect_activated(move |_| {
                    dlg_c.close();
                    import_via_pandoc(&win_c, &ep_c, &work_dir_c, &cfg_c, &toast_c, fmt);
                });
            }

            let pdf_row = make_row("application-pdf-symbolic", "PDF (.pdf)");
            group.add(&pdf_row);
            row_box.append(&group);

            let folder_group = adw::PreferencesGroup::new();
            folder_group.set_margin_start(12);
            folder_group.set_margin_end(12);
            folder_group.set_margin_top(4);
            let folder_row = make_row("folder-symbolic", "Import folder…");
            folder_group.add(&folder_row);
            let paste_row = make_row("edit-paste-symbolic", "Paste as document…");
            folder_group.add(&paste_row);
            row_box.append(&folder_group);
            {
                let dlg_c = dlg.clone();
                let win_c = window_for_import.clone();
                let ep_c = editor_for_import.clone();
                let work_dir_c = work_dir_for_import.clone();
                let cfg_c = config_for_import.clone();
                let toast_c = toast_overlay_for_import.clone();
                folder_row.connect_activated(move |_| {
                    dlg_c.close();
                    import_folder_via_pandoc(&win_c, &ep_c, &work_dir_c, &cfg_c, &toast_c);
                });
            }
            {
                let dlg_c = dlg.clone();
                let win_c = window_for_import.clone();
                let ep_c = editor_for_import.clone();
                let work_dir_c = work_dir_for_import.clone();
                let cfg_c = config_for_import.clone();
                let toast_c = toast_overlay_for_import.clone();
                paste_row.connect_activated(move |_| {
                    dlg_c.close();
                    paste_as_document(&win_c, &ep_c, &work_dir_c, &cfg_c, &toast_c);
                });
            }

            // History icon button in the header, opening a read-only list of
            // past import attempts.
            let history_btn = Button::from_icon_name("document-open-recent-symbolic");
            history_btn.add_css_class("flat");
            history_btn.set_tooltip_text(Some("Import history"));
            history_btn.update_property(&[gtk4::accessible::Property::Label("Import history")]);
            header_dlg.pack_end(&history_btn);
            {
                let win_c = window_for_import.clone();
                let ep_c = editor_for_import.clone();
                let work_dir_c = work_dir_for_import.clone();
                let cfg_c = config_for_import.clone();
                let toast_c = toast_overlay_for_import.clone();
                let dlg_c = dlg.clone();
                history_btn.connect_clicked(move |_| {
                    dlg_c.close();
                    show_import_history_dialog(&win_c, &ep_c, &work_dir_c, &cfg_c, &toast_c);
                });
            }

            let vbox = GtkBox::new(Orientation::Vertical, 0);
            vbox.append(&header_dlg);
            vbox.append(&row_box);
            dlg.set_content(Some(&vbox));

            // PDF import uses a different pipeline (pdftotext, no structure to
            // preserve), so it stays as its own forward-clicked hidden button.
            let pdf_trigger = pdf_item_for_dlg.clone();
            let dlg_c = dlg.clone();
            pdf_row.connect_activated(move |_| {
                dlg_c.close();
                pdf_trigger.emit_clicked();
            });

            dlg.present();
        });

        wire_document_menus(&menu_ctx, &menus);

        // Rows that act on the active document go insensitive when there isn't
        // one, rather than being clickable and silently doing nothing. Computed
        // when the popover opens so it needs no per-tab signal plumbing.
        {
            let document_rows = [
                menus.menu_reapply_template_item.clone(),
                menus.menu_repair_markers_item.clone(),
                menus.menu_tidy_refs_item.clone(),
                menus.menu_scripture_index_item.clone(),
                menus.menu_hand_in_check_item.clone(),
                menus.menu_save_item.clone(),
                menus.menu_save_as_item.clone(),
                menus.menu_snapshots_item.clone(),
                menus.menu_history_item.clone(),
                menus.menu_export_web_item.clone(),
            ];
            let editor_for_rows = editor_pane.clone();
            menu_popover.connect_show(move |_| {
                let has_doc = editor_for_rows.get_active_path().is_some();
                for row in &document_rows {
                    row.set_sensitive(has_doc);
                }
            });
        }
        // ── Multi-file root: configured root persists across tab switches ─────
        let configured_root: Rc<RefCell<Option<PathBuf>>> =
            Rc::new(RefCell::new(proj_cfg.root_file.as_ref().and_then(|r| {
                crate::project_model::resolve_root_file(&project_root, r)
            })));
        // Project mode is OFF by default; only use configured_root when it is ON.
        // Shared with the project toggle below.
        let proj_mode_active: Rc<std::cell::Cell<bool>> = Rc::new(std::cell::Cell::new(false));
        // Outline panel's "whole project" toggle — independent of proj_mode_active
        // above (that one is about which file compiles; this one is about which
        // files feed the outline/word-count panel). Off by default.
        let outline_manuscript_mode: Rc<std::cell::Cell<bool>> =
            Rc::new(std::cell::Cell::new(false));

        // ── Debounced compile + outline update + LSP ────────────────────────

        let preview_for_change = preview_pane.clone();
        let editor_for_change = editor_pane.clone();
        let debounce_for_change = debounce_ms.clone();
        let auto_compile_for_change = auto_compile.clone();
        let outline_for_change = outline_panel.clone();
        let comments_for_change = comments_panel.clone();
        let refs_for_change = ref_manager.clone();
        let bib_for_change = bib_manager.clone();
        let lsp_for_change = lsp_client.clone();
        let configured_root_for_change = configured_root.clone();
        let project_root_for_change = project_root.clone();
        let outline_manuscript_mode_for_change = outline_manuscript_mode.clone();
        let last_edit_for_change = last_edit_instant.clone();
        // The "last time" line above the text; goes at the first real edit.
        let resume_bar = super::resume_bar::ResumeBar::new();
        let resume_shown_at: Rc<Cell<Option<std::time::Instant>>> = Rc::new(Cell::new(None));
        let resume_bar_for_change = resume_bar.clone();
        let resume_shown_for_change = resume_shown_at.clone();
        let gen: Rc<RefCell<u64>> = Rc::new(RefCell::new(0));
        let gen2 = gen.clone();
        let editor_pane_for_delta = editor_pane.clone();
        let editor_pane_for_bib = editor_pane.clone();
        editor_pane.set_on_change(move || {
            // Opening a document can itself report a change; only an edit
            // that comes after the line has been up a moment dismisses it.
            if resume_shown_for_change
                .get()
                .is_some_and(|t| t.elapsed() > Duration::from_millis(800))
            {
                resume_bar_for_change.hide();
                resume_shown_for_change.set(None);
            }
            // While the citation popup is open, suppress compile and LSP updates —
            // partial @keys cause spurious errors and make typing difficult.
            if editor_pane_for_bib.is_bib_active() {
                return;
            }
            *last_edit_for_change.borrow_mut() = Some(std::time::Instant::now());
            *gen2.borrow_mut() += 1;
            let my_gen = *gen2.borrow();
            let preview = preview_for_change.clone();
            let editor = editor_for_change.clone();
            let gen3 = gen2.clone();
            let auto = auto_compile_for_change.clone();
            let outline = outline_for_change.clone();
            let comments = comments_for_change.clone();
            let refs = refs_for_change.clone();
            let bib = bib_for_change.clone();
            let lsp = lsp_for_change.clone();
            let configured_root = configured_root_for_change.clone();
            let project_root_inner = project_root_for_change.clone();
            let outline_manuscript_mode = outline_manuscript_mode_for_change.clone();
            let delay = Duration::from_millis(*debounce_for_change.borrow());
            let pane_for_delta = editor_pane_for_delta.clone();
            glib::timeout_add_local(delay, move || {
                if *gen3.borrow() == my_gen {
                    pane_for_delta.set_session_delta(pane_for_delta.get_active_session_delta());
                    let should_compile = *auto.borrow();
                    let active = editor.get_active_path().zip(editor.get_active_content());
                    if should_compile {
                        if let Some((path, content)) = &active {
                            preview.set_buffer_snapshot(path.clone(), content.clone());
                            preview.set_root_file(path.clone());
                        }
                        preview.trigger_compile();
                    }
                    if let Some((path, content)) = &active {
                        if outline_manuscript_mode.get() {
                            // Reading every included file is disk work: keep it
                            // off the keystroke path.
                            let root = configured_root
                                .borrow()
                                .clone()
                                .unwrap_or_else(|| path.clone());
                            let project_root_bg = project_root_inner.to_path_buf();
                            let outline = outline.clone();
                            glib::spawn_future_local(async move {
                                if let Ok(files) = gtk4::gio::spawn_blocking(move || {
                                    crate::project::manuscript_files(&root, &project_root_bg)
                                })
                                .await
                                {
                                    outline.update_project(files);
                                }
                            });
                        } else {
                            outline.update(content, path);
                        }
                        comments.update(path, content);
                        bib.refresh(Some((path, content)));
                        refs.update_used_keys(content, path);
                        bib.set_cited(refs.used());
                    }
                    if let Some(client) = lsp.borrow_mut().as_mut() {
                        if let Some((path, content)) = &active {
                            let version = SystemTime::now()
                                .duration_since(SystemTime::UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_millis() as i64;
                            client.did_change(path, content, version);
                        }
                    }
                }
                glib::ControlFlow::Break
            });
        });

        // ── Outline panel: whole-project toggle ─────────────────────────────
        {
            let outline_for_toggle = outline_panel.clone();
            let editor_for_toggle = editor_pane.clone();
            let configured_root_for_toggle = configured_root.clone();
            let project_root_for_toggle = project_root.clone();
            let outline_manuscript_mode_for_toggle = outline_manuscript_mode.clone();
            outline_panel.set_on_project_mode(move |active| {
                outline_manuscript_mode_for_toggle.set(active);
                if active {
                    let root = editor_for_toggle
                        .get_active_path()
                        .map(|path| configured_root_for_toggle.borrow().clone().unwrap_or(path));
                    if let Some(root) = root {
                        outline_for_toggle.update_project(crate::project::manuscript_files(
                            &root,
                            &project_root_for_toggle,
                        ));
                    }
                } else if let (Some(path), Some(content)) = (
                    editor_for_toggle.get_active_path(),
                    editor_for_toggle.get_active_content(),
                ) {
                    outline_for_toggle.update(&content, &path);
                }
            });
        }

        // ── Comments panel: jump + anchor requests ───────────────────────────
        {
            let editor_for_jump = editor_pane.clone();
            comments_panel.set_on_jump(move |line| {
                if let Some(path) = editor_for_jump.get_active_path() {
                    editor_for_jump.jump_to_line(&path, line);
                }
            });
        }
        {
            let editor_for_anchor = editor_pane.clone();
            comments_panel.set_on_request_anchor(move || {
                // A direct, on-demand query rather than a cached value kept
                // by `set_on_cursor_moved` — that callback is deliberately
                // keyboard-movement-only (see its own call site: firing it on
                // mouse clicks used to jump the *preview* pane on every click,
                // which is why it was restricted), but clicking to position
                // the cursor before adding a comment is the more natural flow
                // for this feature, not keyboard navigation. Verified by a
                // headless click-then-add test that failed with the cached
                // approach and passed with this one.
                let (Some(path), Some(content)) = (
                    editor_for_anchor.get_active_path(),
                    editor_for_anchor.get_active_content(),
                ) else {
                    return (1, String::new());
                };
                let offset = editor_for_anchor
                    .get_cursor_positions()
                    .get(&path)
                    .copied()
                    .unwrap_or(0)
                    .max(0) as usize;
                let line = content.chars().take(offset).filter(|c| *c == '\n').count() as u32 + 1;
                let snippet = content
                    .lines()
                    .nth((line - 1) as usize)
                    .unwrap_or("")
                    .to_string();
                (line, snippet)
            });
        }
        {
            let editor_for_suggestion = editor_pane.clone();
            comments_panel.set_on_apply_suggestion(move |line, text| {
                editor_for_suggestion.remove_text_at_line(line, &text);
            });
        }

        // ── Outline + title: update on tab switch ──────────────────────────

        let outline_for_switch = outline_panel.clone();
        let comments_for_switch = comments_panel.clone();
        let refs_for_switch = ref_manager.clone();
        let bib_for_switch = bib_manager.clone();
        let dep_graph_for_switch = dep_graph.clone();
        let title_widget_for_switch = file_title_widget.clone();
        let preview_for_switch = preview_pane.clone();
        let style_btn_for_switch = style_btn.clone();
        let editor_pane_for_switch_delta = editor_pane.clone();
        let cs_stack = gtk4::Stack::new();
        cs_stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
        let cs_stack_for_switch = cs_stack.clone();
        let cs_stack_for_open = cs_stack.clone();
        let style_btn_for_cv_switch = style_btn.clone();
        let style_btn_for_cv_open = style_btn.clone();

        let editor_pane_cv_switch = editor_pane.clone();
        let citation_panel_for_switch = citation_panel.clone();
        let configured_root_for_switch = configured_root.clone();
        let proj_mode_for_switch = proj_mode_active.clone();
        let problems_for_switch = problems.clone();
        let outline_manuscript_mode_for_switch = outline_manuscript_mode.clone();
        // Track per-file content hashes so tab switches don't recompile unchanged files.
        let switch_hash_map: Rc<RefCell<std::collections::HashMap<std::path::PathBuf, u64>>> =
            Rc::new(RefCell::new(std::collections::HashMap::new()));
        editor_pane.set_on_page_switch(move |content, path| {
            autosave_now(&editor_pane_for_switch_delta);
            let delta = editor_pane_for_switch_delta.get_active_session_delta();
            editor_pane_for_switch_delta.set_session_delta(delta);
            // Whole-project outline mode already covers every file; a tab switch
            // doesn't change that set, so leave it as-is rather than collapsing
            // back to a single-file view.
            if !outline_manuscript_mode_for_switch.get() {
                outline_for_switch.update(&content, &path);
            }
            comments_for_switch.update(&path, &content);
            bib_for_switch.refresh(Some((&path, &content)));
            refs_for_switch.update_used_keys(&content, &path);
            bib_for_switch.set_cited(refs_for_switch.used());
            dep_graph_for_switch.refresh(Some(&path));
            // Only recompile if the content has changed since the last compile for this file.
            let content_hash = {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                content.hash(&mut h);
                h.finish()
            };
            let prev_hash = switch_hash_map.borrow().get(&path).copied();
            let needs_compile = prev_hash != Some(content_hash);
            switch_hash_map
                .borrow_mut()
                .insert(path.clone(), content_hash);
            preview_for_switch.set_buffer_snapshot(path.clone(), content.clone());
            // Only use configured root when project mode is actively ON; otherwise
            // always compile the active file so the preview matches the editor.
            let root_for_compile = if proj_mode_for_switch.get() {
                configured_root_for_switch
                    .borrow()
                    .clone()
                    .unwrap_or_else(|| path.clone())
            } else {
                path.clone()
            };
            preview_for_switch.set_root_file(root_for_compile.clone());
            problems_for_switch.set_lsp_scope(Some(&root_for_compile), Some(&path));
            if needs_compile {
                preview_for_switch.trigger_compile();
            }
            let title = extract_doc_title(&content)
                .or_else(|| {
                    path.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.strip_suffix(".typ").unwrap_or(n).to_string())
                })
                .unwrap_or_default();
            title_widget_for_switch.set_title(&title);
            crate::porog_status::active(&path, &title);
            // Show root breadcrumb only when project mode is on and root differs
            if proj_mode_for_switch.get() {
                if let Some(ref root_path) = *configured_root_for_switch.borrow() {
                    if root_path != &path {
                        let root_name = root_path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("root");
                        let active_name =
                            path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                        title_widget_for_switch
                            .set_subtitle(&format!("{root_name} › {active_name}"));
                    } else {
                        title_widget_for_switch.set_subtitle("");
                    }
                } else {
                    title_widget_for_switch.set_subtitle("");
                }
            } else {
                title_widget_for_switch.set_subtitle("");
            }
            let is_cv = super::template_dialog::parse_doc_kind(&content)
                .map(|k| k == "cv")
                .unwrap_or(false);
            editor_pane_cv_switch.set_cv_mode(is_cv);
            citation_panel_for_switch.set_cv_mode(is_cv);
            if is_cv {
                editor_pane_cv_switch.update_cv_style_label(&content);
            }
            style_btn_for_cv_switch.set_visible(!is_cv);
            cs_stack_for_switch.set_visible_child_name(if is_cv { "cv" } else { "normal" });
            let style_name = super::template_dialog::parse_style_key(&content)
                .and_then(|key| super::template_dialog::style_name_for_key(&key))
                .unwrap_or("Style");
            style_btn_for_switch.set_label(style_name);
            // Same refresh the open handler does: without it the format bar
            // keeps showing the previous tab's font and size, so the picker
            // reads as if this document were already set that way.
            editor_pane_cv_switch.set_doc_font_label(
                &super::template_dialog::parse_font(&content).unwrap_or_else(|| "font".into()),
            );
            editor_pane_cv_switch.set_doc_size_label(
                &super::template_dialog::parse_font_size(&content).unwrap_or_else(|| "size".into()),
            );
            editor_pane_cv_switch
                .set_doc_spacing_label(&super::template_dialog::spacing_label(&content));
        });

        // ── Modified / autosave indicator ──────────────────────────────────────
        {
            let title_for_modified = file_title_widget.clone();
            editor_pane.set_on_modified_changed(move |modified| {
                if modified {
                    title_for_modified.set_subtitle("Modified");
                } else {
                    title_for_modified.set_subtitle("Saved");
                    let tw = title_for_modified.clone();
                    glib::timeout_add_local_once(std::time::Duration::from_secs(2), move || {
                        tw.set_subtitle("");
                    });
                }
            });
        }

        // ── LSP: did_open + recent tracking + auto-save recovery ────────────

        let lsp_for_open = lsp_client.clone();
        let current_config_for_open = current_config.clone();
        // Recovery queue: at most one dialog on screen at a time. Each dialog's
        // response handler calls show_next to pop and show the next item.
        let recovery_queue: Rc<RefCell<std::collections::VecDeque<(PathBuf, String, String)>>> =
            Rc::new(RefCell::new(std::collections::VecDeque::new()));
        let show_next_recovery: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        {
            let queue = recovery_queue.clone();
            let show_next_weak = Rc::downgrade(&show_next_recovery);
            let win = window.clone();
            let ep = editor_pane.clone();
            let root_for_recovery = project_root.clone();
            *show_next_recovery.borrow_mut() = Some(Box::new(move || {
                let next = queue.borrow_mut().pop_front();
                if let Some((path, content, ts)) = next {
                    let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
                    let what = crate::recover::describe_changes(&content, &on_disk);
                    let dlg = adw::MessageDialog::new(
                        Some(&win),
                        Some("Unsaved writing found"),
                        Some(&format!(
                            "Zerkalo kept a copy of what you were typing at {ts}, newer than the last save.\n\
                             If you restore it: {what}\n\
                             Either way, the saved text stays in Recover\u{2026}."
                        )),
                    );
                    // Whichever is chosen, the text on disk is kept as a saved version first.
                    crate::ui::snapshot_dialog::save_snapshot(&root_for_recovery, &path, &on_disk);
                    let win_for_calm = win.clone();
                    dlg.add_response("discard", "Don't restore");
                    dlg.add_response("restore", "Restore it");
                    dlg.set_response_appearance("restore", adw::ResponseAppearance::Suggested);
                    dlg.set_default_response(Some("restore"));
                    let ep_c = ep.clone();
                    let path_c = path.clone();
                    let sn = show_next_weak.clone();
                    dlg.connect_response(None, move |_, resp| {
                        if resp == "restore" {
                            ep_c.set_content(&path_c, &content);
                        }
                        crate::auto_save::clear(&path_c);
                        if let Some(f) = sn.upgrade() {
                            if let Some(cb) = f.borrow().as_ref() {
                                cb();
                            }
                        }
                    });
                    super::calm::when_calm(&win_for_calm, move || dlg.present());
                }
            }));
        }
        let recovery_queue_for_open = recovery_queue.clone();
        let show_next_for_open = show_next_recovery.clone();
        let style_btn_for_open = style_btn.clone();
        let file_start_words_for_open = file_start_words.clone();
        let title_widget_for_open = file_title_widget.clone();
        let ep_for_open = editor_pane.clone();
        let ep_cv_for_open = editor_pane.clone();
        let citation_panel_for_open = citation_panel.clone();
        let preview_for_scope = preview_pane.clone();
        let problems_for_open = problems.clone();
        let resume_bar_for_open = resume_bar.clone();
        let resume_shown_for_open = resume_shown_at.clone();
        let log_for_open = writing_log.clone();
        let cfg_for_resume = current_config.clone();
        editor_pane.set_on_file_opened(move |path, content| {
            {
                let comfort = cfg_for_resume.borrow().comfort.clone();
                let mut parts: Vec<String> = Vec::new();
                if comfort.where_you_left_off {
                    parts.extend(crate::resume::last_time_line(
                        &path,
                        &log_for_open.borrow(),
                        chrono::Local::now(),
                    ));
                }
                if comfort.notes_for_next_time {
                    let note = crate::resume::load_note(&path);
                    if !note.is_empty() {
                        parts.push(format!("Your note: {note}"));
                    }
                }
                if parts.is_empty() {
                    resume_bar_for_open.hide();
                } else {
                    resume_bar_for_open.show(&parts.join("  \u{2022}  "));
                    resume_shown_for_open.set(Some(std::time::Instant::now()));
                }
            }
            // Track initial word count for this file (first open only)
            let mut starts = file_start_words_for_open.borrow_mut();
            if !starts.contains_key(&path) {
                starts.insert(path.clone(), count_words(&content));
            }
            drop(starts);
            if let Some(client) = lsp_for_open.borrow_mut().as_mut() {
                client.did_open(&path, &content);
            }
            problems_for_open
                .set_lsp_scope(preview_for_scope.root_file_path().as_deref(), Some(&path));
            let is_cv = super::template_dialog::parse_doc_kind(&content)
                .map(|k| k == "cv")
                .unwrap_or(false);
            ep_cv_for_open.set_cv_mode(is_cv);
            citation_panel_for_open.set_cv_mode(is_cv);
            if is_cv {
                ep_cv_for_open.update_cv_style_label(&content);
            }
            style_btn_for_cv_open.set_visible(!is_cv);
            cs_stack_for_open.set_visible_child_name(if is_cv { "cv" } else { "normal" });
            let style_name = super::template_dialog::parse_style_key(&content)
                .and_then(|key| super::template_dialog::style_name_for_key(&key))
                .unwrap_or("Style");
            style_btn_for_open.set_label(style_name);
            ep_for_open.set_doc_font_label(
                &super::template_dialog::parse_font(&content).unwrap_or_else(|| "font".into()),
            );
            ep_for_open.set_doc_size_label(
                &super::template_dialog::parse_font_size(&content).unwrap_or_else(|| "size".into()),
            );
            ep_for_open.set_doc_spacing_label(&super::template_dialog::spacing_label(&content));
            let title = extract_doc_title(&content)
                .or_else(|| {
                    path.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.strip_suffix(".typ").unwrap_or(n).to_string())
                })
                .unwrap_or_default();
            title_widget_for_open.set_title(&title);
            crate::porog_status::active(&path, &title);
            let mut cfg = current_config_for_open.borrow_mut();
            cfg.push_recent(path.clone());
            let _ = cfg.save();

            // Auto-save recovery check — queue to avoid stacking dialogs during session restore
            if let Some((recovered, save_time)) = crate::auto_save::find_recovery(&path) {
                let ts = chrono::DateTime::<chrono::Local>::from(save_time)
                    .format("%Y-%m-%d %H:%M")
                    .to_string();
                let was_empty = recovery_queue_for_open.borrow().is_empty();
                recovery_queue_for_open
                    .borrow_mut()
                    .push_back((path.clone(), recovered, ts));
                if was_empty {
                    if let Some(f) = show_next_for_open.borrow().as_ref() {
                        f();
                    }
                }
            }
        });

        // ── LSP: request completions when # trigger fires ────────────────────

        let last_completion_request: Rc<RefCell<Option<u64>>> = Rc::new(RefCell::new(None));

        let lsp_for_comp = lsp_client.clone();
        let last_req_for_comp = last_completion_request.clone();
        editor_pane.set_on_completion_needed(move |path, line, col| {
            if let Some(client) = lsp_for_comp.borrow_mut().as_mut() {
                let id = client.request_completion(&path, line, col);
                *last_req_for_comp.borrow_mut() = Some(id);
            }
        });

        // ── Compile done callback ────────────────────────────────────────────

        // Quiet pill over the dimmed last-good preview while the document has problems
        let error_banner = Label::new(None);
        error_banner.add_css_class("preview-paused");
        error_banner.set_halign(gtk4::Align::Center);
        error_banner.set_margin_top(6);
        error_banner.set_margin_bottom(2);
        error_banner.set_visible(false);
        // file_tree holder: filled after FileTree is constructed below
        let file_tree_holder: Rc<RefCell<Option<super::file_tree::FileTree>>> =
            Rc::new(RefCell::new(None));

        let compile_progress = gtk4::ProgressBar::new();
        compile_progress.add_css_class("compile-progress");
        compile_progress.set_pulse_step(0.08);
        let compile_rev = gtk4::Revealer::new();
        compile_rev.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
        compile_rev.set_transition_duration(120);
        compile_rev.set_child(Some(&compile_progress));
        compile_rev.set_reveal_child(false);

        let error_panel_for_compile = error_panel.clone();
        let editor_for_diag = editor_pane.clone();
        let root_for_compile = project_root.clone();
        let popout_pane_for_compile = popout_pane.clone();
        let dep_graph_for_compile = dep_graph.clone();
        let problems_for_compile = problems.clone();
        let last_working = LastWorking::default();
        let last_working_for_compile = last_working.clone();
        let error_banner_lbl_for_compile = error_banner.clone();
        let preview_for_compile = preview_pane.clone();
        let problem_gen_for_compile: Rc<Cell<u64>> = Rc::new(Cell::new(0));
        let _file_tree_holder_for_compile = file_tree_holder.clone();
        let has_errors_for_compile = has_compile_errors.clone();

        let compile_rev_for_start = compile_rev.clone();
        let compile_bar_for_start = compile_progress.clone();
        let compile_btn_for_start = compile_btn.clone();
        // Holds the active pulse timer so we can cancel it before starting a new one.
        let pulse_timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));
        // A preview that updates in under a moment shows nothing at all; only a
        // slower one gets the progress bar and the gently pulsing button, so
        // typing never makes the screen flicker.
        let compile_epoch: Rc<std::cell::Cell<u32>> = Rc::new(std::cell::Cell::new(0));
        let epoch_for_start = compile_epoch.clone();
        preview_pane.set_on_compile_start(move || {
            let mine = epoch_for_start.get().wrapping_add(1);
            epoch_for_start.set(mine);
            let (epoch, btn, rev_c, bar_c, slot_c) = (
                epoch_for_start.clone(),
                compile_btn_for_start.clone(),
                compile_rev_for_start.clone(),
                compile_bar_for_start.clone(),
                pulse_timer.clone(),
            );
            glib::timeout_add_local_once(Duration::from_millis(900), move || {
                if epoch.get() != mine {
                    return;
                }
                if !super::a11y::reduced_motion() {
                    btn.add_css_class("compiling-pulse");
                }
                rev_c.set_reveal_child(true);
                if let Some(id) = slot_c.borrow_mut().take() {
                    id.remove();
                }
                if super::a11y::reduced_motion() {
                    // A still strip says "working" without moving.
                    bar_c.set_fraction(0.5);
                    return;
                }
                let (bar, rev, timer_slot) = (bar_c.clone(), rev_c.clone(), slot_c.clone());
                let id = glib::timeout_add_local(Duration::from_millis(80), move || {
                    if rev.reveals_child() {
                        bar.pulse();
                        glib::ControlFlow::Continue
                    } else {
                        *timer_slot.borrow_mut() = None;
                        glib::ControlFlow::Break
                    }
                });
                *slot_c.borrow_mut() = Some(id);
            });
        });

        let compile_rev_for_cancel = compile_rev.clone();
        let compile_btn_for_cancel = compile_btn.clone();
        let epoch_for_cancel = compile_epoch.clone();
        preview_pane.set_on_compile_cancelled(move || {
            epoch_for_cancel.set(epoch_for_cancel.get().wrapping_add(1));
            compile_btn_for_cancel.remove_css_class("compiling-pulse");
            compile_rev_for_cancel.set_reveal_child(false);
        });

        let compile_rev_for_done = compile_rev.clone();
        let compile_btn_for_done = compile_btn.clone();
        let epoch_for_done = compile_epoch.clone();
        preview_pane.set_on_compile_done(move |result, warnings| {
            epoch_for_done.set(epoch_for_done.get().wrapping_add(1));
            compile_btn_for_done.remove_css_class("compiling-pulse");
            compile_rev_for_done.set_reveal_child(false);
            problem_gen_for_compile.set(problem_gen_for_compile.get() + 1);
            // Includes may have changed since the scope was last drawn.
            problems_for_compile.set_lsp_scope(
                preview_for_compile.root_file_path().as_deref(),
                editor_for_diag.get_active_path().as_deref(),
            );
            match &result {
                None => {
                    *has_errors_for_compile.borrow_mut() = false;
                    error_banner_lbl_for_compile.set_visible(false);
                    preview_for_compile.set_stale(false);
                    last_working_for_compile.record(preview_for_compile.compiled_texts());
                    // A clean compile can still have warnings — deprecations,
                    // unused imports. They are quiet notes: counted in the status
                    // bar and listed in the panel on request, never opened by
                    // themselves, and never a banner, toast or title change.
                    let warns = if warnings.is_empty() {
                        Vec::new()
                    } else {
                        parse_typst_errors(&warnings, &root_for_compile)
                    };
                    problems_for_compile.set_compile(warns);
                    error_panel_for_compile.set_build_log(&warnings);
                }
                Some(stderr) => {
                    let errors = parse_typst_errors(stderr, &root_for_compile);
                    let stderr = stderr.clone();
                    let show = {
                        let problems = problems_for_compile.clone();
                        let error_panel = error_panel_for_compile.clone();
                        let pill = error_banner_lbl_for_compile.clone();
                        let preview = preview_for_compile.clone();
                        let has_errors = has_errors_for_compile.clone();
                        move || {
                            *has_errors.borrow_mut() = true;
                            let err_count = errors
                                .iter()
                                .filter(|e| matches!(e.severity, Severity::Error))
                                .count();
                            let paused = err_count.max(1);
                            pill.set_text(&format!(
                                "Preview paused \u{2014} {paused} thing{} to look at",
                                if paused == 1 { "" } else { "s" }
                            ));
                            pill.set_visible(true);
                            preview.set_stale(true);
                            problems.set_compile(errors);
                            error_panel.set_build_log(&stderr);
                        }
                    };
                    let wait = editor_for_diag
                        .since_last_edit()
                        .map(|d| ERROR_GRACE.saturating_sub(d))
                        .unwrap_or_default();
                    if wait.is_zero() {
                        show();
                    } else {
                        let gen = problem_gen_for_compile.clone();
                        let my_gen = gen.get();
                        glib::timeout_add_local_once(wait, move || {
                            if gen.get() == my_gen {
                                show();
                            }
                        });
                    }
                }
            }
            dep_graph_for_compile.refresh(None);
            if let Some(pane) = popout_pane_for_compile.borrow().as_ref() {
                pane.refresh_display();
            }
        });

        let editor_for_jump = editor_pane.clone();
        error_panel.set_on_jump(move |path, line| {
            if let Ok(content) = std::fs::read_to_string(&path) {
                editor_for_jump.open_file(path.clone(), &content);
            }
            editor_for_jump.jump_to_line(&path, line);
        });

        // Export log: toast with saved path
        {
            let toast_for_export = toast_overlay.clone();
            error_panel.set_on_export_done(move |path| {
                let t = adw::Toast::new(&format!("Saved for a helper at {path}"));
                t.set_timeout(4);
                toast_for_export.say(t);
            });
        }

        // "Still stuck?": what changed since the document last compiled cleanly,
        // and a way back to it that Ctrl+Z can undo.
        {
            let editor_now = editor_pane.clone();
            error_panel.set_stuck_source(last_working.clone(), move || editor_now.all_tab_texts());
            let editor = editor_pane.clone();
            let toasts = toast_overlay.clone();
            error_panel.set_on_go_back(move |texts, when| {
                let mut restored = Vec::new();
                for (path, text) in texts {
                    if editor.state_has_file(&path) {
                        editor.set_content(&path, &text);
                        restored.push(path);
                    }
                }
                if restored.is_empty() {
                    return;
                }
                let toast = adw::Toast::new(&format!("Went back to the version from {when}."));
                toast.set_button_label(Some("Undo"));
                let editor = editor.clone();
                toast.connect_button_clicked(move |_| {
                    for path in &restored {
                        editor.undo_in(path);
                    }
                });
                toasts.say(toast);
            });
        }

        // Try-Fix: look up the matching pattern for this error's message and apply
        // its fix at the reported line, via an undoable buffer replace.
        {
            let editor_for_fix = editor_pane.clone();
            {
                let editor_for_src = editor_pane.clone();
                error_panel.set_source_line_provider(move |path, line| {
                    editor_for_src.line_text(path, line)
                });
            }
            let fix_handler: Rc<dyn Fn(DiagMark)> = {
                let editor = editor_for_fix.clone();
                let toasts = toast_overlay.clone();
                Rc::new(move |mark: DiagMark| {
                    // The problem may be in a file that isn't the active tab, or
                    // isn't open at all: fix that file, not whatever is in front.
                    if !editor.state_has_file(&mark.file) {
                        if let Ok(content) = std::fs::read_to_string(&mark.file) {
                            editor.open_file(mark.file.clone(), &content);
                        }
                    }
                    match editor.apply_fix(&mark) {
                        FixOutcome::Fixed => {}
                        FixOutcome::NotApplicable => {
                            toasts.say(adw::Toast::new(
                                "That part of the document has changed, so the fix no longer fits.",
                            ));
                        }
                        FixOutcome::DidNotHelp => {
                            let toast = adw::Toast::new("That didn't fix it.");
                            toast.set_button_label(Some("Undo"));
                            let editor = editor.clone();
                            let file = mark.file.clone();
                            toast.connect_button_clicked(move |_| editor.undo_in(&file));
                            toasts.say(toast);
                        }
                    }
                })
            };
            {
                let handler = fix_handler.clone();
                error_panel.set_on_try_fix(move |mark| handler(mark));
            }
            {
                let handler = fix_handler.clone();
                editor_pane.set_on_fix_request(move |mark| handler(mark));
            }
        }

        let start_tour_after_welcome: Rc<RefCell<Option<Box<dyn FnOnce()>>>> =
            Rc::new(RefCell::new(None));
        wire_startup(&LifecycleCtx {
            window: window.clone(),
            editor_pane: editor_pane.clone(),
            toast_overlay: toast_overlay.clone(),
            current_config: current_config.clone(),
            project_root: project_root.clone(),
            auto_save_idle_ms: auto_save_idle_ms.clone(),
            sync_btn: sync_btn.clone(),
            sync_badge: sync_badge.clone(),
            menu_new_template_item: menus.menu_new_template_item.clone(),
            menu_new_item: menus.menu_new_item.clone(),
            lsp_client: lsp_client.clone(),
            problems: problems.clone(),
            last_completion_request: last_completion_request.clone(),
            last_edit_instant: last_edit_instant.clone(),
            shown_simple_intro: config.shown_simple_intro,
            start_tour_after_welcome: start_tour_after_welcome.clone(),
        });
        // ── Layout ──────────────────────────────────────────────────────────

        // Preview toolbar: linked zoom group + pop-out button (rubric style)
        let zoom_out_btn = Button::from_icon_name("zoom-out-symbolic");
        zoom_out_btn.set_tooltip_text(Some("Zoom out"));
        zoom_out_btn.update_property(&[gtk4::accessible::Property::Label("Zoom out preview")]);

        let zoom_in_btn = Button::from_icon_name("zoom-in-symbolic");
        zoom_in_btn.set_tooltip_text(Some("Zoom in"));
        zoom_in_btn.update_property(&[gtk4::accessible::Property::Label("Zoom in preview")]);

        let fit_width_btn = Button::from_icon_name("zoom-fit-best-symbolic");
        fit_width_btn.set_tooltip_text(Some("Fit page width"));
        fit_width_btn.add_css_class("flat");
        fit_width_btn.update_property(&[gtk4::accessible::Property::Label("Fit page width")]);

        let fit_page_btn = Button::from_icon_name("view-fullscreen-symbolic");
        fit_page_btn.set_tooltip_text(Some("Fit page to window"));
        fit_page_btn.add_css_class("flat");
        fit_page_btn.update_property(&[gtk4::accessible::Property::Label("Fit page to window")]);

        // Zoom buttons as a linked pill (rubric pattern)
        let zoom_box = GtkBox::new(Orientation::Horizontal, 0);
        zoom_box.add_css_class("linked");
        zoom_box.append(&zoom_out_btn);
        zoom_box.append(&zoom_in_btn);

        let zoom_pct = (config.preview_zoom * 100.0).round() as u32;
        let zoom_label = Label::new(Some(&format!("{zoom_pct}%")));
        zoom_label.set_width_chars(5);
        zoom_label.set_xalign(0.5);
        zoom_label.add_css_class("caption");
        zoom_label.add_css_class("dim-label");

        let popout_btn = Button::from_icon_name("window-new-symbolic");
        popout_btn.add_css_class("flat");
        popout_btn.update_property(&[gtk4::accessible::Property::Label("Pop out preview window")]);
        popout_btn.set_tooltip_text(Some("Pop out preview"));

        let ref_toggle_btn = ToggleButton::with_label("Help");
        ref_toggle_btn.add_css_class("flat");
        ref_toggle_btn.set_tooltip_text(Some(
            "Show or hide the cheatsheet and help beside the preview",
        ));
        ref_toggle_btn.update_property(&[gtk4::accessible::Property::Label("Cheatsheet and help")]);

        // Page navigation
        let page_prev_btn = Button::from_icon_name("go-previous-symbolic");
        page_prev_btn.add_css_class("flat");
        page_prev_btn.set_tooltip_text(Some("Previous page"));
        page_prev_btn.update_property(&[gtk4::accessible::Property::Label("Previous page")]);
        let page_next_btn = Button::from_icon_name("go-next-symbolic");
        page_next_btn.add_css_class("flat");
        page_next_btn.set_tooltip_text(Some("Next page"));
        page_next_btn.update_property(&[gtk4::accessible::Property::Label("Next page")]);
        let page_label = Label::new(Some(""));
        page_label.add_css_class("caption");
        page_label.add_css_class("dim-label");
        page_label.set_width_chars(8);
        page_label.set_xalign(0.5);

        let compile_time_label = Label::new(None);
        compile_time_label.add_css_class("caption");
        compile_time_label.add_css_class("dim-label");
        compile_time_label.set_tooltip_text(Some("How long the last preview update took"));

        let preview_toolbar = GtkBox::new(Orientation::Horizontal, 4);
        preview_toolbar.set_margin_start(8);
        preview_toolbar.set_margin_end(8);
        preview_toolbar.set_margin_top(4);
        preview_toolbar.set_margin_bottom(4);
        // The bar reads: where you are, how big, how the last compile went —
        // then everything occasional behind one overflow. It carried ten
        // controls, which is more chrome than the page it sits under.
        preview_toolbar.add_css_class("fond-chrome");
        preview_toolbar.add_css_class("fond-edge-top");

        let page_nav_box = GtkBox::new(Orientation::Horizontal, 0);
        page_nav_box.add_css_class("linked");
        page_nav_box.append(&page_prev_btn);
        page_nav_box.append(&page_next_btn);
        preview_toolbar.append(&page_nav_box);
        preview_toolbar.append(&page_label);
        preview_toolbar.append(&zoom_box);
        preview_toolbar.append(&zoom_label);

        let preview_spacer = GtkBox::new(Orientation::Horizontal, 0);
        preview_spacer.set_hexpand(true);
        preview_toolbar.append(&preview_spacer);
        preview_toolbar.append(&compile_time_label);

        // Fit, Help and pop-out are reached from here rather than sitting in the
        // bar. They are re-parented, not duplicated, so their existing handlers
        // and toggle state carry over untouched.
        let pv_more_box = GtkBox::new(Orientation::Vertical, 4);
        pv_more_box.set_margin_top(8);
        pv_more_box.set_margin_bottom(8);
        pv_more_box.set_margin_start(8);
        pv_more_box.set_margin_end(8);
        for (label, w) in [
            ("Fit width", fit_width_btn.clone().upcast::<gtk4::Widget>()),
            ("Fit page", fit_page_btn.clone().upcast::<gtk4::Widget>()),
            (
                "Open in a window",
                popout_btn.clone().upcast::<gtk4::Widget>(),
            ),
        ] {
            let row = GtkBox::new(Orientation::Horizontal, 8);
            let lab = Label::new(Some(label));
            lab.set_xalign(0.0);
            lab.set_hexpand(true);
            row.append(&lab);
            w.set_valign(gtk4::Align::Center);
            row.append(&w);
            pv_more_box.append(&row);
        }
        let pv_more_popover = gtk4::Popover::new();
        pv_more_popover.set_child(Some(&pv_more_box));
        let pv_more_btn = gtk4::MenuButton::new();
        pv_more_btn.set_icon_name("view-more-symbolic");
        pv_more_btn.add_css_class("flat");
        pv_more_btn.set_tooltip_text(Some("Preview options"));
        pv_more_btn.update_property(&[gtk4::accessible::Property::Label("Preview options")]);
        pv_more_btn.set_popover(Some(&pv_more_popover));
        preview_toolbar.append(&ref_toggle_btn);
        preview_toolbar.append(&pv_more_btn);

        // on_zoom_changed wires all zoom changes (including auto-fit) to the label
        {
            let zoom_lbl_auto = zoom_label.clone();
            preview_pane.set_on_zoom_changed(move |z| {
                zoom_lbl_auto.set_text(&format!("{}%", (z * 100.0).round() as u32));
            });
        }

        // Compile time display
        {
            let lbl = compile_time_label.clone();
            preview_pane.set_on_compile_time(move |ms, pages| {
                crate::compile_stats::record(ms);
                let secs = ms as f64 / 1000.0;
                if let Some(n) = pages {
                    lbl.set_text(&format!(
                        "✓ {n} page{} · {secs:.1}s",
                        if n == 1 { "" } else { "s" }
                    ));
                } else {
                    lbl.set_text(&format!("✗ {secs:.1}s"));
                }
                if ms >= 3000 {
                    lbl.add_css_class("warning");
                    lbl.set_tooltip_text(Some(
                        "Compilation took over 3 s — tips:\n\
                         \u{2022} Use Draft profile (header bar) for faster preview\n\
                         \u{2022} Move large images out of the main body\n\
                         \u{2022} Split the document into included files",
                    ));
                } else {
                    lbl.remove_css_class("warning");
                    lbl.set_tooltip_text(Some("How long the last preview update took"));
                }
            });
        }

        // Zoom button wiring
        let preview_for_zoom_out = preview_pane.clone();
        zoom_out_btn.connect_clicked(move |_| {
            let new_z = (preview_for_zoom_out.zoom() - 0.25).max(0.25);
            preview_for_zoom_out.set_zoom(new_z);
            preview_for_zoom_out.show_zoom_osd(new_z);
        });

        let preview_for_zoom_in = preview_pane.clone();
        zoom_in_btn.connect_clicked(move |_| {
            let new_z = (preview_for_zoom_in.zoom() + 0.25).min(4.0);
            preview_for_zoom_in.set_zoom(new_z);
            preview_for_zoom_in.show_zoom_osd(new_z);
        });

        // Fit width / fit page buttons
        let preview_for_fw = preview_pane.clone();
        fit_width_btn.connect_clicked(move |_| {
            preview_for_fw.fit_width();
            preview_for_fw.show_zoom_osd(preview_for_fw.zoom());
        });

        let preview_for_fp = preview_pane.clone();
        fit_page_btn.connect_clicked(move |_| {
            preview_for_fp.fit_page();
            preview_for_fp.show_zoom_osd(preview_for_fp.zoom());
        });

        // Page navigation wiring
        {
            let lbl = page_label.clone();
            preview_pane.set_on_page_changed(move |ind| {
                lbl.set_text(&ind.text);
                lbl.set_tooltip_text((!ind.tooltip.is_empty()).then_some(ind.tooltip.as_str()));
                lbl.update_property(&[gtk4::accessible::Property::Description(&ind.tooltip)]);
                if ind.over {
                    lbl.remove_css_class("dim-label");
                    lbl.add_css_class("warning");
                } else {
                    lbl.remove_css_class("warning");
                    lbl.add_css_class("dim-label");
                }
            });
        }
        {
            let p = preview_pane.clone();
            page_prev_btn.connect_clicked(move |_| {
                let cur = p.current_page_idx();
                if cur > 0 {
                    p.scroll_to_page(cur - 1);
                }
            });
        }
        {
            let p = preview_pane.clone();
            page_next_btn.connect_clicked(move |_| {
                let cur = p.current_page_idx();
                let total = p.page_count();
                if total > 0 && cur < total - 1 {
                    p.scroll_to_page(cur + 1);
                }
            });
        }

        // ── Preview click-to-jump wiring ─────────────────────────────────────
        {
            let editor_for_jump = editor_pane.clone();
            let window_for_jump = window.clone();
            let preview_for_jump = preview_pane.clone();
            preview_pane.set_on_click_jump(move |page, rel_y| {
                handle_preview_click_jump(
                    &preview_for_jump,
                    &editor_for_jump,
                    &window_for_jump,
                    page,
                    rel_y,
                );
            });
        }

        // ── Exact preview ↔ editor sync ──────────────────────────────────────
        {
            let editor_for_source = editor_pane.clone();
            preview_pane.set_on_source_jump(move |path, offset| {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    editor_for_source.open_file(path.clone(), &content);
                }
                editor_for_source.jump_to_offset(&path, offset);
            });
            // The preview follows the find bar's current match.
            let preview_for_find = preview_pane.clone();
            editor_pane.set_on_find_current(move |path, offset| {
                preview_for_find.show_source(&path, offset);
            });
            let preview_for_show = preview_pane.clone();
            let toast_for_show = toast_overlay.clone();
            editor_pane.set_on_show_in_preview(move |path, offset| {
                if !preview_for_show.show_source(&path, offset) {
                    let t = adw::Toast::new(
                        "That spot isn't in the preview — update the preview first, or pick text that appears on the page",
                    );
                    t.set_timeout(3);
                    toast_for_show.say(t);
                }
            });
        }

        // ── Preview double-click-word-to-jump wiring ─────────────────────────
        {
            let editor_for_word_jump = editor_pane.clone();
            let window_for_word_jump = window.clone();
            let preview_for_word_jump = preview_pane.clone();
            preview_pane.set_on_word_click_jump(move |page, rel_x, rel_y| {
                handle_preview_word_jump(
                    &preview_for_word_jump,
                    &editor_for_word_jump,
                    &window_for_word_jump,
                    page,
                    rel_x,
                    rel_y,
                );
            });
        }

        let preview_container = GtkBox::new(Orientation::Vertical, 0);
        preview_container.set_hexpand(true);
        preview_container.set_vexpand(true);
        preview_container.append(&Separator::new(Orientation::Horizontal));
        preview_container.append(preview_pane.widget());
        preview_container.append(&error_banner);
        preview_container.append(&Separator::new(Orientation::Horizontal));
        preview_container.append(&preview_toolbar);

        // ── Reference panel (Cheatsheet + Help + FAQ) with back bar ─────────
        let ref_notebook = Notebook::new();
        ref_notebook.set_vexpand(true);
        ref_notebook.set_hexpand(true);
        {
            let cs_lbl = Label::new(Some("Cheatsheet"));
            let normal_cs = super::help_window::cheatsheet_scroll();
            let cv_cs = super::help_window::cv_cheatsheet_scroll();
            cs_stack.add_named(&normal_cs, Some("normal"));
            cs_stack.add_named(&cv_cs, Some("cv"));
            cs_stack.set_visible_child_name("normal");
            cs_stack.set_hexpand(true);
            cs_stack.set_vexpand(true);
            ref_notebook.append_page(&cs_stack, Some(&cs_lbl));
            let help_lbl = Label::new(Some("Help"));
            let help_scroll = super::help_window::overview_scroll();
            ref_notebook.append_page(&help_scroll, Some(&help_lbl));
            let faq_lbl = Label::new(Some("FAQ"));
            let faq_scroll = super::help_window::faq_scroll();
            ref_notebook.append_page(&faq_scroll, Some(&faq_lbl));
        }

        // Back-to-preview bar at the bottom of the reference panel
        let back_btn = Button::new();
        back_btn.set_label("← Back to Preview");
        back_btn.add_css_class("flat");
        back_btn.set_hexpand(true);
        let back_bar = GtkBox::new(Orientation::Horizontal, 0);
        back_bar.set_margin_start(8);
        back_bar.set_margin_end(8);
        back_bar.set_margin_top(4);
        back_bar.set_margin_bottom(4);
        back_bar.append(&back_btn);

        let ref_panel = GtkBox::new(Orientation::Vertical, 0);
        ref_panel.set_hexpand(true);
        ref_panel.set_vexpand(true);
        ref_panel.append(&ref_notebook);
        ref_panel.append(&Separator::new(Orientation::Horizontal));
        ref_panel.append(&back_bar);

        // Stack: "preview" (live output) ↔ "reference" (cheatsheet/help)
        let preview_stack = Stack::new();
        preview_stack.set_hexpand(true);
        preview_stack.set_vexpand(true);
        preview_stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
        preview_stack.add_named(&preview_container, Some("preview"));
        preview_stack.add_named(&ref_panel, Some("reference"));

        // Wrapper box captured by visibility toggles (focus mode, sidebar toggle)
        let preview_outer = GtkBox::new(Orientation::Vertical, 0);
        preview_outer.set_hexpand(true);
        preview_outer.set_vexpand(true);
        preview_outer.append(&preview_stack);

        // Wire reference toggle button
        {
            let stack = preview_stack.clone();
            ref_toggle_btn.connect_toggled(move |btn| {
                if btn.is_active() {
                    stack.set_visible_child_name("reference");
                } else {
                    stack.set_visible_child_name("preview");
                }
            });
        }

        // Wire back button → deactivate toggle → returns to preview
        {
            let rtb = ref_toggle_btn.clone();
            back_btn.connect_clicked(move |_| {
                rtb.set_active(false);
            });
        }

        // ── main.typ heuristic banner ────────────────────────────────────────
        // Banner starts hidden; revealed only when the project toggle is ON.
        let root_banner: Rc<RefCell<Option<adw::Banner>>> = Rc::new(RefCell::new(None));
        {
            let main_path = project_root.join("main.typ");
            let no_root_configured = configured_root.borrow().is_none();
            // Once dismissed, the suggestion stays dismissed — it's advice about
            // a project shape the user has already declined.
            let dismissed = crate::config::ProjectConfig::load(&project_root)
                .map(|c| c.root_controls_dismissed)
                .unwrap_or(false);
            if no_root_configured && main_path.exists() && !dismissed {
                let banner = adw::Banner::new(
                    "This folder has a main.typ — use it as the main document for the preview?",
                );
                banner.set_button_label(Some("Use main.typ"));
                banner.set_revealed(false); // revealed by project toggle
                let preview_for_banner = preview_pane.clone();
                let root_ref_banner = configured_root.clone();
                let root_dir_banner = project_root.clone();
                let title_w_banner = file_title_widget.clone();
                let ep_for_banner = editor_pane.clone();
                banner.connect_button_clicked(move |b| {
                    b.set_revealed(false);
                    preview_for_banner.set_root_file(main_path.clone());
                    *root_ref_banner.borrow_mut() = Some(main_path.clone());
                    if let Some(active) = ep_for_banner.get_active_path() {
                        if main_path != active {
                            let root_name = main_path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("root");
                            let active_name = active
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("file");
                            title_w_banner.set_subtitle(&format!("{root_name} › {active_name}"));
                        }
                    }
                    let rel = main_path
                        .strip_prefix(&root_dir_banner)
                        .unwrap_or(&main_path)
                        .to_path_buf();
                    let mut pcfg =
                        crate::config::ProjectConfig::load(&root_dir_banner).unwrap_or_default();
                    pcfg.root_file = Some(rel);
                    let _ = pcfg.save(&root_dir_banner);
                    preview_for_banner.trigger_compile();
                });
                preview_outer.prepend(&banner);
                *root_banner.borrow_mut() = Some(banner);
            }
        }

        *preview_vis_holder.borrow_mut() = Some(preview_outer.clone());

        // ── Preview toggle button wiring (needs preview_outer) ───────────────
        {
            let preview_label_c = preview_label.clone();
            let preview_outer_c = preview_outer.clone();
            let preview_for_btn = preview_pane.clone();
            let editor_for_btn = editor_pane.clone();
            compile_btn.connect_clicked(move |_| {
                let now_visible = !preview_outer_c.is_visible();
                preview_outer_c.set_visible(now_visible);
                if now_visible {
                    preview_label_c.set_markup("<b>Preview</b>");
                    if let Some(path) = editor_for_btn.get_active_path() {
                        if let Some(content) = editor_for_btn.get_active_content() {
                            preview_for_btn.set_buffer_snapshot(path.clone(), content);
                        }
                        preview_for_btn.set_root_file(path);
                    }
                    preview_for_btn.trigger_compile();
                } else {
                    preview_label_c.set_text("Preview");
                }
            });
        }

        // Refresh button wiring. Ctrl+Shift+P runs this too: it brings a
        // hidden preview back and updates it, and never hides it.
        {
            let pv = preview_pane.clone();
            let editor_for_compile = editor_pane.clone();
            let preview_outer_c = preview_outer.clone();
            let preview_toggle = compile_btn.clone();
            recompile_header_btn.connect_clicked(move |_| {
                if !preview_outer_c.is_visible() {
                    preview_toggle.emit_clicked();
                    return;
                }
                autosave_now(&editor_for_compile);
                if let Some(path) = editor_for_compile.get_active_path() {
                    if let Some(content) = editor_for_compile.get_active_content() {
                        pv.set_buffer_snapshot(path.clone(), content);
                    }
                    pv.set_root_file(path);
                }
                pv.trigger_compile();
            });
        }

        // Pop-out button wiring
        let preview_for_popout = preview_pane.clone();
        let popout_win_for_btn = popout_window.clone();
        let popout_pane_for_btn = popout_pane.clone();
        let window_for_popout = window.clone();
        let editor_for_popout_print = editor_pane.clone();
        let toast_for_popout_print = toast_overlay.clone();
        let panel_for_popout_print = error_panel.clone();
        let root_for_popout_print = project_root.clone();
        let config_for_popout_print = current_config.clone();
        popout_btn.connect_clicked(move |_| {
            // If already open, just raise it
            if let Some(win) = popout_win_for_btn.borrow().as_ref() {
                win.present();
                return;
            }
            // Create a new secondary preview pane reading from same output dir
            let secondary = PreviewPane::new(
                preview_for_popout.root_file_path(),
                Some(preview_for_popout.output_dir()),
                preview_for_popout.extra_args(),
            );
            secondary.refresh_display();

            let header_po = adw::HeaderBar::new();
            header_po.add_css_class("fond-chrome");

            let po_zoom_out = Button::from_icon_name("zoom-out-symbolic");
            po_zoom_out.add_css_class("flat");
            po_zoom_out.set_tooltip_text(Some("Zoom out"));
            po_zoom_out.update_property(&[gtk4::accessible::Property::Label("Zoom out")]);
            let po_zoom_in = Button::from_icon_name("zoom-in-symbolic");
            po_zoom_in.add_css_class("flat");
            po_zoom_in.set_tooltip_text(Some("Zoom in"));
            po_zoom_in.update_property(&[gtk4::accessible::Property::Label("Zoom in")]);
            let po_zoom_box = GtkBox::new(Orientation::Horizontal, 0);
            po_zoom_box.add_css_class("linked");
            po_zoom_box.append(&po_zoom_out);
            po_zoom_box.append(&po_zoom_in);
            let po_zoom_pct = (secondary.zoom() * 100.0).round() as u32;
            let po_zoom_label = Label::new(Some(&format!("{po_zoom_pct}%")));
            po_zoom_label.set_width_chars(5);
            po_zoom_label.set_xalign(0.5);
            po_zoom_label.add_css_class("caption");
            po_zoom_label.add_css_class("dim-label");

            let recompile_btn = Button::from_icon_name("media-playback-start-symbolic");
            recompile_btn.add_css_class("flat");
            recompile_btn.set_tooltip_text(Some("Update the preview"));
            recompile_btn
                .update_property(&[gtk4::accessible::Property::Label("Update the preview")]);
            let sec_clone = secondary.clone();
            recompile_btn.connect_clicked(move |_| sec_clone.trigger_compile());

            let print_btn = Button::from_icon_name("printer-symbolic");
            print_btn.add_css_class("flat");
            print_btn.set_tooltip_text(Some("Print (Ctrl+P)"));
            print_btn.update_property(&[gtk4::accessible::Property::Label("Print (Ctrl+P)")]);
            // Prints via the *main* preview pane, not `secondary`: the popout is
            // constructed with only a root file and output dir, so it carries
            // neither the unsaved buffer contents nor the CV elements path.
            let print_pane = preview_for_popout.clone();
            let print_win = window_for_popout.clone();
            let print_editor = editor_for_popout_print.clone();
            let print_toast = toast_for_popout_print.clone();
            let print_panel = panel_for_popout_print.clone();
            let print_root = root_for_popout_print.clone();
            let print_config = config_for_popout_print.clone();
            print_btn.connect_clicked(move |_| {
                print_from_preview(
                    &print_win,
                    &print_editor,
                    &print_pane,
                    &print_toast,
                    &print_panel,
                    &print_root,
                    &print_config,
                );
            });

            let lbl_po_out = po_zoom_label.clone();
            let sec_po_out = secondary.clone();
            po_zoom_out.connect_clicked(move |_| {
                let new_z = (sec_po_out.zoom() - 0.25).max(0.25);
                sec_po_out.set_zoom(new_z);
                lbl_po_out.set_text(&format!("{}%", (new_z * 100.0).round() as u32));
            });
            let lbl_po_in = po_zoom_label.clone();
            let sec_po_in = secondary.clone();
            po_zoom_in.connect_clicked(move |_| {
                let new_z = (sec_po_in.zoom() + 0.25).min(4.0);
                sec_po_in.set_zoom(new_z);
                lbl_po_in.set_text(&format!("{}%", (new_z * 100.0).round() as u32));
            });

            header_po.pack_start(&po_zoom_box);
            header_po.pack_start(&po_zoom_label);
            header_po.pack_end(&recompile_btn);
            header_po.pack_end(&print_btn);

            let tv_po = adw::ToolbarView::new();
            tv_po.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
            tv_po.add_top_bar(&header_po);
            tv_po.set_content(Some(secondary.widget()));

            let win_po = adw::Window::new();
            win_po.set_title(Some("Preview — Zerkalo"));
            win_po.set_default_width(700);
            win_po.set_default_height(950);
            win_po.set_transient_for(Some(&window_for_popout));
            win_po.set_content(Some(&tv_po));

            let maximize_btn = Button::from_icon_name("window-maximize-symbolic");
            maximize_btn.add_css_class("flat");
            maximize_btn.set_tooltip_text(Some("Maximize window"));
            maximize_btn.update_property(&[gtk4::accessible::Property::Label("Maximize window")]);
            let win_for_max = win_po.clone();
            maximize_btn.connect_clicked(move |_| win_for_max.maximize());
            header_po.pack_end(&maximize_btn);

            let win_rc = popout_win_for_btn.clone();
            let pane_rc = popout_pane_for_btn.clone();
            win_po.connect_close_request(move |_| {
                *win_rc.borrow_mut() = None;
                *pane_rc.borrow_mut() = None;
                glib::Propagation::Proceed
            });

            win_po.present();
            *popout_win_for_btn.borrow_mut() = Some(win_po);
            *popout_pane_for_btn.borrow_mut() = Some(secondary);
        });

        let file_tree = wire_file_tree(&FileTreeCtx {
            window: window.clone(),
            editor_pane: editor_pane.clone(),
            preview_pane: preview_pane.clone(),
            toast_overlay: toast_overlay.clone(),
            project_root: project_root.clone(),
            library: library.clone(),
            file_title_widget: file_title_widget.clone(),
            title_extras: title_extras.clone(),
            file_tree_holder: file_tree_holder.clone(),
            configured_root: configured_root.clone(),
            proj_mode_active: proj_mode_active.clone(),
            root_banner: root_banner.clone(),
        });
        outline_panel.set_files_page(file_tree.widget());
        wire_editor_extras(&EditorExtrasCtx {
            window: window.clone(),
            editor_pane: editor_pane.clone(),
            file_tree: file_tree.clone(),
            toast_overlay: toast_overlay.clone(),
            current_config: current_config.clone(),
            project_root: project_root.clone(),
            sync_badge: sync_badge.clone(),
        });
        let (left_box, template_btn) = wire_sidebar_toolbar(&SidebarToolbarCtx {
            window: window.clone(),
            editor_pane: editor_pane.clone(),
            outline_panel: outline_panel.clone(),
            citation_panel: citation_panel.clone(),
            package_browser: package_browser.clone(),
            comments_panel: comments_panel.clone(),
            current_config: current_config.clone(),
            project_root: project_root.clone(),
            left_paned_holder: left_paned_holder.clone(),
            toast_overlay: toast_overlay.clone(),
        });
        // Restored only after the toggle callback above exists, so it applies
        // the CSS rather than just flipping a label.
        if config.gost_font {
            editor_pane.set_gost_enabled(true);
        }
        // Template is a document-level action, so it sits with the others in the
        // header rather than as the one non-panel row in the sidebar column.
        header.pack_start(&template_btn);

        // ── First-open orientation banner ─────────────────────────────────────
        // Word migrants' single biggest expectation-break: the formatting
        // toolbar inserts markup characters, not visually-formatted text —
        // the real result only shows up in the preview pane. Said once, then
        // never again.
        let editor_outer = GtkBox::new(Orientation::Vertical, 0);
        editor_outer.set_hexpand(true);
        editor_outer.set_vexpand(true);
        editor_outer.append(resume_bar.widget());
        {
            let backup_banner = adw::Banner::new("");
            backup_banner.set_revealed(false);
            sync::register_backup_banner(&backup_banner, &window);
            editor_outer.append(&backup_banner);
        }
        if !config.shown_editor_orientation {
            // Kept to one line at typical window widths — the original two-line
            // wording (a full sentence plus a clause) made the banner about
            // 100px tall, more than the one-time tip warranted.
            let banner = adw::Banner::new(
                "This is plain text — the preview on the right shows real formatting.",
            );
            banner.set_button_label(Some("Got it"));
            banner.set_revealed(true);
            let cfg_for_banner = current_config.clone();
            banner.connect_button_clicked(move |b| {
                b.set_revealed(false);
                cfg_for_banner.borrow_mut().shown_editor_orientation = true;
                let _ = cfg_for_banner.borrow().save();
            });
            editor_outer.append(&banner);
        }
        {
            let bar = super::save_problem_bar::SaveProblemBar::new();
            let bar_for_change = bar.clone();
            editor_pane.set_on_save_problems(move |problems| bar_for_change.show(problems));

            let ep = editor_pane.clone();
            let toasts = toast_overlay.clone();
            bar.set_on_retry(move || {
                ep.save_all_modified();
                if let Some((path, reason)) = ep.save_problems().first() {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let t = adw::Toast::new(&format!("Still couldn't save {name} — {reason}."));
                    t.set_timeout(5);
                    toasts.say(t);
                } else {
                    toasts.say(adw::Toast::new("Saved."));
                }
            });

            let ep = editor_pane.clone();
            let toasts = toast_overlay.clone();
            let win = window.clone();
            bar.set_on_copy(move || {
                let problems = ep.save_problems();
                if problems.is_empty() {
                    return;
                }
                let dialog = gtk4::FileDialog::builder()
                    .title("Save a copy in…")
                    .accept_label("Save here")
                    .build();
                let ep = ep.clone();
                let toasts = toasts.clone();
                dialog.select_folder(Some(&win), None::<&gtk4::gio::Cancellable>, move |result| {
                    let Ok(folder) = result else { return };
                    let Some(dir) = folder.path() else { return };
                    let mut saved = 0;
                    let mut failure: Option<String> = None;
                    for (path, _) in &problems {
                        let Some(content) = ep.content_of(path) else {
                            continue;
                        };
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "Untitled.typ".into());
                        let dest = super::save_problem_bar::free_copy_path(&dir, &name);
                        match crate::error::atomic_write(&dest, content.as_bytes()) {
                            Ok(()) => saved += 1,
                            Err(e) => failure = Some(crate::error::io_reason(&e)),
                        }
                    }
                    let text = match (saved, failure) {
                        (0, Some(reason)) => format!("Couldn't save a copy there — {reason}."),
                        (0, None) => return,
                        (n, None) => format!(
                            "Saved {} in {}. The originals are still open here.",
                            if n == 1 {
                                "a copy".to_string()
                            } else {
                                format!("{n} copies")
                            },
                            dir.display()
                        ),
                        (n, Some(reason)) => format!(
                            "Saved {n} of {} copies — the rest failed: {reason}.",
                            problems.len()
                        ),
                    };
                    let t = adw::Toast::new(&text);
                    t.set_timeout(8);
                    toasts.say(t);
                });
            });

            editor_outer.append(bar.widget());
        }
        editor_outer.append(editor_pane.widget());

        let inner_paned = Paned::new(Orientation::Horizontal);
        inner_paned.set_position(config.preview_split);
        inner_paned.set_hexpand(true);
        inner_paned.set_vexpand(true);
        inner_paned.set_start_child(Some(&editor_outer));
        inner_paned.set_end_child(Some(&preview_outer));

        // ── Global search panel (Ctrl+Shift+F) ───────────────────────────────
        let search_panel = super::search_panel::SearchPanel::new(project_root.clone());
        {
            let ep = editor_pane.clone();
            search_panel.set_on_result(move |path, line| {
                if !ep.state_has_file(&path) {
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        ep.open_file(path.clone(), &content);
                    }
                }
                ep.jump_to_line(&path, line);
            });
        }
        {
            // Replace all changes open documents in the editor, as one undo
            // step each, so unsaved typing and Ctrl+Z both survive it. Files
            // that aren't open are written on disk.
            let ep = editor_pane.clone();
            search_panel.set_open_documents(move || ep.all_tab_texts());
            let ep = editor_pane.clone();
            search_panel.set_on_replace_open(move |path, text| ep.set_content(&path, &text));
        }
        {
            // After anything that may have brought files down from GitHub (the sync
            // button, Get Latest, replacing with GitHub's copy, the quiet auto
            // backup), an open document's file can be newer than what's on screen.
            // Without this an open document kept showing its old text — so "Get
            // Latest" looked as if it had done nothing.
            //
            // Text doesn't change under the writer's eyes unless they chose that
            // in Settings → Comfort: by default Zerkalo asks first. Either way,
            // what arrived is kept as a saved version before anything else
            // happens, so a later save of the old text can't lose it.
            let ep = editor_pane.clone();
            let toasts = toast_overlay.clone();
            let cfg = current_config.clone();
            let root = project_root.clone();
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
                    if cfg.borrow().comfort.arriving_writing
                        == crate::config::ArrivingWriting::Update
                    {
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
                        let (ep, toasts_c, pending_c) =
                            (ep.clone(), toasts.clone(), pending.clone());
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
        {
            // A save about to replace writing that arrived from outside Zerkalo
            // keeps that writing as a saved version first.
            let root = project_root.clone();
            let toasts = toast_overlay.clone();
            editor_pane.set_on_overwrite_outside_change(move |path, text| {
                save_snapshot(&root, &path, &text);
                let name = file_list(vec![&path]);
                let t = adw::Toast::new(&format!(
                    "{name} had changed outside Zerkalo. Your version is saved; the other \
                     one is kept in ☰ → Recover…."
                ));
                t.set_timeout(0);
                toasts.say(t);
            });
        }
        {
            // Push searches to config history
            let cfg = current_config.clone();
            search_panel.set_on_search(move |query| {
                let mut c = cfg.borrow_mut();
                c.push_recent_search(query);
                let _ = c.save();
            });
        }
        // Seed recent searches from config
        search_panel.set_recent_searches(config.recent_searches.clone());

        {
            let panel = search_panel.clone();
            editor_pane.set_on_find_in_files(move |text| panel.show_with(&text));
        }
        // Search panel is hidden by default; Ctrl+Shift+F toggles it
        search_panel.widget().set_visible(false);

        let right_col = GtkBox::new(Orientation::Vertical, 0);
        right_col.set_hexpand(true);
        right_col.set_vexpand(true);
        right_col.append(&inner_paned);
        right_col.append(search_panel.widget());
        right_col.append(error_panel.widget());

        let content_paned = Paned::new(Orientation::Horizontal);
        content_paned.set_hexpand(true);
        content_paned.set_vexpand(true);
        content_paned.set_resize_start_child(true);
        content_paned.set_resize_end_child(false);
        content_paned.set_shrink_end_child(false);
        content_paned.set_start_child(Some(&right_col));

        let outer_paned = Paned::new(Orientation::Horizontal);
        outer_paned.set_position(config.sidebar_width);
        outer_paned.set_resize_start_child(false);
        outer_paned.set_resize_end_child(true);
        outer_paned.set_shrink_start_child(false);
        outer_paned.set_shrink_end_child(false);
        outer_paned.set_hexpand(true);
        outer_paned.set_vexpand(true);
        outer_paned.set_start_child(Some(&left_box));
        outer_paned.set_end_child(Some(&content_paned));

        wire_pane_persistence(&PanePersistCtx {
            current_config: current_config.clone(),
            outer_paned: outer_paned.clone(),
            inner_paned: inner_paned.clone(),
        });

        // The status bar spans the whole window, under the sidebar as well as
        // the editor — it reports on the document, not on one pane. (It used to
        // live inside the editor column, so it stopped at the sidebar edge.)
        let main_content = GtkBox::new(Orientation::Vertical, 0);
        main_content.set_hexpand(true);
        main_content.set_vexpand(true);
        main_content.append(&outer_paned);
        main_content.append(&Separator::new(Orientation::Horizontal));
        main_content.append(editor_pane.status_bar_widget());

        toast_overlay.set_child(Some(&main_content));

        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
        toolbar_view.add_top_bar(&header);
        toolbar_view.add_bottom_bar(&compile_rev);
        toolbar_view.set_content(Some(&toast_overlay));

        // F1 labels everything on screen. Wrapping the toolbar view rather
        // than its content means the header bar's controls can be labelled
        // too — they're where most of the buttons are.
        let help_overlay = super::help_overlay::HelpOverlay::new(&toolbar_view);
        super::help_overlay::annotate_window(
            &help_overlay,
            &super::help_overlay::AnnotationTargets {
                sidebar_btn: &sidebar_btn,
                file_title_widget: &file_title_widget,
                style_btn: &style_btn,
                sync_btn: &sync_btn,
                library_btn: &library_btn,
                preview_label: &preview_label,
                menu_btn: &menu_btn,
                compile_btn: &recompile_header_btn,
                compile_mode_slot: &compile_mode_slot,
                outline: outline_panel.widget(),
                citations: citation_panel.widget(),
                editor: editor_pane.widget(),
                preview: preview_pane.widget(),
                status_bar: editor_pane.status_bar_widget(),
            },
        );
        // First-run guided tour, layered outside the F1 overlay so it draws
        // above it (they're never shown at once in practice, but the tour
        // owning the outermost layer is the one that should win if a key
        // ever fires both).
        let tour = super::tour::Tour::new(help_overlay.widget());
        window.set_content(Some(tour.widget()));
        {
            let toast_for_tour = toast_overlay.clone();
            tour.set_on_finished(move || {
                let t = adw::Toast::new(crate::keybindings::shown(
                    "That's the tour — press {help_overlay} anytime to see what a button does, or replay it from Help & about.",
                ));
                t.set_timeout(8);
                toast_for_tour.say(t);
            });
        }
        {
            // Steps are collected now, while every widget they point at is
            // in scope, and moved whole into the closure `wire_startup`
            // registered earlier — see `start_tour_after_welcome`'s doc
            // comment for why this can't just be done inline up there.
            let steps = super::tour::tour_steps(&super::help_overlay::AnnotationTargets {
                sidebar_btn: &sidebar_btn,
                file_title_widget: &file_title_widget,
                style_btn: &style_btn,
                sync_btn: &sync_btn,
                library_btn: &library_btn,
                preview_label: &preview_label,
                menu_btn: &menu_btn,
                compile_btn: &recompile_header_btn,
                compile_mode_slot: &compile_mode_slot,
                outline: outline_panel.widget(),
                citations: citation_panel.widget(),
                editor: editor_pane.widget(),
                preview: preview_pane.widget(),
                status_bar: editor_pane.status_bar_widget(),
            });
            // Both closures need their own copy — a `move` closure captures
            // by moving at creation time, not at call time, so the first one
            // would otherwise take `steps` away from the second entirely.
            let steps_for_welcome = steps.clone();
            let tour_c = tour.clone();
            *start_tour_after_welcome.borrow_mut() = Some(Box::new(move || {
                tour_c.start(steps_for_welcome);
            }));

            let tour_for_menu = tour.clone();
            *take_tour_action.borrow_mut() = Some(Box::new(move || {
                tour_for_menu.start(steps.clone());
            }));
        }
        {
            let help_overlay_c = help_overlay.clone();
            *what_things_do_action.borrow_mut() = Some(Box::new(move || {
                help_overlay_c.toggle();
            }));
        }
        let file_watcher = wire_file_watcher(&WatcherCtx {
            editor_pane: editor_pane.clone(),
            preview_pane: preview_pane.clone(),
            project_root: project_root.clone(),
            library: library.clone(),
            library_window: library_window.clone(),
            auto_compile: auto_compile.clone(),
        });

        Self {
            window,
            editor_pane,
            preview_pane,
            error_panel,
            outline_panel,
            help_overlay,
            tour,
            project_root,
            sync_btn,
            sync_badge,
            search_panel,
            toast_overlay,
            file_tree,
            writing_log,
            file_start_words,
            session_start,
            file_watcher,
            compile_btn,
            refresh_btn: recompile_header_btn,
            library,
            library_window,
            menu_actions: PaletteTargets {
                new_file: menus.menu_new_item,
                open_file: menus.menu_open_item,
                export: menus.menu_export_item,
                settings: menus.menu_settings_item,
                template: menus.menu_new_template_item,
                save: menus.menu_save_item,
                sidebar: sidebar_btn,
                get_latest: menus.menu_get_latest_item,
                recover: menus.menu_recover_item,
            },
            menu_import_item: menus.menu_import_item,
            config: current_config,
        }
    }

    pub fn setup_keybindings(&self) {
        Keybindings::write_default_if_missing();
        let kb = Keybindings::load();

        let editor = self.editor_pane.clone();
        let preview = self.preview_pane.clone();
        let window = self.window.clone();
        let sync = self.sync_btn.clone();
        let search = self.search_panel.clone();
        let f6_areas = {
            let ft = self.file_tree.clone();
            let ed = self.editor_pane.clone();
            let pv = self.preview_pane.clone();
            let pv_open = self.preview_pane.clone();
            let ep = self.error_panel.clone();
            let ep_open = self.error_panel.clone();
            let ol = self.outline_panel.clone();
            let ol_open = self.outline_panel.clone();
            std::rc::Rc::new(vec![
                pane_cycle::Area {
                    root: self.editor_pane.widget().clone().upcast(),
                    open: Box::new(|| true),
                    focus: Box::new(move || {
                        ed.grab_focus();
                        true
                    }),
                },
                pane_cycle::Area {
                    root: self.preview_pane.widget().clone().upcast(),
                    open: Box::new(move || pv_open.widget().is_mapped()),
                    focus: Box::new(move || pv.focus_pages()),
                },
                pane_cycle::Area {
                    root: self.error_panel.widget().clone().upcast(),
                    open: Box::new(move || ep_open.is_open()),
                    focus: Box::new(move || {
                        ep.widget().child_focus(gtk4::DirectionType::TabForward)
                    }),
                },
                pane_cycle::Area {
                    root: self.outline_panel.widget().clone().upcast(),
                    open: Box::new(move || ol_open.widget().is_mapped()),
                    focus: Box::new(move || {
                        if ol.showing_files() {
                            ft.grab_focus();
                            true
                        } else {
                            ol.focus_page()
                        }
                    }),
                },
            ])
        };
        let snapshot_root = self.project_root.clone();
        let toast_for_key = self.toast_overlay.clone();
        let config_for_print_key = self.config.clone();
        let config_for_quick_export = self.config.clone();
        let compile_btn_for_key = self.refresh_btn.clone();
        let library_window_for_key = self.library_window.clone();
        let library_for_key = self.library.clone();
        let controller = gtk4::EventControllerKey::new();

        // ── Command palette (Ctrl+K) ────────────────────────────────────────
        let palette = Rc::new(CommandPalette::new(&self.window));
        {
            let editor_for_pal = self.editor_pane.clone();
            let window_for_pal = self.window.clone();
            let search_for_pal = self.search_panel.clone();
            let preview_for_pal = self.preview_pane.clone();
            let root_for_pal = self.project_root.clone();
            let toast_for_pal = self.toast_overlay.clone();
            let panel_for_pal = self.error_panel.clone();
            let config_for_pal = self.config.clone();
            let targets_for_pal = self.menu_actions.clone();
            let compile_btn_for_pal = self.compile_btn.clone();
            let sync_btn_for_pal = self.sync_btn.clone();
            let palette_for_outline = Rc::downgrade(&palette);
            palette.set_on_activate(move |id| {
                let w = window_for_pal.clone();
                if let Some(rest) = id.strip_prefix("heading:") {
                    if let Some(colon) = rest.find(':') {
                        let line_str = &rest[..colon];
                        let path_str = &rest[colon + 1..];
                        if let Ok(line) = line_str.parse::<u32>() {
                            let path = std::path::PathBuf::from(path_str);
                            editor_for_pal.jump_to_line(&path, line);
                        }
                    }
                } else if let Some(rest) = id.strip_prefix("file:") {
                    let path = std::path::PathBuf::from(rest);
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        editor_for_pal.open_file(path, &content);
                    }
                } else {
                    match id {
                        "toggle_find" => editor_for_pal.find_open_or_next(),
                        "find_replace" => editor_for_pal.find_open_replace(),
                        // Forwarded to the menu row so this is the same save
                        // the ≡ menu and Ctrl+S do — snapshot and recompile
                        // included, which `save_all_modified` alone skips.
                        "save" => targets_for_pal.save.emit_clicked(),
                        "new_file" => targets_for_pal.new_file.emit_clicked(),
                        "open_file" => targets_for_pal.open_file.emit_clicked(),
                        "export" => targets_for_pal.export.emit_clicked(),
                        "settings" => targets_for_pal.settings.emit_clicked(),
                        "template" => targets_for_pal.template.emit_clicked(),
                        "toggle_sidebar" => targets_for_pal.sidebar.emit_clicked(),
                        "toggle_preview" => compile_btn_for_pal.emit_clicked(),
                        "git_sync" => sync_btn_for_pal.emit_clicked(),
                        "get_latest" => targets_for_pal.get_latest.emit_clicked(),
                        "recover" => targets_for_pal.recover.emit_clicked(),
                        "recent_messages" => editor_for_pal.show_recent_messages(),
                        "writing_history" => super::history_export::run(
                            &window_for_pal,
                            &toast_for_pal,
                            &root_for_pal,
                            editor_for_pal.get_active_path(),
                            backup_now(&sync_btn_for_pal),
                        ),
                        "check_spelling" => editor_for_pal.check_spelling_now(),
                        "spell_walk" => editor_for_pal.open_spell_walk(window_for_pal.upcast_ref()),
                        "note_for_next_time" => {
                            if !config_for_pal.borrow().comfort.notes_for_next_time {
                                toast_for_pal.say(adw::Toast::new(
                                    "Notes for next time are off. Settings → Comfort turns them on.",
                                ));
                            } else if let Some(path) = editor_for_pal.get_active_path() {
                                let dlg = adw::MessageDialog::new(
                                    Some(&w),
                                    Some("Note for next time"),
                                    Some("Shown quietly when this document opens. Leave it empty to remove it."),
                                );
                                let entry = gtk4::Entry::new();
                                entry.set_text(&crate::resume::load_note(&path));
                                entry.set_activates_default(true);
                                dlg.set_extra_child(Some(&entry));
                                dlg.add_response("cancel", "Keep it as it is");
                                dlg.add_response("save", "Save note");
                                dlg.set_default_response(Some("save"));
                                dlg.set_close_response("cancel");
                                dlg.connect_response(None, move |_, r| {
                                    if r == "save" {
                                        crate::resume::save_note(&path, &entry.text());
                                    }
                                });
                                dlg.present();
                            }
                        }
                        "text_bigger" | "text_smaller" | "text_reset" => {
                            let size = {
                                let mut cfg = config_for_pal.borrow_mut();
                                cfg.editor_font_size = match id {
                                    "text_bigger" => (cfg.editor_font_size + 1).min(32),
                                    "text_smaller" => cfg.editor_font_size.saturating_sub(1).max(9),
                                    _ => 13,
                                };
                                let _ = cfg.save();
                                cfg.editor_font_size
                            };
                            editor_for_pal.apply_font_size(size);
                        }
                        "insert_poem" | "insert_verse_quote" => {
                            let doc = editor_for_pal.get_active_content().unwrap_or_default();
                            let snippet = if id == "insert_poem" {
                                crate::poetry::poem_snippet(&doc)
                            } else {
                                crate::poetry::verse_quote_snippet(&doc)
                            };
                            editor_for_pal.insert_at_cursor(&snippet);
                        }
                        "focus_mode" => editor_for_pal.focus_button_for_header().emit_clicked(),
                        "show_in_preview" => editor_for_pal.show_cursor_in_preview(),
                        "help" => {
                            HelpWindow::new(&w, editor_for_pal.is_cv_mode()).present();
                        }
                        "find_in_files" => {
                            search_for_pal.toggle();
                        }
                        "project_outline" => {
                            // Re-entering the palette from inside its own
                            // activate callback deadlocks on the items borrow,
                            // so defer the reopen to the next main-loop turn.
                            if let (Some(content), Some(path)) = (
                                editor_for_pal.get_active_content(),
                                editor_for_pal.get_active_path(),
                            ) {
                                let items = super::command_palette::heading_items(&content, &path);
                                if !items.is_empty() {
                                    let pal = palette_for_outline.clone();
                                    glib::idle_add_local_once(move || {
                                        if let Some(pal) = pal.upgrade() {
                                            pal.set_items(items);
                                            pal.show();
                                        }
                                    });
                                }
                            }
                        }
                        "print" => {
                            print_from_preview(
                                &w,
                                &editor_for_pal,
                                &preview_for_pal,
                                &toast_for_pal,
                                &panel_for_pal,
                                &root_for_pal,
                                &config_for_pal,
                            );
                        }
                        "toggle_profile" => {
                            let is_draft = preview_for_pal.is_draft_mode();
                            preview_for_pal.set_draft_mode(!is_draft);
                        }
                        "browse_snapshots" => {
                            if let Some(path) = editor_for_pal.get_active_path() {
                                let content =
                                    editor_for_pal.get_active_content().unwrap_or_default();
                                let dialog = super::snapshot_dialog::SnapshotDialog::new(
                                    &w,
                                    &root_for_pal,
                                    &path,
                                    &content,
                                );
                                let ep = editor_for_pal.clone();
                                let pp = path.clone();
                                let win_for_restore = w.clone();
                                dialog.set_on_restore(move |text| {
                                    restore_snapshot_with_confirm(&win_for_restore, &ep, &pp, text);
                                });
                                dialog.present();
                            }
                        }
                        "browse_history" => {
                            if let Some(path) = editor_for_pal.get_active_path() {
                                show_file_history_window(&w, &root_for_pal, &path);
                            }
                        }
                        _ => {}
                    }
                }
            });
        }
        {
            let editor_for_pal_close = editor.clone();
            palette.set_on_close(move || {
                editor_for_pal_close.grab_focus();
            });
        }
        let palette_for_key = palette.clone();
        let editor_for_palette_key = editor.clone();
        let error_panel_for_key = self.error_panel.clone();
        let menu_import_item_for_key = self.menu_import_item.clone();
        let settings_item_for_key = self.menu_actions.settings.clone();
        let editor_for_zoom = self.editor_pane.clone();
        let config_for_zoom = self.config.clone();
        let toast_for_zoom = self.toast_overlay.clone();
        let window_for_paste_key = self.window.clone();
        let editor_for_paste_key = self.editor_pane.clone();
        let work_dir_for_paste_key = self.project_root.clone();
        let toast_overlay_for_paste_key = self.toast_overlay.clone();
        let help_overlay_for_key = self.help_overlay.clone();
        let tour_for_key = self.tour.clone();

        controller.connect_key_pressed(move |_, key, keycode, modifier| {
            use gtk4::gdk::ModifierType;
            let ctrl = modifier.contains(ModifierType::CONTROL_MASK);
            let shift = modifier.contains(ModifierType::SHIFT_MASK);
            let alt = modifier.contains(ModifierType::ALT_MASK);
            // Ctrl+S on a Russian layout arrives as Cyrillic "ы", and
            // Ctrl+Shift+F as upper-case "F": compare shortcuts by the key's
            // Latin letter, as the editor already does.
            let key = if ctrl || alt {
                crate::keybindings::base_key(key, keycode)
            } else {
                key
            };

            // The guided tour, when it's running, takes priority over
            // everything below — Escape ends it (same as clicking Skip), and
            // F1 does nothing so the two coach-mark layers can never show at
            // once.
            if key == gtk4::gdk::Key::Escape && tour_for_key.is_shown() {
                tour_for_key.finish();
                return glib::Propagation::Stop;
            }

            // Labels everything on screen; Escape takes the labels away.
            // Checked before anything else so the overlay can always be shut,
            // whatever else Escape might mean to the widget with focus.
            if matches_binding(&kb.help_overlay, ctrl, shift, alt, key) {
                if !tour_for_key.is_shown() {
                    help_overlay_for_key.toggle();
                }
                return glib::Propagation::Stop;
            }
            if key == gtk4::gdk::Key::Escape && help_overlay_for_key.is_shown() {
                help_overlay_for_key.hide();
                return glib::Propagation::Stop;
            }

            if matches_binding(&kb.save, ctrl, shift, alt, key) {
                if let Some(path) = menus::save_active(&editor, &preview, &snapshot_root) {
                    library_for_key.borrow_mut().touch_saved(&path).ok();
                }
                return glib::Propagation::Stop;
            }
            if matches_binding(&kb.compile, ctrl, shift, alt, key) {
                compile_btn_for_key.emit_clicked();
                return glib::Propagation::Stop;
            }
            // Ctrl+L — toggle the document library
            {
                use gtk4::gdk::Key;
                if ctrl && !shift && !alt && key == Key::l {
                    library_window_for_key.toggle();
                    return glib::Propagation::Stop;
                }
            }
            // Ctrl+E — focus first error row (shows the panel if hidden)
            {
                use gtk4::gdk::Key;
                if ctrl && !shift && !alt && key == Key::e {
                    error_panel_for_key.widget().set_visible(true);
                    if error_panel_for_key.grab_first_focus() {
                        return glib::Propagation::Stop;
                    }
                }
            }
            // F8 / Shift+F8 — next / previous problem
            {
                use gtk4::gdk::Key;
                if !ctrl
                    && !alt
                    && key == Key::F8
                    && error_panel_for_key.go_to_problem(if shift { -1 } else { 1 })
                {
                    return glib::Propagation::Stop;
                }
            }
            // Ctrl+= / Ctrl+- / Ctrl+0 — make the writing bigger or smaller, and
            // remember it. Always available, for tired eyes and small screens.
            {
                use gtk4::gdk::Key;
                if ctrl && !alt {
                    let current = config_for_zoom.borrow().editor_font_size;
                    let next = if key == Key::equal || key == Key::plus || key == Key::KP_Add {
                        Some((current + 1).min(32))
                    } else if key == Key::minus || key == Key::KP_Subtract {
                        Some(current.saturating_sub(1).max(9))
                    } else if key == Key::_0 || key == Key::KP_0 {
                        Some(13)
                    } else {
                        None
                    };
                    if let Some(size) = next {
                        {
                            let mut cfg = config_for_zoom.borrow_mut();
                            cfg.editor_font_size = size;
                            let _ = cfg.save();
                        }
                        editor_for_zoom.apply_font_size(size);
                        crate::ui::notify::say_briefly(
                            &toast_for_zoom,
                            &format!("Text size {size}"),
                        );
                        return glib::Propagation::Stop;
                    }
                }
            }
            // Ctrl+, — Settings, the desktop-wide convention.
            {
                use gtk4::gdk::Key;
                if ctrl && !shift && !alt && key == Key::comma {
                    settings_item_for_key.emit_clicked();
                    return glib::Propagation::Stop;
                }
            }
            // Ctrl+Shift+I — open the Import picker.
            {
                use gtk4::gdk::Key;
                if ctrl && shift && !alt && key == Key::i {
                    menu_import_item_for_key.emit_clicked();
                    return glib::Propagation::Stop;
                }
            }
            // Ctrl+Shift+V — Paste as document, which lives inside that same
            // Import dialog.
            {
                use gtk4::gdk::Key;
                if ctrl && shift && !alt && key == Key::v {
                    let cfg = crate::config::shared();
                    paste_as_document(
                        &window_for_paste_key,
                        &editor_for_paste_key,
                        &work_dir_for_paste_key,
                        &cfg,
                        &toast_overlay_for_paste_key,
                    );
                    return glib::Propagation::Stop;
                }
            }
            if matches_binding(&kb.find, ctrl, shift, alt, key) {
                editor.find_open_or_next();
                return glib::Propagation::Stop;
            }
            if matches_binding(&kb.replace, ctrl, shift, alt, key) {
                editor.find_open_replace();
                return glib::Propagation::Stop;
            }
            if matches_binding(&kb.quit, ctrl, shift, alt, key) {
                window.close();
                return glib::Propagation::Stop;
            }
            if matches_binding(&kb.next_tab, ctrl, shift, alt, key) {
                editor.next_tab();
                return glib::Propagation::Stop;
            }
            if matches_binding(&kb.prev_tab, ctrl, shift, alt, key) {
                editor.prev_tab();
                return glib::Propagation::Stop;
            }
            if matches_binding(&kb.git_sync, ctrl, shift, alt, key) {
                sync.emit_clicked();
                return glib::Propagation::Stop;
            }
            // Ctrl+Shift+F — global project search
            {
                use gtk4::gdk::Key;
                if ctrl && shift && key == Key::f {
                    search.toggle();
                    return glib::Propagation::Stop;
                }
                // F6 / Shift+F6 — move between the editor, preview,
                // problems and sidebar, skipping any that's hidden.
                if !ctrl && !alt && key == Key::F6 {
                    pane_cycle::cycle(&window, &f6_areas, shift);
                    return glib::Propagation::Stop;
                }
            }
            // Ctrl+Shift+Tab also maps to ISO_Left_Tab on X11
            {
                use gtk4::gdk::Key;
                if ctrl && (key == Key::ISO_Left_Tab) {
                    editor.prev_tab();
                    return glib::Propagation::Stop;
                }
                // Ctrl+? / Ctrl+Shift+/ — keyboard shortcut help overlay
                if ctrl && (key == Key::question || (shift && key == Key::slash)) {
                    HelpWindow::new(&window, editor.is_cv_mode()).present();
                    return glib::Propagation::Stop;
                }
                // Command palette (default Ctrl+K, configurable via keybindings.toml)
                if matches_binding(&kb.command_palette, ctrl, shift, alt, key) {
                    let mut items = default_commands();
                    if let Some(content) = editor_for_palette_key.get_active_content() {
                        if let Some(path) = editor_for_palette_key.get_active_path() {
                            items.extend(heading_items(&content, &path));
                        }
                    }
                    palette_for_key.set_items(items);
                    palette_for_key.show();
                    return glib::Propagation::Stop;
                }
                // Ctrl+Shift+H (configurable) — dynamic keyboard shortcuts window
                if matches_binding(&kb.shortcuts_help, ctrl, shift, alt, key) {
                    show_dynamic_shortcuts_window(&window, &kb);
                    return glib::Propagation::Stop;
                }
                // Ctrl+G — go to heading
                if ctrl && !shift && key == Key::g {
                    if let Some(content) = editor_for_palette_key.get_active_content() {
                        if let Some(path) = editor_for_palette_key.get_active_path() {
                            let items = heading_items(&content, &path);
                            if !items.is_empty() {
                                palette_for_key.set_items(items);
                                palette_for_key.show();
                                return glib::Propagation::Stop;
                            }
                        }
                    }
                }
            }

            // Ctrl+P — open the print sheet
            {
                use gtk4::gdk::Key;
                if ctrl && !shift && !alt && key == Key::p {
                    print_from_preview(
                        &window,
                        &editor,
                        &preview,
                        &toast_for_key,
                        &error_panel_for_key,
                        &snapshot_root,
                        &config_for_print_key,
                    );
                    return glib::Propagation::Stop;
                }
            }

            // Ctrl+Shift+E — export PDF, following the Export dialog's
            // remembered destination folder and open-after preference,
            // instead of always writing beside the source with no dialog.
            {
                use gtk4::gdk::Key;
                if ctrl && shift && key == Key::e {
                    let failed = editor.save_all_modified();
                    if !failed.is_empty() {
                        let names = failed
                            .iter()
                            .map(|p| {
                                p.file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_default()
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        let t =
                            adw::Toast::new(&format!("Export stopped — couldn't save: {names}"));
                        t.set_timeout(6);
                        toast_for_key.say(t);
                        return glib::Propagation::Stop;
                    }
                    // Same inputs the preview compiles with — assembling them
                    // by hand here is what left CV documents exporting blank.
                    if let Some((root_path, overrides, sys_inputs, bib_path)) =
                        preview.compile_inputs()
                    {
                        let (dest_dir, open_after, open_in_pereplyot) = {
                            let cfg = config_for_quick_export.borrow();
                            (
                                cfg.last_export_dir
                                    .clone()
                                    .filter(|d| d.is_dir())
                                    .unwrap_or_else(|| {
                                        root_path
                                            .parent()
                                            .map(Path::to_path_buf)
                                            .unwrap_or_else(|| root_path.clone())
                                    }),
                                cfg.export_open_after,
                                cfg.export_open_in_pereplyot,
                            )
                        };
                        let dest = dest_dir.join(
                            root_path
                                .file_stem()
                                .map(|s| format!("{}.pdf", s.to_string_lossy()))
                                .unwrap_or_else(|| "output.pdf".to_string()),
                        );
                        let t = adw::Toast::new("Exporting PDF…");
                        t.set_timeout(2);
                        toast_for_key.say(t);
                        // Pereplyot detection (flatpak-spawn) shells out, so it
                        // rides along in the same background thread as the
                        // compile+write rather than blocking the main thread.
                        let (tx, rx) = std::sync::mpsc::sync_channel::<
                            Result<Option<super::export_dialog::Pereplyot>, String>,
                        >(1);
                        let root_for_thread = root_path.clone();
                        let dest_for_thread = dest.clone();
                        std::thread::spawn(move || {
                            let result = crate::compiler::compile_to_pdf_bytes(
                                &root_for_thread,
                                &overrides,
                                &sys_inputs,
                                bib_path.as_deref(),
                            )
                            .map_err(|e| {
                                tracing::warn!("PDF export didn't compile: {e}");
                                "Couldn't export — Zerkalo couldn't finish building the \
                                 document. If \"Things to look at\" lists anything, start there."
                                    .to_string()
                            })
                            .and_then(|bytes| {
                                std::fs::create_dir_all(&dest_dir)
                                    .and_then(|()| std::fs::write(&dest_for_thread, &bytes))
                                    .map_err(|e| {
                                        format!(
                                            "Couldn't save the PDF — {}.",
                                            crate::error::io_reason(&e)
                                        )
                                    })
                            })
                            .map(|()| {
                                (open_after && open_in_pereplyot)
                                    .then(super::export_dialog::detect_pereplyot)
                                    .flatten()
                            });
                            let _ = tx.send(result);
                        });
                        let toast_ref = toast_for_key.clone();
                        let toast_ref_err = toast_for_key.clone();
                        let window_ref = window.clone();
                        crate::ui::async_poll::poll_result(
                            rx,
                            Duration::from_millis(100),
                            move |pereplyot| {
                                let t = adw::Toast::new(&format!(
                                    "Exported {}",
                                    dest.file_name().and_then(|n| n.to_str()).unwrap_or("PDF")
                                ));
                                t.set_timeout(4);
                                toast_ref.say(t);
                                if open_after {
                                    super::export_dialog::open_exported(
                                        &window_ref,
                                        &dest,
                                        pereplyot,
                                    );
                                }
                            },
                            move |e| {
                                let t = adw::Toast::new(&e);
                                t.set_timeout(6);
                                toast_ref_err.say(t);
                            },
                        );
                    }
                    return glib::Propagation::Stop;
                }
            }

            glib::Propagation::Proceed
        });

        self.window.add_controller(controller);

        // F7 checks spelling. Caught before the editor sees it: GtkTextView's
        // own F7 hides the text cursor ("caret browsing"), which looked like
        // the cursor had simply vanished.
        let f7 = gtk4::EventControllerKey::new();
        f7.set_propagation_phase(gtk4::PropagationPhase::Capture);
        let editor_f7 = self.editor_pane.clone();
        let window_f7 = self.window.clone();
        f7.connect_key_pressed(move |_, key, _, mods| {
            let mods = mods & gtk4::accelerator_get_default_mod_mask();
            if key == gtk4::gdk::Key::F7 && mods.is_empty() {
                editor_f7.check_spelling_now();
                return glib::Propagation::Stop;
            }
            // Shift+F7: the step-through spell check.
            if key == gtk4::gdk::Key::F7 && mods == gtk4::gdk::ModifierType::SHIFT_MASK {
                editor_f7.open_spell_walk(window_f7.upcast_ref());
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        self.window.add_controller(f7);
    }

    pub fn open_initial_file(&self, initial: Option<PathBuf>) {
        if let Some(path) = initial {
            // Explicit file argument: open it, ignore session
            let content = match std::fs::read_to_string(&path) {
                Ok(c) => c,
                Err(_) => {
                    let default =
                        "// Welcome to Zerkalo\n\n= Introduction\n\nStart writing here...\n";
                    let _ = std::fs::write(&path, default);
                    default.to_string()
                }
            };
            self.editor_pane.open_file(path, &content);
            return;
        }

        let session = Session::load();

        // Only restore files that belong to the current project root — prevents
        // old-project files leaking in when the work_dir has changed.
        let session_files: Vec<&PathBuf> = session
            .open_files
            .iter()
            .filter(|p| p.starts_with(&self.project_root))
            .collect();

        if !session_files.is_empty() {
            for path in &session_files {
                if let Ok(content) = std::fs::read_to_string(path) {
                    self.editor_pane.open_file((*path).clone(), &content);
                }
            }
            // Switch to the previously active file
            if let Some(ref active) = session.active_file {
                self.editor_pane.switch_to_file(active);
            }
            // After the event loop starts, pin the preview to whichever file the
            // editor is actually showing.  This runs last, after all the
            // open_file / switch_to_file on_page_switch compiles, so it wins.
            let ep = self.editor_pane.clone();
            let pv = self.preview_pane.clone();
            let positions = session.cursor_positions.clone();
            glib::idle_add_local_once(move || {
                if let Some(path) = ep.get_active_path() {
                    if let Some(content) = ep.get_active_content() {
                        pv.set_buffer_snapshot(path.clone(), content);
                    }
                    pv.set_root_file(path);
                    pv.trigger_compile();
                }
                for (path, offset) in &positions {
                    ep.restore_cursor(path, *offset);
                }
            });
        } else {
            // No session: open or create main.typ
            let path = self.project_root.join("main.typ");
            let content = match std::fs::read_to_string(&path) {
                Ok(c) => c,
                Err(_) => {
                    let default =
                        "// Welcome to Zerkalo\n\n= Introduction\n\nStart writing here...\n";
                    let _ = std::fs::write(&path, default);
                    default.to_string()
                }
            };
            self.editor_pane.open_file(path, &content);
            // Pin preview to the active editor file after the event loop starts.
            let ep = self.editor_pane.clone();
            let pv = self.preview_pane.clone();
            glib::idle_add_local_once(move || {
                if let Some(path) = ep.get_active_path() {
                    if let Some(content) = ep.get_active_content() {
                        pv.set_buffer_snapshot(path.clone(), content);
                    }
                    pv.set_root_file(path);
                }
                pv.trigger_compile();
            });
        }
    }

    /// Open one or more external file paths (called by the GApplication::open handler
    /// when Nautilus or another file manager activates an already-running instance).
    pub fn open_external(&self, paths: &[PathBuf]) {
        for path in paths {
            if let Ok(content) = std::fs::read_to_string(path) {
                self.editor_pane.open_file(path.clone(), &content);
            }
        }
        self.window.present();
    }

    pub fn present(&self) {
        let ep = self.editor_pane.clone();
        let win = self.window.clone();
        let force_close: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));
        let git_synced: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));

        let writing_log_for_close = self.writing_log.clone();
        let file_start_words_for_close = self.file_start_words.clone();
        let session_start_for_close = self.session_start.clone();
        let project_root_for_close = self.project_root.clone();
        let sync_badge_for_close = self.sync_badge.clone();

        // Leaving the window is when a way back in is wanted: say where the cursor was.
        self.window.connect_is_active_notify({
            let ep = ep.clone();
            move |window| {
                if !window.is_active() {
                    if let Some(path) = ep.get_active_path() {
                        crate::porog_status::set_context(&path, ep.porog_context(&path));
                    }
                }
            }
        });

        self.window.connect_close_request(move |_| {
            crate::activity::flush();
            // Stage 1: an unsaved-buffer dialog resolves into a second call
            // with force_close set — skip straight past it here.
            if !*force_close.borrow() {
                // With autosave on, quitting just saves; the dialog below then
                // only appears for a file that couldn't be written.
                if ep.autosave_enabled() {
                    ep.save_all_modified();
                }
                let unsaved = ep.modified_buffers();
                if unsaved.is_empty() {
                    *force_close.borrow_mut() = true;
                } else {
                    // Build file list for the dialog body
                    let names: Vec<String> = unsaved
                        .iter()
                        .map(|(p, _)| {
                            p.file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("?")
                                .to_string()
                        })
                        .collect();
                    let body = format!(
                        "{} changes since the last save:\n\n{}\n\nIf you close without saving, \
                         Zerkalo still keeps what you were writing as a saved version in Recover\u{2026}.",
                        if names.len() == 1 { "This file has" } else { "These files have" },
                        names.join("\n"),
                    );
                    let to_keep = unsaved.clone();
                    let root_to_keep = project_root_for_close.clone();

                    let dlg = adw::MessageDialog::new(
                        Some(&win),
                        Some("Save your changes before closing?"),
                        Some(&body),
                    );
                    dlg.add_response("cancel", "Keep editing");
                    dlg.add_response("discard", "Close without saving");
                    dlg.add_response("save", "Save and close");
                    dlg.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
                    dlg.set_response_appearance("save", adw::ResponseAppearance::Suggested);
                    dlg.set_default_response(Some("save"));
                    dlg.set_close_response("cancel");

                    let ep2 = ep.clone();
                    let win2 = win.clone();
                    let fc = force_close.clone();
                    dlg.connect_response(None, move |_, resp| {
                        match resp {
                            "save" => {
                                let failed = ep2.save_all_modified();
                                if failed.is_empty() {
                                    *fc.borrow_mut() = true;
                                    win2.close();
                                } else {
                                    let names = failed
                                        .iter()
                                        .map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
                                        .collect::<Vec<_>>()
                                        .join("\n");
                                    show_alert(
                                        &win2,
                                        "Some files couldn't be saved",
                                        &format!("Zerkalo kept the window open so nothing is lost. These files didn't save:\n\n{names}"),
                                    );
                                }
                            }
                            "discard" => {
                                for (p, text) in &to_keep {
                                    crate::ui::snapshot_dialog::save_snapshot(
                                        &root_to_keep,
                                        p,
                                        text,
                                    );
                                }
                                *fc.borrow_mut() = true;
                                win2.close();
                            }
                            _ => {} // cancel — do nothing
                        }
                    });
                    dlg.present();

                    return glib::Propagation::Stop;
                }
            }

            // Stage 2: back up before closing, if a backup location is
            // configured and there's actually something to send — silent
            // and best-effort, capped so an offline connection can't hang
            // the app on quit.
            if !*git_synced.borrow() {
                *git_synced.borrow_mut() = true;
                let closed = Rc::new(RefCell::new(false));
                let win_for_timeout = win.clone();
                let closed_b = closed.clone();
                glib::timeout_add_local_once(Duration::from_secs(6), move || {
                    if !*closed_b.borrow() {
                        *closed_b.borrow_mut() = true;
                        win_for_timeout.close();
                    }
                });
                let win_for_sync = win.clone();
                let badge = sync_badge_for_close.clone();
                let dir = project_root_for_close.clone();
                glib::spawn_future_local(async move {
                    let finish = move || {
                        if !*closed.borrow() {
                            *closed.borrow_mut() = true;
                            win_for_sync.close();
                        }
                    };
                    match sync::probe(Some(dir.clone()), dir, true).await {
                        Some(p) if p.pending => {
                            sync::auto_sync_quiet(p.root, None, Some(badge), p.token, finish);
                        }
                        _ => finish(),
                    }
                });
                return glib::Propagation::Stop;
            }

            // Stage 3: finalize.
            record_writing_session(
                &ep, &writing_log_for_close,
                &file_start_words_for_close, &session_start_for_close,
            );
            let open_files = ep.get_open_paths_ordered();
            let active_file = ep.get_active_path();
            let cursor_positions = ep.get_cursor_positions();
            Session { open_files, active_file: active_file.clone(), cursor_positions }.save();
            if let Some(path) = active_file {
                crate::porog_status::set_context(&path, ep.porog_context(&path));
            }
            crate::porog_status::flush();
            glib::Propagation::Proceed
        });

        self.window.present();

        // A window only reachable by clicking cannot be captured headlessly:
        // on an Xvfb display with no window manager, neither synthetic clicks
        // nor key presses activate anything (verified — the pointer hovers and
        // nothing else lands). This opens the library at startup so a
        // screenshot script can see it. Debug builds only; it cannot fire for
        // a user.
        #[cfg(debug_assertions)]
        if std::env::var_os("ZERKALO_OPEN_LIBRARY").is_some() {
            // The library DB is loaded on a worker and swapped in later, so
            // opening now would refresh against the empty placeholder.
            let lw = self.library_window.clone();
            glib::timeout_add_local_once(Duration::from_secs(3), move || lw.toggle());
        }
    }
}

fn compile_mode_label_str(auto: bool) -> &'static str {
    if auto {
        "preview: by itself"
    } else {
        "preview: when I ask"
    }
}

fn apply_compile_mode_css(btn: &Button, auto: bool) {
    btn.set_tooltip_text(Some(if auto {
        "The preview updates by itself a moment after you stop typing. Click so it waits until \
         you ask."
    } else {
        crate::keybindings::shown(
            "The preview updates when you ask: Save, the ⟳ button or {compile}. Click so it \
             updates by itself.",
        )
    }));
    if auto {
        btn.add_css_class("compile-mode-auto");
        btn.remove_css_class("compile-mode-manual");
    } else {
        btn.add_css_class("compile-mode-manual");
        btn.remove_css_class("compile-mode-auto");
    }
}

// ── Writing session recorder ──────────────────────────────────────────────────

fn record_writing_session(
    ep: &super::editor_pane::EditorPane,
    writing_log: &Rc<RefCell<WritingLog>>,
    file_start_words: &crate::writing_log::FileStartWords,
    session_start: &Rc<RefCell<std::time::Instant>>,
) {
    if let (Some(path), Some(content)) = (ep.get_active_path(), ep.get_active_content()) {
        let current_words = count_words(&content);
        let start_words = file_start_words
            .borrow()
            .get(&path)
            .copied()
            .unwrap_or(current_words);
        let words_added = current_words - start_words;
        let duration_secs = session_start.borrow().elapsed().as_secs();
        writing_log
            .borrow_mut()
            .record(path, words_added, duration_secs);
    }
}

// ── Theme helper ──────────────────────────────────────────────────────────────

fn apply_theme(theme: &Theme) {
    let manager = adw::StyleManager::default();
    let scheme = match theme {
        Theme::System => adw::ColorScheme::Default,
        Theme::Light => adw::ColorScheme::ForceLight,
        Theme::Dark => adw::ColorScheme::ForceDark,
    };
    manager.set_color_scheme(scheme);
}

// ── Sync helpers ──────────────────────────────────────────────────────────────

fn show_alert(window: &adw::ApplicationWindow, title: &str, body: &str) {
    super::confirm::notice(Some(window.upcast_ref()), title, body);
}

fn show_dynamic_shortcuts_window(
    window: &adw::ApplicationWindow,
    kb: &crate::keybindings::Keybindings,
) {
    use gtk4::prelude::*;
    let d = crate::keybindings::display_binding;
    let body = format!(
        "Editing\n\
         \u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\n\
         Save                {save}\n\
         Find / next match   {find}\n\
         Find & replace      {replace}\n\
         Next tab            {next_tab}\n\
         Previous tab        {prev_tab}\n\
         Add reference       {add_ref}\n\n\
         Navigation\n\
         \u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\n\
         Command palette     {palette}\n\
         Go to heading       Ctrl+G\n\
         Find in files       Ctrl+Shift+F\n\n\
         Compile & Preview\n\
         \u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\n\
         Compile             {compile}\n\
         Export PDF          Ctrl+Shift+E\n\n\
         Backup & App\n\
         \u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\u{2014}\n\
         Save a version      {git_sync}\n\
         What things do      {help_overlay}\n\
         Keyboard shortcuts  {shortcuts_help}\n\
         Quit                {quit}\n\n\
         Keybindings file: ~/.config/zerkalo/keybindings.toml",
        save = d(&kb.save),
        find = d(&kb.find),
        replace = d(&kb.replace),
        next_tab = d(&kb.next_tab),
        prev_tab = d(&kb.prev_tab),
        add_ref = d(&kb.add_reference),
        palette = d(&kb.command_palette),
        compile = d(&kb.compile),
        git_sync = d(&kb.git_sync),
        shortcuts_help = d(&kb.shortcuts_help),
        help_overlay = d(&kb.help_overlay),
        quit = d(&kb.quit),
    );
    let dlg = adw::MessageDialog::new(Some(window), Some("Keyboard shortcuts"), Some(&body));
    dlg.add_response("ok", "OK");
    dlg.present();
}

fn handle_preview_click_jump(
    preview: &super::preview_pane::PreviewPane,
    editor: &super::editor_pane::EditorPane,
    window: &adw::ApplicationWindow,
    page: usize,
    rel_y: f64,
) {
    let editor = editor.clone();
    let window = window.clone();
    super::preview_pane::extract_page_text_via_pdftotext_async(preview, page, move |result| {
        match result {
            Some(text) => {
                let lines: Vec<&str> = text.lines().collect();
                if lines.is_empty() {
                    return;
                }
                let target =
                    ((lines.len() as f64 * rel_y) as usize).min(lines.len().saturating_sub(1));
                // Search a ±3 line window for a non-trivial snippet
                let start = target.saturating_sub(3);
                let end = (target + 3).min(lines.len().saturating_sub(1));
                let snippet = (start..=end)
                    .filter_map(|i| {
                        let l = lines[i].trim();
                        if l.len() >= 6 {
                            Some(l)
                        } else {
                            None
                        }
                    })
                    .next()
                    .unwrap_or("");
                if snippet.len() >= 6 {
                    let phrase: String = snippet.chars().take(40).collect();
                    editor.jump_to_text(&phrase);
                }
            }
            None => {
                show_alert(
                    &window,
                    "Click-to-Jump",
                    "Could not extract text from the preview. Make sure pdftotext \
                     (poppler-utils) is installed and the document has been compiled at least once.\
                     \n\n  apt install poppler-utils\
                     \n  dnf install poppler-utils\
                     \n  zypper install poppler-tools",
                );
            }
        }
    });
}

fn handle_preview_word_jump(
    preview: &super::preview_pane::PreviewPane,
    editor: &super::editor_pane::EditorPane,
    window: &adw::ApplicationWindow,
    page: usize,
    rel_x: f64,
    rel_y: f64,
) {
    let editor = editor.clone();
    let window = window.clone();
    super::preview_pane::extract_word_at_position_async(
        preview,
        page,
        rel_x,
        rel_y,
        move |result| match result {
            Some(phrase) if !phrase.trim().is_empty() => {
                editor.jump_to_text(&phrase);
            }
            Some(_) => {}
            None => {
                show_alert(
                    &window,
                    "Jump to Word",
                    "Could not extract text from the preview. Make sure pdftotext \
                 (poppler-utils) is installed and the document has been compiled at least once.\
                 \n\n  apt install poppler-utils\
                 \n  dnf install poppler-utils\
                 \n  zypper install poppler-tools",
                );
            }
        },
    );
}

/// Compute a path string for `#include`/`#import` relative to the compilation root's directory.
/// Falls back to the filename if no root is set or paths don't share a prefix.
fn compute_include_path(
    preview: &super::preview_pane::PreviewPane,
    abs_path: &std::path::Path,
) -> String {
    if let Some(root) = preview.root_file_path() {
        if let Some(root_dir) = root.parent() {
            if let Ok(rel) = abs_path.strip_prefix(root_dir) {
                return rel.to_string_lossy().replace('\\', "/");
            }
        }
    }
    abs_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file.typ")
        .to_string()
}

fn extract_doc_title(content: &str) -> Option<String> {
    // 1. TOML/YAML front-matter: ---\ntitle = "..." or title: ...\n---
    if let Some(rest) = content.strip_prefix("---\n") {
        let end = rest.find("\n---\n").or_else(|| rest.find("\n---"));
        if let Some(end) = end {
            for line in rest[..end].lines() {
                if let Some(val) = line
                    .strip_prefix("title = ")
                    .or_else(|| line.strip_prefix("title: "))
                {
                    let title = val.trim().trim_matches('"').to_string();
                    if !title.is_empty() {
                        return Some(title);
                    }
                }
            }
        }
    }
    // 2. Zerkalo template variable: #let doc-title = "..."
    for line in content.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("#let doc-title = ") {
            let title = rest.trim().trim_matches('"').to_string();
            if !title.is_empty() && title != "Untitled" {
                return Some(title);
            }
        }
    }
    // 3. #set document(title: "...")
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with("#set document(") {
            if let Some(pos) = t.find("title:") {
                let after = t[pos + "title:".len()..].trim();
                if let Some(inner) = after.strip_prefix('"') {
                    if let Some(end) = inner.find('"') {
                        let title = inner[..end].to_string();
                        if !title.is_empty() {
                            return Some(title);
                        }
                    }
                }
            }
        }
    }
    // 4. First = Heading
    for line in content.lines() {
        if let Some(h) = line.strip_prefix("= ") {
            let title = h.trim().to_string();
            if !title.is_empty() {
                return Some(title);
            }
        }
    }
    None
}

/// Strip pandoc's generated `#set` preamble from a standalone Typst output so we can
/// replace it with a Zerkalo template section.
#[cfg_attr(not(test), allow(dead_code))]
/// Keeps the library and the copy of its labels, projects and notes in the
/// Zerkalo folder (`library_export`, `library_restore`) in step.
///
/// Whatever the folder holds that the library hasn't agreed to yet is merged in
/// first — at the start of each session, and whenever the files there change
/// (a sync, say) — and then anything in the library that isn't in the folder
/// is written out. Every few seconds it checks whether the library has been
/// written to; the first pass of a session also checks the files on disk, and
/// later ones trust what they last wrote, which keeps them cheap.
fn start_folder_export(library: Rc<RefCell<Library>>, folder: PathBuf) {
    use std::cell::Cell;
    let last: Rc<Cell<Option<i64>>> = Rc::new(Cell::new(None));
    let verified = Rc::new(Cell::new(false));
    let ticks = Rc::new(Cell::new(0u32));
    let tree = Rc::new(Cell::new(crate::library_restore::tree_stamp(&folder)));
    let waiting = Rc::new(Cell::new(false));
    let syncs_seen = Rc::new(Cell::new(crate::git_sync::syncs_finished()));
    // The notes setting last exported with, so turning it on or off is acted on
    // at once instead of waiting for something else to change.
    let notes_seen: Rc<Cell<Option<bool>>> = Rc::new(Cell::new(None));
    let backups = crate::config::zerkalo_data_dir();
    glib::timeout_add_local(Duration::from_secs(3), move || {
        if !folder.is_dir() {
            return glib::ControlFlow::Continue;
        }
        // A sync is committing and pulling: a file changing now would make the
        // pull refuse and hold up the push of the writing. Wait it out.
        if crate::git_sync::sync_active() {
            return glib::ControlFlow::Continue;
        }
        ticks.set(ticks.get().wrapping_add(1));
        // Right after a sync (files may have arrived), and otherwise about once
        // a minute, look for files that have changed or arrived.
        let just_synced = crate::git_sync::syncs_finished() != syncs_seen.get();
        syncs_seen.set(crate::git_sync::syncs_finished());
        let files_changed = just_synced
            || (ticks.get().is_multiple_of(20)
                && (crate::library_restore::tree_stamp(&folder) != tree.get() || waiting.get()));
        // Documents that arrived with the sync (a project started on another
        // machine) aren't in the library until it looks for them; their labels
        // and projects can only be merged in once they are.
        let arrived = just_synced
            && library
                .borrow_mut()
                .refresh_directory(&folder)
                .map(|n| n > 0)
                .unwrap_or(false);
        if !crate::config::shared().borrow().library.export {
            return glib::ControlFlow::Continue;
        }
        let restore_now = !verified.get() || files_changed || arrived;

        if restore_now {
            let r =
                crate::library_restore::restore(&mut library.borrow_mut(), &folder, Some(&backups));
            waiting.set(r.waiting_for_document > 0);
            if r.changed_anything() || r.unreadable > 0 {
                tracing::info!(
                    "Library restore: {} documents, {} projects, {} labels added; {} unreadable, {} waiting",
                    r.documents,
                    r.projects,
                    r.labels_created,
                    r.unreadable,
                    r.waiting_for_document
                );
            }
            if r.changed_anything() {
                let plural =
                    |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
                let mut text = format!(
                    "Brought in labels, projects and notes from your Zerkalo folder: {}, {}, {} added. \
                     A copy of the library from just before is in Zerkalo's data folder.",
                    plural(r.documents, "document"),
                    plural(r.projects, "project"),
                    plural(r.labels_created, "label"),
                );
                if r.archived > 0 {
                    text.push_str(&format!(
                        " {} of the documents {} archived there, so {} in Archive, not All Documents.",
                        r.archived,
                        if r.archived == 1 { "was" } else { "were" },
                        if r.archived == 1 { "it is" } else { "they are" },
                    ));
                }
                library.borrow().set_note("restore_notice", &text).ok();
            }
        }

        let include_notes = crate::config::shared().borrow().library.export_notes;
        let stamp = library.borrow().change_stamp();
        if !restore_now
            && verified.get()
            && last.get() == Some(stamp)
            && notes_seen.get() == Some(include_notes)
        {
            return glib::ControlFlow::Continue;
        }
        let report =
            crate::library_export::export(&library.borrow(), &folder, restore_now, include_notes);
        notes_seen.set(Some(include_notes));
        verified.set(true);
        // Exporting records what it wrote, which moves the stamp itself.
        last.set(Some(library.borrow().change_stamp()));
        tree.set(crate::library_restore::tree_stamp(&folder));
        if report.written > 0 || report.left_alone > 0 || !report.errors.is_empty() {
            tracing::info!(
                "Library export: {} written, {} left alone (changed elsewhere), {} outside the folder",
                report.written,
                report.left_alone,
                report.outside_folder
            );
        }
        for e in &report.errors {
            tracing::warn!("Library export: {e}");
        }
        glib::ControlFlow::Continue
    });
}

/// Presses the backup button for the writing history window, if it is free.
fn backup_now(sync_btn: &Button) -> Rc<dyn Fn()> {
    let sync_btn = sync_btn.clone();
    Rc::new(move || {
        if sync_btn.is_sensitive() {
            sync_btn.emit_clicked();
        }
    })
}

fn load_app_css() {
    crate::ui::styles::load_global_css();
    crate::ui::styles::pin_icon_theme();

    // If GNOME "Reduce Animations" is enabled, strip transitions so vestibular
    // disorder users aren't affected by the error revealer slide and sidebar fade.
    let animations_enabled = gtk4::Settings::default()
        .map(|s| s.is_gtk_enable_animations())
        .unwrap_or(true);
    if !animations_enabled {
        let reduced = gtk4::CssProvider::new();
        reduced.load_from_data(
            "* { transition: none !important; animation: none !important; } \
             revealer > * { transition: none !important; }",
        );
        if let Some(display) = gtk4::gdk::Display::default() {
            gtk4::style_context_add_provider_for_display(
                &display,
                &reduced,
                gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
            );
        }
    }
}

struct HamburgerItems {
    menu_new_template_item: Button,
    menu_reapply_template_item: Button,
    menu_repair_markers_item: Button,
    menu_refs_item: Button,
    menu_depgraph_item: Button,
    menu_table_item: Button,
    menu_tidy_refs_item: Button,
    menu_scripture_index_item: Button,
    menu_hand_in_check_item: Button,
    menu_new_item: Button,
    menu_open_item: Button,
    menu_save_item: Button,
    menu_save_as_item: Button,
    menu_get_latest_item: Button,
    menu_replace_with_online_item: Button,
    menu_snapshots_item: Button,
    menu_history_item: Button,
    menu_recover_item: Button,
    menu_export_item: Button,
    menu_export_web_item: Button,
    menu_writing_history_item: Button,
    menu_print_item: Button,
    menu_import_item: Button,
    menu_settings_item: Button,
    menu_help_item: Button,
    menu_shortcuts_item: Button,
    menu_what_things_do_item: Button,
    menu_take_tour_item: Button,
    menu_writing_stats_item: Button,
    menu_about_item: Button,
    menu_whats_new_item: Button,
    menu_import_pdf_item: Button,
}

fn build_hamburger_menu_items() -> HamburgerItems {
    // Shortcut labels come from the user's bindings rather than string
    // literals, so rebinding in keybindings.toml relabels the menu too.
    let kb = crate::keybindings::Keybindings::load();
    let d = crate::keybindings::display_binding;

    HamburgerItems {
        menu_new_template_item: make_menu_item("New from template…", None),
        menu_reapply_template_item: make_menu_item("Change document style…", None),
        menu_repair_markers_item: {
            let item = make_menu_item("Repair document template…", None);
            // Filed in the "Document tools" flyout alongside routine settings
            // rows, but its own dialog frames itself as post-corruption
            // recovery ("A backup was saved as .typ.bak") — nothing else in
            // the menu signalled that distinction before this tooltip.
            item.set_tooltip_text(Some(
                "Only needed if Zerkalo's template markers were damaged — e.g. by \
                 hand-editing the preamble. Makes a .typ.bak backup first.",
            ));
            item
        },
        menu_refs_item: make_menu_item("Citations & bibliography…", None),
        menu_depgraph_item: make_menu_item("Project file map…", None),
        menu_table_item: make_menu_item("Insert table…", None),
        menu_tidy_refs_item: {
            let item = make_menu_item("Tidy Bible references", None);
            item.set_tooltip_text(Some(
                "Write references the usual short way: Rom 8:28–30, 1 Cor 13, and the book in full where it starts a sentence.",
            ));
            item
        },
        menu_scripture_index_item: {
            let item = make_menu_item("Add index of ancient sources", None);
            item.set_tooltip_text(Some(
                "List every Bible reference at the end, in canonical order, with the pages it is on.",
            ));
            item
        },
        menu_hand_in_check_item: {
            let item = make_menu_item("Check before handing in…", None);
            item.set_tooltip_text(Some(
                "Look for notes left in, unnumbered pages, narrow margins, sources missing details and letters that print as boxes.",
            ));
            item
        },
        menu_new_item: make_menu_item("New blank document…", None),
        menu_open_item: make_menu_item("Open file…", None),
        menu_save_item: make_menu_item("Save", Some(&d(&kb.save))),
        menu_save_as_item: make_menu_item("Save as…", None),
        menu_get_latest_item: {
            let item = make_menu_item("Get latest from GitHub", None);
            item.set_tooltip_text(Some(
                "Bring everything backed up online down to this computer — for picking up work you left on another one. Nothing is sent back.",
            ));
            item
        },
        menu_replace_with_online_item: {
            let item = make_menu_item("Replace this computer's copy with GitHub's…", None);
            item.set_tooltip_text(Some(
                "Make this computer match GitHub exactly. Anything here that isn't backed up online is kept in a saved copy first.",
            ));
            item
        },
        menu_snapshots_item: make_menu_item("Saved versions…", None),
        menu_history_item: make_menu_item("Online change history…", None),
        menu_recover_item: {
            let item = make_menu_item("Recover…", None);
            item.set_tooltip_text(Some(
                "Get something back: an earlier version, a saved copy, a deleted document, or the latest from another computer.",
            ));
            item
        },
        menu_export_item: make_menu_item("Export…", None),
        menu_export_web_item: make_menu_item("Export for web…", None),
        menu_writing_history_item: make_menu_item("Export writing history…", None),
        // Print and Import aren't in keybindings.toml — they're fixed in the
        // key handler, so a literal is the honest label here.
        menu_print_item: make_menu_item("Print\u{2026}", Some("Ctrl+P")),
        menu_import_item: make_menu_item("Import…", Some("Ctrl+Shift+I")),
        menu_settings_item: make_menu_item("Settings", None),
        menu_help_item: make_menu_item("Help", Some("Ctrl+?")),
        // The keybinding-aware shortcuts window was reachable only by its
        // shortcut; nothing in the menu opened it.
        menu_shortcuts_item: make_menu_item("Keyboard shortcuts", Some(&d(&kb.shortcuts_help))),
        // Same story as Keyboard shortcuts above: the F1 overlay existed
        // long before anything in the menu pointed at it.
        menu_what_things_do_item: make_menu_item("What things do", Some(&d(&kb.help_overlay))),
        menu_take_tour_item: make_menu_item("Take the tour", None),
        menu_writing_stats_item: make_menu_item("Your writing", None),
        menu_about_item: make_menu_item("About Zerkalo", None),
        menu_whats_new_item: make_menu_item("What's new", None),
        menu_import_pdf_item: make_menu_item("Import PDF file…", None),
    }
}

/// Build a hamburger-menu row: label flush-left, optional shortcut dim-right.
fn make_menu_item(label: &str, shortcut: Option<&str>) -> Button {
    let btn = Button::new();
    btn.add_css_class("flat");

    let row = GtkBox::new(Orientation::Horizontal, 0);
    row.set_margin_start(4);
    row.set_margin_end(6);

    let name_lbl = Label::new(Some(label));
    name_lbl.set_halign(Align::Start);
    name_lbl.set_hexpand(true);
    row.append(&name_lbl);

    if let Some(sc) = shortcut {
        let sc_lbl = Label::new(Some(sc));
        sc_lbl.set_halign(Align::End);
        sc_lbl.add_css_class("dim-label");
        sc_lbl.add_css_class("caption");
        sc_lbl.set_margin_start(16);
        row.append(&sc_lbl);
    }

    btn.set_child(Some(&row));
    btn
}

/// Build a hamburger-menu row that opens a nested flyout of related items on
/// click, for clusters of rarely-used or narrowly-scoped actions that would
/// otherwise clutter the top-level menu (e.g. "Export & print" holding
/// Export/Export for web/Print). Styled to match `make_menu_item` — flush-left
/// label — with a trailing chevron instead of a shortcut. Reuses the passed-in
/// buttons as-is, so click handlers and `set_sensitive` calls wired against
/// them elsewhere keep working unchanged regardless of which popover they end
/// up inside.
fn make_submenu_button(label: &str, items: &[Button]) -> gtk4::MenuButton {
    let row = GtkBox::new(Orientation::Horizontal, 0);
    row.set_margin_start(4);
    row.set_margin_end(6);

    let name_lbl = Label::new(Some(label));
    name_lbl.set_halign(Align::Start);
    name_lbl.set_hexpand(true);
    row.append(&name_lbl);

    let chevron = gtk4::Image::from_icon_name("go-next-symbolic");
    chevron.add_css_class("dim-label");
    row.append(&chevron);

    let sub_box = GtkBox::new(Orientation::Vertical, 0);
    sub_box.set_margin_top(4);
    sub_box.set_margin_bottom(4);
    sub_box.set_width_request(240);
    for item in items {
        sub_box.append(item);
    }

    let sub_popover = gtk4::Popover::new();
    sub_popover.set_child(Some(&sub_box));

    let btn = gtk4::MenuButton::new();
    btn.add_css_class("flat");
    btn.set_child(Some(&row));
    btn.set_popover(Some(&sub_popover));
    btn
}

/// Restores snapshot `text` into `path`'s editor buffer, confirming first if
/// the buffer has unsaved edits that would otherwise be silently discarded.
fn restore_snapshot_with_confirm(
    window: &adw::ApplicationWindow,
    ep: &super::editor_pane::EditorPane,
    path: &std::path::Path,
    text: String,
) {
    if !ep.is_modified(path) {
        ep.set_content(path, &text);
        return;
    }
    let ep = ep.clone();
    let path = path.to_path_buf();
    super::confirm::confirm_destructive(
        Some(window.upcast_ref()),
        "Put this version in the editor?",
        "The text you haven't saved yet will be replaced. Ctrl+Z brings it back.",
        "Put it in the editor",
        move || ep.set_content(&path, &text),
    );
}

/// Opens a small window showing `path`'s git commit history and diffs, for
/// both the hamburger's "File history…" row and the Ctrl+K palette.
pub(super) fn show_file_history_window(
    parent: &adw::ApplicationWindow,
    project_root: &Path,
    path: &Path,
) {
    let history_window = adw::Window::builder()
        .title("File history")
        .transient_for(parent)
        .modal(true)
        .default_width(760)
        .default_height(560)
        .build();
    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    let close_btn = Button::with_label("Close");
    header.pack_end(&close_btn);
    let content_box = GtkBox::new(Orientation::Vertical, 0);
    content_box.append(&header);

    let panel = super::history_panel::HistoryPanel::new(project_root.to_path_buf());
    panel.load_file_history(path);
    content_box.append(panel.widget());
    history_window.set_content(Some(&content_box));

    let win_close = history_window.clone();
    close_btn.connect_clicked(move |_| win_close.close());

    history_window.present();
}

/// Opens a small window around `dep_graph`'s already-live widget — the same
/// long-lived instance kept in sync by `.refresh()` calls elsewhere, not a
/// fresh one, so it shows the current project's real dependency graph rather
/// than starting empty. Unparents first since a widget can only have one
/// parent at a time and this may be a second-or-later open.
pub(super) fn show_dep_graph_window(
    parent: &adw::ApplicationWindow,
    dep_graph: &super::dep_graph::DepGraph,
) {
    let graph_window = adw::Window::builder()
        .title("Dependency graph")
        .transient_for(parent)
        .modal(true)
        .default_width(760)
        .default_height(560)
        .build();
    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    let close_btn = Button::with_label("Close");
    header.pack_end(&close_btn);
    let content_box = GtkBox::new(Orientation::Vertical, 0);
    content_box.append(&header);

    if dep_graph.widget().parent().is_some() {
        dep_graph.widget().unparent();
    }
    content_box.append(dep_graph.widget());
    graph_window.set_content(Some(&content_box));

    let win_close = graph_window.clone();
    close_btn.connect_clicked(move |_| win_close.close());

    graph_window.present();
}

/// Opens a small window around `ref_manager`'s already-live widget — same
/// singleton-reuse rationale as `show_dep_graph_window` above: it's kept in
/// sync with the current bibliography via `load_bib`/rename callbacks wired
/// once at startup, so a fresh instance here would show nothing.
pub(super) fn show_ref_manager_window(
    parent: &adw::ApplicationWindow,
    ref_manager: &super::ref_manager::RefManager,
) {
    let refs_window = adw::Window::builder()
        .title("Reference manager")
        .transient_for(parent)
        .modal(true)
        .default_width(560)
        .default_height(640)
        .build();
    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");
    let close_btn = Button::with_label("Close");
    header.pack_end(&close_btn);
    let content_box = GtkBox::new(Orientation::Vertical, 0);
    content_box.append(&header);

    if ref_manager.widget().parent().is_some() {
        ref_manager.widget().unparent();
    }
    content_box.append(ref_manager.widget());
    refs_window.set_content(Some(&content_box));

    let win_close = refs_window.clone();
    close_btn.connect_clicked(move |_| win_close.close());

    refs_window.present();
}

/// Opens the template dialog preloaded from the active document, for both the
/// hamburger's "Change document style…" and the header's "Template" button.
///
/// These were two ~110-line copies of the same preselection sequence, and had
/// already drifted: the header copy hardcoded the advanced-expander state,
/// never passed the bib path, dropped the locked author/affiliation entirely,
/// and silently did nothing with no document open.
pub(super) fn open_template_for_active_document(
    window: &adw::ApplicationWindow,
    editor: &super::editor_pane::EditorPane,
    toast_overlay: &adw::ToastOverlay,
    project_root: &Path,
    config: &Rc<RefCell<Config>>,
) {
    use super::template_dialog as td;

    let Some(current_path) = editor.get_active_path() else {
        show_alert(
            window,
            "No document open",
            "Open a .typ file first, then use Change document style…",
        );
        return;
    };
    let current_content = editor.get_active_content().unwrap_or_default();

    let last_advanced = config.borrow().last_used_advanced;
    let dlg = td::TemplateDialog::new(window, project_root, last_advanced);

    {
        let cfg = config.borrow();
        // A project-level bib_path override (`.zerkalo/config.toml`) wasn't
        // consulted here — only the global Settings one — so a document
        // whose bibliography was configured per-project (as Kartoteka vault
        // setups typically are) opened this dialog with no bib_path at all,
        // and clicking Apply regenerated the document with the bibliography
        // line *commented out* instead of pointing at the vault. Same
        // resolution `effective_bib` already uses at startup.
        let proj_cfg = crate::config::ProjectConfig::load(project_root).unwrap_or_default();
        let effective_bib = proj_cfg.bib_path.clone().or_else(|| cfg.bib_path.clone());
        dlg.set_bib_path(effective_bib);
        dlg.preselect_locked_identity(&cfg.locked_author.clone(), &cfg.locked_affiliation.clone());
        dlg.set_cv_elements_path(cfg.cv_elements_path.clone());
    }
    {
        let cfg = config.clone();
        dlg.set_on_advanced_toggle(move |expanded| {
            let mut c = cfg.borrow_mut();
            c.last_used_advanced = expanded;
            let _ = c.save();
        });
    }
    {
        let cfg = config.clone();
        dlg.set_on_lock_identity(move |author, affiliation| {
            let mut c = cfg.borrow_mut();
            c.locked_author = author;
            c.locked_affiliation = affiliation;
            let _ = c.save();
        });
    }
    {
        let cfg = config.clone();
        dlg.set_on_cv_elements_change(move |path| {
            let mut c = cfg.borrow_mut();
            c.cv_elements_path = Some(path);
            let _ = c.save();
        });
    }

    if let Some(sidecar) = td::load_sidecar(&current_path) {
        dlg.preselect_from_sidecar(&sidecar);
    } else {
        let doc_kind = td::parse_doc_kind(&current_content);
        dlg.preselect_cv_mode(doc_kind.as_deref() == Some("cv"));
        dlg.preselect_body_kind(td::body_kind_from_key(doc_kind.as_deref().unwrap_or("")));
        dlg.preselect_style(&td::parse_style_key(&current_content).unwrap_or_default());
        // A CV document's @zerkalo-style marker is just the literal "cv" (see
        // generate_cv_template), so preselect_style above can't recover the
        // actual CV style (Modern/Academic/Classic/Two-Column) from it — that's
        // tracked separately via @zerkalo-cv-style.
        if let Some(cv_style) = td::parse_cv_style(&current_content) {
            if let Some(idx) = td::cv_style_index(&cv_style) {
                dlg.preselect_cv_style_index(idx);
            }
        }
        dlg.preselect_toc(
            td::parse_has_toc(&current_content),
            td::parse_toc_depth(&current_content),
        );
        dlg.preselect_abstract(
            td::parse_has_abstract(&current_content),
            &td::parse_abstract_text(&current_content),
        );
        dlg.preselect_keywords(
            td::parse_has_keywords(&current_content),
            &td::parse_keywords_text(&current_content),
        );
        if let Some(f) = td::parse_dropcap_font(&current_content) {
            dlg.preselect_dropcap_font(&f);
        }
        if let Some(c) = td::parse_dropcap_color(&current_content) {
            dlg.preselect_dropcap_color(&c);
        }
    }

    // Formatting the document *actually* carries, read back from the file
    // itself. Applied whether or not a sidecar exists, because the sidecar is a
    // cache of the last Apply and the document is what compiles: it can have
    // been edited by hand, restored from a backup, or copied from a file whose
    // sidecar belonged to a different version. Whatever isn't found in the
    // document leaves the sidecar's (or the form's) value alone.
    //
    // Font size in particular had no reader at all on the no-sidecar path,
    // so re-opening this dialog on a 14 pt document and pressing Apply reset
    // it to 12 pt — the parser existed, it was just never called.
    //
    // Citation style had the same class of bug, but on the *sidecar* path
    // instead: the header bar's "Style" dropdown (EditorPane::apply_style,
    // routed through replace_heading_styles_in_template for a document that
    // already has a template block) rewrites the document's @zerkalo-style
    // annotation and heading rules directly, without ever touching the
    // sidecar file. The `if let Some(sidecar) = ...` branch above only reads
    // style from the sidecar, so switching styles via that dropdown left the
    // dialog showing the style from *before* the switch — and pressing Apply
    // would silently regenerate the old style's headings/title page back
    // onto a document the user had just changed. Re-deriving from the
    // document here, same as font/size/paper/spacing/margin below, makes the
    // document consistently win.
    if let Some(style_key) = td::parse_style_key(&current_content) {
        dlg.preselect_style(&style_key);
    }
    if let Some(f) = td::parse_font(&current_content) {
        dlg.preselect_font(&f);
    }
    if let Some(sz) = td::parse_font_size(&current_content) {
        dlg.preselect_font_size(&sz);
    }
    if let Some(p) = td::parse_paper(&current_content) {
        // A custom-sized page has to carry its dimensions back into the
        // Custom fields too, or Apply regenerates it at the 210×297 default.
        let (w, h) = td::parse_custom_paper(&current_content).unwrap_or_default();
        dlg.preselect_paper(&p, &w, &h);
    }
    if let Some(s) = td::parse_spacing(&current_content) {
        dlg.preselect_spacing(&s);
    }
    if td::has_page_margins(&current_content) {
        dlg.preselect_margin(
            td::parse_margin(&current_content),
            &td::parse_custom_margin(&current_content).unwrap_or_default(),
        );
    }
    // Only meaningful for documents Zerkalo generated: on anything else these
    // read as "off", which would turn a missing parse into a silent reset.
    if td::has_template_block(&current_content) {
        dlg.preselect_page_numbers(td::parse_page_numbers(&current_content));
        dlg.preselect_header(td::parse_header_style(&current_content));
        dlg.preselect_packages(&td::parse_packages(&current_content));
        dlg.preselect_languages(&td::parse_languages(&current_content));
        let (numbering_on, format) = td::parse_heading_numbering(&current_content);
        dlg.preselect_heading_numbering(numbering_on);
        if !format.is_empty() {
            dlg.preselect_heading_format(&format);
        }
        // Unlike TOC/abstract/keywords, this had no reader at all on the
        // no-sidecar path — see parse_has_title_page's doc comment. Ignored
        // by generation for BodyKind::Letter, so it's fine that letterheads
        // also read as "has a title page" here.
        dlg.preselect_title_page(td::parse_has_title_page(&current_content));
    }
    // The document's own text says whether it can take rubrics, sidecar or not.
    dlg.preselect_rubrics(td::defines_rubric(&current_content));

    // The body is ground truth for CV-ness: if the sidecar/marker path above
    // disagrees with what the document's body actually calls (#cv-section, an
    // import of cv-helpers.typ), trust the body — see body_looks_like_cv's doc
    // comment. Without this, a document whose sidecar drifted to a non-CV kind
    // would keep regenerating a non-CV preamble onto its still-CV body forever,
    // producing a document that fails to compile ("unknown function: section").
    if td::body_looks_like_cv(&current_content) {
        dlg.preselect_cv_mode(true);
        dlg.preselect_body_kind(td::body_kind_from_key("cv"));
        // The sidecar/marker path above may have left the Style row on a stale
        // or non-CV-meaningful selection, so re-derive it now.
        if let Some(cv_style) = td::parse_cv_style(&current_content) {
            if let Some(idx) = td::cv_style_index(&cv_style) {
                dlg.preselect_cv_style_index(idx);
            }
        }
    }
    // If the user edited the abstract directly in the .typ file, that wins over
    // what the sidecar recorded last time.
    if let Some(doc_abstract) = td::parse_abstract_from_doc(&current_content) {
        dlg.override_abstract_text(&doc_abstract);
    }
    // Always read metadata from the document — the user may have edited the
    // #let doc-* variables directly, and the sidecar won't reflect that.
    dlg.preselect_metadata(
        &td::parse_meta(&current_content, "title"),
        &td::parse_meta(&current_content, "subtitle"),
        &td::parse_meta(&current_content, "author"),
        &td::parse_meta(&current_content, "affiliation"),
        &td::parse_meta(&current_content, "course"),
        &td::parse_meta(&current_content, "professor"),
        &td::parse_meta(&current_content, "date"),
    );

    let ep = editor.clone();
    let toasts = toast_overlay.clone();
    let root = project_root.to_path_buf();
    dlg.set_on_apply(move |new_content, sidecar| {
        apply_template_result(
            &ep,
            &toasts,
            &root,
            current_path.clone(),
            new_content,
            sidecar,
        );
    });
    dlg.present();
}

/// Writes back a one-value preamble edit from the format bar's font/size
/// pickers, keeps the sidecar in step, and recompiles.
///
/// `edited` is `None` when the document has no Zerkalo template block for the
/// edit to land in — that's said out loud rather than papered over by
/// regenerating a template onto a document that never had one.
///
/// The sidecar is only *updated*, never created here: an absent sidecar means
/// the document itself is the record of its settings, and writing a fresh one
/// from a single font pick would claim defaults for every setting it doesn't
/// know, which "Change document style…" would then trust over the file.
/// Returns whether the document actually changed, so the caller only relabels
/// the format bar for an edit that landed.
fn apply_doc_font_edit(
    editor: &super::editor_pane::EditorPane,
    preview: &super::preview_pane::PreviewPane,
    toast_overlay: &adw::ToastOverlay,
    edited: Option<String>,
    update_sidecar: impl FnOnce(&mut super::template_dialog::SidecarSettings),
) -> bool {
    let Some(path) = editor.get_active_path() else {
        return false;
    };
    let Some(updated) = edited else {
        toast_overlay.say(adw::Toast::new(
            "This document has no Zerkalo template block — nothing to change. \
             Use Change document style… to give it one.",
        ));
        return false;
    };

    if let Err(e) = super::template_dialog::write_atomically(&path, &updated) {
        tracing::error!("Failed to write document font change: {e}");
        toast_overlay.say(adw::Toast::new(&format!(
            "Couldn't save the change — {}.",
            crate::error::io_reason(&e)
        )));
        return false;
    }
    if let Some(mut sc) = super::template_dialog::load_sidecar(&path) {
        update_sidecar(&mut sc);
        super::template_dialog::save_sidecar(&path, &sc);
    }
    editor.splice_preamble(path.clone(), &updated);
    // With manual compile on nothing else refreshes the preview's copy of the text.
    if let Some(content) = editor.get_active_content() {
        preview.set_buffer_snapshot(path, content);
    }
    preview.trigger_compile();
    true
}

/// Applies a template dialog's result to `path`, splicing the fresh template
/// onto the editor buffer's *current* content (read fresh here, not a
/// snapshot taken when the dialog was opened, so edits made while the
/// non-modal dialog was open aren't discarded). Confirms first if the
/// document has no body marker, since applying then replaces the whole file.
#[allow(clippy::too_many_arguments)]
fn apply_template_result(
    editor: &super::editor_pane::EditorPane,
    toast_overlay: &adw::ToastOverlay,
    project_root: &Path,
    path: PathBuf,
    new_content: String,
    sidecar: super::template_dialog::SidecarSettings,
) {
    use super::template_dialog::SpliceOutcome;

    let do_apply = {
        let editor = editor.clone();
        let toast_overlay = toast_overlay.clone();
        let path = path.clone();
        let project_root = project_root.to_path_buf();
        move || {
            let cc = editor.get_active_content().unwrap_or_default();
            let (updated, outcome) =
                super::template_dialog::apply_body_splice_reporting(&cc, &new_content);

            // Nothing survives a refusal, so say so — this used to close the
            // dialog and leave the document untouched with no explanation,
            // reading as a dead Apply button.
            if outcome == SpliceOutcome::RefusedIncompatible {
                toast_overlay.say(adw::Toast::new(
                    "Settings not applied — these settings don't match this document's body.",
                ));
                return;
            }

            // Everything from ZERKALO-TEMPLATE-END down to the body marker —
            // title page, abstract, keywords, contents — is regenerated even
            // on a clean splice, so a title page the user had customised by
            // hand goes with it. A snapshot first makes every Apply
            // recoverable through Browse Snapshots…, which is cheaper than
            // trying to detect which of those lines the user had touched.
            save_snapshot(&project_root, &path, &cc);

            // Anything that doesn't preserve the body verbatim gets a backup
            // first too: those paths can discard the user's actual writing,
            // and want a copy sitting visibly next to the document.
            let mut backup_note = String::new();
            if outcome != SpliceOutcome::Preserved {
                match super::template_dialog::backup_document(&path) {
                    Ok(b) => {
                        backup_note = b
                            .file_name()
                            .map(|n| {
                                format!(
                                    " A copy of the old version was kept as {}.",
                                    n.to_string_lossy()
                                )
                            })
                            .unwrap_or_default();
                    }
                    Err(e) => {
                        tracing::error!("Failed to back up before template apply: {e}");
                        toast_overlay.say(adw::Toast::new(&format!(
                            "Your document is unchanged. Zerkalo couldn't keep a copy of it \
                             first, so the new style wasn't applied — {}.",
                            crate::error::io_reason(&e)
                        )));
                        return;
                    }
                }
            }

            if let Err(e) = super::template_dialog::write_atomically(&path, &updated) {
                tracing::error!("Failed to write updated template: {e}");
                toast_overlay.say(adw::Toast::new(&format!(
                    "Couldn't save the updated document: {e}"
                )));
                return;
            }
            super::template_dialog::save_sidecar(&path, &sidecar);
            editor.splice_preamble(path.clone(), &updated);
            editor.refresh_active_document();

            match outcome {
                SpliceOutcome::BodyAdopted => toast_overlay.say(adw::Toast::new(&format!(
                    "This document had no template yet, so your writing became the body.{backup_note}"
                ))),
                SpliceOutcome::BodyRegenerated => toast_overlay.say(adw::Toast::new(
                    &format!("Layout changed, so the CV body was rebuilt.{backup_note}"),
                )),
                SpliceOutcome::WholeDocumentReplaced => toast_overlay
                    .say(adw::Toast::new(&format!("Document replaced.{backup_note}"))),
                _ => {}
            }
        }
    };

    // Splicing preserves the user's writing whether or not the document ever
    // had a template — see apply_body_splice_reporting's BodyAdopted case —
    // so there's nothing destructive here left for a confirmation dialog to
    // guard against. The only way to reach WholeDocumentReplaced now is an
    // already-empty document (nothing to lose) or a fresh template with no
    // marker of its own, which is a generation bug rather than a user
    // decision.
    do_apply();
}

/// Open the print sheet for the current document.
///
/// This used to compile a PDF into `~/.cache/zerkalo/<stem>.pdf` and `xdg-open`
/// it, which meant "Print" actually exported a PDF to a path the user didn't
/// choose and handed it to whatever application owns PDFs. It also compiled with
/// no sys inputs, so a CV document — whose entries arrive through
/// `skrizhal-cv-data` — failed to compile, and the error was discarded, leaving
/// the button apparently dead.
#[allow(clippy::too_many_arguments)]
fn print_from_preview(
    parent: &adw::ApplicationWindow,
    editor: &EditorPane,
    preview: &super::preview_pane::PreviewPane,
    toast_overlay: &adw::ToastOverlay,
    error_panel: &ErrorPanel,
    project_root: &Path,
    _config: &Rc<RefCell<Config>>,
) {
    // Print what's on screen, not the last saved state. `compile_inputs`
    // carries the unsaved buffer contents, but only the preview's own snapshot —
    // so flush every other modified tab to disk first, the same way the
    // Ctrl+Shift+E export does.
    let failed = editor.save_all_modified();
    if !failed.is_empty() {
        let names = failed
            .iter()
            .map(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(", ");
        let t = adw::Toast::new(&format!("Print stopped — couldn't save: {names}"));
        t.set_timeout(6);
        toast_overlay.say(t);
        return;
    }

    let Some((root, overrides, sys_inputs, bib_path)) = preview.compile_inputs() else {
        toast_overlay.say(adw::Toast::new("Zerkalo isn't sure which file is your document. Mark one with the star (★) in the file list, then try again."));
        return;
    };
    let job_name = root
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document")
        .to_string();
    let request = crate::ui::print::PrintRequest {
        root,
        overrides,
        sys_inputs,
        bib_path,
        job_name,
    };

    let toast_for_errors = toast_overlay.clone();
    let panel = error_panel.clone();
    let root_for_errors = project_root.to_path_buf();

    crate::ui::fond_print::open(parent, request, toast_overlay, move |msg| {
        let errors = parse_typst_errors(&msg, &root_for_errors);
        if errors.is_empty() {
            let t = adw::Toast::new(&format!("Couldn't print: {msg}"));
            t.set_timeout(5);
            toast_for_errors.say(t);
        } else {
            panel.show_compile_errors(errors);
            panel.widget().set_visible(true);
            let t = adw::Toast::new("Couldn't print — see the error panel.");
            t.set_timeout(4);
            toast_for_errors.say(t);
        }
    });
}

fn update_draft_toggle_label(btn: &gtk4::ToggleButton, is_draft: bool) {
    if let Some(lbl) = btn.child().and_downcast::<gtk4::Label>() {
        if is_draft {
            lbl.set_markup("<b>Draft</b>");
        } else {
            lbl.set_markup("Final");
        }
    }
}
