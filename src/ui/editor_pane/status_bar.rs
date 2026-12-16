//! The status bar along the bottom: the name-as-label toggles, cursor and word-count readouts, version button and breadcrumb.

use super::*;
use crate::i18n::tr;

pub(super) struct StatusBar {
    pub(super) status_bar: GtkBox,
    pub(super) gost_label: Label,
    pub(super) gost_btn: Button,
    pub(super) autocorrect_label: Label,
    pub(super) autocorrect_btn: Button,
    pub(super) search_label: Label,
    pub(super) search_btn: Button,
    pub(super) focus_label: Label,
    pub(super) focus_toggle_btn: Button,
    pub(super) autosave_label: Label,
    pub(super) autosave_toggle_btn: Button,
    pub(super) format_bar_label: Label,
    pub(super) format_bar_toggle_btn: Button,
    pub(super) rubrics_label: Label,
    pub(super) rubrics_btn: Button,
    pub(super) undo_btn: Button,
    pub(super) redo_btn: Button,
    pub(super) cursor_label: Label,
    pub(super) safe_label: Label,
    pub(super) safe_btn: Button,
    pub(super) lsp_status_label: Label,
    pub(super) diag_label: Label,
    pub(super) diag_btn: Button,
    pub(super) on_diag_click: Rc<RefCell<Option<Box<dyn Fn()>>>>,
    pub(super) simple_mode_label: Label,
    pub(super) simple_mode_btn: Button,
    pub(super) section_wc_label: Label,
    pub(super) cite_count_label: Label,
    pub(super) cite_count_btn: Button,
    pub(super) word_count_label: Label,
    pub(super) wc_btn: Button,
    pub(super) session_delta_label: Label,
    pub(super) goal_fraction: Rc<Cell<f64>>,
    pub(super) goal_celebrating: Rc<Cell<bool>>,
    pub(super) goal_ring: DrawingArea,
    pub(super) version_btn: Button,
    pub(super) breadcrumb_label: Label,
}

pub(super) fn build_status_bar() -> StatusBar {
    let status_bar = GtkBox::new(Orientation::Horizontal, 0);
    status_bar.set_hexpand(true);
    status_bar.add_css_class("fond-chrome");
    status_bar.add_css_class("fond-statusbar");
    status_bar.add_css_class("fond-edge-top");

    // Lives in the hamburger menu — a whole-UI font switch is a setting you
    // change once, not something to keep a status-bar chip for.
    let gost_label = Label::new(Some("GOST type B font"));
    gost_label.set_use_markup(true);
    gost_label.set_halign(gtk4::Align::Start);
    gost_label.set_hexpand(true);

    // Same row padding as make_menu_item() in app_window, so it lines up
    // with the menu items either side of it.
    let gost_row = GtkBox::new(Orientation::Horizontal, 0);
    gost_row.set_margin_start(4);
    gost_row.set_margin_end(6);
    gost_row.append(&menu_check());
    gost_row.append(&gost_label);

    let gost_btn = Button::new();
    gost_btn.set_child(Some(&gost_row));
    gost_btn.add_css_class("flat");
    gost_btn.add_css_class("zerkalo-menu-row");
    gost_btn.set_tooltip_text(super::toggle_tip("GOST type B font", false).as_deref());

    // Matches gost_label above and make_menu_item()'s rows: this button is
    // packed into the hamburger, not the status bar, so it drops the
    // dim/caption status-toggle styling that made it read as a stray.
    let autocorrect_label = Label::new(Some("Autocorrect"));
    autocorrect_label.set_use_markup(true);
    autocorrect_label.set_halign(gtk4::Align::Start);
    autocorrect_label.set_hexpand(true);

    let autocorrect_row = GtkBox::new(Orientation::Horizontal, 0);
    autocorrect_row.set_margin_start(4);
    autocorrect_row.set_margin_end(6);
    autocorrect_row.append(&menu_check());
    autocorrect_row.append(&autocorrect_label);

    let autocorrect_btn = Button::new();
    autocorrect_btn.set_child(Some(&autocorrect_row));
    autocorrect_btn.add_css_class("flat");
    autocorrect_btn.add_css_class("zerkalo-menu-row");
    autocorrect_btn.set_tooltip_text(super::toggle_tip("Autocorrect", false).as_deref());
    autocorrect_btn.update_property(&[gtk4::accessible::Property::Label("Autocorrect")]);

    let search_label = Label::new(Some("search"));
    search_label.add_css_class("dim-label");
    search_label.add_css_class("caption");
    search_label.set_use_markup(true);
    search_label.set_margin_top(3);
    search_label.set_margin_bottom(3);
    let search_btn = Button::new();
    search_btn.set_child(Some(&search_label));
    search_btn.add_css_class("flat");
    search_btn.add_css_class("status-toggle");
    search_btn.set_tooltip_text(Some(crate::keybindings::shown("Find and replace ({find})")));
    search_btn.set_margin_start(4);
    search_btn.set_margin_end(4);
    let focus_label = Label::new(Some("focus"));
    focus_label.add_css_class("dim-label");
    focus_label.add_css_class("caption");
    focus_label.set_use_markup(true);
    focus_label.set_margin_top(3);
    focus_label.set_margin_bottom(3);

    let focus_toggle_btn = Button::new();
    focus_toggle_btn.set_child(Some(&focus_label));
    focus_toggle_btn.add_css_class("flat");
    focus_toggle_btn.add_css_class("status-toggle");
    focus_toggle_btn.set_tooltip_text(super::toggle_tip("focus", false).as_deref());
    focus_toggle_btn.set_margin_end(4);
    focus_toggle_btn
        .update_property(&[gtk4::accessible::Property::Label(&tr("status-focus-name"))]);

    let autosave_label = Label::new(Some("autosave"));
    autosave_label.add_css_class("dim-label");
    autosave_label.add_css_class("caption");
    autosave_label.set_use_markup(true);
    autosave_label.set_margin_top(3);
    autosave_label.set_margin_bottom(3);
    let autosave_toggle_btn = Button::new();
    autosave_toggle_btn.set_child(Some(&autosave_label));
    autosave_toggle_btn.add_css_class("flat");
    autosave_toggle_btn.add_css_class("status-toggle");
    autosave_toggle_btn.set_tooltip_text(super::toggle_tip("autosave", false).as_deref());
    autosave_toggle_btn.set_margin_end(4);
    autosave_toggle_btn.update_property(&[gtk4::accessible::Property::Label("Autosave")]);

    let format_bar_label = Label::new(Some("format bar"));
    format_bar_label.add_css_class("dim-label");
    format_bar_label.add_css_class("caption");
    format_bar_label.set_use_markup(true);
    format_bar_label.set_margin_top(3);
    format_bar_label.set_margin_bottom(3);
    set_toggle_label(&format_bar_label, "format bar", true);

    let format_bar_toggle_btn = Button::new();
    format_bar_toggle_btn.set_child(Some(&format_bar_label));
    format_bar_toggle_btn.add_css_class("flat");
    format_bar_toggle_btn.add_css_class("status-toggle");
    format_bar_toggle_btn.set_tooltip_text(super::toggle_tip("format bar", true).as_deref());
    format_bar_toggle_btn.set_margin_end(4);
    format_bar_toggle_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
        "status-format-bar-name",
    ))]);

    // Only shown for a document that defines #rubric — see sync_rubric_toggle.
    let rubrics_label = Label::new(Some("rubrics"));
    rubrics_label.add_css_class("dim-label");
    rubrics_label.add_css_class("caption");
    rubrics_label.set_use_markup(true);
    rubrics_label.set_margin_top(3);
    rubrics_label.set_margin_bottom(3);
    let rubrics_btn = Button::new();
    rubrics_btn.set_child(Some(&rubrics_label));
    rubrics_btn.add_css_class("flat");
    rubrics_btn.add_css_class("status-toggle");
    rubrics_btn.set_margin_end(4);
    rubrics_btn.set_visible(false);
    rubrics_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
        "status-rubrics-name",
    ))]);

    let sb_sep1 = gtk4::Separator::new(Orientation::Vertical);
    sb_sep1.add_css_class("statusbar-sep");
    sb_sep1.set_margin_start(6);
    sb_sep1.set_margin_end(6);
    sb_sep1.set_margin_top(6);
    sb_sep1.set_margin_bottom(6);

    let undo_btn = Button::from_icon_name("edit-undo-symbolic");
    undo_btn.add_css_class("flat");
    undo_btn.set_tooltip_text(Some(&tr("status-undo-tooltip")));
    undo_btn.set_sensitive(false);
    undo_btn.update_property(&[gtk4::accessible::Property::Label(&tr("status-undo-name"))]);

    let redo_btn = Button::from_icon_name("edit-redo-symbolic");
    redo_btn.add_css_class("flat");
    redo_btn.set_tooltip_text(Some(&tr("status-redo-tooltip")));
    redo_btn.set_sensitive(false);
    redo_btn.update_property(&[gtk4::accessible::Property::Label(&tr("status-redo-name"))]);

    let cursor_label = Label::new(Some("L1:C1"));
    cursor_label.add_css_class("dim-label");
    cursor_label.add_css_class("caption");
    cursor_label.set_margin_start(12);
    cursor_label.set_margin_top(3);
    cursor_label.set_margin_bottom(3);
    cursor_label.set_tooltip_text(Some(&tr("status-cursor-tooltip")));

    // The one steady, quiet line: "Saved · backed up 12 min ago".
    let safe_label = Label::new(None);
    safe_label.add_css_class("dim-label");
    safe_label.add_css_class("caption");
    safe_label.set_margin_start(8);
    safe_label.set_margin_top(3);
    safe_label.set_margin_bottom(3);
    safe_label.set_halign(gtk4::Align::Start);
    // A button, so the line is also the way back to anything that was said
    // and has gone: clicking it lists the recent messages.
    let safe_btn = Button::new();
    safe_btn.set_child(Some(&safe_label));
    safe_btn.add_css_class("flat");
    safe_btn.add_css_class("status-toggle");
    safe_btn.set_tooltip_text(Some(&tr("status-messages-tooltip")));
    safe_btn.connect_clicked(crate::ui::notify::show_recent);
    let lsp_status_label = Label::new(None);
    lsp_status_label.add_css_class("dim-label");
    lsp_status_label.add_css_class("caption");
    lsp_status_label.set_use_markup(true);
    lsp_status_label.set_margin_start(8);
    // First in the bar, so it takes its natural width before anything else
    // is measured — no width needs reserving. The ceiling and ellipsis are
    // there for the rare very long LSP description.
    lsp_status_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    lsp_status_label.set_max_width_chars(86);
    lsp_status_label.set_margin_top(3);
    lsp_status_label.set_margin_bottom(3);

    let diag_label = Label::new(None);
    diag_label.add_css_class("dim-label");
    diag_label.add_css_class("caption");
    let diag_btn = Button::new();
    diag_btn.set_child(Some(&diag_label));
    diag_btn.add_css_class("flat");
    diag_btn.add_css_class("status-toggle");
    diag_btn.set_margin_start(8);
    diag_btn.set_tooltip_text(Some(&tr("status-problems-tooltip")));
    diag_btn.set_visible(false);
    let on_diag_click: Rc<RefCell<Option<Box<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    {
        let cb = on_diag_click.clone();
        diag_btn.connect_clicked(move |_| {
            if let Some(f) = cb.borrow().as_ref() {
                f();
            }
        });
    }

    let left_spacer = GtkBox::new(Orientation::Horizontal, 0);
    left_spacer.set_hexpand(true);

    let simple_mode_label = Label::new(None);
    simple_mode_label.add_css_class("caption");
    simple_mode_label.set_use_markup(true);
    simple_mode_label.set_margin_top(3);
    simple_mode_label.set_margin_bottom(3);

    let simple_mode_btn = Button::new();
    simple_mode_btn.set_child(Some(&simple_mode_label));
    simple_mode_btn.add_css_class("flat");
    simple_mode_btn.add_css_class("status-toggle");
    simple_mode_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
        "status-template-lines-name",
    ))]);

    let sep1 = gtk4::Separator::new(Orientation::Vertical);
    sep1.add_css_class("statusbar-sep");
    sep1.set_margin_start(6);
    sep1.set_margin_end(6);
    sep1.set_margin_top(6);
    sep1.set_margin_bottom(6);

    let section_wc_label = Label::new(None);
    section_wc_label.add_css_class("dim-label");
    section_wc_label.add_css_class("caption");
    section_wc_label.set_margin_start(8);
    section_wc_label.set_margin_end(4);
    section_wc_label.set_margin_top(3);
    section_wc_label.set_margin_bottom(3);

    let word_count_label = Label::new(Some(""));
    word_count_label.add_css_class("dim-label");
    word_count_label.add_css_class("caption");
    word_count_label.set_xalign(1.0);

    let wc_btn = Button::new();
    wc_btn.set_child(Some(&word_count_label));
    wc_btn.add_css_class("flat");
    wc_btn.set_margin_end(4);
    wc_btn.set_margin_top(1);
    wc_btn.set_margin_bottom(1);
    wc_btn.set_tooltip_text(Some(&tr("status-word-count-tooltip")));

    let cite_count_label = Label::new(Some("citations in count"));
    cite_count_label.add_css_class("dim-label");
    cite_count_label.add_css_class("caption");
    cite_count_label.set_use_markup(true);
    cite_count_label.set_margin_top(3);
    cite_count_label.set_margin_bottom(3);
    let cite_count_btn = Button::new();
    cite_count_btn.set_child(Some(&cite_count_label));
    cite_count_btn.add_css_class("flat");
    cite_count_btn.add_css_class("status-toggle");
    cite_count_btn.set_tooltip_text(Some(
        "Count the words of in-text citations — \"(Smith 2020)\" is two — as the \
         finished document prints them. Off: citations are left out of every word count.",
    ));
    cite_count_btn.set_margin_end(4);
    cite_count_btn.set_visible(false);
    cite_count_btn.update_property(&[gtk4::accessible::Property::Label(&tr(
        "status-count-citations-name",
    ))]);

    let sep2 = gtk4::Separator::new(Orientation::Vertical);
    sep2.add_css_class("statusbar-sep");
    sep2.set_margin_start(6);
    sep2.set_margin_end(6);
    sep2.set_margin_top(6);
    sep2.set_margin_bottom(6);

    let session_delta_label = Label::new(None);
    session_delta_label.add_css_class("dim-label");
    session_delta_label.add_css_class("caption");
    session_delta_label.set_margin_end(8);
    session_delta_label.set_margin_top(3);
    session_delta_label.set_margin_bottom(3);
    session_delta_label.set_visible(false);

    let goal_fraction: Rc<Cell<f64>> = Rc::new(Cell::new(0.0));
    let goal_celebrating: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let goal_ring = DrawingArea::new();
    goal_ring.set_visible(false);
    goal_ring.set_valign(gtk4::Align::Center);
    goal_ring.set_size_request(22, 22);
    goal_ring.set_margin_end(6);
    goal_ring.set_tooltip_text(Some(&tr("status-goal-tooltip")));
    goal_ring.add_css_class("goal-ring");
    {
        let frac_rc = goal_fraction.clone();
        let cel_rc = goal_celebrating.clone();
        let ring_widget = goal_ring.clone();
        goal_ring.set_draw_func(move |_da, cr, w, h| {
            let cx = w as f64 / 2.0;
            let cy = h as f64 / 2.0;
            let radius = (w.min(h) as f64 / 2.0) - 2.0;
            let celebrating = cel_rc.get();

            // Query theme colors on every draw so a theme/accent switch is
            // reflected immediately, matching the pattern in apply_comment_highlights.
            #[allow(deprecated)]
            let ctx = ring_widget.style_context();
            #[allow(deprecated)]
            let track = ctx
                .lookup_color("window_fg_color")
                .unwrap_or(gtk4::gdk::RGBA::new(0.5, 0.5, 0.5, 1.0));
            #[allow(deprecated)]
            let accent = ctx
                .lookup_color("accent_color")
                .unwrap_or(gtk4::gdk::RGBA::new(0.2, 0.4, 0.9, 1.0));
            #[allow(deprecated)]
            let success = ctx
                .lookup_color("success_color")
                .unwrap_or(gtk4::gdk::RGBA::new(0.2, 0.8, 0.2, 1.0));

            cr.set_line_width(if celebrating { 3.5 } else { 2.5 });
            cr.set_source_rgba(
                track.red() as f64,
                track.green() as f64,
                track.blue() as f64,
                0.2,
            );
            cr.arc(cx, cy, radius, 0.0, 2.0 * std::f64::consts::PI);
            let _ = cr.stroke();
            let frac = frac_rc.get();
            if frac > 0.0 {
                let end_angle = -std::f64::consts::FRAC_PI_2 + frac * 2.0 * std::f64::consts::PI;
                let progress = if frac >= 1.0 || celebrating {
                    &success
                } else {
                    &accent
                };
                if celebrating {
                    cr.set_line_width(3.5);
                }
                cr.set_source_rgba(
                    progress.red() as f64,
                    progress.green() as f64,
                    progress.blue() as f64,
                    0.9,
                );
                cr.arc(cx, cy, radius, -std::f64::consts::FRAC_PI_2, end_angle);
                let _ = cr.stroke();
            }
        });
    }

    let version_btn = Button::with_label(concat!("v", env!("CARGO_PKG_VERSION")));
    version_btn.add_css_class("flat");
    version_btn.add_css_class("dim-label");
    version_btn.add_css_class("caption");
    version_btn.set_margin_end(4);
    version_btn.set_tooltip_text(Some(&tr("status-changelog-tooltip")));

    // ── Status bar assembly ───────────────────────────────────────────────
    //
    // The completion hint follows the save state, writing history and search,
    // with every standing control packed to the far right behind an
    // expanding spacer. The hint is the only
    // thing here that changes with what you're doing rather than how the
    // app is set up, and it needs room for a name, a description and its
    // keys — so it gets the whole left half of the window and the settings
    // queue up out of its way.
    // Search sits on the left, beside the save state (app_window puts
    // "writing history" between the two), where the eye already is.

    // Where the cursor is ("Intro › Methods") and that section's word count.
    // These used to head a row of their own above the formatting bar; they
    // now sit at the left of the status bar so the editor has one bar on top.
    let breadcrumb_label = Label::new(Some(""));
    breadcrumb_label.add_css_class("dim-label");
    breadcrumb_label.add_css_class("caption");
    breadcrumb_label.set_margin_start(8);
    breadcrumb_label.set_max_width_chars(32);
    breadcrumb_label.set_xalign(0.0);
    breadcrumb_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    status_bar.append(&safe_btn);
    status_bar.append(&search_btn);
    status_bar.append(&breadcrumb_label);
    status_bar.append(&section_wc_label);
    status_bar.append(&lsp_status_label);
    status_bar.append(&left_spacer);
    status_bar.append(&autosave_toggle_btn);
    status_bar.append(&format_bar_toggle_btn);
    status_bar.append(&rubrics_btn);
    status_bar.append(&sb_sep1);
    status_bar.append(&cursor_label);
    status_bar.append(&diag_btn);
    status_bar.append(&sep1);
    status_bar.append(&cite_count_btn);
    status_bar.append(&wc_btn);
    status_bar.append(&sep2);
    status_bar.append(&session_delta_label);
    status_bar.append(&goal_ring);
    status_bar.append(&version_btn);

    StatusBar {
        status_bar,
        gost_label,
        gost_btn,
        autocorrect_label,
        autocorrect_btn,
        search_label,
        search_btn,
        focus_label,
        focus_toggle_btn,
        autosave_label,
        autosave_toggle_btn,
        format_bar_label,
        format_bar_toggle_btn,
        rubrics_label,
        rubrics_btn,
        undo_btn,
        redo_btn,
        cursor_label,
        safe_label,
        safe_btn,
        lsp_status_label,
        diag_label,
        diag_btn,
        on_diag_click,
        simple_mode_label,
        simple_mode_btn,
        section_wc_label,
        cite_count_label,
        cite_count_btn,
        word_count_label,
        wc_btn,
        session_delta_label,
        goal_fraction,
        goal_celebrating,
        goal_ring,
        version_btn,
        breadcrumb_label,
    }
}

/// The check mark at the start of a menu row that switches something on and
/// off, where the menu's own rows keep room for one; transparent while it is
/// off so the label lines up with the rows around it either way (see
/// `set_menu_toggle_label`).
fn menu_check() -> gtk4::Image {
    let check = gtk4::Image::from_icon_name("object-select-symbolic");
    check.set_opacity(0.0);
    check.set_margin_end(4);
    check
}
