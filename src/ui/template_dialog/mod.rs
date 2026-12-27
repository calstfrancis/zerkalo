use std::cell::{Cell, RefCell};
use std::fmt::Write as FmtWrite;
use std::path::PathBuf;
use std::rc::Rc;

use chrono::Local;

use adw::prelude::*;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, Label, Notebook, Orientation, Overlay, Picture, PolicyType,
    PositionType, ScrolledWindow, Separator, Spinner, Switch,
};
use libadwaita as adw;

mod generate;
mod headings;
mod layout;
mod parsing;
mod sidecar;
#[cfg(test)]
mod style_tests;
mod util;
pub(crate) use generate::*;
pub(crate) use layout::*;
pub(crate) use parsing::*;
pub(crate) use sidecar::*;
pub(crate) use util::*;

type OnCreateCb = Rc<RefCell<Option<Box<dyn Fn(PathBuf)>>>>;
type OnApplyCb = Rc<RefCell<Option<Box<dyn Fn(String, SidecarSettings)>>>>;
type OnCvElementsCb = Rc<RefCell<Option<Box<dyn Fn(PathBuf)>>>>;

// ── Static data tables ────────────────────────────────────────────────────────

const CITATION_STYLES: &[(&str, &str)] = &[
    ("SBL", "sbl"),
    ("Chicago (Notes-Bib)", "chicago-notes"),
    ("Chicago (Author-Date)", "chicago-author-date"),
    ("MLA", "mla"),
    ("APA 7th", "apa"),
    ("ASA", "asa"),
    ("Turabian", "turabian"),
    ("Harvard", "harvard"),
    ("IEEE", "ieee"),
    ("GOST R 7.0-5 (numeric)", "gost-r-705"),
    ("Vancouver", "vancouver"),
    ("LaTeX Look", "latex"),
];

// CV mode reuses the same "Style" ComboRow (and the same underlying
// `style_idx` field) as citation styles above — the raw index is what
// actually flows through to `generate_cv_template`'s `cv_style` dispatch
// (0=modern, 1=academic, 2=classic, 3=sidebar/Two-Column, 4.. the designs
// in cv-helpers.typ), so this list can never grow longer than
// CITATION_STYLES (see the test cv_styles_fit_in_the_shared_style_row). This table swaps in
// CV-relevant names + descriptions for that row while CV Mode is on, instead
// of showing meaningless citation-style names ("MLA") for what's actually a
// CV style choice.
pub(crate) const CV_STYLE_OPTIONS: &[(&str, &str, &str)] = &[
    ("Modern", "modern", "Clean résumé with colour accents · compact margins"),
    ("Academic", "academic", "Traditional academic CV with ruled section headers"),
    ("Classic", "classic", "Minimal timeless résumé · clean lines, no colour"),
    ("Two-Column", "sidebar", "Full-width Profile summary above a sidebar (Education, Skills & Awards) beside a main Experience column"),
    // The designs below keep their page setup, header and headings in
    // cv-helpers.typ, and show every field Skrizhal stores (location,
    // degree, venue, event, role, language level, DOI).
    ("Ledger", "ledger", "Academic CV with dates in a left column · serif, small-caps headings"),
    ("Timeline", "timeline", "Sans-serif entries down a rail · current roles highlighted"),
    ("Folio", "folio", "Tinted sidebar with contact, education and language levels beside the main column"),
    ("Compact", "compact", "Dense one-page résumé · short sections side by side, tags as keywords"),
    ("Margin", "margin", "Headings hang in a wide left margin · New Computer Modern"),
    ("Broadsheet", "broadsheet", "Bold editorial name, numbered sections, one orange accent"),
    ("Chancel", "chancel", "Centred ministry profile with a statement of call · follows a Skrizhal profile"),
    ("Typescript", "typescript", "Monospaced, plain-text feel · Skrizhal tags beside each entry"),
];

/// The display name for a `@zerkalo-cv-style` key ("sidebar" -> "Two-Column"),
/// falling back to "Modern" like the rest of CV mode does for unknown keys.
pub(crate) fn cv_style_display_name(key: &str) -> &'static str {
    CV_STYLE_OPTIONS
        .iter()
        .find(|(_, k, _)| *k == key)
        .map(|(n, _, _)| *n)
        .unwrap_or("Modern")
}

/// Maps a `@zerkalo-cv-style` key ("modern", "sidebar", "ledger", …)
/// to its index in both `CV_STYLE_OPTIONS` and the citation-style-aliased
/// `style_idx` field — see `CV_STYLE_OPTIONS`'s doc comment.
pub(crate) fn cv_style_index(key: &str) -> Option<usize> {
    CV_STYLE_OPTIONS.iter().position(|(_, k, _)| *k == key)
}

const PAPER_SIZES: &[(&str, &str)] = &[
    ("US Letter", "us-letter"),
    ("A4", "a4"),
    ("A5", "a5"),
    ("Legal", "us-legal"),
    // "us-executive", not "executive" — Typst rejects the latter outright, so
    // choosing this paper size produced a document that couldn't compile.
    ("Executive", "us-executive"),
    ("Custom…", "custom"),
];

const MARGIN_PRESETS: &[&str] = &[
    "Normal (1\" / 1.25\")",
    "Narrow (0.5\" all)",
    "Wide (1\" / 2\")",
    "LaTeX (1.75\" all)",
    "Ross (1.25\" / 33% right)",
    "Custom…",
];

const PAGE_NUM_OPTIONS: &[&str] = &[
    "Bottom center",
    "Bottom right",
    "Top center",
    "Top right",
    "None",
];

const HEADER_OPTIONS: &[&str] = &[
    "None",
    "Title",
    "Author",
    "Current section",
    "Title · Author",
    "Title · Section",
    "Author · Section",
    "Author · Title",
];

// Typst's `leading` is the gap *between* lines, not a line-height multiple, so
// these values can't be 1×/1.5×/2× of anything — they have to be worked out
// from the actual rendered line pitch. Measured at 12 pt Libertinus Serif
// (page height: auto, rendered, pixel heights compared): single spacing is a
// pitch of ~1.35em, so 1.5× needs leading ~1.32em and 2× needs ~2em.
//
// The previous values (0.9em / 1.2em) rendered at ~1.19× and ~1.41× — so a
// document set to "Double", as APA, MLA, Chicago and Turabian all require for
// submission, came out barely wider than 1.4 spacing.
pub(crate) const SPACING_OPTIONS: &[(&str, &str)] = &[
    ("Single", "0.65em"),
    ("1.5 Lines", "1.07em"),
    ("Double", "1.65em"),
];

/// Leading values written by earlier versions, mapped to the option they were
/// then labelled with. Without these, re-opening the dialog on a document set
/// to the old "Double" (`1.2em`) would match no option, leave the row on
/// "Single", and quietly single-space the document on Apply.
const LEGACY_SPACING: &[(&str, usize)] = &[("0.9em", 1), ("1.2em", 2), ("1.32em", 1), ("2em", 2)];

// (display label, Typst color value used as the dropcap's `fill:` argument)
const DROPCAP_COLORS: &[(&str, &str)] = &[
    ("Ink Black (default)", ""),
    ("Vermilion Red", "rgb(\"#a3231f\")"),
    ("Lapis Blue", "rgb(\"#1e3a6e\")"),
    ("Illuminated Gold", "rgb(\"#b8860b\")"),
    ("Verdigris Green", "rgb(\"#2f6d5c\")"),
];

// (display label, Typst numbering pattern)
const NUMBERING_FORMATS: &[(&str, &str)] = &[
    ("Decimal  1.  1.1.  1.1.1.", "1."),
    ("IEEE Roman  I.  I.A.  I.A.1.", "I.A.1."),
    ("Alpha  a.  a.a.  a.a.a.", "a."),
    ("Decimal, no final dot  1  1.1  1.1.1", "1.1"),
];

const ACADEMIC_FONTS: &[&str] = &[
    "Times New Roman",
    "Libertinus Serif",
    "EB Garamond",
    "Palatino",
    "Linux Libertine O",
    "GOST type B",
    "Monospace",
    "New Computer Modern",
    "Other…",
];

const LANGUAGES: &[(&str, &str, &str)] = &[
    (
        "lang_ru",
        "Russian",
        "Cyrillic — sets lang:\"ru\", hyphenation, date locale",
    ),
    (
        "lang_he",
        "Hebrew",
        "Right to left — adds #he[…] for a word and #he-block[…] for a verse",
    ),
    (
        "lang_el",
        "Ancient Greek",
        "Polytonic Greek — adds #el[…], in your body font when it has Greek",
    ),
    (
        "lang_ja",
        "Japanese",
        "CJK — needs Noto Serif CJK JP (install noto-serif-cjk or equivalent)",
    ),
    (
        "lang_sa",
        "Sanskrit / Devanagari",
        "Devanagari — needs Noto Serif Devanagari",
    ),
    ("lang_bo", "Tibetan", "Tibetan — needs Noto Serif Tibetan"),
    (
        "lang_zh",
        "Chinese",
        "CJK — needs Noto Serif CJK SC (install noto-serif-cjk or equivalent)",
    ),
];

/// (id, name, plain-language subtitle, syntax detail for the tooltip).
/// The subtitle is what everyone sees; the call-syntax detail is genuinely
/// useful once you're editing the document by hand, but reads as the
/// densest unexplained code in the whole creation flow if it's always on —
/// so it moves to a tooltip instead of living in the subtitle.
/// tablex is unmaintained and native `table` does what it did. It stays in
/// [`EXTRA_PACKAGES`] so a document that imports it keeps its import.
const RETIRED_PACKAGE: &str = "pkg_tablex";

const EXTRA_PACKAGES: &[(&str, &str, &str, &str)] = &[
    (
        "pkg_droplet",
        "Droplet",
        "Large decorative first-letter (dropcap)",
        "",
    ),
    (
        "pkg_codly",
        "Codly",
        "Enhanced code-block presentation — line numbers, syntax highlighting, and inline \
         annotations.",
        "Enabled once with #show: codly-init.with(); every code block after that is styled \
         automatically, and #codly(...) lets you tweak numbering, radius, and colors.",
    ),
    (
        "pkg_showybox",
        "Showybox",
        "Coloured, bordered callout boxes with optional titles, footers, and shadows.",
        "Call #showybox(title: \"...\")[content] anywhere to wrap content in a styled box — \
         useful for asides, examples, or highlighted notes.",
    ),
    (
        "pkg_gentle",
        "Gentle Clues",
        "Predefined admonition blocks — note, tip, warning, important, and more — each with \
         its own icon and colour.",
        "Use #note[...], #tip[...], #warning[...] directly, or pass title: \"...\" to \
         override the heading.",
    ),
    (
        "pkg_tablex",
        "Tablex",
        "No longer maintained. Typst's own #table() now merges cells, repeats headers across \
         pages and styles lines, so new documents use that instead.",
        "Shown only for a document that already imports tablex, so its tables keep working. \
         Turn it off once its tables use #table().",
    ),
    (
        "pkg_marginalia",
        "Marginalia",
        "Configurable margin notes with smart positioning, plus matching wide-blocks.",
        "Use #note[...] for an annotation placed in the margin — numbered in the same \
         sequence as footnotes and citations — #wideblock[...] to let content spill into \
         the margin, and #notefigure(...) for a captioned figure positioned there.",
    ),
];

// ── Template presets ──────────────────────────────────────────────────────────

struct TemplatePreset {
    name: &'static str,
    description: &'static str,
    style_idx: u32,
    paper_idx: u32,
    margin_idx: u32,
    spacing_idx: u32,
    page_num_pos: u32,
    header_idx: u32,
    include_toc: bool,
    include_abstract: bool,
    include_keywords: bool,
    body_kind: BodyKind,
    poetry_preset: &'static str,
}

// Indices reference CITATION_STYLES, PAPER_SIZES, MARGIN_PRESETS, SPACING_OPTIONS, PAGE_NUM_OPTIONS, HEADER_OPTIONS.
const TEMPLATE_PRESETS: &[TemplatePreset] = &[
    TemplatePreset {
        name: "Generic Academic",
        description: "Chicago Notes-Bib · US Letter · normal margins · 1.5-line spacing · page numbers bottom center",
        style_idx: 1,   // Chicago (Notes-Bib)
        paper_idx: 0,   // US Letter
        margin_idx: 0,  // Normal
        spacing_idx: 1, // 1.5em
        page_num_pos: 0, // bottom center
        header_idx: 0,  // None — the plain baseline preset
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Academic,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "Research Article (APA)",
        description: "APA 7th · US Letter · double-spaced · running head · abstract & keywords",
        style_idx: 4,   // APA 7th
        paper_idx: 0,
        margin_idx: 0,
        spacing_idx: 2, // Double (2.0em)
        page_num_pos: 3, // top right
        header_idx: 1,  // Title — APA's running head
        include_toc: false,
        include_abstract: true,
        include_keywords: true,
        body_kind: BodyKind::Academic,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "GOST R 7.0-5 Technical Report",
        description: "A4 · GOST margins · 1.5-line · section header · ToC included",
        style_idx: 9,   // GOST R 7.0-5
        paper_idx: 1,   // A4
        margin_idx: 0,
        spacing_idx: 1, // 1.5em
        page_num_pos: 0, // bottom center
        header_idx: 3,  // Current section — matches a technical report's running reference
        include_toc: true,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Academic,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "IEEE Conference Paper",
        description: "IEEE · US Letter · narrow margins · single-spaced · two columns · abstract",
        style_idx: 8,   // IEEE
        paper_idx: 0,
        margin_idx: 1,  // Narrow
        spacing_idx: 0, // Single
        page_num_pos: 0, // bottom center
        header_idx: 0,  // None — two-column layout carries the visual identity
        include_toc: false,
        include_abstract: true,
        include_keywords: true,
        body_kind: BodyKind::Academic,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "Academic Letter",
        description: "Actual letter layout — date, recipient, salutation, signature block · US Letter · single-spaced, no page numbers or header",
        style_idx: 0,   // SBL (minimal heading impact)
        paper_idx: 0,
        margin_idx: 0,
        spacing_idx: 0, // Single
        page_num_pos: 4, // None
        header_idx: 0,  // None — a letter doesn't carry a running header
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Letter,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "Book / Long-form",
        description: "Chapter structure · TOC · wide margins · chapter-title header · Chicago footnotes",
        style_idx: 1,   // Chicago (Notes-Bib) — footnotes suit prose
        paper_idx: 0,   // US Letter
        margin_idx: 2,  // Wide (1" / 2")
        spacing_idx: 1, // 1.5em
        page_num_pos: 0, // bottom center
        header_idx: 3,  // Current section — tracks the chapter title down the page
        include_toc: true,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Book,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "CV — Modern",
        description: "Clean résumé with colour accents · A4 · compact margins",
        style_idx: 0,   // 0 = modern in CV context
        paper_idx: 1,   // A4
        margin_idx: 1,  // Narrow
        spacing_idx: 0, // Single
        page_num_pos: 4, // None
        header_idx: 0,  // unused — CVs don't route through header_block
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Cv,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "CV — Academic",
        description: "Traditional academic CV with ruled section headers · A4",
        style_idx: 1,   // 1 = academic in CV context
        paper_idx: 1,   // A4
        margin_idx: 0,  // Normal
        spacing_idx: 0, // Single
        page_num_pos: 0, // bottom center
        header_idx: 0,  // unused — CVs don't route through header_block
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Cv,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "LaTeX Look",
        description: "Computer Modern typography · wide 1.75\" margins · tight leading · author/title header · US Letter",
        style_idx: 11,  // LaTeX Look
        paper_idx: 0,   // US Letter
        margin_idx: 3,  // LaTeX (1.75" all)
        spacing_idx: 0, // ignored — LaTeX Look sets its own leading/spacing
        page_num_pos: 0, // bottom center
        header_idx: 7,  // Author · Title — evokes a classic LaTeX book/report running head
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Academic,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "CV — Classic",
        description: "Minimal timeless résumé · clean lines, no colour · A4",
        style_idx: 2,   // 2 = classic in CV context
        paper_idx: 1,   // A4
        margin_idx: 0,  // Normal
        spacing_idx: 0, // Single
        page_num_pos: 0, // bottom center
        header_idx: 0,  // unused — CVs don't route through header_block
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Cv,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "CV — Two-Column",
        description: "Minimalist, rule-free résumé · full-width Profile summary above a sidebar (Education, Skills & Awards) beside a main Experience column · A4",
        style_idx: 3,   // 3 = sidebar in CV context
        paper_idx: 1,   // A4
        margin_idx: 0,  // Normal (1.5cm x/y for CVs)
        spacing_idx: 0, // Single
        page_num_pos: 4, // None
        header_idx: 0,  // unused — CVs don't route through header_block
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Cv,
        poetry_preset: "",
    },
    TemplatePreset {
        name: "Poetry — Classic",
        description: "Verse set in small-caps titles, optional line numbers, ragged-right lines · US Letter · wide margins · page numbers bottom center",
        style_idx: 1,
        paper_idx: 0,
        margin_idx: 2,
        spacing_idx: 1,
        page_num_pos: 0,
        header_idx: 0,
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Poetry,
        poetry_preset: "classic",
    },
    TemplatePreset {
        name: "Poetry — Elegant",
        description: "Italic swash titles and old-style figures for a lighter page · US Letter · wide margins · page numbers bottom center",
        style_idx: 1,
        paper_idx: 0,
        margin_idx: 2,
        spacing_idx: 1,
        page_num_pos: 0,
        header_idx: 0,
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Poetry,
        poetry_preset: "elegant",
    },
    TemplatePreset {
        name: "Clinical Verbatim",
        description: "A pastoral or clinical conversation set as a numbered script, any number of speakers, with Felt and Note columns and reflection sections · US Letter · normal margins · page numbers bottom center",
        style_idx: 1,
        paper_idx: 0,
        margin_idx: 0,
        spacing_idx: 1,
        page_num_pos: 0,
        header_idx: 0,
        include_toc: false,
        include_abstract: false,
        include_keywords: false,
        body_kind: BodyKind::Verbatim,
        poetry_preset: "",
    },
];

// ── Body kind ─────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) enum BodyKind {
    #[default]
    Academic,
    Book,
    Cv,
    Letter,
    Poetry,
    Verbatim,
}

/// Maps the "book"/"cv"/"letter"/"poetry" wire vocabulary shared by [`SidecarSettings::body_kind`]
/// and [`parse_doc_kind`] back to [`BodyKind`] — anything else (including missing/"academic") is Academic.
pub(crate) fn body_kind_from_key(key: &str) -> BodyKind {
    match key {
        "book" => BodyKind::Book,
        "cv" => BodyKind::Cv,
        "letter" => BodyKind::Letter,
        "poetry" => BodyKind::Poetry,
        "verbatim" => BodyKind::Verbatim,
        _ => BodyKind::Academic,
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct PoetryOptions {
    pub preset: String,
    pub number_every: u32,
}

impl Default for PoetryOptions {
    fn default() -> Self {
        Self {
            preset: "classic".into(),
            number_every: 0,
        }
    }
}

const POETRY_PRESETS: &[(&str, &str)] = &[("Classic", "classic"), ("Elegant", "elegant")];

const POETRY_NUMBERING: &[(&str, u32)] = &[
    ("Off", 0),
    ("Every line", 1),
    ("Every 2nd line", 2),
    ("Every 5th line", 5),
    ("Every 10th line", 10),
];

// ── Settings struct ───────────────────────────────────────────────────────────

pub(crate) struct TemplateSettings {
    title: String,
    subtitle: String,
    author: String,
    affiliation: String,
    course: String,
    professor: String,
    date: String,
    style_idx: usize,
    paper_idx: usize,
    custom_paper_w: String,
    custom_paper_h: String,
    margin_idx: usize,
    custom_margin: String,
    font: String,
    font_size: String,
    spacing: String,
    page_num_pos: u32,
    header_style: u32,
    include_toc: bool,
    toc_depth: u32,
    include_abstract: bool,
    abstract_text: String,
    include_keywords: bool,
    keywords: String,
    heading_numbering: bool,
    numbering_format: String,
    languages: Vec<String>,
    packages: Vec<String>,
    dropcap_font: String,
    dropcap_lines: u32,
    dropcap_color: String,
    body_kind: BodyKind,
    poetry: PoetryOptions,
    bib_path: Option<PathBuf>,
    include_title_page: bool,
    include_bibliography: bool,
    include_rubrics: bool,
    layout: Default::default(),
}

/// Canonical settings persisted as `<stem>.zerkalo.toml` alongside each `.typ` file.
/// This is the single source of truth for "Update template Settings" pre-fill.
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct SidecarSettings {
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub affiliation: String,
    pub course: String,
    #[serde(default)]
    pub professor: String,
    pub date: String,
    pub style: String,
    pub font: String,
    pub font_size: String,
    pub paper: String,
    #[serde(default)]
    pub custom_paper_w: String,
    #[serde(default)]
    pub custom_paper_h: String,
    pub margin: u32,
    #[serde(default)]
    pub custom_margin: String,
    pub spacing: String,
    pub page_numbers: u32,
    #[serde(default)]
    pub header_style: u32,
    pub toc: bool,
    pub toc_depth: u32,
    pub abstract_enabled: bool,
    pub abstract_text: String,
    pub keywords_enabled: bool,
    pub keywords_text: String,
    pub heading_numbering: bool,
    pub numbering_format: String,
    pub languages: Vec<String>,
    pub packages: Vec<String>,
    #[serde(default)]
    pub dropcap_font: String,
    #[serde(default = "default_dropcap_lines")]
    pub dropcap_lines: u32,
    #[serde(default)]
    pub dropcap_color: String,
    pub bib_path: Option<String>,
    #[serde(default = "default_true")]
    pub title_page_enabled: bool,
    #[serde(default = "default_true")]
    pub bibliography_enabled: bool,
    pub body_kind: String,
    /// CV style key ("modern"/"academic"/"classic"/"sidebar"), independent of
    /// `style`'s citation-style keys. Empty on non-CV documents and on
    /// sidecars saved before this field existed — see `build_sidecar` and
    /// `preselect_from_sidecar` for the legacy fallback in that case.
    #[serde(default)]
    pub cv_style: String,
    #[serde(default)]
    pub poetry: PoetryOptions,
    #[serde(default)]
    pub rubrics: bool,
    /// Set by versions whose Rubrics switch starts on. Before them `rubrics`
    /// being off only meant nobody had switched it on, so a template saved
    /// then gets rubrics, as a new template does.
    #[serde(default)]
    pub rubrics_chosen: bool,
    /// Columns, figure placement and captions. Older sidecars have none, and
    /// get the defaults: one column, figures where written, plain captions.
    #[serde(default)]
    pub layout: LayoutOptions,
}

/// A hand-written `Default` impl, not `#[derive(Default)]`: `title_page_enabled`
/// and `bibliography_enabled` must default to `true` — both were emitted
/// unconditionally before either toggle existed — and a derived impl would give
/// every `bool` field `false` regardless of its `#[serde(default = "...")]`
/// (that attribute only governs missing-field deserialization, not this trait).
/// Every other field keeps the same value the derive would have produced.
impl Default for SidecarSettings {
    fn default() -> Self {
        Self {
            title: String::new(),
            subtitle: String::new(),
            author: String::new(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style: String::new(),
            font: String::new(),
            font_size: String::new(),
            paper: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            margin: 0,
            custom_margin: String::new(),
            spacing: String::new(),
            page_numbers: 0,
            header_style: 0,
            toc: false,
            toc_depth: 0,
            abstract_enabled: false,
            abstract_text: String::new(),
            keywords_enabled: false,
            keywords_text: String::new(),
            heading_numbering: false,
            numbering_format: String::new(),
            languages: Vec::new(),
            packages: Vec::new(),
            dropcap_font: String::new(),
            dropcap_lines: 0,
            dropcap_color: String::new(),
            bib_path: None,
            title_page_enabled: true,
            bibliography_enabled: true,
            body_kind: String::new(),
            cv_style: String::new(),
            poetry: PoetryOptions::default(),
            rubrics: false,
            rubrics_chosen: false,
            layout: LayoutOptions::default(),
        }
    }
}

// ── Dialog ────────────────────────────────────────────────────────────────────

type OnLockCb = Rc<RefCell<Option<Box<dyn Fn(String, String)>>>>;
type OnAdvancedToggleCb = Rc<RefCell<Option<Box<dyn Fn(bool)>>>>;

pub struct TemplateDialog {
    window: adw::Window,
    on_create: OnCreateCb,
    on_apply: OnApplyCb,
    on_lock_identity: OnLockCb,
    on_advanced_toggle: OnAdvancedToggleCb,
    apply_btn: Button,
    create_btn: Button,
    intro_banner: adw::Banner,
    /// Every settings widget in the dialog. The `preselect_*` methods below are
    /// thin delegates onto it, so the gallery — which is built before this
    /// struct exists and holds only the form — pre-fills through exactly the
    /// same code path.
    form: FormWidgets,
    cv_elements_row: adw::EntryRow,
    cv_elements_path: Rc<RefCell<Option<PathBuf>>>,
    on_cv_elements_change: OnCvElementsCb,
}

// ── Tab builders ─────────────────────────────────────────────────────────────
// Each builds one notebook page and hands back the widgets the dialog needs to
// read, preselect or wire later. Split out of `TemplateDialog::new`, which was
// 1,247 lines; the tab boundaries were already marked by comment banners there.

struct DocumentTab {
    title_row: adw::EntryRow,
    subtitle_row: adw::EntryRow,
    author_row: adw::EntryRow,
    author_pin: Button,
    affil_row: adw::EntryRow,
    affil_pin: Button,
    course_row: adw::EntryRow,
    professor_row: adw::EntryRow,
    date_row: adw::EntryRow,
    style_row: adw::ComboRow,
    style_group: adw::PreferencesGroup,
    style_model: gtk4::StringList,
    cv_style_model: gtk4::StringList,
}

fn build_document_tab(notebook: &Notebook, cv_switch: &Switch) -> DocumentTab {
    // ── Tab 1: Document ──────────────────────────────────────────────────
    let meta_group = adw::PreferencesGroup::new();
    meta_group.set_title("Metadata");

    let title_row = adw::EntryRow::new();
    title_row.set_title("Title");
    meta_group.add(&title_row);

    let subtitle_row = adw::EntryRow::new();
    subtitle_row.set_title("Subtitle");
    meta_group.add(&subtitle_row);

    let author_row = adw::EntryRow::new();
    author_row.set_title("Author");
    let author_pin = Button::from_icon_name("changes-prevent-symbolic");
    author_pin.add_css_class("flat");
    author_pin.set_tooltip_text(Some("Save as default for new documents"));
    author_pin.update_property(&[gtk4::accessible::Property::Label(
        "Save author as default for new documents",
    )]);
    author_row.add_suffix(&author_pin);
    meta_group.add(&author_row);

    let affil_row = adw::EntryRow::new();
    affil_row.set_title("Affiliation");
    let affil_pin = Button::from_icon_name("changes-prevent-symbolic");
    affil_pin.add_css_class("flat");
    affil_pin.set_tooltip_text(Some("Save as default for new documents"));
    affil_pin.update_property(&[gtk4::accessible::Property::Label(
        "Save affiliation as default for new documents",
    )]);
    affil_row.add_suffix(&affil_pin);
    meta_group.add(&affil_row);

    let course_row = adw::EntryRow::new();
    course_row.set_title("Course / context");
    meta_group.add(&course_row);

    let professor_row = adw::EntryRow::new();
    professor_row.set_title("Professor / instructor");
    meta_group.add(&professor_row);

    let date_row = adw::EntryRow::new();
    date_row.set_title("Date");
    date_row.set_tooltip_text(Some("Leave blank to use today's date automatically"));
    meta_group.add(&date_row);

    let style_group = adw::PreferencesGroup::new();
    style_group.set_title(&glib::markup_escape_text("Citation & heading style"));
    style_group.set_description(Some(
        "The same presets as the header's Style button, applied together with the \
         document settings below when you click Apply.",
    ));

    let style_labels: Vec<&str> = CITATION_STYLES.iter().map(|(n, _)| *n).collect();
    let style_model = gtk4::StringList::new(&style_labels);
    let cv_style_labels: Vec<&str> = CV_STYLE_OPTIONS.iter().map(|(n, _, _)| *n).collect();
    let cv_style_model = gtk4::StringList::new(&cv_style_labels);
    let style_row = adw::ComboRow::new();
    style_row.set_use_markup(false);
    style_row.set_title("Style");
    style_row.set_subtitle("Sets heading formatting and bibliography output");
    style_row.set_model(Some(&style_model));
    style_row.set_selected(0);
    style_group.add(&style_row);
    // While CV Mode is on, this row's model/title/subtitle swap to
    // CV_STYLE_OPTIONS — see the cv_switch handler below — so re-picking
    // a CV style here shows real names ("Two-Column") and a description
    // instead of an unrelated citation style ("MLA").
    {
        let cv_switch_c = cv_switch.clone();
        style_row.connect_selected_notify(move |row| {
            if cv_switch_c.is_active() {
                if let Some((_, _, desc)) = CV_STYLE_OPTIONS.get(row.selected() as usize) {
                    row.set_subtitle(desc);
                }
            }
        });
    }

    let tab1_box = pref_tab_box();
    tab1_box.append(&meta_group);
    tab1_box.append(&style_group);
    notebook.append_page(&tab_scroll(tab1_box), Some(&tab_label("Document")));

    DocumentTab {
        title_row,
        subtitle_row,
        author_row,
        author_pin,
        affil_row,
        affil_pin,
        course_row,
        professor_row,
        date_row,
        style_row,
        style_group,
        style_model,
        cv_style_model,
    }
}

struct LayoutTab {
    paper_row: adw::ComboRow,
    custom_paper_w_row: adw::SpinRow,
    custom_paper_h_row: adw::SpinRow,
    margin_row: adw::ComboRow,
    custom_margin_row: adw::SpinRow,
    pnum_row: adw::ComboRow,
    header_row: adw::ComboRow,
    font_row: adw::ComboRow,
    custom_font_row: adw::EntryRow,
    font_size_row: adw::ComboRow,
    custom_font_size_row: adw::SpinRow,
    spacing_row: adw::ComboRow,
    layout_rows: LayoutRows,
    available_fonts: Vec<String>,
    default_fonts_cfg: crate::config::Config,
    default_font_idx: u32,
}

fn build_layout_tab(notebook: &Notebook) -> LayoutTab {
    // ── Tab 2: Layout ────────────────────────────────────────────────────
    let page_group = adw::PreferencesGroup::new();
    page_group.set_title("Page");

    let paper_labels: Vec<&str> = PAPER_SIZES.iter().map(|(n, _)| *n).collect();
    let paper_model = gtk4::StringList::new(&paper_labels);
    let paper_row = adw::ComboRow::new();
    paper_row.set_title("Paper size");
    paper_row.set_model(Some(&paper_model));
    paper_row.set_selected(0);
    page_group.add(&paper_row);

    let custom_paper_w_row = adw::SpinRow::with_range(50.0, 1200.0, 1.0);
    custom_paper_w_row.set_title("Custom width (mm)");
    custom_paper_w_row.set_value(210.0);
    custom_paper_w_row.set_visible(false);
    page_group.add(&custom_paper_w_row);

    let custom_paper_h_row = adw::SpinRow::with_range(50.0, 1200.0, 1.0);
    custom_paper_h_row.set_title("Custom height (mm)");
    custom_paper_h_row.set_value(297.0);
    custom_paper_h_row.set_visible(false);
    page_group.add(&custom_paper_h_row);

    let paper_row_c = paper_row.clone();
    let cpw = custom_paper_w_row.clone();
    let cph = custom_paper_h_row.clone();
    let custom_paper_idx = (PAPER_SIZES.len() - 1) as u32;
    paper_row_c.connect_selected_notify(move |r| {
        let is_custom = r.selected() == custom_paper_idx;
        cpw.set_visible(is_custom);
        cph.set_visible(is_custom);
    });

    let margin_model = gtk4::StringList::new(MARGIN_PRESETS);
    let margin_row = adw::ComboRow::new();
    margin_row.set_title("Margins");
    margin_row.set_model(Some(&margin_model));
    margin_row.set_selected(0);
    page_group.add(&margin_row);

    let custom_margin_row = adw::SpinRow::with_range(0.1, 5.0, 0.05);
    custom_margin_row.set_title("Custom margin (in, all sides)");
    custom_margin_row.set_digits(2);
    custom_margin_row.set_value(1.0);
    custom_margin_row.set_visible(false);
    page_group.add(&custom_margin_row);

    let margin_row_c = margin_row.clone();
    let cmr = custom_margin_row.clone();
    let custom_margin_idx = (MARGIN_PRESETS.len() - 1) as u32;
    margin_row_c
        .connect_selected_notify(move |r| cmr.set_visible(r.selected() == custom_margin_idx));

    let pnum_model = gtk4::StringList::new(PAGE_NUM_OPTIONS);
    let pnum_row = adw::ComboRow::new();
    pnum_row.set_title("Page numbers");
    pnum_row.set_model(Some(&pnum_model));
    pnum_row.set_selected(0);
    page_group.add(&pnum_row);

    let header_model = gtk4::StringList::new(HEADER_OPTIONS);
    let header_row = adw::ComboRow::new();
    header_row.set_title("Running header");
    header_row.set_model(Some(&header_model));
    header_row.set_selected(0);
    page_group.add(&header_row);

    let typo_group = adw::PreferencesGroup::new();
    typo_group.set_title("Typography");

    let available_fonts = build_font_list();
    let font_labels: Vec<&str> = available_fonts.iter().map(|s| s.as_str()).collect();
    let font_model = gtk4::StringList::new(&font_labels);
    let font_row = adw::ComboRow::new();
    font_row.set_title("Body font");
    font_row.set_model(Some(&font_model));
    // Onboarding's default serif/sans fonts (Setup & Onboarding -> Default
    // Fonts) take priority; "Times New Roman" is the fallback for anyone
    // who hasn't set one. The CV toggle below re-selects to the sans
    // default while it's on, since résumés commonly go sans-serif.
    let default_fonts_cfg = crate::config::shared().borrow().clone();
    let default_font_idx = available_fonts
        .iter()
        .position(|f| f == &default_fonts_cfg.default_serif_font)
        .or_else(|| available_fonts.iter().position(|f| f == "Times New Roman"))
        .unwrap_or(0) as u32;
    font_row.set_selected(default_font_idx);
    typo_group.add(&font_row);

    let custom_font_row = adw::EntryRow::new();
    custom_font_row.set_title("Custom font name");
    custom_font_row.set_visible(false);
    typo_group.add(&custom_font_row);

    let font_row_c = font_row.clone();
    let cfr = custom_font_row.clone();
    let font_count = available_fonts.len();
    let other_idx = (font_count - 1) as u32;
    font_row_c.connect_selected_notify(move |r| cfr.set_visible(r.selected() == other_idx));

    let font_size_model = gtk4::StringList::new(&["10 pt", "11 pt", "12 pt", "14 pt", "Custom…"]);
    let font_size_row = adw::ComboRow::new();
    font_size_row.set_title("Font size");
    font_size_row.set_model(Some(&font_size_model));
    font_size_row.set_selected(2); // 12pt default
    typo_group.add(&font_size_row);

    let custom_font_size_row = adw::SpinRow::with_range(6.0, 72.0, 1.0);
    custom_font_size_row.set_title("Custom size (pt)");
    custom_font_size_row.set_value(12.0);
    custom_font_size_row.set_visible(false);
    typo_group.add(&custom_font_size_row);

    let font_size_row_c = font_size_row.clone();
    let cfs = custom_font_size_row.clone();
    const CUSTOM_FONT_SIZE_IDX: u32 = 4;
    font_size_row_c
        .connect_selected_notify(move |r| cfs.set_visible(r.selected() == CUSTOM_FONT_SIZE_IDX));

    let spacing_labels: Vec<&str> = SPACING_OPTIONS.iter().map(|(n, _)| *n).collect();
    let spacing_model = gtk4::StringList::new(&spacing_labels);
    let spacing_row = adw::ComboRow::new();
    spacing_row.set_title("Line spacing");
    spacing_row.set_model(Some(&spacing_model));
    spacing_row.set_selected(1);
    typo_group.add(&spacing_row);

    let (columns_group, captions_group, layout_rows) = build_layout_rows();

    let tab2_box = pref_tab_box();
    tab2_box.append(&page_group);
    tab2_box.append(&typo_group);
    tab2_box.append(&columns_group);
    tab2_box.append(&captions_group);
    notebook.append_page(&tab_scroll(tab2_box), Some(&tab_label("Layout")));

    LayoutTab {
        paper_row,
        custom_paper_w_row,
        custom_paper_h_row,
        margin_row,
        custom_margin_row,
        pnum_row,
        header_row,
        font_row,
        custom_font_row,
        font_size_row,
        custom_font_size_row,
        spacing_row,
        layout_rows,
        available_fonts,
        default_fonts_cfg,
        default_font_idx,
    }
}

/// The Layout tab's columns and captions rows.
#[derive(Clone)]
struct LayoutRows {
    columns: adw::ComboRow,
    gutter: adw::ComboRow,
    figures: adw::ComboRow,
    caption_size: adw::ComboRow,
    caption_label: adw::ComboRow,
    caption_text: adw::ComboRow,
}

impl LayoutRows {
    fn collect(&self) -> LayoutOptions {
        LayoutOptions {
            columns: option_value(COLUMN_OPTIONS, self.columns.selected(), 1),
            gutter: option_value(GUTTER_OPTIONS, self.gutter.selected(), "").to_string(),
            figures: option_value(FIGURE_FLOW_OPTIONS, self.figures.selected(), "here").to_string(),
            caption_size: option_value(CAPTION_SIZE_OPTIONS, self.caption_size.selected(), "")
                .to_string(),
            caption_label: option_value(
                CAPTION_LABEL_OPTIONS,
                self.caption_label.selected(),
                "plain",
            )
            .to_string(),
            caption_text: option_value(CAPTION_TEXT_OPTIONS, self.caption_text.selected(), "plain")
                .to_string(),
        }
    }

    fn set(&self, l: &LayoutOptions) {
        self.columns
            .set_selected(option_index(COLUMN_OPTIONS, l.columns));
        self.gutter
            .set_selected(option_index(GUTTER_OPTIONS, l.gutter.as_str()));
        self.figures
            .set_selected(option_index(FIGURE_FLOW_OPTIONS, l.figures.as_str()));
        self.caption_size
            .set_selected(option_index(CAPTION_SIZE_OPTIONS, l.caption_size.as_str()));
        self.caption_label.set_selected(option_index(
            CAPTION_LABEL_OPTIONS,
            l.caption_label.as_str(),
        ));
        self.caption_text
            .set_selected(option_index(CAPTION_TEXT_OPTIONS, l.caption_text.as_str()));
    }
}

fn layout_combo<T>(title: &str, subtitle: Option<&str>, options: &[(&str, T)]) -> adw::ComboRow {
    let row = adw::ComboRow::new();
    row.set_title(title);
    if let Some(sub) = subtitle {
        row.set_subtitle(sub);
    }
    let labels: Vec<&str> = options.iter().map(|(n, _)| *n).collect();
    row.set_model(Some(&gtk4::StringList::new(&labels)));
    row
}

fn build_layout_rows() -> (adw::PreferencesGroup, adw::PreferencesGroup, LayoutRows) {
    let columns_group = adw::PreferencesGroup::new();
    columns_group.set_title("Columns and figures");
    columns_group.set_description(Some(
        "The columns button on the format bar changes these too. Click inside one figure there to place just that figure.",
    ));
    let columns = layout_combo(
        "Columns",
        Some("IEEE is always two columns"),
        COLUMN_OPTIONS,
    );
    let gutter = layout_combo("Gap between columns", None, GUTTER_OPTIONS);
    gutter.set_selected(option_index(GUTTER_OPTIONS, ""));
    gutter.set_sensitive(false);
    {
        let g = gutter.clone();
        columns.connect_selected_notify(move |r| g.set_sensitive(r.selected() > 0));
    }
    let figures = layout_combo(
        "Figures and tables",
        Some("Floating ones move to the top or bottom so the text runs on unbroken"),
        FIGURE_FLOW_OPTIONS,
    );
    columns_group.add(&columns);
    columns_group.add(&gutter);
    columns_group.add(&figures);

    let captions_group = adw::PreferencesGroup::new();
    captions_group.set_title("Captions");
    captions_group.set_description(Some("For images, tables and every other figure"));
    let caption_size = layout_combo("Text size", None, CAPTION_SIZE_OPTIONS);
    let caption_label = layout_combo(
        "Label",
        Some("The \u{201c}Figure 1:\u{201d} part"),
        CAPTION_LABEL_OPTIONS,
    );
    let caption_text = layout_combo("Caption words", None, CAPTION_TEXT_OPTIONS);
    captions_group.add(&caption_size);
    captions_group.add(&caption_label);
    captions_group.add(&caption_text);

    (
        columns_group,
        captions_group,
        LayoutRows {
            columns,
            gutter,
            figures,
            caption_size,
            caption_label,
            caption_text,
        },
    )
}

struct SectionsTab {
    title_page_row: adw::SwitchRow,
    bibliography_row: adw::SwitchRow,
    rubrics_row: adw::SwitchRow,
    toc_row: adw::SwitchRow,
    toc_depth_row: adw::ComboRow,
    abstract_row: adw::SwitchRow,
    abstract_text_row: adw::EntryRow,
    keywords_row: adw::SwitchRow,
    keywords_text_row: adw::EntryRow,
    heading_numbering_row: adw::SwitchRow,
    heading_format_row: adw::ComboRow,
    poetry_group: adw::PreferencesGroup,
    poetry_preset_row: adw::ComboRow,
    poetry_numbering_row: adw::ComboRow,
    scroll: ScrolledWindow,
}

fn build_sections_tab(notebook: &Notebook) -> SectionsTab {
    // ── Tab 3: Sections ──────────────────────────────────────────────────
    let sec_group = adw::PreferencesGroup::new();
    sec_group.set_title("Document sections");

    let title_page_row = adw::SwitchRow::new();
    title_page_row.set_title("Title page");
    title_page_row.set_subtitle("Letters use a letterhead and verbatims their own heading instead, regardless of this toggle");
    title_page_row.set_active(true);
    sec_group.add(&title_page_row);

    let bibliography_row = adw::SwitchRow::new();
    bibliography_row.set_title("Bibliography");
    bibliography_row
        .set_subtitle("Only emitted when a bibliography file is attached, via the Citations panel");
    bibliography_row.set_active(true);
    sec_group.add(&bibliography_row);

    let toc_row = adw::SwitchRow::new();
    toc_row.set_title("Table of contents");
    toc_row.set_active(false);
    sec_group.add(&toc_row);

    let toc_depth_labels = gtk4::StringList::new(&["1 level", "2 levels", "3 levels"]);
    let toc_depth_row = adw::ComboRow::new();
    toc_depth_row.set_title("Contents depth");
    toc_depth_row.set_model(Some(&toc_depth_labels));
    toc_depth_row.set_selected(1);
    toc_depth_row.set_sensitive(false);
    sec_group.add(&toc_depth_row);

    {
        let dr = toc_depth_row.clone();
        toc_row.connect_active_notify(move |r| dr.set_sensitive(r.is_active()));
    }

    let abstract_row = adw::SwitchRow::new();
    abstract_row.set_title("Abstract");
    abstract_row.set_active(false);
    sec_group.add(&abstract_row);

    let abstract_text_row = adw::EntryRow::new();
    abstract_text_row.set_title("Abstract text");
    abstract_text_row.set_visible(false);
    sec_group.add(&abstract_text_row);

    {
        let atr = abstract_text_row.clone();
        abstract_row.connect_active_notify(move |r| atr.set_visible(r.is_active()));
    }

    let keywords_row = adw::SwitchRow::new();
    keywords_row.set_title("Keywords line");
    keywords_row.set_active(false);
    sec_group.add(&keywords_row);

    let keywords_text_row = adw::EntryRow::new();
    keywords_text_row.set_title("Keywords (comma-separated)");
    keywords_text_row.set_visible(false);
    sec_group.add(&keywords_text_row);

    {
        let ktr = keywords_text_row.clone();
        keywords_row.connect_active_notify(move |r| ktr.set_visible(r.is_active()));
    }

    let heading_numbering_row = adw::SwitchRow::new();
    heading_numbering_row.set_title("Numbered headings");
    heading_numbering_row.set_subtitle("e.g. 1. Introduction, 1.1 Background");
    heading_numbering_row.set_active(false);
    sec_group.add(&heading_numbering_row);

    let heading_format_row = adw::ComboRow::new();
    heading_format_row.set_title("Numbering format");
    heading_format_row.set_model(Some(&gtk4::StringList::new(
        &NUMBERING_FORMATS
            .iter()
            .map(|(n, _)| *n)
            .collect::<Vec<_>>(),
    )));
    heading_format_row.set_visible(false);
    sec_group.add(&heading_format_row);

    // Show/hide format row when numbering is toggled
    {
        let hfr = heading_format_row.clone();
        heading_numbering_row.connect_active_notify(move |sw| {
            hfr.set_visible(sw.is_active());
        });
    }

    let poetry_group = adw::PreferencesGroup::new();
    poetry_group.set_title("Poetry");
    poetry_group.set_visible(false);

    let poetry_preset_row = adw::ComboRow::new();
    poetry_preset_row.set_title("Verse style");
    poetry_preset_row.set_subtitle("How poem titles, dedications and line numbers are set");
    poetry_preset_row.set_model(Some(&gtk4::StringList::new(
        &POETRY_PRESETS.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
    )));
    poetry_group.add(&poetry_preset_row);

    let poetry_numbering_row = adw::ComboRow::new();
    poetry_numbering_row.set_title("Line numbers");
    poetry_numbering_row.set_model(Some(&gtk4::StringList::new(
        &POETRY_NUMBERING.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
    )));
    poetry_group.add(&poetry_numbering_row);

    let liturgy_group = adw::PreferencesGroup::new();
    liturgy_group.set_title("Liturgy");
    let rubrics_row = adw::SwitchRow::new();
    rubrics_row.set_title("Rubrics");
    rubrics_row.set_subtitle(
        "Instructions for whoever leads, in crimson italic: #rubric[The people stand]",
    );
    // On for a new template, like scratch notes; a document Zerkalo already
    // made gets its own state from its text (see preselect_rubrics).
    rubrics_row.set_active(true);
    liturgy_group.add(&rubrics_row);

    let tab3_box = pref_tab_box();
    tab3_box.append(&sec_group);
    tab3_box.append(&liturgy_group);
    tab3_box.append(&poetry_group);
    let tab3_scroll = tab_scroll(tab3_box);
    notebook.append_page(&tab3_scroll, Some(&tab_label("Sections")));

    SectionsTab {
        title_page_row,
        bibliography_row,
        rubrics_row,
        toc_row,
        toc_depth_row,
        abstract_row,
        abstract_text_row,
        keywords_row,
        keywords_text_row,
        heading_numbering_row,
        heading_format_row,
        poetry_group,
        poetry_preset_row,
        poetry_numbering_row,
        scroll: tab3_scroll,
    }
}

fn build_languages_tab(notebook: &Notebook) -> Vec<(String, adw::SwitchRow)> {
    // ── Tab 4: Languages ─────────────────────────────────────────────────
    let lang_group = adw::PreferencesGroup::new();
    lang_group.set_title("Language support");
    lang_group.set_description(Some(
        "Enable the scripts used in your document. Each loads the correct \
         font hint and text-direction setting.",
    ));

    let mut lang_switches: Vec<(String, adw::SwitchRow)> = Vec::new();
    for (key, name, desc) in LANGUAGES {
        let sw = adw::SwitchRow::new();
        sw.set_title(name);
        sw.set_subtitle(desc);
        sw.set_active(false);
        lang_group.add(&sw);
        lang_switches.push((key.to_string(), sw));
    }

    let tab4_box = pref_tab_box();
    tab4_box.append(&lang_group);
    notebook.append_page(&tab_scroll(tab4_box), Some(&tab_label("Languages")));

    lang_switches
}

struct PackagesTab {
    pkg_switches: Vec<(String, adw::SwitchRow)>,
    dropcap_expander: adw::ExpanderRow,
    dropcap_font_row: adw::ComboRow,
    dropcap_lines_row: adw::ComboRow,
    dropcap_color_row: adw::ComboRow,
    scroll: ScrolledWindow,
}

fn build_packages_tab(notebook: &Notebook) -> PackagesTab {
    // ── Tab 5: Packages ──────────────────────────────────────────────────
    let pkg_group = adw::PreferencesGroup::new();
    pkg_group.set_title("Extra packages");
    pkg_group.set_description(Some(
        "Adds #import statements to the generated template. \
         You can add more packages manually at any time.",
    ));

    let mut pkg_switches: Vec<(String, adw::SwitchRow)> = Vec::new();

    // ── Droplet: ExpanderRow with font + lines children ───────────────────
    let dropcap_expander = adw::ExpanderRow::new();
    dropcap_expander.set_title("Droplet");
    dropcap_expander.set_subtitle(
        "Large decorative first-letter for an opening paragraph. Wraps it automatically \
         around the rest of the paragraph's text — no markup needed beyond enabling it here.",
    );
    dropcap_expander.set_subtitle_lines(0);
    dropcap_expander.set_show_enable_switch(true);
    dropcap_expander.set_enable_expansion(false);
    pkg_group.add(&dropcap_expander);

    let droplet_hidden_sw = adw::SwitchRow::new();
    droplet_hidden_sw.set_active(false);
    {
        let sw_c = droplet_hidden_sw.clone();
        dropcap_expander.connect_notify_local(Some("enable-expansion"), move |exp, _| {
            sw_c.set_active(exp.enables_expansion());
        });
    }
    pkg_switches.push(("pkg_droplet".to_string(), droplet_hidden_sw));

    let dropcap_font_list: Vec<String> = {
        let mut v = vec!["(use body font)".to_string()];
        v.extend(build_font_list().into_iter().filter(|f| f != "Other…"));
        v
    };
    let dropcap_font_labels: Vec<&str> = dropcap_font_list.iter().map(|s| s.as_str()).collect();
    let dropcap_font_row = adw::ComboRow::new();
    dropcap_font_row.set_title("Font");
    dropcap_font_row.set_subtitle("Decorative font for the large first letter");
    dropcap_font_row.set_model(Some(&gtk4::StringList::new(&dropcap_font_labels)));
    dropcap_font_row.set_selected(0);
    dropcap_expander.add_row(&dropcap_font_row);

    let dropcap_lines_row = adw::ComboRow::new();
    dropcap_lines_row.set_title("Height");
    dropcap_lines_row.set_subtitle("How many lines tall the dropcap should be");
    dropcap_lines_row.set_model(Some(&gtk4::StringList::new(&[
        "2 lines", "3 lines", "4 lines", "5 lines", "6 lines",
    ])));
    dropcap_lines_row.set_selected(1); // 3 lines default
    dropcap_expander.add_row(&dropcap_lines_row);

    let dropcap_color_labels: Vec<&str> = DROPCAP_COLORS.iter().map(|(l, _)| *l).collect();
    let dropcap_color_row = adw::ComboRow::new();
    dropcap_color_row.set_title("Color");
    dropcap_color_row.set_subtitle("Ink color for the large first letter");
    dropcap_color_row.set_model(Some(&gtk4::StringList::new(&dropcap_color_labels)));
    dropcap_color_row.set_selected(0);
    dropcap_expander.add_row(&dropcap_color_row);

    // ── Other extra packages ──────────────────────────────────────────────
    for (key, name, desc, syntax) in EXTRA_PACKAGES
        .iter()
        .filter(|(k, _, _, _)| *k != "pkg_droplet")
    {
        let sw = adw::SwitchRow::new();
        sw.set_title(name);
        sw.set_subtitle(desc);
        sw.set_subtitle_lines(0);
        sw.set_active(false);
        if !syntax.is_empty() {
            sw.set_tooltip_text(Some(syntax));
        }
        if *key == RETIRED_PACKAGE {
            // Offered only to a document that already imports it.
            sw.set_visible(false);
            sw.connect_active_notify(|sw| {
                if sw.is_active() {
                    sw.set_visible(true);
                }
            });
        }
        pkg_group.add(&sw);
        pkg_switches.push((key.to_string(), sw));
    }

    let tab5_box = pref_tab_box();
    tab5_box.append(&pkg_group);
    let tab5_scroll = tab_scroll(tab5_box);
    notebook.append_page(&tab5_scroll, Some(&tab_label("Packages")));

    PackagesTab {
        pkg_switches,
        dropcap_expander,
        dropcap_font_row,
        dropcap_lines_row,
        dropcap_color_row,
        scroll: tab5_scroll,
    }
}

/// Lives in the Template tab's left column beside the preset list, shown only
/// in CV Mode, rather than a separate bar that cramped the rest of the dialog.
fn build_cv_elements_group(
    window: &adw::Window,
    cv_elements_path: &Rc<RefCell<Option<PathBuf>>>,
    on_cv_elements_change: &OnCvElementsCb,
) -> (adw::PreferencesGroup, adw::EntryRow) {
    // ── Skrizhal CV elements group — lives in the Template tab's left
    // column alongside the preset list, shown only in CV Mode, instead of
    // a separate bar that cramped the rest of the dialog.
    let cv_elements_group = adw::PreferencesGroup::new();
    cv_elements_group.set_title("Skrizhal CV elements");
    cv_elements_group.set_description(Some(
        "A YAML file of jobs, degrees, awards, etc. from Skrizhal (a separate reference-manager \
         app) — used to fill in this CV instead of a bibliography.",
    ));
    cv_elements_group.set_visible(false);

    let cv_elements_row = adw::EntryRow::new();
    cv_elements_row.set_title("Skrizhal file");
    let cv_browse_btn = Button::from_icon_name("document-open-symbolic");
    cv_browse_btn.set_valign(Align::Center);
    cv_browse_btn.add_css_class("flat");
    cv_browse_btn.set_tooltip_text(Some("Browse for a Skrizhal file"));
    cv_browse_btn.update_property(&[gtk4::accessible::Property::Label(
        "Browse for a Skrizhal file",
    )]);
    cv_elements_row.add_suffix(&cv_browse_btn);
    cv_elements_group.add(&cv_elements_row);

    {
        let row_c = cv_elements_row.clone();
        let win_c = window.clone();
        let path_c = cv_elements_path.clone();
        let on_change_c = on_cv_elements_change.clone();
        cv_browse_btn.connect_clicked(move |_| {
            let row2 = row_c.clone();
            let path2 = path_c.clone();
            let on_change2 = on_change_c.clone();
            let fd = gtk4::FileDialog::new();
            let filter = gtk4::FileFilter::new();
            filter.set_name(Some("YAML files (*.yaml, *.yml)"));
            filter.add_pattern("*.yaml");
            filter.add_pattern("*.yml");
            let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
            filters.append(&filter);
            fd.set_filters(Some(&filters));
            fd.open(
                Some(&win_c),
                None::<&gtk4::gio::Cancellable>,
                move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            row2.set_text(path.to_str().unwrap_or(""));
                            *path2.borrow_mut() = Some(path.clone());
                            if let Some(f) = on_change2.borrow().as_ref() {
                                f(path);
                            }
                        }
                    }
                },
            );
        });
    }

    (cv_elements_group, cv_elements_row)
}

/// Every widget the three "read the form" paths need. They previously each
/// cloned all 35 of them and repeated the same ~70-line `TemplateSettings`
/// literal; the three copies were identical bar whitespace and one closure
/// parameter name.
#[derive(Clone)]
struct FormWidgets {
    title: adw::EntryRow,
    subtitle: adw::EntryRow,
    author: adw::EntryRow,
    affil: adw::EntryRow,
    course: adw::EntryRow,
    professor: adw::EntryRow,
    date: adw::EntryRow,
    style: adw::ComboRow,
    paper: adw::ComboRow,
    custom_paper_w: adw::SpinRow,
    custom_paper_h: adw::SpinRow,
    margin: adw::ComboRow,
    custom_margin: adw::SpinRow,
    font: adw::ComboRow,
    custom_font: adw::EntryRow,
    font_size: adw::ComboRow,
    custom_font_size: adw::SpinRow,
    spacing: adw::ComboRow,
    pnum: adw::ComboRow,
    header: adw::ComboRow,
    toc: adw::SwitchRow,
    toc_depth: adw::ComboRow,
    abstract_sw: adw::SwitchRow,
    abstract_text: adw::EntryRow,
    keywords: adw::SwitchRow,
    keywords_text: adw::EntryRow,
    heading_num: adw::SwitchRow,
    heading_fmt: adw::ComboRow,
    poetry_group: adw::PreferencesGroup,
    poetry_preset: adw::ComboRow,
    poetry_numbering: adw::ComboRow,
    langs: Vec<(String, adw::SwitchRow)>,
    pkgs: Vec<(String, adw::SwitchRow)>,
    dropcap_expander: adw::ExpanderRow,
    dropcap_font: adw::ComboRow,
    dropcap_lines: adw::ComboRow,
    dropcap_color: adw::ComboRow,
    cv_switch: Switch,
    body_kind: Rc<RefCell<BodyKind>>,
    bib_path: Rc<RefCell<Option<PathBuf>>>,
    title_page: adw::SwitchRow,
    bibliography: adw::SwitchRow,
    rubrics: adw::SwitchRow,
    layout: LayoutRows,
    style_defaults_on: Rc<Cell<bool>>,
}

impl FormWidgets {
    /// What picking a citation style does to the layout rows: margins, line
    /// spacing, font size, page number and heading numbering move to what the
    /// style asks for. Every row stays editable afterwards.
    fn apply_style_defaults(&self, style_key: &str) {
        let spec = crate::style_spec::style_spec(style_key);
        if let Some(m) = spec.margin_in {
            self.set_margin(MARGIN_PRESETS.len() - 1, m);
        }
        self.spacing.set_selected(spec.spacing_idx as u32);
        self.font_size.set_selected(spec.font_size_idx);
        self.pnum.set_selected(spec.page_num);
        match style_key {
            "ieee" => {
                self.set_heading_numbering(true);
                self.set_heading_format("I.A.1.");
            }
            "gost-r-705" => {
                self.set_heading_numbering(true);
                self.set_heading_format("1.1");
            }
            _ => self.set_heading_numbering(false),
        }
    }

    fn collect_layout(&self) -> LayoutOptions {
        self.layout.collect()
    }

    fn set_layout(&self, layout: &LayoutOptions) {
        self.layout.set(layout);
    }

    fn collect(&self) -> TemplateSettings {
        let font_idx = self.font.selected() as usize;
        let available_fonts_inner = build_font_list();
        let font = if font_idx >= available_fonts_inner.len().saturating_sub(1) {
            let s = self.custom_font.text().to_string();
            if s.is_empty() {
                "Times New Roman".to_string()
            } else {
                s
            }
        } else {
            available_fonts_inner
                .get(font_idx)
                .cloned()
                .unwrap_or_else(|| "Times New Roman".to_string())
        };

        let font_size = resolve_font_size(self.font_size.selected(), self.custom_font_size.value());

        let toc_depth = match self.toc_depth.selected() {
            0 => 1u32,
            2 => 3,
            _ => 2,
        };

        TemplateSettings {
            title: self.title.text().to_string(),
            subtitle: self.subtitle.text().to_string(),
            author: self.author.text().to_string(),
            affiliation: self.affil.text().to_string(),
            course: self.course.text().to_string(),
            professor: self.professor.text().to_string(),
            date: self.date.text().to_string(),
            style_idx: self.style.selected() as usize,
            paper_idx: self.paper.selected() as usize,
            custom_paper_w: (self.custom_paper_w.value() as i64).to_string(),
            custom_paper_h: (self.custom_paper_h.value() as i64).to_string(),
            margin_idx: self.margin.selected() as usize,
            custom_margin: format!("{:.2}", self.custom_margin.value()),
            font,
            font_size,
            spacing: SPACING_OPTIONS
                .get(self.spacing.selected() as usize)
                .map(|(_, v)| v.to_string())
                .unwrap_or_else(|| "1.5em".to_string()),
            page_num_pos: self.pnum.selected(),
            header_style: self.header.selected(),
            include_title_page: self.title_page.is_active(),
            include_bibliography: self.bibliography.is_active(),
            include_rubrics: self.rubrics.is_active(),
            layout: self.collect_layout(),
            include_toc: self.toc.is_active(),
            toc_depth,
            include_abstract: self.abstract_sw.is_active(),
            abstract_text: self.abstract_text.text().to_string(),
            include_keywords: self.keywords.is_active(),
            keywords: self.keywords_text.text().to_string(),
            heading_numbering: self.heading_num.is_active(),
            numbering_format: NUMBERING_FORMATS
                .get(self.heading_fmt.selected() as usize)
                .map(|(_, p)| p.to_string())
                .unwrap_or_else(|| "1.".to_string()),
            languages: self
                .langs
                .iter()
                .filter(|(_, sw)| sw.is_active())
                .map(|(k, _)| k.clone())
                .collect(),
            packages: self
                .pkgs
                .iter()
                .filter(|(_, sw)| sw.is_active())
                .map(|(k, _)| k.clone())
                .collect(),
            dropcap_font: if self
                .pkgs
                .iter()
                .any(|(k, sw)| k == "pkg_droplet" && sw.is_active())
            {
                let idx = self.dropcap_font.selected() as usize;
                if idx == 0 {
                    String::new()
                } else {
                    self.dropcap_font
                        .model()
                        .and_then(|m| m.downcast::<gtk4::StringList>().ok())
                        .and_then(|sl| sl.string(idx as u32))
                        .map(|s| s.to_string())
                        .unwrap_or_default()
                }
            } else {
                String::new()
            },
            dropcap_lines: self.dropcap_lines.selected() + 2,
            dropcap_color: DROPCAP_COLORS
                .get(self.dropcap_color.selected() as usize)
                .map(|(_, v)| v.to_string())
                .unwrap_or_default(),
            body_kind: *self.body_kind.borrow(),
            poetry: PoetryOptions {
                preset: POETRY_PRESETS
                    .get(self.poetry_preset.selected() as usize)
                    .map(|(_, k)| k.to_string())
                    .unwrap_or_else(|| PoetryOptions::default().preset),
                number_every: POETRY_NUMBERING
                    .get(self.poetry_numbering.selected() as usize)
                    .map(|(_, n)| *n)
                    .unwrap_or(0),
            },
            bib_path: self.bib_path.borrow().clone(),
        }
    }

    // ── Pre-filling ──────────────────────────────────────────────────────────
    // The inverse of `collect`, living beside it so the two can't drift. Both
    // the gallery (built before the dialog exists) and `TemplateDialog`'s
    // public `preselect_*` methods drive these, which is why they're here and
    // not on the dialog: a saved template applied from a gallery row has to set
    // exactly the same widgets a sidecar does.

    fn set_cv_mode(&self, active: bool) {
        self.cv_switch.set_active(active);
    }

    fn set_body_kind(&self, kind: BodyKind) {
        *self.body_kind.borrow_mut() = kind;
        self.poetry_group.set_visible(kind == BodyKind::Poetry);
    }

    fn set_poetry(&self, o: &PoetryOptions) {
        let preset = POETRY_PRESETS
            .iter()
            .position(|(_, k)| *k == o.preset)
            .unwrap_or(0);
        self.poetry_preset.set_selected(preset as u32);
        let numbering = POETRY_NUMBERING
            .iter()
            .position(|(_, n)| *n == o.number_every)
            .unwrap_or(0);
        self.poetry_numbering.set_selected(numbering as u32);
    }

    fn set_cv_style_index(&self, idx: usize) {
        self.style.set_selected(idx as u32);
    }

    fn set_style(&self, style_key: &str) {
        self.style_defaults_on.set(false);
        for (i, (_, key)) in CITATION_STYLES.iter().enumerate() {
            if *key == style_key {
                self.style.set_selected(i as u32);
                break;
            }
        }
        self.style_defaults_on.set(true);
        match style_key {
            "ieee" => {
                self.set_heading_numbering(true);
                self.set_heading_format("I.A.1.");
            }
            "gost-r-705" => {
                self.set_heading_numbering(true);
                self.set_heading_format("1.1");
            }
            _ => {}
        }
    }

    fn set_font(&self, font: &str) {
        let available = build_font_list();
        for (i, f) in available.iter().enumerate() {
            if f.eq_ignore_ascii_case(font) {
                self.font.set_selected(i as u32);
                return;
            }
        }
        // Not one of the listed faces: keep it rather than silently falling
        // back, by selecting "Other…" and filling the free-text row.
        if let Some(other) = available.len().checked_sub(1) {
            self.font.set_selected(other as u32);
            self.custom_font.set_text(font);
        }
    }

    fn set_font_size(&self, size: &str) {
        let idx = match size {
            "10pt" => 0u32,
            "11pt" => 1,
            "12pt" => 2,
            "14pt" => 3,
            other => {
                let digits: String = other
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.')
                    .collect();
                if let Ok(v) = digits.parse::<f64>() {
                    self.custom_font_size.set_value(v);
                }
                4
            }
        };
        self.font_size.set_selected(idx);
    }

    fn set_paper(&self, paper_key: &str, custom_w: &str, custom_h: &str) {
        for (i, (_, key)) in PAPER_SIZES.iter().enumerate() {
            if *key == paper_key {
                self.paper.set_selected(i as u32);
                if paper_key == "custom" {
                    if let Ok(w) = custom_w.parse::<f64>() {
                        self.custom_paper_w.set_value(w);
                    }
                    if let Ok(h) = custom_h.parse::<f64>() {
                        self.custom_paper_h.set_value(h);
                    }
                }
                return;
            }
        }
    }

    fn set_spacing(&self, spacing_value: &str) {
        if let Some(i) = spacing_index(spacing_value) {
            self.spacing.set_selected(i as u32);
        }
    }

    fn set_margin(&self, idx: usize, custom_margin: &str) {
        if idx < MARGIN_PRESETS.len() {
            self.margin.set_selected(idx as u32);
            if idx == MARGIN_PRESETS.len() - 1 {
                if let Ok(v) = custom_margin.parse::<f64>() {
                    self.custom_margin.set_value(v);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn set_metadata(
        &self,
        title: &str,
        subtitle: &str,
        author: &str,
        affiliation: &str,
        course: &str,
        professor: &str,
        date: &str,
    ) {
        if !title.is_empty() {
            self.title.set_text(title);
        }
        if !subtitle.is_empty() {
            self.subtitle.set_text(subtitle);
        }
        if !author.is_empty() {
            self.author.set_text(author);
        }
        if !affiliation.is_empty() {
            self.affil.set_text(affiliation);
        }
        if !course.is_empty() {
            self.course.set_text(course);
        }
        if !professor.is_empty() {
            self.professor.set_text(professor);
        }
        if !date.is_empty() {
            self.date.set_text(date);
        }
    }

    fn set_title_page(&self, active: bool) {
        self.title_page.set_active(active);
    }

    fn set_bibliography(&self, active: bool) {
        self.bibliography.set_active(active);
    }

    fn set_rubrics(&self, active: bool) {
        self.rubrics.set_active(active);
    }

    fn set_toc(&self, active: bool, depth: u32) {
        self.toc.set_active(active);
        let idx = match depth {
            1 => 0u32,
            3 => 2,
            _ => 1,
        };
        self.toc_depth.set_selected(idx);
        self.toc_depth.set_sensitive(active);
    }

    fn set_abstract(&self, active: bool, text: &str) {
        self.abstract_sw.set_active(active);
        if active && !text.is_empty() {
            self.abstract_text.set_text(text);
        }
        self.abstract_text.set_visible(active);
    }

    fn set_keywords(&self, active: bool, text: &str) {
        self.keywords.set_active(active);
        if active && !text.is_empty() {
            self.keywords_text.set_text(text);
        }
        self.keywords_text.set_visible(active);
    }

    fn set_heading_numbering(&self, active: bool) {
        self.heading_num.set_active(active);
        self.heading_fmt.set_visible(active);
    }

    fn set_heading_format(&self, format: &str) {
        for (i, (_, pat)) in NUMBERING_FORMATS.iter().enumerate() {
            if *pat == format {
                self.heading_fmt.set_selected(i as u32);
                return;
            }
        }
    }

    fn set_page_numbers(&self, pos: u32) {
        if (pos as usize) < PAGE_NUM_OPTIONS.len() {
            self.pnum.set_selected(pos);
        }
    }

    fn set_header(&self, style: u32) {
        if (style as usize) < HEADER_OPTIONS.len() {
            self.header.set_selected(style);
        }
    }

    fn set_languages(&self, langs: &[String]) {
        for (key, sw) in &self.langs {
            sw.set_active(langs.iter().any(|l| l == key));
        }
    }

    fn set_packages(&self, pkgs: &[String]) {
        for (key, sw) in &self.pkgs {
            sw.set_active(pkgs.iter().any(|p| p == key));
        }
        let droplet_on = pkgs.iter().any(|p| p == "pkg_droplet");
        self.dropcap_expander.set_enable_expansion(droplet_on);
    }

    fn set_dropcap_font(&self, font: &str) {
        if font.is_empty() {
            self.dropcap_font.set_selected(0);
            return;
        }
        if let Some(model) = self
            .dropcap_font
            .model()
            .and_then(|m| m.downcast::<gtk4::StringList>().ok())
        {
            for i in 0..model.n_items() {
                if model.string(i).map(|s| s.to_string()).as_deref() == Some(font) {
                    self.dropcap_font.set_selected(i);
                    return;
                }
            }
        }
        self.dropcap_font.set_selected(0);
    }

    fn set_dropcap_lines(&self, lines: u32) {
        self.dropcap_lines
            .set_selected(lines.saturating_sub(2).min(4));
    }

    fn set_dropcap_color(&self, color: &str) {
        let idx = DROPCAP_COLORS
            .iter()
            .position(|(_, v)| *v == color)
            .unwrap_or(0);
        self.dropcap_color.set_selected(idx as u32);
    }

    /// Fill every field from a saved settings set — a document's sidecar or a
    /// user-saved template, which are the same shape by design.
    fn apply_settings(&self, s: &SidecarSettings) {
        self.set_cv_mode(s.body_kind == "cv");
        self.set_body_kind(body_kind_from_key(&s.body_kind));
        self.set_poetry(&s.poetry);
        self.set_style(&s.style);
        // For CVs, `s.cv_style` (when present) is authoritative over the
        // `style` aliasing above — see CV_STYLE_OPTIONS' doc comment. Legacy
        // sidecars saved before this field existed leave it empty, and fall
        // back to the coincidental CITATION_STYLES-index match `set_style`
        // just performed.
        if s.body_kind == "cv" && !s.cv_style.is_empty() {
            if let Some(idx) = cv_style_index(&s.cv_style) {
                self.set_cv_style_index(idx);
            }
        }
        if !s.font.is_empty() {
            self.set_font(&s.font);
        }
        if !s.font_size.is_empty() {
            self.set_font_size(&s.font_size);
        }
        if !s.paper.is_empty() {
            self.set_paper(&s.paper, &s.custom_paper_w, &s.custom_paper_h);
        }
        if !s.spacing.is_empty() {
            self.set_spacing(&s.spacing);
        }
        self.set_margin(s.margin as usize, &s.custom_margin);
        self.set_page_numbers(s.page_numbers);
        self.set_header(s.header_style);
        self.set_metadata(
            &s.title,
            &s.subtitle,
            &s.author,
            &s.affiliation,
            &s.course,
            &s.professor,
            &s.date,
        );
        self.set_title_page(s.title_page_enabled);
        self.set_bibliography(s.bibliography_enabled);
        self.set_rubrics(s.rubrics || !s.rubrics_chosen);
        self.set_layout(&s.layout);
        self.set_toc(s.toc, s.toc_depth);
        self.set_abstract(s.abstract_enabled, &s.abstract_text);
        self.set_keywords(s.keywords_enabled, &s.keywords_text);
        self.set_heading_numbering(s.heading_numbering);
        if !s.numbering_format.is_empty() {
            self.set_heading_format(&s.numbering_format);
        }
        self.set_languages(&s.languages);
        self.set_packages(&s.packages);
        self.set_dropcap_font(&s.dropcap_font);
        self.set_dropcap_lines(s.dropcap_lines);
        self.set_dropcap_color(&s.dropcap_color);
        if let Some(ref p) = s.bib_path {
            if !p.is_empty() {
                *self.bib_path.borrow_mut() = Some(PathBuf::from(p));
            }
        }
    }
}

/// The preset gallery: Tab 0. Clicking a preset pre-fills the form and renders
/// a preview. `gallery_rows` is populated so CV Mode can filter which presets
/// are visible without rebuilding the list.
fn build_templates_gallery(
    window: &adw::Window,
    form: &FormWidgets,
    gallery_rows: &Rc<RefCell<Vec<(adw::ActionRow, BodyKind)>>>,
    cv_elements_group: &adw::PreferencesGroup,
) -> GtkBox {
    let gallery_outer = GtkBox::new(Orientation::Horizontal, 0);
    gallery_outer.set_hexpand(true);
    gallery_outer.set_vexpand(true);

    // Left: scrollable preset list
    let gallery_group = adw::PreferencesGroup::new();
    gallery_group.set_title("Starting template");
    gallery_group.set_description(Some(
        "Click a preset to pre-fill the form and see a preview.",
    ));

    let saved_group = adw::PreferencesGroup::new();
    saved_group.set_title("Your templates");
    saved_group.set_description(Some(
        "Settings you saved, ready to start another document from.",
    ));

    let save_btn = Button::from_icon_name("document-save-symbolic");
    save_btn.add_css_class("flat");
    save_btn.set_tooltip_text(Some("Save the current settings as a template"));
    save_btn.update_property(&[gtk4::accessible::Property::Label(
        "Save the current settings as a template",
    )]);
    save_btn.set_valign(Align::Center);
    saved_group.set_header_suffix(Some(&save_btn));

    let left_box = pref_tab_box();
    left_box.append(&gallery_group);
    left_box.append(&saved_group);
    left_box.append(cv_elements_group);
    let left_scroll = ScrolledWindow::new();
    left_scroll.set_width_request(300);
    left_scroll.set_vexpand(true);
    left_scroll.set_hscrollbar_policy(PolicyType::Never);
    left_scroll.set_child(Some(&left_box));
    gallery_outer.append(&left_scroll);
    gallery_outer.append(&Separator::new(Orientation::Vertical));

    // Right: preview pane
    let preview_overlay = Overlay::new();
    preview_overlay.set_hexpand(true);
    preview_overlay.set_vexpand(true);

    let preview_picture = Picture::new();
    preview_picture.set_hexpand(true);
    preview_picture.set_vexpand(true);
    preview_picture.set_can_shrink(true);
    preview_picture.set_content_fit(gtk4::ContentFit::Contain);
    preview_picture.set_margin_top(16);
    preview_picture.set_margin_bottom(16);
    preview_picture.set_margin_start(16);
    preview_picture.set_margin_end(16);
    preview_overlay.set_child(Some(&preview_picture));

    let preview_spinner = Spinner::new();
    preview_spinner.set_halign(Align::Center);
    preview_spinner.set_valign(Align::Center);
    preview_spinner.set_width_request(32);
    preview_spinner.set_height_request(32);
    preview_spinner.set_visible(false);
    preview_overlay.add_overlay(&preview_spinner);

    let hint_label = Label::new(Some("Select a template\nto preview it here"));
    hint_label.add_css_class("dim-label");
    hint_label.set_halign(Align::Center);
    hint_label.set_valign(Align::Center);
    hint_label.set_justify(gtk4::Justification::Center);
    preview_overlay.add_overlay(&hint_label);

    gallery_outer.append(&preview_overlay);

    let preview_widgets = PreviewTarget {
        picture: preview_picture.clone(),
        spinner: preview_spinner.clone(),
        hint: hint_label.clone(),
    };

    // ── Built-in presets ─────────────────────────────────────────────────────
    for (idx, preset) in TEMPLATE_PRESETS.iter().enumerate() {
        let row = adw::ActionRow::new();
        row.set_use_markup(false);
        row.set_title(preset.name);
        row.set_subtitle(preset.description);
        row.set_activatable(true);
        row.add_suffix(&gtk4::Image::from_icon_name("go-next-symbolic"));

        let form_c = form.clone();
        let target = preview_widgets.clone();
        row.connect_activated(move |_| {
            let p = &TEMPLATE_PRESETS[idx];
            form_c.set_body_kind(p.body_kind);
            if p.body_kind == BodyKind::Poetry {
                form_c.set_poetry(&PoetryOptions {
                    preset: p.poetry_preset.to_string(),
                    number_every: 0,
                });
            }
            // Picking a CV preset puts the dialog in CV mode. Without this,
            // choosing "CV — Modern" from the unfiltered gallery gave a CV body
            // with the Metadata rows still labelled Subtitle/Course/Professor
            // and the CV Elements picker hidden — the CV switch had to be found
            // first for the rest of the dialog to make sense.
            form_c.set_cv_mode(matches!(p.body_kind, BodyKind::Cv));
            form_c.style.set_selected(p.style_idx);
            form_c.paper.set_selected(p.paper_idx);
            form_c.margin.set_selected(p.margin_idx);
            form_c.spacing.set_selected(p.spacing_idx);
            form_c.pnum.set_selected(p.page_num_pos);
            form_c.header.set_selected(p.header_idx);
            form_c.toc.set_active(p.include_toc);
            form_c.abstract_sw.set_active(p.include_abstract);
            form_c.keywords.set_active(p.include_keywords);
            target.start(PreviewJob::Preset(idx));
        });

        gallery_group.add(&row);
        gallery_rows.borrow_mut().push((row, preset.body_kind));
    }

    // ── Saved templates ──────────────────────────────────────────────────────
    // Rebuilt from disk rather than kept in memory, so a template saved (or
    // deleted) in another window shows up here on the next refresh.
    let saved_rows: Rc<RefCell<Vec<adw::ActionRow>>> = Rc::new(RefCell::new(Vec::new()));
    let refresh: Rc<dyn Fn()> = {
        let group = saved_group.clone();
        let saved_rows = saved_rows.clone();
        let gallery_rows = gallery_rows.clone();
        let form = form.clone();
        let window = window.clone();
        let target = preview_widgets.clone();
        // A weak self-reference so a row's Delete button can trigger another
        // refresh. Weak, not strong: an Rc pointing at the closure that owns it
        // would keep the whole gallery alive for the process's lifetime, every
        // time the dialog is opened.
        let self_ref: Rc<RefCell<Option<std::rc::Weak<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let self_for_body = self_ref.clone();
        let body: Rc<dyn Fn()> = Rc::new(move || {
            for row in saved_rows.borrow_mut().drain(..) {
                group.remove(&row);
                gallery_rows.borrow_mut().retain(|(r, _)| r != &row);
            }
            let templates = crate::user_templates::list();
            group.set_description(Some(if templates.is_empty() {
                "None yet — set the form up how you like it, then press the save button above."
            } else {
                "Settings you saved, ready to start another document from."
            }));

            for template in templates {
                let kind = body_kind_from_key(&template.settings.body_kind);
                let row = adw::ActionRow::new();
                // A name is the user's own text; "Notes & Drafts" must not parse as markup.
                row.set_use_markup(false);
                row.set_title(&template.name);
                row.set_subtitle(&describe_settings(&template.settings));
                row.set_activatable(true);

                let delete_btn = Button::from_icon_name("user-trash-symbolic");
                delete_btn.add_css_class("flat");
                delete_btn.set_valign(Align::Center);
                delete_btn.set_tooltip_text(Some("Delete this template"));
                delete_btn
                    .update_property(&[gtk4::accessible::Property::Label("Delete this template")]);
                {
                    let name = template.name.clone();
                    let window = window.clone();
                    let again = self_for_body.clone();
                    delete_btn.connect_clicked(move |_| {
                        let confirm = crate::ui::confirm::Alert::new(
                            Some(&window),
                            Some("Delete this template?"),
                            Some(&format!(
                                "\u{201c}{name}\u{201d} will be removed. Documents already made from it are not affected."
                            )),
                        );
                        confirm.add_response("cancel", "Cancel");
                        confirm.add_response("delete", "Delete");
                        confirm.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
                        confirm.set_default_response(Some("cancel"));
                        confirm.set_close_response("cancel");
                        let name = name.clone();
                        let again = again.clone();
                        let window = window.clone();
                        confirm.connect_response(None, move |_, id| {
                            if id != "delete" { return }
                            if let Err(e) = crate::user_templates::delete(&name) {
                                show_template_error(&window, "Couldn't delete the template", &e);
                                return;
                            }
                            if let Some(f) = again.borrow().as_ref().and_then(|w| w.upgrade()) {
                                f();
                            }
                        });
                        confirm.present();
                    });
                }
                row.add_suffix(&delete_btn);

                let form_c = form.clone();
                let target = target.clone();
                let settings = template.settings.clone();
                row.connect_activated(move |_| {
                    form_c.apply_settings(&settings);
                    target.start(PreviewJob::Saved(Box::new(settings.clone())));
                });

                group.add(&row);
                saved_rows.borrow_mut().push(row.clone());
                gallery_rows.borrow_mut().push((row, kind));
            }
            // While CV Mode is on the gallery is CV-only, so a saved essay
            // template must not appear in it. With CV Mode off the list is left
            // as it is — unfiltered until the switch is actually used, so a CV
            // template is still findable without knowing the switch exists.
            if form.cv_switch.is_active() {
                for (row, kind) in gallery_rows.borrow().iter() {
                    row.set_visible(*kind == BodyKind::Cv);
                }
            }
        });
        *self_ref.borrow_mut() = Some(Rc::downgrade(&body));
        body
    };
    refresh();

    {
        let form = form.clone();
        let window = window.clone();
        let refresh = refresh.clone();
        save_btn.connect_clicked(move |_| {
            prompt_and_save_template(&window, &form, refresh.clone());
        });
    }

    // Auto-preview the first preset when the gallery opens
    if let Some(p) = TEMPLATE_PRESETS.first() {
        form.set_body_kind(p.body_kind);
        form.style.set_selected(p.style_idx);
        form.paper.set_selected(p.paper_idx);
        form.margin.set_selected(p.margin_idx);
        form.spacing.set_selected(p.spacing_idx);
        form.pnum.set_selected(p.page_num_pos);
        form.header.set_selected(p.header_idx);
        form.toc.set_active(p.include_toc);
        form.abstract_sw.set_active(p.include_abstract);
        form.keywords.set_active(p.include_keywords);
        preview_widgets.start(PreviewJob::Preset(0));
    }

    gallery_outer
}

/// Which template the preview pane is being asked to render.
enum PreviewJob {
    Preset(usize),
    Saved(Box<SidecarSettings>),
}

/// The three widgets a preview render drives. Bundled because both the preset
/// rows, the saved-template rows and the initial auto-preview do the same
/// spinner → compile-off-thread → paintable dance, which was written out three
/// times before.
#[derive(Clone)]
struct PreviewTarget {
    picture: Picture,
    spinner: Spinner,
    hint: Label,
}

impl PreviewTarget {
    fn start(&self, job: PreviewJob) {
        self.hint.set_visible(false);
        self.picture.set_paintable(None::<&gtk4::gdk::Paintable>);
        self.spinner.set_visible(true);
        self.spinner.start();

        let (tx, rx) = std::sync::mpsc::sync_channel::<Result<Vec<u8>, String>>(1);
        std::thread::spawn(move || {
            let result = match job {
                PreviewJob::Preset(idx) => generate_preset_preview(idx),
                PreviewJob::Saved(settings) => generate_saved_preview(&settings),
            };
            tx.send(result).ok();
        });

        let rx = std::rc::Rc::new(rx);
        let pic = self.picture.clone();
        let spin = self.spinner.clone();
        let hint = self.hint.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
            use std::sync::mpsc::TryRecvError;
            match rx.try_recv() {
                Ok(Ok(png_bytes)) => {
                    spin.stop();
                    spin.set_visible(false);
                    let bytes = glib::Bytes::from_owned(png_bytes);
                    if let Ok(tex) = gtk4::gdk::Texture::from_bytes(&bytes) {
                        pic.set_paintable(Some(tex.upcast_ref::<gtk4::gdk::Paintable>()));
                    }
                    glib::ControlFlow::Break
                }
                Ok(Err(e)) => {
                    // A preview that fails used to leave a blank pane with no
                    // spinner and no explanation, indistinguishable from one
                    // still rendering.
                    tracing::warn!("Template preview failed: {e}");
                    spin.stop();
                    spin.set_visible(false);
                    hint.set_text(
                        "This template couldn't be previewed.\nIts settings still apply.",
                    );
                    hint.set_visible(true);
                    glib::ControlFlow::Break
                }
                Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(TryRecvError::Disconnected) => {
                    spin.stop();
                    spin.set_visible(false);
                    glib::ControlFlow::Break
                }
            }
        });
    }
}

/// A one-line summary of what a saved template does, for its gallery row.
/// Derived at display time rather than stored, so it can't describe a template
/// as something it no longer is.
pub fn describe_settings(s: &SidecarSettings) -> String {
    let mut parts: Vec<String> = Vec::new();

    if s.body_kind == "cv" {
        let style = CV_STYLE_OPTIONS
            .iter()
            .find(|(_, k, _)| *k == s.cv_style)
            .map(|(n, _, _)| *n)
            .unwrap_or("CV");
        parts.push(format!("CV · {style}"));
    } else {
        parts.push(match s.body_kind.as_str() {
            "book" => "Book".to_string(),
            "letter" => "Letter".to_string(),
            _ => style_name_for_key(&s.style)
                .unwrap_or("Academic")
                .to_string(),
        });
    }

    if let Some((label, _)) = PAPER_SIZES.iter().find(|(_, k)| *k == s.paper) {
        parts.push(label.to_string());
    }
    if !s.font.is_empty() {
        parts.push(s.font.clone());
    }
    if !s.font_size.is_empty() {
        parts.push(s.font_size.clone());
    }
    if let Some(label) = MARGIN_PRESETS.get(s.margin as usize) {
        parts.push(format!(
            "{} margins",
            label
                .split_whitespace()
                .next()
                .unwrap_or(label)
                .to_lowercase()
        ));
    }
    // CV and LaTeX Look set their own leading, so the field means nothing there.
    if s.body_kind != "cv" && s.style != "latex" {
        if let Some(label) = spacing_index(&s.spacing)
            .and_then(|i| ["single-spaced", "1.5-line spacing", "double-spaced"].get(i))
        {
            parts.push(label.to_string());
        }
    }
    if s.toc {
        parts.push("contents".into());
    }
    if s.abstract_enabled {
        parts.push("abstract".into());
    }

    parts.join(" · ")
}

/// Ask for a name, then save the form's current settings under it.
fn prompt_and_save_template(window: &adw::Window, form: &FormWidgets, refresh: Rc<dyn Fn()>) {
    let dialog = crate::ui::confirm::Alert::new(
        Some(window),
        Some("Save as template"),
        Some(
            "Everything on this form except the title, date, abstract and keywords is saved, \
              so you can start future documents the same way.",
        ),
    );
    let entry = adw::EntryRow::new();
    entry.set_title("Template name");
    let list = gtk4::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk4::SelectionMode::None);
    list.append(&entry);
    list.set_margin_top(8);
    dialog.set_extra_child(Some(&list));

    dialog.add_response("cancel", "Cancel");
    dialog.add_response("save", "Save");
    dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("save"));
    dialog.set_close_response("cancel");
    dialog.set_response_enabled("save", false);
    {
        let dialog = dialog.clone();
        entry.connect_changed(move |e| {
            dialog.set_response_enabled("save", !e.text().trim().is_empty());
        });
    }
    // Enter saves, through the dialog's default response (which stays
    // disabled while the name is empty).
    entry.set_activates_default(true);

    let form = form.clone();
    let window = window.clone();
    dialog.connect_response(None, move |_, id| {
        if id != "save" {
            return;
        }
        let name = entry.text().trim().to_string();
        let settings = build_sidecar(&form.collect());
        let refresh = refresh.clone();
        let window_for_save = window.clone();

        let do_save = move || match crate::user_templates::save(&name, &settings) {
            Ok(_) => refresh(),
            Err(e) => show_template_error(&window_for_save, "Couldn't save the template", &e),
        };

        if crate::user_templates::exists(entry.text().trim()) {
            let confirm = crate::ui::confirm::Alert::new(
                Some(&window),
                Some("Replace that template?"),
                Some("A template with that name already exists. Saving replaces it."),
            );
            confirm.add_response("cancel", "Cancel");
            confirm.add_response("replace", "Replace");
            confirm.set_response_appearance("replace", adw::ResponseAppearance::Destructive);
            confirm.set_default_response(Some("cancel"));
            confirm.set_close_response("cancel");
            let do_save = std::cell::RefCell::new(Some(do_save));
            confirm.connect_response(None, move |_, id| {
                if id == "replace" {
                    if let Some(f) = do_save.borrow_mut().take() {
                        f();
                    }
                }
            });
            confirm.present();
        } else {
            do_save();
        }
    });

    dialog.present();
}

fn show_template_error(window: &adw::Window, title: &str, body: &str) {
    let alert = crate::ui::confirm::Alert::new(Some(window), Some(title), Some(body));
    alert.add_response("ok", "OK");
    alert.set_default_response(Some("ok"));
    alert.present();
}

/// The Style row's two interchangeable models — citation styles normally, CV
/// layouts while CV Mode is on.
struct StyleRowModels {
    group: adw::PreferencesGroup,
    citation: gtk4::StringList,
    cv: gtk4::StringList,
}

/// Body-font defaults resolved once when the Layout tab is built.
struct FontDefaults {
    available: Vec<String>,
    config: crate::config::Config,
    serif_idx: u32,
}

/// What CV Mode shows and hides: the Skrizhal group appears, the Sections and
/// Packages tabs go away.
struct CvModeTargets<'a> {
    cv_elements_group: &'a adw::PreferencesGroup,
    tab3_scroll: &'a ScrolledWindow,
    tab5_scroll: &'a ScrolledWindow,
}

const LATEX_LOCK_TOOLTIP: &str = "LaTeX Look always uses New Computer Modern at its \
own tight leading — Body font and Line spacing are ignored while this style is selected";

/// `generate_typst_template`'s `style_key == "latex"` branch hardcodes the
/// font and leading/spacing outright, ignoring `TemplateSettings::font` and
/// `::spacing` completely — but until this existed, the Body font and Line
/// Spacing rows stayed fully interactive with no sign that a choice made
/// there would silently do nothing on Apply while LaTeX Look was selected.
/// Grey both rows out and say why instead.
fn apply_latex_font_lock(
    font: &adw::ComboRow,
    custom_font: &adw::EntryRow,
    spacing: &adw::ComboRow,
    is_latex: bool,
) {
    let tip = is_latex.then_some(LATEX_LOCK_TOOLTIP);
    font.set_sensitive(!is_latex);
    custom_font.set_sensitive(!is_latex);
    spacing.set_sensitive(!is_latex);
    font.set_tooltip_text(tip);
    spacing.set_tooltip_text(tip);
}

/// Recomputes whether the Style row currently resolves to "LaTeX Look" — false
/// whenever CV Mode is on, since the row's model is swapped to CV_STYLE_OPTIONS
/// then and its indices don't mean citation-style keys at all.
fn style_row_is_latex(style: &adw::ComboRow, cv_switch: &Switch) -> bool {
    !cv_switch.is_active()
        && CITATION_STYLES
            .get(style.selected() as usize)
            .is_some_and(|(_, key)| *key == "latex")
}

/// Picking a citation style in the dropdown applies that style's layout
/// defaults; loading a document's own settings (`set_style`) does not.
fn wire_style_defaults(form: &FormWidgets) {
    form.apply_style_defaults(CITATION_STYLES[0].1);
    let form_c = form.clone();
    form.style.connect_selected_notify(move |row| {
        if !form_c.style_defaults_on.get() || form_c.cv_switch.is_active() {
            return;
        }
        if let Some((_, key)) = CITATION_STYLES.get(row.selected() as usize) {
            form_c.apply_style_defaults(key);
        }
    });
}

/// Keeps the Body font / Line spacing lock (see `apply_latex_font_lock`) in
/// sync with both of the Style row's own two triggers: picking a different
/// citation style directly, and CV Mode swapping its model out from under it.
/// Connected after `wire_cv_mode_toggle` so its own `cv_switch` handler (which
/// swaps the Style row's model/selection) always runs first on the same
/// signal — otherwise this would sometimes read the pre-swap selection.
fn wire_latex_font_lock(form: &FormWidgets) {
    apply_latex_font_lock(
        &form.font,
        &form.custom_font,
        &form.spacing,
        style_row_is_latex(&form.style, &form.cv_switch),
    );
    {
        let font = form.font.clone();
        let custom_font = form.custom_font.clone();
        let spacing = form.spacing.clone();
        let cv_switch = form.cv_switch.clone();
        form.style.connect_selected_notify(move |style| {
            apply_latex_font_lock(
                &font,
                &custom_font,
                &spacing,
                style_row_is_latex(style, &cv_switch),
            );
        });
    }
    {
        let font = form.font.clone();
        let custom_font = form.custom_font.clone();
        let spacing = form.spacing.clone();
        let style = form.style.clone();
        form.cv_switch.connect_active_notify(move |cv_switch| {
            apply_latex_font_lock(
                &font,
                &custom_font,
                &spacing,
                style_row_is_latex(&style, cv_switch),
            );
        });
    }
}

/// CV Mode: filters the gallery to CV presets, hides the Sections and Packages
/// tabs, reveals the Skrizhal group, and swaps the Style row between citation
/// styles and CV layouts.
fn wire_cv_mode_toggle(
    cv_switch: &Switch,
    form: &FormWidgets,
    gallery_rows: &Rc<RefCell<Vec<(adw::ActionRow, BodyKind)>>>,
    style: &StyleRowModels,
    targets: CvModeTargets<'_>,
    pins: (&Button, &Button),
    fonts: &FontDefaults,
) {
    let CvModeTargets {
        cv_elements_group,
        tab3_scroll,
        tab5_scroll,
    } = targets;
    let StyleRowModels {
        group: style_group,
        citation: style_model,
        cv: cv_style_model,
    } = style;
    let (author_pin, affil_pin) = pins;
    let FontDefaults {
        available: available_fonts_p,
        config: default_fonts_cfg_p,
        serif_idx: default_font_idx_p,
    } = fonts;
    let default_font_idx_p = *default_font_idx_p;
    {
        let rows = gallery_rows.clone();
        let tab3 = tab3_scroll.clone();
        let tab5 = tab5_scroll.clone();
        let elements_group = cv_elements_group.clone();
        // The Metadata group's academic-paper rows aren't relevant to a CV, so in
        // CV mode Title/Date hide entirely and Subtitle/Affiliation/Course/Professor
        // are relabeled to CV-relevant fields (Email/Location/Phone/Links) instead
        // of adding a parallel set of cv_*-only rows — see generate_cv_template's
        // matching field mapping. The pin buttons hide too: they jointly lock
        // (author, affiliation) as the persistent default identity for *all* new
        // documents, and clicking one while form.affil means "Location" would
        // overwrite that default with a CV-specific value.
        let m_title = form.title.clone();
        let m_subtitle = form.subtitle.clone();
        let m_author = form.author.clone();
        let m_affil = form.affil.clone();
        let m_course = form.course.clone();
        let m_professor = form.professor.clone();
        let m_date = form.date.clone();
        let m_author_pin = author_pin.clone();
        let m_affil_pin = affil_pin.clone();
        let m_font_row = form.font.clone();
        let sans_font_idx = available_fonts_p
            .iter()
            .position(|f| f == &default_fonts_cfg_p.default_sans_font);
        let serif_font_idx = default_font_idx_p;
        let m_style_group = style_group.clone();
        let m_style_row = form.style.clone();
        let m_style_model = style_model.clone();
        let m_cv_style_model = cv_style_model.clone();
        cv_switch.connect_active_notify(move |sw| {
            let cv_on = sw.is_active();
            for (row, kind) in rows.borrow().iter() {
                row.set_visible(if cv_on {
                    *kind == BodyKind::Cv
                } else {
                    *kind != BodyKind::Cv
                });
            }
            tab3.set_visible(!cv_on);
            tab5.set_visible(!cv_on);
            elements_group.set_visible(cv_on);

            m_title.set_visible(!cv_on);
            m_date.set_visible(!cv_on);
            m_author.set_title(if cv_on { "Full Name" } else { "Author" });
            m_subtitle.set_title(if cv_on { "Email" } else { "Subtitle" });
            m_affil.set_title(if cv_on { "Location" } else { "Affiliation" });
            m_course.set_title(if cv_on { "Phone" } else { "Course / context" });
            m_professor.set_title(if cv_on {
                "Links / Website"
            } else {
                "Professor / instructor"
            });
            m_author_pin.set_visible(!cv_on);
            m_affil_pin.set_visible(!cv_on);

            // Résumés commonly go sans-serif; re-select the onboarding-chosen
            // sans default while CV mode is on, and back to the serif default
            // (or "Times New Roman") when it's off. Only applies when a sans
            // default is actually set — otherwise leave the font as-is rather
            // than jumping to an arbitrary font.
            if cv_on {
                if let Some(i) = sans_font_idx {
                    m_font_row.set_selected(i as u32);
                }
            } else {
                m_font_row.set_selected(serif_font_idx);
            }

            // The "Style" row is the same underlying control (and the same
            // style_idx field) for both citation styles and CV styles — see
            // CV_STYLE_OPTIONS's doc comment. Swap its model/labels so it
            // shows real CV style names + a description instead of an
            // unrelated citation style while CV Mode is on.
            if cv_on {
                m_style_group.set_title("CV Style");
                m_style_row.set_model(Some(&m_cv_style_model));
                let idx = (m_style_row.selected() as usize).min(CV_STYLE_OPTIONS.len() - 1);
                m_style_row.set_selected(idx as u32);
                if let Some((_, _, desc)) = CV_STYLE_OPTIONS.get(idx) {
                    m_style_row.set_subtitle(desc);
                }
            } else {
                m_style_group.set_title("Citation & heading style");
                m_style_row.set_model(Some(&m_style_model));
                m_style_row.set_subtitle("Sets heading formatting and bibliography output");
            }
        });
    }
}

/// The pin buttons beside Author and Affiliation, which save the current value
/// as the default for new documents.
fn wire_pin_buttons(
    author_row: &adw::EntryRow,
    author_pin: &Button,
    affil_row: &adw::EntryRow,
    affil_pin: &Button,
    on_lock_identity: &OnLockCb,
) {
    {
        let lock = on_lock_identity.clone();
        let ar = author_row.clone();
        let afr = affil_row.clone();
        author_pin.connect_clicked(move |_| {
            if let Some(f) = lock.borrow().as_ref() {
                f(ar.text().to_string(), afr.text().to_string());
            }
        });
    }
    {
        let lock = on_lock_identity.clone();
        let ar = author_row.clone();
        let afr = affil_row.clone();
        affil_pin.connect_clicked(move |_| {
            if let Some(f) = lock.borrow().as_ref() {
                f(ar.text().to_string(), afr.text().to_string());
            }
        });
    }
}

/// "Preview Code" — generates the preamble from the current form and shows it
/// read-only, without creating or modifying any document.
fn wire_preview_code_button(preview_code_btn: &Button, window: &adw::Window, form: &FormWidgets) {
    {
        let pf = form.clone();
        let window = window.clone();
        preview_code_btn.connect_clicked(move |_| {
            let settings = pf.collect();
            let code = generate_typst_template(&settings);

            // Show in a read-only window
            let pwin = adw::Window::new();
            pwin.set_title(Some("Generated Typst Code"));
            pwin.set_default_size(680, 560);
            pwin.set_transient_for(Some(&window));
            pwin.set_modal(false);

            let pheader = adw::HeaderBar::new();
            pheader.add_css_class("fond-chrome");
            let close_btn = Button::with_label("Close");
            close_btn.add_css_class("flat");
            let pwin2 = pwin.clone();
            close_btn.connect_clicked(move |_| pwin2.close());
            pheader.pack_start(&close_btn);

            let tv = gtk4::TextView::new();
            tv.set_editable(false);
            tv.set_monospace(true);
            tv.set_left_margin(12);
            tv.set_right_margin(12);
            tv.set_top_margin(8);
            tv.set_bottom_margin(8);
            tv.buffer().set_text(&code);

            let scroll = ScrolledWindow::new();
            scroll.set_vexpand(true);
            scroll.set_hexpand(true);
            scroll.set_child(Some(&tv));

            let toolbar_view = adw::ToolbarView::new();
            toolbar_view.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
            toolbar_view.add_top_bar(&pheader);
            toolbar_view.set_content(Some(&scroll));
            pwin.set_content(Some(&toolbar_view));
            pwin.present();
        });
    }
}

struct ActionButtons {
    cancel_btn: Button,
    create_btn: Button,
    apply_btn: Button,
}

/// Cancel, Create document and Apply to current. Create asks for a name and
/// writes the new file into the Zerkalo folder; Apply hands the settings back to the caller for splicing into
/// the open document.
fn wire_action_buttons(
    window: &adw::Window,
    work_dir: &std::path::Path,
    form: &FormWidgets,
    buttons: &ActionButtons,
    on_create: &OnCreateCb,
    on_apply: &OnApplyCb,
) {
    let ActionButtons {
        cancel_btn,
        create_btn,
        apply_btn,
    } = buttons;
    let win_cancel = window.clone();
    cancel_btn.connect_clicked(move |_| win_cancel.close());

    // Create: collect state → generate template → file dialog → write → callback
    let on_create_c = on_create.clone();
    let win_for_create = window.clone();
    let work_dir_for_create = work_dir.to_path_buf();

    // Capture all form widgets
    let cf = form.clone();

    create_btn.connect_clicked(move |_| {
        let settings = cf.collect();

        let content = generate_typst_template(&settings);
        // Title is hidden (and unused) in CV mode, so default the name to the
        // person's name instead of an empty/generic one.
        let suggested = if matches!(settings.body_kind, BodyKind::Cv) {
            if settings.author.trim().is_empty() {
                "CV".to_string()
            } else {
                format!("{} CV", settings.author.trim())
            }
        } else if settings.title.trim().is_empty() {
            "Untitled".to_string()
        } else {
            settings
                .title
                .trim()
                .replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " ")
        };
        let sidecar = build_sidecar(&settings);
        let suggested = super::name_prompt::suggest_free_name(&work_dir_for_create, &suggested);

        let win_c = win_for_create.clone();
        let cb = on_create_c.clone();
        super::name_prompt::ask_document_name(
            &win_for_create,
            &work_dir_for_create,
            "Name Your Document",
            "Create",
            &suggested,
            move |path| {
                // A failed write used to be discarded, and the dialog closed
                // as if the document had been created. Keep the template
                // dialog open instead.
                if let Err(e) = write_atomically(&path, &content) {
                    let alert = crate::ui::confirm::Alert::new(
                        Some(&win_c),
                        Some("Couldn't create the document"),
                        Some(&format!(
                            "Nothing was created, and this window is still open so you can try again. Zerkalo couldn't write {} because {}.\n\nDetails: {e}",
                            path.display(),
                            crate::friendly::io_reason(&e)
                        )),
                    );
                    alert.add_response("ok", "OK");
                    alert.set_default_response(Some("ok"));
                    alert.present();
                    return;
                }
                save_sidecar(&path, &sidecar);
                if let Some(f) = cb.borrow().as_ref() {
                    f(path);
                }
                win_c.close();
            },
        );
    });

    // Apply: generate in-memory, fire on_apply(content) without file dialog
    let on_apply_c = on_apply.clone();
    let win_for_apply = window.clone();
    // Re-capture widget state (same set as create_btn, re-bound here)
    let af = form.clone();
    apply_btn.connect_clicked(move |_| {
        let settings = af.collect();
        let content = generate_typst_template(&settings);
        let sidecar = build_sidecar(&settings);
        if let Some(f) = on_apply_c.borrow().as_ref() {
            f(content, sidecar);
        }
        win_for_apply.close();
    });
}

/// F1 labels for the template dialog's own controls — the same "what things
/// do" system the main window uses (`help_overlay.rs`), scoped to this
/// dialog. `create_btn` and `apply_btn` are both annotated even though only
/// one is ever visible at a time (Create vs Apply mode) — the overlay skips
/// bubbles for anything not on screen, so writing copy for both here is
/// simpler than threading the mode through.
fn annotate_template_dialog(
    overlay: &super::help_overlay::HelpOverlay,
    cancel_btn: &Button,
    preview_code_btn: &Button,
    cv_toggle_box: &GtkBox,
    notebook: &Notebook,
    create_btn: &Button,
    apply_btn: &Button,
) {
    overlay.annotate(
        notebook,
        "Everything about the setup",
        "Template presets and your own saved templates here; Document, Layout, Sections, Languages and Packages in the tabs to the left.",
    );
    overlay.annotate(
        cv_toggle_box,
        "CV mode",
        "Narrows every tab to résumé-relevant settings and swaps in the résumé templates instead of essay ones.",
    );
    overlay.annotate(
        preview_code_btn,
        "See it before you apply it",
        "Shows the exact Typst preamble this will generate, without writing anything.",
    );
    overlay.annotate(
        create_btn,
        "Writes a brand-new file",
        "Nothing is saved until you click this — pick a name and folder in the dialog that follows.",
    );
    overlay.annotate(
        apply_btn,
        "Keeps your writing",
        "Regenerates only the setup above your text — title page, style, layout. Whatever you've already written stays exactly as it is, every time.",
    );
    overlay.annotate(
        cancel_btn,
        "Close without changing anything",
        "Nothing here takes effect until Create or Apply is clicked, so Cancel is always safe.",
    );
}

impl TemplateDialog {
    pub fn new(
        parent: &impl IsA<gtk4::Window>,
        work_dir: &std::path::Path,
        _last_used_advanced: bool,
    ) -> Self {
        let window = adw::Window::builder()
            .title("New from template")
            .transient_for(parent)
            .modal(true)
            .default_width(1240)
            .default_height(700)
            .build();

        let on_create: OnCreateCb = Rc::new(RefCell::new(None));
        let on_apply: OnApplyCb = Rc::new(RefCell::new(None));
        let on_lock_identity: OnLockCb = Rc::new(RefCell::new(None));
        let on_advanced_toggle: OnAdvancedToggleCb = Rc::new(RefCell::new(None));
        let on_cv_elements_change: OnCvElementsCb = Rc::new(RefCell::new(None));
        let cv_elements_path: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));

        let header = adw::HeaderBar::new();
        header.add_css_class("fond-chrome");
        let cancel_btn = Button::with_label("Cancel");
        cancel_btn.add_css_class("flat");
        header.pack_start(&cancel_btn);
        let preview_code_btn = Button::with_label("Preview code…");
        preview_code_btn.add_css_class("flat");
        preview_code_btn
            .set_tooltip_text(Some("Preview the Typst preamble that will be generated"));
        header.pack_start(&preview_code_btn);
        // pack_end calls apply in reverse visual order, so this ends up
        // leftmost of the end-aligned group: [CV toggle] [Apply/Create]
        let create_btn = Button::with_label("Create document");
        create_btn.add_css_class("suggested-action");
        create_btn.add_css_class("pill");
        header.pack_end(&create_btn);
        let apply_btn = Button::with_label("Apply to current");
        apply_btn.add_css_class("suggested-action");
        apply_btn.add_css_class("pill");
        apply_btn.set_visible(false);
        header.pack_end(&apply_btn);

        // Compact CV Mode toggle — just the label and switch side by side,
        // not a separate full-width bar with the two ends of the window apart.
        let cv_switch = Switch::new();
        cv_switch.set_valign(Align::Center);
        cv_switch.set_tooltip_text(Some("Show only CV templates and CV-relevant settings"));
        cv_switch.update_property(&[gtk4::accessible::Property::Label("CV mode")]);
        let cv_title_lbl = Label::new(Some("CV"));
        let cv_toggle_box = GtkBox::new(Orientation::Horizontal, 6);
        cv_toggle_box.set_valign(Align::Center);
        cv_toggle_box.append(&cv_title_lbl);
        cv_toggle_box.append(&cv_switch);
        header.pack_end(&cv_toggle_box);

        let notebook = Notebook::new();
        notebook.set_tab_pos(PositionType::Left);
        notebook.set_vexpand(true);

        let DocumentTab {
            title_row,
            subtitle_row,
            author_row,
            author_pin,
            affil_row,
            affil_pin,
            course_row,
            professor_row,
            date_row,
            style_row,
            style_group,
            style_model,
            cv_style_model,
        } = build_document_tab(&notebook, &cv_switch);

        let LayoutTab {
            paper_row,
            custom_paper_w_row,
            custom_paper_h_row,
            margin_row,
            custom_margin_row,
            pnum_row,
            header_row,
            font_row,
            custom_font_row,
            font_size_row,
            custom_font_size_row,
            spacing_row,
            layout_rows,
            available_fonts,
            default_fonts_cfg,
            default_font_idx,
        } = build_layout_tab(&notebook);

        let SectionsTab {
            title_page_row,
            bibliography_row,
            rubrics_row,
            toc_row,
            toc_depth_row,
            abstract_row,
            abstract_text_row,
            keywords_row,
            keywords_text_row,
            heading_numbering_row,
            heading_format_row,
            poetry_group,
            poetry_preset_row,
            poetry_numbering_row,
            scroll: tab3_scroll,
        } = build_sections_tab(&notebook);

        let lang_switches = build_languages_tab(&notebook);

        let PackagesTab {
            pkg_switches,
            dropcap_expander,
            dropcap_font_row,
            dropcap_lines_row,
            dropcap_color_row,
            scroll: tab5_scroll,
        } = build_packages_tab(&notebook);

        // Tracks which body kind was most recently chosen via the gallery
        let body_kind_state: Rc<RefCell<BodyKind>> = Rc::new(RefCell::new(BodyKind::Academic));

        // Every gallery row alongside its preset's body kind, so CV Mode can
        // filter which rows are visible without rebuilding the gallery.
        let gallery_rows: Rc<RefCell<Vec<(adw::ActionRow, BodyKind)>>> =
            Rc::new(RefCell::new(Vec::new()));

        let (cv_elements_group, cv_elements_row) =
            build_cv_elements_group(&window, &cv_elements_path, &on_cv_elements_change);

        let bib_path: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));

        let form = FormWidgets {
            title: title_row.clone(),
            subtitle: subtitle_row.clone(),
            author: author_row.clone(),
            affil: affil_row.clone(),
            course: course_row.clone(),
            professor: professor_row.clone(),
            date: date_row.clone(),
            style: style_row.clone(),
            paper: paper_row.clone(),
            custom_paper_w: custom_paper_w_row.clone(),
            custom_paper_h: custom_paper_h_row.clone(),
            margin: margin_row.clone(),
            custom_margin: custom_margin_row.clone(),
            font: font_row.clone(),
            custom_font: custom_font_row.clone(),
            font_size: font_size_row.clone(),
            custom_font_size: custom_font_size_row.clone(),
            spacing: spacing_row.clone(),
            pnum: pnum_row.clone(),
            header: header_row.clone(),
            title_page: title_page_row.clone(),
            bibliography: bibliography_row.clone(),
            rubrics: rubrics_row.clone(),
            layout: layout_rows.clone(),
            style_defaults_on: Rc::new(Cell::new(true)),
            toc: toc_row.clone(),
            toc_depth: toc_depth_row.clone(),
            abstract_sw: abstract_row.clone(),
            abstract_text: abstract_text_row.clone(),
            keywords: keywords_row.clone(),
            keywords_text: keywords_text_row.clone(),
            heading_num: heading_numbering_row.clone(),
            heading_fmt: heading_format_row.clone(),
            poetry_group: poetry_group.clone(),
            poetry_preset: poetry_preset_row.clone(),
            poetry_numbering: poetry_numbering_row.clone(),
            langs: lang_switches.clone(),
            pkgs: pkg_switches.clone(),
            dropcap_expander: dropcap_expander.clone(),
            dropcap_font: dropcap_font_row.clone(),
            dropcap_lines: dropcap_lines_row.clone(),
            dropcap_color: dropcap_color_row.clone(),
            cv_switch: cv_switch.clone(),
            body_kind: body_kind_state.clone(),
            bib_path: bib_path.clone(),
        };

        let gallery_outer =
            build_templates_gallery(&window, &form, &gallery_rows, &cv_elements_group);

        // ── Simple form group ────────────────────────────────────────────────
        // Gallery is Tab 0 — it fills the full window and has internal scrolling
        notebook.prepend_page(&gallery_outer, Some(&tab_label("Template")));
        // Prepending doesn't move the selection, which would otherwise stay on Document.
        notebook.set_current_page(Some(0));
        notebook.set_hexpand(true);

        wire_cv_mode_toggle(
            &cv_switch,
            &form,
            &gallery_rows,
            &StyleRowModels {
                group: style_group.clone(),
                citation: style_model.clone(),
                cv: cv_style_model.clone(),
            },
            CvModeTargets {
                cv_elements_group: &cv_elements_group,
                tab3_scroll: &tab3_scroll,
                tab5_scroll: &tab5_scroll,
            },
            (&author_pin, &affil_pin),
            &FontDefaults {
                available: available_fonts.clone(),
                config: default_fonts_cfg.clone(),
                serif_idx: default_font_idx,
            },
        );
        wire_latex_font_lock(&form);
        wire_style_defaults(&form);

        // ── Explanation banner ──────────────────────────────────────────────
        // Same adw::Banner pattern as the editor's frontmatter banner — a
        // one-time "here's the concept" strip, dismissible for this session.
        // Text starts in Create framing; `set_on_apply` below rewrites it for
        // Change document style, where the thing people actually need to
        // know is that their existing writing survives.
        let intro_banner = adw::Banner::new(
            "Sets up title, layout, and citation style for a new document — nothing is \
             written until you press Create document.",
        );
        intro_banner.set_button_label(Some("Got it"));
        intro_banner.set_revealed(true);
        {
            let b = intro_banner.clone();
            intro_banner.connect_button_clicked(move |_| b.set_revealed(false));
        }

        // ── Layout ───────────────────────────────────────────────────────────
        let content_box = GtkBox::new(Orientation::Vertical, 0);
        content_box.append(&intro_banner);
        content_box.append(&notebook);

        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.set_top_bar_style(adw::ToolbarStyle::RaisedBorder);
        toolbar_view.add_top_bar(&header);
        toolbar_view.set_content(Some(&content_box));

        // F1 labels this dialog's own controls — same system as the main
        // window, just a separate overlay instance, since a modal dialog is
        // its own top-level and never shares the window the other one wraps.
        let dialog_help_overlay = super::help_overlay::HelpOverlay::new(&toolbar_view);
        annotate_template_dialog(
            &dialog_help_overlay,
            &cancel_btn,
            &preview_code_btn,
            &cv_toggle_box,
            &notebook,
            &create_btn,
            &apply_btn,
        );
        window.set_content(Some(dialog_help_overlay.widget()));
        {
            let kb = crate::keybindings::Keybindings::load();
            let overlay = dialog_help_overlay.clone();
            let controller = gtk4::EventControllerKey::new();
            controller.connect_key_pressed(move |_, key, _, modifier| {
                use gtk4::gdk::ModifierType;
                let ctrl = modifier.contains(ModifierType::CONTROL_MASK);
                let shift = modifier.contains(ModifierType::SHIFT_MASK);
                let alt = modifier.contains(ModifierType::ALT_MASK);
                if crate::keybindings::matches_binding(&kb.help_overlay, ctrl, shift, alt, key) {
                    overlay.toggle();
                    return glib::Propagation::Stop;
                }
                if key == gtk4::gdk::Key::Escape && overlay.is_shown() {
                    overlay.hide();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            });
            window.add_controller(controller);
        }

        wire_action_buttons(
            &window,
            work_dir,
            &form,
            &ActionButtons {
                cancel_btn: cancel_btn.clone(),
                create_btn: create_btn.clone(),
                apply_btn: apply_btn.clone(),
            },
            &on_create,
            &on_apply,
        );

        wire_pin_buttons(
            &author_row,
            &author_pin,
            &affil_row,
            &affil_pin,
            &on_lock_identity,
        );

        wire_preview_code_button(&preview_code_btn, &window, &form);

        Self {
            window,
            on_create,
            on_apply,
            on_lock_identity,
            on_advanced_toggle,
            apply_btn,
            create_btn,
            intro_banner,
            form,
            cv_elements_row,
            cv_elements_path,
            on_cv_elements_change,
        }
    }

    pub fn set_bib_path(&self, path: Option<PathBuf>) {
        *self.form.bib_path.borrow_mut() = path;
    }

    /// Turns CV Mode on/off, which filters the gallery to CV-only (or
    /// non-CV-only) presets, hides the Sections/Packages tabs, and reveals
    /// the Skrizhal CV elements selector.
    pub fn preselect_cv_mode(&self, active: bool) {
        self.form.set_cv_mode(active);
    }

    /// Restores which template kind (Academic/Book/CV/Letter) "Apply to current" should
    /// regenerate — independent of `preselect_cv_mode`, which only drives the Metadata
    /// group's field labels. Without this, re-opening "Update template Settings" on an
    /// existing document leaves the dialog's body-kind state at its `Academic` default
    /// (it's normally only set by clicking a gallery preset, which this flow skips), so
    /// Apply regenerates an Academic preamble even for a CV/Book/Letter document — for CVs
    /// this drops the `#section` helper the preserved body still calls, breaking compilation.
    pub(crate) fn preselect_body_kind(&self, kind: BodyKind) {
        self.form.set_body_kind(kind);
    }

    /// Restores the CV style (Modern/Academic/Classic/Two-Column) from the
    /// document's `@zerkalo-cv-style` marker — `preselect_style`, which
    /// otherwise drives this same row, only understands citation-style keys
    /// and leaves the selection untouched for a CV's "cv" `@zerkalo-style`.
    /// `idx` comes from `cv_style_index`.
    pub(crate) fn preselect_cv_style_index(&self, idx: usize) {
        self.form.set_cv_style_index(idx);
    }

    pub fn set_cv_elements_path(&self, path: Option<PathBuf>) {
        if let Some(ref p) = path {
            self.cv_elements_row.set_text(p.to_str().unwrap_or(""));
        }
        *self.cv_elements_path.borrow_mut() = path;
    }

    pub fn set_on_cv_elements_change(&self, f: impl Fn(PathBuf) + 'static) {
        *self.on_cv_elements_change.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_advanced_toggle(&self, f: impl Fn(bool) + 'static) {
        *self.on_advanced_toggle.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_on_create(&self, f: impl Fn(PathBuf) + 'static) {
        *self.on_create.borrow_mut() = Some(Box::new(f));
    }

    /// Register a callback that receives the generated template content and sidecar settings,
    /// without a file-save dialog. Also shows the "Apply to current" button.
    pub fn set_on_apply(&self, f: impl Fn(String, SidecarSettings) + 'static) {
        *self.on_apply.borrow_mut() = Some(Box::new(f));
        self.apply_btn.set_visible(true);
        // Create document has nothing to do in this mode — on_create is never
        // set by this call path, so it would sit there as a live-looking
        // button that silently does nothing if clicked. Previously left
        // visible alongside Apply to current, which read as "pick one of
        // two ways to finish" when there was really only one.
        self.create_btn.set_visible(false);
        // Retitle the window to clarify intent — must match the menu row
        // that opens it ("Change document style…", app_window/mod.rs).
        self.window.set_title(Some("Change document style"));
        // The banner's whole point changes here: Create mode is about what's
        // about to be generated, Apply mode is about what's about to be kept.
        self.intro_banner.set_title(
            "Applying only replaces the setup above your writing — title page, style, \
             layout. Text you've already written is always kept, exactly as it is.",
        );
        self.intro_banner.set_revealed(true);
    }

    /// Pre-select a citation style by its internal key (e.g. "sbl", "apa").
    /// Also sets style-appropriate heading numbering defaults (overridable by sidecar).
    pub fn preselect_style(&self, style_key: &str) {
        self.form.set_style(style_key);
    }

    pub fn preselect_dropcap_font(&self, font: &str) {
        self.form.set_dropcap_font(font);
    }

    pub fn preselect_dropcap_color(&self, color: &str) {
        self.form.set_dropcap_color(color);
    }

    /// Pre-select the body font by name.
    pub fn preselect_font(&self, font: &str) {
        self.form.set_font(font);
    }

    /// Pre-select paper size by its Typst key (e.g. "us-letter", "a4").
    pub fn preselect_paper(&self, paper_key: &str, custom_w: &str, custom_h: &str) {
        self.form.set_paper(paper_key, custom_w, custom_h);
    }

    /// Pre-select line spacing by its value string (e.g. "0.9em", "1.2em").
    pub fn preselect_spacing(&self, spacing_value: &str) {
        self.form.set_spacing(spacing_value);
    }

    /// Pre-select the margin preset by index (0=Normal, 1=Narrow, 2=Wide, 3=LaTeX, 4=Ross).
    pub fn preselect_margin(&self, idx: usize, custom_margin: &str) {
        self.form.set_margin(idx, custom_margin);
    }

    /// Register a callback fired when the user clicks a pin button.
    /// Receives (author, affiliation) — save both to config.
    pub fn set_on_lock_identity(&self, f: impl Fn(String, String) + 'static) {
        *self.on_lock_identity.borrow_mut() = Some(Box::new(f));
    }

    /// Pre-fill author and affiliation from saved defaults (only if the field is currently empty).
    pub fn preselect_locked_identity(&self, author: &str, affiliation: &str) {
        if self.form.author.text().is_empty() && !author.is_empty() {
            self.form.author.set_text(author);
        }
        if self.form.affil.text().is_empty() && !affiliation.is_empty() {
            self.form.affil.set_text(affiliation);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn preselect_metadata(
        &self,
        title: &str,
        subtitle: &str,
        author: &str,
        affiliation: &str,
        course: &str,
        professor: &str,
        date: &str,
    ) {
        self.form.set_metadata(
            title,
            subtitle,
            author,
            affiliation,
            course,
            professor,
            date,
        );
    }

    pub fn preselect_toc(&self, active: bool, depth: u32) {
        self.form.set_toc(active, depth);
    }

    pub fn preselect_title_page(&self, active: bool) {
        self.form.set_title_page(active);
    }

    /// Columns, figures and captions as the document's own template block sets
    /// them, over whatever a sidecar said.
    pub fn preselect_layout_from_document(&self, content: &str) {
        let current = self.form.collect_layout();
        self.form.set_layout(&parse_layout(content, &current));
    }

    pub fn preselect_rubrics(&self, active: bool) {
        self.form.set_rubrics(active);
    }

    pub fn preselect_abstract(&self, active: bool, text: &str) {
        self.form.set_abstract(active, text);
    }

    /// Pre-fill abstract text, overriding whatever the sidecar has. Used to
    /// populate the dialog from the text found directly in the .typ file.
    pub fn override_abstract_text(&self, text: &str) {
        if !text.is_empty() {
            self.form.set_abstract(true, text);
        }
    }

    pub fn preselect_font_size(&self, size: &str) {
        self.form.set_font_size(size);
    }

    pub fn preselect_heading_numbering(&self, active: bool) {
        self.form.set_heading_numbering(active);
    }

    pub fn preselect_heading_format(&self, format: &str) {
        self.form.set_heading_format(format);
    }

    pub fn preselect_keywords(&self, active: bool, text: &str) {
        self.form.set_keywords(active, text);
    }

    pub fn preselect_page_numbers(&self, pos: u32) {
        self.form.set_page_numbers(pos);
    }

    pub fn preselect_header(&self, style: u32) {
        self.form.set_header(style);
    }

    pub fn preselect_languages(&self, langs: &[String]) {
        self.form.set_languages(langs);
    }

    pub fn preselect_packages(&self, pkgs: &[String]) {
        self.form.set_packages(pkgs);
    }

    /// Pre-fill all dialog fields from a sidecar. Called when opening
    /// "Update template Settings" for a document that has a sidecar file.
    pub fn preselect_from_sidecar(&self, s: &SidecarSettings) {
        self.form.apply_settings(s);
    }

    pub fn present(&self) {
        self.window.present();
    }
}

// ── Preview helper ────────────────────────────────────────────────────────────

const PREVIEW_BIB: &str = r#"@book{smith2020,
  author = {Smith, John A.},
  title = {Academic Writing: A Comprehensive Guide},
  year = {2020},
  publisher = {Oxford University Press},
  address = {Oxford},
}
@article{jones2019,
  author = {Jones, Jane B.},
  title = {Modern Approaches to Scholarly Communication},
  journal = {Journal of Academic Research},
  year = {2019},
  volume = {45},
  number = {3},
  pages = {123--145},
}
"#;

fn generate_preset_preview(idx: usize) -> Result<Vec<u8>, String> {
    // Check on-disk cache first (24 h TTL, version-tagged)
    let version = env!("CARGO_PKG_VERSION");
    let cache_path =
        std::env::temp_dir().join(format!("zerkalo_tmpl_preview_{idx}_v{version}.png"));
    let cache_valid = std::fs::metadata(&cache_path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|mtime| mtime.elapsed().ok())
        .map(|age| age < std::time::Duration::from_secs(86400))
        .unwrap_or(false);
    if cache_valid {
        if let Ok(bytes) = std::fs::read(&cache_path) {
            return Ok(bytes);
        }
    }

    let p = &TEMPLATE_PRESETS[idx];
    let settings = preview_settings_for_preset(p);
    render_template_preview(&settings, &idx.to_string(), Some(cache_path))
}

/// A preview of a user-saved template. Uncached: there are few of them, and a
/// stale thumbnail after re-saving one under the same name would be worse than
/// the second it takes to render.
fn generate_saved_preview(saved: &SidecarSettings) -> Result<Vec<u8>, String> {
    let settings = preview_settings_for_saved(saved);
    render_template_preview(&settings, "saved", None)
}

/// The sample document a saved template is previewed with: the template's own
/// formatting, but placeholder metadata — the saved template deliberately
/// carries no title or date (see `user_templates::strip_document_fields`), and
/// an empty title page would show nothing of what the template looks like.
fn preview_settings_for_saved(saved: &SidecarSettings) -> TemplateSettings {
    let mut s = sidecar_to_settings(saved);
    let is_cv = matches!(s.body_kind, BodyKind::Cv);
    s.title = "Sample Document".to_string();
    s.date = "2026".to_string();
    if s.author.is_empty() {
        s.author = "Author Name".to_string();
    }
    if s.affiliation.is_empty() {
        s.affiliation = if is_cv {
            "San Francisco, CA".to_string()
        } else {
            "Sample University".to_string()
        };
    }
    if is_cv {
        if s.subtitle.is_empty() {
            s.subtitle = "jane.doe@example.com".to_string();
        }
        if s.course.is_empty() {
            s.course = "+1 555 012 3456".to_string();
        }
        if s.professor.is_empty() {
            s.professor = "linkedin.com/in/janedoe".to_string();
        }
    }
    if s.include_abstract && s.abstract_text.is_empty() {
        s.abstract_text = PREVIEW_ABSTRACT.to_string();
    }
    // The saved .bib is deliberately not carried into templates, and the
    // preview supplies its own sample bibliography below.
    s.bib_path = None;
    s
}

fn preview_settings_for_preset(p: &TemplatePreset) -> TemplateSettings {
    let spacing = SPACING_OPTIONS
        .get(p.spacing_idx as usize)
        .map(|(_, v)| v.to_string())
        .unwrap_or_else(|| "1.5em".to_string());

    // In CV mode these four rows are relabeled Email/Location/Phone/Links (see
    // generate_cv_template), so the preview needs CV-shaped sample values here
    // instead of the academic-paper ones used for every other body kind.
    let is_cv_preview = matches!(p.body_kind, BodyKind::Cv);

    // Onboarding lets Cal pick default sans/serif fonts (Setup & Onboarding ->
    // Default Fonts) — previews use those (sans for CVs, serif for everything
    // else) until a font is picked per-document, same as new documents (see
    // the CV-switch handler in TemplateDialog::new). Falls back to
    // "Libertinus Serif" — embedded in the Typst compiler, so it always
    // renders correctly — when no default is set yet, or the chosen system
    // font can't be found.
    let preview_font = {
        let cfg = crate::config::shared().borrow().clone();
        let chosen = if is_cv_preview {
            cfg.default_sans_font
        } else {
            cfg.default_serif_font
        };
        if chosen.is_empty() {
            "Libertinus Serif".to_string()
        } else {
            chosen
        }
    };

    TemplateSettings {
        title: "Sample Document".to_string(),
        subtitle: if is_cv_preview {
            "jane.doe@example.com".to_string()
        } else {
            String::new()
        },
        author: "Author Name".to_string(),
        affiliation: if is_cv_preview {
            "San Francisco, CA".to_string()
        } else {
            "Sample University".to_string()
        },
        course: if is_cv_preview {
            "+1 555 012 3456".to_string()
        } else {
            String::new()
        },
        professor: if is_cv_preview {
            "linkedin.com/in/janedoe".to_string()
        } else {
            String::new()
        },
        date: "2026".to_string(),
        style_idx: p.style_idx as usize,
        paper_idx: p.paper_idx as usize,
        custom_paper_w: String::new(),
        custom_paper_h: String::new(),
        margin_idx: p.margin_idx as usize,
        custom_margin: String::new(),
        font: preview_font,
        font_size: "12pt".to_string(),
        spacing,
        page_num_pos: p.page_num_pos,
        header_style: p.header_idx,
        include_toc: false,
        toc_depth: 2,
        include_abstract: p.include_abstract,
        abstract_text: PREVIEW_ABSTRACT.to_string(),
        include_keywords: false,
        keywords: String::new(),
        heading_numbering: false,
        numbering_format: String::new(),
        languages: Vec::new(),
        packages: Vec::new(),
        dropcap_font: String::new(),
        dropcap_lines: 3,
        dropcap_color: String::new(),
        body_kind: p.body_kind,
        poetry: PoetryOptions {
            preset: if p.poetry_preset.is_empty() {
                PoetryOptions::default().preset
            } else {
                p.poetry_preset.to_string()
            },
            number_every: 0,
        },
        bib_path: None,
        include_title_page: true,
        include_bibliography: true,
        include_rubrics: false,
        layout: Default::default(),
    }
}

const PREVIEW_ABSTRACT: &str =
    "This sample abstract demonstrates the layout for this template style. \
    It summarises the main argument and methodology of the paper.";

/// Compile `settings` into a one-page PNG, with sample body content so the
/// preview shows headings, citations and a bibliography rather than an empty
/// starter document. `tag` only keeps concurrent previews' temp files apart;
/// `cache_path`, when given, is where the rendered page is remembered.
fn render_template_preview(
    settings: &TemplateSettings,
    tag: &str,
    cache_path: Option<PathBuf>,
) -> Result<Vec<u8>, String> {
    let body_kind = settings.body_kind;
    let bib_style_name = CITATION_STYLES
        .get(settings.style_idx)
        .map(|(_, k)| bib_style(k))
        .unwrap_or("apa");
    let mut preamble = generate_typst_template(settings);

    // For CVs and letters the template already contains full content — no body to append.
    if matches!(
        body_kind,
        BodyKind::Cv | BodyKind::Letter | BodyKind::Poetry | BodyKind::Verbatim
    ) {
        let tmp_dir = std::env::temp_dir();
        let typ_path = tmp_dir.join(format!("zerkalo_tmpl_preview_{tag}.typ"));
        std::fs::write(&typ_path, &preamble).map_err(|e| e.to_string())?;
        // CV templates `#import "cv-helpers.typ"` — inject it as a virtual
        // override next to the preview file rather than relying on a real
        // file existing at that path (nothing else in the app writes one
        // there, so every CV preset preview failed to compile before this).
        let mut overrides = std::collections::HashMap::new();
        if matches!(body_kind, BodyKind::Cv) {
            overrides.insert(
                tmp_dir.join("cv-helpers.typ"),
                crate::cv_mode::CV_HELPERS_TYPST.to_string(),
            );
        }
        return crate::compiler::compile_to_png_bytes(
            &typ_path,
            1.5,
            &overrides,
            &std::collections::HashMap::new(),
            None,
        )
        .map(|pages| {
            let png = pages.into_iter().next().unwrap_or_default();
            if let Some(ref c) = cache_path {
                let _ = std::fs::write(c, &png);
            }
            png
        });
    }

    // Replace the starter body with richer sample content
    let body = match body_kind {
        BodyKind::Book => PREVIEW_BOOK_BODY,
        BodyKind::Academic
        | BodyKind::Cv
        | BodyKind::Letter
        | BodyKind::Poetry
        | BodyKind::Verbatim => PREVIEW_ACADEMIC_BODY,
    };
    // Strip everything from the first chapter/section marker onward and append rich body
    let marker = match body_kind {
        BodyKind::Book => "// ── Chapters",
        BodyKind::Academic
        | BodyKind::Cv
        | BodyKind::Letter
        | BodyKind::Poetry
        | BodyKind::Verbatim => "// ── Document body",
    };
    if let Some(pos) = preamble.find(marker) {
        preamble.truncate(pos);
    }
    let bib_line =
        format!("#bibliography(\"zerkalo_preview_refs.bib\", style: \"{bib_style_name}\")");
    preamble.push_str(body);
    preamble.push('\n');
    preamble.push_str(&bib_line);
    preamble.push('\n');

    let tmp_dir = std::env::temp_dir();
    let bib_path = tmp_dir.join("zerkalo_preview_refs.bib");
    let typ_path = tmp_dir.join(format!("zerkalo_tmpl_preview_{tag}.typ"));
    std::fs::write(&bib_path, PREVIEW_BIB).map_err(|e| e.to_string())?;
    std::fs::write(&typ_path, &preamble).map_err(|e| e.to_string())?;

    crate::compiler::compile_to_png_bytes(
        &typ_path,
        1.5,
        &std::collections::HashMap::new(),
        &std::collections::HashMap::new(),
        None,
    )
    .map(|pages| {
        // Page 2 shows the content style; fall back to page 1 if only one page
        let page_idx = if pages.len() > 1 { 1 } else { 0 };
        let png = pages.into_iter().nth(page_idx).unwrap_or_default();
        if let Some(ref c) = cache_path {
            let _ = std::fs::write(c, &png);
        }
        png
    })
}

const PREVIEW_ACADEMIC_BODY: &str = r#"
= Introduction

This study examines the nature of academic discourse @jones2019[p.~125].
As recent scholarship has shown, effective writing requires careful
attention to structure and argumentation @smith2020.
The present analysis builds upon established frameworks to offer
a new perspective on scholarly communication.

Prior research has established the fundamental importance of clear
argumentation in academic writing @smith2020[chap.~3].
The relationship between form and content has been the subject of
considerable scholarly debate, and the field continues to evolve.

== Background

Several theoretical traditions have informed this inquiry.
First, rhetorical theory emphasises the importance of audience
awareness and situational context @jones2019.
Second, genre theory draws attention to the conventions that
govern scholarly communication across disciplines @smith2020.

= Methods

The methodology employed in this study follows standard practices
in the field @jones2019. Data were gathered from a range of primary
and secondary sources, then analysed using established interpretive
techniques. Each source was evaluated for reliability and relevance.

== Data Analysis

The analysis proceeded in three stages. First, all sources were
catalogued and cross-referenced. Second, thematic patterns were
identified across the corpus. Third, these patterns were interpreted
in light of current theoretical frameworks @smith2020[pp.~45--67].

= Conclusion

This paper has demonstrated the central role of clear structure
in academic writing @smith2020.
Further research should examine the ways in which digital tools
continue to reshape scholarly communication practices @jones2019.

#pagebreak()

"#;

const PREVIEW_BOOK_BODY: &str = r#"
= Chapter One: The Beginning

The first chapter opens the narrative, establishing the world
and the central questions that will guide the reader through the text.
Here the author sets the stage, introducing the key themes that
will develop over the course of the work.

Second paragraph continues the opening, deepening the scene and
beginning to draw the reader into the argument.
Details accumulate, each one chosen to serve the larger purpose
of the work.

== A First Section

Further elaboration follows, each paragraph contributing to the whole.
The author's voice comes through clearly, guiding the reader
with care and precision through the material.

#pagebreak()

= Chapter Two: Development

The second chapter advances the central argument, building on
the foundations laid in the opening chapter.
New material is introduced, connecting to earlier themes
while moving the narrative forward in unexpected directions.

Further paragraphs deepen the analysis, drawing threads together
and pointing toward the resolution that the final chapters
will bring. The reader is carried forward by the momentum
of the argument and the clarity of the prose.

#pagebreak()

"#;

const TEMPLATE_BEGIN: &str = "// ZERKALO-TEMPLATE-BEGIN";
const TEMPLATE_END: &str = "// ZERKALO-TEMPLATE-END";

/// Extract the `@zerkalo-style` key from a document's header comments.
/// Map a `@zerkalo-style` key back to the human-readable citation style name.
pub fn style_name_for_key(key: &str) -> Option<&'static str> {
    CITATION_STYLES
        .iter()
        .find(|(_, k)| *k == key)
        .map(|(name, _)| *name)
}

pub fn parse_style_key(content: &str) -> Option<String> {
    for line in preamble_region(content).lines() {
        if let Some(rest) = line.trim().strip_prefix("// @zerkalo-style:") {
            let key = rest.trim().to_string();
            if !key.is_empty() {
                return Some(key);
            }
        }
    }
    None
}

pub fn parse_doc_kind(content: &str) -> Option<String> {
    for line in content.lines().take(20) {
        if let Some(rest) = line.trim().strip_prefix("// @zerkalo-kind:") {
            let kind = rest.trim().to_string();
            if !kind.is_empty() {
                return Some(kind);
            }
        }
    }
    None
}

/// The document *body* is the ground truth for whether it's a CV — a sidecar
/// or `@zerkalo-kind` marker can drift out of sync with the actual content
/// (e.g. an older Zerkalo version that regenerated the preamble from the
/// wrong body-kind state once, which then got written back into the sidecar
/// and kept perpetuating itself), but a body that calls `#cv-section(...)` or
/// imports `cv-helpers.typ` unambiguously needs a CV preamble regardless of
/// what any metadata says. "Update template Settings" checks this after
/// consulting the sidecar/marker and overrides to CV if it disagrees — see
/// `open_template_for_active_document` in `app_window/mod.rs`, the single
/// shared entry point for both the header's "Template" button and the
/// hamburger's "Update template Settings…" (the two used to be separate
/// ~110-line copies of this preselection sequence; consolidated so they
/// can't drift from each other, including this check).
pub fn body_looks_like_cv(content: &str) -> bool {
    content.contains("#cv-section(") || content.contains("#import \"cv-helpers.typ\"")
}

pub fn parse_cv_style(content: &str) -> Option<String> {
    for line in content.lines().take(20) {
        if let Some(rest) = line.trim().strip_prefix("// @zerkalo-cv-style:") {
            let style = rest.trim().to_string();
            if !style.is_empty() {
                return Some(style);
            }
        }
    }
    None
}

/// Parse `#set text(font: "…")` from document content.
pub fn parse_font(content: &str) -> Option<String> {
    // Handle both inline  ("#set text(font: "X", ...)")
    // and multi-line  ("#set text(\n  font: "X",\n)") forms.
    // Returns the LAST occurrence so the effective (overriding) value is reported.
    let mut last_found: Option<String> = None;
    let mut in_set_text = false;
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with("//") {
            continue;
        }
        if t.starts_with("#set text(") {
            in_set_text = true;
        }
        if in_set_text {
            if let Some(start) = t.find("font:") {
                let after = t[start + 5..].trim_start();
                // Escape-aware: a font name written with an escaped quote is
                // emitted correctly by typst_str, so reading it back by
                // stopping at the first raw `"` would round-trip it to junk.
                if let Some(after) = after.strip_prefix('"') {
                    let f = parse_typst_string_value(after);
                    if !f.is_empty() {
                        last_found = Some(f);
                    }
                }
            }
            // Close the block: inline form ends with ")" on same line as "#set text(",
            // multi-line form has ")" alone on its own line.
            let opened_inline = t.starts_with("#set text(") && t.contains(')');
            let closed_alone = !t.starts_with("#set text(") && t.starts_with(')');
            if opened_inline || closed_alone {
                in_set_text = false;
            }
        }
    }
    last_found
}

pub fn parse_dropcap_font(content: &str) -> Option<String> {
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with("#let dropcap = dropcap.with(") {
            if let Some(start) = t.find("font:") {
                let after = t[start + 5..].trim_start();
                if let Some(after) = after.strip_prefix('"') {
                    if let Some(end) = after.find('"') {
                        let f = after[..end].to_string();
                        if !f.is_empty() {
                            return Some(f);
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn parse_dropcap_color(content: &str) -> Option<String> {
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with("#let dropcap = dropcap.with(") {
            if let Some(start) = t.find("fill:") {
                let after = t[start + 5..].trim_start();
                let value: String = after
                    .chars()
                    .take_while(|c| *c != ',' && *c != ')')
                    .collect();
                let value = value.trim().to_string();
                if !value.is_empty() {
                    return Some(value);
                }
            }
        }
    }
    None
}

/// Parse `size: Xpt` from `#set text(…)` in document content.
pub fn parse_font_size(content: &str) -> Option<String> {
    let mut last_found: Option<String> = None;
    let mut in_set_text = false;
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with("//") {
            continue;
        }
        if t.starts_with("#set text(") {
            in_set_text = true;
        }
        if in_set_text {
            if let Some(start) = t.find("size:") {
                let after = t[start + 5..].trim_start();
                let token: String = after
                    .chars()
                    .take_while(|c| !c.is_whitespace() && !matches!(c, ',' | ')'))
                    .collect();
                if !token.is_empty() {
                    last_found = Some(token);
                }
            }
            let opened_inline = t.starts_with("#set text(") && t.contains(')');
            let closed_alone = !t.starts_with("#set text(") && t.starts_with(')');
            if opened_inline || closed_alone {
                in_set_text = false;
            }
        }
    }
    last_found
}

/// The document's line spacing as the format bar shows it: the option's name
/// ("Single", "1.5 Lines", "Double"), the raw value for anything else, or
/// "spacing" when the document doesn't set one.
pub(crate) fn spacing_label(content: &str) -> String {
    match parse_spacing(content) {
        Some(v) => spacing_index(&v).map_or(v, |i| SPACING_OPTIONS[i].0.to_string()),
        None => "spacing".into(),
    }
}

/// Which line-spacing option a document's `leading:` corresponds to, including
/// the values older versions wrote for the same labels — see [`LEGACY_SPACING`].
fn spacing_index(value: &str) -> Option<usize> {
    SPACING_OPTIONS
        .iter()
        .position(|(_, v)| *v == value)
        .or_else(|| {
            LEGACY_SPACING
                .iter()
                .find(|(v, _)| *v == value)
                .map(|(_, i)| *i)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An academic template as the generator actually emits it, for the
    /// document-is-the-truth parsers and the surgical preamble edits.
    fn generated_document() -> String {
        let mut s = sidecar_to_settings(&SidecarSettings::default());
        s.title = "A Study".into();
        s.author = "Jane Doe".into();
        s.style_idx = 1;
        s.paper_idx = 1;
        s.margin_idx = 2;
        s.font = "EB Garamond".into();
        s.font_size = "14pt".into();
        s.page_num_pos = 3;
        s.header_style = 2;
        s.heading_numbering = true;
        s.numbering_format = "1.".into();
        s.packages = vec!["pkg_showybox".into()];
        s.languages = vec!["lang_el".into()];
        generate_typst_template(&s)
    }

    #[test]
    fn changing_the_font_touches_only_the_font() {
        let doc = generated_document();
        let edited = set_template_font(&doc, "Palatino").expect("template block is present");

        assert_eq!(parse_font(&edited).as_deref(), Some("Palatino"));
        // Everything else survives byte-for-byte: exactly one line differs.
        let changed: Vec<_> = doc
            .lines()
            .zip(edited.lines())
            .filter(|(a, b)| a != b)
            .collect();
        assert_eq!(
            changed.len(),
            1,
            "expected one changed line, got {changed:?}"
        );
        assert_eq!(doc.lines().count(), edited.lines().count());
    }

    #[test]
    fn changing_the_font_size_touches_only_the_size() {
        let doc = generated_document();
        let edited = set_template_font_size(&doc, "11pt").expect("template block is present");

        assert_eq!(parse_font_size(&edited).as_deref(), Some("11pt"));
        assert_eq!(parse_font(&edited).as_deref(), Some("EB Garamond"));
        let changed = doc
            .lines()
            .zip(edited.lines())
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(changed, 1);
    }

    #[test]
    fn font_change_on_a_cv_keeps_the_cv_preamble() {
        let mut s = sidecar_to_settings(&SidecarSettings::default());
        s.body_kind = BodyKind::Cv;
        s.author = "Jane Doe".into();
        let doc = generate_typst_template(&s);

        let edited = set_template_font(&doc, "Palatino").expect("CV has a template block");
        assert_eq!(parse_font(&edited).as_deref(), Some("Palatino"));
        assert!(edited.contains("#import \"cv-helpers.typ\""));
        assert!(edited.contains("#let CV_STYLE ="));
    }

    #[test]
    fn a_document_zerkalo_did_not_generate_is_never_rewritten() {
        // The format bar's font picker used to regenerate the whole preamble
        // here, which for a hand-written .typ meant apply_body_splice found no
        // body marker and replaced the entire file with a starter template —
        // no confirmation, no backup. Refusing is the only safe answer.
        let hand_written =
            "#set text(font: \"Times New Roman\", size: 12pt)\n\n= My Notes\n\nText.\n";
        assert!(set_template_font(hand_written, "Palatino").is_none());
        assert!(set_template_font_size(hand_written, "11pt").is_none());
        assert!(!has_template_block(hand_written));
    }

    #[test]
    fn an_unparseable_font_size_is_refused_rather_than_written() {
        let doc = generated_document();
        assert!(set_template_font_size(&doc, "huge").is_none());
        assert!(set_template_font_size(&doc, "-3pt").is_none());
        assert!(set_template_font(&doc, "  ").is_none());
    }

    #[test]
    fn a_font_name_with_a_quote_stays_inside_its_string_literal() {
        let doc = generated_document();
        let edited = set_template_font(&doc, "Weird \"Quoted\" Face").unwrap();
        assert!(edited.contains(r#"font: "Weird \"Quoted\" Face""#));
        assert_eq!(
            parse_font(&edited).as_deref(),
            Some("Weird \"Quoted\" Face")
        );
    }

    #[test]
    fn generated_settings_round_trip_back_out_of_the_document() {
        // Without these, "Update template Settings" on a document with no
        // sidecar showed form defaults, and Apply then wrote those defaults in
        // — silently resetting size, page numbers, headers, packages and
        // languages the document already had.
        let doc = generated_document();

        assert_eq!(parse_font_size(&doc).as_deref(), Some("14pt"));
        assert_eq!(parse_page_numbers(&doc), 3);
        assert_eq!(parse_header_style(&doc), 2);
        assert_eq!(parse_packages(&doc), vec!["pkg_showybox".to_string()]);
        assert_eq!(parse_languages(&doc), vec!["lang_el".to_string()]);
        assert_eq!(parse_heading_numbering(&doc), (true, "1.".to_string()));
        assert!(has_page_margins(&doc));
        assert_eq!(parse_margin(&doc), 2);
    }

    #[test]
    fn page_numbers_read_as_none_when_the_generator_emitted_none() {
        let mut s = sidecar_to_settings(&SidecarSettings::default());
        s.page_num_pos = 4;
        let doc = generate_typst_template(&s);
        assert_eq!(parse_page_numbers(&doc), 4);
        assert_eq!(parse_header_style(&doc), 0);
        assert!(parse_packages(&doc).is_empty());
        assert!(parse_languages(&doc).is_empty());
    }

    #[test]
    fn a_hand_written_document_reports_no_margins_to_copy() {
        // parse_margin answers "Normal" for a document that sets no margins at
        // all, so callers need has_page_margins to tell the two apart or a
        // remembered custom margin gets overwritten with a preset.
        assert!(!has_page_margins("= Heading\n\nText.\n"));
    }

    #[test]
    fn splice_reports_when_it_refuses_an_incompatible_template() {
        let mut cv = sidecar_to_settings(&SidecarSettings::default());
        cv.body_kind = BodyKind::Cv;
        let cv_doc = generate_typst_template(&cv);
        let academic = generate_typst_template(&sidecar_to_settings(&SidecarSettings::default()));

        let (out, outcome) = apply_body_splice_reporting(&cv_doc, &academic);
        assert_eq!(outcome, SpliceOutcome::RefusedIncompatible);
        assert_eq!(out, cv_doc, "a refusal must leave the document untouched");
    }

    #[test]
    fn splice_adopts_untemplated_text_as_the_body_instead_of_replacing_it() {
        // A document with real content but no body marker at all — the user
        // started writing before ever applying a template — must keep that
        // writing as the new document's body rather than losing it to the
        // fresh template's placeholder body.
        let fresh = generate_typst_template(&sidecar_to_settings(&SidecarSettings::default()));
        let (out, outcome) = apply_body_splice_reporting("= Just my notes\n", &fresh);
        assert_eq!(outcome, SpliceOutcome::BodyAdopted);
        assert!(out.contains("= Just my notes"));
        assert!(
            out.contains("ZERKALO-TEMPLATE-BEGIN"),
            "has a real preamble now"
        );
        assert!(
            !out.contains("Start writing here..."),
            "the generator's own placeholder body must not survive"
        );
    }

    #[test]
    fn splice_reports_a_whole_document_replacement_only_when_theres_nothing_to_keep() {
        let fresh = generate_typst_template(&sidecar_to_settings(&SidecarSettings::default()));
        let (out, outcome) = apply_body_splice_reporting("   \n\n", &fresh);
        assert_eq!(outcome, SpliceOutcome::WholeDocumentReplaced);
        assert_eq!(out, fresh);
    }

    #[test]
    fn splice_reports_an_ordinary_preserved_body() {
        let doc = generated_document();
        let (out, outcome) = apply_body_splice_reporting(&doc, &doc);
        assert_eq!(outcome, SpliceOutcome::Preserved);
        assert_eq!(out, doc);
    }

    #[test]
    fn an_atomic_write_leaves_no_temp_file_behind() {
        let dir = std::env::temp_dir().join(format!("zerkalo-atomic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("doc.typ");

        write_atomically(&path, "first\n").unwrap();
        write_atomically(&path, "second\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "second\n");

        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n != "doc.typ")
            .collect();
        assert!(
            leftovers.is_empty(),
            "stray files left behind: {leftovers:?}"
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn backing_up_never_overwrites_an_earlier_backup() {
        let dir = std::env::temp_dir().join(format!("zerkalo-backup-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("doc.typ");

        std::fs::write(&path, "original\n").unwrap();
        let first = backup_document(&path).unwrap();
        std::fs::write(&path, "damaged\n").unwrap();
        let second = backup_document(&path).unwrap();

        assert_ne!(first, second);
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "original\n");
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "damaged\n");

        std::fs::remove_dir_all(&dir).ok();
    }

    /// Compile `settings` and return the failure message, if any.
    fn compile_failure(settings: &TemplateSettings) -> Option<String> {
        use std::collections::HashMap;
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir();
        let path = dir.join(format!("zerkalo_matrix_{}_{n}.typ", std::process::id()));
        std::fs::write(&path, generate_typst_template(settings)).unwrap();

        let mut overrides = HashMap::new();
        overrides.insert(
            dir.join("cv-helpers.typ"),
            include_str!("../../../templates/cv-helpers.typ").to_string(),
        );
        let result =
            crate::compiler::compile_to_pdf_bytes(&path, &overrides, &HashMap::new(), None);
        let _ = std::fs::remove_file(&path);
        result.err()
    }

    fn matrix_base() -> TemplateSettings {
        let mut s = sidecar_to_settings(&SidecarSettings::default());
        s.title = "Sample Document".into();
        s.author = "Author Name".into();
        s.affiliation = "Sample University".into();
        s.font = "Libertinus Serif".into();
        s.font_size = "12pt".into();
        s.spacing = "0.65em".into();
        s
    }

    /// Every generated combination has to compile. A setting that produces
    /// broken Typst doesn't give the user an ugly document — it gives them one
    /// that won't build, with an error pointing at source they never wrote.
    #[test]
    fn every_citation_style_compiles_for_every_body_kind() {
        let mut failures = Vec::new();
        for (idx, (name, _)) in CITATION_STYLES.iter().enumerate() {
            for kind in [
                BodyKind::Academic,
                BodyKind::Book,
                BodyKind::Letter,
                BodyKind::Poetry,
                BodyKind::Verbatim,
            ] {
                let mut s = matrix_base();
                s.style_idx = idx;
                s.body_kind = kind;
                if let Some(e) = compile_failure(&s) {
                    failures.push(format!("{name} / {kind:?}: {e}"));
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn every_poetry_option_compiles() {
        let mut failures = Vec::new();
        for (name, key) in POETRY_PRESETS {
            for (label, every) in POETRY_NUMBERING {
                let mut s = matrix_base();
                s.body_kind = BodyKind::Poetry;
                s.poetry = PoetryOptions {
                    preset: key.to_string(),
                    number_every: *every,
                };
                if let Some(e) = compile_failure(&s) {
                    failures.push(format!("{name} / {label}: {e}"));
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn verbatim_compiles_with_many_speakers_and_both_layouts() {
        let mut s = matrix_base();
        s.body_kind = BodyKind::Verbatim;
        s.title = "Verbatim 4: \"the hallway\"".into();
        s.affiliation = "CPE Unit 1".into();
        let out = generate_typst_template(&s);
        assert!(out.contains("#let P = say.with(\"P\")"));
        assert_eq!(parse_doc_kind(&out).as_deref(), Some("verbatim"));
        assert!(compile_failure(&s).is_none(), "{:?}", compile_failure(&s));

        let extra = format!(
            "{out}\n#let Dtr = say.with(\"Dtr\")\n#let Chap = say.with(\"Chap\")\n#Dtr[One]\n#Chap([Two], feel: [a], note: [b])\n#say(\"Pastor\", [Three])\n"
        );
        for variant in [
            extra.clone(),
            extra.replace(
                "#let P = say",
                "#verbatim-columns.update(false)\n#let P = say",
            ),
        ] {
            let path =
                std::env::temp_dir().join(format!("zerkalo_verbatim_{}.typ", std::process::id()));
            std::fs::write(&path, &variant).unwrap();
            let r = crate::compiler::compile_to_pdf_bytes(
                &path,
                &std::collections::HashMap::new(),
                &std::collections::HashMap::new(),
                None,
            );
            let _ = std::fs::remove_file(&path);
            assert!(r.is_ok(), "{:?}", r.err());
        }
    }

    #[test]
    fn verbatim_settings_round_trip_and_keep_their_own_paragraph_rule() {
        let mut s = matrix_base();
        s.body_kind = BodyKind::Verbatim;
        let back = sidecar_to_settings(&build_sidecar(&s));
        assert_eq!(back.body_kind, BodyKind::Verbatim);
        let out = generate_typst_template(&back);
        assert_eq!(update_par_for_style(&out, "apa"), out);
    }

    #[test]
    fn poetry_markup_stays_out_of_other_body_kinds() {
        for kind in [BodyKind::Academic, BodyKind::Book, BodyKind::Letter] {
            let mut s = matrix_base();
            s.body_kind = kind;
            let out = generate_typst_template(&s);
            assert!(!out.contains("verseatile"), "{kind:?}");
            assert!(
                !out.contains("first-line-indent: 0pt, justify: false"),
                "{kind:?}"
            );
            assert!(!out.contains("@zerkalo-kind"), "{kind:?}");
        }
    }

    #[test]
    fn poetry_settings_round_trip_through_the_sidecar() {
        let mut s = matrix_base();
        s.body_kind = BodyKind::Poetry;
        s.poetry = PoetryOptions {
            preset: "elegant".into(),
            number_every: 5,
        };
        let back = sidecar_to_settings(&build_sidecar(&s));
        assert_eq!(back.body_kind, BodyKind::Poetry);
        assert_eq!(back.poetry, s.poetry);
        let out = generate_typst_template(&back);
        assert!(out.contains("#show: preset-elegant"));
        assert!(out.contains("#verse-numbering(true, modulo: 5)"));
        assert_eq!(parse_doc_kind(&out).as_deref(), Some("poetry"));
    }

    #[test]
    fn every_page_setting_compiles() {
        let mut failures = Vec::new();

        for (idx, (name, _)) in PAPER_SIZES.iter().enumerate() {
            let mut s = matrix_base();
            s.paper_idx = idx;
            s.custom_paper_w = "180".into();
            s.custom_paper_h = "250".into();
            if let Some(e) = compile_failure(&s) {
                failures.push(format!("paper {name}: {e}"));
            }
        }
        for (idx, name) in MARGIN_PRESETS.iter().enumerate() {
            let mut s = matrix_base();
            s.margin_idx = idx;
            s.custom_margin = "1.4".into();
            if let Some(e) = compile_failure(&s) {
                failures.push(format!("margin {name}: {e}"));
            }
        }
        for (pos, name) in PAGE_NUM_OPTIONS.iter().enumerate() {
            let mut s = matrix_base();
            s.page_num_pos = pos as u32;
            if let Some(e) = compile_failure(&s) {
                failures.push(format!("page numbers {name}: {e}"));
            }
        }
        for (style, name) in HEADER_OPTIONS.iter().enumerate() {
            let mut s = matrix_base();
            s.header_style = style as u32;
            if let Some(e) = compile_failure(&s) {
                failures.push(format!("header {name}: {e}"));
            }
        }
        for (_, value) in SPACING_OPTIONS {
            let mut s = matrix_base();
            s.spacing = value.to_string();
            if let Some(e) = compile_failure(&s) {
                failures.push(format!("spacing {value}: {e}"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn every_section_and_language_option_compiles() {
        let mut failures = Vec::new();

        for (_, pattern) in NUMBERING_FORMATS {
            let mut s = matrix_base();
            s.heading_numbering = true;
            s.numbering_format = pattern.to_string();
            if let Some(e) = compile_failure(&s) {
                failures.push(format!("numbering {pattern}: {e}"));
            }
        }
        {
            let mut s = matrix_base();
            s.include_toc = true;
            s.toc_depth = 3;
            s.include_abstract = true;
            s.abstract_text = "An abstract with *emphasis* in it.".into();
            s.include_keywords = true;
            s.keywords = "one, two, three".into();
            if let Some(e) = compile_failure(&s) {
                failures.push(format!("front matter: {e}"));
            }
        }
        for (key, name, _) in LANGUAGES {
            let mut s = matrix_base();
            s.languages = vec![key.to_string()];
            if let Some(e) = compile_failure(&s) {
                failures.push(format!("language {name}: {e}"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn every_cv_style_compiles_on_every_paper_and_margin() {
        let mut failures = Vec::new();
        for (style_idx, cv_style) in CV_STYLE_OPTIONS.iter().enumerate() {
            for (paper_idx, paper_size) in PAPER_SIZES.iter().enumerate() {
                for (margin_idx, margin_preset) in MARGIN_PRESETS.iter().enumerate() {
                    let mut s = matrix_base();
                    s.body_kind = BodyKind::Cv;
                    s.style_idx = style_idx;
                    s.paper_idx = paper_idx;
                    s.custom_paper_w = "180".into();
                    s.custom_paper_h = "250".into();
                    s.margin_idx = margin_idx;
                    s.custom_margin = "1.4".into();
                    if let Some(e) = compile_failure(&s) {
                        failures.push(format!(
                            "CV {} / {} / {}: {e}",
                            cv_style.0, paper_size.0, margin_preset,
                        ));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Needs the Typst package cache (or network) for `@preview` imports, so
    /// it's opt-in: `cargo test -- --ignored packages`.
    #[test]
    #[ignore]
    fn every_extra_package_compiles() {
        let mut failures = Vec::new();
        for (key, name, _, _) in EXTRA_PACKAGES {
            let mut s = matrix_base();
            s.packages = vec![key.to_string()];
            if *key == "pkg_droplet" {
                s.dropcap_font = "Libertinus Serif".into();
                s.dropcap_lines = 4;
                s.dropcap_color = "rgb(\"#a3231f\")".into();
            }
            if let Some(e) = compile_failure(&s) {
                failures.push(format!("package {name}: {e}"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Render a paragraph at `leading` on an auto-height page and report how
    /// tall it came out, in pixels — the only honest way to check line spacing,
    /// since Typst's `leading` is a gap between lines and not a multiplier.
    fn rendered_height(leading: &str) -> f64 {
        use std::collections::HashMap;
        let src = format!(
            "#set page(width: 6in, height: auto, margin: 0pt)\n\
             #set text(font: \"Libertinus Serif\", size: 12pt)\n\
             #set par(leading: {leading}, spacing: {leading}, justify: true)\n\
             {}\n",
            "Lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor. "
                .repeat(20)
        );
        let path = std::env::temp_dir().join(format!(
            "zerkalo_leading_{}_{leading}.typ",
            std::process::id()
        ));
        std::fs::write(&path, src).unwrap();
        let pages = crate::compiler::compile_to_png_bytes(
            &path,
            1.0,
            &HashMap::new(),
            &HashMap::new(),
            None,
        )
        .expect("leading probe compiles");
        let _ = std::fs::remove_file(&path);
        // PNG height is the second u32 of the IHDR chunk.
        let b = &pages[0];
        u32::from_be_bytes([b[20], b[21], b[22], b[23]]) as f64
    }

    #[test]
    fn the_spacing_options_render_in_the_proportion_they_are_labelled_with() {
        let one_and_a_half = rendered_height(SPACING_OPTIONS[1].1);
        let double = rendered_height(SPACING_OPTIONS[2].1);
        let ratio = one_and_a_half / double;
        assert!(
            (ratio - 0.75).abs() < 0.03,
            "1.5 lines renders at {ratio:.2} of double spacing, not 0.75"
        );
    }

    #[test]
    fn the_spacing_written_by_older_versions_still_maps_to_its_option() {
        // A document set to the old "Double" must re-open on Double, not fall
        // through to Single and get single-spaced by the next Apply.
        assert_eq!(spacing_index("1.2em"), Some(2));
        assert_eq!(spacing_index("0.9em"), Some(1));
        assert_eq!(spacing_index("0.65em"), Some(0));
        assert_eq!(spacing_index("2em"), Some(2));
        assert_eq!(spacing_index("nonsense"), None);
    }

    #[test]
    fn mla_leaves_body_paragraphs_indented() {
        // The heading block's `first-line-indent: 0pt` must stay scoped to it.
        let mut s = matrix_base();
        s.style_idx = CITATION_STYLES
            .iter()
            .position(|(_, k)| *k == "mla")
            .unwrap();
        let doc = generate_typst_template(&s);

        assert!(
            doc.contains("amount: 0.5in, all: true"),
            "body indent is set"
        );
        for line in doc.lines() {
            if line.contains("first-line-indent: 0pt") {
                assert!(
                    line.starts_with("  "),
                    "the zero-indent rule must be inside a block, not top level: {line:?}"
                );
            }
        }
    }

    #[test]
    fn paragraphs_are_set_apart_by_the_indent_not_an_extra_gap() {
        for (_, leading) in SPACING_OPTIONS {
            let mut s = matrix_base();
            s.spacing = leading.to_string();
            let doc = generate_typst_template(&s);
            assert!(
                doc.contains(&format!("leading: {leading}, spacing: {leading}")),
                "paragraph spacing should equal the line gap ({leading})"
            );
        }
    }

    #[test]
    fn apa_does_not_print_the_label_the_seventh_edition_removed() {
        let mut s = matrix_base();
        s.style_idx = CITATION_STYLES
            .iter()
            .position(|(_, k)| *k == "apa")
            .unwrap();
        let doc = generate_typst_template(&s);
        assert!(!doc.contains("Running head:"));
    }

    #[test]
    fn an_abstract_still_fits_on_the_smallest_paper() {
        let mut s = matrix_base();
        s.paper_idx = PAPER_SIZES.iter().position(|(_, k)| *k == "a5").unwrap();
        s.margin_idx = 2; // Wide — 2in left and right, on a 148mm-wide page
        s.include_abstract = true;
        s.abstract_text = "A short abstract that must not be squeezed into a sliver.".into();
        let doc = generate_typst_template(&s);
        assert!(
            !doc.contains("inset: (x: 1in)"),
            "fixed-inch inset is paper-dependent"
        );
        assert!(compile_failure(&s).is_none());
        assert!(doc.contains("inset: (x: 8%)"));
    }

    #[test]
    fn every_gallery_preset_preview_compiles() {
        // Regression coverage for the New from template gallery: every preset
        // (including the CV ones, whose preview previously always failed —
        // they `#import "cv-helpers.typ"` but generate_preset_preview passed
        // an empty override map, so nothing ever provided that file) must
        // actually render, or the gallery silently shows a blank preview.
        for (idx, p) in TEMPLATE_PRESETS.iter().enumerate() {
            let result = generate_preset_preview(idx);
            assert!(
                result.is_ok(),
                "preset {idx} ({}) should preview: {:?}",
                p.name,
                result.err()
            );
            assert!(
                !result.unwrap().is_empty(),
                "preset {idx} ({}) produced an empty preview",
                p.name
            );
        }
    }

    #[test]
    fn sidebar_cv_uses_two_column_layout_and_new_helpers() {
        let settings = TemplateSettings {
            title: String::new(),
            subtitle: String::new(),
            author: "Jane Doe".to_string(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 3,
            paper_idx: 1,
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            margin_idx: 1,
            custom_margin: String::new(),
            font: "Linux Libertine".to_string(),
            font_size: "10.5pt".to_string(),
            spacing: "0.65em".to_string(),
            page_num_pos: 4,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            heading_numbering: false,
            numbering_format: String::new(),
            languages: Vec::new(),
            packages: Vec::new(),
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Cv,
            poetry: Default::default(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let src = generate_typst_template(&settings);
        assert!(src.contains("#let CV_STYLE = \"sidebar\""));
        assert!(src.contains("#let mylink(url, label)"));
        assert!(src.contains("#let taglist(items)"));
        assert!(src.contains("#import \"cv-helpers.typ\": cv-section"));
        assert!(src.contains("columns: (1fr, 2fr)"));
        assert!(src.contains("#taglist((\"Interest one\""));
        assert!(src.contains(
            "#cv-section(category: (\"Publication\", \"Presentation\"), style: CV_STYLE)"
        ));

        // Profile summary sits full-width above the two-column grid (not the
        // unrelated #grid(...) inside the shared #section helper's "modern"
        // branch, which appears earlier in the preamble regardless of style).
        let profile_pos = src
            .find("#section(\"Profile\")")
            .expect("Profile section present");
        let grid_pos = src
            .find("columns: (1fr, 2fr)")
            .expect("two-column grid present");
        assert!(
            profile_pos < grid_pos,
            "Profile summary should come before the two-column grid"
        );
        assert!(src.contains("#let cv-summary ="));
    }

    #[test]
    fn all_cv_styles_compile_with_skrizhal_data() {
        use std::collections::HashMap;

        // One entry per shape (job/edu/award/presentation/tag) so every
        // #cv-section call in the generated template hits real data instead
        // of just the "No entries yet." empty state.
        let cv_data = r#"
pastor-role:
  category: Ministry Position
  title: Youth Pastor
  organization: Hope United Church
  location: Springfield
  date: 2023-01/2025-06
  description:
    - Led weekly youth group
mdiv:
  category: Education
  title: Master of Divinity
  organization: Atlantic School of Theology
  date: 2020/2023
deans-list:
  category: Award
  title: Dean's List
  organization: Springfield Seminary
  date: 2020
  description:
    - Top of cohort
conference-talk:
  category: Presentation
  title: Faith and Community
  organization: Annual Ministry Conference
  date: 2024
  role: Panelist
volunteer-role:
  category: Volunteer
  title: Food Bank Coordinator
  organization: Springfield Food Bank
  date: 2019/2022
french:
  category: Language Skill
  title: French (conversational)
greek:
  category: Language Skill
  title: Koine Greek
  language: Koine Greek
  proficiency: Reading
paper:
  category: Publication
  title: Sabbath Economics
  author: [Jane Doe, Sam Roe]
  venue: Journal of Practical Theology 12
  date: 2025-04
  doi: 10.5555/jpt.2025.0412
committee:
  category: Committee Appointment
  title: Affirming Ministries Working Group
  organization: Regional Council
  role: Member
  date: 2024-11/
mdiv-new:
  category: Education
  title: Master of Divinity
  degree: Master of Divinity
  field-of-study: Pastoral Ministry
  organization: Atlantic School of Theology
  location: Halifax, NS
  date: 2024-09/
  description: Candidate for ministry
hymns:
  category: Project
  title: Open Hymn Concordance
  url: example.ca/hymns
  date: 2023/
_profiles:
  ministry:
    label: Ministry profile
    sections:
      - heading: Ministry Experience
        categories: [Ministry Position]
      - heading: Languages
        categories: [Language Skill]
      - heading: Writing
        categories: [Publication]
        exclude: [paper]
"#;

        fn settings_with_style(style_idx: usize) -> TemplateSettings {
            TemplateSettings {
                title: String::new(),
                subtitle: String::new(),
                author: "Jane Doe".to_string(),
                affiliation: String::new(),
                course: String::new(),
                professor: String::new(),
                date: String::new(),
                style_idx,
                paper_idx: 1,
                custom_paper_w: String::new(),
                custom_paper_h: String::new(),
                margin_idx: 1,
                custom_margin: String::new(),
                font: "Linux Libertine".to_string(),
                font_size: "10.5pt".to_string(),
                spacing: "0.65em".to_string(),
                page_num_pos: 4,
                header_style: 0,
                include_toc: false,
                toc_depth: 2,
                include_abstract: false,
                abstract_text: String::new(),
                include_keywords: false,
                keywords: String::new(),
                heading_numbering: false,
                numbering_format: String::new(),
                languages: Vec::new(),
                packages: Vec::new(),
                dropcap_font: String::new(),
                dropcap_lines: 3,
                dropcap_color: String::new(),
                body_kind: BodyKind::Cv,
                poetry: Default::default(),
                bib_path: None,
                include_title_page: true,
                include_bibliography: true,
                include_rubrics: false,
                layout: Default::default(),
            }
        }

        for style_idx in 0..CV_STYLE_OPTIONS.len() {
            let settings = settings_with_style(style_idx);
            let src = generate_typst_template(&settings);

            static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::path::PathBuf::from(format!(
                "/tmp/zerkalo_test_cv_style_{}_{}.typ",
                std::process::id(),
                n
            ));
            std::fs::write(&path, &src).unwrap();

            let cv_helpers_src = include_str!("../../../templates/cv-helpers.typ");
            let mut overrides = HashMap::new();
            overrides.insert(
                std::path::PathBuf::from("/tmp/cv-helpers.typ"),
                cv_helpers_src.to_string(),
            );
            let mut inputs = HashMap::new();
            inputs.insert("skrizhal-cv-data".to_string(), cv_data.to_string());

            let result = crate::compiler::compile_to_pdf_bytes(&path, &overrides, &inputs, None);
            assert!(
                result.is_ok(),
                "CV style_idx={style_idx} should compile: {:?}",
                result.err()
            );
            assert!(result.unwrap().starts_with(b"%PDF-"));

            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn cv_styles_fit_in_the_shared_style_row() {
        // style_idx is shared with CITATION_STYLES (see CV_STYLE_OPTIONS),
        // so a CV style past its end couldn't be picked or saved.
        assert!(CV_STYLE_OPTIONS.len() <= CITATION_STYLES.len());
        for (_, key, _) in CV_STYLE_OPTIONS {
            assert_eq!(
                cv_style_display_name(key),
                CV_STYLE_OPTIONS[cv_style_index(key).unwrap()].0
            );
        }
        // Every design generate.rs knows is offered, and the other way round.
        for (_, key, _) in &CV_STYLE_OPTIONS[4..] {
            assert!(is_cv_design(key), "{key} should be a design");
        }
        for (_, key, _) in &CV_STYLE_OPTIONS[..4] {
            assert!(!is_cv_design(key), "{key} is one of the original styles");
        }
        let helpers = include_str!("../../../templates/cv-helpers.typ");
        for (_, key, _) in &CV_STYLE_OPTIONS[4..] {
            assert!(
                helpers.contains(&format!("\"{key}\"")),
                "cv-helpers.typ has no design called {key}"
            );
        }
    }

    /// Generates a CV in every style, switches it to every other style the way
    /// the format bar does, and compiles the result with Skrizhal data — and
    /// does the same for CVs made by 0.79.0, before the designs existed.
    #[test]
    fn every_cv_style_switches_to_every_other_and_compiles() {
        use std::collections::HashMap;

        let cv_data = "job:\n  category: Employment\n  title: Organiser\n  organization: Food Commons\n  location: Halifax, NS\n  date: 2016-06/2024-06\n  description: [Built a coalition]\n\
            deg:\n  category: Education\n  title: MDiv\n  degree: Master of Divinity\n  field-of-study: Ministry\n  organization: AST\n  date: 2024/\n\
            fr:\n  category: Language Skill\n  title: French\n  language: French\n  proficiency: Advanced (C1)\n\
            talk:\n  category: Presentation\n  title: Kitchen Table\n  event-name: Faith and Ecology\n  role: Paper\n  date: 2025-06\n";
        let cv_helpers_src = include_str!("../../../templates/cv-helpers.typ");
        let mut overrides = HashMap::new();
        overrides.insert(
            std::path::PathBuf::from("/tmp/cv-helpers.typ"),
            cv_helpers_src.to_string(),
        );
        let mut inputs = HashMap::new();
        inputs.insert("skrizhal-cv-data".to_string(), cv_data.to_string());

        let mut sources: Vec<(String, String)> = Vec::new();
        for (idx, (_, key, _)) in CV_STYLE_OPTIONS.iter().enumerate() {
            let mut s = matrix_base();
            s.body_kind = BodyKind::Cv;
            s.style_idx = idx;
            sources.push((format!("new {key}"), generate_typst_template(&s)));
        }
        sources.push((
            "0.79.0 modern".into(),
            include_str!("testdata/cv-0.79.0-modern.typ").to_string(),
        ));
        sources.push((
            "0.79.0 sidebar".into(),
            include_str!("testdata/cv-0.79.0-sidebar.typ").to_string(),
        ));

        let mut failures = Vec::new();
        for (label, src) in &sources {
            for (_, to, _) in CV_STYLE_OPTIONS {
                let Some(switched) = switch_cv_style_text(src, to) else {
                    failures.push(format!("{label} -> {to}: refused to switch"));
                    continue;
                };
                assert_eq!(parse_cv_style(&switched).as_deref(), Some(*to));
                assert!(switched.contains(&format!("#let CV_STYLE = \"{to}\"")));
                static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let path = std::path::PathBuf::from(format!(
                    "/tmp/zerkalo_test_cv_switch_all_{}_{}.typ",
                    std::process::id(),
                    n
                ));
                std::fs::write(&path, &switched).unwrap();
                if let Err(e) =
                    crate::compiler::compile_to_pdf_bytes(&path, &overrides, &inputs, None)
                {
                    failures.push(format!("{label} -> {to}: {e:?}"));
                }
                let _ = std::fs::remove_file(&path);
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn an_older_cv_keeps_its_own_look_until_it_switches_to_a_design() {
        let old = include_str!("testdata/cv-0.79.0-modern.typ");
        // Switching among the original styles leaves the preamble alone.
        let academic = switch_cv_style_text(old, "academic").unwrap();
        assert!(!academic.contains(CV_DESIGN_PAGE_RULE));
        // A design adds its hooks once, and keeps the name and body.
        let ledger = switch_cv_style_text(old, "ledger").unwrap();
        assert_eq!(ledger.matches(CV_DESIGN_PAGE_RULE).count(), 1);
        assert!(ledger.contains("#let cv-name     = \"Jane Doe\""));
        assert!(ledger.contains(CV_TAGLINE_DEFAULT));
        assert!(ledger.contains("#section(\"Experience\")["));
        // Switching again doesn't add them twice.
        let timeline = switch_cv_style_text(&ledger, "timeline").unwrap();
        assert_eq!(timeline.matches(CV_DESIGN_PAGE_RULE).count(), 1);
        assert_eq!(timeline.matches("#let cv-tagline").count(), 1);
        // A preamble edited past recognition is left alone, not guessed at.
        let edited = old.replace("#let section(title, body) = {", "#let section(t, b) = {");
        assert!(switch_cv_style_text(&edited, "ledger").is_none());
        assert!(switch_cv_style_text(&edited, "classic").is_some());
    }

    #[test]
    fn cv_body_families_rebuild_the_body_only_across_families() {
        let mut s = matrix_base();
        s.body_kind = BodyKind::Cv;
        s.style_idx = cv_style_index("ledger").unwrap();
        let ledger = generate_typst_template(&s);
        let edited = ledger.replace(
            "#let show-presentations = true",
            "#let show-presentations = false",
        );
        // Ledger -> Margin: same flat body, so the edit survives.
        let margin = switch_cv_style_text(&edited, "margin").unwrap();
        assert!(margin.contains("#let show-presentations = false"));
        // Ledger -> Folio: a body of its own, with the sidebar columns.
        let folio = switch_cv_style_text(&edited, "folio").unwrap();
        assert!(folio.contains("#cv-design-columns(CV_STYLE,"));
        // Folio -> Chancel: a statement of call and a profile.
        let chancel = switch_cv_style_text(&folio, "chancel").unwrap();
        assert!(chancel.contains("#let CV_PROFILE = \"ministry\""));
        assert!(!chancel.contains("#cv-design-columns("));
        // Chancel -> Two-Column: back to the original sidebar grid.
        let sidebar = switch_cv_style_text(&chancel, "sidebar").unwrap();
        assert!(sidebar.contains("columns: (1fr, 2fr)"));
    }

    #[test]
    fn switching_cv_style_across_sidebar_boundary_swaps_body_shape() {
        // Mirrors EditorPane::apply_cv_style's splice: keep the preamble, swap
        // only the body when crossing the sidebar (Two-Column) <-> flat boundary.
        fn splice_style(existing: &str, new_style: &str) -> String {
            let old_is_sidebar = parse_cv_style(existing).as_deref() == Some("sidebar");
            let new_is_sidebar = new_style == "sidebar";
            let retagged: String = existing
                .lines()
                .map(|line| {
                    let t = line.trim_start();
                    if t.starts_with("#let CV_STYLE =") {
                        format!("#let CV_STYLE = \"{new_style}\"")
                    } else if t.starts_with("// @zerkalo-cv-style:") {
                        format!("// @zerkalo-cv-style: {new_style}")
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            if old_is_sidebar == new_is_sidebar {
                return retagged;
            }
            let pos = retagged
                .find("// ── Document body")
                .expect("body marker present");
            format!("{}{}", &retagged[..pos], generate_cv_body(new_style))
        }

        let sidebar_settings = TemplateSettings {
            title: String::new(),
            subtitle: String::new(),
            author: "Jane Doe".to_string(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 3,
            paper_idx: 1,
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            margin_idx: 1,
            custom_margin: String::new(),
            font: "Linux Libertine".to_string(),
            font_size: "10.5pt".to_string(),
            spacing: "0.65em".to_string(),
            page_num_pos: 4,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            heading_numbering: false,
            numbering_format: String::new(),
            languages: Vec::new(),
            packages: Vec::new(),
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Cv,
            poetry: Default::default(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let sidebar_src = generate_typst_template(&sidebar_settings);
        assert!(sidebar_src.contains("columns: (1fr, 2fr)"));

        // Two-Column -> Modern must drop the grid and fall back to the flat body.
        let modern_src = splice_style(&sidebar_src, "modern");
        assert!(modern_src.contains("#let CV_STYLE = \"modern\""));
        assert!(
            !modern_src.contains("columns: (1fr, 2fr)"),
            "switching away from Two-Column must remove its grid layout"
        );
        assert!(modern_src.contains("#section(\"Experience\")["));
        assert!(modern_src.contains("#section(\"Skills\")["));

        // And back again: Modern -> Two-Column must restore the grid.
        let sidebar_again_src = splice_style(&modern_src, "sidebar");
        assert!(sidebar_again_src.contains("#let CV_STYLE = \"sidebar\""));
        assert!(sidebar_again_src.contains("columns: (1fr, 2fr)"));
        assert!(sidebar_again_src.contains("#section(\"Profile\")["));

        // Cosmetic-only switches among the flat styles must NOT touch the body.
        let academic_src = splice_style(&modern_src, "academic");
        assert!(academic_src.contains("#let CV_STYLE = \"academic\""));
        assert!(academic_src.contains("#section(\"Experience\")["));

        use std::collections::HashMap;
        let cv_helpers_src = include_str!("../../../templates/cv-helpers.typ");
        let mut overrides = HashMap::new();
        overrides.insert(
            std::path::PathBuf::from("/tmp/cv-helpers.typ"),
            cv_helpers_src.to_string(),
        );
        let inputs = HashMap::new();

        for (label, src) in [
            ("modern", &modern_src),
            ("sidebar_again", &sidebar_again_src),
        ] {
            static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::path::PathBuf::from(format!(
                "/tmp/zerkalo_test_cv_style_switch_{label}_{}_{}.typ",
                std::process::id(),
                n
            ));
            std::fs::write(&path, src).unwrap();
            let result = crate::compiler::compile_to_pdf_bytes(&path, &overrides, &inputs, None);
            assert!(
                result.is_ok(),
                "spliced {label} CV should compile: {:?}",
                result.err()
            );
            assert!(result.unwrap().starts_with(b"%PDF-"));
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn apply_body_splice_regenerates_cv_body_across_sidebar_boundary() {
        // Reproduces "Update template Settings": pick a different CV preset
        // (e.g. CV — Modern after CV — Two-Column) and click Apply. That path
        // calls apply_body_splice(existing, fresh) directly — unlike
        // EditorPane::apply_cv_style's in-document quick-switcher, which has
        // its own separate fix — so this pins apply_body_splice's own
        // sidebar-crossing regeneration rather than re-testing the
        // quick-switcher's.
        fn cv_settings(style_idx: usize) -> TemplateSettings {
            TemplateSettings {
                title: String::new(),
                subtitle: String::new(),
                author: "Jane Doe".to_string(),
                affiliation: String::new(),
                course: String::new(),
                professor: String::new(),
                date: String::new(),
                style_idx,
                paper_idx: 1,
                custom_paper_w: String::new(),
                custom_paper_h: String::new(),
                margin_idx: 1,
                custom_margin: String::new(),
                font: "Linux Libertine".to_string(),
                font_size: "10.5pt".to_string(),
                spacing: "0.65em".to_string(),
                page_num_pos: 4,
                header_style: 0,
                include_toc: false,
                toc_depth: 2,
                include_abstract: false,
                abstract_text: String::new(),
                include_keywords: false,
                keywords: String::new(),
                heading_numbering: false,
                numbering_format: String::new(),
                languages: Vec::new(),
                packages: Vec::new(),
                dropcap_font: String::new(),
                dropcap_lines: 3,
                dropcap_color: String::new(),
                body_kind: BodyKind::Cv,
                poetry: Default::default(),
                bib_path: None,
                include_title_page: true,
                include_bibliography: true,
                include_rubrics: false,
                layout: Default::default(),
            }
        }

        let sidebar_doc = generate_typst_template(&cv_settings(3)); // Two-Column
        assert!(sidebar_doc.contains("columns: (1fr, 2fr)"));

        // Re-picking "CV — Modern" (style_idx 0) in the dialog and clicking
        // Apply generates a fresh Modern document, then splices it onto the
        // existing (still Two-Column-shaped) one.
        let fresh_modern = generate_typst_template(&cv_settings(0));
        let spliced = apply_body_splice(&sidebar_doc, &fresh_modern);
        assert!(spliced.contains("#let CV_STYLE = \"modern\""));
        assert!(
            !spliced.contains("columns: (1fr, 2fr)"),
            "re-picking a non-Two-Column CV preset must drop the old sidebar grid, not preserve it"
        );
        assert!(spliced.contains("#section(\"Experience\")["));

        // And the reverse: Modern -> Two-Column must restore the grid.
        let fresh_sidebar = generate_typst_template(&cv_settings(3));
        let spliced_back = apply_body_splice(&spliced, &fresh_sidebar);
        assert!(spliced_back.contains("#let CV_STYLE = \"sidebar\""));
        assert!(spliced_back.contains("columns: (1fr, 2fr)"));

        use std::collections::HashMap;
        let cv_helpers_src = include_str!("../../../templates/cv-helpers.typ");
        let mut overrides = HashMap::new();
        overrides.insert(
            std::path::PathBuf::from("/tmp/cv-helpers.typ"),
            cv_helpers_src.to_string(),
        );
        let inputs = HashMap::new();

        for (label, src) in [("modern", &spliced), ("sidebar_again", &spliced_back)] {
            static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::path::PathBuf::from(format!(
                "/tmp/zerkalo_test_apply_splice_cv_style_{label}_{}_{}.typ",
                std::process::id(),
                n
            ));
            std::fs::write(&path, src).unwrap();
            let result = crate::compiler::compile_to_pdf_bytes(&path, &overrides, &inputs, None);
            assert!(
                result.is_ok(),
                "spliced {label} CV should compile: {:?}",
                result.err()
            );
            assert!(result.unwrap().starts_with(b"%PDF-"));
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn regenerating_legacy_cv_document_keeps_it_compiling() {
        use std::collections::HashMap;

        // Simulates a CV created before the #cv-section rewrite: its body
        // hand-calls #job/#edu/#award directly, and its (now-stale) preamble
        // still defines them. Changing font/paper/margin on a document like
        // this regenerates the preamble from scratch via generate_typst_template
        // — which, post-rewrite, no longer defines those functions — then
        // splices it onto the OLD body via apply_body_splice. Without the
        // legacy-helper reinjection this produces "unknown function: job".
        let settings = TemplateSettings {
            title: String::new(),
            subtitle: String::new(),
            author: "Jane Doe".to_string(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 0,
            paper_idx: 1,
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            margin_idx: 1,
            custom_margin: String::new(),
            font: "Linux Libertine".to_string(),
            font_size: "10.5pt".to_string(),
            spacing: "0.65em".to_string(),
            page_num_pos: 4,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            heading_numbering: false,
            numbering_format: String::new(),
            languages: Vec::new(),
            packages: Vec::new(),
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Cv,
            poetry: Default::default(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };

        // generate_typst_template only ever produces the current (post-rewrite)
        // shape now, so build the "old document" fixture the same way
        // apply_body_splice would recognize a genuinely legacy one: current
        // preamble + the legacy helper block manually re-added, matching what
        // a document saved before the rewrite actually looks like on disk.
        let current_preamble = generate_typst_template(&settings);
        assert!(
            !current_preamble.contains("#let job("),
            "fresh templates should no longer define #job"
        );
        let idx = current_preamble.find("// ── Document body").unwrap();
        let legacy_preamble = inject_legacy_cv_helpers(&current_preamble[..idx]);
        assert!(
            legacy_preamble.contains("#let job("),
            "test fixture must look legacy"
        );
        let legacy_body = "// ── Document body ─────────────────────────────────────────────────────\n\n\
            #job(\"Youth Pastor\", \"Hope United Church\", \"2023 – present\", [Led weekly youth group])\n";
        let legacy_doc = format!("{legacy_preamble}{legacy_body}");

        // Regenerate (as a font change would) and splice onto the legacy body.
        let fresh = generate_typst_template(&settings);
        let spliced = apply_body_splice(&legacy_doc, &fresh);
        assert!(
            spliced.contains("#let job("),
            "splice must reinject legacy helpers so the old body still resolves"
        );

        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::path::PathBuf::from(format!(
            "/tmp/zerkalo_test_legacy_cv_{}_{}.typ",
            std::process::id(),
            n
        ));
        std::fs::write(&path, &spliced).unwrap();

        let cv_helpers_src = include_str!("../../../templates/cv-helpers.typ");
        let mut overrides = HashMap::new();
        overrides.insert(
            std::path::PathBuf::from("/tmp/cv-helpers.typ"),
            cv_helpers_src.to_string(),
        );

        let result =
            crate::compiler::compile_to_pdf_bytes(&path, &overrides, &HashMap::new(), None);
        assert!(
            result.is_ok(),
            "regenerated legacy CV document should still compile: {:?}",
            result.err()
        );
        assert!(result.unwrap().starts_with(b"%PDF-"));

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn updating_template_settings_on_a_cv_must_regenerate_with_cv_body_kind() {
        use std::collections::HashMap;

        // Reproduces the "Update template Settings" bug: preselect_from_sidecar
        // (and the no-sidecar parse_doc_kind fallback) used to only flip
        // cv_switch — driving the Metadata group's Email/Location/Phone/Links
        // labels — without ever restoring body_kind_state, which stays at its
        // BodyKind::Academic default because that state is otherwise only set
        // by clicking a gallery preset (a step "Update template Settings"
        // skips entirely). Apply then regenerated an Academic preamble for a
        // document whose preserved body still called #section(...) — defined
        // only by the Cv preamble — producing "unknown variable: section".
        // body_kind_from_key is what preselect_body_kind now feeds from both
        // the sidecar and no-sidecar paths; this pins its correctness against
        // a real compile, not just the string-level assertions above.
        fn base_settings(body_kind: BodyKind) -> TemplateSettings {
            TemplateSettings {
                title: String::new(),
                subtitle: String::new(),
                author: "Jane Doe".to_string(),
                affiliation: String::new(),
                course: String::new(),
                professor: String::new(),
                date: String::new(),
                style_idx: 0,
                paper_idx: 1,
                custom_paper_w: String::new(),
                custom_paper_h: String::new(),
                margin_idx: 1,
                custom_margin: String::new(),
                font: "Linux Libertine".to_string(),
                font_size: "10.5pt".to_string(),
                spacing: "0.65em".to_string(),
                page_num_pos: 4,
                header_style: 0,
                include_toc: false,
                toc_depth: 2,
                include_abstract: false,
                abstract_text: String::new(),
                include_keywords: false,
                keywords: String::new(),
                heading_numbering: false,
                numbering_format: String::new(),
                languages: Vec::new(),
                packages: Vec::new(),
                dropcap_font: String::new(),
                dropcap_lines: 3,
                dropcap_color: String::new(),
                body_kind,
                poetry: Default::default(),
                bib_path: None,
                include_title_page: true,
                include_bibliography: true,
                include_rubrics: false,
                layout: Default::default(),
            }
        }

        // The existing document: a real CV, body preserved as-is (the part
        // "Apply to current" never regenerates).
        let existing_doc = generate_typst_template(&base_settings(BodyKind::Cv));
        assert!(
            existing_doc.contains("#section("),
            "test fixture must be a real CV body"
        );

        let compile = |doc: &str| -> bool {
            static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::path::PathBuf::from(format!(
                "/tmp/zerkalo_test_update_cv_{}_{}.typ",
                std::process::id(),
                n
            ));
            std::fs::write(&path, doc).unwrap();
            let cv_helpers_src = include_str!("../../../templates/cv-helpers.typ");
            let mut overrides = HashMap::new();
            overrides.insert(
                std::path::PathBuf::from("/tmp/cv-helpers.typ"),
                cv_helpers_src.to_string(),
            );
            let ok =
                crate::compiler::compile_to_pdf_bytes(&path, &overrides, &HashMap::new(), None)
                    .is_ok();
            let _ = std::fs::remove_file(&path);
            ok
        };

        // The bug: editing metadata (email/location/website) via "Update
        // Template Settings" on this CV, with body_kind left stale at its
        // Academic default (as it was before preselect_body_kind existed —
        // or, per body_looks_like_cv's doc comment, a sidecar that drifted
        // to a non-CV kind on an older Zerkalo version and kept perpetuating
        // itself). apply_body_splice now guards against this itself, so the
        // mismatched splice no longer corrupts the document — it falls back
        // to the existing, still-valid CV untouched.
        let buggy_fresh = generate_typst_template(&base_settings(body_kind_from_key("")));
        assert!(
            !buggy_fresh.contains("#let section("),
            "Academic preamble should not define #section"
        );
        let buggy_result = apply_body_splice(&existing_doc, &buggy_fresh);
        assert_eq!(
            buggy_result, existing_doc,
            "splicing an Academic preamble onto a CV body must be refused, keeping the existing document"
        );
        assert!(
            compile(&buggy_result),
            "the guarded fallback must still be the original, compiling CV"
        );

        // The fix: preselect_body_kind(body_kind_from_key(&sidecar.body_kind))
        // correctly restores Cv, so Apply regenerates a preamble that still
        // defines #section for the preserved body to call.
        let fixed_fresh = generate_typst_template(&base_settings(body_kind_from_key("cv")));
        let fixed_result = apply_body_splice(&existing_doc, &fixed_fresh);
        assert!(
            compile(&fixed_result),
            "regenerating a CV's preamble with the correctly-restored Cv body_kind must compile"
        );
    }

    #[test]
    fn custom_paper_and_margin_generate_expected_typst() {
        let settings = TemplateSettings {
            title: "Custom Test".to_string(),
            subtitle: String::new(),
            author: "Author".to_string(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 1,
            paper_idx: 5,
            custom_paper_w: "150".to_string(),
            custom_paper_h: "200".to_string(),
            margin_idx: 5,
            custom_margin: "1.4".to_string(),
            font: "Times New Roman".to_string(),
            font_size: "13pt".to_string(),
            spacing: "0.9em".to_string(),
            page_num_pos: 0,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            heading_numbering: false,
            numbering_format: String::new(),
            languages: Vec::new(),
            packages: Vec::new(),
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let src = generate_typst_template(&settings);
        assert!(src.contains("width: 150mm"));
        assert!(src.contains("height: 200mm"));
        assert!(src.contains("margin: (top: 1.4in, bottom: 1.4in, left: 1.4in, right: 1.4in)"));
        assert!(src.contains("size: 13pt"));
    }

    #[test]
    fn parse_font_inline() {
        let doc = "#set text(font: \"Times New Roman\", size: 12pt)\n";
        assert_eq!(parse_font(doc), Some("Times New Roman".to_string()));
    }

    #[test]
    fn parse_font_multiline() {
        let doc = "#set text(\n  font: \"Junicode\",\n  size: 12pt,\n)\n";
        assert_eq!(parse_font(doc), Some("Junicode".to_string()));
    }

    #[test]
    fn parse_font_last_wins() {
        let doc = "#set text(font: \"Arial\", size: 12pt)\n\
                   #set text(\n  font: \"Times New Roman\",\n)\n";
        assert_eq!(parse_font(doc), Some("Times New Roman".to_string()));
    }

    #[test]
    fn parse_font_ignores_comments() {
        let doc = "// font: \"Arial\"\n#set text(font: \"Garamond\", size: 12pt)\n";
        assert_eq!(parse_font(doc), Some("Garamond".to_string()));
    }

    #[test]
    fn parse_paper_basic() {
        let doc = "#set page(paper: \"a4\", margin: (top: 1in))\n";
        assert_eq!(parse_paper(doc), Some("a4".to_string()));
    }

    #[test]
    fn cv_style_options_stay_index_aligned_with_generate_cv_template_dispatch() {
        // generate_cv_template's cv_style match on style_idx is 0=modern,
        // 1=academic, 2=classic, 3=sidebar (see its `match s.style_idx`).
        // CV_STYLE_OPTIONS and cv_style_index must agree, since style_idx is
        // literally the ComboRow's raw selected index either way.
        assert_eq!(CV_STYLE_OPTIONS[0].1, "modern");
        assert_eq!(CV_STYLE_OPTIONS[1].1, "academic");
        assert_eq!(CV_STYLE_OPTIONS[2].1, "classic");
        assert_eq!(CV_STYLE_OPTIONS[3].1, "sidebar");
        assert_eq!(cv_style_index("modern"), Some(0));
        assert_eq!(cv_style_index("academic"), Some(1));
        assert_eq!(cv_style_index("classic"), Some(2));
        assert_eq!(cv_style_index("sidebar"), Some(3));
        assert_eq!(cv_style_index("not-a-style"), None);
    }

    #[test]
    fn the_format_bar_sets_and_reads_back_line_spacing() {
        let doc = generated_document();
        assert_eq!(spacing_label(&doc), "Single");
        let double = set_template_spacing(&doc, "1.65em").unwrap();
        assert_eq!(spacing_label(&double), "Double");
        assert_eq!(parse_spacing(&double).as_deref(), Some("1.65em"));
        let changed: Vec<_> = doc
            .lines()
            .zip(double.lines())
            .filter(|(a, b)| a != b)
            .collect();
        assert_eq!(changed.len(), 1, "{changed:?}");
        assert!(changed[0].1.contains("leading: 1.65em, spacing: 1.65em"));
        assert_eq!(doc.lines().count(), double.lines().count());

        // A passage with its own spacing is not the document's spacing.
        let passage = format!("{double}#[#set par(leading: 1.07em, spacing: 1.07em)\nAside.\n]\n");
        assert_eq!(spacing_label(&passage), "Double");

        // No `#set par` in the block: one is added at its end.
        let bare = format!("{TEMPLATE_BEGIN}\n#set text(size: 12pt)\n{TEMPLATE_END}\nBody\n");
        let set = set_template_spacing(&bare, "1.07em").unwrap();
        assert_eq!(spacing_label(&set), "1.5 Lines");
        assert!(set.contains("#set par(leading: 1.07em, spacing: 1.07em)\n// ZERKALO-TEMPLATE-END"));
        assert_eq!(spacing_label("Just prose\n"), "spacing");
        assert_eq!(set_template_spacing("Just prose\n", "1.65em"), None);
    }

    #[test]
    fn a_lone_size_argument_reads_without_its_bracket() {
        assert_eq!(
            parse_font_size("#set text(size: 11pt)\n").as_deref(),
            Some("11pt")
        );
    }

    #[test]
    fn parse_spacing_leading_inline() {
        let doc = "#set par(leading: 0.9em, spacing: 1.2em, justify: true)\n";
        assert_eq!(parse_spacing(doc), Some("0.9em".to_string()));
    }

    #[test]
    fn parse_spacing_leading_multiline() {
        let doc = "#set par(\n  leading: 1.2em,\n  justify: false,\n)\n";
        assert_eq!(parse_spacing(doc), Some("1.2em".to_string()));
    }

    #[test]
    fn parse_spacing_last_wins() {
        let doc = "#set par(leading: 0.65em)\n#set par(\n  leading: 1.2em,\n)\n";
        assert_eq!(parse_spacing(doc), Some("1.2em".to_string()));
    }

    #[test]
    fn parse_spacing_ignores_comments() {
        let doc = "// leading: 1.5em\n#set par(leading: 0.9em)\n";
        assert_eq!(parse_spacing(doc), Some("0.9em".to_string()));
    }

    #[test]
    fn strip_style_block_removes_section() {
        let doc =
            "before\n// ZERKALO-STYLE-BEGIN\n#set text(font: \"X\")\n// ZERKALO-STYLE-END\nafter\n";
        let result = strip_style_block(doc);
        assert_eq!(result, "before\nafter\n");
    }

    #[test]
    fn strip_style_block_noop_when_absent() {
        let doc = "no style block here\n";
        assert_eq!(strip_style_block(doc), doc);
    }

    #[test]
    fn replace_heading_styles_updates_style_key() {
        let settings = TemplateSettings {
            title: "Test".into(),
            subtitle: String::new(),
            author: String::new(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 1, // Chicago
            paper_idx: 0,
            margin_idx: 0,
            font: "Times New Roman".into(),
            spacing: "0.9em".into(),
            page_num_pos: 0,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            languages: vec![],
            packages: vec![],
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            font_size: "12pt".into(),
            heading_numbering: false,
            numbering_format: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let doc = generate_typst_template(&settings);
        assert!(doc.contains("@zerkalo-style: chicago-notes"));
        assert!(doc.contains("Chicago (Notes-Bibliography) heading styles"));

        let updated = replace_heading_styles_in_template(&doc, "apa");
        assert!(updated.contains("@zerkalo-style: apa"), "style key updated");
        assert!(
            updated.contains("APA heading styles"),
            "new heading comment present"
        );
        assert!(
            !updated.contains("Chicago (Notes-Bibliography) heading styles"),
            "old heading removed"
        );
        assert!(
            !updated.contains("@zerkalo-style: chicago-notes"),
            "old style key removed"
        );
    }

    #[test]
    fn replace_heading_styles_ieee_adds_columns() {
        let settings = TemplateSettings {
            title: String::new(),
            subtitle: String::new(),
            author: String::new(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 0,
            paper_idx: 0,
            margin_idx: 0,
            font: "Times New Roman".into(),
            spacing: "0.9em".into(),
            page_num_pos: 0,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            languages: vec![],
            packages: vec![],
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            font_size: "12pt".into(),
            heading_numbering: false,
            numbering_format: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let doc = generate_typst_template(&settings);
        let to_ieee = replace_heading_styles_in_template(&doc, "ieee");
        assert!(
            to_ieee.contains("#set page(columns: 2)"),
            "columns added for ieee"
        );
        assert!(
            to_ieee.contains("#set heading(numbering: \"I.A.1.\")"),
            "ieee numbering present"
        );

        // Switch back to non-ieee removes the columns line
        let to_apa = replace_heading_styles_in_template(&to_ieee, "apa");
        assert!(
            !to_apa.contains("#set page(columns: 2)"),
            "columns removed when leaving ieee"
        );
    }

    #[test]
    fn strip_conflicting_heading_rules_outside_template() {
        let doc = "\
// ZERKALO-STYLE-BEGIN\n\
#show heading.where(level: 1): it => block[][#it.body]\n\
// ZERKALO-STYLE-END\n\
\n\
// ZERKALO-TEMPLATE-BEGIN\n\
#show heading.where(level: 1): it => block[][#align(center)[#it.body]]\n\
// ZERKALO-TEMPLATE-END\n\
\n\
#set heading(numbering: \"1.1.\")\n\
#show heading: it => [#it.body]\n\
\n\
= Section\n\
Body.\n";
        let result = strip_conflicting_heading_rules(doc);
        // Heading rules inside template block are kept
        assert!(
            result.contains("#align(center)[#it.body]"),
            "template heading kept"
        );
        // Heading rules outside template block are removed
        assert!(
            !result.contains("#set heading(numbering:"),
            "numbering stripped"
        );
        assert!(
            !result.contains("#show heading: it => [#it.body]"),
            "outside show rule stripped"
        );
        // Body content is kept
        assert!(result.contains("= Section"), "content kept");
    }

    #[test]
    fn replace_heading_strips_style_block_and_conflicts() {
        // Simulate the real-world document structure from the imported file
        let doc = "\
// ZERKALO-STYLE-BEGIN\n\
#show heading.where(level: 1): it => block[][old style]\n\
// ZERKALO-STYLE-END\n\
\n\
// ZERKALO-TEMPLATE-BEGIN\n\
// Created with Zerkalo · MLA style\n\
// @zerkalo-style: mla\n\
// @zerkalo-version: 0.7.1\n\
\n\
#set text(font: \"GOST type B\", size: 12pt, lang: \"en\")\n\
#set par(leading: 1.2em, spacing: 1.2em, first-line-indent: 1em, justify: true)\n\
\n\
// MLA heading styles (no decorative formatting)\n\
#show heading: it => block(width: 100%, above: 0.6em, below: 0.3em)[\n\
  #set par(first-line-indent: 0pt)\n\
  #text(it.body)\n\
]\n\
// ZERKALO-TEMPLATE-END\n\
\n\
#set heading(numbering: \"1.1.\")\n\
#show heading: it => [\n\
  custom show rule\n\
]\n\
\n\
= Introduction\n\
Body text.\n";

        let result = replace_heading_styles_in_template(doc, "apa");

        assert!(
            !result.contains("// ZERKALO-STYLE-BEGIN"),
            "style block removed"
        );
        assert!(!result.contains("old style"), "old style content gone");
        assert!(
            !result.contains("numbering: \"1.1.\""),
            "numbering stripped"
        );
        assert!(
            !result.contains("custom show rule"),
            "conflicting show rule stripped"
        );
        assert!(result.contains("@zerkalo-style: apa"), "new style key set");
        assert!(
            result.contains("APA heading styles"),
            "new heading comment present"
        );
        assert!(result.contains("= Introduction"), "body content preserved");
    }

    #[test]
    fn parse_body_elements() {
        let doc = "before\n#pagebreak()\n\n#align(center)[*Abstract*]\n#block(inset: (x: 1in))[\n  My abstract text\n]\n\n_Keywords:_ one, two\n\n#outline(depth: 3)\n\n// ── Document body\n= Intro\n";
        assert!(parse_has_toc(doc));
        assert_eq!(parse_toc_depth(doc), 3);
        assert!(parse_has_abstract(doc));
        assert_eq!(parse_abstract_text(doc), "My abstract text");
        assert!(parse_has_keywords(doc));
        assert_eq!(parse_keywords_text(doc), "one, two");
    }

    #[test]
    fn parse_meta_reads_tags() {
        let doc =
            "// @meta:title: My Essay\n// @meta:author: Jane Smith\n// @meta:date: June 2026\n";
        assert_eq!(parse_meta(doc, "title"), "My Essay");
        assert_eq!(parse_meta(doc, "author"), "Jane Smith");
        assert_eq!(parse_meta(doc, "date"), "June 2026");
        assert_eq!(parse_meta(doc, "subtitle"), ""); // absent = empty
    }

    #[test]
    fn replace_title_page_swaps_block() {
        let settings = TemplateSettings {
            title: "Old Title".to_string(),
            subtitle: String::new(),
            author: "Author".to_string(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: "2025".to_string(),
            style_idx: 1,
            paper_idx: 0,
            margin_idx: 0,
            font: "Times New Roman".to_string(),
            spacing: "1.2em".to_string(),
            page_num_pos: 0,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            languages: vec![],
            packages: vec![],
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            font_size: "12pt".into(),
            heading_numbering: false,
            numbering_format: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let old_doc = generate_typst_template(&settings);
        let new_settings = TemplateSettings {
            title: "New Title".to_string(),
            author: "New Author".to_string(),
            date: "2026".to_string(),
            ..settings
        };
        let new_doc = generate_typst_template(&new_settings);
        let result = replace_title_page(&old_doc, &new_doc);
        assert!(
            result.contains("doc-title = \"New Title\""),
            "new title variable"
        );
        assert!(
            result.contains("doc-author = \"New Author\""),
            "new author variable"
        );
        assert!(
            !result.contains("doc-title = \"Old Title\""),
            "old title removed"
        );
    }

    // ── Sidecar tests ─────────────────────────────────────────────────────────

    #[test]
    fn sidecar_path_stems_correctly() {
        let p = std::path::Path::new("/home/user/docs/thesis.typ");
        assert_eq!(
            sidecar_path(p),
            std::path::PathBuf::from("/home/user/docs/thesis.zerkalo.toml")
        );
    }

    #[test]
    fn build_and_round_trip_sidecar() {
        let settings = TemplateSettings {
            title: "My Thesis".to_string(),
            subtitle: "A Study".to_string(),
            author: "Cal".to_string(),
            affiliation: "University".to_string(),
            course: "Grad Seminar".to_string(),
            professor: String::new(),
            date: "2026".to_string(),
            style_idx: 4,  // APA 7th
            paper_idx: 1,  // A4
            margin_idx: 0, // Normal
            font: "EB Garamond".to_string(),
            spacing: "1.2em".to_string(),
            page_num_pos: 3,
            header_style: 0,
            include_toc: true,
            toc_depth: 3,
            include_abstract: true,
            abstract_text: "This is the abstract.".to_string(),
            include_keywords: true,
            keywords: "one, two, three".to_string(),
            languages: vec!["lang_ru".to_string(), "lang_he".to_string()],
            packages: vec!["pkg_codly".to_string()],
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            font_size: "12pt".into(),
            heading_numbering: false,
            numbering_format: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            bib_path: Some(std::path::PathBuf::from("/home/user/refs.bib")),
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };

        let sc = build_sidecar(&settings);
        assert_eq!(sc.style, "apa");
        assert_eq!(sc.paper, "a4");
        assert_eq!(sc.font, "EB Garamond");
        assert_eq!(sc.spacing, "1.2em");
        assert_eq!(sc.page_numbers, 3);
        assert!(sc.toc);
        assert_eq!(sc.toc_depth, 3);
        assert!(sc.abstract_enabled);
        assert_eq!(sc.abstract_text, "This is the abstract.");
        assert!(sc.keywords_enabled);
        assert_eq!(sc.keywords_text, "one, two, three");
        assert_eq!(sc.languages, vec!["lang_ru", "lang_he"]);
        assert_eq!(sc.packages, vec!["pkg_codly"]);
        assert_eq!(sc.body_kind, "academic");
        assert_eq!(sc.bib_path, Some("/home/user/refs.bib".to_string()));

        // Round-trip back to TemplateSettings
        let rt = sidecar_to_settings(&sc);
        assert_eq!(rt.title, "My Thesis");
        assert_eq!(rt.style_idx, 4); // APA 7th
        assert_eq!(rt.paper_idx, 1); // A4
        assert_eq!(rt.font, "EB Garamond");
        assert_eq!(rt.spacing, "1.2em");
        assert_eq!(rt.page_num_pos, 3);
        assert!(rt.include_toc);
        assert_eq!(rt.toc_depth, 3);
        assert!(rt.include_abstract);
        assert_eq!(rt.abstract_text, "This is the abstract.");
        assert!(rt.include_keywords);
        assert_eq!(rt.keywords, "one, two, three");
        assert_eq!(rt.languages, vec!["lang_ru", "lang_he"]);
        assert_eq!(rt.packages, vec!["pkg_codly"]);
        assert_eq!(
            rt.bib_path,
            Some(std::path::PathBuf::from("/home/user/refs.bib"))
        );
    }

    #[test]
    fn cv_sidecar_round_trips_style_via_dedicated_field_not_citation_styles_alias() {
        fn cv_settings(style_idx: usize) -> TemplateSettings {
            TemplateSettings {
                title: String::new(),
                subtitle: String::new(),
                author: "Jane Doe".to_string(),
                affiliation: String::new(),
                course: String::new(),
                professor: String::new(),
                date: String::new(),
                style_idx,
                paper_idx: 1,
                custom_paper_w: String::new(),
                custom_paper_h: String::new(),
                margin_idx: 1,
                custom_margin: String::new(),
                font: "Linux Libertine".to_string(),
                font_size: "10.5pt".to_string(),
                spacing: "0.65em".to_string(),
                page_num_pos: 4,
                header_style: 0,
                include_toc: false,
                toc_depth: 2,
                include_abstract: false,
                abstract_text: String::new(),
                include_keywords: false,
                keywords: String::new(),
                heading_numbering: false,
                numbering_format: String::new(),
                languages: Vec::new(),
                packages: Vec::new(),
                dropcap_font: String::new(),
                dropcap_lines: 3,
                dropcap_color: String::new(),
                body_kind: BodyKind::Cv,
                poetry: Default::default(),
                bib_path: None,
                include_title_page: true,
                include_bibliography: true,
                include_rubrics: false,
                layout: Default::default(),
            }
        }

        // Two-Column is style_idx 3, which build_sidecar's old behavior aliased
        // through CITATION_STYLES[3] ("mla").
        let sc = build_sidecar(&cv_settings(3));
        assert_eq!(sc.cv_style, "sidebar");

        // Simulate CITATION_STYLES having been reordered since this sidecar was
        // saved, by corrupting `style` to a citation key that no longer means
        // "Two-Column" at any index (or means something else entirely). The
        // dedicated `cv_style` field must still recover the right style_idx.
        let mut corrupted = sc.clone();
        corrupted.style = "ieee".to_string(); // would wrongly resolve to index 8 pre-fix
        let rt = sidecar_to_settings(&corrupted);
        assert_eq!(
            rt.style_idx, 3,
            "cv_style must win over a stale/reordered `style` alias"
        );

        // A legacy sidecar predating this field (cv_style empty) still falls
        // back to the old CITATION_STYLES-index alias, unchanged behavior.
        let mut legacy = sc.clone();
        legacy.cv_style = String::new();
        let rt_legacy = sidecar_to_settings(&legacy);
        assert_eq!(
            rt_legacy.style_idx, 3,
            "legacy sidecar without cv_style still resolves via style alias"
        );
    }

    #[test]
    fn rubrics_saved_off_before_the_switch_started_on_are_not_a_choice() {
        // A template saved by 0.73.0 to 0.78.0 with the switch left off.
        let written = toml::to_string_pretty(&SidecarSettings::default()).unwrap();
        let written: String = written
            .lines()
            .filter(|l| !l.starts_with("rubrics_chosen"))
            .map(|l| format!("{l}\n"))
            .collect();
        let older: SidecarSettings = toml::from_str(&written).expect("deserialise");
        assert!(!older.rubrics && !older.rubrics_chosen);
        // From now on the setting is saved as a choice, off or on.
        let mut s = sidecar_to_settings(&SidecarSettings::default());
        s.include_rubrics = false;
        let saved = build_sidecar(&s);
        assert!(saved.rubrics_chosen && !saved.rubrics);
        let back: SidecarSettings =
            toml::from_str(&toml::to_string_pretty(&saved).unwrap()).expect("deserialise");
        assert!(back.rubrics_chosen && !back.rubrics);
    }

    #[test]
    fn sidecar_toml_serialises_readably() {
        let sc = SidecarSettings {
            title: "Test Doc".to_string(),
            style: "chicago-notes".to_string(),
            font: "Times New Roman".to_string(),
            paper: "us-letter".to_string(),
            margin: 0,
            spacing: "0.9em".to_string(),
            ..Default::default()
        };
        let toml_str = toml::to_string_pretty(&sc).expect("serialise");
        assert!(toml_str.contains("title = \"Test Doc\""));
        assert!(toml_str.contains("style = \"chicago-notes\""));
        assert!(toml_str.contains("font = \"Times New Roman\""));

        let back: SidecarSettings = toml::from_str(&toml_str).expect("deserialise");
        assert_eq!(back.title, "Test Doc");
        assert_eq!(back.style, "chicago-notes");
    }

    #[test]
    fn save_and_load_sidecar_round_trips() {
        let dir = tempfile::tempdir().expect("tempdir");
        let typ_path = dir.path().join("paper.typ");
        std::fs::write(&typ_path, "// placeholder").unwrap();

        let sc = SidecarSettings {
            title: "Saved Paper".to_string(),
            author: "Test Author".to_string(),
            style: "mla".to_string(),
            font: "Palatino".to_string(),
            paper: "a4".to_string(),
            toc: true,
            toc_depth: 2,
            keywords_enabled: true,
            keywords_text: "alpha, beta".to_string(),
            languages: vec!["lang_el".to_string()],
            ..Default::default()
        };

        save_sidecar(&typ_path, &sc);

        let sc_path = sidecar_path(&typ_path);
        assert!(sc_path.exists(), "sidecar file must exist after save");

        let loaded = load_sidecar(&typ_path).expect("load must succeed");
        assert_eq!(loaded.title, "Saved Paper");
        assert_eq!(loaded.author, "Test Author");
        assert_eq!(loaded.style, "mla");
        assert_eq!(loaded.font, "Palatino");
        assert!(loaded.toc);
        assert_eq!(loaded.toc_depth, 2);
        assert!(loaded.keywords_enabled);
        assert_eq!(loaded.keywords_text, "alpha, beta");
        assert_eq!(loaded.languages, vec!["lang_el"]);
    }

    #[test]
    fn load_sidecar_returns_none_for_missing_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let typ_path = dir.path().join("no_sidecar.typ");
        assert!(load_sidecar(&typ_path).is_none());
    }

    #[test]
    fn apply_body_splice_preserves_body() {
        let settings = TemplateSettings {
            title: "Draft".to_string(),
            subtitle: String::new(),
            author: "Author".to_string(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: "2026".to_string(),
            style_idx: 1, // Chicago
            paper_idx: 0, // US Letter
            margin_idx: 0,
            font: "Times New Roman".to_string(),
            spacing: "0.9em".to_string(),
            page_num_pos: 3,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            languages: vec![],
            packages: vec![],
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            font_size: "12pt".into(),
            heading_numbering: false,
            numbering_format: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let original = generate_typst_template(&settings);

        // Simulate user writing content in the body
        let user_body = original.replace(
            "Start writing here...",
            "This is the user's actual thesis text. It must survive apply.",
        );

        // Now apply new settings (switch to APA)
        let new_settings = TemplateSettings {
            style_idx: 4, // APA
            author: "New Author".to_string(),
            include_abstract: true,
            abstract_text: "My abstract.".to_string(),
            ..settings
        };
        let fresh = generate_typst_template(&new_settings);
        let result = apply_body_splice(&user_body, &fresh);

        // Body content preserved
        assert!(
            result.contains("This is the user's actual thesis text. It must survive apply."),
            "user body content must be preserved"
        );

        // New preamble applied
        assert!(
            result.contains("@zerkalo-style: apa"),
            "APA style key in new preamble"
        );
        assert!(
            result.contains("APA heading styles"),
            "APA headings applied"
        );

        // Old preamble gone
        assert!(
            !result.contains("@zerkalo-style: chicago-notes"),
            "old style key removed"
        );

        // New author in title block
        assert!(
            result.contains("doc-author = \"New Author\""),
            "new author in title block"
        );

        // Abstract in front-matter (between title block and body)
        assert!(
            result.contains("*Abstract*"),
            "abstract present in front-matter"
        );
    }

    #[test]
    fn apply_body_splice_updates_bib_style() {
        let settings = TemplateSettings {
            title: String::new(),
            subtitle: String::new(),
            author: String::new(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 2, // Chicago Author-Date
            paper_idx: 0,
            margin_idx: 0,
            font: "Times New Roman".to_string(),
            spacing: "0.9em".to_string(),
            page_num_pos: 0,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            languages: vec![],
            packages: vec![],
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            font_size: "12pt".into(),
            heading_numbering: false,
            numbering_format: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            bib_path: Some(std::path::PathBuf::from("refs.bib")),
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let existing = generate_typst_template(&settings);
        assert!(
            existing.contains("style: \"chicago-author-date\""),
            "original bib style"
        );

        let new_settings = TemplateSettings {
            style_idx: 3,
            ..settings
        }; // MLA
        let fresh = generate_typst_template(&new_settings);
        let result = apply_body_splice(&existing, &fresh);

        assert!(
            result.contains("style: \"mla\""),
            "bib style updated to MLA"
        );
        assert!(
            !result.contains("style: \"chicago-author-date\""),
            "old bib style must be gone"
        );
    }

    #[test]
    fn title_page_toggle_off_removes_the_cover_page() {
        let settings = TemplateSettings {
            title: "A Study".to_string(),
            subtitle: String::new(),
            author: "Jane Doe".to_string(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 2,
            paper_idx: 0,
            margin_idx: 0,
            font: "Times New Roman".to_string(),
            spacing: "0.9em".to_string(),
            page_num_pos: 0,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            languages: vec![],
            packages: vec![],
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            font_size: "12pt".into(),
            heading_numbering: false,
            numbering_format: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let with_cover = generate_typst_template(&settings);
        assert!(
            with_cover.contains("#counter(page).update(1)"),
            "title page on: cover page present"
        );

        let without = TemplateSettings {
            include_title_page: false,
            ..settings
        };
        let no_cover = generate_typst_template(&without);
        assert!(
            !no_cover.contains("#counter(page).update(1)"),
            "title page off: no cover page"
        );
        assert!(
            !no_cover.contains("#align(center)[#doc-title]")
                && !no_cover.contains("text(size: 16pt, weight: \"bold\")[#doc-title]"),
            "title page off: nothing actually renders the title on the page"
        );
        // The metadata itself still round-trips as a #let binding, though —
        // see generate_header_only's doc comment: with no header chosen
        // either, this used to be silently dropped, so reopening "Update
        // Template Settings" on a document like this could never recover the
        // real title/author, only "Untitled"/blank.
        assert!(
            no_cover.contains("#let doc-title = \"A Study\""),
            "title metadata survives even with no header and no title page"
        );
        assert_eq!(parse_meta(&no_cover, "title"), "A Study");
        assert_eq!(parse_meta(&no_cover, "author"), "Jane Doe");
    }

    #[test]
    fn bibliography_toggle_off_suppresses_the_bibliography_line_even_with_a_bib_path() {
        let settings = TemplateSettings {
            title: String::new(),
            subtitle: String::new(),
            author: String::new(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 2,
            paper_idx: 0,
            margin_idx: 0,
            font: "Times New Roman".to_string(),
            spacing: "0.9em".to_string(),
            page_num_pos: 0,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            languages: vec![],
            packages: vec![],
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            font_size: "12pt".into(),
            heading_numbering: false,
            numbering_format: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            bib_path: Some(std::path::PathBuf::from("refs.bib")),
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let with_bib = generate_typst_template(&settings);
        assert!(
            with_bib.contains("\n#bibliography("),
            "bibliography on: bib call present and active (not commented out)"
        );

        let without = TemplateSettings {
            include_bibliography: false,
            include_rubrics: false,
            layout: Default::default(),
            ..settings
        };
        let no_bib = generate_typst_template(&without);
        assert!(
            !no_bib.contains("\n#bibliography("),
            "bibliography off: no active bib call, even though bib_path is still set \
             (the generator still writes an explanatory `// #bibliography(...)` comment, \
             which is fine — this checks there's no live, uncommented call)"
        );
    }

    #[test]
    fn apply_body_splice_fallback_when_no_body_marker() {
        // A document with no body marker at all gets a real preamble spliced
        // in front of it — its actual content (`= Heading` / `Content.`) is
        // adopted as the body, not discarded. The one leading comment line is
        // the exception: `preamble_end_line`'s heuristic treats a lone
        // comment before the first real content as leftover preamble, the
        // same way `repair_template_markers` would, so it's the fresh
        // preamble that wins there, not the old comment.
        let existing = "// some old stuff\n= Heading\nContent.\n";
        let fresh_settings = TemplateSettings {
            title: "Fresh".to_string(),
            subtitle: String::new(),
            author: String::new(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 0,
            paper_idx: 0,
            margin_idx: 0,
            font: "Times New Roman".to_string(),
            spacing: "0.9em".to_string(),
            page_num_pos: 0,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            languages: vec![],
            packages: vec![],
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Academic,
            poetry: Default::default(),
            font_size: "12pt".into(),
            heading_numbering: false,
            numbering_format: String::new(),
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let fresh = generate_typst_template(&fresh_settings);
        let (result, outcome) = apply_body_splice_reporting(existing, &fresh);
        assert_eq!(outcome, SpliceOutcome::BodyAdopted);
        assert!(
            result.contains("ZERKALO-TEMPLATE-BEGIN"),
            "has template markers"
        );
        assert!(
            result.contains("doc-title = \"Fresh\""),
            "fresh title present"
        );
        assert!(
            result.contains("= Heading"),
            "existing content adopted as body"
        );
        assert!(
            result.contains("Content."),
            "existing content adopted as body"
        );
    }

    #[test]
    fn letter_body_kind_produces_letterhead_not_title_page() {
        let settings = TemplateSettings {
            title: "Re: Recommendation".to_string(),
            subtitle: String::new(),
            author: "Jane Doe".to_string(),
            affiliation: "Springfield Seminary".to_string(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 0,
            paper_idx: 0,
            margin_idx: 0,
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            font: "Times New Roman".to_string(),
            font_size: "12pt".to_string(),
            spacing: "0.65em".to_string(),
            page_num_pos: 4,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            heading_numbering: false,
            numbering_format: String::new(),
            languages: Vec::new(),
            packages: Vec::new(),
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Letter,
            poetry: Default::default(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let src = generate_typst_template(&settings);

        assert!(src.contains("Dear Recipient Name,"), "salutation present");
        assert!(src.contains("Sincerely,"), "closing present");
        assert!(
            src.contains("#doc-author"),
            "signature references the author"
        );
        assert!(
            src.contains("// ── Document body"),
            "Simple Mode marker present"
        );
        assert!(
            !src.contains("#counter(page).update(1)"),
            "letters skip the separate-title-page cover, unlike Academic/Book"
        );

        let path = std::path::PathBuf::from(format!(
            "/tmp/zerkalo_test_letter_{}.typ",
            std::process::id()
        ));
        std::fs::write(&path, &src).unwrap();
        let result = crate::compiler::compile_to_pdf_bytes(
            &path,
            &std::collections::HashMap::new(),
            &std::collections::HashMap::new(),
            None,
        );
        assert!(
            result.is_ok(),
            "letter template should compile: {:?}",
            result.err()
        );
        assert!(result.unwrap().starts_with(b"%PDF-"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn sidecar_round_trips_letter_body_kind() {
        let settings = TemplateSettings {
            title: String::new(),
            subtitle: String::new(),
            author: String::new(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: 0,
            paper_idx: 0,
            margin_idx: 0,
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            font: String::new(),
            font_size: String::new(),
            spacing: String::new(),
            page_num_pos: 4,
            header_style: 0,
            include_toc: false,
            toc_depth: 2,
            include_abstract: false,
            abstract_text: String::new(),
            include_keywords: false,
            keywords: String::new(),
            heading_numbering: false,
            numbering_format: String::new(),
            languages: Vec::new(),
            packages: Vec::new(),
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: BodyKind::Letter,
            poetry: Default::default(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };
        let sc = build_sidecar(&settings);
        assert_eq!(sc.body_kind, "letter");
        let round_tripped = sidecar_to_settings(&sc);
        assert_eq!(round_tripped.body_kind, BodyKind::Letter);
    }

    /// Adding a running header to a document with LaTeX margins and no title
    /// page, and no sidecar, used to regenerate an unwanted title page: the
    /// "Title page" switch had no reader on the no-sidecar path at all (see
    /// `parse_has_title_page`'s doc comment), so it silently stayed at the
    /// dialog's construction-time default (on) instead of the document's
    /// actual (off) state. Reproduces the exact document a real bug report
    /// was filed against.
    #[test]
    fn no_sidecar_header_change_does_not_resurrect_the_title_page() {
        let existing = "// ZERKALO-TEMPLATE-BEGIN\n\
// Created with Zerkalo \u{b7} Chicago (Notes-Bib) style\n\
// @zerkalo-style: chicago-notes\n\
// @zerkalo-version: 0.28.0\n\
\n\
#import \"@preview/droplet:0.3.1\": dropcap\n\
#let dropcap = dropcap.with(font: \"Goudy Initialen\", height: 4, fill: rgb(\"#a3231f\"))\n\
\n\
#set page(\n\
  paper: \"us-letter\",\n\
  margin: (top: 1.75in, bottom: 1.75in, left: 1.75in, right: 1.75in),\n\
  numbering: \"1\",\n\
  number-align: bottom + center,\n\
)\n\
\n\
#set text(font: \"Atkinson Hyperlegible\", size: 18pt, lang: \"en\")\n\
#set par(leading: 0.65em, spacing: 1.3em, first-line-indent: 1em, justify: true)\n\
\n\
// Chicago (Notes-Bibliography) heading styles\n\
#show heading.where(level: 1): it => block(width: 100%, above: 1em, below: 0.5em)[\n\
  #set par(first-line-indent: 0pt)\n\
  #align(center)[#text(weight: \"bold\")[#it.body]]\n\
]\n\
\n\
// ZERKALO-TEMPLATE-END\n\
\n\
// \u{2500}\u{2500} Document body \u{2500} Zerkalo uses this exact line to find where your writing starts. Leave it in place; everything below it is yours to edit freely.\n\
// \u{2500}\u{2500} Document body \u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\n\
\n\
= Introduction\n\
\n\
Some real writing the user already did.\n";

        assert_eq!(parse_margin(existing), 3, "sanity: LaTeX margin");
        assert!(!parse_has_title_page(existing), "sanity: no title page yet");
        assert_eq!(parse_header_style(existing), 0, "sanity: no header yet");

        // Simulate the dialog's no-sidecar preselect fallback exactly as
        // app_window.rs's open_template_for_active_document does it, starting
        // from the widget defaults a freshly-built TemplateDialog has (the
        // "auto-preview first preset" state: TEMPLATE_PRESETS[0], including
        // the Title page switch's own construction-time default of *on*).
        let p0 = &TEMPLATE_PRESETS[0];
        let mut s = TemplateSettings {
            title: String::new(),
            subtitle: String::new(),
            author: String::new(),
            affiliation: String::new(),
            course: String::new(),
            professor: String::new(),
            date: String::new(),
            style_idx: p0.style_idx as usize,
            paper_idx: p0.paper_idx as usize,
            margin_idx: p0.margin_idx as usize,
            custom_paper_w: String::new(),
            custom_paper_h: String::new(),
            custom_margin: String::new(),
            font: String::new(),
            font_size: String::new(),
            spacing: SPACING_OPTIONS[p0.spacing_idx as usize].1.to_string(),
            page_num_pos: p0.page_num_pos,
            header_style: p0.header_idx,
            include_toc: p0.include_toc,
            toc_depth: 2,
            include_abstract: p0.include_abstract,
            abstract_text: String::new(),
            include_keywords: p0.include_keywords,
            keywords: String::new(),
            heading_numbering: false,
            numbering_format: String::new(),
            languages: Vec::new(),
            packages: Vec::new(),
            dropcap_font: String::new(),
            dropcap_lines: 3,
            dropcap_color: String::new(),
            body_kind: p0.body_kind,
            poetry: Default::default(),
            bib_path: None,
            include_title_page: true,
            include_bibliography: true,
            include_rubrics: false,
            layout: Default::default(),
        };

        if has_page_margins(existing) {
            s.margin_idx = parse_margin(existing);
        }
        if has_template_block(existing) {
            s.header_style = parse_header_style(existing);
            s.include_title_page = parse_has_title_page(existing); // the fix
        }

        assert!(
            !s.include_title_page,
            "preselect correctly reads title page as off"
        );

        // The user's one action: Header -> "Author \u{b7} Title" (7).
        s.header_style = 7;

        let fresh = generate_typst_template(&s);
        let (updated, outcome) = apply_body_splice_reporting(existing, &fresh);

        assert_eq!(outcome, SpliceOutcome::Preserved);
        assert_eq!(
            parse_margin(&updated),
            3,
            "margin untouched by the header change"
        );
        assert!(
            !updated.contains("#counter(page).update(1)"),
            "no title page resurrected just from changing the header"
        );
        assert!(
            updated.contains("#set page(header: align(center)[#doc-author \u{b7} #doc-title])"),
            "the Author\u{b7}Title header block is actually present"
        );
        assert!(
            updated.contains("Some real writing the user already did."),
            "the user's body text survives untouched"
        );
    }

    #[test]
    fn a_saved_templates_summary_names_its_line_spacing() {
        let mut s = SidecarSettings {
            style: "chicago-notes".into(),
            spacing: "2em".into(),
            ..Default::default()
        };
        assert!(describe_settings(&s).contains("double-spaced"));
        s.style = "latex".into();
        assert!(!describe_settings(&s).contains("spaced"));
    }
}
