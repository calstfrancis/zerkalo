use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Label, ListBox, ListBoxRow, Orientation};
use libadwaita as adw;

use crate::config::{Config, Theme};
use crate::i18n::{tr, tr_args};

/// Shows a notice on top of the settings, in the same window. Everything in
/// this dialog reports through here, so its messages all look alike.
fn notice(parent: &gtk4::Window, heading: &str, body: &str) {
    super::confirm::notice(Some(parent), heading, body);
}

/// Clears and rebuilds `lb`'s rows from `selected_langs`, wiring each row's
/// remove button to mutate the shared list and rebuild again — a plain
/// function (rather than a closure) so it can call itself for every row
/// without the self-referential-closure problem that caused rows added after
/// the first removal to end up without working remove buttons.
fn rebuild_lang_rows(lb: &ListBox, selected_langs: &Rc<RefCell<Vec<String>>>) {
    while let Some(row) = lb.row_at_index(0) {
        lb.remove(&row);
    }
    for (i, lang) in selected_langs.borrow().iter().enumerate() {
        let row = ListBoxRow::new();
        row.set_activatable(false);
        let hbox = GtkBox::new(Orientation::Horizontal, 8);
        hbox.set_margin_start(12);
        hbox.set_margin_end(8);
        hbox.set_margin_top(6);
        hbox.set_margin_bottom(6);
        let lbl = Label::new(Some(lang));
        lbl.set_hexpand(true);
        lbl.set_xalign(0.0);
        let rm_btn = Button::from_icon_name("list-remove-symbolic");
        rm_btn.add_css_class("flat");
        rm_btn.set_tooltip_text(Some(&tr("settings-remove-language-tooltip")));
        rm_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
            "settings-remove-language-tooltip",
        ))]);
        let sl = selected_langs.clone();
        let lb2 = lb.clone();
        rm_btn.connect_clicked(move |_| {
            sl.borrow_mut().remove(i);
            rebuild_lang_rows(&lb2, &sl);
        });
        hbox.append(&lbl);
        hbox.append(&rm_btn);
        row.set_child(Some(&hbox));
        lb.append(&row);
    }
}

pub struct SettingsDialog {
    dialog: adw::Dialog,
    window: gtk4::Window,
    on_save: Rc<RefCell<Option<Box<dyn Fn(Config)>>>>,
    on_preview: Rc<RefCell<Option<Box<dyn Fn(Config)>>>>,
    on_open_font_manager: Rc<RefCell<Option<Box<dyn Fn()>>>>,
    on_open_setup_wizard: Rc<RefCell<Option<Box<dyn Fn()>>>>,
    on_open_backup_locations: Rc<RefCell<Option<Box<dyn Fn()>>>>,
}

impl SettingsDialog {
    pub fn new(parent: &impl IsA<gtk4::Window>, current: &Config) -> Self {
        // Settings open as a dialog inside the main window (libadwaita 1.5),
        // which becomes a sheet when the window is narrow. `window` is the main
        // window: file pickers, notices and sign-in open over it, and the
        // dialog stacks above whatever else is open there.
        let window: gtk4::Window = parent.upcast_ref::<gtk4::Window>().clone();
        let dialog = adw::Dialog::builder()
            .title(tr("settings-window-title"))
            .content_width(700)
            .content_height(700)
            .build();

        let on_save: Rc<RefCell<Option<Box<dyn Fn(Config)>>>> = Rc::new(RefCell::new(None));
        let on_preview: Rc<RefCell<Option<Box<dyn Fn(Config)>>>> = Rc::new(RefCell::new(None));
        let on_open_font_manager: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let on_open_setup_wizard: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let on_open_backup_locations: Rc<RefCell<Option<Box<dyn Fn()>>>> =
            Rc::new(RefCell::new(None));
        // Set by Save so the close-request revert below leaves the newly saved
        // appearance alone.
        let saved_flag = Rc::new(std::cell::Cell::new(false));

        // ── Header bar ──────────────────────────────────────────────────────

        let header = adw::HeaderBar::new();
        header.add_css_class("fond-chrome");
        header.set_show_end_title_buttons(false);

        let cancel_btn = Button::with_label(&tr("settings-cancel"));
        header.pack_start(&cancel_btn);

        let save_btn = Button::with_label(&tr("settings-save"));
        save_btn.add_css_class("suggested-action");
        header.pack_end(&save_btn);

        // ── Groups ───────────────────────────────────────────────────────────

        // Folders
        let folders_group = adw::PreferencesGroup::new();
        folders_group.set_title(&tr("settings-folders-title"));

        let work_dir_row = adw::EntryRow::new();
        work_dir_row.set_title(&tr("settings-work-folder-title"));
        work_dir_row.set_text(current.work_dir.to_str().unwrap_or(""));

        let work_dir_btn = Button::from_icon_name("document-open-symbolic");
        work_dir_btn.set_valign(Align::Center);
        work_dir_btn.add_css_class("flat");
        work_dir_btn.set_tooltip_text(Some(&tr("settings-browse-folder-tooltip")));
        work_dir_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
            "settings-browse-work-folder-a11y",
        ))]);
        let work_dir_row_c = work_dir_row.clone();
        let win_c = window.clone();
        work_dir_btn.connect_clicked(move |_| {
            let row = work_dir_row_c.clone();
            let fd = gtk4::FileDialog::new();
            fd.select_folder(
                Some(&win_c),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            row.set_text(path.to_str().unwrap_or(""));
                        }
                    }
                },
            );
        });
        work_dir_row.add_suffix(&work_dir_btn);
        folders_group.add(&work_dir_row);

        let output_dir_row = adw::EntryRow::new();
        output_dir_row.set_title(&tr("settings-output-folder-title"));
        output_dir_row.set_text(
            current
                .output_dir
                .as_deref()
                .and_then(|p| p.to_str())
                .unwrap_or(""),
        );

        let output_dir_btn = Button::from_icon_name("document-open-symbolic");
        output_dir_btn.set_valign(Align::Center);
        output_dir_btn.add_css_class("flat");
        output_dir_btn.set_tooltip_text(Some(&tr("settings-browse-folder-tooltip")));
        output_dir_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
            "settings-browse-output-folder-a11y",
        ))]);
        let output_dir_row_c = output_dir_row.clone();
        let win_c2 = window.clone();
        output_dir_btn.connect_clicked(move |_| {
            let row = output_dir_row_c.clone();
            let fd = gtk4::FileDialog::new();
            fd.select_folder(
                Some(&win_c2),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            row.set_text(path.to_str().unwrap_or(""));
                        }
                    }
                },
            );
        });
        output_dir_row.add_suffix(&output_dir_btn);
        folders_group.add(&output_dir_row);

        let windows_group = adw::PreferencesGroup::new();
        windows_group.set_title(&tr("settings-windows-title"));
        let single_window_row = adw::SwitchRow::new();
        single_window_row.set_title(&tr("settings-single-window-title"));
        single_window_row.set_subtitle(&tr("settings-single-window-subtitle"));
        single_window_row.set_active(current.single_window);
        windows_group.add(&single_window_row);

        // Compilation
        let compile_group = adw::PreferencesGroup::new();
        compile_group.set_title(&tr("settings-compilation-title"));

        let debounce_spin = adw::SpinRow::with_range(100.0, 5000.0, 50.0);
        debounce_spin.set_title(&tr("settings-compile-delay-title"));
        debounce_spin.set_subtitle(&tr("settings-compile-delay-subtitle"));
        debounce_spin.set_value(current.debounce_ms as f64);

        // 2-way pill: Auto | Manual
        let btn_auto = gtk4::ToggleButton::with_label(&tr("settings-compile-mode-auto"));
        let btn_manual = gtk4::ToggleButton::with_label(&tr("settings-compile-mode-manual"));
        btn_manual.set_group(Some(&btn_auto));

        if current.auto_compile {
            btn_auto.set_active(true);
        } else {
            btn_manual.set_active(true);
        }

        let pill_box = GtkBox::new(Orientation::Horizontal, 0);
        pill_box.add_css_class("linked");
        pill_box.set_valign(Align::Center);
        pill_box.append(&btn_auto);
        pill_box.append(&btn_manual);

        let compile_mode_row = adw::ActionRow::new();
        compile_mode_row.set_title(&tr("settings-compile-trigger-title"));
        compile_mode_row.set_subtitle(&tr("settings-compile-trigger-subtitle"));
        compile_mode_row.add_suffix(&pill_box);
        compile_mode_row.set_activatable_widget(Some(&btn_auto));

        compile_group.add(&debounce_spin);
        compile_group.add(&compile_mode_row);

        // Appearance
        let editor_group = adw::PreferencesGroup::new();
        editor_group.set_title(&tr("settings-appearance-title"));

        let theme_system = tr("settings-theme-system");
        let theme_light = tr("settings-theme-light");
        let theme_dark = tr("settings-theme-dark");
        let theme_model = gtk4::StringList::new(&[&theme_system, &theme_light, &theme_dark]);
        let theme_row = adw::ComboRow::new();
        theme_row.set_title(&tr("settings-color-scheme-title"));
        theme_row.set_model(Some(&theme_model));
        let theme_idx = match current.theme {
            Theme::System => 0u32,
            Theme::Light => 1u32,
            Theme::Dark => 2u32,
        };
        theme_row.set_selected(theme_idx);
        editor_group.add(&theme_row);

        // Editor
        let font_group = adw::PreferencesGroup::new();
        font_group.set_title(&tr("settings-editor-title"));

        let font_desc = gtk4::pango::FontDescription::from_string(&format!(
            "{} {}",
            current.editor_font_family, current.editor_font_size
        ));
        let font_dialog = gtk4::FontDialog::new();
        let font_btn = gtk4::FontDialogButton::new(Some(font_dialog));
        font_btn.set_font_desc(&font_desc);
        font_btn.set_valign(Align::Center);
        let font_row = adw::ActionRow::new();
        font_row.set_title(&tr("settings-editor-font-title"));
        font_row.set_subtitle(&tr("settings-editor-font-subtitle"));
        font_row.add_suffix(&font_btn);
        font_row.set_activatable_widget(Some(&font_btn));

        let tab_spin = adw::SpinRow::with_range(1.0, 8.0, 1.0);
        tab_spin.set_title(&tr("settings-tab-width-title"));
        tab_spin.set_subtitle(&tr("settings-tab-width-subtitle"));
        tab_spin.set_value(current.editor_tab_width as f64);

        let ws_row = adw::SwitchRow::new();
        ws_row.set_title(&tr("settings-show-whitespace-title"));
        ws_row.set_active(current.editor_show_whitespace);

        let spacing_compact = tr("settings-spacing-compact");
        let spacing_normal = tr("settings-spacing-normal");
        let spacing_spacious = tr("settings-spacing-spacious");
        let spacing_model =
            gtk4::StringList::new(&[&spacing_compact, &spacing_normal, &spacing_spacious]);
        let spacing_row = adw::ComboRow::new();
        spacing_row.set_title(&tr("settings-line-spacing-title"));
        spacing_row.set_subtitle(&tr("settings-line-spacing-subtitle"));
        spacing_row.set_model(Some(&spacing_model));
        let spacing_idx = match current.editor_line_spacing {
            0 => 0u32,
            6 => 2u32,
            _ => 1u32,
        };
        spacing_row.set_selected(spacing_idx);

        let typewriter_row = adw::SwitchRow::new();
        typewriter_row.set_title(&tr("settings-typewriter-title"));
        typewriter_row.set_subtitle(&tr("settings-typewriter-subtitle"));
        typewriter_row.set_active(current.typewriter_scrolling);

        let high_contrast_row = adw::SwitchRow::new();
        high_contrast_row.set_title(&tr("settings-high-contrast-title"));
        high_contrast_row.set_subtitle(&tr("settings-high-contrast-subtitle"));
        high_contrast_row.set_active(current.high_contrast);

        let word_count_goal_spin = adw::SpinRow::with_range(0.0, 1_000_000.0, 100.0);
        word_count_goal_spin.set_title(&tr("settings-word-count-goal-title"));
        word_count_goal_spin.set_subtitle(&tr("settings-word-count-goal-subtitle"));
        word_count_goal_spin.set_value(current.word_count_goal as f64);

        let page_limit_spin = adw::SpinRow::with_range(0.0, 1000.0, 1.0);
        page_limit_spin.set_title(&tr("settings-page-limit-title"));
        page_limit_spin.set_subtitle(&tr("settings-page-limit-subtitle"));
        page_limit_spin.set_value(current.page_limit as f64);

        // Document fonts. These used to be a step in setup, which put a font
        // choice between a first-time user and getting started — for a setting
        // whose defaults are already the right answer nearly always.
        let doc_font_group = adw::PreferencesGroup::new();
        doc_font_group.set_title(&tr("settings-doc-fonts-title"));
        doc_font_group.set_description(Some(&tr("settings-doc-fonts-description")));

        let doc_fonts = super::font_manager::FontManager::enabled_fonts();
        let doc_font_labels: Vec<&str> = doc_fonts.iter().map(|s| s.as_str()).collect();
        let doc_font_model = gtk4::StringList::new(&doc_font_labels);
        let preview_factory = font_preview_factory();

        let sans_row = adw::ComboRow::new();
        sans_row.set_title(&tr("settings-sans-serif-title"));
        sans_row.set_model(Some(&doc_font_model));
        sans_row.set_factory(Some(&preview_factory));
        sans_row.set_list_factory(Some(&preview_factory));
        sans_row.set_selected(best_font_index(
            &doc_fonts,
            &current.default_sans_font,
            SANS_FONT_PRIORITY,
        ));

        let serif_row = adw::ComboRow::new();
        serif_row.set_title(&tr("settings-serif-title"));
        serif_row.set_model(Some(&doc_font_model));
        serif_row.set_factory(Some(&preview_factory));
        serif_row.set_list_factory(Some(&preview_factory));
        serif_row.set_selected(best_font_index(
            &doc_fonts,
            &current.default_serif_font,
            SERIF_FONT_PRIORITY,
        ));

        // Which fonts exist to choose from, not just which is the default —
        // this used to be its own hamburger row ("Document Fonts…"), reading
        // as a third font-related surface competing with the two rows above.
        let manage_fonts_row = adw::ActionRow::new();
        manage_fonts_row.set_title(&tr("settings-available-fonts-title"));
        manage_fonts_row.set_subtitle(&tr("settings-available-fonts-subtitle"));
        let manage_fonts_btn = Button::with_label(&tr("settings-manage-button"));
        manage_fonts_btn.set_valign(Align::Center);
        manage_fonts_row.add_suffix(&manage_fonts_btn);
        manage_fonts_row.set_activatable_widget(Some(&manage_fonts_btn));
        {
            let cb = on_open_font_manager.clone();
            manage_fonts_btn.connect_clicked(move |_| {
                if let Some(f) = cb.borrow().as_ref() {
                    f();
                }
            });
        }

        doc_font_group.add(&sans_row);
        doc_font_group.add(&serif_row);
        doc_font_group.add(&manage_fonts_row);

        font_group.add(&font_row);
        font_group.add(&tab_spin);
        font_group.add(&ws_row);
        font_group.add(&spacing_row);
        font_group.add(&typewriter_row);
        font_group.add(&high_contrast_row);
        font_group.add(&word_count_goal_spin);
        font_group.add(&page_limit_spin);

        // Bibliography
        let bib_group = adw::PreferencesGroup::new();
        bib_group.set_title(&tr("settings-bibliography-title"));

        let bib_row = adw::EntryRow::new();
        bib_row.set_title(&tr("settings-bib-file-title"));
        if let Some(ref p) = current.bib_path {
            bib_row.set_text(p.to_str().unwrap_or(""));
        }

        let browse_btn = Button::from_icon_name("document-open-symbolic");
        browse_btn.set_valign(Align::Center);
        browse_btn.add_css_class("flat");
        browse_btn.set_tooltip_text(Some(&tr("settings-browse-bib-tooltip")));
        browse_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
            "settings-browse-bib-a11y",
        ))]);
        let bib_row_browse = bib_row.clone();
        let window_browse = window.clone();
        browse_btn.connect_clicked(move |_| {
            let row = bib_row_browse.clone();
            let fd = gtk4::FileDialog::new();
            fd.open(
                Some(&window_browse),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            row.set_text(path.to_str().unwrap_or(""));
                        }
                    }
                },
            );
        });
        bib_row.add_suffix(&browse_btn);

        let vault_browse_btn = Button::from_icon_name("folder-symbolic");
        vault_browse_btn.set_valign(Align::Center);
        vault_browse_btn.add_css_class("flat");
        vault_browse_btn.set_tooltip_text(Some(&tr("settings-browse-vault-tooltip")));
        vault_browse_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
            "settings-browse-vault-tooltip",
        ))]);
        let bib_row_vault = bib_row.clone();
        let window_vault = window.clone();
        vault_browse_btn.connect_clicked(move |_| {
            let row = bib_row_vault.clone();
            let fd = gtk4::FileDialog::new();
            fd.select_folder(
                Some(&window_vault),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            row.set_text(path.to_str().unwrap_or(""));
                        }
                    }
                },
            );
        });
        bib_row.add_suffix(&vault_browse_btn);
        bib_group.add(&bib_row);
        bib_group.set_description(Some(&tr("settings-bibliography-description")));

        let csl_row = adw::EntryRow::new();
        csl_row.set_title(&tr("settings-custom-csl-title"));
        if let Some(ref p) = current.custom_csl_path {
            csl_row.set_text(p.to_str().unwrap_or(""));
        }

        let csl_browse_btn = Button::from_icon_name("document-open-symbolic");
        csl_browse_btn.set_valign(Align::Center);
        csl_browse_btn.add_css_class("flat");
        csl_browse_btn.set_tooltip_text(Some(&tr("settings-browse-csl-tooltip")));
        csl_browse_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
            "settings-browse-csl-a11y",
        ))]);
        let csl_row_browse = csl_row.clone();
        let window_browse_csl = window.clone();
        csl_browse_btn.connect_clicked(move |_| {
            let row = csl_row_browse.clone();
            let fd = gtk4::FileDialog::new();
            let filter = gtk4::FileFilter::new();
            filter.set_name(Some(&tr("settings-csl-filter-name")));
            filter.add_pattern("*.csl");
            let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
            filters.append(&filter);
            fd.set_filters(Some(&filters));
            fd.open(
                Some(&window_browse_csl),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            row.set_text(path.to_str().unwrap_or(""));
                        }
                    }
                },
            );
        });
        csl_row.add_suffix(&csl_browse_btn);
        bib_group.add(&csl_row);

        // CV Elements (Skrizhal)
        let cv_group = adw::PreferencesGroup::new();
        cv_group.set_title(&tr("settings-cv-elements-title"));
        cv_group.set_description(Some(&tr("settings-cv-elements-description")));

        let cv_row = adw::EntryRow::new();
        cv_row.set_title(&tr("settings-skrizhal-file-title"));
        if let Some(ref p) = current.cv_elements_path {
            cv_row.set_text(p.to_str().unwrap_or(""));
        }

        let cv_browse_btn = Button::from_icon_name("document-open-symbolic");
        cv_browse_btn.set_valign(Align::Center);
        cv_browse_btn.add_css_class("flat");
        cv_browse_btn.set_tooltip_text(Some(&tr("settings-browse-skrizhal-tooltip")));
        cv_browse_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
            "settings-browse-skrizhal-tooltip",
        ))]);
        let cv_row_browse = cv_row.clone();
        let window_browse_cv = window.clone();
        cv_browse_btn.connect_clicked(move |_| {
            let row = cv_row_browse.clone();
            let fd = gtk4::FileDialog::new();
            let filter = gtk4::FileFilter::new();
            filter.set_name(Some(&tr("settings-yaml-filter-name")));
            filter.add_pattern("*.yaml");
            filter.add_pattern("*.yml");
            let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
            filters.append(&filter);
            fd.set_filters(Some(&filters));
            fd.open(
                Some(&window_browse_cv),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            row.set_text(path.to_str().unwrap_or(""));
                        }
                    }
                },
            );
        });
        cv_row.add_suffix(&cv_browse_btn);
        cv_group.add(&cv_row);

        // Spell check
        let spell_group = adw::PreferencesGroup::new();
        spell_group.set_title(&tr("settings-spell-check-title"));

        let spell_enabled_row = adw::SwitchRow::new();
        spell_enabled_row.set_title(&tr("settings-enable-spell-check-title"));
        spell_enabled_row.set_active(current.spell_enabled);

        let available_langs = crate::spellcheck::SpellChecker::available_languages();

        // ── Language list ─────────────────────────────────────────────────────
        let selected_langs: Rc<RefCell<Vec<String>>> =
            Rc::new(RefCell::new(current.spell_languages.clone()));

        let lang_list_box = ListBox::new();
        lang_list_box.add_css_class("boxed-list");

        rebuild_lang_rows(&lang_list_box, &selected_langs);

        // Add-language row: dropdown + button
        let add_lang_strings: Vec<&str> = available_langs.iter().map(|s| s.as_str()).collect();
        let add_lang_model = gtk4::StringList::new(&add_lang_strings);
        let add_combo = adw::ComboRow::new();
        add_combo.set_title(&tr("settings-add-language-title"));
        add_combo.set_model(Some(&add_lang_model));

        let add_btn = Button::with_label(&tr("settings-add-button"));
        add_btn.add_css_class("flat");
        add_btn.set_valign(Align::Center);
        {
            let sl = selected_langs.clone();
            let al = available_langs.clone();
            let lb = lang_list_box.clone();
            let combo = add_combo.clone();
            add_btn.connect_clicked(move |_| {
                let idx = combo.selected() as usize;
                if let Some(lang) = al.get(idx) {
                    if !sl.borrow().contains(lang) {
                        sl.borrow_mut().push(lang.clone());
                        rebuild_lang_rows(&lb, &sl);
                    }
                }
            });
        }

        spell_group.add(&spell_enabled_row);
        spell_group.add(&lang_list_box);
        spell_group.add(&add_combo);

        // ── Pages ────────────────────────────────────────────────────────────
        // An AdwViewStack driven by a header AdwViewSwitcher rather than a raw
        // GtkNotebook: same three pages, but with the platform look and an
        // adaptive switcher. (AdwPreferencesDialog would be the full answer,
        // but it needs libadwaita 1.5 and this build pins v1_4.)

        let view_stack = adw::ViewStack::new();
        view_stack.set_vexpand(true);

        // Advanced
        let dev_group = adw::PreferencesGroup::new();
        dev_group.set_title(&tr("settings-advanced-title"));

        let batch_concurrency_row = adw::SpinRow::with_range(1.0, 5.0, 1.0);
        batch_concurrency_row.set_title(&tr("settings-simultaneous-imports-title"));
        batch_concurrency_row.set_subtitle(&tr("settings-simultaneous-imports-subtitle"));
        batch_concurrency_row.set_value(current.batch_import_concurrency as f64);
        dev_group.add(&batch_concurrency_row);

        // ── Keyboard shortcuts ───────────────────────────────────────────────
        // Bindings live in keybindings.toml with no editor UI; without this row
        // there was nothing in the app saying the file exists.
        let keys_group = adw::PreferencesGroup::new();
        keys_group.set_title(&tr("settings-keyboard-shortcuts-title"));
        let keys_row = adw::ActionRow::new();
        keys_row.set_title(&tr("settings-shortcut-bindings-title"));
        keys_row.set_subtitle(&tr("settings-shortcut-bindings-subtitle"));
        keys_row.set_tooltip_text(Some(
            &crate::keybindings::keybindings_path().to_string_lossy(),
        ));
        let keys_btn = Button::with_label(&tr("settings-open-file-button"));
        keys_btn.set_valign(Align::Center);
        {
            let win_keys = window.clone();
            keys_btn.connect_clicked(move |_| {
                let path = crate::keybindings::keybindings_path();
                crate::keybindings::Keybindings::write_default_if_missing();
                let launched = gtk4::gio::AppInfo::launch_default_for_uri(
                    &format!("file://{}", path.display()),
                    None::<&gtk4::gio::AppLaunchContext>,
                )
                .is_ok();
                if !launched {
                    notice(
                        &win_keys,
                        &tr("settings-open-file-failed-heading"),
                        &tr_args(
                            "settings-open-file-failed-body",
                            &[("path", &path.display().to_string())],
                        ),
                    );
                }
            });
        }
        keys_row.add_suffix(&keys_btn);
        keys_group.add(&keys_row);

        let sync_group = adw::PreferencesGroup::new();
        sync_group.set_title(&tr("settings-backup-sync-title"));
        sync_group.set_description(Some(&tr("settings-backup-sync-description")));

        let account_row = adw::ActionRow::new();
        account_row.set_title(&tr("settings-account-title"));
        let has_token = false;
        account_row.set_subtitle(&tr("settings-not-connected"));

        let account_btn_box = GtkBox::new(Orientation::Horizontal, 6);
        account_btn_box.set_valign(Align::Center);

        let signin_btn = Button::with_label(&tr(if has_token {
            "settings-reconnect-button"
        } else {
            "settings-signin-github-button"
        }));
        signin_btn.add_css_class("suggested-action");
        {
            let parent_win = window.clone();
            let row_c = account_row.clone();
            signin_btn.connect_clicked(move |_| {
                let row_c2 = row_c.clone();
                super::github_signin::present(&parent_win, move |username| {
                    row_c2.set_subtitle(&tr_args(
                        "settings-connected-as",
                        &[("username", &username)],
                    ));
                });
            });
        }
        account_btn_box.append(&signin_btn);

        let disconnect_btn = Button::with_label(&tr("settings-disconnect-button"));
        disconnect_btn.add_css_class("destructive-action");
        disconnect_btn.set_tooltip_text(Some(&tr("settings-disconnect-tooltip")));
        disconnect_btn.set_visible(has_token);
        {
            let row_c = account_row.clone();
            let signin_c = signin_btn.clone();
            disconnect_btn.connect_clicked(move |btn| {
                crate::secret_store::delete_in_background();
                row_c.set_subtitle(&tr("settings-not-connected"));
                signin_c.set_label(&tr("settings-signin-github-button"));
                btn.set_visible(false);
            });
        }
        account_btn_box.append(&disconnect_btn);

        // Asked of the keyring off the main thread; the row says "not connected"
        // until the answer lands, then corrects itself.
        {
            let (row_c, signin_c, disc_c) = (
                account_row.clone(),
                signin_btn.clone(),
                disconnect_btn.clone(),
            );
            crate::secret_store::with_token(move |token| {
                if token.is_some() {
                    row_c.set_subtitle(&tr("settings-connected"));
                    signin_c.set_label(&tr("settings-reconnect-button"));
                    disc_c.set_visible(true);
                }
            });
        }

        account_row.add_suffix(&account_btn_box);
        sync_group.add(&account_row);

        let backup_locations_row = adw::ActionRow::new();
        backup_locations_row.set_title(&tr("settings-backup-locations-title"));
        backup_locations_row.set_subtitle(&tr("settings-backup-locations-subtitle"));
        let backup_locations_btn = Button::with_label(&tr("settings-manage-button"));
        backup_locations_btn.set_valign(Align::Center);
        backup_locations_row.add_suffix(&backup_locations_btn);
        backup_locations_row.set_activatable_widget(Some(&backup_locations_btn));
        {
            let cb = on_open_backup_locations.clone();
            backup_locations_btn.connect_clicked(move |_| {
                if let Some(f) = cb.borrow().as_ref() {
                    f();
                }
            });
        }
        sync_group.add(&backup_locations_row);

        // Tools status (git and tinymist bundled; pandoc and hunspell
        // dictionaries are real, optional host dependencies) used to be its
        // own hamburger row — a diagnostic you check when something looks
        // wrong belongs beside the rest of setup, not floating as a
        // top-level menu action.
        let (tools_group, _tools_ok, tools_rechecks) = super::tools_window::tools_group();
        // Re-check whenever the window regains focus, matching the
        // standalone Tools window this group used to live in — installing
        // something in a terminal and coming back updates the list without
        // a click.
        {
            let id = window.connect_is_active_notify(move |w| {
                if w.is_active() {
                    for f in &tools_rechecks {
                        f();
                    }
                }
            });
            let id = RefCell::new(Some(id));
            let win = window.clone();
            dialog.connect_closed(move |_| {
                if let Some(id) = id.take() {
                    win.disconnect(id);
                }
            });
        }

        // Re-running setup used to have no way back in once the first-run
        // wizard closed.
        let setup_group = adw::PreferencesGroup::new();
        setup_group.set_title(&tr("settings-setup-title"));
        let setup_row = adw::ActionRow::new();
        setup_row.set_title(&tr("settings-setup-wizard-title"));
        setup_row.set_subtitle(&tr("settings-setup-wizard-subtitle"));
        let setup_btn = Button::with_label(&tr("settings-run-button"));
        setup_btn.set_valign(Align::Center);
        setup_row.add_suffix(&setup_btn);
        setup_row.set_activatable_widget(Some(&setup_btn));
        {
            let cb = on_open_setup_wizard.clone();
            setup_btn.connect_clicked(move |_| {
                if let Some(f) = cb.borrow().as_ref() {
                    f();
                }
            });
        }
        setup_group.add(&setup_row);

        let page_general = adw::PreferencesPage::new();
        page_general.add(&folders_group);
        page_general.add(&windows_group);
        page_general.add(&compile_group);
        page_general.add(&sync_group);
        page_general.add(&setup_group);
        page_general.add(&tools_group);
        page_general.add(&keys_group);
        page_general.add(&dev_group);
        let sp_general =
            view_stack.add_titled(&page_general, Some("general"), &tr("settings-page-general"));
        sp_general.set_icon_name(Some("preferences-system-symbolic"));

        let page_editor = adw::PreferencesPage::new();
        page_editor.add(&editor_group);
        page_editor.add(&font_group);
        page_editor.add(&doc_font_group);
        let sp_editor =
            view_stack.add_titled(&page_editor, Some("editor"), &tr("settings-page-editor"));
        sp_editor.set_icon_name(Some("text-editor-symbolic"));

        let page_extras = adw::PreferencesPage::new();
        page_extras.add(&bib_group);
        page_extras.add(&cv_group);
        page_extras.add(&spell_group);
        let sp_extras =
            view_stack.add_titled(&page_extras, Some("extras"), &tr("settings-page-extras"));
        sp_extras.set_icon_name(Some("accessories-dictionary-symbolic"));

        // ── Comfort ──────────────────────────────────────────────────────────
        // How much Zerkalo moves, speaks up and changes by itself. Each is its
        // own choice; there is no "mode".
        use crate::config::{AfterUpdate, ArrivingWriting, CounterTiming, SpellTiming};
        let cf = current.comfort.clone();
        fn combo(title: &str, subtitle: &str, items: &[&str], selected: u32) -> adw::ComboRow {
            let row = adw::ComboRow::new();
            row.set_title(title);
            row.set_subtitle(subtitle);
            row.set_model(Some(&gtk4::StringList::new(items)));
            row.set_selected(selected);
            row
        }
        fn switch(title: &str, subtitle: &str, on: bool) -> adw::SwitchRow {
            let row = adw::SwitchRow::new();
            row.set_title(title);
            row.set_subtitle(subtitle);
            row.set_active(on);
            row
        }

        let quiet_group = adw::PreferencesGroup::new();
        quiet_group.set_title("Messages and updates");
        quiet_group.set_description(Some(
            "Zerkalo keeps quiet while you write. These decide the few things it can still say.",
        ));
        let after_update_row = combo(
            "After an update",
            "What happens the first time you open a new version of Zerkalo",
            &["What's new window", "Status bar note", "Nothing"],
            match cf.after_update {
                AfterUpdate::Window => 0,
                AfterUpdate::Note => 1,
                AfterUpdate::Nothing => 2,
            },
        );
        let arriving_row = combo(
            "Newer writing from your backup",
            "What's on screen never changes without you knowing. Whatever arrives is always kept as a saved version first",
            &["Ask me first", "Update them"],
            match cf.arriving_writing {
                ArrivingWriting::Ask => 0,
                ArrivingWriting::Update => 1,
            },
        );
        let stay_row = switch(
            "Messages stay until I close them",
            "Otherwise each one stays long enough to read, and can be read again by clicking the Saved line at the bottom",
            cf.messages_stay,
        );
        quiet_group.add(&after_update_row);
        quiet_group.add(&arriving_row);
        quiet_group.add(&stay_row);

        let motion_group = adw::PreferencesGroup::new();
        motion_group.set_title("Movement and sight");
        let motion_row = switch(
            "Reduce movement",
            "No sliding or fading, and no moving progress bar. Also follows your desktop's own setting",
            cf.reduce_motion,
        );
        let cursor_row = switch(
            "Steady text cursor",
            "The cursor stops blinking",
            cf.steady_cursor,
        );
        let calm_row = switch(
            "Quiet colour for problems",
            "Problems are underlined in amber, not red. Red stays for when something is about to be lost",
            cf.calm_underlines,
        );
        let line_row = switch(
            "Tint the line the cursor is on",
            "Only where line numbers show",
            cf.highlight_current_line,
        );
        let counters_row = combo(
            "Numbers in the status bar",
            "Line and column, and word counts",
            &["As I type", "When I pause", "Hidden"],
            match cf.counters {
                CounterTiming::WhileTyping => 0,
                CounterTiming::WhenPaused => 1,
                CounterTiming::Hidden => 2,
            },
        );
        let spelling_row = combo(
            "Spelling",
            "The word you are still writing is never underlined. F7 checks everything now",
            &["As I type", "After each paragraph", "Only when asked"],
            match cf.spelling {
                SpellTiming::AsIType => 0,
                SpellTiming::AfterParagraph => 1,
                SpellTiming::OnRequest => 2,
            },
        );
        motion_group.add(&motion_row);
        motion_group.add(&cursor_row);
        motion_group.add(&calm_row);
        motion_group.add(&line_row);
        motion_group.add(&counters_row);
        motion_group.add(&spelling_row);

        let resume_group = adw::PreferencesGroup::new();
        resume_group.set_title("Coming back to your writing");
        let left_off_row = switch(
            "Show where I left off",
            "A quiet line when a document opens: when you last wrote in it and how much. It goes at your first keystroke",
            cf.where_you_left_off,
        );
        let notes_row = switch(
            "Notes for next time",
            "A short note to yourself kept with each document, shown in that line",
            cf.notes_for_next_time,
        );
        let find_row = switch(
            "Mark my place after a break",
            "Briefly tints the cursor's line when you return to the window after a couple of minutes away",
            cf.find_cursor_after_break,
        );
        let clock_row = switch(
            "Show how long I've been writing",
            "A plain clock in the status bar. It never reminds or interrupts",
            cf.session_clock,
        );
        resume_group.add(&left_off_row);
        resume_group.add(&notes_row);
        resume_group.add(&find_row);
        resume_group.add(&clock_row);

        let reset_group = adw::PreferencesGroup::new();
        let reset_row = adw::ActionRow::new();
        reset_row.set_title("Use the calm defaults");
        reset_row.set_subtitle("Puts everything on this page back to how Zerkalo ships");
        let reset_btn = Button::with_label("Use defaults");
        reset_btn.set_valign(Align::Center);
        reset_row.add_suffix(&reset_btn);
        reset_row.set_activatable_widget(Some(&reset_btn));
        reset_group.add(&reset_row);
        {
            let d = crate::config::ComfortPrefs::default();
            let (a, b, c) = (
                after_update_row.clone(),
                arriving_row.clone(),
                stay_row.clone(),
            );
            let (m, cu, ca, li) = (
                motion_row.clone(),
                cursor_row.clone(),
                calm_row.clone(),
                line_row.clone(),
            );
            let (co, sp) = (counters_row.clone(), spelling_row.clone());
            let (lo, no, fi, cl) = (
                left_off_row.clone(),
                notes_row.clone(),
                find_row.clone(),
                clock_row.clone(),
            );
            reset_btn.connect_clicked(move |_| {
                a.set_selected(1);
                b.set_selected(0);
                c.set_active(d.messages_stay);
                m.set_active(d.reduce_motion);
                cu.set_active(d.steady_cursor);
                ca.set_active(d.calm_underlines);
                li.set_active(d.highlight_current_line);
                co.set_selected(1);
                sp.set_selected(0);
                lo.set_active(d.where_you_left_off);
                no.set_active(d.notes_for_next_time);
                fi.set_active(d.find_cursor_after_break);
                cl.set_active(d.session_clock);
            });
        }

        let page_comfort = adw::PreferencesPage::new();
        page_comfort.add(&quiet_group);
        page_comfort.add(&motion_group);
        page_comfort.add(&resume_group);
        page_comfort.add(&reset_group);
        let sp_comfort = view_stack.add_titled(&page_comfort, Some("comfort"), "Comfort");
        sp_comfort.set_icon_name(Some("preferences-desktop-accessibility-symbolic"));

        let switcher = adw::ViewSwitcher::new();
        switcher.set_stack(Some(&view_stack));
        switcher.set_policy(adw::ViewSwitcherPolicy::Wide);
        header.set_title_widget(Some(&switcher));

        // ── Toolbar view ─────────────────────────────────────────────────────

        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
        toolbar_view.add_top_bar(&header);
        // .fond-ground: the recessed plane the suite's group/card rows sit on
        // — previously only the header carried a Fond surface class, so the
        // page content read as a plain, disconnected white box.
        view_stack.add_css_class("fond-ground");
        toolbar_view.set_content(Some(&view_stack));
        dialog.set_child(Some(&toolbar_view));

        // ── Wiring ──────────────────────────────────────────────────────────

        // Every abandon route reverts the live appearance preview, not just the
        // Cancel button: Escape, Alt+F4 and a window-manager close all used to
        // leave the previewed theme/font applied over an unchanged config.
        let revert_preview: Rc<dyn Fn()> = {
            let on_preview_revert = on_preview.clone();
            let revert_cfg = current.clone();
            let saved = saved_flag.clone();
            Rc::new(move || {
                if saved.get() {
                    return;
                }
                if let Some(f) = on_preview_revert.borrow().as_ref() {
                    f(revert_cfg.clone());
                }
            })
        };

        // Escape closes an AdwDialog by itself; every way of closing ends here.
        {
            let revert = revert_preview.clone();
            dialog.connect_closed(move |_| revert());
        }

        let win_cancel = dialog.clone();
        cancel_btn.connect_clicked(move |_| {
            // Closing does the revert, so Cancel is just a close.
            win_cancel.close();
        });

        // Helper that reads the current dialog state into a Config
        let build_config = {
            let work_dir_row = work_dir_row.clone();
            let output_dir_row = output_dir_row.clone();
            let bib_row = bib_row.clone();
            let cv_row = cv_row.clone();
            let theme_row = theme_row.clone();
            let font_btn = font_btn.clone();
            let debounce_spin = debounce_spin.clone();
            let tab_spin = tab_spin.clone();
            let ws_row = ws_row.clone();
            let spacing_row = spacing_row.clone();
            let typewriter_row = typewriter_row.clone();
            let high_contrast_row = high_contrast_row.clone();
            let single_window_row = single_window_row.clone();
            let word_count_goal_spin = word_count_goal_spin.clone();
            let page_limit_spin = page_limit_spin.clone();
            let spell_enabled_row = spell_enabled_row.clone();
            let selected_langs = selected_langs.clone();
            let batch_concurrency_row = batch_concurrency_row.clone();
            let recent_files_cur = current.recent_files.clone();
            let recent_projects_cur = current.recent_projects.clone();
            let sync_repos_cur = current.sync_repos.clone();
            let recent_searches_cur = current.recent_searches.clone();
            let preview_zoom_cur = current.preview_zoom;
            let sidebar_width_cur = current.sidebar_width;
            let preview_split_cur = current.preview_split;
            let sidebar_outline_split_cur = current.sidebar_outline_split;
            let sidebar_citations_split_cur = current.sidebar_citations_split;
            let sidebar_packages_split_cur = current.sidebar_packages_split;
            let sidebar_citations_collapsed_cur = current.sidebar_citations_collapsed;
            // Owned by the hamburger's own toggle, not this dialog — carried
            // through so saving preferences doesn't switch the UI font back.
            let gost_font_cur = current.gost_font;
            // Same story: the hamburger's Autocorrect toggle is the one
            // control for this setting (matches the GOST-font pattern above)
            // — Settings used to have a second, independently-wired switch
            // for the same config field, which read back correctly but was a
            // duplicate control for one setting.
            let spell_autocorrect_cur = current.spell_autocorrect;
            let show_technical_details_cur = current.show_technical_details;
            let last_export_format_cur = current.last_export_format;
            let last_export_dir_cur = current.last_export_dir.clone();
            let fond_pending_move_cur = current.fond_pending_move.clone();
            let export_open_after_cur = current.export_open_after;
            let export_open_in_pereplyot_cur = current.export_open_in_pereplyot;
            let export_cited_refs_cur = current.export_cited_refs;
            let export_pdf_kind_cur = current.export_pdf_kind;
            let auto_save_idle_ms_cur = current.auto_save_idle_ms;
            // Owned by the status bar's "autosave" toggle, like Autocorrect above.
            let autosave_document_cur = current.autosave_document;
            let active_profile_cur = current.active_profile.clone();
            let locked_author_cur = current.locked_author.clone();
            let locked_affiliation_cur = current.locked_affiliation.clone();
            let simple_mode_cur = current.simple_mode;
            let shown_simple_intro_cur = current.shown_simple_intro;
            let simple_layout_cur = current.simple_layout;
            let shown_editor_orientation_cur = current.shown_editor_orientation;
            let (after_update_row, arriving_row, stay_row) = (
                after_update_row.clone(),
                arriving_row.clone(),
                stay_row.clone(),
            );
            let (motion_row, cursor_row, calm_row, line_row) = (
                motion_row.clone(),
                cursor_row.clone(),
                calm_row.clone(),
                line_row.clone(),
            );
            let (counters_row, spelling_row) = (counters_row.clone(), spelling_row.clone());
            let (left_off_row, notes_row, find_row, clock_row) = (
                left_off_row.clone(),
                notes_row.clone(),
                find_row.clone(),
                clock_row.clone(),
            );
            let format_bar_visible_cur = current.format_bar_visible;
            let last_used_advanced_cur = current.last_used_advanced;
            let default_sans_font_cur = current.default_sans_font.clone();
            let default_serif_font_cur = current.default_serif_font.clone();
            let doc_fonts_cur = doc_fonts.clone();
            let setup_done_cur = current.setup_done;
            let history_author_cur = current.history_author.clone();
            let history_course_cur = current.history_course.clone();
            // Owned by the print sheet, not this dialog — carried through so
            // saving preferences doesn't reset the last-used print settings.
            let print_cur = current.print.clone();
            let library_cur = current.library.clone();
            let mirror_cur = current.mirror_bibliography;
            let tell_kartoteka_cur = current.tell_kartoteka;
            let snippets_cur = current.snippets.clone();
            move || {
                let work_dir_text = work_dir_row.text().trim().to_string();
                let work_dir = if work_dir_text.is_empty() {
                    crate::config::default_work_dir_pub()
                } else {
                    PathBuf::from(work_dir_text)
                };
                let output_dir_text = output_dir_row.text().trim().to_string();
                let output_dir: Option<PathBuf> = if output_dir_text.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(output_dir_text))
                };
                let bib_path_text = bib_row.text().trim().to_string();
                let bib_path: Option<PathBuf> = if bib_path_text.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(bib_path_text))
                };
                let cv_elements_path_text = cv_row.text().trim().to_string();
                let cv_elements_path: Option<PathBuf> = if cv_elements_path_text.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(cv_elements_path_text))
                };
                let custom_csl_path_text = csl_row.text().trim().to_string();
                let custom_csl_path: Option<PathBuf> = if custom_csl_path_text.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(custom_csl_path_text))
                };
                let theme = match theme_row.selected() {
                    1 => Theme::Light,
                    2 => Theme::Dark,
                    _ => Theme::System,
                };
                let (editor_font_family, editor_font_size) = font_btn
                    .font_desc()
                    .map(|fd| {
                        let family = fd
                            .family()
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| "Monospace".to_string());
                        let pts = fd.size() / gtk4::pango::SCALE;
                        let size = if pts <= 0 { 13u32 } else { pts as u32 };
                        (family, size)
                    })
                    .unwrap_or_else(|| ("Monospace".to_string(), 13u32));
                let spell_languages = {
                    let langs = selected_langs.borrow().clone();
                    if langs.is_empty() {
                        vec!["en_US".to_string()]
                    } else {
                        langs
                    }
                };
                let editor_line_spacing = match spacing_row.selected() {
                    0 => 0u32,
                    2 => 6u32,
                    _ => 2u32,
                };
                Config {
                    work_dir,
                    output_dir,
                    recent_files: recent_files_cur.clone(),
                    recent_projects: recent_projects_cur.clone(),
                    sync_repos: sync_repos_cur.clone(),
                    bib_path,
                    mirror_bibliography: mirror_cur,
                    tell_kartoteka: tell_kartoteka_cur,
                    cv_elements_path,
                    custom_csl_path,
                    debounce_ms: debounce_spin.value() as u64,
                    auto_compile: btn_auto.is_active(),
                    editor_font_size,
                    theme,
                    editor_font_family,
                    editor_show_whitespace: ws_row.is_active(),
                    editor_tab_width: tab_spin.value() as u32,
                    preview_zoom: preview_zoom_cur,
                    spell_enabled: spell_enabled_row.is_active(),
                    spell_autocorrect: spell_autocorrect_cur,
                    show_technical_details: show_technical_details_cur,
                    spell_languages,
                    editor_line_spacing,
                    typewriter_scrolling: typewriter_row.is_active(),
                    high_contrast: high_contrast_row.is_active(),
                    single_window: single_window_row.is_active(),
                    gost_font: gost_font_cur,
                    word_count_goal: word_count_goal_spin.value() as u32,
                    page_limit: page_limit_spin.value() as u32,
                    sidebar_width: sidebar_width_cur,
                    preview_split: preview_split_cur,
                    sidebar_outline_split: sidebar_outline_split_cur,
                    sidebar_citations_split: sidebar_citations_split_cur,
                    sidebar_packages_split: sidebar_packages_split_cur,
                    sidebar_citations_collapsed: sidebar_citations_collapsed_cur,
                    batch_import_concurrency: batch_concurrency_row.value() as u32,
                    last_export_format: last_export_format_cur,
                    last_export_dir: last_export_dir_cur.clone(),
                    fond_pending_move: fond_pending_move_cur.clone(),
                    export_open_after: export_open_after_cur,
                    export_open_in_pereplyot: export_open_in_pereplyot_cur,
                    export_cited_refs: export_cited_refs_cur,
                    export_pdf_kind: export_pdf_kind_cur,
                    recent_searches: recent_searches_cur.clone(),
                    active_profile: active_profile_cur.clone(),
                    auto_save_idle_ms: auto_save_idle_ms_cur,
                    autosave_document: autosave_document_cur,
                    github_token: None,
                    locked_author: locked_author_cur.clone(),
                    locked_affiliation: locked_affiliation_cur.clone(),
                    simple_mode: simple_mode_cur,
                    shown_simple_intro: shown_simple_intro_cur,
                    simple_layout: simple_layout_cur,
                    shown_editor_orientation: shown_editor_orientation_cur,
                    format_bar_visible: format_bar_visible_cur,
                    last_used_advanced: last_used_advanced_cur,
                    snippets: snippets_cur.clone(),
                    setup_done: setup_done_cur,
                    history_author: history_author_cur.clone(),
                    history_course: history_course_cur.clone(),
                    default_sans_font: doc_fonts_cur
                        .get(sans_row.selected() as usize)
                        .cloned()
                        .unwrap_or_else(|| default_sans_font_cur.clone()),
                    default_serif_font: doc_fonts_cur
                        .get(serif_row.selected() as usize)
                        .cloned()
                        .unwrap_or_else(|| default_serif_font_cur.clone()),
                    print: print_cur.clone(),
                    library: library_cur.clone(),
                    comfort: crate::config::ComfortPrefs {
                        after_update: match after_update_row.selected() {
                            0 => AfterUpdate::Window,
                            2 => AfterUpdate::Nothing,
                            _ => AfterUpdate::Note,
                        },
                        arriving_writing: if arriving_row.selected() == 1 {
                            ArrivingWriting::Update
                        } else {
                            ArrivingWriting::Ask
                        },
                        messages_stay: stay_row.is_active(),
                        reduce_motion: motion_row.is_active(),
                        steady_cursor: cursor_row.is_active(),
                        spelling: match spelling_row.selected() {
                            1 => SpellTiming::AfterParagraph,
                            2 => SpellTiming::OnRequest,
                            _ => SpellTiming::AsIType,
                        },
                        calm_underlines: calm_row.is_active(),
                        counters: match counters_row.selected() {
                            0 => CounterTiming::WhileTyping,
                            2 => CounterTiming::Hidden,
                            _ => CounterTiming::WhenPaused,
                        },
                        highlight_current_line: line_row.is_active(),
                        where_you_left_off: left_off_row.is_active(),
                        notes_for_next_time: notes_row.is_active(),
                        find_cursor_after_break: find_row.is_active(),
                        session_clock: clock_row.is_active(),
                    },
                }
            }
        };
        let build_config = std::rc::Rc::new(build_config);

        // Live preview: fire on_preview whenever appearance-affecting rows change
        macro_rules! wire_preview {
            ($widget:expr, $signal:ident) => {{
                let bc = build_config.clone();
                let op = on_preview.clone();
                $widget.$signal(move |_| {
                    if let Some(f) = op.borrow().as_ref() {
                        f(bc());
                    }
                });
            }};
        }
        wire_preview!(theme_row, connect_selected_notify);
        wire_preview!(font_btn, connect_font_desc_notify);
        wire_preview!(tab_spin, connect_value_notify);
        wire_preview!(spacing_row, connect_selected_notify);
        wire_preview!(ws_row, connect_active_notify);
        wire_preview!(typewriter_row, connect_active_notify);
        wire_preview!(high_contrast_row, connect_active_notify);
        wire_preview!(word_count_goal_spin, connect_value_notify);
        wire_preview!(page_limit_spin, connect_value_notify);

        let on_save_cb = on_save.clone();
        let bc_save = build_config.clone();
        let win_save = window.clone();
        let dialog_save = dialog.clone();
        let saved_on_save = saved_flag.clone();
        save_btn.connect_clicked(move |_| {
            let new_cfg = bc_save();

            // Paths were saved unchecked, so a typo in a folder or file row
            // only showed up later as a compile that quietly went nowhere.
            if !new_cfg.work_dir.is_dir() {
                match std::fs::create_dir_all(&new_cfg.work_dir) {
                    Ok(()) => {}
                    Err(e) => {
                        notice(
                            &win_save,
                            &tr("settings-work-folder-unusable-heading"),
                            &tr_args(
                                "settings-folder-create-failed-body",
                                &[
                                    ("path", &new_cfg.work_dir.display().to_string()),
                                    ("error", &e.to_string()),
                                ],
                            ),
                        );
                        return;
                    }
                }
            }
            if let Some(dir) = new_cfg.output_dir.as_ref() {
                if !dir.is_dir() {
                    if let Err(e) = std::fs::create_dir_all(dir) {
                        notice(
                            &win_save,
                            &tr("settings-output-folder-unusable-heading"),
                            &tr_args(
                                "settings-folder-create-failed-body",
                                &[
                                    ("path", &dir.display().to_string()),
                                    ("error", &e.to_string()),
                                ],
                            ),
                        );
                        return;
                    }
                }
            }
            // A Kartoteka vault is a folder; rejecting it here forced people to
            // clear the field just to save anything else, losing the vault.
            let is_file = |p: &std::path::Path| p.is_file();
            let checks: [(String, Option<&PathBuf>, &dyn Fn(&std::path::Path) -> bool); 3] = [
                (
                    tr("settings-bib-file-label"),
                    new_cfg.bib_path.as_ref(),
                    &crate::bibliography::is_usable_source,
                ),
                (
                    tr("settings-custom-csl-file-label"),
                    new_cfg.custom_csl_path.as_ref(),
                    &is_file,
                ),
                (
                    tr("settings-skrizhal-file-label"),
                    new_cfg.cv_elements_path.as_ref(),
                    &is_file,
                ),
            ];
            for (label, path, usable) in checks {
                if let Some(p) = path {
                    if !usable(p) {
                        notice(
                            &win_save,
                            &tr_args("settings-file-not-found-heading", &[("label", &label)]),
                            &tr_args(
                                "settings-file-not-found-body",
                                &[("path", &p.display().to_string())],
                            ),
                        );
                        return;
                    }
                }
            }

            if let Err(e) = new_cfg.save() {
                notice(
                    &win_save,
                    &tr("settings-save-failed-heading"),
                    &e.to_string(),
                );
                return;
            }
            saved_on_save.set(true);
            dialog_save.close();
            if let Some(f) = on_save_cb.borrow().as_ref() {
                f(new_cfg);
            }
        });

        Self {
            dialog,
            window,
            on_save,
            on_preview,
            on_open_font_manager,
            on_open_setup_wizard,
            on_open_backup_locations,
        }
    }

    pub fn set_on_save(&self, f: impl Fn(Config) + 'static) {
        *self.on_save.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_preview(&self, f: impl Fn(Config) + 'static) {
        *self.on_preview.borrow_mut() = Some(Box::new(f));
    }

    /// Fired by the Document Fonts group's "Manage available fonts…" button —
    /// the dialog itself doesn't know how to construct a `FontManager` (that
    /// needs the `adw::ApplicationWindow`, which this dialog isn't), so the
    /// caller supplies what "open it" means, same pattern as `on_save`.
    pub fn set_on_open_font_manager(&self, f: impl Fn() + 'static) {
        *self.on_open_font_manager.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_open_setup_wizard(&self, f: impl Fn() + 'static) {
        *self.on_open_setup_wizard.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_open_backup_locations(&self, f: impl Fn() + 'static) {
        *self.on_open_backup_locations.borrow_mut() = Some(Box::new(f));
    }

    pub fn present(&self) {
        self.dialog.present(Some(&self.window));
    }
}

// Preference order for the document-font dropdowns' initial selection when
// nothing has been chosen yet — common, broadly-available names first, so a
// first-time user doesn't land on whatever happens to sort alphabetically
// first in their system font list (often an obscure font).
const SANS_FONT_PRIORITY: &[&str] = &[
    "Noto Sans",
    "DejaVu Sans",
    "Cantarell",
    "Liberation Sans",
    "Arial",
    "Inter",
];
const SERIF_FONT_PRIORITY: &[&str] = &[
    "Noto Serif",
    "Liberation Serif",
    "DejaVu Serif",
    "Linux Libertine",
    "Times New Roman",
    "Georgia",
];

/// Picks the best initial ComboRow selection: the user's already-chosen font
/// if it's in the list, else the first name from `priority` that's actually
/// available, else index 0 as a last resort.
fn best_font_index(fonts: &[String], current: &str, priority: &[&str]) -> u32 {
    if let Some(i) = fonts.iter().position(|f| f == current) {
        return i as u32;
    }
    for name in priority {
        if let Some(i) = fonts.iter().position(|f| f == name) {
            return i as u32;
        }
    }
    0
}

/// A list-item factory that renders each font name set in its own font, so
/// the Sans/Serif dropdowns preview the choice instead of listing plain text.
fn font_preview_factory() -> gtk4::SignalListItemFactory {
    let factory = gtk4::SignalListItemFactory::new();
    factory.connect_setup(move |_, obj| {
        let Some(item) = obj.downcast_ref::<gtk4::ListItem>() else {
            return;
        };
        let label = Label::new(None);
        label.set_xalign(0.0);
        label.set_margin_start(6);
        label.set_margin_end(6);
        label.set_margin_top(4);
        label.set_margin_bottom(4);
        item.set_child(Some(&label));
    });
    factory.connect_bind(move |_, obj| {
        let Some(item) = obj.downcast_ref::<gtk4::ListItem>() else {
            return;
        };
        let Some(label) = item.child().and_then(|w| w.downcast::<Label>().ok()) else {
            return;
        };
        let Some(text) = item
            .item()
            .and_then(|o| o.downcast::<gtk4::StringObject>().ok())
        else {
            return;
        };
        let name = text.string().to_string();
        label.set_text(&name);
        let mut desc = gtk4::pango::FontDescription::new();
        desc.set_family(&name);
        let attrs = gtk4::pango::AttrList::new();
        attrs.insert(gtk4::pango::AttrFontDesc::new(&desc));
        label.set_attributes(Some(&attrs));
    });
    factory
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_already_chosen_font_is_preselected() {
        let fonts = vec!["Cantarell".to_string(), "Noto Sans".to_string()];
        assert_eq!(best_font_index(&fonts, "Noto Sans", SANS_FONT_PRIORITY), 1);
    }

    #[test]
    fn with_nothing_chosen_a_known_good_font_wins_over_alphabetical_order() {
        // "Abyssinica" would otherwise be the default purely by sorting first.
        let fonts = vec!["Abyssinica SIL".to_string(), "Noto Sans".to_string()];
        assert_eq!(best_font_index(&fonts, "", SANS_FONT_PRIORITY), 1);
    }

    #[test]
    fn a_font_list_with_none_of_the_preferred_names_still_selects_something() {
        let fonts = vec!["Abyssinica SIL".to_string()];
        assert_eq!(best_font_index(&fonts, "", SANS_FONT_PRIORITY), 0);
    }

    /// A choice in a drop-down row sits beside the row's title in a dialog
    /// about 700 px wide; a long one is cut off with "…" and can't be read.
    #[test]
    fn choices_in_comfort_drop_downs_are_short_enough_to_read_in_full() {
        let src = include_str!("settings_dialog.rs");
        let start = src.find("let quiet_group").unwrap();
        let end = src.find("let reset_group").unwrap();
        let mut long = Vec::new();
        for call in src[start..end].split("combo(").skip(1) {
            let Some(list) = call.split("&[").nth(1).and_then(|l| l.split(']').next()) else {
                continue;
            };
            for choice in list.split('"').skip(1).step_by(2) {
                if choice.chars().count() > 24 {
                    long.push(choice.to_string());
                }
            }
        }
        assert!(long.is_empty(), "choices too long to read: {long:?}");
    }
}
