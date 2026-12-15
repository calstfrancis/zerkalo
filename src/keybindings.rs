use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Keybindings {
    #[serde(default = "default_save")]
    pub save: String,
    #[serde(default = "default_compile")]
    pub compile: String,
    #[serde(default = "default_find")]
    pub find: String,
    #[serde(default = "default_replace")]
    pub replace: String,
    #[serde(default = "default_quit")]
    pub quit: String,
    #[serde(default = "default_next_tab")]
    pub next_tab: String,
    #[serde(default = "default_prev_tab")]
    pub prev_tab: String,
    #[serde(default = "default_add_ref")]
    pub add_reference: String,
    #[serde(default = "default_save_as")]
    pub save_as: String,
    #[serde(default = "default_git_sync")]
    pub git_sync: String,
    #[serde(default = "default_command_palette")]
    pub command_palette: String,
    #[serde(default = "default_shortcuts_help")]
    pub shortcuts_help: String,
    #[serde(default = "default_help_overlay")]
    pub help_overlay: String,
}

impl Default for Keybindings {
    fn default() -> Self {
        Self {
            save: default_save(),
            compile: default_compile(),
            find: default_find(),
            replace: default_replace(),
            quit: default_quit(),
            next_tab: default_next_tab(),
            prev_tab: default_prev_tab(),
            add_reference: default_add_ref(),
            save_as: default_save_as(),
            git_sync: default_git_sync(),
            command_palette: default_command_palette(),
            shortcuts_help: default_shortcuts_help(),
            help_overlay: default_help_overlay(),
        }
    }
}

fn default_save() -> String {
    "ctrl+s".to_string()
}
fn default_compile() -> String {
    "ctrl+shift+p".to_string()
}
fn default_find() -> String {
    "ctrl+f".to_string()
}
fn default_replace() -> String {
    "ctrl+h".to_string()
}
fn default_quit() -> String {
    "ctrl+q".to_string()
}
fn default_next_tab() -> String {
    "ctrl+tab".to_string()
}
fn default_prev_tab() -> String {
    "ctrl+shift+tab".to_string()
}
fn default_add_ref() -> String {
    "ctrl+shift+r".to_string()
}
/// Ctrl+Shift+S is Save As everywhere else on GNOME, so it is here too.
fn default_save_as() -> String {
    "ctrl+shift+s".to_string()
}
/// B for backup. It used to be Ctrl+Shift+S, which surprised anyone reaching
/// for Save As by reflex with a push online.
fn default_git_sync() -> String {
    "ctrl+shift+b".to_string()
}

/// The keybindings file Zerkalo wrote before Save As had a key. A file still
/// word for word this was never edited, so it takes the new defaults.
const OLD_DEFAULT_FILE: &str = "# Zerkalo keybindings — edit keys using format \"ctrl+shift+x\"\n\
     # Valid modifiers: ctrl, shift, alt\n\
     # Use lowercase key names: a-z, 0-9, f1-f12, tab, etc.\n\
     \n\
     save = \"ctrl+s\"\n\
     compile = \"ctrl+shift+p\"\n\
     find = \"ctrl+f\"\n\
     quit = \"ctrl+q\"\n\
     next_tab = \"ctrl+tab\"\n\
     prev_tab = \"ctrl+shift+tab\"\n\
     add_reference = \"ctrl+shift+r\"\n\
     git_sync = \"ctrl+shift+s\"\n\
     command_palette = \"ctrl+k\"\n\
     shortcuts_help = \"ctrl+shift+h\"\n";

const DEFAULT_FILE: &str = "# Zerkalo keybindings — edit keys using format \"ctrl+shift+x\"\n\
     # Valid modifiers: ctrl, shift, alt\n\
     # Use lowercase key names: a-z, 0-9, f1-f12, tab, etc.\n\
     \n\
     save = \"ctrl+s\"\n\
     save_as = \"ctrl+shift+s\"\n\
     compile = \"ctrl+shift+p\"\n\
     find = \"ctrl+f\"\n\
     quit = \"ctrl+q\"\n\
     next_tab = \"ctrl+tab\"\n\
     prev_tab = \"ctrl+shift+tab\"\n\
     add_reference = \"ctrl+shift+r\"\n\
     git_sync = \"ctrl+shift+b\"\n\
     command_palette = \"ctrl+k\"\n\
     shortcuts_help = \"ctrl+shift+h\"\n";

/// Reads a keybindings file. A key given to two things keeps the one the
/// person chose, so Save As stays off a key their file gives to backing up.
fn parse(text: &str) -> Option<Keybindings> {
    let mut kb: Keybindings = toml::from_str(text).ok()?;
    let chosen_save_as = text.lines().any(|l| l.trim_start().starts_with("save_as"));
    if !chosen_save_as
        && [
            &kb.save,
            &kb.git_sync,
            &kb.compile,
            &kb.find,
            &kb.add_reference,
        ]
        .iter()
        .any(|k| k.eq_ignore_ascii_case(&kb.save_as))
    {
        kb.save_as.clear();
    }
    Some(kb)
}
fn default_command_palette() -> String {
    "ctrl+k".to_string()
}
fn default_shortcuts_help() -> String {
    "ctrl+shift+h".to_string()
}
fn default_help_overlay() -> String {
    "f1".to_string()
}

impl Keybindings {
    pub fn load() -> Self {
        let path = keybindings_path();
        if let Ok(text) = std::fs::read_to_string(&path) {
            if text == OLD_DEFAULT_FILE {
                let _ = crate::error::atomic_write(&path, DEFAULT_FILE.as_bytes());
                return Self::default();
            }
            if let Some(kb) = parse(&text) {
                return kb;
            }
        }
        Self::default()
    }

    pub fn write_default_if_missing() {
        let path = keybindings_path();
        if path.exists() {
            return;
        }
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&path, DEFAULT_FILE);
    }
}

/// Parse a key string like "ctrl+shift+p" into (modifiers_set, key_name_lowercase).
pub fn parse_key(s: &str) -> Option<(bool, bool, bool, String)> {
    let parts: Vec<&str> = s.split('+').collect();
    if parts.is_empty() {
        return None;
    }
    let key_name = parts.last()?.to_lowercase();
    let ctrl = parts
        .iter()
        .any(|p| p.eq_ignore_ascii_case("ctrl") || p.eq_ignore_ascii_case("control"));
    let shift = parts.iter().any(|p| p.eq_ignore_ascii_case("shift"));
    let alt = parts.iter().any(|p| p.eq_ignore_ascii_case("alt"));
    Some((ctrl, shift, alt, key_name))
}

/// Renders a binding string for display: `"ctrl+shift+p"` → `"Ctrl+Shift+P"`.
///
/// Menu rows and the help window both show shortcuts, and both used to hardcode
/// them — so rebinding anything in keybindings.toml left the UI advertising the
/// old key.
pub fn display_binding(binding: &str) -> String {
    binding
        .split('+')
        .map(|part| {
            let p = part.trim();
            match p.to_lowercase().as_str() {
                "ctrl" | "control" => "Ctrl".to_string(),
                "shift" => "Shift".to_string(),
                "alt" => "Alt".to_string(),
                "tab" => "Tab".to_string(),
                "escape" | "esc" => "Esc".to_string(),
                "return" | "enter" => "Enter".to_string(),
                "space" => "Space".to_string(),
                other => {
                    let mut chars = other.chars();
                    match chars.next() {
                        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                        None => String::new(),
                    }
                }
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// The binding as a GTK accelerator (`"ctrl+shift+s"` → `"<Control><Shift>s"`),
/// for showing a shortcut beside a menu item. `None` for an empty binding.
pub fn gtk_accel(binding: &str) -> Option<String> {
    let (ctrl, shift, alt, key) = parse_key(binding.trim())?;
    let key = match key.as_str() {
        "" => return None,
        "?" => "question".to_string(),
        "/" => "slash".to_string(),
        "," => "comma".to_string(),
        "." => "period".to_string(),
        ";" => "semicolon".to_string(),
        "`" => "grave".to_string(),
        "=" => "equal".to_string(),
        "-" => "minus".to_string(),
        "tab" => "Tab".to_string(),
        "esc" | "escape" => "Escape".to_string(),
        "enter" | "return" => "Return".to_string(),
        "space" => "space".to_string(),
        k if k.len() > 1 && k.starts_with('f') && k[1..].chars().all(|c| c.is_ascii_digit()) => {
            k.to_uppercase()
        }
        k => k.to_string(),
    };
    let mut out = String::new();
    if ctrl {
        out.push_str("<Control>");
    }
    if shift {
        out.push_str("<Shift>");
    }
    if alt {
        out.push_str("<Alt>");
    }
    out.push_str(&key);
    Some(out)
}

/// Fills `{save}`, `{compile}`, `{find}`, `{quit}`, `{next_tab}`, `{prev_tab}`,
/// `{add_reference}`, `{save_as}`, `{git_sync}`, `{palette}`, `{shortcuts_help}` and
/// `{help_overlay}` in `text` with the keys actually bound to them, so a label
/// never names a key that no longer does what it says. Bindings are read once
/// per run — they only take effect at start-up anyway — and each distinct text
/// is filled once, which is why it can hand back a `&'static str`.
pub fn shown(text: &'static str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static KB: OnceLock<Keybindings> = OnceLock::new();
    static FILLED: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    if !text.contains('{') {
        return text;
    }
    let filled = FILLED.get_or_init(|| Mutex::new(HashMap::new()));
    let mut filled = filled.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(done) = filled.get(text) {
        return done;
    }
    let out: &'static str =
        Box::leak(fill(text, KB.get_or_init(Keybindings::load)).into_boxed_str());
    filled.insert(text, out);
    out
}

fn fill(text: &str, kb: &Keybindings) -> String {
    let d = display_binding;
    [
        ("{save}", d(&kb.save)),
        ("{compile}", d(&kb.compile)),
        ("{find}", d(&kb.find)),
        ("{replace}", d(&kb.replace)),
        ("{quit}", d(&kb.quit)),
        ("{next_tab}", d(&kb.next_tab)),
        ("{prev_tab}", d(&kb.prev_tab)),
        ("{add_reference}", d(&kb.add_reference)),
        ("{save_as}", d(&kb.save_as)),
        ("{git_sync}", d(&kb.git_sync)),
        ("{palette}", d(&kb.command_palette)),
        ("{shortcuts_help}", d(&kb.shortcuts_help)),
        ("{help_overlay}", d(&kb.help_overlay)),
    ]
    .iter()
    .fold(text.to_string(), |acc, (k, v)| acc.replace(k, v))
}

/// A shortcut's letter regardless of Caps Lock, Shift or keyboard layout: on a
/// non-Latin layout the key's Latin letter is taken from the layout's first group.
pub fn base_key(key: gtk4::gdk::Key, keycode: u32) -> gtk4::gdk::Key {
    use gtk4::gdk::prelude::DisplayExtManual;
    if key.to_unicode().is_some_and(|c| c.is_ascii()) {
        return key.to_lower();
    }
    if let Some(display) = gtk4::gdk::Display::default() {
        if let Some(maps) = display.map_keycode(keycode) {
            if let Some((_, latin)) = maps
                .iter()
                .find(|(_, k)| k.to_unicode().is_some_and(|c| c.is_ascii_alphabetic()))
            {
                return latin.to_lower();
            }
        }
    }
    key
}

/// Check if a pressed key matches a keybinding string.
pub fn matches_binding(
    binding: &str,
    pressed_ctrl: bool,
    pressed_shift: bool,
    pressed_alt: bool,
    pressed_key: gtk4::gdk::Key,
) -> bool {
    let Some((ctrl, shift, alt, key_name)) = parse_key(binding) else {
        return false;
    };
    if key_name.is_empty() {
        return false;
    }
    if ctrl != pressed_ctrl || shift != pressed_shift || alt != pressed_alt {
        return false;
    }
    let name = key_name.as_str();
    // Map common names to GDK keys and check
    let gdk_key = name_to_gdk_key(name);
    match gdk_key {
        Some(k) => pressed_key == k,
        None => {
            // Try matching against the key's display name
            if let Some(key_str) = pressed_key.name() {
                key_str.to_lowercase() == name
            } else {
                false
            }
        }
    }
}

fn name_to_gdk_key(name: &str) -> Option<gtk4::gdk::Key> {
    use gtk4::gdk::Key;
    Some(match name {
        "a" => Key::a,
        "b" => Key::b,
        "c" => Key::c,
        "d" => Key::d,
        "e" => Key::e,
        "f" => Key::f,
        "g" => Key::g,
        "h" => Key::h,
        "i" => Key::i,
        "j" => Key::j,
        "k" => Key::k,
        "l" => Key::l,
        "m" => Key::m,
        "n" => Key::n,
        "o" => Key::o,
        "p" => Key::p,
        "q" => Key::q,
        "r" => Key::r,
        "s" => Key::s,
        "t" => Key::t,
        "u" => Key::u,
        "v" => Key::v,
        "w" => Key::w,
        "x" => Key::x,
        "y" => Key::y,
        "z" => Key::z,
        "0" => Key::_0,
        "1" => Key::_1,
        "2" => Key::_2,
        "3" => Key::_3,
        "4" => Key::_4,
        "5" => Key::_5,
        "6" => Key::_6,
        "7" => Key::_7,
        "8" => Key::_8,
        "9" => Key::_9,
        "tab" => Key::Tab,
        "escape" | "esc" => Key::Escape,
        "return" | "enter" => Key::Return,
        "space" => Key::space,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        _ => return None,
    })
}

pub fn keybindings_path() -> PathBuf {
    let base = shellexpand::tilde("~/.config/zerkalo").into_owned();
    PathBuf::from(base).join("keybindings.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_key_extracts_modifiers_and_key() {
        let (ctrl, shift, alt, key) = parse_key("ctrl+shift+p").unwrap();
        assert!(ctrl);
        assert!(shift);
        assert!(!alt);
        assert_eq!(key, "p");
    }

    #[test]
    fn parse_key_single_key_no_modifiers() {
        let (ctrl, shift, alt, key) = parse_key("f1").unwrap();
        assert!(!ctrl && !shift && !alt);
        assert_eq!(key, "f1");
    }

    #[test]
    fn parse_key_accepts_control_alias() {
        let (ctrl, _, _, _) = parse_key("control+s").unwrap();
        assert!(ctrl);
    }

    #[test]
    fn parse_key_is_case_insensitive_for_modifiers() {
        let (ctrl, shift, alt, key) = parse_key("CTRL+SHIFT+ALT+K").unwrap();
        assert!(ctrl && shift && alt);
        assert_eq!(key, "k");
    }

    #[test]
    fn default_keybindings_match_documented_defaults() {
        let kb = Keybindings::default();
        assert_eq!(kb.save, "ctrl+s");
        assert_eq!(kb.command_palette, "ctrl+k");
        assert_eq!(kb.shortcuts_help, "ctrl+shift+h");
    }

    #[test]
    fn keybindings_deserialize_with_partial_toml_and_defaults() {
        let toml_str = "save = \"ctrl+alt+s\"\n";
        let kb: Keybindings = toml::from_str(toml_str).unwrap();
        assert_eq!(kb.save, "ctrl+alt+s");
        // Fields absent from the TOML fall back to their serde defaults.
        assert_eq!(kb.quit, "ctrl+q");
        assert_eq!(kb.command_palette, "ctrl+k");
    }

    #[test]
    fn save_as_gives_way_to_a_key_the_file_already_uses() {
        let kept = parse("git_sync = \"ctrl+shift+s\"\n").unwrap();
        assert_eq!(kept.git_sync, "ctrl+shift+s");
        assert_eq!(kept.save_as, "");
        let chosen = parse("save_as = \"ctrl+shift+s\"\n").unwrap();
        assert_eq!(chosen.save_as, "ctrl+shift+s");
        assert_eq!(chosen.git_sync, "ctrl+shift+b");
        let fresh: Keybindings = toml::from_str(DEFAULT_FILE).unwrap();
        assert_eq!(fresh.save_as, "ctrl+shift+s");
        assert_eq!(fresh.git_sync, "ctrl+shift+b");
        let old: Keybindings = toml::from_str(OLD_DEFAULT_FILE).unwrap();
        assert_eq!(old.git_sync, "ctrl+shift+s");
    }

    #[test]
    fn gtk_accelerators_follow_the_bindings() {
        assert_eq!(
            gtk_accel("ctrl+shift+s").as_deref(),
            Some("<Control><Shift>s")
        );
        assert_eq!(gtk_accel("f1").as_deref(), Some("F1"));
        assert_eq!(gtk_accel("ctrl+?").as_deref(), Some("<Control>question"));
        assert_eq!(
            gtk_accel("ctrl+alt+tab").as_deref(),
            Some("<Control><Alt>Tab")
        );
        assert_eq!(gtk_accel(""), None);
    }

    #[test]
    fn shown_fills_each_placeholder_with_the_bound_key() {
        let kb = Keybindings {
            git_sync: "ctrl+alt+b".into(),
            ..Keybindings::default()
        };
        assert_eq!(
            fill(
                "{save} saves, {git_sync} backs up, {help_overlay} labels",
                &kb
            ),
            "Ctrl+S saves, Ctrl+Alt+B backs up, F1 labels"
        );
    }

    /// Every key that can be rebound must reach the screen through `shown` (or
    /// `display_binding`), never typed into a label by hand — otherwise a rebind
    /// leaves Zerkalo naming a key that no longer does what it says.
    #[test]
    fn rebindable_keys_are_never_written_into_labels() {
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs" || x == "ftl") {
                    out.push(p);
                }
            }
        }
        let defaults = Keybindings::default();
        let keys: Vec<String> = [
            &defaults.save,
            &defaults.compile,
            &defaults.find,
            &defaults.quit,
            &defaults.next_tab,
            &defaults.prev_tab,
            &defaults.add_reference,
            &defaults.save_as,
            &defaults.git_sync,
            &defaults.command_palette,
            &defaults.shortcuts_help,
            &defaults.help_overlay,
        ]
        .iter()
        .map(|k| regex::escape(&display_binding(k)))
        .collect();
        let pattern =
            regex::Regex::new(&format!(r"(^|[^+/\w])({})([^+\w]|$)", keys.join("|"))).unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        walk(&root.join("src/ui"), &mut files);
        walk(&root.join("locales"), &mut files);
        let mut hits = Vec::new();
        for f in files {
            if f.ends_with("styles.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap();
            let body = text.split("#[cfg(test)]").next().unwrap_or(&text);
            for (n, line) in body.lines().enumerate() {
                let t = line.trim_start();
                if t.starts_with("//")
                    || !(line.contains('"') || f.extension().is_some_and(|x| x == "ftl"))
                {
                    continue;
                }
                let code = line.split(" // ").next().unwrap_or(line);
                if pattern.is_match(code) {
                    hits.push(format!("{}:{}: {}", f.display(), n + 1, t));
                }
            }
        }
        assert!(
            hits.is_empty(),
            "rebindable keys written into labels — use keybindings::shown:\n{}",
            hits.join("\n")
        );
    }
}
