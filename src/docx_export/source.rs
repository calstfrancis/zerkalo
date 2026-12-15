//! Preparing a document's source for the Word export's HTML compile.

use typst::syntax::ast::{self, AstNode};
use typst::syntax::{SyntaxKind, SyntaxNode};

/// What a document's own `#show heading` rule did to a heading's appearance, read off
/// the rule's source before the rule is removed (see [`prepare`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HeadingLook {
    pub center: bool,
    pub right: bool,
    pub italic: bool,
    pub bold: bool,
    pub upper: bool,
    pub smallcaps: bool,
    /// `size:` given in the rule, in points or as a multiple of the body size.
    pub size: Option<Size>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Size {
    Pt(f64),
    Em(f64),
}

/// Heading looks by level (1-based); `None` key means the rule named no level.
pub type HeadingLooks = Vec<(Option<u8>, HeadingLook)>;

/// Appended to the document so the body's resolved style comes back out of the HTML
/// compile as a `<meta name="zk-style">` — the export mirrors whatever the document's
/// own set rules produced, however they were written.
const STYLE_PROBE: &str = r#"
#let zk-plain(c) = if c == none { "" } else if type(c) == str { c } else if c.has("text") { c.text } else if c.has("children") { c.children.map(zk-plain).join() } else if c.has("body") { zk-plain(c.body) } else if c.func() == [ ].func() { " " } else { "" }
#let zk-margins() = {
  let w = if page.width == auto { 595.28pt } else { page.width }
  let h = if page.height == auto { 841.89pt } else { page.height }
  let fallback = calc.min(w, h) * 2.5 / 21
  let m = page.margin
  ("top", "right", "bottom", "left").map(k => {
    let v = if type(m) == dictionary { m.at(k, default: auto) } else { m }
    let abs = if v == auto { fallback } else if type(v) == relative { v.length.to-absolute() + w * (v.ratio / 100%) } else if type(v) == length { v.to-absolute() } else if type(v) == ratio { w * (v / 100%) } else { fallback }
    str(calc.round(abs / 1pt, digits: 2))
  })
}
// A running header that shows the page number (MLA's "Surname 1"): its alignment
// and its words. The number itself is a `context` (that's all its repr shows), so
// only a header on a document with no other page numbering counts.
#let zk-header() = {
  let hd = page.header
  if page.numbering != none or hd == none or hd == auto or not ("context" in repr(hd)) { return "" }
  let a = repr(hd)
  let side = if "right" in a { "right" } else if "center" in a { "center" } else { "left" }
  side + "|" + zk-plain(hd).replace(";", ",").replace("=", "-").trim()
}
#context {
  let pt(l) = if type(l) == length { calc.round(l.to-absolute() / 1pt, digits: 2) } else { 0 }
  let fli = par.first-line-indent
  let fli = if type(fli) == dictionary { fli.at("amount", default: 0pt) } else { fli }
  let fonts = if type(text.font) == array { text.font } else { (text.font,) }
  let fam = fonts.map(f => if type(f) == dictionary { f.at("name", default: "") } else { str(f) })
  html.elem("meta", attrs: (name: "zk-style", content: (
    "font=" + fam.join("|"),
    "size=" + str(pt(text.size)),
    "leading=" + str(pt(par.leading)),
    "spacing=" + str(pt(par.spacing)),
    "indent=" + str(pt(fli)),
    "justify=" + repr(par.justify),
    "lang=" + text.lang,
    "pw=" + str(pt(page.width)),
    "ph=" + str(pt(page.height)),
    "margins=" + zk-margins().join(","),
    "pnum=" + if page.numbering == none { "" } else { repr(page.number-align) },
    "phead=" + zk-header(),
  ).join(";")))
}
"#;

/// The document's source with its top-level `#show heading` rules removed and the
/// style probe appended, plus the looks those rules applied. The rules go because a
/// heading show rule replaces the heading with styled blocks, and the HTML compile
/// would then carry no heading at all — Word/InDesign need real headings, with the
/// look moved into the Heading styles instead.
pub fn prepare(content: &str) -> (String, HeadingLooks) {
    let root = typst::syntax::parse(content);
    let mut remove: Vec<(usize, usize)> = Vec::new();
    let mut looks = HeadingLooks::new();

    let mut offset = 0;
    let mut hash_at: Option<usize> = None;
    for child in root.children() {
        let len = child.len();
        match child.kind() {
            SyntaxKind::Hash => hash_at = Some(offset),
            SyntaxKind::ShowRule => {
                if let Some(level) = heading_rule_level(child) {
                    let text = &content[offset..offset + len];
                    looks.push((level, read_look(text)));
                    remove.push((hash_at.unwrap_or(offset), offset + len));
                }
                hash_at = None;
            }
            _ => hash_at = None,
        }
        offset += len;
    }

    let mut edits: Vec<(usize, usize, &str)> =
        remove.into_iter().map(|(a, b)| (a, b, "")).collect();
    page_marks(&typst::syntax::LinkedNode::new(&root), &mut edits);
    edits.sort_by_key(|e| e.0);

    let mut out = String::with_capacity(content.len() + STYLE_PROBE.len() + BIB_PROBE.len());
    out.push_str(BIB_PROBE);
    let mut last = 0;
    for (start, end, with) in edits {
        if start < last {
            continue;
        }
        out.push_str(&content[last..start]);
        out.push_str(with);
        last = end;
    }
    out.push_str(&content[last..]);
    out.push_str(STYLE_PROBE);
    out.push_str(CITE_PROBE);
    (out, looks)
}

/// Put after [`STYLE_PROBE`], whose `zk-plain` it uses: every citation's key and
/// supplement in document order, so the Word export can tell which link is which
/// citation (see `zotero`). Private-use characters keep them apart. Two citations of
/// the same source with the same pages in one footnote count once, which also
/// drops the second sight of a citation inside a footnote in a note style.
const CITE_PROBE: &str = r#"
#context {
  // A note style sees a citation written inside a footnote twice; it printed once.
  let seen = ()
  for c in query(cite) {
    let id = (str(c.key), zk-plain(c.supplement).replace("\n", " "), counter(footnote).at(c.location()))
    if seen.len() == 0 or seen.last() != id { seen.push(id) }
  }
  html.elem("meta", attrs: (name: "zk-cites", content: seen.map(c => c.at(0) + "\u{e000}" + c.at(1)).join("\u{e001}", default: "")))
}
"#;

/// Put first, so it wraps every bibliography: reports the line spacing the
/// document's own rules give the bibliography, which often differs from the body's
/// (single-spaced entries in a double-spaced paper).
const BIB_PROBE: &str = r#"#show bibliography: it => it + context html.elem("meta", attrs: (name: "zk-bib", content: "leading=" + str(calc.round(par.leading.to-absolute() / 1pt, digits: 2)) + ";spacing=" + str(calc.round(par.spacing.to-absolute() / 1pt, digits: 2))))
"#;

/// What a page break turns into for the HTML compile, which otherwise drops it.
const PAGE_BREAK_MARK: &str = r#"html.elem("hr", attrs: (class: "zk-pagebreak"))"#;
/// What `counter(page).update(..)` turns into: page numbers start again here, as a
/// title page followed by `counter(page).update(1)` asks.
const RESTART_MARK: &str = r#"html.elem("hr", attrs: (class: "zk-restart"))"#;

/// Every `pagebreak(..)` and `counter(page).update(..)` call, to be replaced by a
/// marker the Word export reads back (see [`PAGE_BREAK_MARK`]).
fn page_marks(node: &typst::syntax::LinkedNode, edits: &mut Vec<(usize, usize, &'static str)>) {
    if let Some(call) = node.cast::<ast::FuncCall>() {
        let callee = call.callee().to_untyped().full_text();
        let callee = callee.trim();
        let compact: String = callee.chars().filter(|c| !c.is_whitespace()).collect();
        let mark = if compact == "pagebreak" {
            Some(PAGE_BREAK_MARK)
        } else if compact == "counter(page).update" {
            Some(RESTART_MARK)
        } else {
            None
        };
        if let Some(mark) = mark {
            let start = node.offset();
            edits.push((start, start + node.len(), mark));
            return;
        }
    }
    for child in node.children() {
        page_marks(&child, edits);
    }
}

/// `Some(level)` for a show rule whose selector is `heading` or
/// `heading.where(level: N)`; `Some(None)` for a bare `heading`.
fn heading_rule_level(node: &SyntaxNode) -> Option<Option<u8>> {
    let rule = node.cast::<ast::ShowRule>()?;
    let selector = rule.selector()?.to_untyped().full_text();
    let selector = selector.trim();
    if !selector.starts_with("heading") {
        return None;
    }
    let level = selector.split("level:").nth(1).and_then(|rest| {
        rest.trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .ok()
    });
    Some(level)
}

fn read_look(rule: &str) -> HeadingLook {
    let compact: String = rule.chars().filter(|c| !c.is_whitespace()).collect();
    HeadingLook {
        center: compact.contains("align(center") || compact.contains("align:center"),
        right: compact.contains("align(right") || compact.contains("align:right"),
        italic: compact.contains("style:\"italic\"") || compact.contains("emph("),
        bold: compact.contains("weight:\"bold\"") || compact.contains("strong("),
        upper: compact.contains("upper("),
        smallcaps: compact.contains("smallcaps("),
        size: compact.split("size:").nth(1).and_then(parse_size),
    }
}

fn parse_size(s: &str) -> Option<Size> {
    let num: String = s
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let value: f64 = num.parse().ok()?;
    let unit = &s[num.len()..];
    if unit.starts_with("pt") {
        Some(Size::Pt(value))
    } else if unit.starts_with("em") {
        Some(Size::Em(value))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_heading_show_rules_and_reads_their_look() {
        let doc = "#set text(size: 12pt)\n\
                   #show heading.where(level: 1): it => block[\n  #align(center)[#text(weight: \"bold\")[#it.body]]\n]\n\
                   #show heading.where(level: 2): it => text(style: \"italic\", size: 1.1em, it.body)\n\
                   #show link: underline\n\
                   = Title\nBody.\n";
        let (out, looks) = prepare(doc);
        assert!(!out.contains("show heading"), "{out}");
        assert!(out.contains("#show link: underline"));
        assert!(out.contains("= Title\nBody."));
        assert_eq!(looks.len(), 2);
        assert_eq!(looks[0].0, Some(1));
        assert!(looks[0].1.center && looks[0].1.bold && !looks[0].1.italic);
        assert_eq!(looks[1].0, Some(2));
        assert!(looks[1].1.italic);
        assert_eq!(looks[1].1.size, Some(Size::Em(1.1)));
    }

    #[test]
    fn leaves_nested_and_non_heading_rules_alone() {
        let doc = "#let f(body) = { show heading: set text(red); body }\n#show strong: emph\n";
        let (out, looks) = prepare(doc);
        assert!(out.contains(doc));
        assert!(looks.is_empty());
    }
}
