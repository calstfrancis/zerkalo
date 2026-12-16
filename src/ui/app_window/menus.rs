//! Wiring for the hamburger menu's rows, split out of `AppWindow::new`.
//!
//! Two runs rather than one because the menu sections are not contiguous in the
//! original function: the import picker and the citation panel's Skrizhal
//! button sit between them and stay in `new()`.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use gtk4::prelude::*;
use gtk4::{Button, Label, Popover};
use libadwaita as adw;

use super::super::editor_pane::EditorPane;
use super::super::error_panel::ErrorPanel;
use super::super::export_dialog::ExportDialog;
use super::super::font_manager::FontManager;
use super::super::help_window::HelpWindow;
use super::super::preview_pane::PreviewPane;
use super::super::settings_dialog::SettingsDialog;
use super::super::snapshot_dialog::{save_snapshot, SnapshotDialog};
use super::super::table_dialog::TableDialog;
use super::super::template_dialog::TemplateDialog;
use super::header::Menus;
use super::import::run_pdf_import;
use super::open_template_for_active_document;
use super::sync::{
    confirm_force_pull, do_pull, do_sync, offer_waiting_work, show_backup_remote_dialog,
};
use super::{
    apply_compile_mode_css, apply_theme, compile_mode_label_str, print_from_preview,
    restore_snapshot_with_confirm, show_alert, show_dep_graph_window, show_file_history_window,
    show_ref_manager_window,
};
use crate::config::Config;
use crate::git_sync;
use crate::ui::notify::Say;
use crate::writing_log::WritingLog;

/// The shared state the menu handlers close over. One value instead of the 30
/// and 21 separate captures the two runs would otherwise need.
pub(super) struct MenuCtx {
    pub(super) window: adw::ApplicationWindow,
    pub(super) editor_pane: EditorPane,
    pub(super) preview_pane: PreviewPane,
    pub(super) error_panel: ErrorPanel,
    pub(super) citation_panel: super::super::citation_panel::CitationPanel,
    pub(super) dep_graph: super::super::dep_graph::DepGraph,
    pub(super) ref_manager: super::super::ref_manager::RefManager,
    pub(super) toast_overlay: adw::ToastOverlay,
    pub(super) current_config: Rc<RefCell<Config>>,
    pub(super) project_root: std::path::PathBuf,
    pub(super) writing_log: Rc<RefCell<WritingLog>>,
    pub(super) menu_popover: Popover,
    pub(super) auto_compile: Rc<RefCell<bool>>,
    pub(super) debounce_ms: Rc<RefCell<u64>>,
    pub(super) compile_mode_btn: Button,
    pub(super) compile_mode_label: Label,
    pub(super) effective_cv_elements: Option<std::path::PathBuf>,
    pub(super) bib_manager: super::bib_manager::BibManager,
    pub(super) effective_bib: Option<std::path::PathBuf>,
    pub(super) auto_detected_bib: Rc<RefCell<Option<std::path::PathBuf>>>,
    pub(super) print_header_btn: Button,
    pub(super) sync_btn: Button,
    pub(super) sync_badge: Label,
    /// Filled in later, once the F1 overlay and guided tour exist — both are
    /// built after this ctx is handed to `wire_app_menus`, the same ordering
    /// problem `LifecycleCtx::start_tour_after_welcome` documents. `Fn`
    /// rather than `FnOnce`: unlike the welcome-dismiss hook, these menu rows
    /// can be clicked any number of times.
    pub(super) what_things_do_action: Rc<RefCell<Option<Box<dyn Fn()>>>>,
    pub(super) take_tour_action: Rc<RefCell<Option<Box<dyn Fn()>>>>,
    pub(super) library_window: super::super::library_window::LibraryWindow,
    pub(super) library: Rc<RefCell<crate::library::Library>>,
    pub(super) get_latest_btn: Button,
}

/// Saves the open document the one way Ctrl+S and ☰ → Save share: an atomic
/// write whose failure reaches the save-problem bar, a saved version, and a
/// preview update in both Auto and Manual mode.
pub(super) fn save_active(
    editor: &EditorPane,
    preview: &PreviewPane,
    root: &std::path::Path,
) -> Option<std::path::PathBuf> {
    match editor.save_current() {
        Ok(Some(path)) => {
            if let Ok(content) = std::fs::read_to_string(&path) {
                save_snapshot(root, &path, &content);
                // The debounced on-change compile is deliberately suppressed
                // in Manual mode, so the preview's buffer snapshot can be stale
                // from whenever this tab was last switched to.
                preview.set_buffer_snapshot(path.clone(), content);
            }
            preview.set_root_file(path.clone());
            preview.trigger_compile();
            Some(path)
        }
        Ok(None) => None,
        Err(e) => {
            tracing::warn!("Save failed: {e}");
            None
        }
    }
}

/// Application-level rows: Settings, Help, Setup, Backup Remotes, About,
/// Writing stats, Export, Print, Font Management.
pub(super) fn wire_app_menus(ctx: &MenuCtx, menus: &Menus) {
    // ── Compile/Preview toggle button ───────────────────────────────────
    // Wired after preview_outer is created (see below, search "ctx.preview_vis_holder.borrow_mut")

    // ── Menu: Settings ──────────────────────────────────────────────────

    let window_for_settings = ctx.window.clone();
    let editor_for_settings = ctx.editor_pane.clone();
    let debounce_for_settings = ctx.debounce_ms.clone();
    let auto_compile_for_settings = ctx.auto_compile.clone();
    let current_config_for_settings = ctx.current_config.clone();
    let menu_popover_for_settings = ctx.menu_popover.clone();
    let compile_mode_btn_for_settings = ctx.compile_mode_btn.clone();
    let compile_mode_label_for_settings = ctx.compile_mode_label.clone();
    let preview_for_settings = ctx.preview_pane.clone();
    let citation_for_settings = ctx.citation_panel.clone();
    let root_for_settings = ctx.project_root.clone();
    let bib_for_settings = ctx.bib_manager.clone();
    menus.menu_settings_item.connect_clicked(move |_| {
        menu_popover_for_settings.popdown();
        let dialog =
            SettingsDialog::new(&window_for_settings, &current_config_for_settings.borrow());

        // These three used to be their own hamburger rows; the dialog itself
        // doesn't know how to construct them (FontManager needs the
        // adw::ApplicationWindow, the other two need project_root), so the
        // caller supplies "open it" the same way it already supplies
        // on_save/on_preview.
        {
            let win = window_for_settings.clone();
            let cfg = current_config_for_settings.clone();
            dialog.set_on_open_font_manager(move || {
                let c = cfg.borrow();
                FontManager::new(&win, &c.default_sans_font, &c.default_serif_font).present();
            });
        }
        {
            let win = window_for_settings.clone();
            let root = root_for_settings.clone();
            dialog.set_on_open_setup_wizard(move || {
                super::super::setup_wizard::SetupWizard::new(&win, &root).present();
            });
        }
        {
            let win = window_for_settings.clone();
            let root = root_for_settings.clone();
            dialog.set_on_open_backup_locations(move || {
                show_backup_remote_dialog(&win, &root);
            });
        }
        let editor = editor_for_settings.clone();
        let debounce = debounce_for_settings.clone();
        let auto_flag = auto_compile_for_settings.clone();
        let cfg_rc = current_config_for_settings.clone();
        let window_for_save = window_for_settings.clone();
        let cm_btn_save = compile_mode_btn_for_settings.clone();
        let cm_lbl_save = compile_mode_label_for_settings.clone();
        let preview_for_save = preview_for_settings.clone();
        let bib_for_save = bib_for_settings.clone();
        let citation_for_save = citation_for_settings.clone();

        // Live preview — apply appearance changes immediately while dialog is open
        {
            let editor_p = editor.clone();
            let win_p = window_for_save.clone();
            let preview_p = preview_for_save.clone();
            dialog.set_on_preview(move |cfg| {
                preview_p.apply_page_limit(cfg.page_limit);
                editor_p.apply_font_size(cfg.editor_font_size);
                editor_p.apply_font_family(&cfg.editor_font_family);
                editor_p.apply_show_whitespace(cfg.editor_show_whitespace);
                editor_p.apply_tab_width(cfg.editor_tab_width);
                editor_p.apply_line_spacing(cfg.editor_line_spacing);
                editor_p.apply_typewriter_scroll(cfg.typewriter_scrolling);
                editor_p.apply_word_count_goal(cfg.word_count_goal);
                apply_theme(&cfg.theme);
                editor_p.apply_style_scheme(adw::StyleManager::default().is_dark());
                super::super::a11y::apply_high_contrast(&win_p, cfg.high_contrast);
            });
        }

        dialog.set_on_save(move |new_cfg| {
            super::super::a11y::apply_comfort(&new_cfg.comfort);
            *debounce.borrow_mut() = new_cfg.debounce_ms;
            *auto_flag.borrow_mut() = new_cfg.auto_compile;
            cm_lbl_save.set_text(compile_mode_label_str(new_cfg.auto_compile));
            apply_compile_mode_css(&cm_btn_save, new_cfg.auto_compile);
            editor.apply_font_size(new_cfg.editor_font_size);
            editor.apply_font_family(&new_cfg.editor_font_family);
            editor.apply_show_whitespace(new_cfg.editor_show_whitespace);
            editor.apply_tab_width(new_cfg.editor_tab_width);
            editor.apply_line_spacing(new_cfg.editor_line_spacing);
            editor.apply_typewriter_scroll(new_cfg.typewriter_scrolling);
            editor.apply_word_count_goal(new_cfg.word_count_goal);
            preview_for_save.apply_page_limit(new_cfg.page_limit);
            editor.set_spell_enabled(new_cfg.spell_enabled);
            editor.set_spell_autocorrect(new_cfg.spell_autocorrect);
            editor.set_spell_languages(new_cfg.spell_languages.clone());
            apply_theme(&new_cfg.theme);
            editor.apply_style_scheme(adw::StyleManager::default().is_dark());
            // High contrast CSS class on the ctx.window
            super::super::a11y::apply_high_contrast(&window_for_save, new_cfg.high_contrast);
            let old_bib = cfg_rc.borrow().bib_path.clone();
            if old_bib != new_cfg.bib_path {
                bib_for_save.settings_changed(new_cfg.bib_path.clone());
            }
            // CV elements were resolved once at startup, so changing this path
            // used to do nothing until the next launch, silently. It can be
            // applied live, so it is.
            let old_cv = cfg_rc.borrow().cv_elements_path.clone();
            if old_cv != new_cfg.cv_elements_path {
                preview_for_save.set_cv_elements_path(new_cfg.cv_elements_path.clone());
                match new_cfg.cv_elements_path.as_ref() {
                    Some(p) => {
                        let entries = crate::cv_mode::load_cv_entries(p);
                        editor.set_cv_entries(entries.clone());
                        citation_for_save.load_cv_entries(entries);
                    }
                    None => {
                        editor.set_cv_entries(Vec::new());
                        citation_for_save.load_cv_entries(Vec::new());
                    }
                }
                preview_for_save.trigger_compile();
            }

            // Everything else is live; these two are read once when the window
            // is built, so say so rather than appearing to have applied.
            let mut needs_restart: Vec<&str> = Vec::new();
            if new_cfg.work_dir != cfg_rc.borrow().work_dir {
                needs_restart.push("work folder");
            }
            if new_cfg.output_dir != cfg_rc.borrow().output_dir {
                needs_restart.push("output folder");
            }
            *cfg_rc.borrow_mut() = new_cfg;
            if !needs_restart.is_empty() {
                show_alert(
                    &window_for_save,
                    "Restart required",
                    &format!(
                        "The {} change takes effect after restarting Zerkalo.",
                        needs_restart.join(" and "),
                    ),
                );
            }
        });
        dialog.present();
    });

    // ── Menu: Help ──────────────────────────────────────────────────────

    let window_for_help = ctx.window.clone();
    let menu_popover_for_help = ctx.menu_popover.clone();
    let editor_for_help = ctx.editor_pane.clone();
    menus.menu_help_item.connect_clicked(move |_| {
        menu_popover_for_help.popdown();
        HelpWindow::new(&window_for_help, editor_for_help.is_cv_mode()).present();
    });

    // ── Menu: Keyboard shortcuts ────────────────────────────────────────
    // Reads keybindings.toml live, so it's the accurate list even after a
    // rebind — previously only reachable via its own shortcut.

    let window_for_keys = ctx.window.clone();
    let menu_popover_for_keys = ctx.menu_popover.clone();
    menus.menu_shortcuts_item.connect_clicked(move |_| {
        menu_popover_for_keys.popdown();
        super::show_dynamic_shortcuts_window(
            &window_for_keys,
            &crate::keybindings::Keybindings::load(),
        );
    });

    // ── Menu: What things do ─────────────────────────────────────────────
    // Same F1 overlay as the shortcut — this exists purely so it can be
    // *found*, not just remembered. Before this row, the only way to
    // discover the overlay was already knowing to press F1.

    let menu_popover_for_wtd = ctx.menu_popover.clone();
    let what_things_do_action = ctx.what_things_do_action.clone();
    menus.menu_what_things_do_item.connect_clicked(move |_| {
        menu_popover_for_wtd.popdown();
        if let Some(f) = what_things_do_action.borrow().as_ref() {
            f();
        }
    });

    // ── Menu: Take the tour ──────────────────────────────────────────────
    // Replays the first-run guided walkthrough on demand.

    let menu_popover_for_tour = ctx.menu_popover.clone();
    let take_tour_action = ctx.take_tour_action.clone();
    menus.menu_take_tour_item.connect_clicked(move |_| {
        menu_popover_for_tour.popdown();
        if let Some(f) = take_tour_action.borrow().as_ref() {
            f();
        }
    });

    // ── Menu: What's new ────────────────────────────────────────────────
    // The release-name window only ever appeared on first run and after an
    // upgrade; nothing let a user open it again.

    let window_for_whats_new = ctx.window.clone();
    let menu_popover_for_whats_new = ctx.menu_popover.clone();
    menus.menu_whats_new_item.connect_clicked(move |_| {
        menu_popover_for_whats_new.popdown();
        super::super::welcome_window::WelcomeWindow::new(&window_for_whats_new, false, None)
            .present();
    });

    // ── Menu: About ─────────────────────────────────────────────────────

    let window_for_about = ctx.window.clone();
    let menu_popover_for_about = ctx.menu_popover.clone();
    menus.menu_about_item.connect_clicked(move |_| {
        menu_popover_for_about.popdown();
        // An AdwAboutWindow rather than a plain message dialog: the repo link
        // is now clickable, the licence is stated, and the release name the
        // release process assigns is actually visible in the app.
        let about = adw::AboutWindow::builder()
            .transient_for(&window_for_about)
            .modal(true)
            .application_name("Zerkalo")
            .application_icon("io.github.calstfrancis.Zerkalo")
            .version(format!(
                "{} \u{201c}{}\u{201d}",
                env!("CARGO_PKG_VERSION"),
                super::super::welcome_window::RELEASE_NAME,
            ))
            .comments(
                "A contemplative Typst editor.\n\n\
                 Built with Rust · GTK4 · libadwaita · sourceview5.\n\
                 Embedded Typst compiler — no external binary required.",
            )
            .website("https://github.com/calstfrancis/zerkalo")
            .issue_url("https://github.com/calstfrancis/zerkalo/issues")
            .developer_name("Cal St Francis")
            .license_type(gtk4::License::MitX11)
            .build();
        about.present();
    });

    // ── Menu: Writing stats ─────────────────────────────────────────────

    let window_for_stats = ctx.window.clone();
    let writing_log_for_stats = ctx.writing_log.clone();
    let menu_popover_for_stats = ctx.menu_popover.clone();
    menus.menu_writing_stats_item.connect_clicked(move |_| {
        menu_popover_for_stats.popdown();
        let log = writing_log_for_stats.borrow();
        let body = format!(
            "Today: {}\nThis week: {}",
            words_phrase(log.total_today()),
            words_phrase(log.total_this_week()),
        );
        let dlg = crate::ui::confirm::Alert::new(
            Some(&window_for_stats),
            Some("Your writing"),
            Some(&body),
        );
        dlg.add_response("ok", "Close");
        dlg.present();
    });

    // ── Menu: Export ────────────────────────────────────────────────────

    let preview_for_export = ctx.preview_pane.clone();
    let window_for_export = ctx.window.clone();
    let menu_popover_for_export = ctx.menu_popover.clone();
    let current_config_for_export = ctx.current_config.clone();
    let project_root_for_export = ctx.project_root.clone();
    let cv_elements_for_export = ctx.effective_cv_elements.clone();
    let bib_for_export = ctx.effective_bib.clone();
    let editor_for_export = ctx.editor_pane.clone();
    menus.menu_export_item.connect_clicked(move |_| {
        menu_popover_for_export.popdown();
        super::autosave_now(&editor_for_export);
        let prefs = {
            let c = current_config_for_export.borrow();
            super::super::export_dialog::ExportPrefs {
                format: c.last_export_format,
                dir: c.last_export_dir.clone(),
                open_after: c.export_open_after,
                open_in_pereplyot: c.export_open_in_pereplyot,
                cited_refs: c.export_cited_refs,
                pdf_kind: c.export_pdf_kind,
            }
        };
        let cfg_for_save = current_config_for_export.clone();
        ExportDialog::new(
            &window_for_export,
            preview_for_export.root_file_path(),
            preview_for_export.output_dir(),
            project_root_for_export.clone(),
            cv_elements_for_export.clone(),
            bib_for_export.clone(),
            prefs,
            move |p| {
                let mut cfg = cfg_for_save.borrow_mut();
                cfg.last_export_format = p.format;
                cfg.last_export_dir = p.dir;
                cfg.export_open_after = p.open_after;
                cfg.export_open_in_pereplyot = p.open_in_pereplyot;
                cfg.export_cited_refs = p.cited_refs;
                cfg.export_pdf_kind = p.pdf_kind;
                let _ = cfg.save();
            },
        )
        .present();
    });

    // Hoisted above its uses (the print handlers just below, and the import
    // machinery further down around the sync button) so all of them — which
    // show in-progress and result toasts — can capture it.

    // ── Menu: Print ─────────────────────────────────────────────────────

    {
        let window_for_print = ctx.window.clone();
        let editor_for_print = ctx.editor_pane.clone();
        let preview_for_print = ctx.preview_pane.clone();
        let toast_for_print = ctx.toast_overlay.clone();
        let panel_for_print = ctx.error_panel.clone();
        let root_for_print = ctx.project_root.clone();
        let menu_popover_for_print = ctx.menu_popover.clone();
        let config_for_print = ctx.current_config.clone();

        // The hamburger item and the ctx.header button do the same thing, so
        // they share one closure rather than two that can drift.
        let open_print_sheet: Rc<dyn Fn()> = Rc::new(move || {
            print_from_preview(
                &window_for_print,
                &editor_for_print,
                &preview_for_print,
                &toast_for_print,
                &panel_for_print,
                &root_for_print,
                &config_for_print,
            );
        });

        let from_menu = open_print_sheet.clone();
        menus.menu_print_item.connect_clicked(move |_| {
            menu_popover_for_print.popdown();
            from_menu();
        });
        ctx.print_header_btn
            .connect_clicked(move |_| open_print_sheet());
    }
}

/// Document-level rows: Import PDF, templates, New, Open, Save, Save As,
/// Snapshots, Export for web.
pub(super) fn wire_document_menus(ctx: &MenuCtx, menus: &Menus) {
    // ── Menu: Import PDF ───────────────────────────────────────────────

    let window_for_pdf = ctx.window.clone();
    let editor_for_pdf = ctx.editor_pane.clone();
    let menu_popover_for_pdf = ctx.menu_popover.clone();
    let work_dir_for_pdf = ctx.project_root.clone();
    menus.menu_import_pdf_item.connect_clicked(move |_| {
        menu_popover_for_pdf.popdown();
        let dialog = gtk4::FileDialog::new();
        dialog.set_title("Import PDF file");
        let filter = gtk4::FileFilter::new();
        filter.set_name(Some("PDF files (*.pdf)"));
        filter.add_pattern("*.pdf");
        let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
        filters.append(&filter);
        dialog.set_filters(Some(&filters));
        dialog.set_initial_folder(Some(&gtk4::gio::File::for_path(&work_dir_for_pdf)));
        let win2 = window_for_pdf.clone();
        let ep2 = editor_for_pdf.clone();
        let win_ref = win2.clone();
        dialog.open(
            Some(&win_ref),
            None::<&gtk4::gio::Cancellable>,
            move |result| {
                if let Ok(file) = result {
                    if let Some(input_path) = file.path() {
                        run_pdf_import(&win2, &ep2, input_path);
                    }
                }
            },
        );
    });

    // ── Menu: New from template ─────────────────────────────────────────

    let window_for_template = ctx.window.clone();
    let editor_for_template = ctx.editor_pane.clone();
    let menu_popover_for_template = ctx.menu_popover.clone();
    let project_root_for_template = ctx.project_root.clone();
    let cfg_for_template = ctx.current_config.clone();
    menus.menu_new_template_item.connect_clicked(move |_| {
        menu_popover_for_template.popdown();
        let last_advanced = cfg_for_template.borrow().last_used_advanced;
        let dlg = TemplateDialog::new(
            &window_for_template,
            &project_root_for_template,
            last_advanced,
        );
        {
            let cfg = cfg_for_template.borrow();
            dlg.set_bib_path(cfg.bib_path.clone());
            dlg.preselect_locked_identity(
                &cfg.locked_author.clone(),
                &cfg.locked_affiliation.clone(),
            );
        }
        {
            let cfg2 = cfg_for_template.clone();
            dlg.set_on_advanced_toggle(move |expanded| {
                let mut c = cfg2.borrow_mut();
                c.last_used_advanced = expanded;
                let _ = c.save();
            });
        }
        {
            let cfg = cfg_for_template.clone();
            dlg.set_on_lock_identity(move |author, affiliation| {
                let mut c = cfg.borrow_mut();
                c.locked_author = author;
                c.locked_affiliation = affiliation;
                let _ = c.save();
            });
        }
        let ep = editor_for_template.clone();
        dlg.set_on_create(move |path| {
            if let Ok(content) = std::fs::read_to_string(&path) {
                ep.open_file(path, &content);
            }
        });
        dlg.present();
    });

    // ── Menu: Change document style ──────────────────────────────────────

    let window_for_reapply = ctx.window.clone();
    let editor_for_reapply = ctx.editor_pane.clone();
    let menu_popover_for_reapply = ctx.menu_popover.clone();
    let project_root_for_reapply = ctx.project_root.clone();
    let cfg_for_reapply = ctx.current_config.clone();
    let toast_for_reapply = ctx.toast_overlay.clone();
    menus.menu_reapply_template_item.connect_clicked(move |_| {
        menu_popover_for_reapply.popdown();
        open_template_for_active_document(
            &window_for_reapply,
            &editor_for_reapply,
            &toast_for_reapply,
            &project_root_for_reapply,
            &cfg_for_reapply,
        );
    });

    // ── Menu: Repair Template Markers ───────────────────────────────────

    let editor_for_repair = ctx.editor_pane.clone();
    let window_for_repair = ctx.window.clone();
    let menu_popover_for_repair = ctx.menu_popover.clone();
    menus.menu_repair_markers_item.connect_clicked(move |_| {
        menu_popover_for_repair.popdown();
        let Some(path) = editor_for_repair.get_active_path() else {
            return;
        };
        let (title, body) = match super::super::template_dialog::repair_template_markers(&path) {
            Ok(true) => {
                if let Ok(new_content) = std::fs::read_to_string(&path) {
                    editor_for_repair.reload_file(path, &new_content);
                }
                (
                    "Marker repaired",
                    "The body marker was re-inserted. A backup was saved as .typ.bak.".to_string(),
                )
            }
            Ok(false) => (
                "Marker already present",
                "The file already contains a valid body marker. No changes were made.".to_string(),
            ),
            Err(e) => ("Couldn't repair the marker", e),
        };
        let dlg =
            crate::ui::confirm::Alert::new(Some(&window_for_repair), Some(title), Some(&body));
        dlg.add_response("ok", "OK");
        dlg.set_default_response(Some("ok"));
        dlg.present();
    });

    // ── Menu: New document ──────────────────────────────────────────────

    let window_for_new = ctx.window.clone();
    let editor_for_new = ctx.editor_pane.clone();
    let work_dir_for_new = ctx.project_root.clone();
    let menu_popover_for_new = ctx.menu_popover.clone();
    menus.menu_new_item.connect_clicked(move |_| {
        menu_popover_for_new.popdown();
        let ep_c = editor_for_new.clone();
        let suggested = super::super::name_prompt::suggest_free_name(&work_dir_for_new, "Untitled");
        super::super::name_prompt::ask_document_name(
            &window_for_new,
            &work_dir_for_new,
            "New document",
            "Create",
            &suggested,
            move |path| {
                let title = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let content = format!("= {title}\n\n");
                if std::fs::write(&path, &content).is_ok() {
                    ep_c.open_file(path, &content);
                }
            },
        );
    });

    // ── Menu: Open file ─────────────────────────────────────────────────

    let window_for_open = ctx.window.clone();
    let editor_for_open_file = ctx.editor_pane.clone();
    let menu_popover_for_open = ctx.menu_popover.clone();
    menus.menu_open_item.connect_clicked(move |_| {
        menu_popover_for_open.popdown();
        let dialog = gtk4::FileDialog::new();
        dialog.set_title("Open file");
        let filter = gtk4::FileFilter::new();
        filter.set_name(Some("Typst files (*.typ)"));
        filter.add_pattern("*.typ");
        let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
        filters.append(&filter);
        dialog.set_filters(Some(&filters));
        let win_c = window_for_open.clone();
        let ep_c = editor_for_open_file.clone();
        dialog.open(
            Some(&win_c),
            None::<&gtk4::gio::Cancellable>,
            move |result| {
                if let Ok(file) = result {
                    if let Some(path) = file.path() {
                        if let Ok(content) = std::fs::read_to_string(&path) {
                            ep_c.open_file(path, &content);
                        }
                    }
                }
            },
        );
    });

    // ── Menu: Save ──────────────────────────────────────────────────────

    let editor_for_menu_save = ctx.editor_pane.clone();
    let preview_for_menu_save = ctx.preview_pane.clone();
    let menu_popover_for_save = ctx.menu_popover.clone();
    let root_for_menu_save = ctx.project_root.clone();
    menus.menu_save_item.connect_clicked(move |_| {
        menu_popover_for_save.popdown();
        save_active(
            &editor_for_menu_save,
            &preview_for_menu_save,
            &root_for_menu_save,
        );
    });

    // ── Menu: Save As ───────────────────────────────────────────────────

    let window_for_save_as = ctx.window.clone();
    let editor_for_save_as = ctx.editor_pane.clone();
    let preview_for_save_as = ctx.preview_pane.clone();
    let menu_popover_for_save_as = ctx.menu_popover.clone();
    let work_dir_for_save_as = ctx.project_root.clone();
    let toast_for_save_as = ctx.toast_overlay.clone();
    menus.menu_save_as_item.connect_clicked(move |_| {
        menu_popover_for_save_as.popdown();
        let Some(content) = editor_for_save_as.get_active_content() else {
            return;
        };
        // Stay inside the Zerkalo folder: next to the current file when it's
        // already in there (so relative #include/#image paths keep working),
        // otherwise at the folder's top level.
        let active = editor_for_save_as.get_active_path();
        let dir = active
            .as_ref()
            .and_then(|p| p.parent())
            .filter(|d| d.starts_with(&work_dir_for_save_as))
            .map(|d| d.to_path_buf())
            .unwrap_or_else(|| work_dir_for_save_as.clone());
        let base = active
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| format!("{} copy", s.to_string_lossy()))
            .unwrap_or_else(|| "Untitled".to_string());
        let suggested = super::super::name_prompt::suggest_free_name(&dir, &base);
        let ep_c = editor_for_save_as.clone();
        let pv_c = preview_for_save_as.clone();
        let toast_c = toast_for_save_as.clone();
        super::super::name_prompt::ask_document_name(
            &window_for_save_as,
            &dir,
            "Save as",
            "Save",
            &suggested,
            move |path| match crate::error::atomic_write(&path, content.as_bytes()) {
                Ok(()) => {
                    ep_c.open_file(path.clone(), &content);
                    pv_c.set_root_file(path);
                    pv_c.trigger_compile();
                }
                Err(e) => {
                    let t = adw::Toast::new(&format!(
                        "Couldn't save the copy — {}.",
                        crate::error::io_reason(&e)
                    ));
                    t.set_timeout(6);
                    toast_c.say(t);
                }
            },
        );
    });

    // ── Menu: Duplicate ─────────────────────────────────────────────────

    let window_for_dup = ctx.window.clone();
    let editor_for_dup = ctx.editor_pane.clone();
    let menu_popover_for_dup = ctx.menu_popover.clone();
    let toast_for_dup = ctx.toast_overlay.clone();
    let library_for_dup = ctx.library.clone();
    let library_window_for_dup = ctx.library_window.clone();
    menus.menu_duplicate_item.connect_clicked(move |_| {
        menu_popover_for_dup.popdown();
        let Some(path) = editor_for_dup.get_active_path() else {
            return;
        };
        let text = editor_for_dup.content_of(&path);
        let ep_c = editor_for_dup.clone();
        let lw_c = library_window_for_dup.clone();
        let toast_c = toast_for_dup.clone();
        super::super::duplicate::ask_and_duplicate(
            &window_for_dup,
            library_for_dup.clone(),
            &path,
            text,
            move |copy| {
                if let Ok(content) = std::fs::read_to_string(&copy) {
                    ep_c.open_file(copy, &content);
                }
                lw_c.refresh();
            },
            move |msg| {
                let t = adw::Toast::new(&msg);
                t.set_timeout(6);
                toast_c.say(t);
            },
        );
    });

    // ── Menu: Browse Snapshots ──────────────────────────────────────────

    let window_for_snap = ctx.window.clone();
    let editor_for_snap = ctx.editor_pane.clone();
    let root_for_snap = ctx.project_root.clone();
    let menu_popover_for_snap = ctx.menu_popover.clone();
    menus.menu_snapshots_item.connect_clicked(move |_| {
        menu_popover_for_snap.popdown();
        let Some(path) = editor_for_snap.get_active_path() else {
            return;
        };
        let content = editor_for_snap.get_active_content().unwrap_or_default();
        let dialog = SnapshotDialog::new(&window_for_snap, &root_for_snap, &path, &content);
        let ep = editor_for_snap.clone();
        let pp_path = path.clone();
        let win_for_restore = window_for_snap.clone();
        dialog.set_on_restore(move |text| {
            restore_snapshot_with_confirm(&win_for_restore, &ep, &pp_path, text);
        });
        dialog.present();
    });

    // ── Menu: Recover ─────────────────────────────────────────────────────

    {
        let (window, editor, root, pop) = (
            ctx.window.clone(),
            ctx.editor_pane.clone(),
            ctx.project_root.clone(),
            ctx.menu_popover.clone(),
        );
        let lw = ctx.library_window.clone();
        let get_latest = ctx.get_latest_btn.clone();
        menus.menu_recover_item.connect_clicked(move |_| {
            pop.popdown();
            let document = editor
                .get_active_path()
                .map(|p| (p, editor.get_active_content().unwrap_or_default()));
            let (lw_trash, get_latest) = (lw.clone(), get_latest.clone());
            let (ed_open, ed_replace) = (editor.clone(), editor.clone());
            let active = editor.get_active_path();
            super::super::recover_window::show(
                &window,
                super::super::recover_window::RecoverInput {
                    project_root: root.clone(),
                    document,
                },
                super::super::recover_window::RecoverActions {
                    open_trash: Rc::new(move || lw_trash.show_trash()),
                    get_latest: Rc::new(move || get_latest.emit_clicked()),
                    open_file: Rc::new(move |p| {
                        if let Ok(text) = std::fs::read_to_string(&p) {
                            ed_open.open_file(p, &text);
                        }
                    }),
                    replace_active_text: Rc::new(move |text| {
                        if let Some(p) = &active {
                            ed_replace.set_content(p, &text);
                        }
                    }),
                },
            );
        });
    }

    // ── Menu: File history ────────────────────────────────────────────────

    let window_for_history = ctx.window.clone();
    let editor_for_history = ctx.editor_pane.clone();
    let root_for_history = ctx.project_root.clone();
    let menu_popover_for_history = ctx.menu_popover.clone();
    menus.menu_history_item.connect_clicked(move |_| {
        menu_popover_for_history.popdown();
        let Some(path) = editor_for_history.get_active_path() else {
            return;
        };
        show_file_history_window(&window_for_history, &root_for_history, &path);
    });

    // ── Menu: Reference manager ──────────────────────────────────────────

    let window_for_refs = ctx.window.clone();
    let ref_manager_for_menu = ctx.ref_manager.clone();
    let menu_popover_for_refs = ctx.menu_popover.clone();
    menus.menu_refs_item.connect_clicked(move |_| {
        menu_popover_for_refs.popdown();
        show_ref_manager_window(&window_for_refs, &ref_manager_for_menu);
    });

    // ── Menu: Dependency graph ───────────────────────────────────────────

    let window_for_depgraph = ctx.window.clone();
    let dep_graph_for_menu = ctx.dep_graph.clone();
    let menu_popover_for_depgraph = ctx.menu_popover.clone();
    menus.menu_depgraph_item.connect_clicked(move |_| {
        menu_popover_for_depgraph.popdown();
        show_dep_graph_window(&window_for_depgraph, &dep_graph_for_menu);
    });

    // ── Menu: Insert table ───────────────────────────────────────────────

    let window_for_table = ctx.window.clone();
    let editor_for_table = ctx.editor_pane.clone();
    let menu_popover_for_table = ctx.menu_popover.clone();
    menus.menu_table_item.connect_clicked(move |_| {
        menu_popover_for_table.popdown();
        let dialog = TableDialog::new(&window_for_table);
        let ep = editor_for_table.clone();
        dialog.set_on_insert(move |code| {
            ep.insert_at_cursor(&code);
        });
        dialog.present();
    });

    // ── Menu: Bible references and the hand-in check ────────────────────

    let editor_for_tidy = ctx.editor_pane.clone();
    let toast_for_tidy = ctx.toast_overlay.clone();
    let menu_popover_for_tidy = ctx.menu_popover.clone();
    menus.menu_tidy_refs_item.connect_clicked(move |_| {
        menu_popover_for_tidy.popdown();
        let Some(text) = editor_for_tidy.active_text() else {
            return;
        };
        let edits = crate::scripture::tidy(&text);
        let message = match edits.len() {
            0 if crate::scripture::find(&text).is_empty() => {
                "No Bible references found.".to_string()
            }
            0 => "Every Bible reference is already written the usual way.".to_string(),
            n if editor_for_tidy.edit_active_text(&text, &edits) => format!(
                "Tidied {n} Bible reference{}. Ctrl+Z puts {} back.",
                if n == 1 { "" } else { "s" },
                if n == 1 { "it" } else { "them" },
            ),
            _ => return,
        };
        toast_for_tidy.say(adw::Toast::new(&message));
    });

    let editor_for_index = ctx.editor_pane.clone();
    let toast_for_index = ctx.toast_overlay.clone();
    let menu_popover_for_index = ctx.menu_popover.clone();
    menus.menu_scripture_index_item.connect_clicked(move |_| {
        menu_popover_for_index.popdown();
        let Some(text) = editor_for_index.active_text() else {
            return;
        };
        let edits = crate::scripture::index_edits(&text);
        let message = if edits.is_empty() {
            "The index of ancient sources is already set up.".to_string()
        } else if editor_for_index.edit_active_text(&text, &edits) {
            let found = crate::scripture::find(&crate::scripture::apply(&text, &edits)).len();
            format!(
                "Index of ancient sources added at the end{}.",
                match found {
                    0 => ", ready for your first reference".to_string(),
                    1 => " with 1 reference".to_string(),
                    n => format!(" with {n} references"),
                }
            )
        } else {
            return;
        };
        toast_for_index.say(adw::Toast::new(&message));
    });

    let editor_for_ancient = ctx.editor_pane.clone();
    let toast_for_ancient = ctx.toast_overlay.clone();
    let menu_popover_for_ancient = ctx.menu_popover.clone();
    menus.menu_ancient_item.connect_clicked(move |_| {
        menu_popover_for_ancient.popdown();
        let Some(text) = editor_for_ancient.active_text() else {
            return;
        };
        let edits = crate::ancient::helper_edits(&text);
        let message = if edits.is_empty() {
            "The ancient sources helper is already set up."
        } else if editor_for_ancient.edit_active_text(&text, &edits) {
            "Ancient sources helper added. Write #src(\"Ant.\", \"18.116\") to cite a work; the abbreviations list goes before the bibliography."
        } else {
            return;
        };
        toast_for_ancient.say(adw::Toast::new(message));
    });

    let window_for_check = ctx.window.clone();
    let editor_for_check = ctx.editor_pane.clone();
    let preview_for_check = ctx.preview_pane.clone();
    let toast_for_check = ctx.toast_overlay.clone();
    let menu_popover_for_check = ctx.menu_popover.clone();
    menus.menu_hand_in_check_item.connect_clicked(move |_| {
        menu_popover_for_check.popdown();
        super::super::hand_in_dialog::run(
            &window_for_check,
            &editor_for_check,
            &preview_for_check,
            &toast_for_check,
        );
    });

    // ── Sync button ─────────────────────────────────────────────────────

    let window_for_sync = ctx.window.clone();
    let sync_btn_ref = ctx.sync_btn.clone();
    let sync_badge_ref = ctx.sync_badge.clone();
    let editor_for_sync = ctx.editor_pane.clone();
    let toast_for_sync_closure = ctx.toast_overlay.clone();

    if let Some(ref bib_path) = *ctx.auto_detected_bib.borrow() {
        let name = bib_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("refs.bib")
            .to_string();
        let t = adw::Toast::new(&format!("Loaded bibliography: {name}"));
        t.set_timeout(4);
        ctx.toast_overlay.say(t);
    }

    // ── Menu: Export writing history ────────────────────────────────────
    {
        let pop = ctx.menu_popover.clone();
        let win = ctx.window.clone();
        let toast = ctx.toast_overlay.clone();
        let root = ctx.project_root.clone();
        let ep = ctx.editor_pane.clone();
        let backup = super::backup_now(&ctx.sync_btn);
        menus.menu_writing_history_item.connect_clicked(move |_| {
            pop.popdown();
            super::super::history_export::run(
                &win,
                &toast,
                &root,
                ep.get_active_path(),
                backup.clone(),
            );
        });
    }

    // ── Menu: Export for web ────────────────────────────────────────────
    {
        let ep = ctx.editor_pane.clone();
        let win = ctx.window.clone();
        let pop = ctx.menu_popover.clone();
        let toast = ctx.toast_overlay.clone();
        menus.menu_export_web_item.connect_clicked(move |_| {
            pop.popdown();
            let Some(input_path) = ep.get_active_path() else {
                return;
            };
            let dialog = gtk4::FileDialog::builder()
                .title("Export for web")
                .modal(true)
                .initial_name(
                    input_path
                        .with_extension("html")
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("output.html"),
                )
                .build();
            let win_c = win.clone();
            let toast_c = toast.clone();
            dialog.save(
                Some(&win_c),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    let Ok(gfile) = result else { return };
                    let Some(out_path) = gfile.path() else { return };
                    match crate::web_export::export_for_web(&input_path, &out_path) {
                        Ok(()) => {
                            let t = adw::Toast::new("Exported for web");
                            t.set_timeout(3);
                            toast_c.say(t);
                        }
                        Err(e) => {
                            tracing::warn!("Web export failed: {e}");
                            let t = adw::Toast::new(
                                "Couldn't export for the web — check that you can write to \
                                 that folder and that pandoc is installed.",
                            );
                            t.set_timeout(6);
                            toast_c.say(t);
                        }
                    }
                },
            );
        });
    }
    let config_for_sync = ctx.current_config.clone();
    let project_root_for_sync_fallback = ctx.project_root.clone();

    // ── Get latest from GitHub ──────────────────────────────────────────
    // For sitting down at another computer: bring everything backed up online
    // down to this one, sending nothing back.
    {
        let (editor, window, toasts, badge, cfg, pop) = (
            ctx.editor_pane.clone(),
            ctx.window.clone(),
            ctx.toast_overlay.clone(),
            ctx.sync_badge.clone(),
            ctx.current_config.clone(),
            ctx.menu_popover.clone(),
        );
        let project_root = ctx.project_root.clone();
        menus.menu_get_latest_item.connect_clicked(move |_| {
            pop.popdown();
            // Anything typed but not saved is written first, so the files that
            // arrive can never land on top of unsaved words.
            let failed = editor.save_all_modified();
            if !failed.is_empty() {
                let t = adw::Toast::new(
                    "Couldn't save your open documents first — nothing was changed",
                );
                t.set_timeout(6);
                toasts.say(t);
                return;
            }
            let root =
                git_sync::git_repo_root(&project_root).unwrap_or_else(|| project_root.clone());
            if !git_sync::has_remote(&root) {
                let wizard = super::super::setup_wizard::SetupWizard::new(&window, &root);
                wizard.present();
                return;
            }
            let (window, toasts, badge, cfg) =
                (window.clone(), toasts.clone(), badge.clone(), cfg.clone());
            crate::secret_store::with_token(move |token| {
                do_pull(root, window, toasts, badge, token, cfg);
            });
        });
    }
    // Replace this computer's copy with GitHub's (kept-copy first, after asking).
    {
        let (editor, window, toasts, badge, cfg, pop) = (
            ctx.editor_pane.clone(),
            ctx.window.clone(),
            ctx.toast_overlay.clone(),
            ctx.sync_badge.clone(),
            ctx.current_config.clone(),
            ctx.menu_popover.clone(),
        );
        let project_root = ctx.project_root.clone();
        menus
            .menu_replace_with_online_item
            .connect_clicked(move |_| {
                pop.popdown();
                let failed = editor.save_all_modified();
                if !failed.is_empty() {
                    let t = adw::Toast::new(
                        "Couldn't save your open documents first — nothing was changed",
                    );
                    t.set_timeout(6);
                    toasts.say(t);
                    return;
                }
                let root =
                    git_sync::git_repo_root(&project_root).unwrap_or_else(|| project_root.clone());
                if !git_sync::has_remote(&root) {
                    super::super::setup_wizard::SetupWizard::new(&window, &root).present();
                    return;
                }
                confirm_force_pull(&window, &toasts, &badge, root, cfg.clone());
            });
    }
    // On start-up, offer newer writing that's waiting online.
    offer_waiting_work(
        ctx.project_root.clone(),
        ctx.window.clone(),
        ctx.toast_overlay.clone(),
        ctx.sync_badge.clone(),
        ctx.current_config.clone(),
    );

    ctx.sync_btn.connect_clicked(move |_| {
        let failed = editor_for_sync.save_all_modified();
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
            let t = adw::Toast::new(&format!("Backup stopped — couldn't save: {names}"));
            t.set_timeout(6);
            toast_for_sync_closure.say(t);
            return;
        }
        let root = editor_for_sync
            .get_active_path()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .and_then(|dir| git_sync::git_repo_root(&dir))
            .unwrap_or_else(|| project_root_for_sync_fallback.clone());
        let win = window_for_sync.clone();
        let btn = sync_btn_ref.clone();
        let badge = sync_badge_ref.clone();
        let toasts = toast_for_sync_closure.clone();
        let cfg_rc = config_for_sync.clone();

        if !git_sync::has_remote(&root) {
            // No remote configured yet — send the user through the full
            // Setup Wizard (GitHub sign-in, folder backup, etc.) rather than
            // the bare "paste a git URL" dialog, which has no sign-in path
            // and assumes the user already has a URL to paste. The wizard
            // does its own push once finished, so there's nothing to chain
            // into afterward — just restore the button.
            let wizard = super::super::setup_wizard::SetupWizard::new(&win, &root);
            let btn_reenable = btn.clone();
            wizard.window().connect_destroy(move |_| {
                btn_reenable.set_sensitive(true);
            });

            btn.set_sensitive(false);
            wizard.present();
            return;
        }

        if !super::sync::auto_sync_allowed(&root) {
            // A git folder that isn't the work folder: say what backing it up
            // means before Zerkalo starts committing and pushing it.
            let name = root
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| root.display().to_string());
            let dlg = crate::ui::confirm::Alert::new(
                Some(&win),
                Some(&format!("Back up \u{201c}{name}\u{201d} with Zerkalo?")),
                Some(
                    "This folder is a git project of its own. Backing it up saves every file in \
                     it as a version and sends it to its online copies, now and again \
                     automatically while you write.",
                ),
            );
            dlg.add_response("cancel", "Not now");
            dlg.add_response("backup", "Back it up");
            dlg.set_default_response(Some("cancel"));
            dlg.set_close_response("cancel");
            dlg.connect_response(None, move |dlg, response| {
                dlg.close();
                if response == "backup" {
                    super::sync::allow_auto_sync(&root);
                    let (root, win, toasts, btn, badge, cfg_rc) = (
                        root.clone(),
                        win.clone(),
                        toasts.clone(),
                        btn.clone(),
                        badge.clone(),
                        cfg_rc.clone(),
                    );
                    crate::secret_store::with_token(move |token| {
                        do_sync(root, win, toasts, btn, badge, token, cfg_rc);
                    });
                } else {
                    btn.set_sensitive(true);
                }
            });
            dlg.present();
            return;
        }

        crate::secret_store::with_token(move |token| {
            do_sync(root, win, toasts, btn, badge, token, cfg_rc);
        });
    });
}

/// A change in word count, said kindly: cutting words is editing, not loss.
fn words_phrase(net: i32) -> String {
    let n = net.unsigned_abs();
    let words = if n == 1 { "word" } else { "words" };
    match net {
        0 => "no change in length yet".to_string(),
        x if x > 0 => format!("{n} {words} added"),
        _ => format!("{n} {words} trimmed"),
    }
}

#[cfg(test)]
mod words_phrase_tests {
    use super::words_phrase;

    #[test]
    fn cutting_is_trimming_not_a_negative_number() {
        assert_eq!(words_phrase(430), "430 words added");
        assert_eq!(words_phrase(1), "1 word added");
        assert_eq!(words_phrase(-120), "120 words trimmed");
        assert_eq!(words_phrase(0), "no change in length yet");
    }
}
