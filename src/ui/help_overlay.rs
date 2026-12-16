//! "What is this?" — labelled bubbles drawn over the running window.
//!
//! Deliberately not a dimmed tutorial: the program stays fully visible
//! underneath, because the point is to explain the thing you are looking at
//! while you look at it. Each bubble is tied to a real widget and follows it,
//! so nothing goes stale when panels are hidden or the window is resized —
//! anything not on screen simply isn't labelled.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, DrawingArea, Fixed, Label, Orientation};
use libadwaita as adw;
use libadwaita::prelude::AnimationExt;

/// Bubble width tiers. A short annotation ("Menu") in a full-width 232px
/// bubble read as mostly empty card around two words; picking a width from
/// the annotation's own length keeps the shortest ones compact, which also
/// helps a crowded header fit more bubbles before any run out of room (see
/// `place_bubble`'s `None` case). Wide is still the width most annotations
/// (a full sentence or two) actually need.
const BUBBLE_W_NARROW: i32 = 160;
const BUBBLE_W_MEDIUM: i32 = 196;
const BUBBLE_W_WIDE: i32 = 232;
/// Gap between a bubble and the thing it points at.
const GAP: f64 = 14.0;
/// Minimum breathing room kept between two different bubbles. Plain overlap
/// avoidance alone lets bubbles land edge-to-edge with zero gap — in a
/// crowded header that reads as one unreadable merged block, since nothing
/// but a hairline border tells two card-coloured bubbles apart.
const BUBBLE_GAP: f64 = 10.0;
/// Space kept clear at the window edges.
const MARGIN: f64 = 8.0;
/// An anchor at or above this area (width × height, in px²) is a whole panel
/// (editor, preview, outline, …) rather than a small control — shared with
/// `draw`'s existing wash-vs-outline distinction below, and now also with
/// `relayout_inner`'s placement: see `PANEL_SELF_CAPTIONS` there for why.
const PANEL_AREA: f64 = 30_000.0;

struct Target {
    widget: gtk4::Widget,
    bubble: GtkBox,
    /// This target's own bubble width — see the `BUBBLE_W_*` tiers.
    bw: f64,
    /// Where the bubble ended up, in layer coordinates — the draw function
    /// needs it to run the connector to the right edge.
    placed: Cell<Option<(f64, f64, f64, f64)>>,
    /// The widget's own rectangle, or None when it isn't on screen.
    anchor: Cell<Option<(f64, f64, f64, f64)>>,
    /// Whether this bubble is placed inside its own anchor (a whole panel
    /// captioning itself — see `relayout_inner`) rather than beside it.
    /// `draw` skips the connector line/dot for these: a line from a caption
    /// to the panel it's already sitting inside just cuts across the panel's
    /// own content for no reason.
    self_captioned: Cell<bool>,
}

pub struct HelpOverlay {
    /// Wraps the whole window; hand this to `window.set_content`.
    root: gtk4::Overlay,
    /// The layer bubbles and lines are drawn on. Hidden until asked for.
    coach: gtk4::Overlay,
    fixed: Fixed,
    area: DrawingArea,
    targets: Rc<RefCell<Vec<Rc<Target>>>>,
    hint: GtkBox,
    /// Guards against `relayout` re-entering itself: moving/showing a bubble
    /// can synchronously trigger another `connect_resize`/`connect_map`
    /// callback before the current pass over `self.targets` finishes, which
    /// would interleave two different layouts and pin two bubbles to the
    /// same spot. A reentrant call is deferred instead of run inline.
    laying_out: Cell<bool>,
    relayout_pending: Cell<bool>,
    /// Kept alive for their duration — an `adw::TimedAnimation` with nothing
    /// else holding it is dropped (and its animation stopped dead) as soon as
    /// the function that created it returns. Replaced wholesale on every
    /// `show()`, since a fresh entrance is the only time these run.
    entrance_animations: RefCell<Vec<adw::TimedAnimation>>,
    /// Where keyboard focus was before the labels came up, to go back to when
    /// they close without taking the person anywhere.
    focus_before: RefCell<Option<glib::WeakRef<gtk4::Widget>>>,
}

impl HelpOverlay {
    pub fn new(content: &impl IsA<gtk4::Widget>) -> Rc<Self> {
        let root = gtk4::Overlay::new();
        root.set_child(Some(content));

        let area = DrawingArea::new();
        area.set_hexpand(true);
        area.set_vexpand(true);
        // Lines and outlines only; every click belongs to the layer above.
        area.set_can_target(false);

        let fixed = Fixed::new();
        fixed.set_hexpand(true);
        fixed.set_vexpand(true);

        let coach = gtk4::Overlay::new();
        coach.set_child(Some(&area));
        coach.add_overlay(&fixed);
        coach.set_visible(false);

        let hint = hint_pill();
        fixed.put(&hint, 0.0, 0.0);

        root.add_overlay(&coach);

        let this = Rc::new(Self {
            root,
            coach,
            fixed,
            area,
            targets: Rc::new(RefCell::new(Vec::new())),
            hint,
            laying_out: Cell::new(false),
            relayout_pending: Cell::new(false),
            entrance_animations: RefCell::new(Vec::new()),
            focus_before: RefCell::new(None),
        });

        {
            let this_c = this.clone();
            this.area.set_draw_func(move |area, cr, w, h| {
                this_c.draw(area, cr, w as f64, h as f64);
            });
        }

        // A click on a label goes to the control it describes; a click
        // anywhere else closes the labels.
        {
            let this_c = this.clone();
            let click = gtk4::GestureClick::new();
            click.set_button(0);
            click.connect_pressed(move |_, _, x, y| {
                let picked = this_c.coach.pick(x, y, gtk4::PickFlags::DEFAULT);
                match picked.and_then(|w| this_c.target_of(&w)) {
                    Some(target) => this_c.go_to(&target),
                    None => this_c.hide(),
                }
            });
            this.coach.add_controller(click);
        }

        // Re-place everything when the window changes shape, so the bubbles
        // keep pointing at what they describe.
        {
            let this_c = this.clone();
            this.coach.connect_map(move |_| this_c.relayout());
        }
        {
            // The drawing area is the one that reports size changes; the Fixed
            // beside it in the same overlay always gets the same allocation.
            let this_c = this.clone();
            this.area.connect_resize(move |_, _, _| this_c.relayout());
        }

        this
    }

    /// The widget to install as the window's content.
    pub fn widget(&self) -> &gtk4::Overlay {
        &self.root
    }

    /// Labels `widget` with a short name and a sentence about what it does.
    pub fn annotate(&self, widget: &impl IsA<gtk4::Widget>, title: &str, body: &str) {
        self.annotate_inner(widget, None, title, body);
    }

    /// `annotate`, with a symbolic icon shown beside the title — for a target
    /// that already has one of its own (a header button's icon, a panel's own
    /// view-mode icon, …), so the bubble echoes the control rather than
    /// naming it in text alone.
    pub fn annotate_with_icon(
        &self,
        widget: &impl IsA<gtk4::Widget>,
        icon: &str,
        title: &str,
        body: &str,
    ) {
        self.annotate_inner(widget, Some(icon), title, body);
    }

    fn annotate_inner(
        &self,
        widget: &impl IsA<gtk4::Widget>,
        icon: Option<&str>,
        title: &str,
        body: &str,
    ) {
        let bw = bubble_width_for(title, body);
        let bubble = bubble_widget(icon, title, body);
        bubble.set_size_request(bw, -1);
        bubble.set_visible(false);
        self.fixed.put(&bubble, 0.0, 0.0);
        let target = Rc::new(Target {
            widget: widget.clone().upcast(),
            bubble: bubble.clone(),
            bw: bw as f64,
            placed: Cell::new(None),
            anchor: Cell::new(None),
            self_captioned: Cell::new(false),
        });
        // Enter or Space on a label goes to its control.
        let keys = gtk4::EventControllerKey::new();
        let weak = Rc::downgrade(&target);
        let coach = self.coach.downgrade();
        keys.connect_key_pressed(move |_, key, _, _| {
            use gtk4::gdk::Key;
            if !matches!(key, Key::Return | Key::KP_Enter | Key::space) {
                return glib::Propagation::Proceed;
            }
            if let (Some(target), Some(coach)) = (weak.upgrade(), coach.upgrade()) {
                coach.set_visible(false);
                focus_control(&target.widget);
            }
            glib::Propagation::Stop
        });
        bubble.add_controller(keys);
        self.targets.borrow_mut().push(target);
    }

    /// The label `widget` is part of, if any.
    fn target_of(&self, widget: &gtk4::Widget) -> Option<Rc<Target>> {
        let mut at = Some(widget.clone());
        while let Some(w) = at {
            if let Some(t) = self
                .targets
                .borrow()
                .iter()
                .find(|t| t.bubble.upcast_ref::<gtk4::Widget>() == &w)
            {
                return Some(t.clone());
            }
            at = w.parent();
        }
        None
    }

    /// Closes the labels and puts keyboard focus on the control `target`
    /// describes.
    fn go_to(&self, target: &Target) {
        self.coach.set_visible(false);
        self.focus_before.borrow_mut().take();
        focus_control(&target.widget);
    }

    pub fn is_shown(&self) -> bool {
        self.coach.is_visible()
    }

    pub fn show(self: &Rc<Self>) {
        *self.focus_before.borrow_mut() = self
            .root
            .root()
            .and_then(|r| r.focus())
            .map(|w| w.downgrade());
        self.coach.set_visible(true);
        // Laying out here would measure a layer GTK hasn't allocated yet —
        // every bubble would be placed against a zero-sized window and stay
        // invisible. The idle callback runs after the layout pass, when the
        // widgets it has to point at actually have positions.
        let this = self.clone();
        glib::idle_add_local_once(move || {
            this.relayout();
            this.animate_entrance();
            this.focus_first_label(20);
        });
    }

    /// Puts keyboard focus on the label nearest the top left, so Tab moves
    /// from label to label and a screen reader starts reading at once. While
    /// the window is still being sized no label has a place yet, so it tries
    /// again shortly, a few times.
    fn focus_first_label(self: &Rc<Self>, tries_left: u32) {
        if !self.is_shown() {
            return;
        }
        let first = self
            .targets
            .borrow()
            .iter()
            .filter_map(|t| t.placed.get().map(|p| (p, t.bubble.clone())))
            .min_by(|a, b| {
                (a.0 .1, a.0 .0)
                    .partial_cmp(&(b.0 .1, b.0 .0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(_, bubble)| bubble);
        match first {
            Some(bubble) => {
                bubble.grab_focus();
                crate::ui::a11y::announce(
                    &self.root,
                    "Labels shown. Tab moves between them, Enter goes to the control, Escape closes.",
                );
            }
            None if tries_left > 0 => {
                let this = self.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(50), move || {
                    this.relayout();
                    this.focus_first_label(tries_left - 1);
                });
            }
            None => {}
        }
    }

    /// Fades each placed bubble in with a short stagger, so a busy window's
    /// worth of them arrives as a wave rather than all snapping into view at
    /// once. Runs once per `show()`, not on every later `relayout()` (a
    /// resize while the overlay is already open should just move bubbles,
    /// not replay their entrance).
    fn animate_entrance(&self) {
        let mut animations = self.entrance_animations.borrow_mut();
        animations.clear();

        let mut visible = self
            .targets
            .borrow()
            .iter()
            .filter(|t| t.placed.get().is_some())
            .cloned()
            .collect::<Vec<_>>();
        // Left-to-right, top-to-bottom reads as one wave rather than the
        // arbitrary order targets were annotated in.
        visible.sort_by(|a, b| {
            let pa = a.placed.get().unwrap_or_default();
            let pb = b.placed.get().unwrap_or_default();
            (pa.1, pa.0)
                .partial_cmp(&(pb.1, pb.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        const STEP_MS: u32 = 28;
        const FADE_MS: u32 = 160;
        for (i, target) in visible.iter().enumerate() {
            let bubble = target.bubble.clone();
            bubble.set_opacity(0.0);
            let target_prop = adw::PropertyAnimationTarget::new(&bubble, "opacity");
            let anim = adw::TimedAnimation::new(&bubble, 0.0, 1.0, FADE_MS, target_prop);
            anim.set_easing(adw::Easing::EaseOutCubic);
            let anim_c = anim.clone();
            glib::timeout_add_local_once(Duration::from_millis((i as u32 * STEP_MS) as u64), {
                move || anim_c.play()
            });
            animations.push(anim);
        }

        self.hint.set_opacity(0.0);
        let target_prop = adw::PropertyAnimationTarget::new(&self.hint, "opacity");
        let anim = adw::TimedAnimation::new(&self.hint, 0.0, 1.0, FADE_MS, target_prop);
        anim.set_easing(adw::Easing::EaseOutCubic);
        anim.play();
        animations.push(anim);
    }

    pub fn hide(&self) {
        if !self.coach.is_visible() {
            return;
        }
        self.coach.set_visible(false);
        if let Some(widget) = self
            .focus_before
            .borrow_mut()
            .take()
            .and_then(|w| w.upgrade())
        {
            widget.grab_focus();
        }
    }

    pub fn toggle(self: &Rc<Self>) {
        if self.is_shown() {
            self.hide();
        } else {
            self.show();
        }
    }

    /// Works out where every bubble goes, then asks for a redraw.
    fn relayout(&self) {
        if self.laying_out.get() {
            self.relayout_pending.set(true);
            return;
        }
        self.laying_out.set(true);
        self.relayout_inner();
        self.laying_out.set(false);
        if self.relayout_pending.take() {
            self.relayout();
        }
    }

    fn relayout_inner(&self) {
        // Geometry comes from the drawing area, not the Fixed beside it: an
        // Overlay gives a Fixed no allocation of its own (it measures zero,
        // since its children are positioned rather than packed), so asking the
        // Fixed how big it is answers 0x0 and every bubble lands off-window.
        // The size request keeps the Fixed's own coordinate space aligned with
        // the area it is layered over.
        let width = self.area.width() as f64;
        let height = self.area.height() as f64;
        if width <= 1.0 || height <= 1.0 {
            return;
        }
        if self.fixed.width_request() != self.area.width()
            || self.fixed.height_request() != self.area.height()
        {
            self.fixed
                .set_size_request(self.area.width(), self.area.height());
        }

        // The hint sits at the bottom centre, out of the way of the header
        // where most of the controls — and so most of the bubbles — are.
        let (_, hint_w, _, _) = self.hint.measure(Orientation::Horizontal, -1);
        let (_, hint_h, _, _) = self.hint.measure(Orientation::Vertical, hint_w);
        self.fixed.move_(
            &self.hint,
            ((width - hint_w as f64) / 2.0).max(MARGIN),
            height - hint_h as f64 - MARGIN * 2.0,
        );

        // Every bubble is made visible before any of them is measured: GTK
        // reports a hidden widget's size as zero, so measuring first produced
        // zero-height rectangles, no two of which ever appeared to overlap —
        // and a dozen bubbles piled up on the same spot. Ones with nothing to
        // point at are hidden again as they're found.
        for target in self.targets.borrow().iter() {
            target.bubble.set_visible(true);
        }

        // Two passes. The first just resolves every target's own highlighted
        // rectangle; the second places bubbles knowing all of them up front.
        // A single combined pass — placing each bubble as its anchor was
        // found, the same way `placed` already accumulates bubbles — let an
        // early bubble land squarely on a *later* target's anchor, since that
        // anchor didn't exist yet as far as the placer knew. With a toolbar's
        // worth of adjacent controls (the common case this overlay exists
        // for), that reliably put a bubble on top of the very control next to
        // the one it was labelling.
        for target in self.targets.borrow().iter() {
            let bounds = if target.widget.is_visible() && target.widget.is_mapped() {
                target.widget.compute_bounds(&self.area)
            } else {
                None
            };
            let Some(rect) = bounds else {
                target.anchor.set(None);
                target.placed.set(None);
                target.bubble.set_visible(false);
                continue;
            };
            let (rx, ry, rw, rh) = (
                rect.x() as f64,
                rect.y() as f64,
                rect.width() as f64,
                rect.height() as f64,
            );
            // A widget scrolled out of view still has bounds — they just fall
            // outside the window. Labelling those would point at nothing.
            if rw < 1.0 || rh < 1.0 || rx > width || ry > height || rx + rw < 0.0 || ry + rh < 0.0 {
                target.anchor.set(None);
                target.placed.set(None);
                target.bubble.set_visible(false);
                continue;
            }
            target.anchor.set(Some((rx, ry, rw, rh)));
        }

        // Every anchor is an obstacle from the start, alongside the hint pill —
        // a bubble beside/above/below its own anchor never touches that anchor
        // (the candidate positions in `place_bubble` are constructed strictly
        // outside it), so including it here is a no-op for that one case and
        // the fix for every other target's anchor.
        let mut placed: Vec<(f64, f64, f64, f64)> = vec![(
            (width - hint_w as f64) / 2.0,
            height - hint_h as f64 - MARGIN * 2.0,
            hint_w as f64,
            hint_h as f64,
        )];
        // Only small controls are obstacles. Whole panels caption themselves
        // in their own corner (below), so the rest of a panel's area is free
        // for other bubbles: blocking it too left nothing but the sidebar's
        // scraps, and every header button's bubble got stacked there with a
        // long line snaking across the editor back to its button.
        placed.extend(
            self.targets
                .borrow()
                .iter()
                .filter_map(|t| t.anchor.get())
                .filter(|a| a.2 * a.3 < PANEL_AREA),
        );

        // Panels first, so their in-corner captions are already obstacles by
        // the time small controls go looking for free space over them.
        let targets = self.targets.borrow();
        let mut order: Vec<&Rc<Target>> = targets.iter().collect();
        order.sort_by_key(|t| !t.anchor.get().is_some_and(|a| a.2 * a.3 >= PANEL_AREA));

        for target in order {
            let Some(anchor) = target.anchor.get() else {
                continue;
            };

            let bw_i32 = target.bw as i32;
            let (_, bh, _, _) = target.bubble.measure(Orientation::Vertical, bw_i32);
            let bw = target.bw;
            let bh = bh as f64;

            // Whole panels (editor, preview, outline, citations, …) caption
            // themselves in their own top-left corner instead of competing
            // with small header controls for external space via the same
            // `place_bubble`/`sweep` pass. Found live on a real document:
            // half a dozen panels and header buttons all reach for the
            // *same* scraps of free window space, and since panels are
            // annotated first, they greedily claimed literally all of it —
            // every header button then reported no room and went unbubbled,
            // which is a far worse outcome than a panel's caption sitting a
            // few pixels inside its own edge. A panel is also the one target
            // that least needs a connector line: it's already obvious which
            // control a caption inside its own border is about.
            // Only when the caption actually fits inside, though: the status bar
            // is wide enough to count as a panel but far too short to hold
            // one, and self-captioning it pushed its bubble off the window.
            let fits_inside = anchor.2 >= bw + MARGIN * 2.0 && anchor.3 >= bh + MARGIN * 2.0;
            let (spot, is_self_captioned) = if anchor.2 * anchor.3 >= PANEL_AREA && fits_inside {
                (Some((anchor.0 + MARGIN, anchor.1 + MARGIN)), true)
            } else {
                (place_bubble(anchor, bw, bh, width, height, &placed), false)
            };
            let Some(spot) = spot else {
                // Genuinely no room left anywhere — leave this target
                // unlabelled this time rather than force an overlapping spot.
                // The highlighted-anchor outline (drawn in `draw`) still
                // needs a `placed` bubble rect to skip cleanly, so this
                // target's `anchor`/`placed` are both cleared together.
                target.anchor.set(None);
                target.placed.set(None);
                target.bubble.set_visible(false);
                continue;
            };
            placed.push((spot.0, spot.1, bw, bh));
            target.placed.set(Some((spot.0, spot.1, bw, bh)));
            target.self_captioned.set(is_self_captioned);
            target.bubble.set_visible(true);
            self.fixed.move_(&target.bubble, spot.0, spot.1);
        }

        self.area.queue_draw();
    }

    fn draw(&self, area: &DrawingArea, cr: &gtk4::cairo::Context, _w: f64, _h: f64) {
        let accent = super::theme::rgb(area, "accent_color").unwrap_or((0.21, 0.52, 0.89));

        for target in self.targets.borrow().iter() {
            let (Some(anchor), Some(bubble)) = (target.anchor.get(), target.placed.get()) else {
                continue;
            };

            // Small controls get a light wash so the eye finds them; whole
            // panels get an outline only. Tinting those washed the entire
            // window blue and buried the thing the overlay exists to explain.
            rounded_rect(cr, anchor.0, anchor.1, anchor.2, anchor.3, 6.0);
            if anchor.2 * anchor.3 < PANEL_AREA {
                cr.set_source_rgba(accent.0, accent.1, accent.2, 0.14);
                let _ = cr.fill_preserve();
            }
            cr.set_source_rgba(accent.0, accent.1, accent.2, 0.9);
            cr.set_line_width(2.0);
            let _ = cr.stroke();

            if target.self_captioned.get() {
                continue;
            }
            let (from, to, is_horizontal) = connector(bubble, anchor);
            draw_connector(cr, from, to, is_horizontal, accent);
        }
    }
}

/// Chooses where a bubble goes for a target rectangle: beside it if there's
/// room, otherwise above or below, then nudged clear of bubbles already
/// placed. Returns the bubble's top-left corner, or `None` when the window
/// is genuinely too crowded to fit it anywhere without overlapping something
/// — real documents commonly give the editor and preview panels each a
/// giant anchor rectangle covering most of the window, which can leave a
/// dozen header-button targets competing for a header strip only tall enough
/// for one row of bubbles; once that row is full there is nowhere left. A
/// bubble that isn't shown at all reads better than one silently pinned on
/// top of another — see `HelpOverlay::relayout_inner`, which hides that
/// target's bubble on `None` rather than force a spot.
pub(crate) fn place_bubble(
    anchor: (f64, f64, f64, f64),
    bw: f64,
    bh: f64,
    width: f64,
    height: f64,
    placed: &[(f64, f64, f64, f64)],
) -> Option<(f64, f64)> {
    let (ax, ay, aw, ah) = anchor;
    let centre_y = (ay + ah / 2.0 - bh / 2.0).clamp(MARGIN, (height - bh - MARGIN).max(MARGIN));
    let centre_x = (ax + aw / 2.0 - bw / 2.0).clamp(MARGIN, (width - bw - MARGIN).max(MARGIN));

    let candidates = [
        (ax + aw + GAP, centre_y), // right
        (ax - bw - GAP, centre_y), // left
        (centre_x, ay + ah + GAP), // below
        (centre_x, ay - bh - GAP), // above
    ];

    for (cx, cy) in candidates {
        if cx < MARGIN || cy < MARGIN || cx + bw > width - MARGIN || cy + bh > height - MARGIN {
            continue;
        }
        if placed
            .iter()
            .any(|p| overlaps_with_gap(*p, (cx, cy, bw, bh), BUBBLE_GAP))
        {
            continue;
        }
        return Some((cx, cy));
    }

    // Nothing fitted beside the target — which is the normal case for a row of
    // header buttons, where a dozen bubbles compete for the same strip of
    // window. Sweep the whole layer and take the free spot nearest the target:
    // a bubble further away joined by a longer line still reads, where two
    // bubbles on top of each other read as neither. Tried first with the
    // usual breathing room, then — only if the layer is crowded enough that
    // even that fails — with plain no-touching overlap avoidance, so a busy
    // window still never pins two bubbles to the same spot even though it
    // gives up the gap between them.
    if let Some(spot) = sweep(anchor, bw, bh, width, height, placed, BUBBLE_GAP) {
        return Some(spot);
    }
    if let Some(spot) = sweep(anchor, bw, bh, width, height, placed, 0.0) {
        return Some(spot);
    }
    // The window is genuinely full — no gap-free rectangle exists anywhere,
    // not even touching. `centre_x, centre_y` used to be returned here
    // unconditionally: a bubble placed there ignores every obstacle, so it
    // reliably landed on top of whatever was already occupying that exact
    // spot — usually the previous target's own bubble, since both compete
    // for the same crowded area. Leaving the target unlabelled this time is
    // the honest outcome, not a bug to route around.
    None
}

/// Scans the whole layer on a coarse grid for the free `bw`×`bh` spot nearest
/// `anchor`'s centre, keeping `gap` clear of every already-placed bubble.
fn sweep(
    anchor: (f64, f64, f64, f64),
    bw: f64,
    bh: f64,
    width: f64,
    height: f64,
    placed: &[(f64, f64, f64, f64)],
    gap: f64,
) -> Option<(f64, f64)> {
    let (ax, ay, aw, ah) = anchor;
    let step = 12.0;
    let (acx, acy) = (ax + aw / 2.0, ay + ah / 2.0);
    let mut best: Option<(f64, f64, f64)> = None;
    let mut y = MARGIN;
    while y + bh <= height - MARGIN {
        let mut x = MARGIN;
        while x + bw <= width - MARGIN {
            if !placed
                .iter()
                .any(|p| overlaps_with_gap(*p, (x, y, bw, bh), gap))
            {
                let d = (x + bw / 2.0 - acx).powi(2) + (y + bh / 2.0 - acy).powi(2);
                if best.is_none_or(|b| d < b.2) {
                    best = Some((x, y, d));
                }
            }
            x += step;
        }
        y += step;
    }
    best.map(|(x, y, _)| (x, y))
}

fn overlaps(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// `overlaps`, but treating `b` as if it were `gap` pixels bigger on every
/// side — so two bubbles are rejected as soon as they'd sit closer than
/// `gap` apart, not just when they'd actually touch.
fn overlaps_with_gap(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64), gap: f64) -> bool {
    overlaps(a, (b.0 - gap, b.1 - gap, b.2 + gap * 2.0, b.3 + gap * 2.0))
}

/// The two ends of the line joining a bubble to its target — from the bubble
/// edge facing the target, to the nearest point on the target's edge — plus
/// whether that's a left/right exit (`true`) or an above/below one (`false`).
/// The third value tells `draw_connector` which axis to bow the curve along.
pub(crate) fn connector(
    bubble: (f64, f64, f64, f64),
    anchor: (f64, f64, f64, f64),
) -> ((f64, f64), (f64, f64), bool) {
    let (bx, by, bw, bh) = bubble;
    let (ax, ay, aw, ah) = anchor;
    let (bcx, bcy) = (bx + bw / 2.0, by + bh / 2.0);
    let (acx, acy) = (ax + aw / 2.0, ay + ah / 2.0);

    // Which side of the bubble the target lies on. Both ends of the line are
    // derived from this one decision: deciding them separately let the line
    // leave the bubble's top edge and then aim at the target's side, crossing
    // the control it was meant to point at.
    enum Side {
        Right,
        Left,
        Below,
        Above,
    }
    let side = if acx > bx + bw {
        Side::Right
    } else if acx < bx {
        Side::Left
    } else if acy > by + bh {
        Side::Below
    } else {
        Side::Above
    };

    match side {
        Side::Right => ((bx + bw, bcy), (ax, acy.clamp(ay, ay + ah)), true),
        Side::Left => ((bx, bcy), (ax + aw, acy.clamp(ay, ay + ah)), true),
        Side::Below => ((bcx, by + bh), (acx.clamp(ax, ax + aw), ay), false),
        Side::Above => ((bcx, by), (acx.clamp(ax, ax + aw), ay + ah), false),
    }
}

/// Draws the curved line from a bubble to its target, plus the small dot at
/// the target end. A gentle S-curve (a cubic Bezier bowed along whichever
/// axis the connector primarily travels) reads as considered where the
/// straight ruled line it replaces read as a technical diagram callout.
pub(crate) fn draw_connector(
    cr: &gtk4::cairo::Context,
    from: (f64, f64),
    to: (f64, f64),
    is_horizontal: bool,
    color: (f64, f64, f64),
) {
    cr.set_source_rgba(color.0, color.1, color.2, 0.75);
    cr.set_line_width(2.0);
    cr.move_to(from.0, from.1);
    if is_horizontal {
        let midx = from.0 + (to.0 - from.0) / 2.0;
        cr.curve_to(midx, from.1, midx, to.1, to.0, to.1);
    } else {
        let midy = from.1 + (to.1 - from.1) / 2.0;
        cr.curve_to(from.0, midy, to.0, midy, to.0, to.1);
    }
    let _ = cr.stroke();

    cr.set_source_rgba(color.0, color.1, color.2, 0.95);
    cr.arc(to.0, to.1, 3.0, 0.0, std::f64::consts::TAU);
    let _ = cr.fill();
}

pub(crate) fn rounded_rect(cr: &gtk4::cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -std::f64::consts::FRAC_PI_2, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, std::f64::consts::FRAC_PI_2);
    cr.arc(
        x + r,
        y + h - r,
        r,
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
    );
    cr.arc(
        x + r,
        y + r,
        r,
        std::f64::consts::PI,
        1.5 * std::f64::consts::PI,
    );
    cr.close_path();
}

/// Picks a bubble width from the annotation's own length — see the
/// `BUBBLE_W_*` constants' doc comment.
fn bubble_width_for(title: &str, body: &str) -> i32 {
    let len = title.chars().count() + body.chars().count();
    if len <= 50 {
        BUBBLE_W_NARROW
    } else if len <= 90 {
        BUBBLE_W_MEDIUM
    } else {
        BUBBLE_W_WIDE
    }
}

/// Focuses `widget`, or the first thing inside it that takes focus (a
/// panel's list or text, say).
fn focus_control(widget: &gtk4::Widget) {
    if !(widget.is_focusable() && widget.grab_focus()) {
        widget.child_focus(gtk4::DirectionType::TabForward);
    }
}

fn bubble_widget(icon: Option<&str>, title: &str, body: &str) -> GtkBox {
    // A button to assistive technology, since Enter on it goes to the
    // control it describes; Tab stops on it.
    let b = GtkBox::builder()
        .orientation(Orientation::Vertical)
        .spacing(2)
        .accessible_role(gtk4::AccessibleRole::Button)
        .focusable(true)
        .build();
    b.update_property(&[
        gtk4::accessible::Property::Label(title),
        gtk4::accessible::Property::Description(body),
    ]);
    b.add_css_class("help-bubble");
    b.set_halign(Align::Start);
    b.set_valign(Align::Start);

    let title_row = GtkBox::new(Orientation::Horizontal, 6);
    if let Some(name) = icon {
        let img = gtk4::Image::from_icon_name(name);
        img.add_css_class("help-bubble-icon");
        img.set_pixel_size(15);
        img.set_valign(Align::Start);
        // A hair of top margin lines the icon's optical centre up with the
        // title's cap-height rather than its full line box.
        img.set_margin_top(1);
        title_row.append(&img);
    }
    let title_lbl = Label::new(Some(title));
    title_lbl.set_xalign(0.0);
    title_lbl.set_wrap(true);
    title_lbl.set_hexpand(true);
    title_lbl.add_css_class("help-bubble-title");
    title_row.append(&title_lbl);
    b.append(&title_row);

    let body_lbl = Label::new(Some(body));
    body_lbl.set_xalign(0.0);
    body_lbl.set_wrap(true);
    body_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    body_lbl.add_css_class("help-bubble-body");
    b.append(&body_lbl);

    b
}

fn hint_pill() -> GtkBox {
    let b = GtkBox::new(Orientation::Horizontal, 0);
    b.add_css_class("help-hint");
    b.set_halign(Align::Start);
    b.set_valign(Align::Start);
    let lbl = Label::new(Some(crate::keybindings::shown(
        "What things do — Tab moves between labels, Enter or a click goes to the control, {help_overlay} or Esc closes",
    )));
    b.append(&lbl);
    b
}

/// The widgets the window labels. Passed as one struct rather than fifteen
/// arguments so adding a label is a one-line change at both ends.
pub struct AnnotationTargets<'a> {
    pub sidebar_btn: &'a gtk4::Button,
    pub file_title_widget: &'a libadwaita::WindowTitle,
    pub style_btn: &'a gtk4::Button,
    pub sync_btn: &'a gtk4::Button,
    pub library_btn: &'a gtk4::Button,
    pub preview_label: &'a Label,
    pub menu_btn: &'a gtk4::MenuButton,
    pub compile_btn: &'a gtk4::Button,
    /// The preview's ⋯ menu, which holds when the preview updates.
    pub preview_options: &'a gtk4::MenuButton,
    pub outline: &'a GtkBox,
    pub citations: &'a GtkBox,
    pub editor: &'a GtkBox,
    pub preview: &'a GtkBox,
    pub status_bar: &'a GtkBox,
}

/// Written for someone who has never used a Typst editor: what the thing is
/// for, in one sentence, without naming a concept the sentence doesn't
/// explain. Order matters — bubbles are placed in sequence, so the ones that
/// matter most claim the best space.
pub fn annotate_window(overlay: &HelpOverlay, t: &AnnotationTargets) {
    overlay.annotate(
        t.editor,
        "Your document",
        "Type here. The text is plain, and the formatting comes from the buttons above and the settings in Template.",
    );
    overlay.annotate(
        t.preview,
        "The finished page",
        "How your document will look when printed or shared. It re-draws itself as you type.",
    );
    overlay.annotate_with_icon(
        t.outline,
        "view-list-symbolic",
        "Outline",
        "Every heading in the document. Click one to jump straight to it.",
    );
    overlay.annotate_with_icon(
        t.citations,
        "user-bookmarks-symbolic",
        "Citations",
        "Sources from your bibliography file. Double-click one to cite it where the cursor is.",
    );
    overlay.annotate_with_icon(
        t.file_title_widget,
        "text-x-generic-symbolic",
        "The open document",
        "The name of what you're editing. Click it to open something else or start a new one.",
    );
    overlay.annotate_with_icon(
        t.style_btn,
        "document-edit-symbolic",
        "Style",
        "The citation and heading style. Document template… at the end of its menu sets the title, author, margins and fonts.",
    );
    overlay.annotate_with_icon(
        t.sync_btn,
        "mail-send-receive-symbolic",
        "Save & back up",
        crate::keybindings::shown("Saves everything and sends it to your backup, so it survives losing this computer. {git_sync} — plain {save} saves to disk without backing up."),
    );
    overlay.annotate_with_icon(
        // The actual "Compile now" icon button — not the local `compile_btn`
        // passed here, which is really the Show or hide the preview button and is
        // already covered by `t.preview_label` below (its own child, so its
        // bounds sit inside the same clickable area). That mismatch meant
        // this bubble's "Re-draw the page" text — clearly recompile, not
        // toggle-preview, wording — sat on a redundant target while the real
        // recompile button went unlabelled. See the caller: it now passes
        // `recompile_header_btn` for this field, whose own icon
        // ("view-refresh-symbolic") this bubble reuses.
        t.compile_btn,
        "view-refresh-symbolic",
        "Re-draw the page",
        "Builds the preview again. Normally it happens on its own; this is for when you want it now.",
    );
    overlay.annotate(
        t.preview_options,
        "Preview options",
        "When the page re-draws (by itself as you type, or when you ask), the cheatsheet, and more.",
    );
    overlay.annotate_with_icon(
        t.preview_label,
        "view-reveal-symbolic",
        "Preview",
        "Hides or shows the finished page, giving the whole window to your writing.",
    );
    overlay.annotate_with_icon(
        t.library_btn,
        "folder-documents-symbolic",
        "Library",
        "Every document Zerkalo knows about, with the newest first. Ctrl+L.",
    );
    overlay.annotate_with_icon(
        t.sidebar_btn,
        "sidebar-show-symbolic",
        "Side panels",
        "Hides or shows the outline and citations panels.",
    );
    overlay.annotate_with_icon(
        t.menu_btn,
        "open-menu-symbolic",
        "Menu",
        "Everything else: new documents, import, export, print, settings and help.",
    );
    overlay.annotate(
        t.status_bar,
        "Status bar",
        "Where you are in the document, how many words you've written, and switches for the modes below the writing area.",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_width_for_shrinks_for_short_annotations() {
        assert_eq!(
            bubble_width_for("Menu", "Everything else."),
            BUBBLE_W_NARROW
        );
        assert_eq!(
            bubble_width_for(
                "Library",
                "Every document Zerkalo knows about, with the newest first. Ctrl+L."
            ),
            BUBBLE_W_MEDIUM
        );
        assert_eq!(
            bubble_width_for(
                "Save & back up",
                "Saves everything and sends it to your backup, so it survives losing this computer. Ctrl+Shift+S — plain Ctrl+S saves to disk without backing up.",
            ),
            BUBBLE_W_WIDE
        );
    }

    #[test]
    fn a_bubble_goes_beside_its_target_when_there_is_room() {
        let placed = place_bubble((300.0, 300.0, 40.0, 20.0), 200.0, 60.0, 1000.0, 800.0, &[])
            .expect("plenty of room");
        assert_eq!(placed.0, 300.0 + 40.0 + GAP, "should sit to the right");
    }

    #[test]
    fn a_bubble_never_leaves_the_window() {
        // A control hard against the right edge: the bubble must come inside,
        // not hang off where it can't be read.
        let (x, y) = place_bubble((960.0, 10.0, 30.0, 20.0), 200.0, 60.0, 1000.0, 800.0, &[])
            .expect("plenty of room");
        assert!(x >= MARGIN, "x={x} is off the left edge");
        assert!(
            x + 200.0 <= 1000.0 - MARGIN + 0.01,
            "x={x} runs off the right edge"
        );
        assert!(y >= MARGIN, "y={y} is above the top edge");
        assert!(
            y + 60.0 <= 800.0 - MARGIN + 0.01,
            "y={y} runs off the bottom"
        );
    }

    #[test]
    fn two_targets_in_the_same_place_do_not_stack_their_bubbles() {
        let first = place_bubble((300.0, 300.0, 40.0, 20.0), 200.0, 60.0, 1000.0, 800.0, &[])
            .expect("plenty of room");
        let occupied = [(first.0, first.1, 200.0, 60.0)];
        let second = place_bubble(
            (300.0, 300.0, 40.0, 20.0),
            200.0,
            60.0,
            1000.0,
            800.0,
            &occupied,
        )
        .expect("plenty of room");
        assert!(
            !overlaps(
                (first.0, first.1, 200.0, 60.0),
                (second.0, second.1, 200.0, 60.0)
            ),
            "bubbles overlap: {first:?} and {second:?}"
        );
    }

    #[test]
    fn a_bubble_never_lands_on_a_different_targets_anchor() {
        // A toolbar's worth of adjacent controls — the case that actually
        // matters here (a row of header buttons), reproduced with anchors
        // pre-seeded into `placed` the way relayout_inner's first pass now
        // does, before any bubble in the row was placed.
        let anchors: Vec<(f64, f64, f64, f64)> = (0..6)
            .map(|i| (20.0 + i as f64 * 40.0, 10.0, 30.0, 24.0))
            .collect();

        let mut placed = anchors.clone();
        let mut bubbles = Vec::new();
        for anchor in &anchors {
            let spot = place_bubble(*anchor, 200.0, 60.0, 1000.0, 800.0, &placed)
                .expect("six small anchors in a 1000-wide window leave plenty of room");
            placed.push((spot.0, spot.1, 200.0, 60.0));
            bubbles.push(spot);
        }

        for (bx, by) in &bubbles {
            let bubble = (*bx, *by, 200.0, 60.0);
            for anchor in &anchors {
                assert!(
                    !overlaps(bubble, *anchor),
                    "bubble {bubble:?} overlaps a neighbouring anchor {anchor:?}"
                );
            }
        }
    }

    #[test]
    fn the_connector_leaves_the_bubble_on_the_side_facing_its_target() {
        // Bubble to the left of the target: the line must start on the
        // bubble's right edge, or it crosses the bubble to get out.
        let (from, to, is_horizontal) =
            connector((100.0, 100.0, 200.0, 60.0), (400.0, 110.0, 40.0, 20.0));
        assert_eq!(from.0, 300.0, "should leave from the right edge");
        assert_eq!(to.0, 400.0, "should stop at the target's near edge");
        assert!(
            is_horizontal,
            "a right-side exit bows the curve horizontally"
        );
    }

    #[test]
    fn the_connector_stops_at_the_targets_edge_from_below() {
        let (from, to, is_horizontal) =
            connector((100.0, 300.0, 200.0, 60.0), (150.0, 100.0, 40.0, 20.0));
        assert_eq!(from.1, 300.0, "should leave from the bubble's top edge");
        assert_eq!(to.1, 120.0, "should stop at the target's bottom edge");
        assert!(!is_horizontal, "an above exit bows the curve vertically");
    }

    #[test]
    fn overlap_detection_ignores_rectangles_that_merely_touch() {
        assert!(!overlaps((0.0, 0.0, 10.0, 10.0), (10.0, 0.0, 10.0, 10.0)));
        assert!(overlaps((0.0, 0.0, 10.0, 10.0), (9.0, 0.0, 10.0, 10.0)));
    }

    #[test]
    fn a_window_with_no_room_left_reports_none_instead_of_forcing_an_overlap() {
        // The actual bug, reproduced at the scale that triggered it: two big
        // content-panel anchors (editor, preview) tile almost the entire
        // window, and a run of small header-button anchors and their own
        // already-placed bubbles fill the one strip of room that's left —
        // matching a real project window (long title, sidebar, several
        // header controls) captured live via HelpOverlay's own debug output.
        // `place_bubble` used to fall back to an unchecked centre position
        // once both `sweep` passes failed here, silently landing squarely on
        // top of a bubble placed one target earlier — this pins that it
        // reports no room instead.
        let editor = (362.0, 92.0, 796.0, 953.0);
        let preview = (1159.0, 47.0, 831.0, 954.0);
        let status_bar = (0.0, 1046.0, 1990.0, 24.0);
        let mut placed: Vec<(f64, f64, f64, f64)> = vec![editor, preview, status_bar];
        // A tightly packed header row of small anchors, each already given a
        // bubble — the exact shape that left no free spot for the next one.
        for i in 0..8 {
            let anchor = (
                1600.0 + i as f64 * 40.0,
                6.0 + (i % 2) as f64 * 3.0,
                36.0,
                30.0,
            );
            placed.push(anchor);
            placed.push((1600.0 + i as f64 * 232.0, 8.0, 232.0, 90.0));
        }

        let crowded_anchor = (1759.0, 9.0, 71.0, 27.0);
        let result = place_bubble(crowded_anchor, 232.0, 89.0, 1990.0, 1090.0, &placed);

        match result {
            None => {} // No room — the correct outcome; nothing left to check.
            Some(spot) => {
                let candidate = (spot.0, spot.1, 232.0, 89.0);
                for p in &placed {
                    assert!(
                        !overlaps(*p, candidate),
                        "bubble {candidate:?} overlaps {p:?} instead of reporting no room"
                    );
                }
            }
        }
    }

    #[test]
    fn placed_bubbles_never_end_up_touching() {
        // A dozen small controls packed into one narrow header strip, the
        // shape of the real bug: several anchors only a few pixels apart
        // fighting for the same crowded band of the window. Zero gap between
        // bubbles used to be accepted as "not overlapping" — this pins that
        // every pair keeps real breathing room, not just non-zero overlap.
        let mut placed: Vec<(f64, f64, f64, f64)> = Vec::new();
        for i in 0..12 {
            let anchor = (20.0 + i as f64 * 30.0, 10.0, 24.0, 24.0);
            let spot = place_bubble(anchor, 232.0, 70.0, 1400.0, 900.0, &placed)
                .expect("a 1400-wide window fits twelve small bubbles");
            let candidate = (spot.0, spot.1, 232.0, 70.0);
            for p in &placed {
                assert!(
                    !overlaps_with_gap(*p, candidate, BUBBLE_GAP - 0.01),
                    "bubble {candidate:?} sits closer than the minimum gap to {p:?}"
                );
            }
            placed.push(candidate);
        }
    }
}
