//! Simple layout: a quieter status bar for someone who wants to write.
//!
//! The status bar carries about fifteen controls. With Simple layout on, it
//! keeps only what a writer checks — whether the work is saved, what Zerkalo
//! found, the word count and the goal — and leaves the rest out. The other
//! controls keep working through the menu and their shortcuts.
//!
//! Many of these controls show and hide themselves (a count that appears only
//! when there's something to count), so the layout never changes whether a
//! control is shown. Each one it can leave out sits in a holder of its own,
//! shown when the control is shown and the layout isn't quiet; turning the
//! layout off leaves every control exactly as its own code last set it.

use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Default)]
pub struct Quieter {
    on: Rc<Cell<bool>>,
    /// (holder, control) pairs.
    items: RefCell<Vec<(gtk4::Box, gtk4::Widget)>>,
}

impl Quieter {
    pub fn new() -> Rc<Self> {
        Rc::new(Self::default())
    }

    /// Takes every child of `bar` except those in `keep` and the spacers that
    /// push the rest to the right, each into a holder in its place.
    pub fn take_children(&self, bar: &gtk4::Box, keep: &[gtk4::Widget]) {
        let mut child = bar.first_child();
        while let Some(w) = child {
            child = w.next_sibling();
            if keep.contains(&w) || is_spacer(&w) || w.has_css_class(HOLDER) {
                continue;
            }
            let holder = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
            holder.add_css_class(HOLDER);
            let before = w.prev_sibling();
            bar.remove(&w);
            holder.append(&w);
            bar.insert_child_after(&holder, before.as_ref());
            let on = self.on.clone();
            let h = holder.clone();
            w.connect_notify_local(Some("visible"), move |w, _| {
                h.set_visible(w.get_visible() && !on.get());
            });
            holder.set_visible(w.get_visible() && !self.on.get());
            self.items.borrow_mut().push((holder, w));
        }
    }

    pub fn set(&self, on: bool) {
        self.on.set(on);
        for (holder, w) in self.items.borrow().iter() {
            holder.set_visible(w.get_visible() && !on);
        }
    }
}

const HOLDER: &str = "simple-layout-holder";

/// An empty widget that only takes up the room between the two ends.
fn is_spacer(w: &gtk4::Widget) -> bool {
    w.hexpands() && w.first_child().is_none() && !w.is_focusable() && !w.is::<gtk4::Label>()
}
