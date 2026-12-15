//! F6 and Shift+F6: moving the keyboard between the window's main areas —
//! the editor, the preview, the problems list and the sidebar — the way GNOME
//! apps move between panes, skipping any area that's hidden.

use gtk4::prelude::*;

pub(super) struct Area {
    /// The area's outermost widget, to tell whether focus is inside it.
    pub root: gtk4::Widget,
    /// Whether the area is showing and can take focus now.
    pub open: Box<dyn Fn() -> bool>,
    /// Puts focus in the area; false if it couldn't.
    pub focus: Box<dyn Fn() -> bool>,
}

/// Moves focus to the next open area after the one that has it (the
/// previous one when `backwards`).
pub(super) fn cycle(window: &impl IsA<gtk4::Window>, areas: &[Area], backwards: bool) {
    let focused = gtk4::prelude::GtkWindowExt::focus(window.upcast_ref::<gtk4::Window>());
    let current = focused.and_then(|w| {
        areas
            .iter()
            .position(|a| w == a.root || w.is_ancestor(&a.root))
    });
    let open: Vec<bool> = areas.iter().map(|a| (a.open)()).collect();
    let mut from = current;
    // An area may refuse focus (nothing in it can take it yet); try the next.
    for _ in 0..areas.len() {
        let Some(next) = next_area(from, &open, backwards) else {
            return;
        };
        if (areas[next].focus)() {
            return;
        }
        from = Some(next);
    }
}

/// The index of the next open area after `current` (before it, `backwards`),
/// wrapping round. With nothing focused, the first (or last) open area.
fn next_area(current: Option<usize>, open: &[bool], backwards: bool) -> Option<usize> {
    let n = open.len();
    if n == 0 {
        return None;
    }
    let start = match (current, backwards) {
        (Some(i), false) => i + 1,
        (Some(i), true) => i + n - 1,
        (None, false) => 0,
        (None, true) => n - 1,
    };
    (0..n)
        .map(|k| {
            if backwards {
                (start + n - k) % n
            } else {
                (start + k) % n
            }
        })
        .find(|&i| open[i] && Some(i) != current)
}

#[cfg(test)]
mod tests {
    use super::next_area;

    #[test]
    fn f6_moves_on_and_wraps_round() {
        let all = [true, true, true, true];
        assert_eq!(next_area(Some(0), &all, false), Some(1));
        assert_eq!(next_area(Some(3), &all, false), Some(0));
        assert_eq!(next_area(Some(0), &all, true), Some(3));
        assert_eq!(next_area(None, &all, false), Some(0));
        assert_eq!(next_area(None, &all, true), Some(3));
    }

    #[test]
    fn a_hidden_area_is_skipped() {
        let open = [true, true, false, true];
        assert_eq!(next_area(Some(1), &open, false), Some(3));
        assert_eq!(next_area(Some(3), &open, true), Some(1));
    }

    #[test]
    fn with_only_one_area_open_focus_stays_put() {
        assert_eq!(next_area(Some(0), &[true, false], false), None);
        assert_eq!(next_area(None, &[false, true], false), Some(1));
    }
}
