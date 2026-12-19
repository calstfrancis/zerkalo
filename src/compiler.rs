use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use chrono::Datelike;
use typst::diag::{FileError, FileResult, Severity, SourceDiagnostic, Warned};
use typst::foundations::{Bytes, Datetime, Dict, Duration, IntoValue, Str};
use typst::layout::{Abs, Frame, FrameItem, Point};
use typst::syntax::{FileId, LinkedNode, RootedPath, Side, Source, Span, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::{LazyHash, Scalar};
use typst::{Feature, Features, Library, LibraryExt, World as TypstWorld, WorldExt};
use typst_kit::downloader::SystemDownloader;
use typst_kit::fonts::{embedded, system, FontStore};
use typst_kit::packages::{FsPackages, SystemPackages, UniversePackages};
use typst_layout::PagedDocument;

/// A panic anywhere else while holding one of these cache locks would otherwise
/// poison it permanently, turning one unrelated crash into "compiling is broken
/// until restart". The cached data itself can't be corrupted mid-insert (the
/// lock only ever guards a plain `HashMap::insert`/`get`), so recovering the
/// inner value on poison is safe.
fn poisoned_lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

// ── Static globals: fonts only — library is built per-compile with inputs ─────

static FONTS: OnceLock<FontStore> = OnceLock::new();
fn global_fonts() -> &'static FontStore {
    FONTS.get_or_init(|| {
        let mut store = FontStore::new();
        store.extend(embedded());
        // System-installed fonts (e.g. Atkinson Hyperlegible, Goudy Initialen)
        // so documents referencing them resolve without a Zerkalo-specific
        // fonts folder — matches typst-cli's own default font search.
        store.extend(system());
        store
    })
}

/// The families from `wanted` that are installed (or bundled), in order.
pub(crate) fn installed_families<'a>(wanted: &[&'a str]) -> Vec<&'a str> {
    let book = global_fonts().book();
    wanted
        .iter()
        .copied()
        .filter(|f| book.contains_family(&f.to_lowercase()))
        .collect()
}

/// Root under which downloaded `@preview` packages are cached, matching what
/// `typst-cli` uses so a package fetched by either is seen by both. `pub`
/// so `ui::package_browser` can scan the same directory the compiler
/// actually downloads into, rather than guessing at a path of its own.
pub fn package_cache_root() -> PathBuf {
    let cache_root = std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cache")
        });
    cache_root.join("typst/packages")
}

static PACKAGES: OnceLock<SystemPackages> = OnceLock::new();

/// Package storage that downloads `@preview` packages on first use instead of
/// failing. Previously a package that happened not to be in the cache already
/// surfaced as `file not found` naming an internal cache path, with no way to
/// act on it from inside Zerkalo.
///
/// `data` is left to the default (`FsPackages::system_data`) so `@local`
/// packages resolve from the user's data dir as they do under `typst-cli`.
fn package_storage() -> &'static SystemPackages {
    PACKAGES.get_or_init(|| {
        SystemPackages::from_parts(
            FsPackages::system_data(),
            Some(FsPackages::new(package_cache_root())),
            UniversePackages::new(SystemDownloader::new(concat!(
                "zerkalo/",
                env!("CARGO_PKG_VERSION")
            ))),
        )
    })
}

/// Downloads a `@preview` package into the shared cache ahead of time, so the
/// package browser can offer an explicit "Install" action instead of relying
/// only on the implicit download the first time a document imports it.
/// Reuses the same [`SystemPackages`] the compiler itself resolves imports
/// through, so an install here is immediately visible to the next compile.
/// Blocking (network + disk) — callers must not run this on the main thread.
pub fn install_package(spec_str: &str) -> Result<(), String> {
    let spec: typst::syntax::package::PackageSpec = spec_str.parse().map_err(|e| format!("{e}"))?;
    package_storage()
        .obtain(&spec)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// What to serve in place of a bibliography file, cached under
/// `bib_live::stamp` so an unchanged bibliography is read and parsed once,
/// not on every compile.
///
/// Without the cache, a large bibliography (Zotero exports run to hundreds
/// of KB) was re-read, re-parsed and re-serialized on every compile, which
/// fires on every debounced edit. A real crash report (2026-08-18, "keeps
/// crashing after I edit the bibliography source") matched an OOM-kill.
///
/// Two things can replace the file on disk: the bibliography as it is now
/// (`bib_live` — a Kartoteka vault's entries rather than its possibly stale
/// `library.yml`, or the original of a Zerkalo copy), and, for `.bib`, a
/// lenient fix of malformed dates and subtitles folded into their titles
/// (see `bib_sanitize`). `None` means the file
/// on disk is right as it is.
type ServedBib = Option<String>;
static SERVED_BIB_CACHE: OnceLock<Mutex<HashMap<PathBuf, (crate::bib_live::Stamp, ServedBib)>>> =
    OnceLock::new();

fn bib_kind(path: &Path) -> Option<bool> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "bib" => Some(true),
        "yml" | "yaml" => Some(false),
        _ => None,
    }
}

fn served_bib(path: &Path) -> ServedBib {
    let is_bib = bib_kind(path)?;
    let stamp = crate::bib_live::stamp(path)?;
    let cache = SERVED_BIB_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some((cached, value)) = poisoned_lock(cache).get(path) {
        if *cached == stamp {
            return value.clone();
        }
    }
    let live = crate::bib_live::derived_text(path);
    let value = if is_bib {
        live.clone()
            .or_else(|| std::fs::read_to_string(path).ok())
            .and_then(|raw| crate::bib_sanitize::prepare_for_typst(&raw))
            .or(live)
    } else {
        live
    };
    poisoned_lock(cache).insert(path.to_path_buf(), (stamp, value.clone()));
    value
}

/// Typst memoizes across compiles in a process-global `comemo` cache. Nothing
/// evicts it on its own, so an editor that recompiles on every debounce grows
/// without bound — measured at roughly 24 MB per 1000 compiles of a three-line
/// document, and far more for a real one. `typst-cli`'s watch loop evicts on
/// the same cadence for the same reason.
///
/// The argument is how many compiles an unused entry survives; 2 keeps the
/// incremental win between consecutive keystrokes while bounding the cache.
const COMEMO_RETENTION: usize = 2;

/// Shared tail of every compile: evict, and render warnings into the same text
/// format `parse_typst_errors` reads for errors.
fn finish<T>(
    world: &ZerkaloWorld,
    result: Warned<typst::diag::SourceResult<T>>,
) -> Result<(T, String), String> {
    let warnings = format_diagnostics(world, &result.warnings);
    let out = match result.output {
        Ok(value) => Ok((value, warnings)),
        Err(errors) => Err(format_diagnostics(world, &errors)),
    };
    typst::comemo::evict(COMEMO_RETENTION);
    out
}

fn build_library(sys_inputs: &HashMap<String, String>) -> LazyHash<Library> {
    // `Feature::Html` only changes anything when actually compiling to
    // `typst_html::HtmlDocument` (see `compile_to_html`) — the check it gates
    // is target-scoped, so enabling it here doesn't affect the PDF/PNG
    // compiles every other caller does. Kept in one shared builder rather
    // than a second one so HTML export reuses the exact same bib-sanitizing,
    // root-widening `ZerkaloWorld` construction as every other output.
    let features: Features = [Feature::Html].into_iter().collect();
    if sys_inputs.is_empty() {
        return LazyHash::new(Library::builder().with_features(features).build());
    }
    let mut dict = Dict::new();
    for (k, v) in sys_inputs {
        dict.insert(Str::from(k.as_str()), v.as_str().into_value());
    }
    LazyHash::new(
        Library::builder()
            .with_inputs(dict)
            .with_features(features)
            .build(),
    )
}

// ── Citation splitting ───────────────────────────────────────────────────────

/// Name of the virtual file compiled as the World's main file. It holds
/// `SPLIT_NOTE_CITES` and then `#include`s the real root file, so the rule
/// applies to every document without ever being written into one. Lives next
/// to the root file (served from `overrides`, never touches disk) so relative
/// paths behave exactly as if the root file were compiled directly.
const WRAPPER_NAME: &str = ".zerkalo-main.typ";

/// Typst groups citations separated only by spaces (`@a @b @c`) into one
/// citation group, and a footnote style renders a group as a *single*
/// footnote listing every source, as Chicago, Turabian and SBL ask. A
/// document can ask for each citation to get its own footnote instead
/// (`text¹,²,³`, one note per source).
///
/// A non-space element between two citations stops the grouping, so each
/// citation is followed by `h(0pt)`; the weak `h` before it swallows the
/// space typed between citations (and before the first one, matching how a
/// plain `#footnote` already hugs the preceding word). Only footnote styles
/// are touched — in author-date or numeric styles, grouping is what produces
/// `(Smith 2020; Jones 2021)` / `[1–3]` and must stay. The style is read off
/// the document's `bibliography` element: every built-in note style has
/// "note" in its name (`chicago-notes` resolves to `chicago-fullnotes`); a
/// custom `.csl` file's class is checked on the Rust side and passed in as
/// `zk-force-split`. Splitting happens only when the document asks for it
/// (`zk-split` true, see `styles::combines_serial_citations`).
///
/// Footnote marks are checked against plain digits at 60% size. Typst sizes
/// and places superscripts from the font's own metrics, which some fonts get
/// badly wrong (GOST type B's come out as specks), so those get an explicit
/// 0.6em size and raise instead. And the font's own superscript digits are
/// used only when they're a sensible size and genuinely present: a font
/// missing any of them makes Typst silently synthesize that whole mark, so
/// marks came out in two different sizes.
///
/// Footnote marks sitting right next to each other get a superscript comma
/// between them (`text¹,²,³`); without it `¹¹¹²` reads as one long number.
/// This is checked on `footnote`, not `cite`: in a note style a citation *is*
/// a footnote, so one rule covers citations, plain `#footnote`s, and the two
/// side by side. "Right next to" is judged from laid-out positions (same
/// line, the previous mark starting within a marker's width), since a show
/// rule can't see its siblings.
///
/// A footnote in a heading otherwise takes the heading's size and weight,
/// so its marker comes out bigger and bolder than every other one. Inside
/// headings, footnotes use the body size (read where `#bibliography` sits,
/// which is body text in practice), raised to the heading's cap height.
const SPLIT_NOTE_CITES: &str = r#"#let zk-note-style() = {
  let bibs = query(bibliography)
  let style = if bibs.len() > 0 { repr(bibs.first().style) } else { "" }
  zk-force-split or "note" in style
}
#let zk-fix-super(it) = {
  let digits = [0123456789,]
  let w = measure(text(size: 0.6em, digits)).width
  let t = measure(super(typographic: true, digits)).width
  let s = measure(super(typographic: false, digits)).width
  if s < 0.75 * w or s > 1.4 * w {
    set super(typographic: false, size: 0.6em, baseline: -0.5em)
    it
  } else if calc.abs(t / s - 1) <= 0.02 or t < 0.75 * w or t > 1.4 * w {
    set super(typographic: false)
    it
  } else { it }
}
#let zk-note-mark(it) = {
  if zk-export or target() == "html" { return it }
  let prev = query(selector(footnote).or(<zk-note-mark>).before(it.location(), inclusive: false))
  let serial = if prev.len() > 0 {
    let p = prev.last().location().position()
    let q = it.location().position()
    p.page == q.page and calc.abs(p.y - q.y) < 1em.to-absolute() and q.x > p.x and q.x - p.x < 1.8em.to-absolute()
  } else { false }
  sym.wj
  if serial { zk-fix-super(super[,]) + sym.wj }
  zk-fix-super(it)
}
#show footnote: it => context zk-note-mark(it)
#show footnote.entry: it => context if zk-export or target() == "html" { it } else { zk-fix-super(it) }
#show <zk-note-mark>: it => context zk-note-mark(it)
#let zk-body-size = state("zk-body-size", none)
#show bibliography: it => { context zk-body-size.update(text.size); it }
#show heading: it => context {
  let size = zk-body-size.final()
  if size == none { return it }
  let raise = 0.68 * (text.size - size)
  show footnote: set text(size: size, weight: "regular", baseline: -raise)
  it
}
#show cite: it => context {
  if not zk-split or not zk-note-style() { return it }
  h(0pt, weak: true)
  it
  h(0pt)
}
"#;

/// Bibliography and citation text comes from `.bib` or Kartoteka data as plain
/// text, which Typst never gives smart quotes: `O'Brien`, `Tom's Book: The
/// "Real" Story` printed with straight marks. In a `.bib` a `'` means ’, as it
/// does in TeX; paired `"`s become “…”. A note style's citation becomes a
/// footnote built outside the `cite` rule's reach, so footnotes get the same
/// rule — except one holding code, whose quotes must stay straight. Quotes the
/// writer typed in a footnote are smart-quote elements, not text, so the rule
/// never sees them.
const BIB_QUOTES: &str = r#"#let zk-curly(body) = {
  show regex("\u{201C}[^\u{201C}\u{201D}]*\"[^\"\u{201D}]*\"[^\u{201C}\u{201D}]*\u{201D}"): it => it.text.replace(regex("\"([^\"]*)\""), m => "\u{2018}" + m.captures.first() + "\u{2019}")
  show regex("\"[^\"]*\""): it => "\u{201C}" + it.text.slice(1, -1) + "\u{201D}"
  show "'": "\u{2019}"
  body
}
#show bibliography: zk-curly
#show cite: zk-curly
#show footnote.entry: it => if "raw(" in repr(it.note.body) { it } else { zk-curly(it) }
"#;

/// Extra rules for a Word export compile (`ZerkaloWorld::export`). Page-layout
/// constructs HTML output drops wholesale are unwrapped to their content (`columns`
/// otherwise takes everything inside it along). HTML output also keeps only semantic
/// markup, so bold/italic set through `text(weight:/style:)` and paragraph alignment
/// (`align(...)` or `set align(...)`) are turned into markup Word can carry. Headings
/// drop Typst's default bold, whose look belongs to the Word heading styles instead
/// (bold is a toggle in Word: a bold run in a bold heading style reads as not bold).
const EXPORT_RULES: &str = r#"#show columns: it => it.body
#show place: it => it.body
#show heading: set text(weight: "regular")
#let zk-aligned(a, body) = {
  let a = repr(a)
  if "center" in a { html.elem("div", attrs: (class: "zk-center"), body) }
  else if "right" in a or "end" in a { html.elem("div", attrs: (class: "zk-right"), body) }
  else { body }
}
#show align: it => zk-aligned(it.alignment, it.body)
#show par: it => context zk-aligned(align.alignment, it)
#show text: it => context {
  let w = text.weight
  let bold = if type(w) == int { w >= 600 } else { w in ("semibold", "bold", "extrabold", "black") }
  let out = it
  if bold { out = html.elem("strong", out) }
  if text.style != "normal" { out = html.elem("em", out) }
  out
}
"#;

/// Name of the virtual CSL file a note style's citations use when they sit
/// inside a footnote the writer typed (see `inline_note_csl`).
const INLINE_NOTES_NAME: &str = ".zerkalo-inline-notes.csl";

/// A citation inside a footnote the writer typed (`#footnote[See @a, 12.]`)
/// would otherwise get a footnote of its own, a note inside a note. With a
/// note style, those citations use a copy of the style whose class is
/// in-text and whose layout has no closing full stop, so the citation reads
/// in the note's own words exactly as the style would write the note,
/// short forms and "Ibid." included, and the writer ends the sentence.
const INLINE_NOTE_CITES: &str = r#"#show cite: c => context {
  if c.at("style", default: auto) != auto { return c }
  let at = c.location()
  if query(selector(cite).within(footnote.entry)).any(x => x.location() == at) {
    cite(c.key, supplement: c.at("supplement", default: none), form: c.at("form", default: "normal"), style: ".zerkalo-inline-notes.csl")
  } else { c }
}
"#;

fn wrapper_source(
    root_file_name: &str,
    split: bool,
    force_split: bool,
    export: bool,
    inline_notes: bool,
    hidden_bib: Option<&str>,
) -> String {
    let escaped = typst_string(root_file_name);
    let export_rules = if export { EXPORT_RULES } else { "" };
    let inline_rules = if inline_notes { INLINE_NOTE_CITES } else { "" };
    let hidden_bib = hidden_bib.unwrap_or("");
    format!(
        "#let zk-split = {split}\n#let zk-force-split = {force_split}\n#let zk-export = {export}\n{inline_rules}{SPLIT_NOTE_CITES}{BIB_QUOTES}{export_rules}#include \"{escaped}\"\n{hidden_bib}"
    )
}

/// The in-text copy of a note style that `INLINE_NOTE_CITES` uses, or `None`
/// when the style isn't a note style (or can't be read). `style` is what the
/// document's `#bibliography` names: a built-in style or a `.csl` path.
fn inline_note_csl(style: &str, project_root: &Path) -> Option<String> {
    use hayagriva::citationberg::{Style, StyleClass};
    let parsed = if style.to_ascii_lowercase().ends_with(".csl") {
        let path = if Path::new(style).is_absolute() {
            PathBuf::from(style)
        } else {
            project_root.join(style)
        };
        Style::from_xml(&std::fs::read_to_string(path).ok()?).ok()?
    } else {
        let name = if style == "chicago-fullnotes" {
            "chicago-notes"
        } else {
            style
        };
        hayagriva::archive::ArchivedStyle::by_name(name)?.get()
    };
    let Style::Independent(mut csl) = parsed else {
        return None;
    };
    if csl.settings.class != StyleClass::Note {
        return None;
    }
    csl.settings.class = StyleClass::InText;
    csl.citation.layout.suffix = None;
    Style::Independent(csl).to_xml().ok()
}

fn typst_string(s: &str) -> String {
    crate::typst_text::string_body(s)
}

/// The bibliography a document with no `#bibliography(...)` line of its own
/// still cites from: Typst can't print a citation without one, so commenting
/// the line out (to drop the reference list) used to fail the whole compile.
struct HiddenBib {
    path: PathBuf,
    /// The style named on the commented-out line, so footnotes keep their style.
    style: Option<String>,
}

/// Whether `text` calls `bibliography(...)` anywhere outside a `//` comment —
/// deliberately broader than `styles::find_bibliography_path`, since adding a
/// second bibliography to a document that already has one is an error.
fn has_live_bibliography_call(text: &str) -> bool {
    text.lines().any(|l| {
        let code = l.find("//").map_or(l, |i| &l[..i]);
        code.contains("bibliography(")
    })
}

/// The rest of a commented-out `// #bibliography(...)` line.
fn commented_bibliography_line(text: &str) -> Option<&str> {
    text.lines().find_map(|l| {
        let rest = l.trim_start().strip_prefix("//")?;
        let rest = rest.trim_start_matches('/').trim_start();
        rest.starts_with("#bibliography(").then_some(rest)
    })
}

fn commented_bibliography_style(text: &str) -> Option<&str> {
    crate::styles::find_bibliography_style(commented_bibliography_line(text)?)
}

/// When no file of the manuscript calls `bibliography(...)` but it does cite:
/// the file the commented-out line names, if it's still there (what the
/// document compiled against until the line was commented out), else the same
/// source the Citations panel offers keys from — the project's or Settings'
/// bibliography (`configured`), else one found in the project folder.
fn hidden_bibliography(
    root_file: &Path,
    project_root: &Path,
    overrides: &HashMap<PathBuf, String>,
    root_text: &str,
    configured: Option<&Path>,
) -> Option<HiddenBib> {
    let files = crate::project::manuscript_files(root_file, project_root);
    let texts: Vec<(PathBuf, &str)> = std::iter::once((root_file.to_path_buf(), root_text))
        .chain(files.iter().skip(1).map(|(p, disk)| {
            (
                p.clone(),
                overrides.get(p).map_or(disk.as_str(), String::as_str),
            )
        }))
        .collect();
    if texts.iter().any(|(_, t)| has_live_bibliography_call(t))
        || !texts
            .iter()
            .any(|(_, t)| t.contains('@') || t.contains("cite("))
    {
        return None;
    }
    let commented = texts.iter().find_map(|(file, t)| {
        let line = commented_bibliography_line(t)?;
        let named = Path::new(crate::styles::find_bibliography_path(line)?);
        let dir = file.parent().unwrap_or(project_root);
        Some(dir.join(named)).filter(|p| p.is_file())
    });
    let path = commented.or_else(|| {
        let source = crate::bib_source::resolve(None, configured, None, project_root)?;
        Some(crate::bibliography::bib_target_path(&source.path)).filter(|p| p.is_file())
    })?;
    let style = texts
        .iter()
        .find_map(|(_, t)| commented_bibliography_style(t))
        .map(str::to_string);
    Some(HiddenBib { path, style })
}

/// A bibliography that resolves citations but prints no reference list. HTML
/// (Word export) keeps it, marked hidden, as the citations link to its entries.
fn hidden_bibliography_code(path: &str, style: Option<&str>) -> String {
    let style = style.map_or(String::new(), |s| {
        format!(", style: \"{}\"", typst_string(s))
    });
    format!(
        "#{{ show bibliography: it => context if target() == \"html\" {{ html.elem(\"div\", attrs: (hidden: \"hidden\"), it) }}; bibliography(\"{}\"{style}) }}\n",
        typst_string(path)
    )
}

/// Stand-ins for packages whose output only exists as page layout, which a Word
/// export's HTML compile would otherwise drop (margin notes vanish entirely). Served
/// in place of every `.typ` file of the package, so its entrypoint resolves to it.
fn export_package_shim(name: &str) -> Option<&'static str> {
    match name {
        "marginalia" => Some(
            "#let notecounter = counter(\"marginalia-note\")\n\
             #let note-markers = ()\n\
             #let note-markers-alternating = ()\n\
             #let note-numbering(..args) = none\n\
             #let setup(..args) = { let p = args.pos(); if p.len() > 0 { p.last() } }\n\
             #let show-frame(..args) = { let p = args.pos(); if p.len() > 0 { p.last() } }\n\
             #let get-left() = (far: 0pt, width: 0pt, sep: 0pt)\n\
             #let get-right() = get-left()\n\
             #let note(..args) = { let p = args.pos(); if p.len() > 0 { footnote(p.last()) } }\n\
             #let notefigure(..args) = { let p = args.pos(); let c = args.named().at(\"caption\", default: none); if p.len() > 0 { footnote(if c == none { p.last() } else [#p.last() #c]) } }\n\
             #let wideblock(..args) = { let p = args.pos(); if p.len() > 0 { p.last() } }\n\
             #let ref(..args) = none\n\
             #let header(..args) = none\n",
        ),
        "droplet" => Some("#let dropcap(..args) = { let p = args.pos(); if p.len() > 0 { p.last() } }\n"),
        _ => None,
    }
}

/// Whether the document's bibliography uses a custom `.csl` file whose
/// citation class is `note` (a footnote style whose name the Typst-side check
/// in `SPLIT_NOTE_CITES` can't see).
fn custom_csl_is_note_style(content: &str, project_root: &Path) -> bool {
    let Some(style) = crate::styles::find_bibliography_style(content)
        .filter(|s| s.to_ascii_lowercase().ends_with(".csl"))
    else {
        return false;
    };
    let path = if Path::new(style).is_absolute() {
        PathBuf::from(style)
    } else {
        project_root.join(style)
    };
    std::fs::read_to_string(path)
        .map(|csl| csl.contains(r#"class="note""#) || csl.contains("class='note'"))
        .unwrap_or(false)
}

// ── World implementation ──────────────────────────────────────────────────────

struct ZerkaloWorld {
    root: PathBuf,
    main_id: FileId,
    source_cache: Mutex<HashMap<FileId, FileResult<Source>>>,
    file_cache: Mutex<HashMap<FileId, FileResult<Bytes>>>,
    overrides: HashMap<PathBuf, String>,
    /// Real files outside the project that this compile may read, each one
    /// named exactly — never a folder. See `allow_external`.
    external: std::collections::HashSet<PathBuf>,
    library: LazyHash<Library>,
    export: bool,
    /// Leave `#scratch` notes out (the preview's "hide scratch notes").
    hide_scratch: bool,
    hide_rubrics: bool,
    /// The document uses the SBL style: `.bib` files are read with SBL's
    /// journal and series abbreviations (see `sbl::abbreviate_bib`).
    sbl: bool,
}

/// Bibliography file types a document may name by absolute path from outside
/// its project. The list is what keeps a document that names `/anything` from
/// being able to read it with `read()`.
fn is_external_bib_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            matches!(
                e.to_ascii_lowercase().as_str(),
                "bib" | "bibtex" | "yml" | "yaml"
            )
        })
        .unwrap_or(false)
}

/// The canonical path of `path` if it is a bibliography file that exists and
/// may be read from outside the project, else `None`.
fn allow_external(path: &Path) -> Option<PathBuf> {
    if !is_external_bib_ext(path) {
        return None;
    }
    let canon = std::fs::canonicalize(path).ok()?;
    canon.is_file().then_some(canon)
}

impl ZerkaloWorld {
    /// `extra_root` is a path a document needs to read that may live outside
    /// the project — a configured `bib_path`, most commonly a Kartoteka
    /// vault, which is meant to be shared across projects.
    ///
    /// Typst treats a leading `/` in a path argument as rooted at the World's
    /// root, so a genuinely external absolute path would otherwise resolve to
    /// `<project_root>/<path>`. The root used to be widened to `/` to make it
    /// reachable, which let any document read any file (`#read("/etc/passwd")`
    /// after a commented-out `#bibliography("/x.bib")`). The root now never
    /// leaves the project: each external bibliography is allowed by its exact
    /// path and extension (`external`), and `resolve` serves nothing else from
    /// outside the project folder — symlinks out of it included.
    fn new(
        root_file: &Path,
        overrides: HashMap<PathBuf, String>,
        sys_inputs: &HashMap<String, String>,
        extra_root: Option<&Path>,
    ) -> Result<Self, String> {
        Self::with_mode(root_file, overrides, sys_inputs, extra_root, false)
    }

    /// `export` compiles for a Word export: see `EXPORT_RULES` and
    /// `export_package_shim`.
    fn with_mode(
        root_file: &Path,
        mut overrides: HashMap<PathBuf, String>,
        sys_inputs: &HashMap<String, String>,
        extra_root: Option<&Path>,
        export: bool,
    ) -> Result<Self, String> {
        let project_root = root_file
            .parent()
            .ok_or_else(|| format!("no parent directory: {}", root_file.display()))?
            .to_path_buf();

        let content = overrides
            .get(root_file)
            .cloned()
            .or_else(|| std::fs::read_to_string(root_file).ok());
        let doc_bib_path_raw = content
            .as_deref()
            .and_then(crate::styles::find_bibliography_path)
            .map(str::to_string);
        // The `#bibliography(...)` call often lives in an included chapter
        // rather than the compile root, so look through everything the root
        // includes too — otherwise an absolute path there is never seen, the
        // root isn't widened, and Typst reports the doubled
        // `<project>/<absolute path>` "file not found".
        let doc_bib_abs_path = doc_bib_path_raw
            .as_deref()
            .filter(|p| Path::new(p).is_absolute())
            .map(PathBuf::from)
            .or_else(|| {
                crate::project::manuscript_files(root_file, &project_root)
                    .into_iter()
                    .skip(1)
                    .find_map(|(path, disk)| {
                        let text = overrides.get(&path).unwrap_or(&disk);
                        crate::styles::find_bibliography_path(text)
                            .filter(|p| Path::new(p).is_absolute())
                            .map(PathBuf::from)
                    })
            });

        let hidden_bib = if content.as_deref().is_some_and(has_live_bibliography_call) {
            None
        } else {
            hidden_bibliography(
                root_file,
                &project_root,
                &overrides,
                content.as_deref().unwrap_or(""),
                extra_root,
            )
        };

        let canon_project =
            std::fs::canonicalize(&project_root).unwrap_or_else(|_| project_root.clone());
        let is_outside_project = |candidate: &Path| {
            let canon =
                std::fs::canonicalize(candidate).unwrap_or_else(|_| candidate.to_path_buf());
            !canon.starts_with(&canon_project)
        };
        let mut external = std::collections::HashSet::new();
        for candidate in [
            extra_root.map(Path::to_path_buf),
            doc_bib_abs_path.clone(),
            hidden_bib.as_ref().map(|h| h.path.clone()),
        ]
        .into_iter()
        .flatten()
        .filter(|c| is_outside_project(c))
        {
            if let Some(canon) = allow_external(&candidate) {
                external.insert(canon);
            }
        }
        let force_split = content
            .as_deref()
            .is_some_and(|c| custom_csl_is_note_style(c, &project_root));
        let split = !content
            .as_deref()
            .is_some_and(crate::styles::combines_serial_citations);
        let sbl = content
            .as_deref()
            .and_then(crate::ui::template_dialog::parse_style_key)
            .is_some_and(|k| k == "sbl");
        let inline_csl = content
            .as_deref()
            .and_then(crate::styles::find_bibliography_style)
            .map(str::to_string)
            .or_else(|| hidden_bib.as_ref().and_then(|h| h.style.clone()))
            .and_then(|style| inline_note_csl(&style, &project_root));

        let (root, abs_root_file) = (project_root.clone(), root_file.to_path_buf());

        let hidden_bib_code = hidden_bib.map(|h| {
            // Typst reads a path starting with `/` from the World's root.
            let written = if is_outside_project(&h.path) {
                let abs = std::fs::canonicalize(&h.path).unwrap_or(h.path);
                abs.to_string_lossy().into_owned()
            } else {
                let rel = h.path.strip_prefix(&project_root).unwrap_or(&h.path);
                format!("/{}", rel.to_string_lossy().replace('\\', "/"))
            };
            hidden_bibliography_code(&written, h.style.as_deref())
        });

        let root_file_name = abs_root_file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or_else(|| format!("no file name: {}", abs_root_file.display()))?;
        let wrapper_path = abs_root_file.with_file_name(WRAPPER_NAME);
        let inline_notes = inline_csl.is_some();
        if let Some(csl) = inline_csl {
            overrides.insert(abs_root_file.with_file_name(INLINE_NOTES_NAME), csl);
        }
        overrides.insert(
            wrapper_path.clone(),
            wrapper_source(
                &root_file_name,
                split,
                force_split,
                export,
                inline_notes,
                hidden_bib_code.as_deref(),
            ),
        );

        let vpath = VirtualPath::virtualize(&root, &wrapper_path).map_err(|e| {
            format!(
                "failed to resolve root file path {}: {e}",
                abs_root_file.display()
            )
        })?;
        let main_id = FileId::new(RootedPath::new(VirtualRoot::Project, vpath));
        let library = build_library(sys_inputs);
        Ok(Self {
            root,
            main_id,
            source_cache: Mutex::new(HashMap::new()),
            file_cache: Mutex::new(HashMap::new()),
            overrides,
            external,
            library,
            export,
            hide_scratch: sys_inputs.contains_key(crate::scratch_notes::HIDE_INPUT),
            hide_rubrics: sys_inputs.contains_key(crate::scratch_notes::HIDE_RUBRICS_INPUT),
            sbl,
        })
    }

    fn resolve(&self, id: FileId) -> FileResult<PathBuf> {
        let vpath = id.vpath();
        let not_found = || FileError::NotFound(PathBuf::from(vpath.get_without_slash()));
        match id.root() {
            VirtualRoot::Package(spec) => {
                let base = package_storage()
                    .obtain(spec)
                    .map_err(FileError::Package)?
                    .path()
                    .to_path_buf();
                vpath.realize(&base).map_err(|_| not_found())
            }
            VirtualRoot::Project => {
                let path = vpath.realize(&self.root).map_err(|_| not_found())?;
                if self.overrides.contains_key(&path) {
                    return Ok(path);
                }
                let absolute = Path::new("/").join(vpath.get_without_slash());
                if let Some(real) = std::fs::canonicalize(&absolute)
                    .ok()
                    .filter(|real| self.external.contains(real))
                {
                    return Ok(real);
                }
                // A symlink inside the project that points outside it is not
                // followed: a shared project must not be able to read the
                // reader's files through one.
                match (
                    std::fs::canonicalize(&path),
                    std::fs::canonicalize(&self.root),
                ) {
                    (Ok(real), Ok(root)) if !real.starts_with(&root) => Err(not_found()),
                    _ => Ok(path),
                }
            }
        }
    }
}

impl typst::World for ZerkaloWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        global_fonts().book()
    }

    fn main(&self) -> FileId {
        self.main_id
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        {
            let cache = poisoned_lock(&self.source_cache);
            if let Some(result) = cache.get(&id) {
                return result.clone();
            }
        }
        if self.export {
            if let VirtualRoot::Package(spec) = id.root() {
                if let Some(shim) = export_package_shim(spec.name.as_str()) {
                    return Ok(Source::new(id, shim.to_string()));
                }
            }
        }
        let user_file = !matches!(id.root(), VirtualRoot::Package(_));
        let source = |text: String| {
            // Scratch notes and citation-needed markers an older version
            // defined take the current colours (length kept, file untouched).
            let text = if user_file {
                crate::scratch_notes::refresh_helpers(&text).unwrap_or(text)
            } else {
                text
            };
            let text = if user_file {
                crate::apostrophes::fix(&text).unwrap_or(text)
            } else {
                text
            };
            let text = if user_file && self.hide_scratch {
                crate::scratch_notes::hide(&text).unwrap_or(text)
            } else {
                text
            };
            let text = if user_file && self.hide_rubrics {
                crate::scratch_notes::hide_rubrics(&text).unwrap_or(text)
            } else {
                text
            };
            Source::new(id, text)
        };
        let result = self.resolve(id).and_then(|path| {
            if let Some(text) = self.overrides.get(&path) {
                return Ok(source(text.clone()));
            }
            std::fs::read_to_string(&path)
                .map(source)
                .map_err(|_| FileError::NotFound(path))
        });
        poisoned_lock(&self.source_cache).insert(id, result.clone());
        result
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        {
            let cache = poisoned_lock(&self.file_cache);
            if let Some(result) = cache.get(&id) {
                return result.clone();
            }
        }
        let result = self.resolve(id).and_then(|path| {
            if let Some(text) = self.overrides.get(&path) {
                return Ok(Bytes::new(text.clone().into_bytes()));
            }
            let served = served_bib(&path);
            if self.sbl && bib_kind(&path) == Some(true) {
                let text = served
                    .clone()
                    .or_else(|| std::fs::read_to_string(&path).ok());
                if let Some(abbreviated) = text.as_deref().and_then(crate::sbl::abbreviate_bib) {
                    return Ok(Bytes::new(abbreviated.into_bytes()));
                }
            }
            if let Some(text) = served {
                return Ok(Bytes::new(text.into_bytes()));
            }
            std::fs::read(&path)
                .map(Bytes::new)
                .map_err(|_| FileError::NotFound(path))
        });
        poisoned_lock(&self.file_cache).insert(id, result.clone());
        result
    }

    fn font(&self, index: usize) -> Option<Font> {
        global_fonts().font(index)
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        let tz_secs = offset.map(|d| d.seconds()).unwrap_or(0.0) as i32;
        let tz = chrono::FixedOffset::east_opt(tz_secs)?;
        let now = chrono::Local::now().with_timezone(&tz);
        Datetime::from_ymd(now.year(), now.month() as u8, now.day() as u8)
    }
}

// ── Error formatting ──────────────────────────────────────────────────────────

/// Convert a byte offset in `text` to a (line, column) pair (both 1-based).
/// The column counts characters, not bytes, because that is what the editor's
/// buffer indexes by.
fn offset_to_line_col(text: &str, offset: usize) -> (usize, usize) {
    let safe = offset.min(text.len());
    // Walk back to a char boundary so we never panic on a multibyte codepoint.
    let safe = (0..=safe)
        .rev()
        .find(|&i| text.is_char_boundary(i))
        .unwrap_or(0);
    let before = &text[..safe];
    let line = before.bytes().filter(|&b| b == b'\n').count() + 1;
    let line_start = before.rfind('\n').map(|p| p + 1).unwrap_or(0);
    let col = text[line_start..safe].chars().count() + 1;
    (line, col)
}

/// Format a list of `SourceDiagnostic` into the `error: …\n --> file:line:col` text
/// that `parse_typst_errors` in the UI layer understands.  We use the compile world
/// to resolve span → source → byte range → human-readable location.
fn format_diagnostics(world: &ZerkaloWorld, diags: &[SourceDiagnostic]) -> String {
    diags
        .iter()
        .map(|d| format_one(world, d))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_one(world: &ZerkaloWorld, d: &SourceDiagnostic) -> String {
    let sev = match d.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };

    // Resolve the source location from the span.
    //
    // This must go through `WorldExt::range`, not `Span::range`. A span is
    // either a *raw range* (byte offsets packed into the span itself) or a
    // *number* identifying a node in the source's syntax tree — and Typst
    // attaches numbered spans to essentially every real diagnostic.
    // `Span::range` only decodes the raw-range kind and returns None for the
    // numbered kind, so this used to resolve a location for almost nothing:
    // no ` --> file:line:col` line was emitted, and the panel's fallback
    // pinned every error in the app to line 1. `WorldExt::range` tries the raw
    // range first and then looks the number up in the source, which is what
    // actually covers diagnostics from user documents.
    let own = locate(world, d.span);

    // An error raised inside a package or template points at code the user
    // never wrote and can't sensibly edit. The trace lists the calls that led
    // there, innermost first; the first one that lands in the user's own files
    // is the line they actually typed.
    let inside_package = d
        .span
        .id()
        .is_some_and(|fid| matches!(fid.root(), VirtualRoot::Package(_)));
    let (shown, origin) = match (&own, inside_package) {
        (Some((fid, _)), true) => {
            let user_call = d.trace.iter().find_map(|t| {
                let (id, loc) = locate(world, t.span)?;
                (!matches!(id.root(), VirtualRoot::Package(_))).then_some(loc)
            });
            match user_call {
                Some(loc) => (Some(loc), Some(origin_label(fid))),
                None => (own.map(|(_, l)| l), None),
            }
        }
        _ => (own.map(|(_, l)| l), None),
    };

    let mut out = format!("{sev}: {}", d.message);
    if let Some(loc) = shown {
        out.push_str(&format!(
            "\n --> {}:{}:{}\n   = range: {}:{}",
            loc.path, loc.line, loc.col, loc.end_line, loc.end_col
        ));
        if origin.is_none() && !loc.at.is_empty() {
            out.push_str(&format!("\n   = at: {}", loc.at));
        }
    }
    if let Some(origin) = origin {
        out.push_str(&format!("\n   = origin: {origin}"));
    }
    for hint in &d.hints {
        out.push_str(&format!("\n   = hint: {}", hint.v));
    }
    out
}

struct Located {
    path: String,
    line: usize,
    col: usize,
    end_line: usize,
    end_col: usize,
    /// The source text at the fault — or, for an empty range, the character
    /// just before it. Several different mistakes share one engine message
    /// ("unclosed delimiter" is `$`, `*`, `_`, `(` …) and only differ here.
    at: String,
}

fn text_at(text: &str, range: &std::ops::Range<usize>) -> String {
    const MAX: usize = 40;
    let covered = text.get(range.clone()).unwrap_or("");
    let first_line = covered.lines().next().unwrap_or("");
    if !first_line.is_empty() {
        return first_line.chars().take(MAX).collect();
    }
    text.get(..range.start)
        .and_then(|before| before.chars().next_back())
        .filter(|c| *c != '\n')
        .map(String::from)
        .unwrap_or_default()
}

fn locate(
    world: &ZerkaloWorld,
    span: impl Into<typst::syntax::DiagSpan>,
) -> Option<(FileId, Located)> {
    let span = span.into();
    let fid = span.id()?;
    let src = TypstWorld::source(world, fid).ok()?;
    let range = WorldExt::range(world, span)?;
    let (line, col) = offset_to_line_col(src.text(), range.start);
    let (end_line, end_col) = offset_to_line_col(src.text(), range.end);
    // Absolute where it can be resolved. The rootless vpath is relative to
    // the *compile* root (the root file's own folder), which is not always
    // the project root the panel joins against — when a root file sits in a
    // subfolder, that join produced a path to a file that doesn't exist, so
    // clicking the error jumped nowhere.
    let path = world
        .resolve(fid)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| src.id().vpath().get_without_slash().to_string());
    Some((
        fid,
        Located {
            path,
            line,
            col,
            end_line,
            end_col,
            at: text_at(src.text(), &range),
        },
    ))
}

fn origin_label(fid: &FileId) -> String {
    match fid.root() {
        VirtualRoot::Package(spec) => spec.to_string(),
        VirtualRoot::Project => fid.vpath().get_without_slash().to_string(),
    }
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Compile `root_file` in-process and return PDF bytes.
pub fn compile_to_pdf_bytes(
    root_file: &Path,
    overrides: &HashMap<PathBuf, String>,
    sys_inputs: &HashMap<String, String>,
    extra_root: Option<&Path>,
) -> Result<Vec<u8>, String> {
    compile_to_pdf_bytes_as(root_file, overrides, sys_inputs, extra_root, PdfKind::Plain)
}

/// What a PDF export is for, which decides the standard it must meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfKind {
    /// For reading and printing: no standard enforced (still tagged).
    #[default]
    Plain,
    /// PDF/A-2b, for a library, repository or thesis office that keeps files for
    /// the long term: every font embedded, nothing that depends on outside files.
    Archive,
    /// PDF/UA-1, for readers who use a screen reader.
    Accessible,
    /// Both at once: PDF/A-2a with PDF/UA-1.
    ArchiveAndAccessible,
}

impl PdfKind {
    pub const ALL: [PdfKind; 4] = [
        PdfKind::Plain,
        PdfKind::Archive,
        PdfKind::Accessible,
        PdfKind::ArchiveAndAccessible,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PdfKind::Plain => "For reading and printing",
            PdfKind::Archive => "For archiving (PDF/A-2b)",
            PdfKind::Accessible => "Accessible (PDF/UA-1)",
            PdfKind::ArchiveAndAccessible => "Archiving and accessible (PDF/A-2a, PDF/UA-1)",
        }
    }

    fn standards(self) -> Vec<typst_pdf::PdfStandard> {
        use typst_pdf::PdfStandard as S;
        match self {
            PdfKind::Plain => vec![],
            PdfKind::Archive => vec![S::A_2b],
            PdfKind::Accessible => vec![S::Ua_1],
            PdfKind::ArchiveAndAccessible => vec![S::A_2a, S::Ua_1],
        }
    }
}

/// Like [`compile_to_pdf_bytes`], meeting the standard `kind` asks for.
pub fn compile_to_pdf_bytes_as(
    root_file: &Path,
    overrides: &HashMap<PathBuf, String>,
    sys_inputs: &HashMap<String, String>,
    extra_root: Option<&Path>,
    kind: PdfKind,
) -> Result<Vec<u8>, String> {
    let world = ZerkaloWorld::new(root_file, overrides.clone(), sys_inputs, extra_root)?;
    let (doc, _warnings) = finish::<PagedDocument>(&world, typst::compile(&world))?;
    pdf_bytes_with(&doc, kind)
}

/// Marks a compile as HTML-bound, so templates can lay out without `place`
/// (the hanging `#rubric` mark).
fn html_inputs(sys_inputs: &HashMap<String, String>) -> HashMap<String, String> {
    let mut inputs = sys_inputs.clone();
    inputs.insert("zerkalo-html".to_string(), "true".to_string());
    inputs
}

/// Compile `root_file` in-process to a standalone HTML string — no pandoc.
///
/// Typst's own HTML export (`typst_html`) is registered into the same
/// `Library` every other compile already builds (see `build_library`), so
/// this reuses `ZerkaloWorld` exactly like the PDF path: same bib
/// sanitizing, same root-widening for an external bibliography. The
/// upstream compiler treats HTML export as still under active development
/// (it attaches a warning to every compile saying so) — discarded here
/// rather than surfaced, the same way `compile_document`'s callers already
/// discard warnings for a one-shot export rather than reformatting the
/// live-preview error panel around them.
pub fn compile_to_html(
    root_file: &Path,
    overrides: &HashMap<PathBuf, String>,
    sys_inputs: &HashMap<String, String>,
    extra_root: Option<&Path>,
) -> Result<String, String> {
    let sys_inputs = &html_inputs(sys_inputs);
    let world = ZerkaloWorld::new(root_file, overrides.clone(), sys_inputs, extra_root)?;
    let (doc, _warnings) = finish::<typst_html::HtmlDocument>(&world, typst::compile(&world))?;
    typst_html::html(&doc, &typst_html::HtmlOptions { pretty: true })
        .map_err(|errors| format_diagnostics(&world, &errors))
}

/// The HTML compile behind the Word export (`docx_export`): export mode on (see
/// `EXPORT_RULES`, `export_package_shim`) and no pretty-printing, so no whitespace is
/// added between inline elements.
pub fn compile_to_html_for_export(
    root_file: &Path,
    overrides: &HashMap<PathBuf, String>,
    sys_inputs: &HashMap<String, String>,
    extra_root: Option<&Path>,
) -> Result<String, String> {
    let sys_inputs = &html_inputs(sys_inputs);
    let world =
        ZerkaloWorld::with_mode(root_file, overrides.clone(), sys_inputs, extra_root, true)?;
    let (doc, _warnings) = finish::<typst_html::HtmlDocument>(&world, typst::compile(&world))?;
    typst_html::html(&doc, &typst_html::HtmlOptions { pretty: false })
        .map_err(|errors| format_diagnostics(&world, &errors))
}

/// Serialise an already-laid-out document to PDF.
///
/// Printing needs this separately from `compile_to_pdf_bytes`: it compiles once
/// and uses the result twice — the PDF goes to the print portal, and the
/// document itself stays around to raster-render pages if no portal is there.
pub fn pdf_bytes_from_document(doc: &PagedDocument) -> Result<Vec<u8>, String> {
    pdf_bytes_with(doc, PdfKind::Plain)
}

fn pdf_bytes_with(doc: &PagedDocument, kind: PdfKind) -> Result<Vec<u8>, String> {
    let standards =
        typst_pdf::PdfStandards::new(&kind.standards()).map_err(|e| e.message().to_string())?;
    // PDF/A needs a creation date; the document's own `set document(date:)` wins.
    let timestamp = {
        use chrono::{Datelike, Offset, Timelike};
        let now = chrono::Local::now();
        typst::foundations::Datetime::from_ymd_hms(
            now.year(),
            now.month() as u8,
            now.day() as u8,
            now.hour() as u8,
            now.minute() as u8,
            now.second() as u8,
        )
        .and_then(|dt| {
            typst_pdf::Timestamp::new_local(dt, now.offset().fix().local_minus_utc() / 60)
        })
    };
    let options = typst_pdf::PdfOptions {
        creator: typst::foundations::Smart::Custom(Some("Zerkalo".into())),
        standards,
        timestamp,
        ..Default::default()
    };
    typst_pdf::pdf(doc, &options).map_err(|errors| {
        let mut lines: Vec<String> = errors.iter().map(|e| e.message.to_string()).collect();
        lines.dedup();
        if kind != PdfKind::Plain && lines.iter().any(|l| l.to_lowercase().contains("title")) {
            lines.push(
                "An accessible PDF needs a title. Add #set document(title: \"…\") near the \
                 top of the document, or apply a template again, which adds one."
                    .into(),
            );
        }
        lines.join("\n")
    })
}

/// One rendered page as straight (non-premultiplied) RGBA8, ready to hand to
/// `GdkPixbuf` without a decode step.
#[derive(Clone)]
pub struct RenderedPage {
    pub width: u32,
    pub height: u32,
    /// Shared, so a page that didn't change between two compiles is handed to
    /// the preview again without being drawn or copied a second time.
    pub rgba: std::sync::Arc<[u8]>,
}

/// Compile `root_file` and hand back the laid-out document itself.
///
/// Printing needs this rather than a finished PDF or a page bitmap: the print
/// dialog decides the resolution and which pages are wanted, and neither is
/// known until after the user has answered it. Holding the document lets each
/// page be rendered on demand, at the printer's resolution, one at a time.
pub fn compile_document(
    root_file: &Path,
    overrides: &HashMap<PathBuf, String>,
    sys_inputs: &HashMap<String, String>,
    extra_root: Option<&Path>,
) -> Result<PagedDocument, String> {
    let world = ZerkaloWorld::new(root_file, overrides.clone(), sys_inputs, extra_root)?;
    finish::<PagedDocument>(&world, typst::compile(&world)).map(|(doc, _warnings)| doc)
}

/// Render a single already-laid-out page to straight RGBA8.
pub fn render_page_rgba(page: &typst_layout::Page, pixel_per_pt: f32) -> RenderedPage {
    let pixmap = typst_render::render(
        page,
        &typst_render::RenderOptions {
            pixel_per_pt: Scalar::new(pixel_per_pt as f64),
            render_bleed: false,
        },
    );
    let mut rgba = Vec::with_capacity(pixmap.pixels().len() * 4);
    for px in pixmap.pixels() {
        let c = px.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    RenderedPage {
        width: pixmap.width(),
        height: pixmap.height(),
        rgba: rgba.into(),
    }
}

/// The size `render_page_rgba` will give `page` at `pixel_per_pt`, worked out
/// without drawing it, so the preview can lay out every page of a long
/// document while drawing only the ones on screen.
pub fn page_pixel_size(page: &typst_layout::Page, pixel_per_pt: f32) -> (u32, u32) {
    let size = page.frame.size();
    let px = |pt: f32| (pixel_per_pt * pt).round().max(1.0) as u32;
    (px(size.x.to_pt() as f32), px(size.y.to_pt() as f32))
}

/// How many bytes of drawn pages `preview_page` keeps for reuse. Typing on
/// page 40 of a thesis changes one or two pages, so a page scrolled back to,
/// or redrawn after the next compile, usually comes from here. The limit is
/// what keeps a long document from holding every page as a picture: at the
/// preview's resolution a letter page is about 7.5 MB, so a 150-page thesis
/// drawn whole was over a gigabyte.
const PREVIEW_CACHE_BYTES: usize = 160 * 1024 * 1024;

/// Drawn pages by the page's content hash and the resolution, newest last.
static PREVIEW_PAGES: Mutex<VecDeque<((u128, u32), RenderedPage)>> = Mutex::new(VecDeque::new());

/// Draw one page for the live preview, reusing an identical page drawn
/// before when there is one.
pub fn preview_page(page: &typst_layout::Page, pixel_per_pt: f32) -> RenderedPage {
    let key = (typst::utils::hash128(page), pixel_per_pt.to_bits());
    {
        let mut cache = poisoned_lock(&PREVIEW_PAGES);
        if let Some(i) = cache.iter().position(|(k, _)| *k == key) {
            let hit = cache.remove(i).expect("index from position");
            let page = hit.1.clone();
            cache.push_back(hit);
            return page;
        }
    }
    let drawn = render_page_rgba(page, pixel_per_pt);
    let mut cache = poisoned_lock(&PREVIEW_PAGES);
    cache.push_back((key, drawn.clone()));
    let mut total: usize = cache.iter().map(|(_, p)| p.rgba.len()).sum();
    while total > PREVIEW_CACHE_BYTES && cache.len() > 1 {
        if let Some((_, old)) = cache.pop_front() {
            total -= old.rgba.len();
        }
    }
    drawn
}

/// Draw every page of the document for the live preview, reusing pages that
/// haven't changed since the last compile. Typing on page 40 of a thesis
/// changes one or two pages, so the rest come back from the cache instead of
/// being drawn again. Afterwards the cache holds exactly this document's
/// pages, whatever their size: the pixels are shared with the preview's own
/// copy, so keeping them costs next to nothing extra. Returns `None` if
/// `cancel` is set partway through, leaving the cache as it was.
pub fn preview_document(
    pages: &[typst_layout::Page],
    pixel_per_pt: f32,
    cancel: &std::sync::atomic::AtomicBool,
) -> Option<Vec<RenderedPage>> {
    let mut previous: HashMap<(u128, u32), RenderedPage> =
        poisoned_lock(&PREVIEW_PAGES).iter().cloned().collect();
    let mut kept: HashMap<(u128, u32), RenderedPage> = HashMap::with_capacity(pages.len());
    let mut drawn = Vec::with_capacity(pages.len());
    for page in pages {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return None;
        }
        let key = (typst::utils::hash128(page), pixel_per_pt.to_bits());
        let r = match kept.get(&key) {
            Some(r) => r.clone(),
            None => previous
                .remove(&key)
                .unwrap_or_else(|| render_page_rgba(page, pixel_per_pt)),
        };
        kept.insert(key, r.clone());
        drawn.push(r);
    }
    *poisoned_lock(&PREVIEW_PAGES) = kept.into_iter().collect();
    Some(drawn)
}

/// Compile `root_file` for the preview without drawing any page: the laid-out
/// document, for drawing the pages on screen and for click ↔ source mapping,
/// and the compile's warnings in the same text format errors use.
pub fn compile_for_preview(
    root_file: &Path,
    overrides: &HashMap<PathBuf, String>,
    sys_inputs: &HashMap<String, String>,
    extra_root: Option<&Path>,
) -> Result<(String, SyncMap), String> {
    let world = ZerkaloWorld::new(root_file, overrides.clone(), sys_inputs, extra_root)?;
    let (doc, warnings) = finish::<PagedDocument>(&world, typst::compile(&world))?;
    Ok((
        warnings,
        SyncMap {
            world,
            doc,
            text: std::cell::OnceCell::new(),
        },
    ))
}

/// Compile `root_file` and return every page as raw RGBA pixels.
///
/// The live preview draws only the pages on screen (`compile_for_preview`
/// and `preview_page`); this draws them all, for tests and tools that want
/// the whole document as pictures.
#[cfg(test)]
pub fn compile_to_rgba_pages(
    root_file: &Path,
    pixel_per_pt: f32,
    overrides: &HashMap<PathBuf, String>,
    sys_inputs: &HashMap<String, String>,
    extra_root: Option<&Path>,
) -> Result<(Vec<RenderedPage>, String, SyncMap), String> {
    let (warnings, sync) = compile_for_preview(root_file, overrides, sys_inputs, extra_root)?;
    let pages = sync
        .pages()
        .iter()
        .map(|page| render_page_rgba(page, pixel_per_pt))
        .collect();
    Ok((pages, warnings, sync))
}

// ── Preview ↔ source sync ────────────────────────────────────────────────────

impl typst_ide::IdeWorld for ZerkaloWorld {
    fn upcast(&self) -> &dyn TypstWorld {
        self
    }
}

/// A compiled document together with the World it was compiled from, kept by
/// the preview so a click on a page can be traced to the exact source position
/// and a source position to the exact spot on a page — through the spans Typst
/// itself records, rather than by matching text extracted from the PDF. The
/// World holds the very text that was compiled, so offsets agree with the
/// document even if the editor has changed since.
pub struct SyncMap {
    world: ZerkaloWorld,
    doc: PagedDocument,
    text: std::cell::OnceCell<crate::preview_text::TextLayer>,
}

impl SyncMap {
    /// The laid-out pages, for drawing the ones on screen.
    pub fn pages(&self) -> &[typst_layout::Page] {
        self.doc.pages()
    }

    /// The page text for selecting and copying, read from the document on first use.
    pub fn text_layer(&self) -> &crate::preview_text::TextLayer {
        self.text
            .get_or_init(|| crate::preview_text::TextLayer::extract(&self.doc))
    }

    /// How the pages split into title, contents, body, bibliography and
    /// appendices, with the page limit `root` sets for itself, if any.
    pub fn page_parts(&self, root: &Path) -> crate::page_parts::PageParts {
        let source = self.source_for_path(root);
        let text = source.as_ref().map(|s| s.text());
        let title_end = text
            .and_then(crate::page_parts::generated_title_end)
            .and_then(|byte| {
                let t = text?;
                let chars = t.get(..byte)?.chars().count();
                self.page_point_for(root, chars).map(|(page, _, _)| page)
            });
        let mut parts = crate::page_parts::analyze(&self.doc, title_end);
        parts.own_limit = text.and_then(crate::page_parts::parse_limit_comment);
        parts
    }

    /// The source file and character offset behind the point `(x_pt, y_pt)`
    /// on page `page` (0-based), if something there came from source.
    ///
    /// A click only registers on a glyph's own box, so one landing in the
    /// gap between two words or two lines would find nothing; nearby points
    /// are tried too, nearest first.
    pub fn source_at(&self, page: usize, x_pt: f64, y_pt: f64) -> Option<(PathBuf, usize)> {
        const NUDGES: [(f64, f64); 9] = [
            (0.0, 0.0),
            (0.0, -3.0),
            (0.0, 3.0),
            (-3.0, 0.0),
            (3.0, 0.0),
            (0.0, -6.0),
            (0.0, 6.0),
            (-6.0, -3.0),
            (6.0, -3.0),
        ];
        let page = std::num::NonZeroUsize::new(page + 1)?;
        NUDGES
            .iter()
            .find_map(|(dx, dy)| self.source_exactly_at(page, x_pt + dx, y_pt + dy))
    }

    fn source_exactly_at(
        &self,
        page: std::num::NonZeroUsize,
        x_pt: f64,
        y_pt: f64,
    ) -> Option<(PathBuf, usize)> {
        let position = typst::introspection::PagedPosition {
            page,
            point: Point::new(Abs::pt(x_pt), Abs::pt(y_pt)),
        };
        let typst_ide::Jump::File(id, byte) =
            typst_ide::jump_from_click(&self.world, &self.doc, &position)?
        else {
            return None;
        };
        // Text a package or the citation wrapper produced isn't the user's to
        // edit; opening those files in the editor would just be confusing.
        let is_wrapper = id.vpath().get_without_slash().ends_with(WRAPPER_NAME);
        if matches!(id.root(), VirtualRoot::Package(_)) || is_wrapper {
            return None;
        }
        let source = TypstWorld::source(&self.world, id).ok()?;
        let char_offset = source.text().get(..byte)?.chars().count();
        Some((self.world.resolve(id).ok()?, char_offset))
    }

    /// Where the source at `char_offset` in `path` ended up: page (0-based)
    /// and point on it, in pt.
    ///
    /// Typst's own `jump_from_cursor` only resolves a cursor sitting on plain
    /// text; on markup or code (`#lorem(30)`, `*bold*`, a heading marker) it
    /// finds nothing. This also tries each enclosing syntax node — a function
    /// call's output carries the call's span — and, for a cursor between
    /// paragraphs, the next few leaves after it.
    pub fn page_point_for(&self, path: &Path, char_offset: usize) -> Option<(usize, f64, f64)> {
        let source = self.source_for_path(path)?;
        let text = source.text();
        let byte = text
            .char_indices()
            .nth(char_offset)
            .map_or(text.len(), |(b, _)| b);
        let root = LinkedNode::new(source.root());
        let mut leaf = root
            .leaf_at(byte, Side::Before)
            .or_else(|| root.leaf_at(byte, Side::After));
        for _ in 0..50 {
            let current = leaf?;
            let mut node = Some(current.clone());
            while let Some(n) = node.filter(|n| n.parent().is_some()) {
                if let Some(found) = self.find_span(n.span()) {
                    return Some(found);
                }
                node = n.parent().cloned();
            }
            leaf = current.next_leaf();
        }
        None
    }

    fn find_span(&self, span: Span) -> Option<(usize, f64, f64)> {
        if span.is_detached() {
            return None;
        }
        self.doc.pages().iter().enumerate().find_map(|(i, page)| {
            find_in_frame(&page.frame, span).map(|p| (i, p.x.to_pt(), p.y.to_pt()))
        })
    }

    fn source_for_path(&self, path: &Path) -> Option<Source> {
        let canon = |p: PathBuf| std::fs::canonicalize(&p).unwrap_or(p);
        let want = canon(path.to_path_buf());
        let ids: Vec<FileId> = poisoned_lock(&self.world.source_cache)
            .keys()
            .copied()
            .collect();
        let id = ids
            .into_iter()
            .find(|id| self.world.resolve(*id).ok().map(canon).as_ref() == Some(&want))?;
        TypstWorld::source(&self.world, id).ok()
    }
}

/// Same search as `typst_ide`'s private `find_in_frame`: the first glyph
/// produced by `span`, with group transforms applied.
fn find_in_frame(frame: &Frame, span: Span) -> Option<Point> {
    for &(mut pos, ref item) in frame.items() {
        if let FrameItem::Group(group) = item {
            if let Some(point) = find_in_frame(&group.frame, span) {
                return Some(pos + point.transform(group.transform));
            }
        }
        if let FrameItem::Text(text) = item {
            for glyph in &text.glyphs {
                if glyph.span.0 == span {
                    return Some(pos);
                }
                pos.x += glyph.x_advance.at(text.size);
            }
        }
    }
    None
}

/// Compile `root_file` in-process and return PNG bytes for each page.
/// `pixel_per_pt` controls render resolution (2.0 ≈ 144 dpi).
pub fn compile_to_png_bytes(
    root_file: &Path,
    pixel_per_pt: f32,
    overrides: &HashMap<PathBuf, String>,
    sys_inputs: &HashMap<String, String>,
    extra_root: Option<&Path>,
) -> Result<Vec<Vec<u8>>, String> {
    let world = ZerkaloWorld::new(root_file, overrides.clone(), sys_inputs, extra_root)?;
    let (doc, _warnings) = finish::<PagedDocument>(&world, typst::compile(&world))?;
    let mut pages = Vec::with_capacity(doc.pages().len());
    for page in doc.pages() {
        let pixmap = typst_render::render(
            page,
            &typst_render::RenderOptions {
                pixel_per_pt: Scalar::new(pixel_per_pt as f64),
                render_bleed: false,
            },
        );
        let png_bytes = pixmap
            .encode_png()
            .map_err(|e| format!("PNG encode error: {e}"))?;
        pages.push(png_bytes);
    }
    Ok(pages)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_temp_typ(content: &str) -> std::path::PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // A folder of its own: a stray bibliography beside it would be found.
        let dir = std::path::PathBuf::from(format!(
            "/tmp/zerkalo_test_compile_{}_{}",
            std::process::id(),
            n
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("main.typ");
        std::fs::write(&path, content).unwrap();
        path
    }

    fn compiled_text_of(path: &Path) -> String {
        let (_, _, sync) =
            compile_to_rgba_pages(path, 0.1, &Default::default(), &Default::default(), None)
                .unwrap();
        let layer = sync.text_layer();
        let (a, b) = layer.everything().unwrap();
        layer.text_between(a, b)
    }

    #[test]
    fn each_kind_of_pdf_meets_its_standard() {
        let dir = std::env::temp_dir().join(format!("zk_pdfkind_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("main.typ");
        std::fs::write(
            &path,
            "#let doc-title = \"A Study\"\n#let doc-author = \"\"\n\
             #set document(title: doc-title, author: if doc-author == \"\" { () } else { doc-author })\n\
             = Introduction\nSome text.\n",
        )
        .unwrap();
        for kind in PdfKind::ALL {
            let pdf = compile_to_pdf_bytes_as(&path, &HashMap::new(), &HashMap::new(), None, kind)
                .unwrap_or_else(|e| panic!("{kind:?}: {e}"));
            let text = String::from_utf8_lossy(&pdf);
            match kind {
                PdfKind::Plain => assert!(!text.contains("pdfaid:part")),
                PdfKind::Archive => assert!(text.contains("pdfaid:part"), "{kind:?}"),
                PdfKind::Accessible => assert!(text.contains("pdfuaid:part"), "{kind:?}"),
                PdfKind::ArchiveAndAccessible => {
                    assert!(text.contains("pdfaid:part") && text.contains("pdfuaid:part"))
                }
            }
            assert!(text.contains("A Study"), "{kind:?} should carry the title");
        }

        std::fs::write(&path, "= Introduction\nSome text.\n").unwrap();
        let err = compile_to_pdf_bytes_as(
            &path,
            &HashMap::new(),
            &HashMap::new(),
            None,
            PdfKind::Accessible,
        )
        .expect_err("PDF/UA needs a title");
        assert!(err.contains("#set document(title:"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_sbl_document_reads_journals_and_series_the_sbl_way() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("refs.bib"),
            "@article{j, author={Smith, John}, title={The \"Servant\" in Isaiah}, journal={Journal of Biblical Literature}, volume={138}, number={2}, year={2019}, pages={301--320}}\n\
             @book{w, author={Watts, John}, title={Isaiah}, series={Word Biblical Commentary}, number={24}, publisher={Nelson}, address={Nashville}, year={2005}}\n",
        )
        .unwrap();
        let doc = dir.path().join("main.typ");
        std::fs::write(
            &doc,
            "// @zerkalo-style: sbl\nText.#footnote[See @j[305]; cf. @w[12].]\n\n#bibliography(\"refs.bib\", style: \"turabian-fullnote-8\")\n",
        )
        .unwrap();
        let text = compiled_text_of(&doc);
        assert!(text.contains("JBL 138 (2019)"), "{text}");
        assert!(text.contains("WBC 24"), "{text}");
        assert!(text.contains("\u{2018}Servant\u{2019}"), "{text}");
        assert!(text.contains("See John Smith"), "{text}");
    }

    #[test]
    fn a_date_added_in_kartoteka_reaches_the_document_before_library_yml_is_rewritten() {
        let vault = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(vault.path().join("entries")).unwrap();
        let undated = "smith2020:\n  type: book\n  title: A Book\n  author: Smith, Jane\n";
        std::fs::write(vault.path().join("library.yml"), undated).unwrap();
        std::fs::write(
            vault.path().join("entries/smith2020.yml"),
            format!("{undated}  date: 1987\n"),
        )
        .unwrap();

        let proj = tempfile::tempdir().unwrap();
        let doc = proj.path().join("main.typ");
        let lib = vault.path().join("library.yml");
        let copy = crate::bib_mirror::mirror_path_for(proj.path(), &lib);
        crate::bib_mirror::sync(&lib, &copy).unwrap();
        for named in [lib.to_string_lossy().into_owned(), "references.yaml".into()] {
            std::fs::write(
                &doc,
                format!("@smith2020\n#bibliography(\"{named}\", style: \"apa\")\n"),
            )
            .unwrap();
            let text = compiled_text_of(&doc);
            assert!(text.contains("1987"), "{named}: {text}");
        }
    }

    #[test]
    fn a_changed_zotero_export_reaches_the_document_through_its_copy() {
        let zotero = tempfile::tempdir().unwrap();
        let src = zotero.path().join("My Library.bib");
        std::fs::write(
            &src,
            "@book{smith2020, author={Smith, Jane}, title={A Book}}\n",
        )
        .unwrap();
        let proj = tempfile::tempdir().unwrap();
        let copy = crate::bib_mirror::mirror_path_for(proj.path(), &src);
        crate::bib_mirror::sync(&src, &copy).unwrap();
        let doc = proj.path().join("main.typ");
        std::fs::write(
            &doc,
            "@smith2020\n#bibliography(\"references.bib\", style: \"apa\")\n",
        )
        .unwrap();
        assert!(compiled_text_of(&doc).contains("n.d."));

        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(
            &src,
            "@book{smith2020, author={Smith, Jane}, title={A Book}, date={1987}}\n",
        )
        .unwrap();
        let text = compiled_text_of(&doc);
        assert!(text.contains("1987"), "{text}");
    }

    #[test]
    fn served_bib_returns_the_same_result_for_an_unchanged_file() {
        let path = std::env::temp_dir().join(format!(
            "zerkalo_bib_cache_test_a_{}.bib",
            std::process::id()
        ));
        std::fs::write(
            &path,
            "@article{key,\n  title = {T},\n  year = {Winter 2001},\n}\n",
        )
        .unwrap();
        let first = served_bib(&path);
        let second = served_bib(&path);
        assert_eq!(first, second);
        assert!(first.unwrap().contains("year = {2001}"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn served_bib_picks_up_a_changed_file_rather_than_serving_a_stale_fix() {
        let path = std::env::temp_dir().join(format!(
            "zerkalo_bib_cache_test_b_{}.bib",
            std::process::id()
        ));
        std::fs::write(
            &path,
            "@article{key,\n  title = {T},\n  year = {Winter 2001},\n}\n",
        )
        .unwrap();
        let first = served_bib(&path);
        assert!(first.is_some(), "the malformed date should have been fixed");

        // Ensure a distinct mtime even on filesystems with coarse resolution.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(
            &path,
            "@article{key,\n  title = {T},\n  year = {2001},\n}\n",
        )
        .unwrap();
        let second = served_bib(&path);
        assert!(
            second.is_none(),
            "the now-clean file needs no fix, and must not reuse the stale cached one: {second:?}"
        );

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn served_bib_returns_none_for_a_missing_file() {
        let path = std::env::temp_dir().join(format!(
            "zerkalo_bib_cache_test_missing_{}.bib",
            std::process::id()
        ));
        assert!(served_bib(&path).is_none());
    }

    /// Reproduces the reported bug directly: a bibliography source outside
    /// the project directory (e.g. a Kartoteka vault, which is meant to be
    /// shared across projects rather than living inside any one of them) is
    /// unreachable without `extra_root` — Typst treats the leading `/` in a
    /// path argument as rooted at the World's root, not the real filesystem,
    /// so it silently resolves to `<project>/<the external path>` instead of
    /// the real location, and the compile fails with "file not found"
    /// naming that wrong, doubled path.
    #[test]
    fn an_external_bib_path_in_the_documents_own_bibliography_call_resolves_without_extra_root() {
        // A hand-typed or hand-pasted #bibliography(...) line pointing outside
        // the project is never reflected in Config::bib_path (nothing keeps
        // them in sync) — so extra_root alone can't catch this case. The
        // compiler scans the document's own bibliography() call as a second,
        // independent signal for widening; this must work even without
        // extra_root at all.
        let doc_dir =
            std::env::temp_dir().join(format!("zerkalo_root_test_doc_{}", std::process::id()));
        let vault_dir =
            std::env::temp_dir().join(format!("zerkalo_root_test_vault_{}", std::process::id()));
        std::fs::create_dir_all(&doc_dir).unwrap();
        std::fs::create_dir_all(&vault_dir).unwrap();
        std::fs::write(
            vault_dir.join("library.yml"),
            "smith2020:\n  type: article\n  title: T\n  author: J\n  date: 2020\n",
        )
        .unwrap();

        let doc_path = doc_dir.join("main.typ");
        std::fs::write(
            &doc_path,
            format!(
                "#bibliography(\"{}\")\n\nSee @smith2020.\n",
                vault_dir.join("library.yml").display()
            ),
        )
        .unwrap();

        let result = compile_to_pdf_bytes(&doc_path, &HashMap::new(), &HashMap::new(), None);
        assert!(
            result.is_ok(),
            "the document's own bibliography() line should be enough to widen: {:?}",
            result.err()
        );

        let _ = std::fs::remove_dir_all(&doc_dir);
        let _ = std::fs::remove_dir_all(&vault_dir);
    }

    const SMITH_YML: &str =
        "smith2020:\n  type: article\n  title: Hidden Title\n  author: Smith, Jane\n  date: 2020\n";

    #[test]
    fn a_commented_out_bibliography_still_cites_from_the_configured_vault() {
        // The reported case: commenting out the #bibliography line, to drop
        // the reference list, failed the whole compile because the document
        // still cites.
        let base = tempfile::tempdir().unwrap();
        let (work, vault) = (base.path().join("work"), base.path().join("Kartoteka"));
        std::fs::create_dir_all(&work).unwrap();
        std::fs::create_dir_all(vault.join("entries")).unwrap();
        std::fs::write(vault.join("library.yml"), SMITH_YML).unwrap();
        let doc = work.join("main.typ");
        std::fs::write(
            &doc,
            "See @smith2020.\n\n// #bibliography(\"citations.bib\", style: \"chicago-notes\")\n",
        )
        .unwrap();

        let html = compile_to_html(&doc, &HashMap::new(), &HashMap::new(), Some(&vault))
            .expect("compiles against the vault with the line commented out");
        assert!(
            html.contains("Hidden Title"),
            "the style's footnote cites it: {html}"
        );
        assert!(
            html.contains("hidden"),
            "the reference list is hidden: {html}"
        );
        assert!(compile_to_pdf_bytes(&doc, &HashMap::new(), &HashMap::new(), Some(&vault)).is_ok());
    }

    #[test]
    fn a_commented_out_bibliography_prefers_the_file_it_names() {
        // Cal's case: the sources live in citations.bib, not the vault.
        let base = tempfile::tempdir().unwrap();
        let (work, vault) = (base.path().join("work"), base.path().join("Kartoteka"));
        std::fs::create_dir_all(&work).unwrap();
        std::fs::create_dir_all(vault.join("entries")).unwrap();
        std::fs::write(
            vault.join("library.yml"),
            "other2021:\n  type: book\n  title: O\n",
        )
        .unwrap();
        std::fs::write(work.join("citations.yml"), SMITH_YML).unwrap();
        let doc = work.join("main.typ");
        std::fs::write(
            &doc,
            "See @smith2020.\n// #bibliography(\"citations.yml\", style: \"chicago-notes\")\n",
        )
        .unwrap();
        let result = compile_to_pdf_bytes(&doc, &HashMap::new(), &HashMap::new(), Some(&vault));
        assert!(result.is_ok(), "{:?}", result.err());
    }

    #[test]
    fn a_document_without_a_bibliography_line_cites_from_one_in_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("refs.yml"), SMITH_YML).unwrap();
        let doc = dir.path().join("main.typ");
        std::fs::write(&doc, "See @smith2020.\n").unwrap();
        let result = compile_to_pdf_bytes(&doc, &HashMap::new(), &HashMap::new(), None);
        assert!(result.is_ok(), "{:?}", result.err());
    }

    #[test]
    fn a_live_bibliography_call_is_never_doubled() {
        assert!(has_live_bibliography_call("#bibliography(\"a.bib\")"));
        assert!(has_live_bibliography_call("#{ bibliography(\"a.bib\") }"));
        assert!(!has_live_bibliography_call("// #bibliography(\"a.bib\")"));
        assert!(!has_live_bibliography_call("#show bibliography: none"));
        assert_eq!(
            commented_bibliography_style("x\n  //  #bibliography(\"a.bib\", style: \"apa\")\n"),
            Some("apa")
        );
        assert_eq!(
            commented_bibliography_style("#bibliography(\"a.bib\", style: \"apa\")"),
            None
        );
    }

    #[test]
    fn an_external_bib_path_in_an_included_file_resolves() {
        // The reported case: the #bibliography line (absolute path, with a
        // space in it) lives in an included chapter, not the compile root.
        let base = std::env::temp_dir().join(format!("zk_incl_bib_{}", std::process::id()));
        let doc_dir = base.join("work");
        let vault_dir = base.join("kartoteka").join("My Library");
        std::fs::create_dir_all(&doc_dir).unwrap();
        std::fs::create_dir_all(&vault_dir).unwrap();
        std::fs::write(
            vault_dir.join("library.yml"),
            "smith2020:\n  type: article\n  title: T\n  author: J\n  date: 2020\n",
        )
        .unwrap();
        let main = doc_dir.join("main.typ");
        std::fs::write(&main, "See @smith2020.\n#include \"ch.typ\"\n").unwrap();
        std::fs::write(
            doc_dir.join("ch.typ"),
            format!(
                "#bibliography(\"{}\", style: \"chicago-author-date\", title: \"References\")\n",
                vault_dir.join("library.yml").display()
            ),
        )
        .unwrap();
        let result = compile_to_pdf_bytes(&main, &HashMap::new(), &HashMap::new(), None);
        let _ = std::fs::remove_dir_all(&base);
        assert!(result.is_ok(), "{:?}", result.err());
    }

    #[test]
    fn a_relative_bibliography_path_in_the_document_does_not_trigger_widening() {
        // Only an absolute path in the document's own bibliography() call is a
        // signal to widen — a bare relative filename ("refs.bib") is already
        // correctly project-relative and needs no special handling.
        let doc_dir =
            std::env::temp_dir().join(format!("zerkalo_root_test_doc4_{}", std::process::id()));
        std::fs::create_dir_all(&doc_dir).unwrap();
        std::fs::write(
            doc_dir.join("refs.bib"),
            "@article{smith2020,\n  author = {J},\n  title = {T},\n  year = {2020},\n}\n",
        )
        .unwrap();
        let doc_path = doc_dir.join("main.typ");
        std::fs::write(
            &doc_path,
            "#bibliography(\"refs.bib\")\n\nSee @smith2020.\n",
        )
        .unwrap();

        let result = compile_to_pdf_bytes(&doc_path, &HashMap::new(), &HashMap::new(), None);
        assert!(
            result.is_ok(),
            "relative bib path should compile normally: {:?}",
            result.err()
        );

        let _ = std::fs::remove_dir_all(&doc_dir);
    }

    /// End-to-end proof of the leniency fix: a document referencing a .bib
    /// file with a malformed date (the exact Zotero/BetterBibTeX export
    /// shape reported live — `year = {Winter/Spring 2001}`) compiles and
    /// resolves the citation, instead of every citation in the document
    /// failing as "label does not exist" because the whole bibliography
    /// failed to parse over one bad entry. `bib_sanitize`'s own tests cover
    /// the sanitizer in isolation; this proves it's actually wired in.
    #[test]
    fn a_document_with_a_malformed_bib_date_still_compiles_and_resolves_the_citation() {
        let doc_dir =
            std::env::temp_dir().join(format!("zerkalo_lenient_bib_test_{}", std::process::id()));
        std::fs::create_dir_all(&doc_dir).unwrap();
        std::fs::write(
            doc_dir.join("refs.bib"),
            "@article{goodEntry2020,\n  title = {A Fine Book},\n  author = {Author, Some},\n  year = {2020},\n}\n\n\
             @article{barkenPlaceCallHome2013,\n  title = {Place to Call Home},\n  author = {Barken, Someone},\n  year = {Winter/Spring 2001},\n}\n",
        ).unwrap();
        let doc_path = doc_dir.join("main.typ");
        std::fs::write(
            &doc_path,
            "#bibliography(\"refs.bib\")\n\n= Title\n\nSee @goodEntry2020 and @barkenPlaceCallHome2013.\n",
        ).unwrap();

        let result = compile_to_pdf_bytes(&doc_path, &HashMap::new(), &HashMap::new(), None);
        assert!(
            result.is_ok(),
            "malformed bib date should not break the whole file: {:?}",
            result.err()
        );
        assert!(result.unwrap().starts_with(b"%PDF-"));

        let _ = std::fs::remove_dir_all(&doc_dir);
    }

    /// hayagriva ignores biblatex's `subtitle`; Zerkalo folds it into the
    /// title so the printed bibliography keeps it.
    #[test]
    fn a_bib_subtitle_reaches_the_printed_bibliography() {
        let doc_dir =
            std::env::temp_dir().join(format!("zerkalo_subtitle_test_{}", std::process::id()));
        std::fs::create_dir_all(&doc_dir).unwrap();
        std::fs::write(
            doc_dir.join("refs.bib"),
            "@book{barth1975,\n  title = {Church Dogmatics},\n  subtitle = {The Doctrine of the Word of God},\n  author = {Barth, Karl},\n  year = {1975},\n}\n",
        )
        .unwrap();
        let doc_path = doc_dir.join("main.typ");
        std::fs::write(
            &doc_path,
            "See @barth1975.\n\n#bibliography(\"refs.bib\")\n",
        )
        .unwrap();
        let html =
            compile_to_html(&doc_path, &HashMap::new(), &HashMap::new(), None).expect("compiles");
        assert!(
            html.contains("The Doctrine of the Word of God"),
            "the subtitle is printed: {html}"
        );
        let _ = std::fs::remove_dir_all(&doc_dir);
    }

    /// The fix: passing the external bib path as `extra_root` widens the
    /// World's root to `/`, so the same document as above compiles and
    /// actually resolves the citation.
    #[test]
    fn an_external_bib_path_resolves_when_passed_as_extra_root() {
        let doc_dir =
            std::env::temp_dir().join(format!("zerkalo_root_test_doc2_{}", std::process::id()));
        let vault_dir =
            std::env::temp_dir().join(format!("zerkalo_root_test_vault2_{}", std::process::id()));
        std::fs::create_dir_all(&doc_dir).unwrap();
        std::fs::create_dir_all(&vault_dir).unwrap();
        let lib_path = vault_dir.join("library.yml");
        std::fs::write(
            &lib_path,
            "smith2020:\n  type: article\n  title: T\n  author: J\n  date: 2020\n",
        )
        .unwrap();

        let doc_path = doc_dir.join("main.typ");
        std::fs::write(
            &doc_path,
            format!(
                "#bibliography(\"{}\")\n\nSee @smith2020.\n",
                lib_path.display()
            ),
        )
        .unwrap();

        let result =
            compile_to_pdf_bytes(&doc_path, &HashMap::new(), &HashMap::new(), Some(&lib_path));
        assert!(
            result.is_ok(),
            "external path should resolve with extra_root: {:?}",
            result.err()
        );
        assert!(result.unwrap().starts_with(b"%PDF-"));

        let _ = std::fs::remove_dir_all(&doc_dir);
        let _ = std::fs::remove_dir_all(&vault_dir);
    }

    /// A bib path already inside the project needs no widening — this just
    /// locks in that the common case is unaffected by the new parameter.
    #[test]
    fn a_bib_path_already_inside_the_project_compiles_without_widening() {
        let doc_dir =
            std::env::temp_dir().join(format!("zerkalo_root_test_doc3_{}", std::process::id()));
        std::fs::create_dir_all(&doc_dir).unwrap();
        let bib_path = doc_dir.join("refs.bib");
        std::fs::write(
            &bib_path,
            "@article{smith2020,\n  author = {J},\n  title = {T},\n  year = {2020},\n}\n",
        )
        .unwrap();

        let doc_path = doc_dir.join("main.typ");
        std::fs::write(
            &doc_path,
            "#bibliography(\"refs.bib\")\n\nSee @smith2020.\n",
        )
        .unwrap();

        let result =
            compile_to_pdf_bytes(&doc_path, &HashMap::new(), &HashMap::new(), Some(&bib_path));
        assert!(
            result.is_ok(),
            "bib already inside the project should compile: {:?}",
            result.err()
        );

        let _ = std::fs::remove_dir_all(&doc_dir);
    }

    #[test]
    fn compile_to_html_produces_a_standalone_document() {
        let path = write_temp_typ("= Title\n\nA paragraph with *bold* text.\n");
        let html = compile_to_html(&path, &HashMap::new(), &HashMap::new(), None)
            .expect("trivial doc should compile to html");
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("<h2>Title</h2>"), "got: {html}");
        assert!(html.contains("<strong>bold</strong>"), "got: {html}");
    }

    #[test]
    fn compile_to_html_embeds_images_as_data_uris() {
        // A standalone export can't rely on a sibling file surviving being
        // copied/emailed/pasted elsewhere — unlike pandoc's HTML output,
        // which writes loose image files needing --extract-media, Typst's
        // own HTML export inlines them.
        let dir =
            std::env::temp_dir().join(format!("zerkalo_html_img_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("dot.svg"),
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><circle cx="5" cy="5" r="4"/></svg>"#,
        )
        .unwrap();
        let doc_path = dir.join("main.typ");
        std::fs::write(&doc_path, "#image(\"dot.svg\")\n").unwrap();

        let html = compile_to_html(&doc_path, &HashMap::new(), &HashMap::new(), None)
            .expect("doc with an image should compile to html");
        assert!(html.contains("data:image/svg+xml;base64,"), "got: {html}");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn compile_to_html_reports_errors_the_same_way_as_pdf() {
        let path = write_temp_typ("#no-such-function()\n");
        let err = compile_to_html(&path, &HashMap::new(), &HashMap::new(), None)
            .expect_err("undefined function should fail to compile");
        assert!(
            err.contains(" --> "),
            "should carry a source location, got:\n{err}"
        );
    }

    #[test]
    fn compile_trivial_document_to_pdf() {
        let path = write_temp_typ("Hello, world!");
        let result = compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None);
        assert!(
            result.is_ok(),
            "trivial doc should compile: {:?}",
            result.err()
        );
        let bytes = result.unwrap();
        assert!(bytes.starts_with(b"%PDF-"), "output should be valid PDF");
    }

    #[test]
    fn an_error_reports_the_line_it_is_actually_on() {
        // Every diagnostic used to come back pointing at line 1. `Span::range()`
        // only resolves *raw range* spans; the spans Typst attaches to real
        // syntax nodes are numbered, and for those it returns None — so no
        // location was ever emitted and the UI's fallback pinned everything to
        // line 1. Typst's own WorldExt::range covers both cases.
        let path = write_temp_typ("= Title\n\nSome text.\n\n#no-such-function()\n");
        let err = compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None)
            .expect_err("undefined function should fail to compile");
        assert!(
            err.contains(" --> "),
            "diagnostic should carry a source location, got:\n{err}"
        );
        let loc = err.lines().find(|l| l.trim().starts_with("-->")).unwrap();
        assert!(
            loc.contains(":5:"),
            "error is on line 5, but the location says: {loc}"
        );
    }

    #[test]
    fn an_error_inside_an_imported_file_points_at_that_file() {
        let dir =
            std::path::PathBuf::from(format!("/tmp/zerkalo_test_import_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("helper.typ"),
            "#let ok = 1\n\n#undefined-thing()\n",
        )
        .unwrap();
        let main = dir.join("main.typ");
        std::fs::write(&main, "= Doc\n\n#include \"helper.typ\"\n").unwrap();

        let err = compile_to_pdf_bytes(&main, &HashMap::new(), &HashMap::new(), None)
            .expect_err("error in the included file should fail the compile");
        let loc = err
            .lines()
            .find(|l| l.trim().starts_with("-->"))
            .unwrap_or_else(|| panic!("no location in:\n{err}"));
        assert!(
            loc.contains("helper.typ") && loc.contains(":3:"),
            "should point into helper.typ line 3, got: {loc}"
        );
    }

    #[test]
    fn an_error_inside_a_package_points_at_the_users_own_call() {
        if !package_cache_root().join("preview/showybox/2.0.4").exists() {
            return; // needs the package already cached; never hit the network from a test
        }
        let path = write_temp_typ(
            "#import \"@preview/showybox:2.0.4\": showybox\n\n= Hi\n\n#showybox(frame: 5, [x])\n",
        );
        let err = compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None).unwrap_err();
        let parsed = crate::ui::error_panel::parse_typst_errors(&err, path.parent().unwrap());
        assert_eq!(parsed.len(), 1, "got {parsed:?}");
        assert_eq!(parsed[0].file, path, "the user's file, not the package's");
        assert_eq!(parsed[0].line, 5);
        assert_eq!(parsed[0].origin.as_deref(), Some("@preview/showybox:2.0.4"));
    }

    #[test]
    fn a_diagnostic_carries_the_exact_range_it_covers() {
        let path = write_temp_typ("= Title\n\n#no-such-thing()\n");
        let err = compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None).unwrap_err();
        let parsed = crate::ui::error_panel::parse_typst_errors(&err, path.parent().unwrap());
        assert_eq!(parsed.len(), 1, "got {parsed:?}");
        let e = &parsed[0];
        assert_eq!((e.line, e.col), (3, 2), "starts at the name, not the #");
        assert_eq!(
            (e.end_line, e.end_col),
            (3, 15),
            "ends after `no-such-thing`"
        );
        assert!(e.origin.is_none());
    }

    #[test]
    fn diagnostic_columns_count_characters_not_bytes() {
        let path = write_temp_typ("é é #no-such-thing()\n");
        let err = compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None).unwrap_err();
        let parsed = crate::ui::error_panel::parse_typst_errors(&err, path.parent().unwrap());
        assert_eq!(
            parsed[0].col, 6,
            "\"é é #\" is five characters, seven bytes"
        );
    }

    #[test]
    fn a_real_diagnostic_survives_the_whole_pipeline_to_the_panel() {
        // End-to-end: compile a document with a known error and push the real
        // compiler output through the panel's parser, which is where the
        // line-1 fallback used to swallow everything.
        let path = write_temp_typ("= Title\n\nText.\n\n#no-such-thing()\n");
        let err = compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None).unwrap_err();
        let parsed = crate::ui::error_panel::parse_typst_errors(&err, path.parent().unwrap());
        assert_eq!(parsed.len(), 1, "one diagnostic expected, got {parsed:?}");
        assert_eq!(
            parsed[0].line, 5,
            "should point at the offending line, not line 1"
        );
        assert_eq!(parsed[0].file, path, "should point at the real file");
        assert!(
            !parsed[0].hints.is_empty(),
            "Typst's hint should reach the panel"
        );
        assert!(
            !parsed[0]
                .message
                .to_lowercase()
                .contains("unknown variable"),
            "headline should be plain language, got: {}",
            parsed[0].message
        );
    }

    #[test]
    fn compile_with_heading_and_content() {
        let path = write_temp_typ("= Introduction\n\nThis is a test document.\n");
        let result = compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None);
        assert!(result.is_ok(), "document with heading should compile");
    }

    #[test]
    fn compile_nonexistent_root_fails() {
        let path = std::path::PathBuf::from("/tmp/zerkalo-nonexistent-root-abc123.typ");
        let _ = std::fs::remove_file(&path);
        let result = compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None);
        assert!(
            result.is_err(),
            "compiling a nonexistent root file should fail"
        );
    }

    /// A project dir with a three-entry `refs.bib` and a `main.typ` citing
    /// `@a @b @c` back to back, ending with a `#context assert` on the final
    /// footnote count — so the compile itself fails when the count is wrong.
    fn serial_cite_project(tag: &str, bib_style: &str, expected_footnotes: usize) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("zerkalo_split_cites_{tag}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("refs.bib"),
            "@book{a, author={Alpha, Ann}, title={First}, year={2001}, publisher={P}}\n\
             @book{b, author={Beta, Bob}, title={Second}, year={2002}, publisher={P}}\n\
             @book{c, author={Gamma, Cy}, title={Third}, year={2003}, publisher={P}}\n",
        )
        .unwrap();
        let doc = dir.join("main.typ");
        std::fs::write(
            &doc,
            format!(
                "Reference @a @b @c and more.\n\n\
                 #context assert.eq(counter(footnote).final().first(), {expected_footnotes})\n\n\
                 #bibliography(\"refs.bib\", style: \"{bib_style}\")\n"
            ),
        )
        .unwrap();
        doc
    }

    #[test]
    fn serial_citations_in_a_note_style_share_one_footnote_by_default() {
        let doc = serial_cite_project("notes", "chicago-notes", 1);
        let result = compile_to_pdf_bytes(&doc, &HashMap::new(), &HashMap::new(), None);
        assert!(result.is_ok(), "{:?}", result.err());
        let _ = std::fs::remove_dir_all(doc.parent().unwrap());
    }

    #[test]
    fn serial_citations_get_a_note_each_when_the_document_asks() {
        let doc = serial_cite_project("separate", "chicago-notes", 3);
        let content = std::fs::read_to_string(&doc).unwrap();
        std::fs::write(
            &doc,
            crate::styles::set_combine_serial_citations(&content, false),
        )
        .unwrap();
        let result = compile_to_pdf_bytes(&doc, &HashMap::new(), &HashMap::new(), None);
        assert!(result.is_ok(), "{:?}", result.err());
        let _ = std::fs::remove_dir_all(doc.parent().unwrap());
    }

    #[test]
    fn a_citation_inside_a_typed_footnote_stays_in_that_note() {
        for (tag, style) in [("chicago", "chicago-notes"), ("custom", "n.csl")] {
            let doc = serial_cite_project(&format!("in_note_{tag}"), style, 1);
            let dir = doc.parent().unwrap().to_path_buf();
            if style == "n.csl" {
                let csl = hayagriva::archive::ArchivedStyle::by_name("chicago-notes")
                    .unwrap()
                    .get()
                    .to_xml()
                    .unwrap();
                std::fs::write(dir.join("n.csl"), csl).unwrap();
            }
            let content = std::fs::read_to_string(&doc).unwrap().replace(
                "Reference @a @b @c and more.",
                "Claim.#footnote[See @a[12]; cf. @b[30–31].]",
            );
            std::fs::write(&doc, content).unwrap();
            let result = compile_to_pdf_bytes(&doc, &HashMap::new(), &HashMap::new(), None);
            let _ = std::fs::remove_dir_all(&dir);
            assert!(result.is_ok(), "{style}: {:?}", result.err());
        }
    }

    #[test]
    fn only_note_styles_get_an_inline_copy() {
        let root = std::env::temp_dir();
        let csl = inline_note_csl("chicago-notes", &root).expect("a note style");
        assert!(
            csl.contains(r#"class="in-text""#),
            "{}",
            &csl[..300.min(csl.len())]
        );
        assert!(inline_note_csl("apa", &root).is_none());
        assert!(inline_note_csl("missing.csl", &root).is_none());
    }

    #[test]
    fn serial_citations_in_an_author_date_style_are_left_alone() {
        let doc = serial_cite_project("apa", "apa", 0);
        let result = compile_to_pdf_bytes(&doc, &HashMap::new(), &HashMap::new(), None);
        assert!(result.is_ok(), "{:?}", result.err());
        let _ = std::fs::remove_dir_all(doc.parent().unwrap());
    }

    #[test]
    fn custom_csl_note_class_is_detected() {
        let dir = std::env::temp_dir().join(format!("zerkalo_csl_class_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("n.csl"), r#"<style class="note" version="1.0">"#).unwrap();
        std::fs::write(
            dir.join("i.csl"),
            r#"<style class="in-text" version="1.0">"#,
        )
        .unwrap();
        let doc = |s: &str| format!("#bibliography(\"refs.bib\", style: \"{s}\")\n");
        assert!(custom_csl_is_note_style(&doc("n.csl"), &dir));
        assert!(!custom_csl_is_note_style(&doc("i.csl"), &dir));
        assert!(!custom_csl_is_note_style(&doc("chicago-notes"), &dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sync_map_round_trips_between_source_and_page() {
        let text = "= Title\n\nFirst paragraph of plain words.\n\n#pagebreak()\n\nSecond page text here.\n\n#lorem(12)\n";
        let path = write_temp_typ(text);
        let (_, _, map) =
            compile_to_rgba_pages(&path, 1.0, &HashMap::new(), &HashMap::new(), None).unwrap();

        let offset_of = |needle: &str| text[..text.find(needle).unwrap()].chars().count();

        // Plain text → the page it's on, and back to (about) the same spot.
        let second = offset_of("Second page") + 3;
        let (page, x, y) = map
            .page_point_for(&path, second)
            .expect("plain text placed");
        assert_eq!(page, 1);
        let (back_path, back) = map
            .source_at(page, x + 1.0, y - 2.0)
            .expect("click resolves");
        assert_eq!(
            back_path.canonicalize().unwrap(),
            path.canonicalize().unwrap()
        );
        assert!(back >= offset_of("Second page") && back < offset_of("#lorem"));

        // Code with no text of its own resolves through the enclosing call.
        let (lorem_page, _, _) = map
            .page_point_for(&path, offset_of("#lorem") + 2)
            .expect("#lorem call placed");
        assert_eq!(lorem_page, 1);

        // A click in the empty bottom margin maps to nothing.
        assert!(map.source_at(0, 5.0, 830.0).is_none());
        let _ = std::fs::remove_file(&path);
    }

    /// Renders the split to a PNG for eyeballing (`cargo test -- --ignored`).
    #[test]
    fn serial_note_citations_and_heading_citations_converge() {
        let dir = std::env::temp_dir().join(format!("zerkalo_cite_marks_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bib: String = (1..=12)
            .map(|i| {
                format!("@book{{k{i}, author={{A{i}, B}}, title={{T{i}}}, year={{20{i:02}}}}}\n")
            })
            .collect();
        std::fs::write(dir.join("refs.bib"), bib).unwrap();
        let doc = dir.join("main.typ");
        std::fs::write(
            &doc,
            "// zerkalo-citations: separate\n\
             #bibliography(\"refs.bib\", style: \"chicago-notes\")\n\
             == A heading@k1\n\n\
             Text@k2 @k3 @k4 and@k5. More@k6 @k7 @k8 @k9 @k10, then@k11 @k12.\n\n\
             #context assert.eq(counter(footnote).final().first(), 12)\n",
        )
        .unwrap();
        let (_, warnings, _) =
            compile_to_rgba_pages(&doc, 1.0, &HashMap::new(), &HashMap::new(), None).unwrap();
        assert!(!warnings.to_lowercase().contains("converge"), "{warnings}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Citations and plain footnotes share one sequence of note numbers, and a
    /// comma goes between any two marks that touch, whichever kind they are.
    #[test]
    fn citations_and_footnotes_number_together_and_take_commas() {
        let dir = std::env::temp_dir().join(format!("zerkalo_mixed_notes_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("refs.bib"),
            "@book{a, author={Alpha, Ann}, title={First}, year={2001}, publisher={P}}\n\
             @book{b, author={Beta, Bob}, title={Second}, year={2002}, publisher={P}}\n",
        )
        .unwrap();
        let doc = dir.join("main.typ");
        std::fs::write(
            &doc,
            "// zerkalo-citations: separate\n\
             #bibliography(\"refs.bib\", style: \"chicago-notes\")\n\
             One@a#footnote[Plain.] two#footnote[x]#footnote[y] three@b @a, apart@a word#footnote[z].\n\n\
             #context assert.eq(counter(footnote).final().first(), 8)\n\
             #context assert.eq(query(footnote).len(), 8)\n",
        )
        .unwrap();
        let (_, warnings, _) =
            compile_to_rgba_pages(&doc, 1.0, &HashMap::new(), &HashMap::new(), None).unwrap();
        assert!(!warnings.to_lowercase().contains("converge"), "{warnings}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The plain HTML export skips the page-position logic behind footnote marks,
    /// and keeps one clean marker per note.
    #[test]
    fn html_export_keeps_plain_footnote_markers() {
        let dir = std::env::temp_dir().join(format!("zerkalo_html_marks_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("refs.bib"),
            "@book{a, author={Alpha, Ann}, title={First}, year={2001}, publisher={P}}\n",
        )
        .unwrap();
        let doc = dir.join("main.typ");
        std::fs::write(
            &doc,
            "Text@a#footnote[Note.] end.\n\n#bibliography(\"refs.bib\", style: \"chicago-notes\")\n",
        )
        .unwrap();
        let html = compile_to_html(&doc, &HashMap::new(), &HashMap::new(), None).unwrap();
        assert_eq!(html.matches("doc-noteref").count(), 2, "{html}");
        assert!(!html.contains('\u{2060}'));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore]
    fn render_split_citations_for_inspection() {
        for style in ["chicago-notes", "apa"] {
            let n = if style == "apa" { 0 } else { 3 };
            let doc = serial_cite_project(style, style, n);
            let pages =
                compile_to_png_bytes(&doc, 2.0, &HashMap::new(), &HashMap::new(), None).unwrap();
            std::fs::write(format!("/tmp/zerkalo_split_{style}.png"), &pages[0]).unwrap();
        }
    }

    #[test]
    fn compile_to_png_single_page() {
        let path = write_temp_typ("= Heading\n\nSome content here.");
        let result = compile_to_png_bytes(&path, 1.0, &HashMap::new(), &HashMap::new(), None);
        assert!(result.is_ok(), "doc should compile to PNG");
        let pages = result.unwrap();
        assert!(!pages.is_empty(), "should produce at least one page");
        assert!(
            pages[0].starts_with(b"\x89PNG"),
            "output should be valid PNG"
        );
    }

    #[test]
    fn compile_to_rgba_produces_buffer_matching_declared_dimensions() {
        let path = write_temp_typ("= Heading\n\nSome content here.");
        let result = compile_to_rgba_pages(&path, 1.0, &HashMap::new(), &HashMap::new(), None);
        assert!(
            result.is_ok(),
            "doc should render to RGBA: {:?}",
            result.err()
        );
        let (pages, _warnings, _) = result.unwrap();
        assert!(!pages.is_empty(), "should produce at least one page");
        let p = &pages[0];
        assert!(
            p.width > 0 && p.height > 0,
            "page should have real dimensions"
        );
        // GdkPixbuf reads this buffer using a rowstride derived from `width`, so
        // a mismatch here would read past the end of the allocation.
        assert_eq!(
            p.rgba.len(),
            (p.width * p.height * 4) as usize,
            "RGBA buffer must be exactly width * height * 4 bytes"
        );
    }

    #[test]
    fn compile_to_rgba_renders_page_content_opaque() {
        let path = write_temp_typ("= Heading\n\nSome content here.");
        let (pages, _, _) =
            compile_to_rgba_pages(&path, 1.0, &HashMap::new(), &HashMap::new(), None).unwrap();
        let p = &pages[0];
        assert!(
            p.rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255),
            "a Typst page background is opaque; a transparent result means demultiply is wrong"
        );
        assert!(
            p.rgba.as_chunks::<4>().0.iter().any(|px| px[0] < 128),
            "page should contain dark pixels — the rendered glyphs"
        );
    }

    /// Warnings used to be dropped on the floor: `compile` returns them
    /// alongside the output and only `output` was ever read, so a deprecation
    /// never reached the error panel that already knew how to render it.
    #[test]
    fn compile_surfaces_warnings_on_a_successful_compile() {
        // `#set page(width: auto)` inside a container warns without failing.
        let path = write_temp_typ(
            "#let x = 1\n#x\n#show heading: it => it\n= H\n#[#set par(justify: true)]\n",
        );
        let (_pages, warnings, _) =
            compile_to_rgba_pages(&path, 1.0, &HashMap::new(), &HashMap::new(), None)
                .expect("document should still compile");
        // Not asserting on a specific warning text — Typst's own set changes
        // between versions. What matters is that the channel exists and the
        // format matches what parse_typst_errors reads.
        if !warnings.is_empty() {
            assert!(
                warnings.contains("warning:"),
                "warnings must use the same `warning: …` format the error panel parses: {warnings}"
            );
        }
    }

    fn rss_kb() -> u64 {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("VmRSS:"))?
                    .split_whitespace()
                    .nth(1)?
                    .parse()
                    .ok()
            })
            .unwrap_or(0)
    }

    const MEMCHECK_ENV: &str = "ZERKALO_MEMCHECK_CHILD";

    /// Guards the leak measured before eviction was added: without it the comemo
    /// cache grew by roughly 24 MB per 1000 compiles and never gave any back.
    ///
    /// RSS is a property of the whole process, so measuring it while the rest of
    /// the suite compiles documents on other threads reads their allocations as
    /// this test's growth — which made a first version of this test fail only in
    /// full parallel runs. The measurement therefore runs in a dedicated child
    /// process with nothing else in it.
    #[test]
    fn repeated_compiles_do_not_grow_memory_without_bound() {
        if rss_kb() == 0 {
            return; // no /proc — nothing to measure
        }
        if std::env::var(MEMCHECK_ENV).is_ok() {
            measure_compile_growth();
            return;
        }
        let exe = std::env::current_exe().expect("test binary path");
        let output = std::process::Command::new(exe)
            .args([
                "--exact",
                "compiler::tests::repeated_compiles_do_not_grow_memory_without_bound",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(MEMCHECK_ENV, "1")
            .output()
            .expect("re-run this test in a child process");
        assert!(
            output.status.success(),
            "memory growth check failed in the child process:\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }

    fn measure_compile_growth() {
        let path = write_temp_typ("= Title\n\nSome prose.\n");
        // Warm up: first compiles pull in fonts and the standard library, which
        // is one-off cost, not growth.
        for i in 0..20 {
            std::fs::write(&path, format!("= Title\n\nSome prose {i}.\n")).unwrap();
            compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None).unwrap();
        }
        let base = rss_kb();
        for i in 20..220 {
            std::fs::write(&path, format!("= Title\n\nSome prose {i}.\n")).unwrap();
            compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None).unwrap();
        }
        let growth = rss_kb().saturating_sub(base);
        println!("RSS growth over 200 compiles: {growth} kB");
        // Unevicted, these 200 compiles grew RSS by ~5 MB. Allowing 3 MB leaves
        // room for allocator noise while still failing if eviction is removed.
        assert!(
            growth < 3 * 1024,
            "RSS grew {growth} kB over 200 compiles — is comemo eviction still in finish()?"
        );
    }

    #[test]
    fn compile_document_reports_page_count_for_printing() {
        // The print dialog's page range depends on this count being right.
        let path = write_temp_typ("First page.\n#pagebreak()\nSecond page.");
        let doc = compile_document(&path, &HashMap::new(), &HashMap::new(), None)
            .expect("document should compile");
        assert_eq!(
            doc.pages().len(),
            2,
            "two pages after an explicit pagebreak"
        );
    }

    #[test]
    fn compile_document_surfaces_errors_rather_than_returning_empty() {
        // Printing used to discard this, leaving the button apparently dead.
        let path = write_temp_typ("#panic(\"boom\")");
        let result = compile_document(&path, &HashMap::new(), &HashMap::new(), None);
        assert!(result.is_err(), "a failing document must report an error");
    }

    #[test]
    fn a_page_is_laid_out_at_the_size_it_will_be_drawn() {
        let path =
            write_temp_typ("#set page(width: 101.3pt, height: 77.7pt)\nHi\n#pagebreak()\nThere");
        let (_, sync) = compile_for_preview(&path, &HashMap::new(), &HashMap::new(), None).unwrap();
        assert_eq!(sync.pages().len(), 2);
        for ppp in [1.0f32, 2.0, 1.37] {
            for page in sync.pages() {
                let drawn = render_page_rgba(page, ppp);
                assert_eq!(page_pixel_size(page, ppp), (drawn.width, drawn.height));
            }
        }
    }

    #[test]
    fn a_page_drawn_for_the_preview_is_reused_not_drawn_again() {
        let path = write_temp_typ("#set page(width: 91pt, height: 63pt)\nReused page");
        let (_, first) =
            compile_for_preview(&path, &HashMap::new(), &HashMap::new(), None).unwrap();
        let (_, second) =
            compile_for_preview(&path, &HashMap::new(), &HashMap::new(), None).unwrap();
        let a = preview_page(&first.pages()[0], 1.5);
        let b = preview_page(&second.pages()[0], 1.5);
        assert!(std::sync::Arc::ptr_eq(&a.rgba, &b.rgba));
        let c = preview_page(&second.pages()[0], 1.25);
        assert!(!std::sync::Arc::ptr_eq(&a.rgba, &c.rgba));
    }

    #[test]
    fn the_preview_draws_every_page_and_reuses_unchanged_ones() {
        use std::sync::atomic::AtomicBool;
        let path = write_temp_typ(
            "#set page(width: 83pt, height: 59pt)\nOne\n#pagebreak()\nTwo\n#pagebreak()\nThree",
        );
        let none = AtomicBool::new(false);
        let (_, first) =
            compile_for_preview(&path, &HashMap::new(), &HashMap::new(), None).unwrap();
        let a = preview_document(first.pages(), 1.5, &none).unwrap();
        assert_eq!(a.len(), 3, "every page is drawn, not only the first few");
        let (_, second) =
            compile_for_preview(&path, &HashMap::new(), &HashMap::new(), None).unwrap();
        let b = preview_document(second.pages(), 1.5, &none).unwrap();
        for (x, y) in a.iter().zip(&b) {
            assert!(std::sync::Arc::ptr_eq(&x.rgba, &y.rgba));
        }
        let stop = AtomicBool::new(true);
        assert!(preview_document(second.pages(), 1.5, &stop).is_none());
    }

    #[test]
    fn render_page_rgba_scales_with_resolution() {
        // draw_page relies on this: it renders at PRINT_DPI/72 and scales the
        // Cairo context back down by the same factor to land at true size.
        let path = write_temp_typ("= Heading");
        let doc = compile_document(&path, &HashMap::new(), &HashMap::new(), None).unwrap();
        let low = render_page_rgba(&doc.pages()[0], 1.0);
        let high = render_page_rgba(&doc.pages()[0], 2.0);
        // Page dimensions are fractional points, so doubling the scale lands
        // within a pixel of double the size rather than exactly on it.
        assert!(
            high.width.abs_diff(low.width * 2) <= 1,
            "2x scale should double the width: {} vs {}",
            high.width,
            low.width * 2
        );
        assert!(
            high.height.abs_diff(low.height * 2) <= 1,
            "2x scale should double the height: {} vs {}",
            high.height,
            low.height * 2
        );
        assert_eq!(high.rgba.len(), (high.width * high.height * 4) as usize);
    }

    #[test]
    fn compile_document_honours_sys_inputs() {
        // The CV path depends on this: entries arrive only via skrizhal-cv-data,
        // and printing omitting it produced a document that could not compile.
        let path = write_temp_typ(
            "#let d = sys.inputs.at(\"zerkalo-test\", default: \"missing\")\nValue: #d",
        );
        let mut inputs = HashMap::new();
        inputs.insert("zerkalo-test".to_string(), "present".to_string());
        assert!(
            compile_document(&path, &HashMap::new(), &inputs, None).is_ok(),
            "sys inputs must reach the compiled document"
        );
    }

    #[test]
    fn compile_with_sys_inputs() {
        let path =
            write_temp_typ("#let d = sys.inputs.at(\"draft\", default: \"false\")\nDraft: #d");
        let mut inputs = HashMap::new();
        inputs.insert("draft".to_string(), "true".to_string());
        let result = compile_to_png_bytes(&path, 1.0, &HashMap::new(), &inputs, None);
        assert!(
            result.is_ok(),
            "doc with sys.inputs should compile: {:?}",
            result.err()
        );
    }

    /// Phase 3a milestone (see skrizhal/plan.md): a CV-mode document —
    /// `cv-helpers.typ` injected as a virtual override next to the root
    /// file (exactly how `app_window.rs`'s `effective_cv_elements` wiring
    /// does it) and CV data passed via `skrizhal-cv-data` sys.inputs —
    /// compiles and renders `#cv-entry`/`#cv-section` correctly.
    #[test]
    fn compile_cv_entry_and_section_with_skrizhal_helpers() {
        let path = write_temp_typ(
            "#import \"cv-helpers.typ\": cv-entry, cv-section\n\
             #cv-entry(\"hope-united-2025\")\n\
             #cv-section(category: \"Education\")\n\
             #cv-entry(\"nonexistent-key\")",
        );

        let cv_helpers_src = include_str!("../templates/cv-helpers.typ");
        let mut overrides = HashMap::new();
        overrides.insert(
            path.with_file_name("cv-helpers.typ"),
            cv_helpers_src.to_string(),
        );

        let cv_data = r#"
hope-united-2025:
  category: Ministry Position
  title: Student Minister
  organization: Hope United Church
  location: Halifax, NS
  date: 2025-09/2026-04
  tags: [ministry, current]
  description:
    - Preaching and worship leadership on a rotating basis
mdiv-2024:
  category: Education
  title: Master of Divinity
  organization: Atlantic School of Theology
  date: 2023/
"#;
        let mut inputs = HashMap::new();
        inputs.insert("skrizhal-cv-data".to_string(), cv_data.to_string());

        let result = compile_to_pdf_bytes(&path, &overrides, &inputs, None);
        assert!(
            result.is_ok(),
            "CV-mode document should compile: {:?}",
            result.err()
        );
        let bytes = result.unwrap();
        assert!(bytes.starts_with(b"%PDF-"), "output should be valid PDF");
    }

    /// Profiles live under the reserved `_profiles` key in the same data
    /// file as the entries. Two things are being checked here: that
    /// `cv-profile` renders, and — via the plain `cv-section` call — that
    /// the reserved key is *not* mistaken for a CV entry and rendered as
    /// one, which is exactly what happened before `cv-entry-keys` existed.
    #[test]
    fn compile_cv_profile_with_reserved_profiles_key() {
        let path = write_temp_typ(
            "#import \"cv-helpers.typ\": cv-profile, cv-section\n\
             #cv-profile(\"academic\")\n\
             #cv-section()\n\
             #cv-profile(\"no-such-profile\")",
        );

        let cv_helpers_src = include_str!("../templates/cv-helpers.typ");
        let mut overrides = HashMap::new();
        overrides.insert(
            path.with_file_name("cv-helpers.typ"),
            cv_helpers_src.to_string(),
        );

        let cv_data = r#"
old-job:
  category: Employment
  title: Earlier Post
  organization: Example Organization
  date: 2015/2018
  order: 1
new-job:
  category: Employment
  title: Later Post
  organization: Example University
  date: 2022/2024
mdiv:
  category: Education
  title: Master of Divinity
  organization: Example School
  date: 2023/
dropped-job:
  category: Employment
  title: Should Not Appear
  date: 2019/2020
_profiles:
  academic:
    label: Academic CV
    sections:
      - heading: Experience
        categories: [Employment]
        exclude: [dropped-job]
      - heading: Education
        categories: [Education]
"#;
        let mut inputs = HashMap::new();
        inputs.insert("skrizhal-cv-data".to_string(), cv_data.to_string());

        let result = compile_to_pdf_bytes(&path, &overrides, &inputs, None);
        assert!(
            result.is_ok(),
            "CV-profile document should compile: {:?}",
            result.err()
        );
        assert!(result.unwrap().starts_with(b"%PDF-"));
    }
    #[test]
    fn beginner_mistakes_are_recognised_from_the_real_compiler_output() {
        use crate::diagnostic_catalog::Kind;
        let cases = [
            ("Costs $5 today", Kind::UnclosedDollar),
            ("Price 5$ only", Kind::UnclosedDollar),
            ("Some *bold text", Kind::UnclosedStar),
            ("Some _italic text", Kind::UnclosedUnderscore),
            ("mail me@example.com now", Kind::AtSign),
            ("see @smith2020 here", Kind::MissingLabel),
            ("a # b", Kind::StrayHash),
            ("text #", Kind::StrayHash),
            ("#let x = 5 +", Kind::ExpectedExpression),
            (
                "= Heading\n\nText with a <label and more",
                Kind::UnclosedLabel,
            ),
            ("call #f(", Kind::UnclosedDelimiter),
            ("#let x = [unclosed", Kind::UnclosedDelimiter),
        ];
        for (src, want) in cases {
            let path = write_temp_typ(src);
            let err =
                compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None).expect_err(src);
            let parsed = crate::ui::error_panel::parse_typst_errors(&err, path.parent().unwrap());
            assert_eq!(parsed[0].kind, want, "{src:?} -> {err}");
        }
    }

    #[test]
    fn one_click_fixes_clear_the_problem_they_were_offered_for() {
        use crate::diagnostic_catalog::{fix_for, Kind, Site};
        let cases = [
            "Costs $5 today",
            "Price 5$ only",
            "Some *bold text",
            "Some _italic text",
            "mail me@example.com now",
            "a # b",
            "text #",
            "= Heading\n\nText with a <label and more",
            "call #f(",
            "#let x = [unclosed",
            "Call #foo now",
            "Line one\nCall #foo now",
        ];
        for src in cases {
            let path = write_temp_typ(src);
            let err =
                compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None).expect_err(src);
            let first =
                &crate::ui::error_panel::parse_typst_errors(&err, path.parent().unwrap())[0];
            let kind: Kind = first.kind;
            let fix = fix_for(kind).unwrap_or_else(|| panic!("{src:?}: no fix for {kind:?}"));
            let site = Site::new(src, first.line, first.col);
            let edit = (fix.apply)(&site).unwrap_or_else(|| panic!("{src:?}: fix did nothing"));
            let fixed = edit.apply_to(src);
            let path = write_temp_typ(&fixed);
            match compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None) {
                Ok(_) => {}
                Err(e) => {
                    let after =
                        &crate::ui::error_panel::parse_typst_errors(&e, path.parent().unwrap())[0];
                    assert_ne!(after.kind, kind, "{src:?} -> {fixed:?} still fails: {e}");
                }
            }
        }
    }

    #[test]
    fn common_mistakes_each_reach_a_plain_language_entry() {
        use crate::diagnostic_catalog::Kind::*;
        let cases = [
            ("#foo", UnknownVariable),
            ("#image(\"nope.png\")", FileNotFound),
            ("#include \"nope.typ\"", FileNotFound),
            ("#import \"nope.typ\": a", FileNotFound),
            ("#bibliography(\"nope.bib\")", FileNotFound),
            (
                "#import \"@preview/zzzz-none:0.0.1\": x",
                PackageUnavailable,
            ),
            ("#let x = (1, 2", UnclosedDelimiter),
            ("#{ let x = 1", UnclosedDelimiter),
            ("#[text", UnclosedDelimiter),
            ("#table(columns: 2, [a], [b]", UnclosedDelimiter),
            ("#set text(size: 12pt", UnclosedDelimiter),
            ("#\"abc", UnclosedString),
            ("]", StrayClosing),
            ("#set text(colour: red)", UnexpectedArgument),
            ("#image()", MissingArgument),
            ("#let f(x) = x\n#f()", MissingArgument),
            ("@nope", MissingLabel),
            ("#set text(size: \"big\")", WrongType),
            ("#show heading: 5", WrongType),
            ("#lorem(\"a\")", WrongType),
            ("#let x = 1\n#x()", WrongType),
            ("#(1/0)", DivideByZero),
            ("#(1 + )", ExpectedExpression),
            ("$ x^ $", ExpectedExpression),
            ("#let = 5", ExpectedName),
            ("== \n#set", ExpectedName),
            ("#f(1,,2)", StrayPunctuation),
            ("#let x = 1 2", MissingSeparator),
            ("#(1 + \"a\")", MixedTypes),
            ("#let x = 5\n#x.foo", NoSuchField),
            ("#let d = (a: 1)\n#d.b", NoSuchField),
            ("#(1, 2).at(5)", OutOfRange),
            ("#for x in 5 [a]", CannotLoop),
            ("#panic(\"oops\")", Panic),
        ];
        for (src, want) in cases {
            let path = write_temp_typ(src);
            let err =
                compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None).expect_err(src);
            let first =
                &crate::ui::error_panel::parse_typst_errors(&err, path.parent().unwrap())[0];
            assert_eq!(first.kind, want, "{src:?} -> {err}");
            assert!(!first.message.trim().is_empty(), "{src:?}: empty headline");
            assert!(
                [
                    "unknown ",
                    "expected ",
                    "unexpected ",
                    "cannot ",
                    "file not found",
                    "missing argument"
                ]
                .iter()
                .all(|p| !first.message.to_lowercase().starts_with(p)),
                "{src:?}: headline reads like engine output: {}",
                first.message
            );
            assert!(
                !first.advice.trim().is_empty(),
                "{src:?}: no advice for {want:?}"
            );
            assert!(
                !first.message.contains("error:") && !first.advice.contains("error:"),
                "{src:?}: raw engine text leaked"
            );
        }
    }

    fn sandbox_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("zk_sandbox_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn compile_err(file: &Path) -> Option<String> {
        let o: HashMap<PathBuf, String> = HashMap::new();
        let i: HashMap<String, String> = HashMap::new();
        compile_to_pdf_bytes(file, &o, &i, None).err()
    }

    #[test]
    fn a_commented_bibliography_line_does_not_open_the_whole_disk() {
        let secret = sandbox_dir("secret_a").join("secret.txt");
        std::fs::write(&secret, "TOPSECRET").unwrap();
        let dir = sandbox_dir("a");
        let doc = dir.join("doc.typ");
        std::fs::write(
            &doc,
            format!(
                "/*\n#bibliography(\"/nope.bib\")\n*/\n#panic(read(\"{}\"))\n",
                secret.display()
            ),
        )
        .unwrap();
        let err = compile_err(&doc).expect("must fail");
        assert!(
            !err.contains("TOPSECRET"),
            "file outside the project was read: {err}"
        );
        assert!(err.contains("not found"), "{err}");
    }

    #[test]
    fn a_bibliography_path_only_unlocks_that_one_file_type() {
        let outside = sandbox_dir("secret_b");
        std::fs::write(outside.join("key.pem"), "TOPSECRET").unwrap();
        std::fs::write(
            outside.join("refs.bib"),
            "@book{a, title={T}, author={A B}, year={2000}}",
        )
        .unwrap();
        let dir = sandbox_dir("b");
        let doc = dir.join("doc.typ");
        std::fs::write(
            &doc,
            format!(
                "#bibliography(\"{}\")\n#panic(read(\"{}\"))\n",
                outside.join("refs.bib").display(),
                outside.join("key.pem").display()
            ),
        )
        .unwrap();
        let err = compile_err(&doc).expect("must fail");
        assert!(!err.contains("TOPSECRET"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_out_of_the_project_is_not_followed() {
        let outside = sandbox_dir("secret_c");
        std::fs::write(outside.join("key.txt"), "TOPSECRET").unwrap();
        let dir = sandbox_dir("c");
        std::os::unix::fs::symlink(outside.join("key.txt"), dir.join("notes.txt")).unwrap();
        let doc = dir.join("doc.typ");
        std::fs::write(&doc, "#panic(read(\"notes.txt\"))\n").unwrap();
        let err = compile_err(&doc).expect("must fail");
        assert!(!err.contains("TOPSECRET"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_inside_the_project_still_works() {
        let dir = sandbox_dir("d");
        std::fs::write(dir.join("real.txt"), "INSIDE").unwrap();
        std::os::unix::fs::symlink(dir.join("real.txt"), dir.join("link.txt")).unwrap();
        let doc = dir.join("doc.typ");
        std::fs::write(&doc, "#panic(read(\"link.txt\"))\n").unwrap();
        assert!(compile_err(&doc).unwrap().contains("INSIDE"));
    }
}
