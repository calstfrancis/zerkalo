use std::cell::{OnceCell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde::{Deserialize, Serialize};

use crate::error::Result;

// ── Theme ─────────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

// ── Compilation profile ───────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CompileProfile {
    Draft,
    #[default]
    Final,
}

// ── Print ─────────────────────────────────────────────────────────────────────

/// How the printer handles two-sided output. The print portal owns the real
/// setting; this only decides what its dialog opens on.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum DuplexPref {
    /// Leave the printer's own default alone.
    #[default]
    Printer,
    OneSided,
    /// Two-sided, flipped along the long edge — the usual choice for portrait
    /// documents, and the one a folded booklet needs.
    LongEdge,
    ShortEdge,
}

/// Print settings remembered between runs.
///
/// The portal hands its dialog a fresh `Settings` every time and keeps nothing
/// of its own, so without this every print starts from the desktop defaults —
/// re-picking two-sided and grayscale on every run of the same job.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PrintPrefs {
    /// One of "off", "two-up", "four-up", "booklet"; parsed by
    /// `crate::print_layout::Imposition`. Stored as a string so an unknown
    /// value from a newer version degrades to the default instead of failing
    /// the whole config load.
    #[serde(default = "default_imposition")]
    pub imposition: String,
    #[serde(default = "default_copies")]
    pub copies: u32,
    #[serde(default)]
    pub duplex: DuplexPref,
    #[serde(default = "default_true")]
    pub color: bool,
    /// Whether the last job collated its copies.
    #[serde(default = "default_true")]
    pub collate: bool,
    /// Name of the printer last used; empty until one is chosen.
    #[serde(default)]
    pub printer: String,
}

impl Default for PrintPrefs {
    fn default() -> Self {
        Self {
            imposition: default_imposition(),
            copies: default_copies(),
            duplex: DuplexPref::default(),
            color: true,
            collate: true,
            printer: String::new(),
        }
    }
}

fn default_imposition() -> String {
    "off".to_string()
}
fn default_copies() -> u32 {
    1
}

// ── Snippet ───────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Snippet {
    pub trigger: String,
    pub body: String,
}

// ── Global config ─────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    #[serde(default = "default_work_dir", alias = "project_path")]
    pub work_dir: PathBuf,
    #[serde(default)]
    pub output_dir: Option<PathBuf>,
    #[serde(default)]
    pub recent_files: Vec<PathBuf>,
    #[serde(default)]
    pub recent_projects: Vec<PathBuf>,
    /// Git folders other than the work folder that Zerkalo may back up on its
    /// own (every few minutes, and on quit). A folder is added when the person
    /// agrees to back it up; without this, opening one file inside someone's
    /// code checkout would start committing and pushing that checkout.
    #[serde(default)]
    pub sync_repos: Vec<PathBuf>,
    #[serde(default)]
    pub bib_path: Option<PathBuf>,
    /// When the chosen bibliography lives outside the project folder, keep a
    /// copy of it inside (so the document compiles on any computer the folder
    /// is synced to). On unless the person chooses to keep it linked.
    #[serde(default = "default_true")]
    pub mirror_bibliography: bool,
    /// With a Kartoteka vault as the source, tell it which documents this
    /// project contains so it can show where each source is used. Off until
    /// the person turns it on.
    #[serde(default)]
    pub tell_kartoteka: bool,
    /// Path to a Skrizhal `cv-elements.yaml`. When resolved (here or via
    /// `ProjectConfig`), the document is in "CV mode": the citation panel and
    /// `!`/`@` popup switch to browsing/inserting CV entries instead of
    /// bibliography citations, and `cv-helpers.typ`'s `#cv-entry`/`#cv-section`
    /// become available at compile time.
    #[serde(default)]
    pub cv_elements_path: Option<PathBuf>,
    #[serde(default)]
    pub custom_csl_path: Option<PathBuf>,
    #[serde(default = "default_debounce_ms")]
    pub debounce_ms: u64,
    /// Manual is the default: `false` means the user compiles explicitly
    /// (Save, the compile button, or Ctrl+Shift+P) rather than on every edit.
    #[serde(default)]
    pub auto_compile: bool,
    #[serde(default = "default_font_size")]
    pub editor_font_size: u32,
    #[serde(default)]
    pub theme: Theme,
    #[serde(default = "default_font_family")]
    pub editor_font_family: String,
    #[serde(default)]
    pub editor_show_whitespace: bool,
    #[serde(default = "default_tab_width")]
    pub editor_tab_width: u32,
    #[serde(default = "default_preview_zoom")]
    pub preview_zoom: f64,
    #[serde(default = "default_true")]
    pub spell_enabled: bool,
    #[serde(default)]
    pub spell_autocorrect: bool,
    #[serde(default)]
    pub show_technical_details: bool,
    #[serde(default = "default_spell_languages")]
    pub spell_languages: Vec<String>,
    #[serde(default = "default_line_spacing")]
    pub editor_line_spacing: u32,
    #[serde(default)]
    pub typewriter_scrolling: bool,
    #[serde(default)]
    pub high_contrast: bool,
    #[serde(default)]
    pub word_count_goal: u32,
    /// Body pages allowed, shown against the preview's page count; 0 for none.
    #[serde(default)]
    pub page_limit: u32,
    /// The hamburger's "GOST Type B font" toggle. Every other toggle in that
    /// menu persists; this one used to reset on every launch.
    #[serde(default)]
    pub gost_font: bool,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: i32,
    #[serde(default = "default_preview_split")]
    pub preview_split: i32,
    /// Vertical dividers between the sidebar's stacked sections (Outline /
    /// Citations / Packages / Comments), each a `Paned` position local to
    /// its own pane — not an absolute offset down the sidebar.
    #[serde(default = "default_sidebar_outline_split")]
    pub sidebar_outline_split: i32,
    #[serde(default = "default_sidebar_citations_split")]
    pub sidebar_citations_split: i32,
    #[serde(default = "default_sidebar_packages_split")]
    pub sidebar_packages_split: i32,
    /// Whether the Citations sidebar section is collapsed to just its header
    /// row. Independent of the split positions above — a collapsed section
    /// keeps its last split position for when it reopens. (Packages and
    /// Comments always start collapsed, so they have no saved state.)
    #[serde(default)]
    pub sidebar_citations_collapsed: bool,
    #[serde(default = "default_batch_import_concurrency")]
    pub batch_import_concurrency: u32,
    #[serde(default)]
    pub last_export_format: u32,
    /// Folder the Export dialog last wrote to. `None` → the source file's
    /// own folder, the pre-0.32 behaviour.
    #[serde(default)]
    pub last_export_dir: Option<PathBuf>,
    /// A move of the work folder into the shared Fond folder, or back out, waiting for the
    /// next start: (from, to). Applied by `fond_home::apply_pending_move` before the window
    /// opens anything, so settings, open documents and the Library all follow the folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fond_pending_move: Option<(PathBuf, PathBuf)>,
    /// Export dialog's "Open when finished" switch.
    #[serde(default = "default_true")]
    pub export_open_after: bool,
    /// Open exported PDFs/EPUBs in Pereplyot (when installed) rather than
    /// the desktop's default app.
    #[serde(default = "default_true")]
    pub export_open_in_pereplyot: bool,
    /// Export dialog's "Cited references" choice: 0 = none, 1 = .bib, 2 = .yaml.
    #[serde(default)]
    pub export_cited_refs: u32,
    /// Export dialog's "PDF kind": an index into `compiler::PdfKind::ALL`.
    #[serde(default)]
    pub export_pdf_kind: u32,
    #[serde(default)]
    pub recent_searches: Vec<String>,
    #[serde(default)]
    pub active_profile: CompileProfile,
    #[serde(default = "default_auto_save_idle_ms")]
    pub auto_save_idle_ms: u64,
    /// Autosave the document itself — a few seconds after typing stops, and on
    /// switching away (another window or tab), compiling, exporting and quitting.
    /// Separate from the recovery copies `auto_save_idle_ms` governs, which stay
    /// the safety net whenever this is off.
    #[serde(default = "default_true")]
    pub autosave_document: bool,
    /// Legacy plaintext PAT field, kept only so old config files still
    /// deserialize. Migrated into the system keyring on load and never
    /// written back out — see `Config::load` and `crate::secret_store`.
    #[serde(default, skip_serializing)]
    pub github_token: Option<String>,
    #[serde(default)]
    pub locked_author: String,
    #[serde(default)]
    pub locked_affiliation: String,
    /// When on, launching Zerkalo again (a keyboard shortcut, the app menu)
    /// raises the window that is already open instead of opening another one.
    #[serde(default)]
    pub single_window: bool,
    #[serde(default = "default_true")]
    pub simple_mode: bool,
    #[serde(default)]
    pub shown_simple_intro: bool,
    /// Simple layout: the status bar keeps only the save state, problems,
    /// word count and goal (☰ → Simple layout).
    #[serde(default)]
    pub simple_layout: bool,
    /// Whether the "you're writing plain text with light markup" banner over
    /// the editor has been dismissed. Shown once, the first time a document
    /// is open, for someone who's never seen a non-WYSIWYG editor before.
    #[serde(default)]
    pub shown_editor_orientation: bool,
    /// Set when setup has either finished or been declined. Without it, a user
    /// who chose not to back up their work is asked again on every launch,
    /// which reads as the app not having listened.
    #[serde(default)]
    pub setup_done: bool,
    /// Added to the top of the writing history, so the person need not retype
    /// them each time.
    #[serde(default)]
    pub history_author: String,
    #[serde(default)]
    pub history_course: String,
    #[serde(default = "default_true")]
    pub format_bar_visible: bool,
    #[serde(default)]
    pub last_used_advanced: bool,
    #[serde(default)]
    pub snippets: Vec<Snippet>,
    /// Chosen during onboarding (Setup & Onboarding -> Default Fonts). Used to
    /// pre-select the font for new documents (serif for academic/CV-Serif
    /// styles, sans for CV body kind) and to format template gallery previews.
    /// FontManager soft-locks these two fonts: disabling either is blocked
    /// with a warning until the user picks a replacement default first.
    #[serde(default)]
    pub default_sans_font: String,
    #[serde(default)]
    pub default_serif_font: String,
    #[serde(default)]
    pub print: PrintPrefs,
    #[serde(default)]
    pub library: LibraryPrefs,
    #[serde(default)]
    pub comfort: ComfortPrefs,
}

// ── Comfort ───────────────────────────────────────────────────────────────────

/// What happens after Zerkalo is updated to a new release.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AfterUpdate {
    /// Open the What's New window.
    Window,
    /// A quiet note in the status bar that stays until it is clicked or closed.
    #[default]
    Note,
    /// Say nothing; What's New is still in ☰ → Help & About.
    Nothing,
}

/// What happens when newer writing arrives from an online backup while a
/// document is open.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ArrivingWriting {
    /// Ask before changing what's on screen.
    #[default]
    Ask,
    /// Update open documents straight away (one undo step each).
    Update,
}

/// When spelling mistakes are underlined.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum SpellTiming {
    /// After a short pause — never the word the cursor is in.
    #[default]
    AsIType,
    /// Only in paragraphs the cursor has left.
    AfterParagraph,
    /// Only after asking (F7 or the menu).
    OnRequest,
}

/// When the status bar's live numbers (line and column, word counts) change.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum CounterTiming {
    WhileTyping,
    /// About a second and a half after typing stops.
    #[default]
    WhenPaused,
    Hidden,
}

/// Settings for how much Zerkalo moves, speaks up and changes by itself.
/// Each is its own choice; none of them is a "mode".
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ComfortPrefs {
    #[serde(default)]
    pub after_update: AfterUpdate,
    #[serde(default)]
    pub arriving_writing: ArrivingWriting,
    /// Messages stay on screen until closed instead of timing out.
    #[serde(default)]
    pub messages_stay: bool,
    /// Reduce motion even if the desktop hasn't been asked to.
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default)]
    pub steady_cursor: bool,
    #[serde(default)]
    pub spelling: SpellTiming,
    /// Problems are underlined in a quiet colour rather than error red.
    #[serde(default = "default_true")]
    pub calm_underlines: bool,
    #[serde(default)]
    pub counters: CounterTiming,
    /// Tint the line the cursor is on (only where line numbers show).
    #[serde(default = "default_true")]
    pub highlight_current_line: bool,
    /// "Last time: …" above the text when a document opens.
    #[serde(default = "default_true")]
    pub where_you_left_off: bool,
    /// A short note to self per document, shown in that line.
    #[serde(default)]
    pub notes_for_next_time: bool,
    /// Briefly tint the cursor's line when coming back after a break.
    #[serde(default = "default_true")]
    pub find_cursor_after_break: bool,
    /// How long this writing session has lasted, in the status bar.
    #[serde(default)]
    pub session_clock: bool,
}

impl Default for ComfortPrefs {
    fn default() -> Self {
        Self {
            after_update: AfterUpdate::default(),
            arriving_writing: ArrivingWriting::default(),
            messages_stay: false,
            reduce_motion: false,
            steady_cursor: false,
            spelling: SpellTiming::default(),
            calm_underlines: true,
            counters: CounterTiming::default(),
            highlight_current_line: true,
            where_you_left_off: true,
            notes_for_next_time: false,
            find_cursor_after_break: true,
            session_clock: false,
        }
    }
}

/// How the Library window was left, so it reopens the way it was.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LibraryPrefs {
    /// `modified`, `created`, `opened` or `name`.
    #[serde(default = "default_library_sort")]
    pub sort: String,
    #[serde(default)]
    pub compact: bool,
    /// Whether the sidebar's Authors section is unfolded.
    #[serde(default)]
    pub authors_open: bool,
    /// Keep a copy of labels, projects, pins and notes in the Zerkalo folder
    /// (`.zerkalo/library/`) so they back up and travel with it.
    #[serde(default = "default_true")]
    pub export: bool,
    /// Whether notes go into that copy too. Off unless asked for: a note is
    /// private writing, and the folder may be pushed somewhere other people can
    /// read.
    #[serde(default)]
    pub export_notes: bool,
    /// Whether the one-time "this is now saved in the folder" notice was shown.
    #[serde(default)]
    pub export_announced: bool,
    #[serde(default = "default_library_width")]
    pub width: i32,
    #[serde(default = "default_library_height")]
    pub height: i32,
}

impl Default for LibraryPrefs {
    fn default() -> Self {
        Self {
            sort: default_library_sort(),
            compact: false,
            authors_open: false,
            export: true,
            export_notes: false,
            export_announced: false,
            width: default_library_width(),
            height: default_library_height(),
        }
    }
}

fn default_library_sort() -> String {
    "modified".to_string()
}
fn default_library_width() -> i32 {
    900
}
fn default_library_height() -> i32 {
    650
}

fn default_work_dir() -> PathBuf {
    glib::user_special_dir(glib::UserDirectory::Documents)
        .unwrap_or_else(|| PathBuf::from(shellexpand::tilde("~/Documents").into_owned()))
        .join("Zerkalo")
}

pub fn default_work_dir_pub() -> PathBuf {
    default_work_dir()
}

/// Zerkalo's own subdirectory of the platform data dir (trash, templates,
/// language specs, the welcome-version marker, log files, …). One canonical
/// function rather than each call site independently joining `"zerkalo"`
/// onto `glib::user_data_dir()`, which had drifted into ~9 near-identical
/// copies before this — see `WINDOWS-HARDENING-PLAN.md` Phase 6c.
pub fn zerkalo_data_dir() -> PathBuf {
    glib::user_data_dir().join("zerkalo")
}

/// Zerkalo's own subdirectory of the platform config dir: `config.toml`
/// itself and the Font Manager's per-font preferences file. Companion to
/// `zerkalo_data_dir` — most persistent state lives in the data dir, but a
/// couple of things go here instead, matching what they already did before
/// this consolidation.
pub fn zerkalo_config_dir() -> PathBuf {
    glib::user_config_dir().join("zerkalo")
}

/// Zerkalo's own subdirectory of the platform cache dir (currently just the
/// cached Typst Universe package index).
pub fn zerkalo_cache_dir() -> PathBuf {
    glib::user_cache_dir().join("zerkalo")
}
fn default_debounce_ms() -> u64 {
    800
}
fn default_true() -> bool {
    true
}
fn default_font_size() -> u32 {
    13
}
fn default_font_family() -> String {
    "Monospace".to_string()
}
fn default_tab_width() -> u32 {
    2
}
fn default_preview_zoom() -> f64 {
    1.0
}
fn default_spell_languages() -> Vec<String> {
    vec!["en_CA".to_string()]
}
fn default_line_spacing() -> u32 {
    2
}
fn default_sidebar_width() -> i32 {
    220
}
fn default_preview_split() -> i32 {
    600
}
fn default_sidebar_outline_split() -> i32 {
    260
}
fn default_sidebar_citations_split() -> i32 {
    180
}
fn default_sidebar_packages_split() -> i32 {
    180
}
fn default_auto_save_idle_ms() -> u64 {
    30_000
}
fn default_batch_import_concurrency() -> u32 {
    2
}

impl Default for Config {
    fn default() -> Self {
        Self {
            work_dir: default_work_dir(),
            output_dir: None,
            recent_files: Vec::new(),
            recent_projects: Vec::new(),
            sync_repos: Vec::new(),
            bib_path: None,
            mirror_bibliography: true,
            tell_kartoteka: false,
            cv_elements_path: None,
            custom_csl_path: None,
            debounce_ms: 800,
            fond_pending_move: None,
            auto_compile: false,
            editor_font_size: 13,
            theme: Theme::default(),
            editor_font_family: default_font_family(),
            editor_show_whitespace: false,
            editor_tab_width: 2,
            preview_zoom: 1.0,
            spell_enabled: true,
            spell_autocorrect: false,
            show_technical_details: false,
            spell_languages: default_spell_languages(),
            editor_line_spacing: default_line_spacing(),
            typewriter_scrolling: false,
            high_contrast: false,
            word_count_goal: 0,
            page_limit: 0,
            gost_font: false,
            sidebar_width: default_sidebar_width(),
            preview_split: default_preview_split(),
            sidebar_outline_split: default_sidebar_outline_split(),
            sidebar_citations_split: default_sidebar_citations_split(),
            sidebar_packages_split: default_sidebar_packages_split(),
            sidebar_citations_collapsed: false,
            batch_import_concurrency: default_batch_import_concurrency(),
            last_export_format: 0,
            last_export_dir: None,
            export_open_after: true,
            export_open_in_pereplyot: true,
            export_cited_refs: 0,
            export_pdf_kind: 0,
            recent_searches: Vec::new(),
            active_profile: CompileProfile::default(),
            auto_save_idle_ms: default_auto_save_idle_ms(),
            autosave_document: true,
            github_token: None,
            locked_author: String::new(),
            locked_affiliation: String::new(),
            single_window: false,
            simple_mode: true,
            shown_simple_intro: false,
            simple_layout: false,
            shown_editor_orientation: false,
            setup_done: false,
            history_author: String::new(),
            history_course: String::new(),
            format_bar_visible: true,
            last_used_advanced: false,
            snippets: Vec::new(),
            default_sans_font: String::new(),
            default_serif_font: String::new(),
            print: PrintPrefs::default(),
            library: LibraryPrefs::default(),
            comfort: ComfortPrefs::default(),
        }
    }
}

impl Config {
    pub fn push_recent_search(&mut self, query: String) {
        self.recent_searches.retain(|s| s != &query);
        self.recent_searches.insert(0, query);
        if self.recent_searches.len() > 10 {
            self.recent_searches.truncate(10);
        }
    }
}

impl Config {
    pub fn push_recent(&mut self, path: PathBuf) {
        self.recent_files.retain(|p| p != &path);
        self.recent_files.insert(0, path);
        if self.recent_files.len() > 14 {
            self.recent_files.truncate(14);
        }
    }

    // Population side of `recent_projects` (config.rs) — the field is read and shown in
    // settings_dialog.rs, but nothing calls this to add to it yet, so the list is always empty
    // in practice today. Kept rather than deleted since the field/display half is real and this
    // is the missing other half, not dead code in the usual sense. Worth wiring at the project-open
    // call site if the empty recent-projects list is ever noticed.
    #[allow(dead_code)]
    pub fn push_recent_project(&mut self, path: PathBuf) {
        self.recent_projects.retain(|p| p != &path);
        self.recent_projects.insert(0, path);
        if self.recent_projects.len() > 8 {
            self.recent_projects.truncate(8);
        }
    }
}

// ── The one live Config ───────────────────────────────────────────────────────

thread_local! {
    static SHARED: OnceCell<Rc<RefCell<Config>>> = const { OnceCell::new() };
    /// Set when the config file existed but could not be parsed, so the UI can
    /// tell the user once it has a window to say it in.
    static LOAD_PROBLEM: RefCell<Option<LoadProblem>> = const { RefCell::new(None) };
}

/// A config file that failed to parse, and where the original was preserved.
#[derive(Clone, Debug)]
pub struct LoadProblem {
    pub error: String,
    pub backup: PathBuf,
}

/// Takes the parse problem from startup, if there was one. Returns `Some` at
/// most once — it is reported to the user and then cleared.
pub fn take_load_problem() -> Option<LoadProblem> {
    LOAD_PROBLEM.with(|c| c.borrow_mut().take())
}

/// The process's single live `Config`.
///
/// Every settings read and write goes through this. Previously each dialog did
/// its own `Config::load().unwrap_or_default()` → mutate → `save()` against
/// disk while the main window held a separate in-memory copy, so whichever
/// wrote last silently reverted the other's changes — changing fonts in the
/// setup wizard and then toggling anything in the main window put the fonts
/// back.
pub fn shared() -> Rc<RefCell<Config>> {
    SHARED.with(|cell| {
        cell.get_or_init(|| Rc::new(RefCell::new(Config::load_or_recover())))
            .clone()
    })
}

/// Mutates the shared config and persists it. The closure sees the same
/// instance every other part of the app is holding.
pub fn update(f: impl FnOnce(&mut Config)) -> Result<()> {
    let shared = shared();
    let mut cfg = shared.borrow_mut();
    f(&mut cfg);
    cfg.save()
}

/// Drops the legacy `github_token` line from the config file, leaving every
/// other setting exactly as it is.
fn forget_plaintext_token() {
    let Ok(path) = Config::config_file() else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return;
    };
    let Ok(mut table) = text.parse::<toml::Table>() else {
        return;
    };
    if table.remove("github_token").is_some() {
        if let Ok(out) = toml::to_string(&table) {
            let _ = crate::error::atomic_write(&path, out.as_bytes());
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = Self::config_file()?;
        let text = std::fs::read_to_string(&path)?;
        let mut cfg: Self = toml::from_str(&text)?;
        if let Some(tok) = cfg.github_token.take() {
            // An old config kept the token in plain text. Moving it to the
            // shared Fond sign-in can hang, so it happens off the main thread, and the
            // plain-text copy is removed from the file only once it is stored.
            cfg.github_token = Some(tok.clone());
            std::thread::spawn(move || {
                if crate::secret_store::adopt_github_token(&tok).is_ok() {
                    forget_plaintext_token();
                }
            });
        }
        Ok(cfg)
    }

    /// Loads the config, and if the file exists but cannot be parsed, moves it
    /// aside to a timestamped backup before falling back to defaults.
    ///
    /// Without the backup step, one malformed field meant the whole file parsed
    /// as `Err`, every caller silently substituted `Config::default()`, and the
    /// next save overwrote the user's real settings permanently.
    fn load_or_recover() -> Self {
        match Self::load() {
            Ok(cfg) => cfg,
            Err(e) => {
                // A missing file is the normal first-run case, not a problem.
                let missing = matches!(
                    &e,
                    crate::error::ZerkaloError::Io(io)
                        if io.kind() == std::io::ErrorKind::NotFound
                );
                if !missing {
                    if let Ok(path) = Self::config_file() {
                        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                        let mut name = path.file_name().unwrap_or_default().to_os_string();
                        name.push(format!(".bak-{stamp}"));
                        let backup = path.with_file_name(name);
                        if std::fs::copy(&path, &backup).is_ok() {
                            tracing::error!(
                                "config.toml could not be parsed ({e}); backed up to {}",
                                backup.display()
                            );
                            LOAD_PROBLEM.with(|c| {
                                *c.borrow_mut() = Some(LoadProblem {
                                    error: e.user_message(),
                                    backup,
                                });
                            });
                        }
                    }
                }
                Self::default()
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_file()?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        crate::error::atomic_write(&path, toml::to_string(self)?.as_bytes())?;
        Ok(())
    }

    fn config_file() -> Result<PathBuf> {
        Ok(zerkalo_config_dir().join("config.toml"))
    }
}

// ── Per-project config (.zerkalo/config.toml) ─────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ProjectConfig {
    /// Overrides global bib_path for this project.
    #[serde(default)]
    pub bib_path: Option<PathBuf>,
    /// Overrides global cv_elements_path for this project.
    #[serde(default)]
    pub cv_elements_path: Option<PathBuf>,
    /// Extra arguments appended to `typst compile`.
    #[serde(default)]
    pub compiler_args: Vec<String>,
    /// Override the PDF/PNG output directory (default: /tmp/zerkalo_preview).
    #[serde(default)]
    pub output_dir: Option<PathBuf>,
    /// User-defined file display order (filenames relative to project root).
    /// Files not listed appear after those that are.
    #[serde(default)]
    pub file_order: Vec<String>,
    /// Explicit compilation root (path relative to project root).
    /// When set, overrides the auto-detected root file.
    #[serde(default)]
    pub root_file: Option<PathBuf>,
    /// prefix → completion name last chosen for it in this project, so the
    /// inline suggestion learns the vocabulary of the work in hand rather than
    /// re-guessing from a static ranking every time (VS Code calls the same
    /// idea suggestSelection: recentlyUsedByPrefix).
    #[serde(default)]
    pub completion_picks: std::collections::HashMap<String, String>,
    /// Set when the user dismisses the root-file controls for this project.
    /// A single-file document has no root to choose, so the controls and the
    /// "main.typ detected" banner are just clutter; this keeps them shut and
    /// stops the banner reappearing. The "project" toggle stays in the header,
    /// so turning them back on is one click.
    #[serde(default)]
    pub root_controls_dismissed: bool,
}

impl ProjectConfig {
    pub fn load(project_root: &Path) -> Option<Self> {
        let path = project_root.join(".zerkalo").join("config.toml");
        let content = std::fs::read_to_string(path).ok()?;
        toml::from_str(&content).ok()
    }

    pub fn save(&self, project_root: &Path) -> Result<()> {
        let dir = project_root.join(".zerkalo");
        std::fs::create_dir_all(&dir)?;
        crate::error::atomic_write(&dir.join("config.toml"), toml::to_string(self)?.as_bytes())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_window_defaults_off_and_is_remembered() {
        let old: Config = toml::from_str("").unwrap();
        assert!(!old.single_window);
        let on = Config {
            single_window: true,
            ..Config::default()
        };
        let back: Config = toml::from_str(&toml::to_string(&on).unwrap()).unwrap();
        assert!(back.single_window);
    }

    #[test]
    fn config_default_round_trip() {
        let cfg = Config::default();
        let toml_str = toml::to_string(&cfg).expect("serialize");
        let loaded: Config = toml::from_str(&toml_str).expect("deserialize");
        assert_eq!(cfg.debounce_ms, loaded.debounce_ms);
        assert_eq!(cfg.editor_font_size, loaded.editor_font_size);
        assert_eq!(cfg.editor_tab_width, loaded.editor_tab_width);
        assert_eq!(cfg.auto_compile, loaded.auto_compile);
        assert_eq!(cfg.spell_languages, loaded.spell_languages);
    }

    #[test]
    fn push_recent_deduplicates() {
        let mut cfg = Config::default();
        let p = PathBuf::from("/tmp/a.typ");
        cfg.push_recent(p.clone());
        cfg.push_recent(p.clone());
        assert_eq!(cfg.recent_files.len(), 1);
        assert_eq!(cfg.recent_files[0], p);
    }

    #[test]
    fn push_recent_project_caps_at_eight() {
        let mut cfg = Config::default();
        for i in 0..10 {
            cfg.push_recent_project(PathBuf::from(format!("/tmp/proj{i}")));
        }
        assert_eq!(cfg.recent_projects.len(), 8);
        // Most recent is at index 0
        assert_eq!(cfg.recent_projects[0], PathBuf::from("/tmp/proj9"));
    }

    #[test]
    fn config_with_bib_path_round_trip() {
        let cfg = Config {
            bib_path: Some(PathBuf::from("/home/user/refs.bib")),
            ..Default::default()
        };
        let toml_str = toml::to_string(&cfg).expect("serialize");
        let loaded: Config = toml::from_str(&toml_str).expect("deserialize");
        assert_eq!(loaded.bib_path, cfg.bib_path);
    }

    #[test]
    fn config_with_cv_elements_path_round_trip() {
        let cfg = Config {
            cv_elements_path: Some(PathBuf::from("/home/user/cv-elements.yaml")),
            ..Default::default()
        };
        let toml_str = toml::to_string(&cfg).expect("serialize");
        let loaded: Config = toml::from_str(&toml_str).expect("deserialize");
        assert_eq!(loaded.cv_elements_path, cfg.cv_elements_path);
    }

    #[test]
    fn a_config_from_before_the_library_remembered_anything_gets_its_defaults() {
        let cfg: Config = toml::from_str("").expect("empty config parses");
        assert_eq!(cfg.library.sort, "modified");
        assert!(!cfg.library.compact && !cfg.library.authors_open);
        assert!(
            cfg.library.export,
            "labels and projects are kept in the folder by default"
        );
        assert!(!cfg.library.export_notes, "notes are not, until asked");
        assert_eq!((cfg.library.width, cfg.library.height), (900, 650));
    }

    #[test]
    fn library_prefs_survive_a_round_trip() {
        let mut cfg = Config::default();
        cfg.library.sort = "name".into();
        cfg.library.compact = true;
        cfg.library.width = 1100;
        let back: Config = toml::from_str(&toml::to_string(&cfg).unwrap()).unwrap();
        assert_eq!(back.library.sort, "name");
        assert!(back.library.compact);
        assert_eq!(back.library.width, 1100);
    }

    #[test]
    fn project_config_cv_elements_path_round_trip() {
        let cfg = ProjectConfig {
            cv_elements_path: Some(PathBuf::from("cv-elements.yaml")),
            ..Default::default()
        };
        let toml_str = toml::to_string(&cfg).expect("serialize");
        let loaded: ProjectConfig = toml::from_str(&toml_str).expect("deserialize");
        assert_eq!(loaded.cv_elements_path, cfg.cv_elements_path);
    }

    #[test]
    fn a_config_saved_before_the_sources_menu_still_loads_and_changes_nothing() {
        let old = "bib_path = \"/home/u/Zotero/library.bib\"\ndebounce_ms = 400\n";
        let cfg: Config = toml::from_str(old).expect("an older config file loads");
        assert_eq!(
            cfg.bib_path,
            Some(std::path::PathBuf::from("/home/u/Zotero/library.bib"))
        );
        // The new switches default to "nothing happens until you ask".
        assert!(!cfg.tell_kartoteka);
        assert!(cfg.mirror_bibliography);
    }

    #[test]
    fn a_config_that_still_has_the_old_word_wrap_setting_loads() {
        // Word wrap is always on now; a saved `editor_word_wrap = false` is ignored.
        let old = "editor_word_wrap = false\neditor_font_size = 13\n";
        assert!(toml::from_str::<Config>(old).is_ok());
    }
}
