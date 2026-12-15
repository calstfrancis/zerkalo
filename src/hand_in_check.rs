//! "Check before handing in": the things a marker notices that the compiler
//! doesn't. Notes left in, pages without numbers, narrow margins, sources
//! missing a place or year, Bible references not yet in the usual short
//! form, and letters that printed in a fallback font or not at all.
//!
//! Each finding says what is wrong in plain words and, where it can, which
//! line to look at.

use std::collections::BTreeSet;

use typst::layout::{Frame, FrameItem};
use typst_layout::PagedDocument;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Would show in the handed-in copy.
    Fix,
    /// Worth a look; may be fine.
    Check,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub level: Level,
    /// 1-based line in the document, where there is one.
    pub line: Option<u32>,
    pub text: String,
}

fn finding(level: Level, line: Option<u32>, text: impl Into<String>) -> Finding {
    Finding {
        level,
        line,
        text: text.into(),
    }
}

/// At most this many findings of one kind, so a draft full of notes gives a
/// list that can still be read.
const PER_KIND: usize = 8;

/// Checks that need only the document's text.
pub fn check_text(text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    leftovers(text, &mut out);
    page_setup(text, &mut out);
    if !has_call_with(text, "#set document(", "title") {
        out.push(finding(
            Level::Check,
            None,
            "The PDF has no title. Readers and screen readers show the file name instead. \
             Add #set document(title: \"…\") to the setup.",
        ));
    }
    scripture(text, &mut out);
    out
}

/// `#rem`, `#scratch` and TODO markers left in the prose.
fn leftovers(text: &str, out: &mut Vec<Finding>) {
    let kinds: [(&str, Level, &str); 2] = [
        (
            "#rem",
            Level::Fix,
            "A citation-needed marker is still here.",
        ),
        ("#scratch", Level::Fix, "A scratch note is still here."),
    ];
    let mut counts = [0usize; 3];
    for (n, line) in text.lines().enumerate() {
        let code = strip_comment(line);
        let t = code.trim_start();
        if t.starts_with("#let ") || t.starts_with("#show") || t.starts_with("#set ") {
            continue;
        }
        for (k, (marker, level, message)) in kinds.iter().enumerate() {
            let used = code
                .match_indices(marker)
                .any(|(i, _)| matches!(code[i + marker.len()..].chars().next(), Some('[' | '(')));
            if used {
                counts[k] += 1;
                if counts[k] <= PER_KIND {
                    out.push(finding(*level, Some(n as u32 + 1), *message));
                }
            }
        }
        for word in ["TODO", "FIXME", "XXX", "TK"] {
            let found = code.match_indices(word).any(|(i, _)| {
                let before = code[..i].chars().next_back();
                let after = code[i + word.len()..].chars().next();
                !before.is_some_and(char::is_alphanumeric)
                    && !after.is_some_and(char::is_alphanumeric)
            });
            if found {
                counts[2] += 1;
                if counts[2] <= PER_KIND {
                    out.push(finding(
                        Level::Fix,
                        Some(n as u32 + 1),
                        format!("“{word}” is still in the text."),
                    ));
                }
                break;
            }
        }
    }
    for (k, (_, level, message)) in kinds.iter().enumerate() {
        if counts[k] > PER_KIND {
            out.push(finding(
                *level,
                None,
                format!(
                    "{} more like this: {}",
                    counts[k] - PER_KIND,
                    message.trim_end_matches('.').to_lowercase()
                ),
            ));
        }
    }
}

/// A line without its `//` comment. A `//` inside a string or a URL
/// (`https://`) isn't a comment.
fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let bytes = line.as_bytes();
    for i in 0..bytes.len() {
        match bytes[i] {
            b'"' => in_string = !in_string,
            b'/' if !in_string
                && bytes.get(i + 1) == Some(&b'/')
                && (i == 0 || bytes[i - 1] != b':') =>
            {
                return &line[..i];
            }
            _ => {}
        }
    }
    line
}

/// The arguments of every call that starts with `head`, e.g. `#set page(`,
/// as (line, text) — the text runs to the matching `)`.
fn calls<'a>(text: &'a str, head: &str) -> Vec<(u32, &'a str)> {
    let mut out = Vec::new();
    for (start, _) in text.match_indices(head) {
        let line_start = text[..start].rfind('\n').map_or(0, |p| p + 1);
        if strip_comment(&text[line_start..start]).len() < start - line_start {
            continue;
        }
        let args = start + head.len();
        let mut depth = 1i32;
        let mut in_string = false;
        let mut end = text.len();
        for (i, c) in text[args..].char_indices() {
            match c {
                '"' => in_string = !in_string,
                '(' | '[' | '{' if !in_string => depth += 1,
                ')' | ']' | '}' if !in_string => {
                    depth -= 1;
                    if depth == 0 {
                        end = args + i;
                        break;
                    }
                }
                _ => {}
            }
        }
        let line = text[..start].matches('\n').count() as u32 + 1;
        out.push((line, &text[args..end]));
    }
    out
}

fn has_call_with(text: &str, head: &str, arg: &str) -> bool {
    calls(text, head)
        .iter()
        .any(|(_, args)| args.contains(&format!("{arg}:")))
}

/// Page numbers and margins.
fn page_setup(text: &str, out: &mut Vec<Finding>) {
    let numbered = has_call_with(text, "#set page(", "numbering")
        || has_call_with(text, "set page(", "numbering")
        || text.contains("counter(page)");
    if !numbered {
        out.push(finding(
            Level::Check,
            None,
            "Pages aren't numbered. Most instructors ask for page numbers. \
             Add numbering: \"1\" to #set page(…).",
        ));
    }
    for (line, args) in calls(text, "set page(") {
        let Some(at) = args.find("margin:") else {
            continue;
        };
        let value = margin_value(&args[at + "margin:".len()..]);
        let narrow = lengths(value)
            .into_iter()
            .filter(|inches| *inches < 0.95)
            .fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.min(x))));
        if let Some(inches) = narrow {
            out.push(finding(
                Level::Check,
                Some(line),
                format!(
                    "A margin is {:.1} cm ({:.2} in). Most course guides ask for at least \
                     2.5 cm (1 in).",
                    inches * 2.54,
                    inches
                ),
            ));
        }
    }
}

/// The value of a `margin:` argument: up to the next top-level comma.
fn margin_value(s: &str) -> &str {
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => return &s[..i],
            _ => {}
        }
        if depth < 0 {
            return &s[..i];
        }
    }
    s
}

/// Every absolute length in `s`, in inches.
fn lengths(s: &str) -> Vec<f64> {
    let re = regex::Regex::new(r"(\d+(?:\.\d+)?|\.\d+)\s*(cm|mm|in|pt)\b").expect("valid regex");
    re.captures_iter(s)
        .filter_map(|c| {
            let n: f64 = c[1].parse().ok()?;
            let per_inch = match &c[2] {
                "cm" => 2.54,
                "mm" => 25.4,
                "in" => 1.0,
                _ => 72.0,
            };
            Some(n / per_inch)
        })
        .collect()
}

/// Bible references not yet in the short form, and quotations with no
/// translation named.
fn scripture(text: &str, out: &mut Vec<Finding>) {
    let refs = crate::scripture::find(text);
    if refs.is_empty() {
        return;
    }
    let untidy = crate::scripture::tidy(text);
    if let Some((first, _)) = untidy.first() {
        let line = text[..first.start].matches('\n').count() as u32 + 1;
        let n = untidy.len();
        out.push(finding(
            Level::Check,
            Some(line),
            format!(
                "{} Bible reference{} {} written the usual short way (Rom 8:28–30). \
                 Document tools → Tidy Bible references fixes {}.",
                n,
                if n == 1 { "" } else { "s" },
                if n == 1 { "isn't" } else { "aren't" },
                if n == 1 { "it" } else { "them" },
            ),
        ));
    }
    let quotes = text.contains('“') || text.contains("\"") || text.contains("#quote");
    if quotes && !crate::scripture::names_a_translation(text) {
        out.push(finding(
            Level::Check,
            None,
            "You cite scripture but never say which translation you quote. \
             A note such as “Scripture quotations are from the NRSVue” covers it.",
        ));
    }
}

/// Checks on the cited sources of a `.bib` file. `cited` holds the keys the
/// document cites.
pub fn check_bib(bib_text: &str, cited: &BTreeSet<String>) -> Vec<Finding> {
    let Ok(bib) = biblatex::Bibliography::parse(bib_text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut missing_keys = Vec::new();
    for key in cited {
        let Some(entry) = bib.get(key) else {
            missing_keys.push(key.clone());
            continue;
        };
        let kind = entry.entry_type.to_string().to_lowercase();
        let has = |f: &str| entry.fields.contains_key(f);
        let mut lacks = Vec::new();
        let published = matches!(
            kind.as_str(),
            "book"
                | "mvbook"
                | "inbook"
                | "bookinbook"
                | "incollection"
                | "collection"
                | "mvcollection"
                | "reference"
                | "mvreference"
                | "inreference"
        );
        if published && !has("location") && !has("address") {
            lacks.push("a place of publication");
        }
        if published && !has("publisher") {
            lacks.push("a publisher");
        }
        if !has("date") && !has("year") {
            lacks.push("a year");
        }
        if !lacks.is_empty() {
            let list = match lacks.as_slice() {
                [one] => one.to_string(),
                [a, b] => format!("{a} or {b}"),
                [a, b, c] => format!("{a}, {b} or {c}"),
                _ => lacks.join(", "),
            };
            out.push(finding(
                Level::Check,
                None,
                format!("The source “{key}” has no {}.", list.replacen("a ", "", 1)),
            ));
        }
    }
    if !missing_keys.is_empty() {
        out.push(finding(
            Level::Fix,
            None,
            format!(
                "No source in the bibliography has the key{} {}.",
                if missing_keys.len() == 1 { "" } else { "s" },
                missing_keys
                    .iter()
                    .map(|k| format!("@{k}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }
    out
}

/// Hebrew and Greek fonts that set the scripts well (the ones Zerkalo's
/// language helpers name).
fn good_for(script: Script, family: &str) -> bool {
    let list: &[&str] = match script {
        Script::Hebrew => crate::ui::template_dialog::HEBREW_FONTS,
        Script::Greek => return true,
    };
    list.iter().any(|f| family.eq_ignore_ascii_case(f))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Script {
    Hebrew,
    Greek,
}

impl Script {
    fn of(c: char) -> Option<Self> {
        match c {
            '\u{0590}'..='\u{05FF}' | '\u{FB1D}'..='\u{FB4F}' => Some(Script::Hebrew),
            '\u{0370}'..='\u{03FF}' | '\u{1F00}'..='\u{1FFF}' => Some(Script::Greek),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Script::Hebrew => "Hebrew",
            Script::Greek => "Greek",
        }
    }
}

#[derive(Default)]
struct Glyphs {
    /// (page, characters) that printed as an empty box.
    missing: Vec<(usize, String)>,
    /// (page, script, font family) where a script was set in a font not
    /// made for it.
    fallback: Vec<(usize, Script, String)>,
}

/// Checks on the laid-out pages: letters no font had, and Hebrew set in a
/// font that doesn't point it well.
pub fn check_layout(doc: &PagedDocument) -> Vec<Finding> {
    let mut g = Glyphs::default();
    for (i, page) in doc.pages().iter().enumerate() {
        walk(&page.frame, i + 1, &mut g);
    }
    let mut out = Vec::new();
    if !g.missing.is_empty() {
        let mut pages: Vec<usize> = g.missing.iter().map(|(p, _)| *p).collect();
        pages.dedup();
        let mut chars: Vec<char> = g.missing.iter().flat_map(|(_, s)| s.chars()).collect();
        chars.sort_unstable();
        chars.dedup();
        let sample: String = chars.iter().take(6).collect();
        out.push(finding(
            Level::Fix,
            None,
            format!(
                "Some letters print as empty boxes on {} ({sample}). No installed font has them.",
                page_list(&pages)
            ),
        ));
    }
    let mut seen = BTreeSet::new();
    for (page, script, family) in &g.fallback {
        if !seen.insert((script.name(), family.clone())) {
            continue;
        }
        let pages: Vec<usize> = g
            .fallback
            .iter()
            .filter(|(_, s, f)| s == script && f == family)
            .map(|(p, ..)| *p)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let _ = page;
        out.push(finding(
            Level::Check,
            None,
            format!(
                "{} on {} is set in {family}, which isn't made for it. Vowel points and \
                 accents may sit wrong. SBL Hebrew or Ezra SIL sets them properly.",
                script.name(),
                page_list(&pages)
            ),
        ));
    }
    out
}

fn page_list(pages: &[usize]) -> String {
    match pages {
        [one] => format!("page {one}"),
        [first, .., last] if pages.len() > 4 => format!("pages {first}–{last}"),
        _ => format!(
            "pages {}",
            pages
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn walk(frame: &Frame, page: usize, g: &mut Glyphs) {
    for (_, item) in frame.items() {
        match item {
            FrameItem::Group(group) => walk(&group.frame, page, g),
            FrameItem::Text(text) => {
                for glyph in &text.glyphs {
                    if glyph.id == 0 {
                        let range = glyph.range();
                        let s = text
                            .text
                            .get(range.start.min(text.text.len())..range.end.min(text.text.len()))
                            .unwrap_or("")
                            .trim()
                            .to_string();
                        if !s.is_empty() {
                            g.missing.push((page, s));
                        }
                    }
                }
                let family = text.font.info().family.clone();
                let script = text.text.chars().find_map(Script::of);
                if let Some(script) = script {
                    if !good_for(script, &family) {
                        g.fallback.push((page, script, family));
                    }
                }
            }
            _ => {}
        }
    }
}

/// Everything, worst first: problems that would show in the handed-in copy,
/// then things worth a look, each in document order.
pub fn sorted(mut all: Vec<Finding>) -> Vec<Finding> {
    all.sort_by_key(|f| (f.level, f.line.unwrap_or(u32::MAX)));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(f: &[Finding]) -> Vec<String> {
        f.iter().map(|f| f.text.clone()).collect()
    }

    const SETUP: &str =
        "#set document(title: \"Paper\")\n#set page(numbering: \"1\", margin: 1in)\n";

    #[test]
    fn notes_left_in_are_found_on_their_lines() {
        let doc = format!(
            "{SETUP}#let rem(..x) = none\n#let scratch(..n) = {{\n}}\nText #rem[] here.\n#scratch[Check]\nTODO: finish\n// TODO in a comment\nTODOS are fine\n"
        );
        let f = check_text(&doc);
        let lines: Vec<(Option<u32>, &str)> = f.iter().map(|f| (f.line, f.text.as_str())).collect();
        assert!(
            lines.contains(&(Some(6), "A citation-needed marker is still here.")),
            "{lines:?}"
        );
        assert!(
            lines.contains(&(Some(7), "A scratch note is still here.")),
            "{lines:?}"
        );
        assert!(
            lines.contains(&(Some(8), "“TODO” is still in the text.")),
            "{lines:?}"
        );
        assert_eq!(f.len(), 3, "{lines:?}");
    }

    #[test]
    fn a_well_set_up_document_has_nothing_to_say() {
        let doc = format!("{SETUP}= Introduction\nSee https://example.org for more.\n");
        assert!(check_text(&doc).is_empty(), "{:?}", check_text(&doc));
    }

    #[test]
    fn unnumbered_pages_and_narrow_margins_are_noticed() {
        let doc =
            "#set document(title: \"P\")\n#set page(\n  margin: (x: 2cm, y: 2.5cm),\n)\nText.\n";
        let f = check_text(doc);
        let t = texts(&f);
        assert!(
            t.iter().any(|t| t.starts_with("Pages aren't numbered")),
            "{t:?}"
        );
        let margin = f
            .iter()
            .find(|f| f.text.starts_with("A margin is"))
            .unwrap();
        assert_eq!(margin.line, Some(2));
        assert!(margin.text.contains("2.0 cm"), "{}", margin.text);
    }

    #[test]
    fn untidy_scripture_and_an_unnamed_translation_are_noticed() {
        let doc = format!("{SETUP}Paul writes, “all things work together” (Rom. 8.28).\n");
        let t = texts(&check_text(&doc));
        assert!(
            t.iter().any(|t| t.starts_with("1 Bible reference isn't")),
            "{t:?}"
        );
        assert!(t.iter().any(|t| t.contains("which translation")), "{t:?}");
        let named = format!("{SETUP}Quotations follow the NRSVue. “All things” (Rom 8:28).\n");
        assert!(check_text(&named).is_empty(), "{:?}", check_text(&named));
    }

    #[test]
    fn sources_missing_a_place_or_year_are_named() {
        let bib = "@book{smith, author={Smith, A}, title={T}, publisher={P}, year={2001}}\n\
                   @article{jones, author={Jones, B}, title={U}, journal={J}}\n\
                   @book{ok, author={Ok, C}, title={V}, publisher={P}, location={L}, year={2002}}\n";
        let cited: BTreeSet<String> = ["smith", "jones", "ok", "gone"].map(String::from).into();
        let t = texts(&check_bib(bib, &cited));
        assert_eq!(
            t,
            [
                "The source “jones” has no year.",
                "The source “smith” has no place of publication.",
                "No source in the bibliography has the key @gone.",
            ],
        );
    }

    #[test]
    fn a_letter_no_font_has_is_found_on_its_page() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.typ");
        std::fs::write(
            &path,
            "#set text(fallback: false)\nText.\n#pagebreak()\n\u{12000} here.\n",
        )
        .unwrap();
        let doc = crate::compiler::compile_document(
            &path,
            &Default::default(),
            &Default::default(),
            None,
        )
        .unwrap();
        let t = texts(&check_layout(&doc));
        assert!(
            t.iter()
                .any(|t| t.starts_with("Some letters print as empty boxes on page 2 (\u{12000})")),
            "{t:?}"
        );
    }
}
