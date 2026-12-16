use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, TryRecvError};
use std::sync::Arc;
use std::time::Duration;

use crate::preview_text::Pos;
use gtk4::gdk::prelude::GdkCairoContextExt;
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, DrawingArea, EventControllerKey, GestureClick, Label,
    Orientation, Overlay, ScrolledWindow, Spinner, Stack,
};
use std::time::Instant;

// ── Result sent from compile thread ──────────────────────────────────────────

/// `(error, warnings)` — the error is `None` on success, and warnings are the
/// empty string when the compile was clean. Both use the `error: …`/`warning: …`
/// text format `parse_typst_errors` reads.
type CompileDoneFn = dyn Fn(Option<String>, String);

enum CompileResult {
    /// Every page's size in pixels, the pages around the reader drawn already,
    /// warnings (empty when clean), elapsed.
    Success(
        Vec<(u32, u32)>,
        Vec<(usize, crate::compiler::RenderedPage)>,
        String,
        std::time::Duration,
        Box<crate::compiler::SyncMap>,
        crate::page_parts::PageParts,
    ),
    Error(String, std::time::Duration),
}

/// One page of the preview: its size in drawn pixels, known for every page as
/// soon as the document is laid out, and its picture, which only the pages on
/// screen and just beside them have. A long document used to be drawn whole
/// after every pause in typing and held whole in memory; now the pages are
/// drawn as they scroll into view and let go of once well out of it.
#[derive(Clone)]
struct PageImage {
    w: i32,
    h: i32,
    pix: Option<Pixbuf>,
}

impl PageImage {
    fn width(&self) -> i32 {
        self.w
    }
    fn height(&self) -> i32 {
        self.h
    }
}

/// How many pages either side of the ones on screen are drawn ahead, so an
/// ordinary scroll finds them ready.
const DRAW_AHEAD: usize = 2;
/// How many pages either side of the ones on screen keep their pictures.
/// Further away they are let go of and drawn again if the reader comes back.
const KEEP_AROUND: usize = 6;

fn picture_of(p: crate::compiler::RenderedPage) -> Pixbuf {
    let rowstride = (p.width * 4) as i32;
    Pixbuf::from_bytes(
        &glib::Bytes::from_owned(p.rgba),
        gtk4::gdk_pixbuf::Colorspace::Rgb,
        true,
        8,
        p.width as i32,
        p.height as i32,
        rowstride,
    )
}

/// The pages that overlap `top..bottom` (pixels down the document), given each
/// page's drawn height and the gap below it, widened by `around` either side.
fn pages_between(heights: &[f64], gap: f64, top: f64, bottom: f64, around: usize) -> Range<usize> {
    if heights.is_empty() {
        return 0..0;
    }
    let mut first = None;
    let mut last = 0;
    let mut y = 0.0;
    for (i, h) in heights.iter().enumerate() {
        let end = y + h + gap;
        if end > top && first.is_none() {
            first = Some(i);
        }
        if y < bottom {
            last = i;
        }
        y = end;
    }
    let first = first.unwrap_or(heights.len() - 1).min(last);
    first.saturating_sub(around)..(last + 1 + around).min(heights.len())
}

// ── Widget ────────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct PreviewPane {
    root_widget: GtkBox,
    stack: Stack,
    img_scroll: ScrolledWindow,
    drawing_area: DrawingArea,
    spinner: Spinner,
    cancel_btn: Button,
    error_label: Label,
    output_dir: Rc<PathBuf>,
    extra_args: Rc<Vec<String>>,
    root_file: Rc<RefCell<Option<PathBuf>>>,
    zoom: Rc<RefCell<f64>>,
    auto_fit: Rc<RefCell<bool>>,
    on_compile_done: Rc<RefCell<Option<Box<CompileDoneFn>>>>,
    on_compile_cancelled: Rc<RefCell<Option<Box<dyn Fn()>>>>,
    on_compile_time: Rc<RefCell<Option<Box<dyn Fn(u64, Option<usize>)>>>>,
    on_compile_start: Rc<RefCell<Option<Box<dyn Fn()>>>>,
    spin_lbl: Label,
    compile_start_instant: Rc<RefCell<Option<Instant>>>,
    on_zoom_changed: Rc<RefCell<Option<Box<dyn Fn(f64)>>>>,
    on_page_changed: Rc<RefCell<Option<Box<dyn Fn(&crate::page_parts::Indicator)>>>>,
    /// The last successful compile's split into title, body, references…
    page_parts: Rc<Cell<Option<crate::page_parts::PageParts>>>,
    /// The page limit from Settings, for documents without their own.
    default_page_limit: Rc<Cell<u32>>,
    on_click_jump: Rc<RefCell<Option<Box<dyn Fn(usize, f64)>>>>,
    on_word_click_jump: Rc<RefCell<Option<Box<dyn Fn(usize, f64, f64)>>>>,
    on_source_jump: Rc<RefCell<Option<Box<dyn Fn(PathBuf, usize)>>>>,
    /// The last successful compile's document, for exact click ↔ source
    /// mapping, and the pixels-per-pt its pages were rendered at.
    sync: Rc<RefCell<Option<(crate::compiler::SyncMap, f64)>>>,
    /// A spot briefly highlighted after `show_source`: page and y in pt.
    flash: Rc<RefCell<Option<(usize, f64)>>>,
    flash_timer: Rc<RefCell<Option<glib::SourceId>>>,
    /// The text selected on the pages: both ends, in `preview_text` terms.
    selection: Rc<RefCell<Option<(Pos, Pos)>>>,
    page_pixbufs: Rc<RefCell<Vec<PageImage>>>,
    /// Counts each new set of pages, so pictures drawn for an older set are
    /// thrown away rather than put on the wrong page.
    pages_gen: Rc<Cell<u64>>,
    /// Pages are being drawn on a worker; see `draw_missing_pages`.
    drawing_pages: Rc<Cell<bool>>,
    /// Tells the worker drawing pages for an older set to stop.
    stop_drawing: Rc<RefCell<Arc<AtomicBool>>>,
    /// Set by Cancel: the compile's worker draws nothing more once it sees it.
    cancel_compile: Rc<RefCell<Arc<AtomicBool>>>,
    /// Called after a frame that showed a page with no picture yet.
    want_pages: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    // Backs the watch-mode methods below (start_watch/stop_watch/is_watching) — see their
    // comment for why this is kept despite no caller.
    #[allow(dead_code)]
    watch_active: Rc<RefCell<bool>>,
    compile_gen: Rc<RefCell<u64>>,
    /// A Typst compile is running. Typst offers no way to abort one, so rather
    /// than letting each edit spawn another thread that races the last — several
    /// full compiles competing with the UI for cores — a request arriving mid
    /// compile just sets `compile_pending` and is run when the current one lands.
    compile_in_flight: Rc<Cell<bool>>,
    compile_pending: Rc<Cell<bool>>,
    buffer_snapshot: Rc<RefCell<HashMap<PathBuf, String>>>,
    /// The texts the most recent compile actually ran on, which can differ
    /// from `buffer_snapshot` if the user typed while it was running.
    compiled_texts: Rc<RefCell<HashMap<PathBuf, String>>>,
    /// CV mode's Skrizhal `cv-elements.yaml` path, if any — re-read fresh on
    /// every compile (see `set_cv_elements_path`) rather than cached, so
    /// edits made in Skrizhal while Zerkalo is open show up without a
    /// restart. `None` means not in CV mode for this document.
    cv_elements_path: Rc<RefCell<Option<PathBuf>>>,
    /// The configured bibliography path (`Config::bib_path`, project override
    /// included) — most often irrelevant to the compile sandbox, but when it
    /// points outside the project (a Kartoteka vault living elsewhere, most
    /// commonly) the compiler needs it to widen the World's root so the file
    /// is actually reachable. See `compiler::ZerkaloWorld::new`'s `extra_root`.
    bib_path: Rc<RefCell<Option<PathBuf>>>,
    draft_mode: Rc<RefCell<bool>>,
    /// Leave `#scratch` notes out of the preview (the format bar's eye button).
    /// Only the preview: export and print still include them.
    hide_scratch: Rc<Cell<bool>>,
    hide_rubrics: Rc<Cell<bool>>,
    first_load: Rc<RefCell<bool>>,
    zoom_osd: Label,
    osd_timer: Rc<RefCell<Option<glib::SourceId>>>,
    osd_fade_timer: Rc<RefCell<Option<glib::SourceId>>>,
    /// What was at the top of the viewport when a window resize began refitting
    /// the pages, held for a moment so the viewport can be put back on it as
    /// the new sizes arrive — see `ScrollAnchor`.
    resize_anchor: Rc<Cell<Option<ScrollAnchor>>>,
    resize_anchor_gen: Rc<Cell<u64>>,
}

/// A spot in the document, named in terms that survive the pages changing
/// size: which page, how far down it (as a fraction of its height), and how
/// far into the fixed gap beneath it. A pixel offset can't do this — fitting
/// the pages to a new window width scales every page, so the same pixel offset
/// is somewhere else in the document.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ScrollAnchor {
    page: usize,
    frac: f64,
    gap: f64,
}

/// Which page the point `(x, y)` of the drawing area falls on, and where on it,
/// in rendered pixels at 1x zoom's page scale (divide by pixels-per-pt for pt).
fn page_at(pbs: &[PageImage], zoom: f64, x: f64, y: f64) -> (usize, f64, f64) {
    let mut top = 0.0;
    for (i, pb) in pbs.iter().enumerate() {
        let h = pb.height() as f64 * zoom;
        if y < top + h + PAGE_GAP_PX || i + 1 == pbs.len() {
            return (i, x / zoom, (y - top) / zoom);
        }
        top += h + PAGE_GAP_PX;
    }
    (0, 0.0, 0.0)
}

/// Space between pages, in pixels. Not scaled with the zoom.
const PAGE_GAP_PX: f64 = 20.0;

/// Page heights in pixels at `zoom`, rounded the way the drawing area is sized.
fn scaled_heights(page_heights: &[f64], zoom: f64) -> Vec<f64> {
    page_heights.iter().map(|h| (h * zoom).round()).collect()
}

fn anchor_for_offset(heights: &[f64], offset: f64) -> Option<ScrollAnchor> {
    let mut top = 0.0;
    for (page, &h) in heights.iter().enumerate() {
        let rel = offset - top;
        if rel < h + PAGE_GAP_PX || page + 1 == heights.len() {
            let rel = rel.max(0.0);
            return Some(if rel <= h {
                ScrollAnchor {
                    page,
                    frac: if h > 0.0 { rel / h } else { 0.0 },
                    gap: 0.0,
                }
            } else {
                ScrollAnchor {
                    page,
                    frac: 1.0,
                    gap: (rel - h).min(PAGE_GAP_PX),
                }
            });
        }
        top += h + PAGE_GAP_PX;
    }
    None
}

fn offset_for_anchor(heights: &[f64], anchor: ScrollAnchor) -> f64 {
    let top: f64 = heights
        .iter()
        .take(anchor.page)
        .map(|h| h + PAGE_GAP_PX)
        .sum();
    let h = heights.get(anchor.page).copied().unwrap_or(0.0);
    top + anchor.frac * h + anchor.gap
}

impl PreviewPane {
    pub fn new(
        root_file: Option<PathBuf>,
        output_dir: Option<PathBuf>,
        extra_args: Vec<String>,
    ) -> Self {
        let root_widget = GtkBox::new(Orientation::Vertical, 0);
        root_widget.set_hexpand(true);
        root_widget.set_vexpand(true);

        let stack = Stack::new();
        stack.set_hexpand(true);
        stack.set_vexpand(true);

        // ── empty page ────────────────────────────────────────────────────────
        let empty_lbl = Label::new(Some(crate::keybindings::shown(
            "No preview yet\n{compile} updates it",
        )));
        empty_lbl.add_css_class("dim-label");
        empty_lbl.set_justify(gtk4::Justification::Center);
        stack.add_named(&empty_lbl, Some("empty"));

        // ── compiling page ────────────────────────────────────────────────────
        let spin_box = GtkBox::new(Orientation::Vertical, 12);
        spin_box.set_halign(Align::Center);
        spin_box.set_valign(Align::Center);
        let spinner = Spinner::new();
        spinner.set_size_request(48, 48);
        let spin_lbl = Label::new(Some("Updating the preview\u{2026}"));
        spin_lbl.add_css_class("dim-label");
        let spin_lbl_store = spin_lbl.clone();
        let cancel_btn = Button::with_label("Cancel");
        cancel_btn.add_css_class("flat");
        cancel_btn.set_visible(false);
        spin_box.append(&spinner);
        spin_box.append(&spin_lbl);
        spin_box.append(&cancel_btn);
        stack.add_named(&spin_box, Some("compiling"));

        // ── ready page: DrawingArea inside ScrolledWindow ─────────────────────
        let img_scroll = ScrolledWindow::new();
        img_scroll.add_css_class("fond-ground");
        img_scroll.set_hexpand(true);
        img_scroll.set_vexpand(true);

        // The pages are pictures, so a screen reader is given their name,
        // the page in view and, when it lands here, that page's text.
        let drawing_area = DrawingArea::builder()
            .accessible_role(gtk4::AccessibleRole::Img)
            .focusable(true)
            // Reached with Tab; a click still leaves focus in the editor.
            .focus_on_click(false)
            .build();
        drawing_area.add_css_class("preview-pages");
        drawing_area.update_property(&[gtk4::accessible::Property::Label("Preview")]);
        drawing_area.set_halign(Align::Center);
        drawing_area.set_valign(Align::Start);
        img_scroll.set_child(Some(&drawing_area));
        stack.add_named(&img_scroll, Some("ready"));

        // ── error page ────────────────────────────────────────────────────────
        let err_scroll = ScrolledWindow::new();
        err_scroll.set_hexpand(true);
        err_scroll.set_vexpand(true);
        let error_label = Label::new(None);
        error_label.set_wrap(true);
        error_label.set_halign(Align::Center);
        error_label.set_valign(Align::Center);
        error_label.set_justify(gtk4::Justification::Center);
        error_label.set_margin_start(24);
        error_label.set_margin_end(24);
        error_label.add_css_class("dim-label");
        err_scroll.set_child(Some(&error_label));
        stack.add_named(&err_scroll, Some("error"));

        stack.set_visible_child_name("empty");

        let zoom_osd = Label::new(None);
        zoom_osd.add_css_class("zoom-osd");
        zoom_osd.set_halign(gtk4::Align::End);
        zoom_osd.set_valign(gtk4::Align::End);
        zoom_osd.set_margin_end(12);
        zoom_osd.set_margin_bottom(12);
        zoom_osd.set_visible(false);
        zoom_osd.set_can_target(false);

        let preview_overlay = Overlay::new();
        preview_overlay.set_child(Some(&stack));
        preview_overlay.add_overlay(&zoom_osd);
        preview_overlay.set_hexpand(true);
        preview_overlay.set_vexpand(true);
        root_widget.append(&preview_overlay);

        // The zoom%/page# controls live in app_window.rs's preview_toolbar,
        // wired via on_zoom_changed/on_page_changed — this pane only owns the
        // floating auto-hide zoom_osd, to avoid two toolbars stacking here.

        // .zoom-osd CSS lives in ui::styles::load_global_css(), loaded once at app startup.

        let page_pixbufs: Rc<RefCell<Vec<PageImage>>> = Rc::new(RefCell::new(Vec::new()));
        let want_pages: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let want_pages_draw = want_pages.clone();

        let sync: Rc<RefCell<Option<(crate::compiler::SyncMap, f64)>>> =
            Rc::new(RefCell::new(None));
        let flash: Rc<RefCell<Option<(usize, f64)>>> = Rc::new(RefCell::new(None));
        let selection: Rc<RefCell<Option<(Pos, Pos)>>> = Rc::new(RefCell::new(None));
        let selection_draw = selection.clone();

        // Wire up draw function
        let pixbufs_draw = page_pixbufs.clone();
        let sync_draw = sync.clone();
        let flash_draw = flash.clone();
        let zoom_draw: Rc<RefCell<f64>> = Rc::new(RefCell::new(1.0));
        let zoom_draw2 = zoom_draw.clone();

        drawing_area.set_draw_func(move |_area, ctx, w, _h| {
            let z = *zoom_draw.borrow();
            let pbs = pixbufs_draw.borrow();
            const PAGE_GAP: f64 = 20.0;

            // The ground the pages sit on, resolved per draw so a light/dark
            // switch is picked up immediately rather than after a restart.
            let (gr, gg, gb) = crate::ui::theme::preview_ground();
            ctx.set_source_rgb(gr, gg, gb);
            ctx.paint().ok();

            // Only paint pages that intersect the damaged region. Every page used
            // to be painted on every frame — five fills and a scaled blit each —
            // so scrolling a long document cost time proportional to its length
            // no matter how little of it was on screen.
            let (_, clip_top, _, clip_bottom) =
                ctx.clip_extents()
                    .unwrap_or((f64::MIN, f64::MIN, f64::MAX, f64::MAX));

            // The selected text's boxes, in pt, shaded over the pages below.
            let selected = match (&*selection_draw.borrow(), &*sync_draw.borrow()) {
                (Some((a, b)), Some((map, ppp))) => (map.text_layer().rects(*a, *b), *ppp),
                _ => (Vec::new(), 1.0),
            };

            let mut y = 0.0f64;
            let mut missing = false;
            for (page_idx, pb) in pbs.iter().enumerate() {
                let pw = pb.width() as f64 * z;
                let ph = pb.height() as f64 * z;
                if y > clip_bottom {
                    break;
                }
                // The drop shadow extends a few px past the page bottom, so keep
                // drawing a page whose body has only just scrolled out of view.
                if y + ph + PAGE_GAP < clip_top {
                    y += ph + PAGE_GAP;
                    continue;
                }
                // Soft drop shadow (stacked translucent rects, darkest innermost).
                // Use pw (page width) for shadows so they don't bleed outside the
                // page when the viewport is wider than the rendered content.
                ctx.set_source_rgba(0.0, 0.0, 0.0, 0.14);
                ctx.rectangle(2.0, y + 3.0, pw, ph);
                ctx.fill().ok();
                ctx.set_source_rgba(0.0, 0.0, 0.0, 0.07);
                ctx.rectangle(3.5, y + 5.0, pw + 1.0, ph + 1.0);
                ctx.fill().ok();
                ctx.set_source_rgba(0.0, 0.0, 0.0, 0.03);
                ctx.rectangle(5.0, y + 7.0, pw + 2.0, ph + 2.0);
                ctx.fill().ok();
                // Page background fills the full viewport width so the gray
                // canvas is visible only in the gutter around pages. A very
                // faint top-to-bottom gradient (warm paper-white easing to a
                // hair cooler and darker) reads as paper rather than a flat
                // digital white — subtle enough not to fight the page
                // content or make white space in the document look tinted.
                let page_w = pw.max(w as f64);
                let paper = gtk4::cairo::LinearGradient::new(0.0, y, 0.0, y + ph);
                paper.add_color_stop_rgb(0.0, 0.996, 0.995, 0.990);
                paper.add_color_stop_rgb(1.0, 0.978, 0.976, 0.970);
                if ctx.set_source(&paper).is_ok() {
                    ctx.rectangle(0.0, y, page_w, ph);
                    ctx.fill().ok();
                } else {
                    ctx.set_source_rgb(1.0, 1.0, 1.0);
                    ctx.rectangle(0.0, y, page_w, ph);
                    ctx.fill().ok();
                }
                // Page content, once it has been drawn; until then the blank
                // paper stands in for it.
                if let Some(pix) = &pb.pix {
                    ctx.save().ok();
                    ctx.scale(z, z);
                    ctx.set_source_pixbuf(pix, 0.0, y / z);
                    ctx.paint().ok();
                    ctx.restore().ok();
                } else {
                    missing = true;
                }
                if !selected.0.is_empty() {
                    let (r, g, b) = crate::ui::theme::rgb(_area, "accent_bg_color")
                        .unwrap_or((0.21, 0.52, 0.89));
                    ctx.set_source_rgba(r, g, b, 0.35);
                    let s = selected.1 * z;
                    for &(_, x0, y0, x1, y1) in selected.0.iter().filter(|r| r.0 == page_idx) {
                        ctx.rectangle(x0 * s, y + y0 * s, (x1 - x0) * s, (y1 - y0) * s);
                    }
                    ctx.fill().ok();
                }
                y += ph + PAGE_GAP;
            }

            // Highlight band behind the line `show_source` jumped to — the
            // accent colour, faint, so the text stays readable through it.
            let flash_at = *flash_draw.borrow();
            let ppp = sync_draw.borrow().as_ref().map(|(_, ppp)| *ppp);
            if let (Some((page, y_pt)), Some(ppp)) = (flash_at, ppp) {
                let top: f64 = pbs
                    .iter()
                    .take(page)
                    .map(|pb| pb.height() as f64 * z + PAGE_GAP)
                    .sum();
                let s = ppp * z;
                let baseline = top + y_pt * s;
                let width = pbs.get(page).map_or(0.0, |pb| pb.width() as f64 * z);
                let (r, g, b) =
                    crate::ui::theme::rgb(_area, "accent_bg_color").unwrap_or((0.21, 0.52, 0.89));
                ctx.set_source_rgba(r, g, b, 0.28);
                ctx.rectangle(0.0, baseline - 12.0 * s, width, 16.0 * s);
                ctx.fill().ok();
            }
            if missing {
                if let Some(f) = want_pages_draw.borrow().clone() {
                    glib::idle_add_local_once(move || f());
                }
            }
        });

        let on_click_jump: Rc<RefCell<Option<Box<dyn Fn(usize, f64)>>>> =
            Rc::new(RefCell::new(None));
        let on_word_click_jump: Rc<RefCell<Option<Box<dyn Fn(usize, f64, f64)>>>> =
            Rc::new(RefCell::new(None));

        let on_source_jump: Rc<RefCell<Option<Box<dyn Fn(PathBuf, usize)>>>> =
            Rc::new(RefCell::new(None));

        // Click → jump the editor to the source of what was clicked. The
        // preview has no other use for a plain click (it's rendered pixbufs,
        // not selectable/interactive content), so no modifier is needed — a
        // click needing Ctrl held first made this undiscoverable in practice.
        //
        // Resolved through the compiled document's own spans (`SyncMap`), so
        // it lands on the exact character. Only when nothing there maps back
        // to source (a margin, the gap between paragraphs, generated text like
        // a page number) does it fall back to the older text-matching jumps:
        // nearby line on a click, the word on a double-click.
        {
            let on_click_jump_c = on_click_jump.clone();
            let on_word_click_jump_c = on_word_click_jump.clone();
            let on_source_jump_c = on_source_jump.clone();
            let sync_c = sync.clone();
            let page_pixbufs_c = page_pixbufs.clone();
            let zoom_c = zoom_draw2.clone();
            let gesture = GestureClick::new();
            gesture.set_button(1);
            gesture.connect_pressed(move |g, n_press, x, y| {
                // A plain click only focuses the preview. Jumping the editor needs
                // Ctrl+click or a double-click, the same rule as editor → preview;
                // following every click yanked the editor around.
                let ctrl = g
                    .current_event_state()
                    .contains(gtk4::gdk::ModifierType::CONTROL_MASK);
                if n_press > 2 || (n_press == 1 && !ctrl) {
                    return;
                }
                let is_double = n_press == 2;
                let zoom = *zoom_c.borrow();
                // The drawing area is the scrolled child, so (x, y) is already
                // in document space — no scroll offset to add.
                let pbs = page_pixbufs_c.borrow();
                let mut cum_y = 0.0f64;
                let mut clicked_page = pbs.len().saturating_sub(1);
                let mut clicked_rel_x = 0.5f64;
                let mut clicked_rel_y = 1.0f64;
                let mut page_px = (0.0f64, 0.0f64);
                for (i, pb) in pbs.iter().enumerate() {
                    let raw_w = pb.width() as f64 * zoom;
                    let raw_h = pb.height() as f64 * zoom;
                    let page_h = raw_h + 20.0;
                    if y < cum_y + page_h {
                        clicked_page = i;
                        clicked_rel_x = if raw_w > 0.0 {
                            (x / raw_w).clamp(0.0, 1.0)
                        } else {
                            0.5
                        };
                        clicked_rel_y = if raw_h > 0.0 {
                            ((y - cum_y) / raw_h).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        page_px = (x, y - cum_y);
                        break;
                    }
                    cum_y += page_h;
                }
                drop(pbs);
                let exact = sync_c.borrow().as_ref().and_then(|(map, ppp)| {
                    let scale = ppp * zoom;
                    map.source_at(clicked_page, page_px.0 / scale, page_px.1 / scale)
                });
                if let Some((path, offset)) = exact {
                    if let Some(f) = on_source_jump_c.borrow().as_ref() {
                        f(path, offset);
                        return;
                    }
                }
                if is_double {
                    if let Some(f) = on_word_click_jump_c.borrow().as_ref() {
                        f(clicked_page, clicked_rel_x, clicked_rel_y);
                    }
                } else if let Some(f) = on_click_jump_c.borrow().as_ref() {
                    f(clicked_page, clicked_rel_y);
                }
            });
            drawing_area.add_controller(gesture);
        }

        // Select text on the pages: drag, triple-click for a line, Ctrl+A for
        // all, Ctrl+C or right-click → Copy to copy. The pages are pictures, so
        // this reads the text and its positions from the compiled document.
        {
            let sync_c = sync.clone();
            let pbs_c = page_pixbufs.clone();
            let zoom_c = zoom_draw2.clone();
            let sel_c = selection.clone();
            let area = drawing_area.clone();
            let scroll = img_scroll.clone();
            let locate = {
                let pbs = pbs_c.clone();
                let zoom = zoom_c.clone();
                move |x: f64, y: f64| page_at(&pbs.borrow(), *zoom.borrow(), x, y)
            };

            let drag = gtk4::GestureDrag::new();
            drag.set_button(1);
            let start: Rc<Cell<(f64, f64)>> = Rc::new(Cell::new((0.0, 0.0)));
            let anchor: Rc<Cell<Option<Pos>>> = Rc::new(Cell::new(None));
            drag.connect_drag_begin({
                let (start, anchor, sel, area, scroll) = (
                    start.clone(),
                    anchor.clone(),
                    sel_c.clone(),
                    area.clone(),
                    scroll.clone(),
                );
                let sync = sync_c.clone();
                let locate = locate.clone();
                move |_, x, y| {
                    scroll.grab_focus();
                    start.set((x, y));
                    let (page, px, py) = locate(x, y);
                    anchor.set(
                        sync.borrow()
                            .as_ref()
                            .and_then(|(m, ppp)| m.text_layer().hit(page, px / ppp, py / ppp)),
                    );
                    if sel.borrow_mut().take().is_some() {
                        area.queue_draw();
                    }
                }
            });
            drag.connect_drag_update({
                let (start, anchor, sel, area) =
                    (start.clone(), anchor.clone(), sel_c.clone(), area.clone());
                let sync = sync_c.clone();
                let locate = locate.clone();
                move |_, dx, dy| {
                    let Some(from) = anchor.get() else { return };
                    let (x, y) = (start.get().0 + dx, start.get().1 + dy);
                    let (page, px, py) = locate(x, y);
                    let head = sync
                        .borrow()
                        .as_ref()
                        .and_then(|(m, ppp)| m.text_layer().hit(page, px / ppp, py / ppp));
                    if let Some(head) = head {
                        *sel.borrow_mut() = (head != from).then_some((from, head));
                        area.queue_draw();
                    }
                }
            });
            drawing_area.add_controller(drag);

            // Triple-click: the line. (Double-click stays "jump to source".)
            let triple = GestureClick::new();
            triple.set_button(1);
            triple.connect_pressed({
                let (sel, area, sync, locate) =
                    (sel_c.clone(), area.clone(), sync_c.clone(), locate.clone());
                move |_, n_press, x, y| {
                    if n_press != 3 {
                        return;
                    }
                    let (page, px, py) = locate(x, y);
                    let sync = sync.borrow();
                    let Some((map, ppp)) = sync.as_ref() else {
                        return;
                    };
                    let layer = map.text_layer();
                    if let Some(pos) = layer.hit(page, px / ppp, py / ppp) {
                        *sel.borrow_mut() = Some(layer.line_around(pos));
                        area.queue_draw();
                    }
                }
            });
            drawing_area.add_controller(triple);

            // The I-beam only over text, so it still reads as "click to jump" elsewhere.
            let motion = gtk4::EventControllerMotion::new();
            motion.connect_motion({
                let (sync, locate, area) = (sync_c.clone(), locate.clone(), area.clone());
                move |_, x, y| {
                    let (page, px, py) = locate(x, y);
                    let over = sync.borrow().as_ref().is_some_and(|(m, ppp)| {
                        m.text_layer().is_over_text(page, px / ppp, py / ppp)
                    });
                    area.set_cursor_from_name(over.then_some("text"));
                }
            });
            drawing_area.add_controller(motion);

            let copy = {
                let (sync, sel, area) = (sync_c.clone(), sel_c.clone(), area.clone());
                move || {
                    let text = match (&*sel.borrow(), &*sync.borrow()) {
                        (Some((a, b)), Some((map, _))) => map.text_layer().text_between(*a, *b),
                        _ => return,
                    };
                    if !text.is_empty() {
                        area.clipboard().set_text(&text);
                    }
                }
            };
            let select_all = {
                let (sync, sel, area) = (sync_c.clone(), sel_c.clone(), area.clone());
                move || {
                    let all = sync
                        .borrow()
                        .as_ref()
                        .and_then(|(m, _)| m.text_layer().everything());
                    *sel.borrow_mut() = all;
                    area.queue_draw();
                }
            };

            let keys = EventControllerKey::new();
            keys.connect_key_pressed({
                let (copy, select_all) = (copy.clone(), select_all.clone());
                move |_, key, _, state| {
                    if !state.contains(gtk4::gdk::ModifierType::CONTROL_MASK) {
                        return glib::Propagation::Proceed;
                    }
                    match key {
                        gtk4::gdk::Key::c | gtk4::gdk::Key::C => {
                            copy();
                            glib::Propagation::Stop
                        }
                        gtk4::gdk::Key::a | gtk4::gdk::Key::A => {
                            select_all();
                            glib::Propagation::Stop
                        }
                        _ => glib::Propagation::Proceed,
                    }
                }
            });
            img_scroll.add_controller(keys);

            let menu = gtk4::Popover::new();
            menu.set_parent(&drawing_area);
            menu.set_has_arrow(false);
            let menu_box = GtkBox::new(gtk4::Orientation::Vertical, 0);
            for (label, action) in [
                ("Copy", Box::new(copy.clone()) as Box<dyn Fn()>),
                ("Select All", Box::new(select_all.clone())),
            ] {
                let b = Button::with_label(label);
                b.add_css_class("flat");
                b.set_halign(Align::Fill);
                let menu = menu.clone();
                b.connect_clicked(move |_| {
                    action();
                    menu.popdown();
                });
                menu_box.append(&b);
            }
            menu.set_child(Some(&menu_box));
            let right = GestureClick::new();
            right.set_button(3);
            right.connect_pressed({
                let menu = menu.clone();
                move |_, _, x, y| {
                    menu.set_pointing_to(Some(&gtk4::gdk::Rectangle::new(
                        x as i32, y as i32, 1, 1,
                    )));
                    menu.popup();
                }
            });
            drawing_area.add_controller(right);
        }

        let pane = Self {
            root_widget,
            stack,
            img_scroll,
            drawing_area,
            spinner,
            cancel_btn,
            error_label,
            output_dir: Rc::new(
                output_dir.unwrap_or_else(|| crate::config::zerkalo_cache_dir().join("preview")),
            ),
            extra_args: Rc::new(extra_args),
            root_file: Rc::new(RefCell::new(root_file)),
            zoom: zoom_draw2,
            auto_fit: Rc::new(RefCell::new(true)),
            on_compile_done: Rc::new(RefCell::new(None)),
            on_compile_cancelled: Rc::new(RefCell::new(None)),
            on_compile_time: Rc::new(RefCell::new(None)),
            on_compile_start: Rc::new(RefCell::new(None)),
            spin_lbl: spin_lbl_store,
            compile_start_instant: Rc::new(RefCell::new(None)),
            on_zoom_changed: Rc::new(RefCell::new(None)),
            on_page_changed: Rc::new(RefCell::new(None)),
            page_parts: Rc::new(Cell::new(None)),
            default_page_limit: Rc::new(Cell::new(0)),
            on_click_jump,
            on_word_click_jump,
            on_source_jump,
            sync,
            flash,
            flash_timer: Rc::new(RefCell::new(None)),
            selection,
            page_pixbufs,
            pages_gen: Rc::new(Cell::new(0)),
            drawing_pages: Rc::new(Cell::new(false)),
            stop_drawing: Rc::new(RefCell::new(Arc::new(AtomicBool::new(false)))),
            cancel_compile: Rc::new(RefCell::new(Arc::new(AtomicBool::new(false)))),
            want_pages,
            watch_active: Rc::new(RefCell::new(false)),
            compile_gen: Rc::new(RefCell::new(0)),
            compile_in_flight: Rc::new(Cell::new(false)),
            compile_pending: Rc::new(Cell::new(false)),
            buffer_snapshot: Rc::new(RefCell::new(HashMap::new())),
            compiled_texts: Rc::new(RefCell::new(HashMap::new())),
            cv_elements_path: Rc::new(RefCell::new(None)),
            bib_path: Rc::new(RefCell::new(None)),
            draft_mode: Rc::new(RefCell::new(false)),
            hide_scratch: Rc::new(Cell::new(false)),
            hide_rubrics: Rc::new(Cell::new(false)),
            first_load: Rc::new(RefCell::new(true)),
            zoom_osd,
            osd_timer: Rc::new(RefCell::new(None)),
            osd_fade_timer: Rc::new(RefCell::new(None)),
            resize_anchor: Rc::new(Cell::new(None)),
            resize_anchor_gen: Rc::new(Cell::new(0)),
        };

        // Refit to width whenever the scroll viewport width changes (window resize).
        //
        // Fitting rescales every page, which moves everything in the document
        // to a new pixel offset; the adjustment keeps its old one, so the page
        // slid away under the reader with every step of a resize. Instead the
        // spot at the top of the viewport is remembered and put back at the top
        // as the new layout arrives (the vertical adjustment's `changed`, below).
        // Only an end-of-document clamp can move it, when there's no longer
        // enough below to fill the window.
        {
            let pane_r = pane.clone();
            pane.img_scroll
                .hadjustment()
                .connect_page_size_notify(move |_| {
                    // page-size changes during size-allocate; a size request
                    // changed there is never measured again, so the viewport
                    // kept the old, wider page and centred the new one in it.
                    // Refit once allocation is over.
                    let pane_i = pane_r.clone();
                    glib::idle_add_local_once(move || {
                        if *pane_i.auto_fit.borrow() && !pane_i.page_pixbufs.borrow().is_empty() {
                            pane_i.refit_keeping_place();
                        }
                    });
                });
        }
        {
            let pane_c = pane.clone();
            pane.img_scroll.vadjustment().connect_changed(move |_| {
                pane_c.apply_resize_anchor();
            });
        }

        // Wire scroll → page-changed once here; load_pixbufs_from_bytes must NOT
        // reconnect this signal or closures accumulate O(N) across compiles.
        {
            let pane_s = pane.clone();
            pane.img_scroll
                .vadjustment()
                .connect_value_changed(move |_| {
                    pane_s.fire_page_changed();
                });
        }

        // ── Keyboard navigation for the preview pane ─────────────────────────
        // +/=  zoom in,  -  zoom out,  0  fit-to-width,  Space/Shift+Space scroll page
        {
            let pane_k = pane.clone();
            let key_ctrl = EventControllerKey::new();
            key_ctrl.connect_key_pressed(move |_, key, _, modifier| {
                use gtk4::gdk::{Key, ModifierType};
                let shift = modifier.contains(ModifierType::SHIFT_MASK);
                match key {
                    Key::plus | Key::equal => {
                        let z = (pane_k.zoom() * 1.15).min(4.0);
                        pane_k.set_zoom(z);
                        pane_k.show_zoom_osd(z);
                        return glib::Propagation::Stop;
                    }
                    Key::minus => {
                        let z = (pane_k.zoom() / 1.15).max(0.25);
                        pane_k.set_zoom(z);
                        pane_k.show_zoom_osd(z);
                        return glib::Propagation::Stop;
                    }
                    Key::_0 => {
                        pane_k.fit_width();
                        let z = pane_k.zoom();
                        pane_k.show_zoom_osd(z);
                        return glib::Propagation::Stop;
                    }
                    Key::space => {
                        let adj = pane_k.img_scroll.vadjustment();
                        let step = adj.page_size() * 0.9;
                        let new_val = if shift {
                            (adj.value() - step).max(adj.lower())
                        } else {
                            (adj.value() + step).min(adj.upper() - adj.page_size())
                        };
                        adj.set_value(new_val);
                        return glib::Propagation::Stop;
                    }
                    _ => {}
                }
                glib::Propagation::Proceed
            });
            pane.img_scroll.set_focusable(true);
            pane.img_scroll.add_controller(key_ctrl);
        }

        // Wire cancel button once
        let gen_c = pane.compile_gen.clone();
        let spinner_c = pane.spinner.clone();
        let cancel_c = pane.cancel_btn.clone();
        let stack_c = pane.stack.clone();
        let pixbufs_c = pane.page_pixbufs.clone();
        let on_cancelled_c = pane.on_compile_cancelled.clone();
        let cancel_flag_c = pane.cancel_compile.clone();
        let pending_c = pane.compile_pending.clone();
        pane.cancel_btn.connect_clicked(move |_| {
            // Tell the worker to draw nothing more, and drop any edit waiting
            // to be compiled after it: a cancel is a deliberate "stop".
            cancel_flag_c.borrow().store(true, Ordering::Relaxed);
            pending_c.set(false);
            *gen_c.borrow_mut() += 1;
            spinner_c.set_spinning(false);
            cancel_c.set_visible(false);
            if pixbufs_c.borrow().is_empty() {
                stack_c.set_visible_child_name("empty");
            } else {
                stack_c.set_visible_child_name("ready");
            }
            if let Some(f) = on_cancelled_c.borrow().as_ref() {
                f();
            }
        });

        {
            let pane_w = pane.clone();
            let f: Rc<dyn Fn()> = Rc::new(move || pane_w.draw_missing_pages());
            *pane.want_pages.borrow_mut() = Some(f);
        }

        {
            let focus = gtk4::EventControllerFocus::new();
            let pane_f = pane.clone();
            focus.connect_enter(move |_| {
                pane_f.describe_for_screen_readers(pane_f.current_page_idx(), pane_f.page_count());
            });
            pane.drawing_area.add_controller(focus);
        }

        pane
    }

    fn page_heights(&self) -> Vec<f64> {
        self.page_pixbufs
            .borrow()
            .iter()
            .map(|pb| pb.height() as f64)
            .collect()
    }

    /// `fit_width`, without losing the reader's place.
    fn refit_keeping_place(&self) {
        let adj = self.img_scroll.vadjustment();
        // Mid-resize the previous step's anchor is still the truth: the
        // adjustment hasn't caught up with it yet, and reading it now would
        // measure the old layout against the new zoom.
        let anchor = self.resize_anchor.get().or_else(|| {
            let heights = scaled_heights(&self.page_heights(), *self.zoom.borrow());
            anchor_for_offset(&heights, adj.value())
        });
        self.resize_anchor.set(anchor);
        // Forget it shortly after the last resize step, so an ordinary scroll
        // afterwards is never mistaken for part of it.
        let gen = self.resize_anchor_gen.get().wrapping_add(1);
        self.resize_anchor_gen.set(gen);
        let pane = self.clone();
        glib::timeout_add_local_once(Duration::from_millis(250), move || {
            if pane.resize_anchor_gen.get() == gen {
                pane.resize_anchor.set(None);
            }
        });
        self.fit_width();
        self.apply_resize_anchor();
    }

    /// Puts the viewport back on the remembered spot, if a resize is under way.
    /// Called again whenever the scroll range changes, since the new document
    /// height only exists once the drawing area has been allocated.
    fn apply_resize_anchor(&self) {
        let Some(anchor) = self.resize_anchor.get() else {
            return;
        };
        let heights = scaled_heights(&self.page_heights(), *self.zoom.borrow());
        let target = offset_for_anchor(&heights, anchor);
        let adj = self.img_scroll.vadjustment();
        if (adj.value() - target).abs() > 0.5 {
            adj.set_value(target);
        }
    }

    pub fn show_zoom_osd(&self, zoom: f64) {
        self.zoom_osd.set_text(&format!("{:.0}%", zoom * 100.0));
        self.zoom_osd.remove_css_class("osd-hidden");
        self.zoom_osd.set_visible(true);
        if let Some(id) = self.osd_timer.borrow_mut().take() {
            id.remove();
        }
        if let Some(id) = self.osd_fade_timer.borrow_mut().take() {
            id.remove();
        }
        let osd_c = self.zoom_osd.clone();
        let timer_c = self.osd_timer.clone();
        let fade_timer_c = self.osd_fade_timer.clone();
        let source =
            glib::timeout_add_local_once(std::time::Duration::from_millis(1500), move || {
                osd_c.add_css_class("osd-hidden");
                let osd_fade = osd_c.clone();
                let fade_timer_c2 = fade_timer_c.clone();
                let fade_source = glib::timeout_add_local_once(
                    std::time::Duration::from_millis(220),
                    move || {
                        osd_fade.set_visible(false);
                        *fade_timer_c2.borrow_mut() = None;
                    },
                );
                *fade_timer_c.borrow_mut() = Some(fade_source);
                *timer_c.borrow_mut() = None;
            });
        *self.osd_timer.borrow_mut() = Some(source);
    }

    pub fn widget(&self) -> &GtkBox {
        &self.root_widget
    }

    /// Puts keyboard focus on the pages, where a screen reader reads the page
    /// in view, or on whatever the preview shows instead of them.
    pub fn focus_pages(&self) -> bool {
        if self.stack.visible_child_name().as_deref() == Some("ready") {
            self.drawing_area.grab_focus()
        } else {
            self.stack.child_focus(gtk4::DirectionType::TabForward)
        }
    }

    pub fn set_root_file(&self, path: PathBuf) {
        // The print cache holds a whole laid-out document; without this it
        // would outlive the file it came from once another is opened.
        crate::ui::print::invalidate_cache();
        *self.root_file.borrow_mut() = Some(path);
        *self.first_load.borrow_mut() = true;
    }

    pub fn clear_root_file(&self) {
        crate::ui::print::invalidate_cache();
        *self.root_file.borrow_mut() = None;
    }

    /// The inputs the preview itself compiles with: root file, unsaved buffer
    /// contents, and sys inputs. Anything else that compiles the same document —
    /// printing, export — must go through this rather than assembling its own,
    /// which is how printing ended up silently omitting the CV data and
    /// producing nothing at all for a CV document.
    ///
    /// Draft mode is deliberately excluded: the caller is producing final
    /// output, not a preview.
    pub fn compile_inputs(
        &self,
    ) -> Option<(
        PathBuf,
        HashMap<PathBuf, String>,
        HashMap<String, String>,
        Option<PathBuf>,
    )> {
        let root = self.root_file_path()?;
        let mut sys_inputs = HashMap::new();
        if let Some((k, v)) = self.cv_data_sys_input() {
            sys_inputs.insert(k, v);
        }
        Some((
            root,
            self.buffer_snapshot.borrow().clone(),
            sys_inputs,
            self.bib_path.borrow().clone(),
        ))
    }

    /// The open files' text as the latest compile saw it.
    pub fn compiled_texts(&self) -> Vec<(PathBuf, String)> {
        self.compiled_texts
            .borrow()
            .iter()
            .map(|(p, t)| (p.clone(), t.clone()))
            .collect()
    }

    /// Shows or hides `#scratch` notes in the preview and recompiles.
    pub fn set_hide_scratch(&self, hide: bool) {
        if self.hide_scratch.replace(hide) != hide {
            self.trigger_compile();
        }
    }

    /// Shows or hides `#rubric` instructions in the preview and recompiles.
    pub fn set_hide_rubrics(&self, hide: bool) {
        if self.hide_rubrics.replace(hide) != hide {
            self.trigger_compile();
        }
    }

    pub fn set_buffer_snapshot(&self, path: PathBuf, text: String) {
        self.buffer_snapshot.borrow_mut().insert(path, text);
    }

    /// Sets (or clears, with `None`) the CV mode data path — see
    /// `effective_cv_elements` in `app_window.rs`. Re-read fresh on every
    /// compile via `cv_data_sys_input`, not cached here.
    pub fn set_cv_elements_path(&self, path: Option<PathBuf>) {
        *self.cv_elements_path.borrow_mut() = path;
    }

    /// Sets (or clears, with `None`) the configured bibliography path, so
    /// the compile sandbox can widen to reach it when it lives outside the
    /// project — see the `bib_path` field's own doc comment.
    pub fn set_bib_path(&self, path: Option<PathBuf>) {
        *self.bib_path.borrow_mut() = path;
    }

    /// Reads `cv_elements_path` fresh (if set) and returns the
    /// `skrizhal-cv-data` sys.input entry for it, logging (not failing) on
    /// a read error so a moved/deleted CV file doesn't break compilation —
    /// it just leaves `#cv-entry`/`#cv-section` seeing no data.
    fn cv_data_sys_input(&self) -> Option<(String, String)> {
        let path = self.cv_elements_path.borrow().clone()?;
        match std::fs::read_to_string(&path) {
            Ok(yaml) => Some(("skrizhal-cv-data".to_string(), yaml)),
            Err(e) => {
                tracing::warn!("CV mode: couldn't read {}: {e}", path.display());
                None
            }
        }
    }

    pub fn set_draft_mode(&self, draft: bool) {
        *self.draft_mode.borrow_mut() = draft;
    }

    pub fn is_draft_mode(&self) -> bool {
        *self.draft_mode.borrow()
    }

    pub fn output_dir(&self) -> PathBuf {
        (*self.output_dir).clone()
    }

    pub fn root_file_path(&self) -> Option<PathBuf> {
        self.root_file.borrow().clone()
    }

    pub fn extra_args(&self) -> Vec<String> {
        (*self.extra_args).clone()
    }

    pub fn zoom(&self) -> f64 {
        *self.zoom.borrow()
    }

    pub fn set_zoom(&self, z: f64) {
        // Capture the content fraction at the vertical centre of the viewport
        // before resizing, so we can restore it after.
        let v_frac = {
            let adj = self.img_scroll.vadjustment();
            let range = adj.upper() - adj.lower();
            let page = adj.page_size();
            if range > page {
                Some((adj.value() + page / 2.0) / range)
            } else {
                None
            }
        };

        *self.zoom.borrow_mut() = z.clamp(0.25, 4.0);
        self.refit_drawing_area_centered(v_frac);

        let actual = *self.zoom.borrow();
        if let Some(f) = self.on_zoom_changed.borrow().as_ref() {
            f(actual);
        }
    }

    pub fn fit_width(&self) {
        *self.auto_fit.borrow_mut() = true;
        let scroll_w = self.img_scroll.allocated_width() as f64;
        let pb_w = self
            .page_pixbufs
            .borrow()
            .first()
            .map(|pb| pb.width() as f64)
            .unwrap_or(0.0);
        if pb_w > 0.0 && scroll_w > 16.0 {
            // Don't call set_zoom here — that would set auto_fit = false.
            let z = ((scroll_w - 16.0) / pb_w).clamp(0.25, 4.0);
            *self.zoom.borrow_mut() = z;
            self.refit_drawing_area_centered(None);
            if let Some(f) = self.on_zoom_changed.borrow().as_ref() {
                f(z);
            }
        }
    }

    pub fn fit_page(&self) {
        *self.auto_fit.borrow_mut() = false;
        let scroll_w = self.img_scroll.allocated_width() as f64;
        let scroll_h = self.img_scroll.allocated_height() as f64;
        let pbs = self.page_pixbufs.borrow();
        let pb_w = pbs.first().map(|pb| pb.width() as f64).unwrap_or(0.0);
        let pb_h = pbs.first().map(|pb| pb.height() as f64).unwrap_or(0.0);
        drop(pbs);
        if pb_w > 0.0 && pb_h > 0.0 && scroll_w > 16.0 && scroll_h > 16.0 {
            let z = ((scroll_w - 16.0) / pb_w).min((scroll_h - 16.0) / pb_h);
            self.set_zoom(z);
        }
    }

    pub fn set_on_compile_done(&self, f: impl Fn(Option<String>, String) + 'static) {
        *self.on_compile_done.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_compile_cancelled(&self, f: impl Fn() + 'static) {
        *self.on_compile_cancelled.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_compile_time(&self, f: impl Fn(u64, Option<usize>) + 'static) {
        *self.on_compile_time.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_compile_start(&self, f: impl Fn() + 'static) {
        *self.on_compile_start.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_zoom_changed(&self, f: impl Fn(f64) + 'static) {
        *self.on_zoom_changed.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_page_changed(&self, f: impl Fn(&crate::page_parts::Indicator) + 'static) {
        *self.on_page_changed.borrow_mut() = Some(Box::new(f));
    }

    pub fn apply_page_limit(&self, limit: u32) {
        self.default_page_limit.set(limit);
        self.fire_page_changed();
    }

    pub fn set_on_click_jump(&self, f: impl Fn(usize, f64) + 'static) {
        *self.on_click_jump.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_source_jump(&self, f: impl Fn(PathBuf, usize) + 'static) {
        *self.on_source_jump.borrow_mut() = Some(Box::new(f));
    }

    /// Scrolls to where the source at `char_offset` in `path` appears in the
    /// last compiled document and briefly highlights that line. False when it
    /// can't be placed — nothing compiled yet, or that source produced no
    /// visible output.
    pub fn show_source(&self, path: &Path, char_offset: usize) -> bool {
        let found = self
            .sync
            .borrow()
            .as_ref()
            .and_then(|(map, ppp)| map.page_point_for(path, char_offset).map(|p| (p, *ppp)));
        let Some(((page, _x, y_pt), ppp)) = found else {
            return false;
        };
        let z = *self.zoom.borrow();
        let top: f64 = self
            .page_pixbufs
            .borrow()
            .iter()
            .take(page)
            .map(|pb| pb.height() as f64 * z + 20.0)
            .sum();
        let adj = self.img_scroll.vadjustment();
        let target = top + y_pt * ppp * z - adj.page_size() / 3.0;
        adj.set_value(target.clamp(adj.lower(), (adj.upper() - adj.page_size()).max(0.0)));
        self.fire_page_changed();

        *self.flash.borrow_mut() = Some((page, y_pt));
        self.drawing_area.queue_draw();
        if let Some(id) = self.flash_timer.borrow_mut().take() {
            id.remove();
        }
        let flash = self.flash.clone();
        let timer = self.flash_timer.clone();
        let area = self.drawing_area.clone();
        *self.flash_timer.borrow_mut() = Some(glib::timeout_add_local_once(
            Duration::from_millis(1200),
            move || {
                *timer.borrow_mut() = None;
                *flash.borrow_mut() = None;
                area.queue_draw();
            },
        ));
        true
    }

    pub fn set_on_word_click_jump(&self, f: impl Fn(usize, f64, f64) + 'static) {
        *self.on_word_click_jump.borrow_mut() = Some(Box::new(f));
    }

    // Part of the preview's polling-based external-change "watch mode" (start_watch/stop_watch/
    // is_watching below) — a complete, working feature with no caller anywhere in the UI (no
    // button/setting currently turns it on). Kept rather than deleted since it's coherent,
    // tested-by-construction functionality, not a false start.
    #[allow(dead_code)]
    pub fn fire_jump_to_current_page(&self) {
        let page = self.current_page_idx();
        if let Some(f) = self.on_click_jump.borrow().as_ref() {
            f(page, 0.45);
        }
    }

    pub fn page_count(&self) -> usize {
        self.page_pixbufs.borrow().len()
    }

    pub fn current_page_idx(&self) -> usize {
        let z = *self.zoom.borrow();
        let adj = self.img_scroll.vadjustment();
        let mid_y = adj.value() + adj.page_size() / 2.0;
        let pbs = self.page_pixbufs.borrow();
        let mut y = 0.0f64;
        for (i, pb) in pbs.iter().enumerate() {
            let page_h = pb.height() as f64 * z + 20.0;
            if mid_y < y + page_h {
                return i;
            }
            y += page_h;
        }
        pbs.len().saturating_sub(1)
    }

    pub fn scroll_to_page(&self, idx: usize) {
        let z = *self.zoom.borrow();
        let pbs = self.page_pixbufs.borrow();
        let mut y = 0.0f64;
        for (i, pb) in pbs.iter().enumerate() {
            if i == idx {
                break;
            }
            y += pb.height() as f64 * z + 20.0;
        }
        drop(pbs);
        self.img_scroll.vadjustment().set_value(y);
        self.fire_page_changed();
    }

    /// Names the pages for a screen reader: "Preview, page 2 of 7", and,
    /// while it has focus, the text of that page. The text is only worked
    /// out then, so typing isn't slowed for everyone else.
    fn describe_for_screen_readers(&self, current: usize, total: usize) {
        let name = if total == 0 {
            "Preview".to_string()
        } else {
            format!("Preview, page {} of {total}", current + 1)
        };
        self.drawing_area
            .update_property(&[gtk4::accessible::Property::Label(&name)]);
        if !self.drawing_area.has_focus() {
            return;
        }
        let text = self
            .sync
            .borrow()
            .as_ref()
            .map(|(map, _)| map.text_layer().page_text(current))
            .unwrap_or_default();
        let text = if text.trim().is_empty() {
            "This page has no text.".to_string()
        } else {
            text
        };
        self.drawing_area
            .update_property(&[gtk4::accessible::Property::Description(&text)]);
    }

    fn fire_page_changed(&self) {
        let current = self.current_page_idx();
        let total = self.page_count();
        self.describe_for_screen_readers(current, total);
        if total > 0 {
            let parts = self
                .page_parts
                .get()
                .filter(|p| p.total == total)
                .unwrap_or(crate::page_parts::PageParts {
                    total,
                    ..Default::default()
                });
            let indicator =
                crate::page_parts::indicator(current, Some(&parts), self.default_page_limit.get());
            if let Some(f) = self.on_page_changed.borrow().as_ref() {
                f(&indicator);
            }
        }
    }

    // ── Watch mode ────────────────────────────────────────────────────────────

    // See `fire_jump_to_current_page`'s comment above.
    #[allow(dead_code)]
    pub fn start_watch(&self) {
        self.stop_watch();
        if self.root_file.borrow().is_none() {
            return;
        }
        *self.watch_active.borrow_mut() = true;
        self.trigger_compile();

        let root_file_rc = self.root_file.clone();
        let last_mtime: Rc<RefCell<Option<std::time::SystemTime>>> =
            Rc::new(RefCell::new(root_file_rc.borrow().as_ref().and_then(|p| {
                std::fs::metadata(p).and_then(|m| m.modified()).ok()
            })));

        let pane = self.clone();
        glib::timeout_add_local(Duration::from_millis(500), move || {
            if !*pane.watch_active.borrow() {
                return glib::ControlFlow::Break;
            }
            let current_mtime = root_file_rc
                .borrow()
                .as_ref()
                .and_then(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
            let changed = match (*last_mtime.borrow(), current_mtime) {
                (Some(old), Some(new)) => old != new,
                (None, Some(_)) => true,
                _ => false,
            };
            if changed {
                *last_mtime.borrow_mut() = current_mtime;
                pane.trigger_compile();
            }
            glib::ControlFlow::Continue
        });
    }

    // See `fire_jump_to_current_page`'s comment above.
    #[allow(dead_code)]
    pub fn stop_watch(&self) {
        *self.watch_active.borrow_mut() = false;
    }

    // See `fire_jump_to_current_page`'s comment above.
    #[allow(dead_code)]
    pub fn is_watching(&self) -> bool {
        *self.watch_active.borrow()
    }

    // ── Compile ───────────────────────────────────────────────────────────────

    /// Dims the last good render while the document has problems.
    pub fn set_stale(&self, stale: bool) {
        if stale {
            self.img_scroll.add_css_class("preview-stale");
        } else {
            self.img_scroll.remove_css_class("preview-stale");
        }
    }

    pub fn trigger_compile(&self) {
        let root = match self.root_file.borrow().clone() {
            Some(f) => f,
            None => {
                self.error_label
                    .set_label("Zerkalo isn't sure which file is your document yet.\nName one main.typ, or mark one with the star (★) in the file list.");
                self.stack.set_visible_child_name("error");
                return;
            }
        };

        if self.compile_in_flight.get() {
            self.compile_pending.set(true);
            return;
        }

        *self.compile_gen.borrow_mut() += 1;
        let my_gen = *self.compile_gen.borrow();
        let gen_rc = self.compile_gen.clone();
        self.compile_in_flight.set(true);

        if let Some(f) = self.on_compile_start.borrow().as_ref() {
            f();
        }
        self.spinner.set_spinning(true);
        self.cancel_btn.set_visible(false);
        if self.page_pixbufs.borrow().is_empty() {
            self.stack.set_visible_child_name("compiling");
        }
        self.spin_lbl.set_text("Updating the preview\u{2026}");
        *self.compile_start_instant.borrow_mut() = Some(Instant::now());
        {
            let lbl = self.spin_lbl.clone();
            let start_rc = self.compile_start_instant.clone();
            let gen_for_spin = self.compile_gen.clone();
            let spin_gen = my_gen;
            glib::timeout_add_local(Duration::from_millis(500), move || {
                if *gen_for_spin.borrow() != spin_gen {
                    return glib::ControlFlow::Break;
                }
                if let Some(t) = *start_rc.borrow() {
                    let secs = t.elapsed().as_secs();
                    lbl.set_text(&format!("Updating the preview\u{2026} {secs} s"));
                }
                glib::ControlFlow::Continue
            });
        }

        // Show cancel button after 2 seconds
        let cancel_c = self.cancel_btn.clone();
        let gen_for_cancel = self.compile_gen.clone();
        glib::timeout_add_local_once(Duration::from_secs(2), move || {
            if *gen_for_cancel.borrow() == my_gen {
                cancel_c.set_visible(true);
            }
        });

        let (tx, rx) = mpsc::sync_channel::<CompileResult>(1);

        let bib_path = self.bib_path.borrow().clone();
        let snapshots = self.buffer_snapshot.borrow().clone();
        *self.compiled_texts.borrow_mut() = snapshots.clone();
        let draft = *self.draft_mode.borrow();
        let pixel_per_pt = if draft { 1.0f32 } else { 2.0f32 };
        let ppp_for_sync = pixel_per_pt as f64;
        let mut sys_inputs = std::collections::HashMap::new();
        if draft {
            sys_inputs.insert("draft".to_string(), "true".to_string());
        }
        if self.hide_scratch.get() {
            sys_inputs.insert(
                crate::scratch_notes::HIDE_INPUT.to_string(),
                "true".to_string(),
            );
        }
        if self.hide_rubrics.get() {
            sys_inputs.insert(
                crate::scratch_notes::HIDE_RUBRICS_INPUT.to_string(),
                "true".to_string(),
            );
        }
        if let Some((k, v)) = self.cv_data_sys_input() {
            sys_inputs.insert(k, v);
        }
        // The pages around where the reader is now get drawn with the compile,
        // so the preview changes in one step; the rest wait until they're seen.
        let wanted = if self.page_pixbufs.borrow().is_empty() {
            0..1 + DRAW_AHEAD
        } else {
            self.pages_on_screen(DRAW_AHEAD)
        };
        let cancel = Arc::new(AtomicBool::new(false));
        *self.cancel_compile.borrow_mut() = cancel.clone();
        std::thread::spawn(move || {
            let t0 = std::time::Instant::now();
            let result = crate::compiler::compile_for_preview(
                &root,
                &snapshots,
                &sys_inputs,
                bib_path.as_deref(),
            );
            tx.send(match result {
                Ok((warnings, sync)) => {
                    let pages = sync.pages();
                    let sizes = pages
                        .iter()
                        .map(|p| crate::compiler::page_pixel_size(p, pixel_per_pt))
                        .collect();
                    let mut drawn = Vec::new();
                    for (i, page) in pages.iter().enumerate().take(wanted.end).skip(wanted.start) {
                        if cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        drawn.push((i, crate::compiler::preview_page(page, pixel_per_pt)));
                    }
                    let parts = sync.page_parts(&root);
                    CompileResult::Success(
                        sizes,
                        drawn,
                        warnings,
                        t0.elapsed(),
                        Box::new(sync),
                        parts,
                    )
                }
                Err(msg) => CompileResult::Error(msg, t0.elapsed()),
            })
            .ok();
        });

        let rx = Rc::new(rx);
        let pane = self.clone();
        glib::timeout_add_local(Duration::from_millis(50), move || {
            if *gen_rc.borrow() != my_gen {
                // Cancelled. Typst can't be stopped partway through laying out
                // a document, but the worker draws no pages once it sees the
                // cancel, and the result is thrown away. It still counts as
                // running until it ends, so an edit made meanwhile waits for
                // it rather than starting a second compile alongside it.
                pane.spinner.set_spinning(false);
                return match rx.try_recv() {
                    Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
                    _ => {
                        pane.compile_in_flight.set(false);
                        if pane.compile_pending.replace(false) {
                            pane.trigger_compile();
                        }
                        glib::ControlFlow::Break
                    }
                };
            }
            match rx.try_recv() {
                Ok(result) => {
                    pane.spinner.set_spinning(false);
                    pane.cancel_btn.set_visible(false);
                    match result {
                        CompileResult::Success(sizes, drawn, warnings, elapsed, sync, parts) => {
                            *pane.sync.borrow_mut() = Some((*sync, ppp_for_sync));
                            pane.page_parts.set(Some(parts));
                            *pane.selection.borrow_mut() = None;
                            *pane.flash.borrow_mut() = None;
                            pane.load_pages(sizes, drawn);
                            pane.stack.set_visible_child_name("ready");
                            let page_count = pane.page_count();
                            if let Some(f) = pane.on_compile_done.borrow().as_ref() {
                                f(None, warnings);
                            }
                            if let Some(f) = pane.on_compile_time.borrow().as_ref() {
                                f(elapsed.as_millis() as u64, Some(page_count));
                            }
                        }
                        CompileResult::Error(msg, elapsed) => {
                            if pane.page_pixbufs.borrow().is_empty() {
                                pane.error_label.set_label(
                                    "Your preview will appear here once the things marked in the editor are sorted out.",
                                );
                                pane.stack.set_visible_child_name("error");
                            } else {
                                pane.stack.set_visible_child_name("ready");
                            }
                            if let Some(f) = pane.on_compile_done.borrow().as_ref() {
                                f(Some(msg), String::new());
                            }
                            if let Some(f) = pane.on_compile_time.borrow().as_ref() {
                                f(elapsed.as_millis() as u64, None);
                            }
                        }
                    }
                    pane.compile_in_flight.set(false);
                    if pane.compile_pending.replace(false) {
                        pane.trigger_compile();
                    }
                    glib::ControlFlow::Break
                }
                Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(TryRecvError::Disconnected) => {
                    pane.spinner.set_spinning(false);
                    pane.cancel_btn.set_visible(false);
                    pane.compile_in_flight.set(false);
                    if pane.compile_pending.replace(false) {
                        pane.trigger_compile();
                    }
                    glib::ControlFlow::Break
                }
            }
        });
    }

    pub fn refresh_display(&self) {
        self.trigger_compile();
    }

    // ── Internal ──────────────────────────────────────────────────────────────

    /// Lay out a new set of pages: every page's size, with pictures for the
    /// ones drawn already. `Pixbuf::from_bytes` takes the drawn pixels without
    /// copying or decoding them, so this is cheap however long the document.
    fn load_pages(
        &self,
        sizes: Vec<(u32, u32)>,
        drawn: Vec<(usize, crate::compiler::RenderedPage)>,
    ) {
        let is_first = *self.first_load.borrow();

        self.stop_drawing.borrow().store(true, Ordering::Relaxed);
        self.pages_gen.set(self.pages_gen.get().wrapping_add(1));
        let mut pages: Vec<PageImage> = sizes
            .into_iter()
            .map(|(w, h)| PageImage {
                w: w as i32,
                h: h as i32,
                pix: None,
            })
            .collect();
        for (i, p) in drawn {
            if let Some(slot) = pages.get_mut(i) {
                slot.pix = Some(picture_of(p));
            }
        }
        *self.page_pixbufs.borrow_mut() = pages;

        if is_first {
            self.refit_drawing_area_centered(None);
            *self.first_load.borrow_mut() = false;
            if *self.auto_fit.borrow() {
                let pane = self.clone();
                glib::idle_add_local_once(move || {
                    pane.fit_width();
                });
            }
        } else if *self.auto_fit.borrow() {
            // Compute the correct zoom synchronously before the single redraw so
            // there is never an intermediate frame rendered at the old zoom level
            // (which caused the shadow at the bottom of the last page to flicker).
            let scroll_w = self.img_scroll.allocated_width() as f64;
            let pb_w = self
                .page_pixbufs
                .borrow()
                .first()
                .map(|pb| pb.width() as f64)
                .unwrap_or(0.0);
            if pb_w > 0.0 && scroll_w > 16.0 {
                let z = ((scroll_w - 16.0) / pb_w).clamp(0.25, 4.0);
                *self.zoom.borrow_mut() = z;
                if let Some(f) = self.on_zoom_changed.borrow().as_ref() {
                    f(z);
                }
            }
            // Don't restore scroll position by fraction here — recompiles happen on
            // every keystroke, and the document's total height changes as the user
            // types, so a fraction-based restore visibly drifts the viewport even
            // though the user never scrolled. Leaving the adjustment untouched keeps
            // the same pixel offset (GTK clamps it automatically if content shrank).
            self.refit_drawing_area_centered(None);
        } else {
            self.refit_drawing_area_centered(None);
        }

        self.fire_page_changed();
    }

    /// The pages on screen now, widened by `around` either side.
    fn pages_on_screen(&self, around: usize) -> Range<usize> {
        let z = *self.zoom.borrow();
        let heights = scaled_heights(&self.page_heights(), z);
        let adj = self.img_scroll.vadjustment();
        let top = adj.value();
        let bottom = top + adj.page_size().max(1.0);
        pages_between(&heights, PAGE_GAP_PX, top, bottom, around)
    }

    /// Draw, on a worker, the pages on screen and just beside them that have
    /// no picture yet, and let go of pictures far from the screen. Called after
    /// a frame showed a page still blank; it calls itself again when it ends,
    /// in case the reader scrolled on in the meantime.
    fn draw_missing_pages(&self) {
        if self.drawing_pages.get() {
            return;
        }
        let keep = self.pages_on_screen(KEEP_AROUND);
        for (i, page) in self.page_pixbufs.borrow_mut().iter_mut().enumerate() {
            if !keep.contains(&i) {
                page.pix = None;
            }
        }
        let wanted: Vec<usize> = {
            let pages = self.page_pixbufs.borrow();
            self.pages_on_screen(DRAW_AHEAD)
                .filter(|&i| pages.get(i).is_some_and(|p| p.pix.is_none()))
                .collect()
        };
        if wanted.is_empty() {
            return;
        }
        let (todo, ppp) = {
            let sync = self.sync.borrow();
            let Some((map, ppp)) = sync.as_ref() else {
                return;
            };
            let pages = map.pages();
            let todo: Vec<(usize, typst_layout::Page)> = wanted
                .into_iter()
                .filter_map(|i| pages.get(i).map(|p| (i, p.clone())))
                .collect();
            (todo, *ppp as f32)
        };
        let gen = self.pages_gen.get();
        let stop = Arc::new(AtomicBool::new(false));
        *self.stop_drawing.borrow_mut() = stop.clone();
        self.drawing_pages.set(true);
        let (tx, rx) = mpsc::channel::<(usize, crate::compiler::RenderedPage)>();
        std::thread::spawn(move || {
            for (i, page) in todo {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                if tx
                    .send((i, crate::compiler::preview_page(&page, ppp)))
                    .is_err()
                {
                    break;
                }
            }
        });
        let pane = self.clone();
        glib::timeout_add_local(Duration::from_millis(30), move || loop {
            match rx.try_recv() {
                Ok((i, drawn)) => {
                    if pane.pages_gen.get() == gen {
                        if let Some(slot) = pane.page_pixbufs.borrow_mut().get_mut(i) {
                            slot.pix = Some(picture_of(drawn));
                        }
                        pane.drawing_area.queue_draw();
                    }
                }
                Err(TryRecvError::Empty) => return glib::ControlFlow::Continue,
                Err(TryRecvError::Disconnected) => {
                    pane.drawing_pages.set(false);
                    pane.draw_missing_pages();
                    return glib::ControlFlow::Break;
                }
            }
        });
    }

    fn refit_drawing_area_centered(&self, v_frac: Option<f64>) {
        let z = *self.zoom.borrow();
        let pbs = self.page_pixbufs.borrow();
        let mut total_h = 0i32;
        let mut max_w = 0i32;
        for pb in pbs.iter() {
            let w = (pb.width() as f64 * z).round() as i32;
            let h = (pb.height() as f64 * z).round() as i32;
            max_w = max_w.max(w);
            total_h += h + 20;
        }
        drop(pbs);
        self.drawing_area.set_content_width(max_w.max(1));
        self.drawing_area.set_content_height(total_h.max(1));
        self.drawing_area.queue_draw();
        if let Some(frac) = v_frac {
            let scroll = self.img_scroll.clone();
            glib::idle_add_local_once(move || {
                let adj = scroll.vadjustment();
                let range = adj.upper() - adj.lower();
                let page = adj.page_size();
                if range > page {
                    let target = (range * frac - page / 2.0).clamp(adj.lower(), adj.upper() - page);
                    adj.set_value(target);
                }
            });
        }
    }
}

/// Inputs `ensure_pdf_path`/pdftotext need, gathered on the main thread from
/// `PreviewPane`'s `Rc<RefCell<...>>` fields (not `Send`) before handing off
/// to the background thread that does the actual (potentially slow) work.
struct PdfTextInputs {
    root: PathBuf,
    output_dir: PathBuf,
    snapshots: HashMap<PathBuf, String>,
    sys_inputs: HashMap<String, String>,
    bib_path: Option<PathBuf>,
}

fn gather_pdf_text_inputs(pane: &PreviewPane) -> Option<PdfTextInputs> {
    let root = pane.root_file.borrow().clone()?;
    let mut sys_inputs = HashMap::new();
    if let Some((k, v)) = pane.cv_data_sys_input() {
        sys_inputs.insert(k, v);
    }
    Some(PdfTextInputs {
        root,
        output_dir: pane.output_dir(),
        snapshots: pane.buffer_snapshot.borrow().clone(),
        sys_inputs,
        bib_path: pane.bib_path.borrow().clone(),
    })
}

fn ensure_pdf_path(inputs: &PdfTextInputs) -> Option<PathBuf> {
    let stem = inputs.root.file_stem()?.to_str()?.to_string();
    let pdf_path = inputs.output_dir.join(format!("{stem}.pdf"));
    if !pdf_path.exists() {
        let bytes = crate::compiler::compile_to_pdf_bytes(
            &inputs.root,
            &inputs.snapshots,
            &inputs.sys_inputs,
            inputs.bib_path.as_deref(),
        )
        .ok()?;
        std::fs::create_dir_all(&inputs.output_dir).ok()?;
        std::fs::write(&pdf_path, bytes).ok()?;
    }
    Some(pdf_path)
}

/// Runs `ensure_pdf_path` + `pdftotext -layout` on a background thread (this
/// can compile the whole document if the PDF isn't cached yet, which is slow
/// enough on large documents to freeze the UI if run inline) and delivers the
/// extracted page text to `on_done` on the main thread via the same
/// spawn-thread/channel/`timeout_add_local` pattern used by `do_sync`.
pub fn extract_page_text_via_pdftotext_async(
    pane: &PreviewPane,
    page: usize,
    on_done: impl FnOnce(Option<String>) + 'static,
) {
    let Some(inputs) = gather_pdf_text_inputs(pane) else {
        on_done(None);
        return;
    };

    let (tx, rx) = mpsc::sync_channel::<Option<String>>(1);
    std::thread::spawn(move || {
        let result = (|| {
            let pdf_path = ensure_pdf_path(&inputs)?;
            let page_str = (page + 1).to_string();
            let out = crate::git_sync::host_command("pdftotext")
                .args([
                    "-layout",
                    "-f",
                    &page_str,
                    "-l",
                    &page_str,
                    pdf_path.to_str().unwrap_or(""),
                    "-",
                ])
                .output()
                .ok()?;
            if out.status.success() {
                Some(String::from_utf8_lossy(&out.stdout).to_string())
            } else {
                None
            }
        })();
        tx.send(result).ok();
    });

    poll_pdf_text_result(rx, on_done);
}

/// Shared poll loop for the two `*_async` pdftotext extractors above.
fn poll_pdf_text_result(
    rx: mpsc::Receiver<Option<String>>,
    on_done: impl FnOnce(Option<String>) + 'static,
) {
    let rx = Rc::new(rx);
    let on_done = Rc::new(RefCell::new(Some(on_done)));
    glib::timeout_add_local(Duration::from_millis(50), move || match rx.try_recv() {
        Ok(result) => {
            if let Some(f) = on_done.borrow_mut().take() {
                f(result);
            }
            glib::ControlFlow::Break
        }
        Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(TryRecvError::Disconnected) => {
            if let Some(f) = on_done.borrow_mut().take() {
                f(None);
            }
            glib::ControlFlow::Break
        }
    });
}

struct PdfWord {
    x_min: f64,
    y_min: f64,
    x_max: f64,
    y_max: f64,
    text: String,
}

fn unescape_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

/// Runs `pdftotext -bbox` on a background thread and finds the word nearest
/// the given fractional (rel_x, rel_y) click position, delivering it together
/// with its immediate neighbors as a short phrase (specific enough to
/// disambiguate a single common word when searched for in the source buffer)
/// to `on_done` on the main thread. Same async shape as
/// `extract_page_text_via_pdftotext_async` — see its doc comment.
pub fn extract_word_at_position_async(
    pane: &PreviewPane,
    page: usize,
    rel_x: f64,
    rel_y: f64,
    on_done: impl FnOnce(Option<String>) + 'static,
) {
    let Some(inputs) = gather_pdf_text_inputs(pane) else {
        on_done(None);
        return;
    };

    let (tx, rx) = mpsc::sync_channel::<Option<String>>(1);
    std::thread::spawn(move || {
        let result = (|| {
            let pdf_path = ensure_pdf_path(&inputs)?;
            let page_str = (page + 1).to_string();
            let out = crate::git_sync::host_command("pdftotext")
                .args([
                    "-bbox",
                    "-f",
                    &page_str,
                    "-l",
                    &page_str,
                    pdf_path.to_str().unwrap_or(""),
                    "-",
                ])
                .output()
                .ok()?;
            if !out.status.success() {
                return None;
            }
            let xml = String::from_utf8_lossy(&out.stdout);
            word_at_position_from_bbox_xml(&xml, rel_x, rel_y)
        })();
        tx.send(result).ok();
    });

    poll_pdf_text_result(rx, on_done);
}

fn word_at_position_from_bbox_xml(xml: &str, rel_x: f64, rel_y: f64) -> Option<String> {
    let page_re = regex::Regex::new(r#"<page width="([0-9.]+)" height="([0-9.]+)">"#).ok()?;
    let caps = page_re.captures(xml)?;
    let page_w: f64 = caps[1].parse().ok()?;
    let page_h: f64 = caps[2].parse().ok()?;

    let word_re = regex::Regex::new(
        r#"<word xMin="([0-9.]+)" yMin="([0-9.]+)" xMax="([0-9.]+)" yMax="([0-9.]+)">([^<]*)</word>"#,
    ).ok()?;
    let words: Vec<PdfWord> = word_re
        .captures_iter(xml)
        .filter_map(|c| {
            Some(PdfWord {
                x_min: c[1].parse().ok()?,
                y_min: c[2].parse().ok()?,
                x_max: c[3].parse().ok()?,
                y_max: c[4].parse().ok()?,
                text: unescape_xml(&c[5]),
            })
        })
        .filter(|w| !w.text.trim().is_empty())
        .collect();
    if words.is_empty() {
        return None;
    }

    let px = rel_x * page_w;
    let py = rel_y * page_h;
    let target_idx = words
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let da = bbox_distance(a, px, py);
            let db = bbox_distance(b, px, py);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)?;

    let mut phrase_words = Vec::new();
    if target_idx > 0 {
        phrase_words.push(words[target_idx - 1].text.as_str());
    }
    phrase_words.push(words[target_idx].text.as_str());
    if target_idx + 1 < words.len() {
        phrase_words.push(words[target_idx + 1].text.as_str());
    }
    Some(phrase_words.join(" "))
}

fn bbox_distance(w: &PdfWord, px: f64, py: f64) -> f64 {
    let dx = if px < w.x_min {
        w.x_min - px
    } else if px > w.x_max {
        px - w.x_max
    } else {
        0.0
    };
    let dy = if py < w.y_min {
        w.y_min - py
    } else if py > w.y_max {
        py - w.y_max
    } else {
        0.0
    };
    dx * dx + dy * dy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_pages_on_screen_and_beside_them_are_wanted() {
        let heights = [100.0; 10];
        // Pages are 100 px tall with a 20 px gap: page 2 runs 240..340.
        assert_eq!(pages_between(&heights, 20.0, 250.0, 330.0, 0), 2..3);
        assert_eq!(pages_between(&heights, 20.0, 250.0, 470.0, 0), 2..4);
        assert_eq!(pages_between(&heights, 20.0, 250.0, 330.0, 2), 0..5);
        assert_eq!(pages_between(&heights, 20.0, 1100.0, 1300.0, 2), 7..10);
        assert_eq!(pages_between(&heights, 20.0, 0.0, 50.0, 0), 0..1);
    }

    #[test]
    fn the_gap_below_a_page_still_counts_as_that_page() {
        let heights = [100.0; 3];
        assert_eq!(pages_between(&heights, 20.0, 105.0, 115.0, 0), 0..1);
    }

    #[test]
    fn no_pages_wants_nothing() {
        assert_eq!(pages_between(&[], 20.0, 0.0, 500.0, 3), 0..0);
    }

    #[test]
    fn the_top_of_a_page_stays_the_top_of_that_page_at_any_zoom() {
        let before = scaled_heights(&[1000.0, 1000.0], 0.5);
        let a = anchor_for_offset(&before, 520.0).unwrap();
        assert_eq!(a.page, 1);
        assert_eq!(a.gap, 0.0);
        let after = scaled_heights(&[1000.0, 1000.0], 1.0);
        assert_eq!(offset_for_anchor(&after, a), 1020.0);
    }

    #[test]
    fn a_spot_partway_down_a_page_keeps_its_proportion() {
        let before = scaled_heights(&[800.0, 800.0], 0.5);
        // Halfway down page 2: 400 + 20 + 200.
        let a = anchor_for_offset(&before, 620.0).unwrap();
        assert_eq!(a.page, 1);
        assert!((a.frac - 0.5).abs() < 1e-9);
        let after = scaled_heights(&[800.0, 800.0], 2.0);
        assert_eq!(offset_for_anchor(&after, a), 1620.0 + 800.0);
    }

    #[test]
    fn the_gap_between_pages_does_not_scale() {
        let before = scaled_heights(&[1000.0, 1000.0], 1.0);
        let a = anchor_for_offset(&before, 1010.0).unwrap();
        assert_eq!((a.page, a.gap), (0, 10.0));
        let after = scaled_heights(&[1000.0, 1000.0], 0.5);
        assert_eq!(offset_for_anchor(&after, a), 510.0);
    }

    #[test]
    fn the_very_top_stays_the_very_top() {
        let a = anchor_for_offset(&scaled_heights(&[900.0], 0.7), 0.0).unwrap();
        assert_eq!(offset_for_anchor(&scaled_heights(&[900.0], 1.3), a), 0.0);
    }

    #[test]
    fn nothing_to_anchor_in_an_empty_document() {
        assert!(anchor_for_offset(&[], 10.0).is_none());
    }
}
