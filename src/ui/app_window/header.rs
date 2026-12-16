//! Header bar construction: the title/open dropdown, the primary buttons, and
//! the hamburger popover. Split out of `AppWindow::new`.

use crate::i18n::tr;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Label, MenuButton, Orientation, Popover, ToggleButton};
use libadwaita as adw;

use super::{build_hamburger_menu_items, HamburgerItems};

/// The hamburger popover's rows, kept together so the menu-wiring helpers can
/// take one value instead of 22 parameters.
pub(super) struct Menus {
    pub(super) menu_about_item: Button,
    pub(super) menu_whats_new_item: Button,
    pub(super) menu_export_item: Button,
    pub(super) menu_export_web_item: Button,
    pub(super) menu_writing_history_item: Button,
    pub(super) menu_help_item: Button,
    pub(super) menu_shortcuts_item: Button,
    pub(super) menu_what_things_do_item: Button,
    pub(super) menu_take_tour_item: Button,
    pub(super) menu_import_item: Button,
    pub(super) menu_import_pdf_item: Button,
    pub(super) menu_new_item: Button,
    pub(super) menu_new_template_item: Button,
    pub(super) menu_open_item: Button,
    pub(super) menu_print_item: Button,
    pub(super) menu_reapply_template_item: Button,
    pub(super) menu_repair_markers_item: Button,
    pub(super) menu_refs_item: Button,
    pub(super) menu_depgraph_item: Button,
    pub(super) menu_table_item: Button,
    pub(super) menu_tidy_refs_item: Button,
    pub(super) menu_scripture_index_item: Button,
    pub(super) menu_ancient_item: Button,
    pub(super) menu_hand_in_check_item: Button,
    pub(super) menu_save_as_item: Button,
    pub(super) menu_duplicate_item: Button,
    pub(super) menu_get_latest_item: Button,
    pub(super) menu_replace_with_online_item: Button,
    pub(super) menu_save_item: Button,
    pub(super) menu_settings_item: Button,
    pub(super) menu_snapshots_item: Button,
    pub(super) menu_history_item: Button,
    pub(super) menu_recover_item: Button,
    pub(super) menu_writing_stats_item: Button,
}

/// Every widget the header bar owns, handed back for the wiring that happens
/// later in `AppWindow::new`. Construction only — nothing here is connected to
/// a handler yet.
pub(super) struct HeaderWidgets {
    pub(super) menus: Menus,
    pub(super) compile_btn: Button,
    pub(super) compile_mode_slot: GtkBox,
    pub(super) draft_toggle: ToggleButton,
    pub(super) file_title_widget: adw::WindowTitle,
    pub(super) gost_menu_slot: GtkBox,
    pub(super) header: adw::HeaderBar,
    /// ☰ → Simple layout, a switch whose state is the layout's.
    pub(super) simple_layout_action: gtk4::gio::SimpleAction,
    pub(super) library_btn: Button,
    pub(super) menu_btn: MenuButton,
    pub(super) menu_popover: Popover,
    pub(super) preview_label: Label,
    pub(super) print_header_btn: Button,
    pub(super) recompile_header_btn: Button,
    pub(super) sidebar_btn: Button,
    pub(super) style_box: GtkBox,
    pub(super) style_btn: Button,
    pub(super) style_popover: Popover,
    pub(super) sync_btn: Button,
    pub(super) sync_badge: Label,
    pub(super) title_extras: GtkBox,
}

/// Builds the header bar, the hamburger popover and the open dropdown.
pub(super) fn build_header() -> HeaderWidgets {
    // ── Header bar ──────────────────────────────────────────────────────

    let header = adw::HeaderBar::new();
    header.add_css_class("fond-chrome");

    // Start: sidebar toggle + insert panel toggle (flat, left side)
    let sidebar_btn = Button::from_icon_name("sidebar-show-symbolic");
    sidebar_btn.set_tooltip_text(Some(&tr("header-sidebar-tooltip")));
    sidebar_btn.add_css_class("flat");
    sidebar_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
        "header-sidebar-name",
    ))]);
    header.pack_start(&sidebar_btn);

    // Every new document now lives in the Zerkalo folder, so the Library is
    // the way back to your work — it sits at eye level, not in the status bar.
    let library_btn = Button::new();
    library_btn.set_child(Some(
        &adw::ButtonContent::builder()
            .icon_name("folder-documents-symbolic")
            .label(tr("header-library"))
            .build(),
    ));
    library_btn.add_css_class("flat");
    library_btn.set_tooltip_text(Some(&tr("header-library-tooltip")));
    header.pack_start(&library_btn);

    // Style switcher dropdown — placed in header start, beside the title
    let style_names = crate::styles::styles()
        .iter()
        .map(|(n, _, _, _, _)| *n)
        .collect::<Vec<_>>();
    let style_box = GtkBox::new(Orientation::Vertical, 0);
    style_box.set_margin_top(4);
    style_box.set_margin_bottom(4);
    let style_popover = Popover::new();
    style_popover.set_child(Some(&style_box));
    let style_btn = Button::with_label(&tr("header-style"));
    style_btn.add_css_class("flat");
    style_btn.set_tooltip_text(Some(
        "Switch citation & heading style instantly (Ctrl+Z to undo). For CV, title \
         page, and other document settings, use ≡ → Change document style…",
    ));
    {
        let sp = style_popover.clone();
        let sb = style_btn.clone();
        style_btn.connect_clicked(move |_| {
            sp.set_parent(&sb);
            if sp.is_visible() {
                sp.popdown();
            } else {
                sp.popup();
            }
        });
    }
    for name in &style_names {
        let row = Button::new();
        row.set_label(name);
        row.set_halign(Align::Start);
        row.add_css_class("flat");
        row.set_size_request(160, -1);
        style_box.append(&row);
    }
    // Wire style buttons after editor_pane is available (done below)

    // ── Compilation profile toggle (status bar) ──────────────────────────
    let draft_label = gtk4::Label::new(Some(&tr("header-final")));
    draft_label.add_css_class("caption");
    let draft_toggle = ToggleButton::new();
    draft_toggle.set_child(Some(&draft_label));
    draft_toggle.add_css_class("flat");
    draft_toggle.set_tooltip_text(Some(&tr("header-draft-tooltip")));

    // ── Primary header buttons (packed together at end of section) ────────
    let preview_label = Label::new(Some(&tr("header-preview")));
    preview_label.set_use_markup(true);
    let compile_btn = Button::new();
    compile_btn.set_child(Some(&preview_label));
    compile_btn.set_tooltip_text(Some(&tr("header-preview-tooltip")));
    compile_btn.add_css_class("flat");

    let recompile_header_btn = Button::from_icon_name("view-refresh-symbolic");
    recompile_header_btn.set_tooltip_text(Some(crate::keybindings::shown(
        "Update the preview ({compile})",
    )));
    recompile_header_btn.add_css_class("flat");
    recompile_header_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
        "header-update-preview-name",
    ))]);

    // A plain icon button gives no sign that there's anything waiting to be
    // backed up, so a small dot is overlaid on the icon and toggled between
    // hidden (everything backed up), amber (changes waiting to sync — the
    // "warning" style class) and red ("error") on the last attempt failing.
    // See `AppWindow::update_sync_badge` for what drives it.
    // "vcs-push-symbolic" isn't in the Adwaita icon set (only in some
    // desktop-provided themes like Breeze), so it silently rendered as a
    // missing-icon placeholder in the flatpak, which only bundles Adwaita.
    // "mail-send-receive-symbolic" — the up/down arrow pair GNOME apps
    // already use for a sync action — actually resolves everywhere.
    let sync_icon = gtk4::Image::from_icon_name("mail-send-receive-symbolic");
    let sync_badge = Label::new(Some("\u{25cf}"));
    sync_badge.add_css_class("fond-section-dot");
    sync_badge.set_valign(Align::Start);
    sync_badge.set_halign(Align::End);
    sync_badge.set_visible(false);
    let sync_overlay = gtk4::Overlay::new();
    sync_overlay.set_child(Some(&sync_icon));
    sync_overlay.add_overlay(&sync_badge);

    let sync_btn = Button::new();
    sync_btn.set_child(Some(&sync_overlay));
    sync_btn.set_tooltip_text(Some(crate::keybindings::shown(
        "Save a version and back it up ({git_sync})",
    )));
    sync_btn.add_css_class("flat");
    sync_btn.update_property(&[gtk4::accessible::Property::Label(&tr("header-backup-name"))]);

    // No separate plain-Save icon in the header: with Sync (which saves
    // everything first, then backs it up) standing right beside it, that
    // would be a second button doing a subset of what the first already
    // does — redundant, and confusing about which one to reach for. Ctrl+S
    // (bound directly in `mod.rs`'s key handler) and the hamburger's Save
    // row (which the command palette's "Save" entry also dispatches
    // through) cover a fast, non-backing-up save. A previous version of
    // this comment claimed a hidden `save_btn` was still needed because
    // "the command palette and a few other call sites address it by
    // emitting its click" — that stopped being true (the palette's "save"
    // id maps to the hamburger's row, not this one) well before the button
    // itself was ever removed, leaving it fully unreachable: never packed
    // into any container, and nothing left calling `.emit_clicked()` on it
    // either. Removed rather than left as dead code with a stale
    // justification.

    // Connected further down, alongside the hamburger's Print item — the
    // panes it needs don't exist yet at this point.
    let print_header_btn = Button::from_icon_name("printer-symbolic");
    print_header_btn.set_tooltip_text(Some(&tr("header-print-tooltip")));
    print_header_btn.add_css_class("flat");
    print_header_btn
        .update_property(&[gtk4::accessible::Property::Label(&tr("header-print-name"))]);

    // ── Hamburger menu items (using make_menu_item for left+shortcut layout) ──
    let HamburgerItems {
        menu_about_item,
        menu_export_item,
        menu_export_web_item,
        menu_writing_history_item,
        menu_help_item,
        menu_shortcuts_item,
        menu_what_things_do_item,
        menu_take_tour_item,
        menu_whats_new_item,
        menu_import_item,
        menu_import_pdf_item,
        menu_new_item,
        menu_new_template_item,
        menu_open_item,
        menu_print_item,
        menu_reapply_template_item,
        menu_repair_markers_item,
        menu_refs_item,
        menu_depgraph_item,
        menu_table_item,
        menu_tidy_refs_item,
        menu_scripture_index_item,
        menu_ancient_item,
        menu_hand_in_check_item,
        menu_save_as_item,
        menu_duplicate_item,
        menu_get_latest_item,
        menu_replace_with_online_item,
        menu_save_item,
        menu_settings_item,
        menu_snapshots_item,
        menu_history_item,
        menu_recover_item,
        menu_writing_stats_item,
    } = build_hamburger_menu_items();

    // ── The main menu ─────────────────────────────────────────────────────
    //
    // A real menu (`PopoverMenu`), so a screen reader hears a menu with items,
    // the arrow keys move through it, and each item shows its shortcut. The
    // rows built above stay the single place each command is wired: every
    // menu item's action presses its row, and a row's sensitivity (no
    // document open, say) greys its item out. Five clusters: New & Open,
    // Document tools, Save and versions, Export & print, Settings, then
    // Help & about.
    let kb = crate::keybindings::Keybindings::load();
    let actions = gtk4::gio::SimpleActionGroup::new();
    let entry = |name: &str, button: &Button, binding: Option<&str>| -> gtk4::gio::MenuItem {
        let action = gtk4::gio::SimpleAction::new(name, None);
        let row = button.clone();
        action.connect_activate(move |_, _| row.emit_clicked());
        button
            .bind_property("sensitive", &action, "enabled")
            .sync_create()
            .build();
        actions.add_action(&action);
        let item = gtk4::gio::MenuItem::new(
            Some(&super::menu_item_label(button)),
            Some(&format!("menu.{name}")),
        );
        if let Some(accel) = binding.and_then(crate::keybindings::gtk_accel) {
            item.set_attribute_value("accel", Some(&accel.to_variant()));
        }
        item
    };
    let section = |items: &[gtk4::gio::MenuItem]| {
        let menu = gtk4::gio::Menu::new();
        for item in items {
            menu.append_item(item);
        }
        menu
    };

    let model = gtk4::gio::Menu::new();
    // New & Open: creating, opening, and bringing a document in from another
    // format all answer the same question, so Import sits here too.
    model.append_section(
        None,
        &section(&[
            entry("new-from-template", &menu_new_template_item, None),
            entry("new-blank", &menu_new_item, None),
        ]),
    );
    model.append_section(
        None,
        &section(&[
            entry("open", &menu_open_item, None),
            entry("import", &menu_import_item, Some("ctrl+shift+i")),
        ]),
    );
    // Document tools: what acts on the current document but isn't an
    // everyday action.
    let document_tools = section(&[
        entry("insert-table", &menu_table_item, None),
        entry("hand-in-check", &menu_hand_in_check_item, None),
        entry("tidy-references", &menu_tidy_refs_item, None),
        entry("ancient-index", &menu_scripture_index_item, None),
        entry("ancient-helper", &menu_ancient_item, None),
        entry("citations", &menu_refs_item, None),
        entry("change-style", &menu_reapply_template_item, None),
        entry("file-map", &menu_depgraph_item, None),
        entry("repair-template", &menu_repair_markers_item, None),
    ]);
    model.append_section(None, &{
        let m = gtk4::gio::Menu::new();
        m.append_submenu(Some(&tr("menu-document-tools")), &document_tools);
        m
    });
    // Save and versions.
    let version_history = section(&[
        entry("saved-versions", &menu_snapshots_item, None),
        entry("online-history", &menu_history_item, None),
        entry("replace-with-online", &menu_replace_with_online_item, None),
    ]);
    let save_section = section(&[
        entry("save", &menu_save_item, Some(&kb.save)),
        entry("save-as", &menu_save_as_item, Some(&kb.save_as)),
        entry("duplicate", &menu_duplicate_item, None),
        entry("recover", &menu_recover_item, None),
        entry("get-latest", &menu_get_latest_item, None),
    ]);
    save_section.append_submenu(Some(&tr("menu-version-history")), &version_history);
    model.append_section(None, &save_section);
    // Export & print.
    let export_print = section(&[
        entry("export", &menu_export_item, None),
        entry("export-web", &menu_export_web_item, None),
        entry("export-writing-history", &menu_writing_history_item, None),
        entry("print", &menu_print_item, Some("ctrl+p")),
    ]);
    model.append_section(None, &{
        let m = gtk4::gio::Menu::new();
        m.append_submenu(Some(&tr("menu-export-print")), &export_print);
        m
    });
    // Settings, and the editor's own switches (filled once editor_pane
    // exists — it owns those buttons and their state).
    let settings_section = section(&[entry("settings", &menu_settings_item, None)]);
    let simple_layout_action =
        gtk4::gio::SimpleAction::new_stateful("simple-layout", None, &false.to_variant());
    actions.add_action(&simple_layout_action);
    settings_section.append(Some(&tr("menu-simple-layout")), Some("menu.simple-layout"));
    let editor_switches = gtk4::gio::MenuItem::new(None, None);
    editor_switches.set_attribute_value("custom", Some(&"editor-switches".to_variant()));
    settings_section.append_item(&editor_switches);
    model.append_section(None, &settings_section);
    // Help & about.
    let help_about = section(&[
        entry("writing-stats", &menu_writing_stats_item, None),
        entry("help", &menu_help_item, Some("ctrl+?")),
        entry("shortcuts", &menu_shortcuts_item, Some(&kb.shortcuts_help)),
        entry(
            "what-things-do",
            &menu_what_things_do_item,
            Some(&kb.help_overlay),
        ),
        entry("tour", &menu_take_tour_item, None),
        entry("whats-new", &menu_whats_new_item, None),
        entry("about", &menu_about_item, None),
    ]);
    model.append_section(None, &{
        let m = gtk4::gio::Menu::new();
        m.append_submenu(Some(&tr("menu-help-about")), &help_about);
        m
    });

    let gost_menu_slot = GtkBox::new(Orientation::Vertical, 0);
    let popover_menu = gtk4::PopoverMenu::from_model(Some(&model));
    popover_menu.add_child(&gost_menu_slot, "editor-switches");
    let menu_popover: Popover = popover_menu.upcast();
    let menu_btn = MenuButton::new();
    menu_btn.set_icon_name("open-menu-symbolic");
    menu_btn.set_tooltip_text(Some(&tr("header-main-menu")));
    menu_btn.update_property(&[gtk4::accessible::Property::Label(&tr("header-main-menu"))]);
    menu_btn.add_css_class("flat");
    menu_btn.insert_action_group("menu", Some(&actions));
    menu_btn.set_popover(Some(&menu_popover));

    // Header end section layout (left → right):
    //   sync | print | ⟳ compile now | compile mode | Preview | ≡
    // In GTK4 pack_end the last-packed widget is leftmost in the end section.
    // `compile_mode_slot` is packed empty here and filled further down, once
    // the config-backed compile-mode button exists — packing it late would
    // otherwise land it at the far left of the section, away from the
    // compile buttons it belongs with.
    let compile_mode_slot = GtkBox::new(Orientation::Horizontal, 0);
    header.pack_end(&menu_btn);
    header.pack_end(&compile_btn);
    header.pack_end(&compile_mode_slot);
    header.pack_end(&recompile_header_btn);
    header.pack_end(&print_header_btn);
    header.pack_end(&sync_btn);

    let file_title_widget = adw::WindowTitle::new("untitled", "");

    // Root-file controls sit immediately right of the document title, where
    // they read as being about *this* document. Filled in further down.
    let title_extras = GtkBox::new(Orientation::Horizontal, 4);
    let title_box = GtkBox::new(Orientation::Horizontal, 6);
    title_box.append(&file_title_widget);
    title_box.append(&title_extras);
    header.set_title_widget(Some(&title_box));

    HeaderWidgets {
        simple_layout_action,
        menus: Menus {
            menu_about_item,
            menu_export_item,
            menu_export_web_item,
            menu_writing_history_item,
            menu_help_item,
            menu_shortcuts_item,
            menu_what_things_do_item,
            menu_take_tour_item,
            menu_whats_new_item,
            menu_import_item,
            menu_import_pdf_item,
            menu_new_item,
            menu_new_template_item,
            menu_open_item,
            menu_print_item,
            menu_reapply_template_item,
            menu_repair_markers_item,
            menu_refs_item,
            menu_depgraph_item,
            menu_table_item,
            menu_tidy_refs_item,
            menu_scripture_index_item,
            menu_ancient_item,
            menu_hand_in_check_item,
            menu_save_as_item,
            menu_duplicate_item,
            menu_get_latest_item,
            menu_replace_with_online_item,
            menu_save_item,
            menu_settings_item,
            menu_snapshots_item,
            menu_history_item,
            menu_recover_item,
            menu_writing_stats_item,
        },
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
    }
}
