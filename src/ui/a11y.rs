//! Following what the person's system already says about how they need to
//! read and see — contrast and motion — instead of a separate Zerkalo switch
//! they'd have to find.

use gtk4::prelude::*;
use libadwaita as adw;

/// Whether the system has asked for animation to be reduced (GNOME: Settings →
/// Accessibility → Reduce animation).
pub fn reduced_motion() -> bool {
    crate::config::shared().borrow().comfort.reduce_motion
        || SYSTEM_ANIMATIONS.with(|a| a.get()) == Some(false)
        || gtk4::Settings::default().is_some_and(|s| !s.is_gtk_enable_animations())
}

thread_local! {
    static SYSTEM_ANIMATIONS: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Applies the Comfort settings that GTK itself honours: animations off, a
/// steady text cursor, no error bell. Animations are switched off on
/// Zerkalo's own settings object, which stops every CSS transition, revealer
/// slide and libadwaita animation in one place; the desktop's own choice is
/// remembered the first time so it can be put back.
pub fn apply_comfort(c: &crate::config::ComfortPrefs) {
    let Some(s) = gtk4::Settings::default() else {
        return;
    };
    if SYSTEM_ANIMATIONS.with(|a| a.get()).is_none() {
        SYSTEM_ANIMATIONS.with(|a| a.set(Some(s.is_gtk_enable_animations())));
    }
    let system = SYSTEM_ANIMATIONS.with(|a| a.get()).unwrap_or(true);
    s.set_gtk_enable_animations(system && !c.reduce_motion);
    if c.steady_cursor {
        s.set_gtk_cursor_blink(false);
    }
    s.set_gtk_error_bell(false);
}

/// Puts the `high-contrast` class on `window` when either Zerkalo's own
/// setting or the system's high-contrast preference is on.
pub fn apply_high_contrast(window: &impl IsA<gtk4::Widget>, zerkalo_setting: bool) {
    if zerkalo_setting || adw::StyleManager::default().is_high_contrast() {
        window.add_css_class("high-contrast");
    } else {
        window.remove_css_class("high-contrast");
    }
}

/// Has a screen reader say `text` (GTK 4.14 and later; older GTK says
/// nothing). Looked up at run time, since the build supports older GTK.
///
/// Said through the window `widget` is in, so a message from a panel that is
/// hidden or closing still reaches the screen reader; a hidden widget is not
/// in the accessibility tree.
pub fn announce(widget: &impl IsA<gtk4::Widget>, text: &str) {
    #[cfg(unix)]
    {
        use glib::translate::ToGlibPtr;
        use std::sync::OnceLock;
        type Announce = unsafe extern "C" fn(
            *mut gtk4::ffi::GtkAccessible,
            *const std::ffi::c_char,
            std::ffi::c_int,
        );
        static ANNOUNCE: OnceLock<Option<Announce>> = OnceLock::new();
        let f = ANNOUNCE.get_or_init(|| {
            // SAFETY: dlsym with a NUL-terminated name only looks a symbol up.
            let p = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"gtk_accessible_announce".as_ptr()) };
            // SAFETY: when present, the symbol has exactly this C signature
            // (gtk/gtkaccessible.h, GTK 4.14).
            (!p.is_null()).then(|| unsafe { std::mem::transmute::<*mut libc::c_void, Announce>(p) })
        });
        let (Some(f), Ok(msg)) = (f, std::ffi::CString::new(text)) else {
            return;
        };
        let widget: &gtk4::Widget = widget.upcast_ref();
        let target: gtk4::Accessible = match widget.root() {
            Some(root) => root.upcast(),
            None => widget.clone().upcast(),
        };
        // GTK 4.14's fallback context (used when there is no accessibility
        // bus, as in a bare session or under GTK_A11Y=test) has no announce
        // function and calling it crashes; only the AT-SPI context speaks.
        if !speaks(&target) {
            return;
        }
        let accessible = &target;
        // SAFETY: a live GtkAccessible and a valid C string; 1 is
        // GTK_ACCESSIBLE_ANNOUNCEMENT_PRIORITY_MEDIUM.
        unsafe { f(accessible.to_glib_none().0, msg.as_ptr(), 1) };
    }
    #[cfg(not(unix))]
    let _ = (widget, text);
}

/// Whether `accessible` is read by a screen reader over AT-SPI, the one
/// accessibility context in GTK 4.14 that can announce.
#[cfg(unix)]
fn speaks(accessible: &gtk4::Accessible) -> bool {
    accessible
        .at_context()
        .type_()
        .name()
        .eq_ignore_ascii_case("GtkAtSpiContext")
}

#[cfg(test)]
mod tests {
    /// A button that is only an icon has no name for a screen reader unless
    /// someone gives it one. Every icon-only `Button::from_icon_name` in the
    /// interface must set an accessible label.
    #[test]
    fn every_icon_button_has_an_accessible_name() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
        let mut files = Vec::new();
        walk(&root, &mut files);
        let mut missing = Vec::new();
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            let body = text.split("#[cfg(test)]").next().unwrap_or(&text);
            let lines: Vec<&str> = body.lines().collect();
            for (i, l) in lines.iter().enumerate() {
                let Some(rest) = l.trim_start().strip_prefix("let ") else {
                    continue;
                };
                if !l.contains("Button::from_icon_name(") {
                    continue;
                }
                let name = rest
                    .trim_start_matches("mut ")
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap_or("");
                let window = lines[i..(i + 30).min(lines.len())].join("\n");
                let labelled = window.contains(&format!("{name}.update_property"))
                    || window.contains(&format!("{name}\n")) && window.contains(".update_property");
                if !labelled {
                    missing.push(format!("{}:{}: {name}", f.display(), i + 1));
                }
            }
        }
        assert!(
            missing.is_empty(),
            "icon-only buttons with no accessible label:\n{}",
            missing.join("\n")
        );
    }

    /// The same for buttons made icon-only another way: a `MenuButton` or
    /// `ToggleButton` given `set_icon_name`, or any button whose child is an
    /// `Image`. The main menu went unnamed this way ("toggle button").
    #[test]
    fn every_icon_menu_and_toggle_button_has_an_accessible_name() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        /// The type a `let name = …` line in `body` makes, if any.
        fn kind_of<'a>(body: &'a str, name: &str) -> Option<&'a str> {
            body.lines().find_map(|l| {
                let rest = l.trim_start().strip_prefix("let ")?;
                let rest = rest.trim_start_matches("mut ");
                let rest = rest.strip_prefix(name)?;
                let rest = rest.trim_start().strip_prefix('=')?.trim_start();
                let rest = rest
                    .trim_start_matches("gtk4::")
                    .trim_start_matches("adw::");
                Some(
                    rest.split(|c: char| !c.is_alphanumeric())
                        .next()
                        .unwrap_or(""),
                )
            })
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
        let mut files = Vec::new();
        walk(&root, &mut files);
        let mut missing = Vec::new();
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            let body = text.split("#[cfg(test)]").next().unwrap_or(&text);
            let mut check = |name: &str, line: usize| {
                if !body.contains(&format!("{name}.update_property(")) {
                    missing.push(format!("{}:{line}: {name}", f.display()));
                }
            };
            for (i, l) in body.lines().enumerate() {
                let t = l.trim_start();
                if let Some((name, _)) = t.split_once(".set_icon_name(\"") {
                    if matches!(kind_of(body, name), Some("MenuButton" | "ToggleButton")) {
                        check(name, i + 1);
                    }
                }
                if let Some((name, arg)) = t.split_once(".set_child(Some(&") {
                    let child = arg.trim_end_matches(['(', ')', ';']);
                    let is_button = matches!(
                        kind_of(body, name),
                        Some("Button" | "MenuButton" | "ToggleButton")
                    );
                    if is_button && kind_of(body, child) == Some("Image") {
                        check(name, i + 1);
                    }
                }
            }
        }
        assert!(
            missing.is_empty(),
            "icon-only menu or toggle buttons with no accessible label:\n{}",
            missing.join("\n")
        );
    }
}
