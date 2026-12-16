use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{
    Box as GtkBox, FlowBox, Image, Label, ListBox, ListBoxRow, Notebook, Orientation,
    ScrolledWindow, SelectionMode, Stack, ToggleButton,
};

type JumpCb = Rc<RefCell<Option<Box<dyn Fn(PathBuf, u32)>>>>;
type InsertCb = Rc<RefCell<Option<Box<dyn Fn(String)>>>>;
type ProjectModeCb = Rc<RefCell<Option<Box<dyn Fn(bool)>>>>;

#[derive(Clone)]
pub struct OutlinePanel {
    widget: GtkBox,
    list_box: ListBox,
    on_jump: JumpCb,
    on_symbol_insert: InsertCb,
    on_project_mode: ProjectModeCb,
    stack: Stack,
    /// (file_path, line_number) for each outline row — supports single and multi-file.
    row_positions: Rc<RefCell<Vec<(PathBuf, u32)>>>,
    max_depth: Rc<Cell<u32>>,
    /// Cached input for depth-filter re-renders.
    cached_files: Rc<RefCell<Vec<(PathBuf, String)>>>,
    /// Set while the panel is selecting a row to follow the cursor, so that
    /// selection does not bounce back and jump the editor to the heading the
    /// user is merely typing under.
    syncing: Rc<Cell<bool>>,
    /// The count set beside the section title.
    outline_count: Label,
    project_root: Rc<RefCell<Option<PathBuf>>>,
}

impl OutlinePanel {
    pub fn new() -> Self {
        let widget = GtkBox::new(Orientation::Vertical, 0);
        widget.add_css_class("fond-sidebar");
        widget.set_vexpand(true);

        // ── Gost-style segmented control: Outline | Symbols ──────────────────
        let seg_box = GtkBox::new(Orientation::Horizontal, 0);
        seg_box.add_css_class("linked");
        seg_box.set_margin_start(8);
        seg_box.set_margin_end(8);
        seg_box.set_margin_top(8);
        seg_box.set_margin_bottom(8);

        let outline_btn = ToggleButton::new();
        {
            let img = Image::from_icon_name("view-list-symbolic");
            img.set_pixel_size(20);
            outline_btn.set_child(Some(&img));
        }
        outline_btn.set_tooltip_text(Some("Document outline"));
        outline_btn.update_property(&[gtk4::accessible::Property::Label("Document outline")]);
        outline_btn.set_hexpand(true);
        outline_btn.set_active(true);

        let symbols_btn = ToggleButton::new();
        {
            let img = Image::from_icon_name("input-keyboard-symbolic");
            img.set_pixel_size(20);
            symbols_btn.set_child(Some(&img));
        }
        symbols_btn.set_tooltip_text(Some("Insert symbols"));
        symbols_btn.update_property(&[gtk4::accessible::Property::Label("Insert symbols")]);
        symbols_btn.set_hexpand(true);
        symbols_btn.set_group(Some(&outline_btn));

        let files_btn = ToggleButton::new();
        {
            let img = Image::from_icon_name("folder-documents-symbolic");
            img.set_pixel_size(20);
            files_btn.set_child(Some(&img));
        }
        files_btn.set_tooltip_text(Some("Project files"));
        files_btn.update_property(&[gtk4::accessible::Property::Label("Project files")]);
        files_btn.set_hexpand(true);
        files_btn.set_group(Some(&outline_btn));

        seg_box.append(&outline_btn);
        seg_box.append(&files_btn);
        seg_box.append(&symbols_btn);

        let outline_hdr = crate::ui::styles::fond_section_header("Outline", "fond-accent-outline");
        let outline_count = crate::ui::styles::fond_section_meta();
        // The count gives way first when the sidebar is narrow, so the header
        // no longer sets the sidebar's minimum width.
        outline_count.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        outline_hdr.append(&outline_count);
        widget.append(&outline_hdr);

        // ── Depth filter row ─────────────────────────────────────────────────
        let max_depth: Rc<Cell<u32>> = Rc::new(Cell::new(u32::MAX));

        let depth_box = GtkBox::new(Orientation::Horizontal, 0);
        depth_box.add_css_class("linked");
        depth_box.set_margin_start(8);
        depth_box.set_margin_end(8);
        depth_box.set_margin_top(6);
        depth_box.set_margin_bottom(6);

        let all_btn = ToggleButton::with_label("All");
        all_btn.set_active(true);
        all_btn.add_css_class("flat");
        all_btn.add_css_class("caption");

        // Depth buttons — closures stored for wiring after Self is built
        let depth_buttons: Vec<(ToggleButton, u32)> = [("H1", 1u32), ("H1–2", 2), ("H1–3", 3)]
            .iter()
            .map(|(label, depth)| {
                let btn = ToggleButton::with_label(label);
                btn.set_group(Some(&all_btn));
                btn.add_css_class("flat");
                btn.add_css_class("caption");
                depth_box.append(&btn);
                (btn, *depth)
            })
            .collect();
        depth_box.append(&all_btn);

        let project_btn = ToggleButton::new();
        {
            let img = Image::from_icon_name("folder-symbolic");
            img.set_pixel_size(16);
            project_btn.set_child(Some(&img));
        }
        project_btn.set_valign(gtk4::Align::Center);
        project_btn.set_tooltip_text(Some(
            "Show headings and word counts from every file in the project, not just the one you're editing",
        ));
        project_btn.update_property(&[gtk4::accessible::Property::Label("Whole project outline")]);

        // Whole-project and heading depth are set now and then, not glanced
        // at, so they share one ⋯ button instead of crowding the header
        // (which used to hold the sidebar at about 400 px wide).
        let options_box = GtkBox::new(Orientation::Vertical, 6);
        options_box.set_margin_top(6);
        options_box.set_margin_bottom(6);
        options_box.set_margin_start(6);
        options_box.set_margin_end(6);
        {
            let row = GtkBox::new(Orientation::Horizontal, 8);
            let lab = Label::new(Some("Whole project"));
            lab.set_xalign(0.0);
            lab.set_hexpand(true);
            row.append(&lab);
            row.append(&project_btn);
            options_box.append(&row);
            let lab = Label::new(Some("Heading levels"));
            lab.set_xalign(0.0);
            lab.add_css_class("dim-label");
            lab.add_css_class("caption");
            options_box.append(&lab);
            depth_box.set_margin_start(0);
            depth_box.set_margin_end(0);
            depth_box.set_margin_top(0);
            depth_box.set_margin_bottom(0);
            options_box.append(&depth_box);
        }
        let options_popover = gtk4::Popover::new();
        options_popover.set_child(Some(&options_box));
        let options_btn = gtk4::MenuButton::new();
        options_btn.set_icon_name("view-more-symbolic");
        options_btn.set_popover(Some(&options_popover));
        options_btn.add_css_class("flat");
        options_btn.set_valign(gtk4::Align::Center);
        options_btn.set_tooltip_text(Some("Outline options"));
        options_btn.update_property(&[gtk4::accessible::Property::Label("Outline options")]);

        let hdr_spacer = GtkBox::new(Orientation::Horizontal, 0);
        hdr_spacer.set_hexpand(true);
        outline_hdr.append(&hdr_spacer);
        seg_box.set_valign(gtk4::Align::Center);
        outline_hdr.append(&seg_box);
        outline_hdr.append(&options_btn);

        let stack = Stack::new();
        stack.set_vexpand(true);
        stack.set_transition_type(gtk4::StackTransitionType::Crossfade);

        // ── Outline page ─────────────────────────────────────────────────────

        let outline_scroll = ScrolledWindow::new();
        outline_scroll.set_vexpand(true);
        outline_scroll.set_hexpand(true);
        outline_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);

        let list_box = ListBox::new();
        list_box.set_selection_mode(SelectionMode::Single);
        // The suite's list: rows group into one rounded card with hairlines
        // between them, and selection is a wash rather than an accent fill.
        list_box.add_css_class("fond-list");
        list_box.set_margin_start(12);
        list_box.set_margin_end(12);
        list_box.set_margin_bottom(8);
        outline_scroll.set_child(Some(&list_box));

        stack.add_named(&outline_scroll, Some("outline"));

        // ── Symbol insert page ───────────────────────────────────────────────

        let sym_notebook = Notebook::new();
        sym_notebook.set_scrollable(true);
        sym_notebook.set_vexpand(true);

        let on_symbol_insert: InsertCb = Rc::new(RefCell::new(None));

        for (tab_name, chars) in symbol_tabs() {
            let scroll = ScrolledWindow::new();
            scroll.set_vexpand(true);
            scroll.set_hexpand(true);

            let flow = FlowBox::new();
            flow.set_homogeneous(true);
            flow.set_row_spacing(0);
            flow.set_column_spacing(0);
            flow.set_selection_mode(SelectionMode::None);
            flow.set_margin_start(4);
            flow.set_margin_end(4);
            flow.set_margin_top(4);
            flow.set_margin_bottom(4);
            flow.set_max_children_per_line(8);
            flow.set_min_children_per_line(2);

            for (ch, name) in chars {
                let cb = on_symbol_insert.clone();
                let ch_s = ch.to_string();
                let btn = gtk4::Button::with_label(ch);
                btn.add_css_class("flat");
                let cp = ch.chars().next().map(|c| c as u32).unwrap_or(0);
                btn.set_tooltip_text(Some(&format!("{name} ({ch}) · U+{cp:04X}")));
                btn.connect_clicked(move |_| {
                    if let Some(f) = cb.borrow().as_ref() {
                        f(ch_s.clone());
                    }
                });
                flow.append(&btn);
            }

            scroll.set_child(Some(&flow));
            let tab_lbl = gtk4::Label::new(Some(tab_name));
            tab_lbl.add_css_class("caption");
            sym_notebook.append_page(&scroll, Some(&tab_lbl));
        }

        stack.add_named(&sym_notebook, Some("symbols"));
        stack.set_visible_child_name("outline");

        // Wire segmented control → stack. Count, project-mode and depth only
        // mean something for the outline, so the header sheds them elsewhere
        // and its title says which page is showing.
        let outline_only: Vec<gtk4::Widget> =
            vec![outline_count.clone().upcast(), options_btn.clone().upcast()];
        let title_lbl = outline_hdr
            .first_child()
            .and_then(|dot| dot.next_sibling())
            .and_downcast::<Label>();
        let show_page = {
            let stack_c = stack.clone();
            move |name: &str, title: &str, outline: bool| {
                stack_c.set_visible_child_name(name);
                if let Some(l) = &title_lbl {
                    l.set_text(title);
                }
                for w in &outline_only {
                    w.set_visible(outline);
                }
            }
        };
        {
            let show = show_page.clone();
            files_btn.connect_toggled(move |btn| {
                if btn.is_active() {
                    show("files", "Files", false);
                }
            });
        }
        {
            let show = show_page.clone();
            outline_btn.connect_toggled(move |btn| {
                if btn.is_active() {
                    show("outline", "Outline", true);
                }
            });
        }
        symbols_btn.connect_toggled(move |btn| {
            if btn.is_active() {
                show_page("symbols", "Symbols", false);
            }
        });

        widget.append(&stack);

        let on_jump: JumpCb = Rc::new(RefCell::new(None));
        let row_positions: Rc<RefCell<Vec<(PathBuf, u32)>>> = Rc::new(RefCell::new(Vec::new()));
        let syncing: Rc<Cell<bool>> = Rc::new(Cell::new(false));

        // Jump on both activation and selection. Activation alone is what a
        // list is supposed to need, but it is one signal deep in a stack of
        // gestures — if anything upstream claims the click, the heading does
        // nothing when clicked, which is the whole point of an outline.
        // Selection covers the click; activation covers Enter and a click on
        // the row that is already selected. Jumping twice to the same line is
        // harmless; not jumping at all is not.
        let fire = {
            let on_jump_c = on_jump.clone();
            let row_positions_c = row_positions.clone();
            move |idx: usize| {
                let target = row_positions_c.borrow().get(idx).cloned();
                if let Some((path, ln)) = target {
                    if let Some(f) = on_jump_c.borrow().as_ref() {
                        f(path, ln);
                    }
                }
            }
        };

        {
            let fire = fire.clone();
            list_box.connect_row_activated(move |_, row| fire(row.index() as usize));
        }
        {
            let syncing_c = syncing.clone();
            list_box.connect_row_selected(move |_, row| {
                // Following the cursor selects rows too; that must not drag the
                // editor to wherever the user happens to be typing.
                if syncing_c.get() {
                    return;
                }
                if let Some(row) = row {
                    fire(row.index() as usize);
                }
            });
        }

        let on_project_mode: ProjectModeCb = Rc::new(RefCell::new(None));

        let panel = Self {
            outline_count: outline_count.clone(),
            project_root: Rc::new(RefCell::new(None)),
            widget,
            list_box,
            on_jump,
            on_symbol_insert,
            on_project_mode,
            stack,
            row_positions,
            max_depth,
            cached_files: Rc::new(RefCell::new(Vec::new())),
            syncing,
        };

        {
            let p = panel.clone();
            project_btn.connect_toggled(move |b| {
                if let Some(f) = p.on_project_mode.borrow().as_ref() {
                    f(b.is_active());
                }
            });
        }

        // Wire depth toggle buttons
        for (btn, depth) in depth_buttons {
            let p = panel.clone();
            btn.connect_toggled(move |b| {
                if b.is_active() {
                    p.max_depth.set(depth);
                    let files = p.cached_files.borrow().clone();
                    p.repopulate(&files);
                }
            });
        }
        {
            let p = panel.clone();
            all_btn.connect_toggled(move |b| {
                if b.is_active() {
                    p.max_depth.set(u32::MAX);
                    let files = p.cached_files.borrow().clone();
                    p.repopulate(&files);
                }
            });
        }

        panel
    }

    /// Whether the sidebar is showing the project's files.
    pub fn showing_files(&self) -> bool {
        self.stack.visible_child_name().as_deref() == Some("files")
    }

    /// Puts keyboard focus in whichever page the sidebar is showing.
    pub fn focus_page(&self) -> bool {
        self.stack
            .visible_child()
            .is_some_and(|page| page.child_focus(gtk4::DirectionType::TabForward))
    }

    pub fn set_project_root(&self, root: PathBuf) {
        *self.project_root.borrow_mut() = Some(root);
    }

    /// Mounts the project's file tree as the third sidebar page.
    pub fn set_files_page(&self, tree: &impl IsA<gtk4::Widget>) {
        if let Some(old) = self.stack.child_by_name("files") {
            self.stack.remove(&old);
        }
        self.stack.add_named(tree, Some("files"));
    }

    /// Update outline from a single file (single-document mode).
    pub fn update(&self, content: &str, path: &Path) {
        let files = vec![(path.to_path_buf(), content.to_string())];
        *self.cached_files.borrow_mut() = files.clone();
        self.repopulate(&files);
    }

    /// Update outline from all project files (multi-file mode).
    /// Files should be in document order (root first, then included files).
    pub fn update_project(&self, files: Vec<(PathBuf, String)>) {
        *self.cached_files.borrow_mut() = files.clone();
        self.repopulate(&files);
    }

    fn repopulate(&self, files: &[(PathBuf, String)]) {
        while let Some(child) = self.list_box.first_child() {
            self.list_box.remove(&child);
        }

        let max_depth = self.max_depth.get();
        let multi_file = files.len() > 1;
        // The root document decides whether citations count, for every file.
        let root = self.project_root.borrow().clone();
        let cites = files
            .first()
            .and_then(|(p, c)| super::editor_pane::cites_for(c, p, root.as_deref()));
        let mut positions_vec: Vec<(PathBuf, u32)> = Vec::new();
        let mut total_words: u32 = 0;

        for (path, content) in files {
            let all_lines: Vec<&str> = content.lines().collect();
            let n = all_lines.len();
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();

            // Collect headings: (line_idx, level, text)
            let headings: Vec<(usize, usize, String)> = all_lines
                .iter()
                .enumerate()
                .filter_map(|(i, line)| {
                    if !line.starts_with('=') {
                        return None;
                    }
                    let stripped = line.trim_start_matches('=');
                    let level = line.len() - stripped.len();
                    if level == 0 || !stripped.starts_with(' ') {
                        return None;
                    }
                    if level as u32 > max_depth {
                        return None;
                    }
                    let text = stripped.trim_start().to_string();
                    if text.is_empty() {
                        return None;
                    }
                    Some((i, level, text))
                })
                .collect();

            if headings.is_empty() {
                continue;
            }

            for (h_idx, (line_idx, level, text)) in headings.iter().enumerate() {
                let next_line_idx = headings.get(h_idx + 1).map(|(li, _, _)| *li).unwrap_or(n);
                // Joined into one string, not summed per line: strip_typst_markup's
                // raw-block/block-comment state is multi-line, so calling it once
                // per line would miss a comment or raw block that spans lines.
                let section_text = all_lines[line_idx + 1..next_line_idx].join("\n");
                let word_count = count_words_typst(&section_text, cites.as_deref());
                total_words += word_count;

                let ln = (line_idx + 1) as u32;
                positions_vec.push((path.clone(), ln));

                let row = ListBoxRow::new();
                row.set_activatable(true);
                row.add_css_class("fond-card");
                row.add_css_class("fond-row");

                let row_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);

                let label = gtk4::Label::new(Some(text));
                label.set_xalign(0.0);
                label.set_hexpand(true);
                label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                label.set_margin_start(10 + (*level as i32 - 1) * 14);
                label.set_margin_end(4);
                label.add_css_class("fond-row-title");
                if *level == 1 {
                    label.add_css_class("heading");
                }

                let count_lbl = gtk4::Label::new(Some(&word_count.to_string()));
                count_lbl.add_css_class("fond-row-meta");
                count_lbl.set_margin_end(10);
                count_lbl.set_valign(gtk4::Align::Center);

                row_box.append(&label);
                row_box.append(&count_lbl);

                // In multi-file mode show file name as tooltip instead of inline label.
                if multi_file {
                    row.set_tooltip_text(Some(&file_name));
                }

                row.set_child(Some(&row_box));
                self.list_box.append(&row);
            }
        }

        if positions_vec.is_empty() {
            let row = ListBoxRow::new();
            row.set_selectable(false);
            row.set_activatable(false);
            let lbl = gtk4::Label::new(Some(
                "No headings found.\nUse the H1/H2/H3 buttons in the formatting bar to add one.",
            ));
            lbl.add_css_class("dim-label");
            lbl.set_justify(gtk4::Justification::Center);
            lbl.set_margin_top(16);
            lbl.set_margin_bottom(16);
            row.set_child(Some(&lbl));
            self.list_box.append(&row);
        }

        if let Some(first) = self.list_box.row_at_index(0) {
            first.add_css_class("fond-card-first");
        }
        if !positions_vec.is_empty() {
            if let Some(last) = self.list_box.row_at_index(positions_vec.len() as i32 - 1) {
                last.add_css_class("fond-card-last");
            }
        }

        let shown = positions_vec.len();
        *self.row_positions.borrow_mut() = positions_vec;
        let heading_part = if shown == 1 {
            "1 heading".to_string()
        } else {
            format!("{shown} headings")
        };
        self.outline_count.set_text(&if multi_file {
            format!("\u{b7} {heading_part} \u{b7} {total_words} words")
        } else {
            format!("\u{b7} {heading_part}")
        });
    }

    /// Select the outline row nearest to (and not past) `line` in `path`.
    pub fn select_for_line(&self, path: &PathBuf, line: u32) {
        let positions = self.row_positions.borrow();
        let idx = positions.iter().rposition(|(p, l)| p == path && *l <= line);
        self.syncing.set(true);
        match idx {
            Some(i) => {
                self.list_box
                    .select_row(self.list_box.row_at_index(i as i32).as_ref());
            }
            None => {
                self.list_box.unselect_all();
            }
        }
        self.syncing.set(false);
    }

    pub fn set_on_jump(&self, f: impl Fn(PathBuf, u32) + 'static) {
        *self.on_jump.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_project_mode(&self, f: impl Fn(bool) + 'static) {
        *self.on_project_mode.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_symbol_insert(&self, f: impl Fn(String) + 'static) {
        *self.on_symbol_insert.borrow_mut() = Some(Box::new(f));
    }

    pub fn widget(&self) -> &GtkBox {
        &self.widget
    }
}

// ── Symbol character sets ─────────────────────────────────────────────────────

fn symbol_tabs() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    vec![
        (
            "Latin",
            vec![
                ("à", "a + grave"),
                ("á", "a + acute"),
                ("â", "a + circumflex"),
                ("ä", "a + diaeresis"),
                ("ã", "a + tilde"),
                ("ā", "a + macron"),
                ("ă", "a + breve"),
                ("è", "e + grave"),
                ("é", "e + acute"),
                ("ê", "e + circumflex"),
                ("ë", "e + diaeresis"),
                ("ẽ", "e + tilde"),
                ("ē", "e + macron"),
                ("ĕ", "e + breve"),
                ("ì", "i + grave"),
                ("í", "i + acute"),
                ("î", "i + circumflex"),
                ("ï", "i + diaeresis"),
                ("ĩ", "i + tilde"),
                ("ī", "i + macron"),
                ("ĭ", "i + breve"),
                ("ò", "o + grave"),
                ("ó", "o + acute"),
                ("ô", "o + circumflex"),
                ("ö", "o + diaeresis"),
                ("õ", "o + tilde"),
                ("ō", "o + macron"),
                ("ŏ", "o + breve"),
                ("ù", "u + grave"),
                ("ú", "u + acute"),
                ("û", "u + circumflex"),
                ("ü", "u + diaeresis"),
                ("ũ", "u + tilde"),
                ("ū", "u + macron"),
                ("ŭ", "u + breve"),
                ("À", "A + grave"),
                ("Á", "A + acute"),
                ("Â", "A + circumflex"),
                ("Ä", "A + diaeresis"),
                ("Ã", "A + tilde"),
                ("Ā", "A + macron"),
                ("Ă", "A + breve"),
                ("È", "E + grave"),
                ("É", "E + acute"),
                ("Ê", "E + circumflex"),
                ("Ë", "E + diaeresis"),
                ("Ẽ", "E + tilde"),
                ("Ē", "E + macron"),
                ("Ĕ", "E + breve"),
                ("Ì", "I + grave"),
                ("Í", "I + acute"),
                ("Î", "I + circumflex"),
                ("Ï", "I + diaeresis"),
                ("Ĩ", "I + tilde"),
                ("Ī", "I + macron"),
                ("Ĭ", "I + breve"),
                ("Ò", "O + grave"),
                ("Ó", "O + acute"),
                ("Ô", "O + circumflex"),
                ("Ö", "O + diaeresis"),
                ("Õ", "O + tilde"),
                ("Ō", "O + macron"),
                ("Ŏ", "O + breve"),
                ("Ù", "U + grave"),
                ("Ú", "U + acute"),
                ("Û", "U + circumflex"),
                ("Ü", "U + diaeresis"),
                ("Ũ", "U + tilde"),
                ("Ū", "U + macron"),
                ("Ŭ", "U + breve"),
                ("ỳ", "y + grave"),
                ("ý", "y + acute"),
                ("ŷ", "y + circumflex"),
                ("ÿ", "y + diaeresis"),
                ("ỹ", "y + tilde"),
                ("ȳ", "y + macron"),
                ("Ỳ", "Y + grave"),
                ("Ý", "Y + acute"),
                ("Ŷ", "Y + circumflex"),
                ("Ÿ", "Y + diaeresis"),
                ("Ỹ", "Y + tilde"),
                ("Ȳ", "Y + macron"),
                ("ç", "c + cedilla"),
                ("ć", "c + acute"),
                ("č", "c + caron"),
                ("Ç", "C + cedilla"),
                ("Ć", "C + acute"),
                ("Č", "C + caron"),
                ("ñ", "n + tilde"),
                ("ń", "n + acute"),
                ("ň", "n + caron"),
                ("Ñ", "N + tilde"),
                ("Ń", "N + acute"),
                ("Ň", "N + caron"),
                ("ś", "s + acute"),
                ("š", "s + caron"),
                ("ş", "s + cedilla"),
                ("Ś", "S + acute"),
                ("Š", "S + caron"),
                ("Ş", "S + cedilla"),
                ("ź", "z + acute"),
                ("ž", "z + caron"),
                ("ż", "z + dot above"),
                ("Ź", "Z + acute"),
                ("Ž", "Z + caron"),
                ("Ż", "Z + dot above"),
                ("ř", "r + caron"),
                ("ď", "d + caron"),
                ("ť", "t + caron"),
                ("ĺ", "l + acute"),
                ("å", "a + ring"),
                ("Å", "A + ring"),
                ("ů", "u + ring"),
                ("ő", "o + double acute"),
                ("ű", "u + double acute"),
                ("ą", "a + ogonek"),
                ("ę", "e + ogonek"),
                ("ǫ", "o + ogonek"),
                ("ạ", "a + dot below"),
                ("ḥ", "h + dot below"),
                ("ṣ", "s + dot below"),
                ("ṭ", "t + dot below"),
                ("ḍ", "d + dot below"),
                ("ẓ", "z + dot below"),
                ("ṛ", "r + dot below"),
                ("ṃ", "m + dot below"),
                ("ṇ", "n + dot below"),
                ("ḳ", "k + dot below"),
                ("ė", "e + dot above"),
                ("ṁ", "m + dot above"),
                ("ṅ", "n + dot above"),
                ("æ", "ae"),
                ("Æ", "AE"),
                ("œ", "oe"),
                ("Œ", "OE"),
                ("ø", "o stroke"),
                ("Ø", "O stroke"),
                ("ł", "l stroke"),
                ("Ł", "L stroke"),
                ("đ", "d stroke"),
                ("Đ", "D stroke"),
                ("ħ", "h stroke"),
                ("ß", "sharp s"),
                ("ð", "eth"),
                ("Ð", "Eth"),
                ("þ", "thorn"),
                ("Þ", "Thorn"),
                ("ı", "dotless i"),
                ("ſ", "long s"),
                ("ə", "schwa"),
                ("ʾ", "alef (transliteration)"),
                ("ʿ", "ayin (transliteration)"),
                ("ʼ", "modifier apostrophe"),
                ("¡", "inverted !"),
                ("¿", "inverted ?"),
                ("«", "left guillemet"),
                ("»", "right guillemet"),
                ("‹", "single left guillemet"),
                ("›", "single right guillemet"),
                ("„", "low double quote"),
                ("†", "dagger"),
                ("‡", "double dagger"),
                ("§", "section"),
                ("¶", "pilcrow"),
                ("©", "copyright"),
                ("®", "registered"),
                ("™", "trademark"),
                ("°", "degree"),
                ("№", "numero"),
                ("‰", "per mille"),
                ("€", "euro"),
                ("£", "pound"),
                ("¥", "yen"),
                ("¢", "cent"),
                ("ª", "feminine ordinal"),
                ("º", "masculine ordinal"),
                ("µ", "micro"),
                ("¼", "one quarter"),
                ("½", "one half"),
                ("¾", "three quarters"),
                ("…", "ellipsis"),
                ("–", "en dash"),
                ("—", "em dash"),
            ],
        ),
        (
            "Cyr",
            vec![
                ("А", "A"),
                ("Б", "B"),
                ("В", "V"),
                ("Г", "G"),
                ("Д", "D"),
                ("Е", "Ye"),
                ("Ж", "Zh"),
                ("З", "Z"),
                ("И", "I"),
                ("К", "K"),
                ("Л", "L"),
                ("М", "M"),
                ("Н", "N"),
                ("О", "O"),
                ("П", "P"),
                ("Р", "R"),
                ("С", "S"),
                ("Т", "T"),
                ("У", "U"),
                ("Ф", "F"),
                ("Х", "Kh"),
                ("Ц", "Ts"),
                ("Ч", "Ch"),
                ("Ш", "Sh"),
                ("Щ", "Shch"),
                ("Ъ", "Hard sign"),
                ("Ы", "Yeru"),
                ("Ь", "Soft sign"),
                ("Э", "E"),
                ("Ю", "Yu"),
                ("Я", "Ya"),
                ("а", "a"),
                ("б", "b"),
                ("в", "v"),
                ("г", "g"),
                ("д", "d"),
                ("е", "ye"),
                ("ж", "zh"),
                ("з", "z"),
                ("и", "i"),
                ("к", "k"),
                ("л", "l"),
                ("м", "m"),
                ("н", "n"),
                ("о", "o"),
                ("п", "p"),
                ("р", "r"),
                ("с", "s"),
                ("т", "t"),
                ("у", "u"),
                ("ф", "f"),
                ("х", "kh"),
                ("ц", "ts"),
                ("ч", "ch"),
                ("ш", "sh"),
                ("щ", "shch"),
                ("ъ", "hard sign"),
                ("ы", "yeru"),
                ("ь", "soft sign"),
                ("э", "e"),
                ("ю", "yu"),
                ("я", "ya"),
                ("Ё", "Yo"),
                ("ё", "yo"),
                ("Є", "Ukrainian Ye"),
                ("є", "ukrainian ye"),
                ("І", "Ukrainian I"),
                ("і", "ukrainian i"),
                ("Ї", "Yi"),
                ("ї", "yi"),
                ("Ѕ", "Dze"),
                ("ѕ", "dze"),
                ("Ѡ", "Omega"),
                ("ѡ", "omega"),
                ("Ѣ", "Yat"),
                ("ѣ", "yat"),
                ("Ѧ", "Little Yus"),
                ("ѧ", "little yus"),
                ("Ѩ", "Iotified Little Yus"),
                ("ѩ", "iotified little yus"),
                ("Ѫ", "Big Yus"),
                ("ѫ", "big yus"),
                ("Ѭ", "Iotified Big Yus"),
                ("ѭ", "iotified big yus"),
                ("Ѯ", "Ksi"),
                ("ѯ", "ksi"),
                ("Ѱ", "Psi"),
                ("ѱ", "psi"),
                ("Ѳ", "Fita"),
                ("ѳ", "fita"),
                ("Ѵ", "Izhitsa"),
                ("ѵ", "izhitsa"),
            ],
        ),
        (
            "Greek",
            vec![
                ("Α", "Alpha"),
                ("Β", "Beta"),
                ("Γ", "Gamma"),
                ("Δ", "Delta"),
                ("Ε", "Epsilon"),
                ("Ζ", "Zeta"),
                ("Η", "Eta"),
                ("Θ", "Theta"),
                ("Ι", "Iota"),
                ("Κ", "Kappa"),
                ("Λ", "Lambda"),
                ("Μ", "Mu"),
                ("Ν", "Nu"),
                ("Ξ", "Xi"),
                ("Ο", "Omicron"),
                ("Π", "Pi"),
                ("Ρ", "Rho"),
                ("Σ", "Sigma"),
                ("Τ", "Tau"),
                ("Υ", "Upsilon"),
                ("Φ", "Phi"),
                ("Χ", "Chi"),
                ("Ψ", "Psi"),
                ("Ω", "Omega"),
                ("α", "alpha"),
                ("β", "beta"),
                ("γ", "gamma"),
                ("δ", "delta"),
                ("ε", "epsilon"),
                ("ζ", "zeta"),
                ("η", "eta"),
                ("θ", "theta"),
                ("ι", "iota"),
                ("κ", "kappa"),
                ("λ", "lambda"),
                ("μ", "mu"),
                ("ν", "nu"),
                ("ξ", "xi"),
                ("ο", "omicron"),
                ("π", "pi"),
                ("ρ", "rho"),
                ("σ", "sigma"),
                ("ς", "final sigma"),
                ("τ", "tau"),
                ("υ", "upsilon"),
                ("φ", "phi"),
                ("χ", "chi"),
                ("ψ", "psi"),
                ("ω", "omega"),
                ("ά", "alpha + tonos"),
                ("έ", "epsilon + tonos"),
                ("ή", "eta + tonos"),
                ("ί", "iota + tonos"),
                ("ό", "omicron + tonos"),
                ("ύ", "upsilon + tonos"),
                ("ώ", "omega + tonos"),
                ("ΐ", "iota + dialytika + tonos"),
                ("ΰ", "upsilon + dialytika + tonos"),
                ("ἀ", "alpha + smooth"),
                ("ἁ", "alpha + rough"),
                ("ἂ", "alpha + smooth + grave"),
                ("ἃ", "alpha + rough + grave"),
                ("ἄ", "alpha + smooth + acute"),
                ("ἅ", "alpha + rough + acute"),
                ("ἆ", "alpha + smooth + circumflex"),
                ("ἇ", "alpha + rough + circumflex"),
                ("ἐ", "epsilon + smooth"),
                ("ἑ", "epsilon + rough"),
                ("ἒ", "epsilon + smooth + grave"),
                ("ἓ", "epsilon + rough + grave"),
                ("ἔ", "epsilon + smooth + acute"),
                ("ἕ", "epsilon + rough + acute"),
                ("ἠ", "eta + smooth"),
                ("ἡ", "eta + rough"),
                ("ἢ", "eta + smooth + grave"),
                ("ἣ", "eta + rough + grave"),
                ("ἤ", "eta + smooth + acute"),
                ("ἥ", "eta + rough + acute"),
                ("ἦ", "eta + smooth + circumflex"),
                ("ἧ", "eta + rough + circumflex"),
                ("ἰ", "iota + smooth"),
                ("ἱ", "iota + rough"),
                ("ἲ", "iota + smooth + grave"),
                ("ἳ", "iota + rough + grave"),
                ("ἴ", "iota + smooth + acute"),
                ("ἵ", "iota + rough + acute"),
                ("ἶ", "iota + smooth + circumflex"),
                ("ἷ", "iota + rough + circumflex"),
                ("ὀ", "omicron + smooth"),
                ("ὁ", "omicron + rough"),
                ("ὂ", "omicron + smooth + grave"),
                ("ὃ", "omicron + rough + grave"),
                ("ὄ", "omicron + smooth + acute"),
                ("ὅ", "omicron + rough + acute"),
                ("ὐ", "upsilon + smooth"),
                ("ὑ", "upsilon + rough"),
                ("ὒ", "upsilon + smooth + grave"),
                ("ὓ", "upsilon + rough + grave"),
                ("ὔ", "upsilon + smooth + acute"),
                ("ὕ", "upsilon + rough + acute"),
                ("ὖ", "upsilon + smooth + circumflex"),
                ("ὗ", "upsilon + rough + circumflex"),
                ("ὠ", "omega + smooth"),
                ("ὡ", "omega + rough"),
                ("ὢ", "omega + smooth + grave"),
                ("ὣ", "omega + rough + grave"),
                ("ὤ", "omega + smooth + acute"),
                ("ὥ", "omega + rough + acute"),
                ("ὦ", "omega + smooth + circumflex"),
                ("ὧ", "omega + rough + circumflex"),
                ("ᾳ", "alpha + iota subscript"),
                ("ῃ", "eta + iota subscript"),
                ("ῳ", "omega + iota subscript"),
                ("·", "middle dot"),
                ("῾", "rough breathing mark"),
                ("᾿", "smooth breathing mark"),
                ("͂", "combining circumflex"),
                ("̈", "combining diaeresis"),
            ],
        ),
        (
            "Heb",
            vec![
                ("א", "Alef"),
                ("ב", "Bet"),
                ("ג", "Gimel"),
                ("ד", "Dalet"),
                ("ה", "He"),
                ("ו", "Vav"),
                ("ז", "Zayin"),
                ("ח", "Het"),
                ("ט", "Tet"),
                ("י", "Yod"),
                ("כ", "Kaf"),
                ("ל", "Lamed"),
                ("מ", "Mem"),
                ("נ", "Nun"),
                ("ס", "Samekh"),
                ("ע", "Ayin"),
                ("פ", "Pe"),
                ("צ", "Tsadi"),
                ("ק", "Qof"),
                ("ר", "Resh"),
                ("ש", "Shin"),
                ("ת", "Tav"),
                ("ך", "Final Kaf"),
                ("ם", "Final Mem"),
                ("ן", "Final Nun"),
                ("ף", "Final Pe"),
                ("ץ", "Final Tsadi"),
                ("שׁ", "Shin dot"),
                ("שׂ", "Sin dot"),
                ("בּ", "Bet + dagesh"),
                ("גּ", "Gimel + dagesh"),
                ("דּ", "Dalet + dagesh"),
                ("הּ", "He + dagesh"),
                ("וּ", "Vav + dagesh"),
                ("זּ", "Zayin + dagesh"),
                ("טּ", "Tet + dagesh"),
                ("יּ", "Yod + dagesh"),
                ("כּ", "Kaf + dagesh"),
                ("לּ", "Lamed + dagesh"),
                ("מּ", "Mem + dagesh"),
                ("נּ", "Nun + dagesh"),
                ("סּ", "Samekh + dagesh"),
                ("פּ", "Pe + dagesh"),
                ("צּ", "Tsadi + dagesh"),
                ("קּ", "Qof + dagesh"),
                ("רּ", "Resh + dagesh"),
                ("תּ", "Tav + dagesh"),
                ("ָ", "Qamats"),
                ("ַ", "Patah"),
                ("ֵ", "Tsere"),
                ("ֶ", "Segol"),
                ("ִ", "Hiriq"),
                ("ֻ", "Qubuts"),
                ("\u{05B9}", "Holam"),
                ("\u{05BA}", "Holam haser for Vav"),
                ("\u{05C7}", "Qamats qatan"),
                ("ּ", "Dagesh"),
                ("ְ", "Sheva"),
                ("ֱ", "Hataf Segol"),
                ("ֲ", "Hataf Patah"),
                ("ֳ", "Hataf Qamats"),
                ("ׁ", "Shin dot"),
                ("ׂ", "Sin dot"),
                ("\u{05BD}", "Meteg"),
                ("\u{05BF}", "Rafe"),
                ("\u{05BE}", "Maqaf"),
                ("׃", "Sof Pasuq"),
                ("׀", "Paseq"),
                ("\u{0591}", "Etnahta"),
                ("\u{05A5}", "Merkha"),
                ("\u{0596}", "Tipeha"),
                ("\u{05A3}", "Munah"),
            ],
        ),
        (
            "Sans",
            vec![
                ("अ", "a"),
                ("आ", "ā"),
                ("इ", "i"),
                ("ई", "ī"),
                ("उ", "u"),
                ("ऊ", "ū"),
                ("ऋ", "ṛ"),
                ("ए", "e"),
                ("ऐ", "ai"),
                ("ओ", "o"),
                ("औ", "au"),
                ("अं", "aṃ (anusvara)"),
                ("अः", "aḥ (visarga)"),
                ("क", "ka"),
                ("ख", "kha"),
                ("ग", "ga"),
                ("घ", "gha"),
                ("ङ", "ṅa"),
                ("च", "ca"),
                ("छ", "cha"),
                ("ज", "ja"),
                ("झ", "jha"),
                ("ञ", "ña"),
                ("ट", "ṭa"),
                ("ठ", "ṭha"),
                ("ड", "ḍa"),
                ("ढ", "ḍha"),
                ("ण", "ṇa"),
                ("त", "ta"),
                ("थ", "tha"),
                ("द", "da"),
                ("ध", "dha"),
                ("न", "na"),
                ("प", "pa"),
                ("फ", "pha"),
                ("ब", "ba"),
                ("भ", "bha"),
                ("म", "ma"),
                ("य", "ya"),
                ("र", "ra"),
                ("ल", "la"),
                ("व", "va"),
                ("श", "śa"),
                ("ष", "ṣa"),
                ("स", "sa"),
                ("ह", "ha"),
                ("ा", "ā matra"),
                ("ि", "i matra"),
                ("ी", "ī matra"),
                ("ु", "u matra"),
                ("ू", "ū matra"),
                ("ृ", "ṛ matra"),
                ("े", "e matra"),
                ("ै", "ai matra"),
                ("ो", "o matra"),
                ("ौ", "au matra"),
                ("ं", "anusvara"),
                ("ः", "visarga"),
                ("्", "virāma"),
                ("ँ", "chandrabindu"),
                ("०", "0"),
                ("१", "1"),
                ("२", "2"),
                ("३", "3"),
                ("४", "4"),
                ("५", "5"),
                ("६", "6"),
                ("७", "7"),
                ("८", "8"),
                ("९", "9"),
                ("।", "danda"),
                ("॥", "double danda"),
                ("ॐ", "Om"),
            ],
        ),
        (
            "Math",
            vec![
                // Basic operators
                ("±", "plus-minus"),
                ("∓", "minus-plus"),
                ("×", "times"),
                ("÷", "divide"),
                ("·", "dot / multiplication"),
                ("∘", "function composition"),
                ("√", "square root"),
                ("∛", "cube root"),
                ("∞", "infinity"),
                // Relations
                ("≈", "approximately equal to"),
                ("≠", "not equal to"),
                ("≡", "equivalent to / defined as"),
                ("≤", "less than or equal to"),
                ("≥", "greater than or equal to"),
                ("≪", "much less than"),
                ("≫", "much greater than"),
                ("∝", "proportional to"),
                // Calculus
                ("∑", "summation"),
                ("∏", "product"),
                ("∫", "integral"),
                ("∬", "double integral"),
                ("∮", "contour integral"),
                ("∂", "partial derivative"),
                ("∇", "nabla / gradient"),
                ("Δ", "delta / change in"),
                ("lim", "limit"),
                // Set theory
                ("∈", "element of"),
                ("∉", "not an element of"),
                ("⊂", "subset of"),
                ("⊆", "subset of or equal to"),
                ("⊃", "superset of"),
                ("∪", "union"),
                ("∩", "intersection"),
                ("∅", "empty set"),
                ("∖", "set minus"),
                // Logic
                ("∀", "for all"),
                ("∃", "there exists"),
                ("∄", "there does not exist"),
                ("¬", "not"),
                ("∧", "and"),
                ("∨", "or"),
                ("⇒", "implies"),
                ("⇔", "if and only if"),
                ("∴", "therefore"),
                ("∵", "because"),
                // Arrows
                ("→", "right arrow"),
                ("←", "left arrow"),
                ("↔", "left-right arrow"),
                ("↦", "maps to"),
                ("⇌", "equilibrium / reversible reaction"),
                // Number sets (blackboard bold)
                ("ℝ", "real numbers"),
                ("ℕ", "natural numbers"),
                ("ℤ", "integers"),
                ("ℚ", "rational numbers"),
                ("ℂ", "complex numbers"),
                // Misc
                ("⊥", "perpendicular / independent"),
                ("∥", "parallel to"),
                ("∠", "angle"),
                ("⊕", "direct sum / XOR"),
                ("⊗", "tensor product"),
                ("ℓ", "script l"),
                ("ħ", "h-bar"),
                ("†", "dagger / conjugate transpose"),
            ],
        ),
    ]
}

fn count_words_typst(text: &str, cites: Option<&crate::word_cites::CitationWords>) -> u32 {
    super::editor_pane::count_section_words(text, cites)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_words_typst_ignores_comments_and_code() {
        // The exact shape of a fresh Academic-template document's
        // Introduction section: 3 real prose words, followed by structural
        // Typst (a pagebreak, a comment header, and two comment lines that
        // themselves contain many space-separated words) with no next
        // heading to stop the old per-line scan — this used to read 24, not 3.
        let section = concat!(
            "Start writing here...\n",
            "\n",
            "#pagebreak()\n",
            "\n",
            "// ── Bibliography ────────────────────────────────────────────────────\n",
            "// Set your .bib file path in Settings > Extras, then regenerate.\n",
            "// #bibliography(\"refs.bib\", style: \"apa\")\n",
        );
        assert_eq!(count_words_typst(section, None), 3);
    }

    #[test]
    fn count_words_typst_counts_plain_prose_normally() {
        assert_eq!(count_words_typst("one two three four", None), 4);
    }

    #[test]
    fn count_words_typst_expands_lorem_to_n_words() {
        assert_eq!(count_words_typst("intro #lorem(10) more", None), 12);
    }

    #[test]
    fn count_words_typst_ignores_a_multiline_block_comment() {
        let text = "before /* this whole\nblock spans two lines */ after";
        assert_eq!(count_words_typst(text, None), 2);
    }
}
