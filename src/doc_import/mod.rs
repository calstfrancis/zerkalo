//! Document import that doesn't need pandoc.
//!
//! `.docx` and `.odt` are ZIP archives of XML and `.md` is text, so the three
//! formats people actually import most can be converted in-process. Only
//! LaTeX, EPUB, RTF and HTML still hand off to pandoc — which, in the flatpak,
//! means a tool installed outside the sandbox that most users won't have.
//!
//! Every reader produces the same small [`Block`]/[`Inline`] model and one
//! emitter turns that into Typst, so escaping and spacing are decided once
//! rather than three times.

pub mod docx;
pub mod markdown;
pub mod odt;
pub mod zotero;

use std::path::Path;

/// An image lifted out of a source document, to be written next to the result.
#[derive(Debug, Clone, PartialEq)]
pub struct Media {
    /// Filename relative to the document's media folder.
    pub name: String,
    pub bytes: Vec<u8>,
}

/// The most one part of a Word/OpenDocument archive may inflate to. A few
/// kilobytes of zip can claim gigabytes, so nothing is read without a cap.
const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
const MAX_MEDIA_FILES: usize = 500;
const MAX_MEDIA_TOTAL: usize = 256 * 1024 * 1024;

/// Reads at most `MAX_ENTRY_BYTES` from `r`; `None` if there is more.
pub(crate) fn read_capped(r: impl std::io::Read) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut buf = Vec::new();
    r.take(MAX_ENTRY_BYTES + 1).read_to_end(&mut buf).ok()?;
    (buf.len() as u64 <= MAX_ENTRY_BYTES).then_some(buf)
}

/// Adds an image and returns the name it was stored under: the file name only
/// (never a path), and never one already used — two images both called
/// `image1.png` would otherwise overwrite each other. `None` once the import
/// has more images than it will take.
pub(crate) fn add_media(media: &mut Vec<Media>, raw_name: &str, bytes: Vec<u8>) -> Option<String> {
    let total: usize = media.iter().map(|m| m.bytes.len()).sum();
    if media.len() >= MAX_MEDIA_FILES || total + bytes.len() > MAX_MEDIA_TOTAL {
        return None;
    }
    let base = raw_name.rsplit(['/', '\\']).next().unwrap_or("");
    let base = if base.is_empty() || base.chars().all(|c| c == '.') {
        "image"
    } else {
        base
    };
    let (stem, ext) = match base.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s, format!(".{e}")),
        _ => (base, String::new()),
    };
    let mut name = base.to_string();
    let mut n = 2;
    while media.iter().any(|m| m.name == name) {
        name = format!("{stem}-{n}{ext}");
        n += 1;
    }
    media.push(Media {
        name: name.clone(),
        bytes,
    });
    Some(name)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Inline {
    Text(String),
    Bold(Vec<Inline>),
    Italic(Vec<Inline>),
    Code(String),
    Link {
        href: String,
        body: Vec<Inline>,
    },
    /// A hard line break inside a paragraph.
    Break,
    /// Wraps inlines that came from a track-changes run (Word's
    /// `<w:ins>`/`<w:del>`, ODT's `<text:change>`). Renders exactly like
    /// untracked content — Typst has no track-changes markup, so the
    /// proposed text is simply inlined for the reader to see in context —
    /// the wrapping exists only so [`collect_tracked_changes`] can later
    /// flatten it into `Imported::tracked_changes` for the comments sidebar.
    Tracked {
        kind: crate::comments::SuggestionKind,
        body: Vec<Inline>,
    },
    /// A footnote (or endnote) at this point, as its paragraphs.
    Footnote(Vec<Vec<Inline>>),
    /// A citation a reference manager wrote, with one or more sources.
    Cite(Vec<zotero::CiteItem>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        body: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    List {
        ordered: bool,
        items: Vec<Vec<Block>>,
    },
    Quote(Vec<Block>),
    Code {
        lang: Option<String>,
        text: String,
    },
    Table {
        rows: Vec<Vec<Vec<Inline>>>,
    },
    Image {
        src: String,
        alt: String,
    },
    Rule,
}

/// What a reader produces: the document's blocks plus any embedded images.
#[derive(Debug, Default)]
pub struct Imported {
    pub blocks: Vec<Block>,
    pub media: Vec<Media>,
    /// Anything the reader understood but couldn't represent, surfaced in the
    /// preview so the conversion doesn't quietly lose things.
    pub notes: Vec<String>,
    /// Track-changes runs found while parsing, flattened to plain text, in
    /// document order — the import flow locates each one's exact text in the
    /// rendered Typst output to anchor a [`crate::comments::Suggestion`].
    /// Only DOCX populates this today; ODT/Markdown default to empty.
    pub tracked_changes: Vec<TrackedChange>,
    /// The citation style Zotero kept in a Word file, when it kept one.
    pub cite_prefs: Option<zotero::DocPrefs>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrackedChange {
    pub kind: crate::comments::SuggestionKind,
    pub text: String,
}

/// Flattens every [`Inline::Tracked`] span found anywhere in `blocks`, in
/// document order, to plain text (markup like bold/italic stripped, since
/// the search this feeds is a substring match against escaped Typst output
/// where those characters render differently).
pub fn collect_tracked_changes(blocks: &[Block]) -> Vec<TrackedChange> {
    let mut out = Vec::new();
    collect_tracked_in_blocks(blocks, &mut out);
    out
}

fn collect_tracked_in_blocks(blocks: &[Block], out: &mut Vec<TrackedChange>) {
    for block in blocks {
        match block {
            Block::Heading { body, .. } | Block::Paragraph(body) => {
                collect_tracked_in_inlines(body, out)
            }
            Block::List { items, .. } => {
                for item in items {
                    collect_tracked_in_blocks(item, out);
                }
            }
            Block::Quote(inner) => collect_tracked_in_blocks(inner, out),
            Block::Table { rows } => {
                for row in rows {
                    for cell in row {
                        collect_tracked_in_inlines(cell, out);
                    }
                }
            }
            Block::Code { .. } | Block::Image { .. } | Block::Rule => {}
        }
    }
}

fn collect_tracked_in_inlines(inlines: &[Inline], out: &mut Vec<TrackedChange>) {
    for item in inlines {
        match item {
            Inline::Tracked { kind, body } => {
                let mut text = String::new();
                flatten_inline_plain(body, &mut text);
                if !text.is_empty() {
                    out.push(TrackedChange {
                        kind: kind.clone(),
                        text,
                    });
                }
                // Handles a tracked span nested inside another (rare, but
                // possible if a document has overlapping revisions) as a
                // second, separate entry.
                collect_tracked_in_inlines(body, out);
            }
            Inline::Bold(inner) | Inline::Italic(inner) => collect_tracked_in_inlines(inner, out),
            Inline::Link { body, .. } => collect_tracked_in_inlines(body, out),
            Inline::Footnote(paras) => {
                for p in paras {
                    collect_tracked_in_inlines(p, out);
                }
            }
            Inline::Text(_) | Inline::Code(_) | Inline::Break | Inline::Cite(_) => {}
        }
    }
}

fn flatten_inline_plain(inlines: &[Inline], out: &mut String) {
    for item in inlines {
        match item {
            Inline::Text(t) | Inline::Code(t) => out.push_str(t),
            Inline::Bold(inner) | Inline::Italic(inner) => flatten_inline_plain(inner, out),
            Inline::Link { body, .. } => flatten_inline_plain(body, out),
            Inline::Tracked { body, .. } => flatten_inline_plain(body, out),
            Inline::Break => out.push('\n'),
            Inline::Footnote(paras) => {
                for p in paras {
                    flatten_inline_plain(p, out);
                }
            }
            Inline::Cite(_) => {}
        }
    }
}

/// Characters that start Typst markup and so must be escaped in body text.
///
/// Missing one doesn't produce a visible mistake — it produces a document that
/// fails to compile, or silently changes meaning (`*` turning a price into bold
/// text), which is the failure mode users can least diagnose.
///
/// `pub(crate)`: the import flow also needs it to find a tracked change's
/// plain text inside the escaped Typst output it produced.
pub(crate) fn escape_text(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, &c) in chars.iter().enumerate() {
        let next = chars.get(i + 1).copied();
        let at_start = i == 0;
        match c {
            '\\' => out.push_str("\\\\"),
            '#' | '$' | '*' | '_' | '`' | '<' | '>' | '@' | '=' | '[' | ']' | '~' => {
                out.push('\\');
                out.push(c);
            }
            // `//` starts a comment that would swallow the rest of the line; a
            // leading `/ ` or `- ` / `+ ` / `1. ` starts a term or list item.
            '/' if next == Some('/') || (at_start && next == Some(' ')) => out.push_str("\\/"),
            '-' | '+' if at_start && next == Some(' ') => {
                out.push('\\');
                out.push(c);
            }
            '.' if next == Some(' ') && i > 0 && chars[..i].iter().all(char::is_ascii_digit) => {
                out.push_str("\\.")
            }
            _ => out.push(c),
        }
    }
    out
}

/// Writes a citation as `@key` or `@key[supplement]`, falling back to
/// `#cite(...)` where the shorthand can't say it: a year-only citation, a key
/// Typst's `@` can't spell, or text straight after that would run into the key.
fn emit_cite(items: &[zotero::CiteItem], next: &str, out: &mut String) {
    let label_safe = |k: &str| {
        k.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ':' | '.'))
            && !k.ends_with(['.', ':'])
            && k.chars().next().is_some_and(char::is_alphanumeric)
    };
    let joins = |s: &str| {
        let mut cs = s.chars();
        match cs.next() {
            Some(c) if c.is_alphanumeric() || matches!(c, '_' | '-') => true,
            Some('.' | ':') => cs
                .next()
                .is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '-')),
            _ => false,
        }
    };
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let after = if i + 1 == items.len() { next } else { " " };
        let supplement = item.supplement.as_deref().map(escape_text);
        let shorthand =
            !item.year_only && label_safe(&item.key) && (supplement.is_some() || !joins(after));
        if shorthand {
            out.push('@');
            out.push_str(&item.key);
            if let Some(s) = supplement {
                out.push_str(&format!("[{s}]"));
            }
            continue;
        }
        let target = if label_safe(&item.key) {
            format!("<{}>", item.key)
        } else {
            format!("label(\"{}\")", crate::typst_text::string_body(&item.key))
        };
        out.push_str(&format!("#cite({target}"));
        if item.year_only {
            out.push_str(", form: \"year\"");
        }
        if let Some(s) = supplement {
            out.push_str(&format!(", supplement: [{s}]"));
        }
        out.push(')');
        // `#cite(...)` would run on into `(…)` or `.word` after it.
        if after.starts_with(['(', '.']) {
            out.push(';');
        }
    }
}

fn emit_inlines(items: &[Inline], out: &mut String) {
    for (n, item) in items.iter().enumerate() {
        match item {
            Inline::Cite(cite) => {
                let next = match items.get(n + 1) {
                    Some(Inline::Text(t)) => t.as_str(),
                    _ => "",
                };
                emit_cite(cite, next, out);
            }
            Inline::Text(t) => out.push_str(&escape_text(t)),
            Inline::Bold(inner) => {
                out.push('*');
                emit_inlines(inner, out);
                out.push('*');
            }
            Inline::Italic(inner) => {
                out.push('_');
                emit_inlines(inner, out);
                out.push('_');
            }
            Inline::Code(t) => {
                // One longer than the longest run of backticks in the content,
                // so the delimiter can't appear inside it.
                let longest_run = t
                    .split(|c| c != '`')
                    .map(|run| run.len())
                    .max()
                    .unwrap_or(0);
                let ticks = "`".repeat(longest_run + 1);
                out.push_str(&ticks);
                out.push_str(t);
                out.push_str(&ticks);
            }
            Inline::Link { href, body } => {
                out.push_str(&format!(
                    "#link(\"{}\")[",
                    crate::typst_text::string_body(href)
                ));
                emit_inlines(body, out);
                out.push(']');
            }
            Inline::Break => out.push_str(" \\\n"),
            Inline::Tracked { body, .. } => emit_inlines(body, out),
            Inline::Footnote(paras) => {
                // A note's text never starts with a space, which would sit
                // between the mark and the note's first word.
                out.push_str("#footnote[");
                for (i, p) in paras.iter().enumerate() {
                    if i > 0 {
                        out.push_str("\n\n");
                    }
                    let mut text = String::new();
                    emit_inlines(p, &mut text);
                    out.push_str(text.trim());
                }
                out.push(']');
            }
        }
    }
}

fn emit_blocks(blocks: &[Block], out: &mut String, depth: usize) {
    for block in blocks {
        match block {
            Block::Heading { level, body } => {
                out.push_str(&"=".repeat((*level).clamp(1, 6) as usize));
                out.push(' ');
                emit_inlines(body, out);
                out.push_str("\n\n");
            }
            Block::Paragraph(body) => {
                let mut text = String::new();
                emit_inlines(body, &mut text);
                if !text.trim().is_empty() {
                    out.push_str(text.trim_end());
                    out.push_str("\n\n");
                }
            }
            Block::List { ordered, items } => {
                for item in items {
                    let marker = if *ordered { "+" } else { "-" };
                    let indent = "  ".repeat(depth);
                    let mut inner = String::new();
                    // Rendered at the *same* depth: the continuation prefix
                    // below supplies this level's indentation, so passing
                    // depth + 1 here indented nested content twice.
                    emit_blocks(item, &mut inner, depth);
                    let inner = inner.trim_end().to_string();
                    // Continuation lines line up under the marker so nested
                    // content stays part of the same item. Blank lines are
                    // dropped — in Typst an empty line ends the list item, so
                    // keeping them would split one item into several lists.
                    let mut lines = inner.lines().filter(|l| !l.trim().is_empty());
                    if let Some(first) = lines.next() {
                        out.push_str(&format!("{indent}{marker} {first}\n"));
                        for line in lines {
                            out.push_str(&format!("{indent}  {line}\n"));
                        }
                    }
                }
                out.push('\n');
            }
            Block::Quote(inner) => {
                let mut text = String::new();
                emit_blocks(inner, &mut text, depth);
                out.push_str("#quote(block: true)[\n");
                for line in text.trim_end().lines() {
                    out.push_str(&format!("  {line}\n"));
                }
                out.push_str("]\n\n");
            }
            Block::Code { lang, text } => {
                let fence = "`".repeat(
                    text.lines()
                        .map(|l| l.matches("```").count())
                        .max()
                        .unwrap_or(0)
                        * 3
                        + 3,
                );
                out.push_str(&fence);
                if let Some(l) = lang {
                    out.push_str(l);
                }
                out.push('\n');
                out.push_str(text.trim_end_matches('\n'));
                out.push('\n');
                out.push_str(&fence);
                out.push_str("\n\n");
            }
            Block::Table { rows } => {
                let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
                out.push_str(&format!("#table(\n  columns: {cols},\n"));
                for row in rows {
                    out.push_str("  ");
                    for cell in row {
                        let mut text = String::new();
                        emit_inlines(cell, &mut text);
                        out.push_str(&format!("[{}], ", text.trim()));
                    }
                    // Pad short rows — Typst requires every cell position.
                    for _ in row.len()..cols {
                        out.push_str("[], ");
                    }
                    out.push('\n');
                }
                out.push_str(")\n\n");
            }
            Block::Image { src, alt } => {
                out.push_str(&format!(
                    "#figure(\n  image(\"{}\"),\n  caption: [{}],\n)\n\n",
                    crate::typst_text::string_body(src),
                    escape_text(alt),
                ));
            }
            Block::Rule => out.push_str("#line(length: 100%)\n\n"),
        }
    }
}

/// Renders an imported document as Typst body text (no template preamble —
/// the caller splices this into whatever template applies).
pub fn to_typst(doc: &Imported) -> String {
    let mut out = String::new();
    emit_blocks(&doc.blocks, &mut out, 0);
    while out.ends_with("\n\n\n") {
        out.pop();
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// True when this file can be converted in-process, with no pandoc.
pub fn handles(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .as_deref(),
        Some("docx") | Some("odt") | Some("md") | Some("markdown")
    )
}

/// Converts `path` in-process. Returns `None` when the format isn't one of
/// ours, so the caller can fall back to pandoc.
pub fn import(path: &Path) -> Option<Result<Imported, String>> {
    let ext = path.extension().and_then(|e| e.to_str())?.to_lowercase();
    match ext.as_str() {
        "docx" => Some(docx::read(path)),
        "odt" => Some(odt::read(path)),
        "md" | "markdown" => Some(
            std::fs::read_to_string(path)
                .map_err(|e| format!("Couldn't read the file: {e}"))
                .map(|text| markdown::read(&text)),
        ),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn body_text_is_escaped_so_it_cannot_become_markup() {
        // Unescaped, a price list or an email address silently turns into
        // emphasis, a function call, or a document that won't compile at all.
        let doc = Imported {
            blocks: vec![Block::Paragraph(vec![Inline::Text(
                "Costs $5 *each*, mail a@b.com #now [ok]".into(),
            )])],
            ..Default::default()
        };
        let out = to_typst(&doc);
        assert!(out.contains("\\$5"), "got: {out}");
        assert!(out.contains("\\*each\\*"), "got: {out}");
        assert!(out.contains("a\\@b.com"), "got: {out}");
        assert!(out.contains("\\#now"), "got: {out}");
        assert!(out.contains("\\[ok\\]"), "got: {out}");
    }

    #[test]
    fn a_backslash_is_escaped_before_anything_else() {
        let doc = Imported {
            blocks: vec![Block::Paragraph(vec![Inline::Text("a\\b".into())])],
            ..Default::default()
        };
        assert!(to_typst(&doc).contains("a\\\\b"));
    }

    #[test]
    fn headings_clamp_to_typsts_range() {
        let doc = Imported {
            blocks: vec![
                Block::Heading {
                    level: 1,
                    body: vec![Inline::Text("One".into())],
                },
                Block::Heading {
                    level: 9,
                    body: vec![Inline::Text("Deep".into())],
                },
            ],
            ..Default::default()
        };
        let out = to_typst(&doc);
        assert!(out.contains("= One"));
        assert!(out.contains("====== Deep"), "got: {out}");
    }

    #[test]
    fn a_table_pads_short_rows_so_the_cell_count_matches() {
        // Typst needs every position filled; a ragged row otherwise shifts
        // every following cell into the wrong column.
        let doc = Imported {
            blocks: vec![Block::Table {
                rows: vec![
                    vec![
                        vec![Inline::Text("a".into())],
                        vec![Inline::Text("b".into())],
                    ],
                    vec![vec![Inline::Text("c".into())]],
                ],
            }],
            ..Default::default()
        };
        let out = to_typst(&doc);
        assert!(out.contains("columns: 2"), "got: {out}");
        assert_eq!(out.matches('[').count(), 4, "row should be padded: {out}");
    }

    #[test]
    fn inline_code_picks_a_fence_the_content_cannot_break() {
        let doc = Imported {
            blocks: vec![Block::Paragraph(vec![Inline::Code("a ` b".into())])],
            ..Default::default()
        };
        let out = to_typst(&doc);
        assert!(out.contains("``a ` b``"), "got: {out}");
    }

    #[test]
    fn inline_code_fence_clears_the_longest_run_of_backticks() {
        let doc = Imported {
            blocks: vec![Block::Paragraph(vec![Inline::Code("a `` b ` c".into())])],
            ..Default::default()
        };
        let out = to_typst(&doc);
        assert!(out.contains("```a `` b ` c```"), "got: {out}");
    }

    #[test]
    fn nested_lists_indent_under_their_parent() {
        let doc = Imported {
            blocks: vec![Block::List {
                ordered: false,
                items: vec![vec![
                    Block::Paragraph(vec![Inline::Text("outer".into())]),
                    Block::List {
                        ordered: true,
                        items: vec![vec![Block::Paragraph(vec![Inline::Text("inner".into())])]],
                    },
                ]],
            }],
            ..Default::default()
        };
        let out = to_typst(&doc);
        assert!(out.contains("- outer"), "got: {out}");
        assert!(
            out.contains("  + inner"),
            "nested item should indent: {out}"
        );
    }

    #[test]
    #[ignore = "manual: prints a full conversion for eyeballing"]
    fn show_a_full_markdown_conversion() {
        let md = [
            "# Report",
            "",
            "Intro with **bold**, *italic*, and a [link](https://x.co).",
            "",
            "## Findings",
            "",
            "- first item",
            "- second item",
            "  - nested",
            "",
            "1. step one",
            "2. step two",
            "",
            "| Name | Value |",
            "|---|---|",
            "| a | $5 |",
            "",
            "> A quotation.",
            "",
            "```rust",
            "let x = 1;",
            "```",
            "",
            "Costs $10 and mentions me@example.com.",
        ]
        .join("\n");
        println!("=== TYPST OUTPUT ===\n{}", to_typst(&markdown::read(&md)));
    }

    /// The conversion is only worth anything if Typst accepts the result, so
    /// this compiles it for real rather than asserting on the text.
    pub(crate) fn assert_compiles(body: &str) {
        let dir = std::env::temp_dir().join(format!(
            "zerkalo_import_compile_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("doc.typ");
        std::fs::write(&path, body).unwrap();
        let result = crate::compiler::compile_to_pdf_bytes(
            &path,
            &std::collections::HashMap::new(),
            &std::collections::HashMap::new(),
            None,
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            result.is_ok(),
            "converted document must compile:\n{body}\n\nerror: {:?}",
            result.err()
        );
    }

    #[test]
    fn a_converted_markdown_document_compiles() {
        let md = [
            "# Report",
            "",
            "Text with **bold**, *italic*, `code`, and a [link](https://x.co).",
            "",
            "- first item",
            "- second item",
            "  - nested",
            "",
            "1. step one",
            "2. step two",
            "",
            "| Name | Value |",
            "|---|---|",
            "| a | $5 |",
            "",
            "> A quotation.",
            "",
            "```rust",
            "let x = 1;",
            "```",
            "",
            "---",
            "",
            "Costs $10, mentions me@example.com, uses #hash and *stars*.",
        ]
        .join("\n");
        assert_compiles(&to_typst(&markdown::read(&md)));
    }

    #[test]
    fn text_that_looks_like_typst_markup_still_compiles() {
        // The escaping exists so a document full of these characters converts
        // into something Typst accepts rather than a syntax error.
        let md = r#"Prices: $5, $10. Email a@b.com. Code #let x = 1. Brackets [a] <b>.
Backslash \ and underscore _mid_word_ and asterisk 2*3=6."#;
        assert_compiles(&to_typst(&markdown::read(md)));
    }

    #[test]
    fn the_formats_we_handle_are_the_ones_that_skip_pandoc() {
        for good in ["a.docx", "a.odt", "a.md", "a.MARKDOWN"] {
            assert!(
                handles(Path::new(good)),
                "{good} should be handled natively"
            );
        }
        for pandoc in ["a.tex", "a.epub", "a.rtf", "a.html"] {
            assert!(
                !handles(Path::new(pandoc)),
                "{pandoc} should fall back to pandoc"
            );
        }
    }
}

#[cfg(test)]
mod escape_tests {
    use super::escape_text;

    fn is_plain_text(escaped: &str) -> bool {
        let root = typst::syntax::parse(escaped);
        root.errors_and_warnings().0.is_empty()
            && !root.children().any(|c| {
                !matches!(
                    c.kind(),
                    typst::syntax::SyntaxKind::Text
                        | typst::syntax::SyntaxKind::Space
                        | typst::syntax::SyntaxKind::Escape
                        | typst::syntax::SyntaxKind::SmartQuote
                        | typst::syntax::SyntaxKind::Shorthand
                )
            })
    }

    #[test]
    fn imported_text_never_turns_into_markup_or_a_comment() {
        for text in [
            "keep // this too",
            "see https://example.org/a//b",
            "/ term",
            "- item",
            "+ item",
            "1. item",
            "about ~5 units",
            "price $5 #1",
        ] {
            assert!(
                is_plain_text(&escape_text(text)),
                "{text:?} -> {:?}",
                escape_text(text)
            );
        }
    }

    #[test]
    fn ordinary_slashes_and_numbers_are_left_alone() {
        assert_eq!(escape_text("and/or 3.5 x-ray"), "and/or 3.5 x-ray");
    }
}

#[cfg(test)]
mod media_tests {
    use super::*;

    #[test]
    fn images_with_the_same_name_keep_both() {
        let mut m = Vec::new();
        assert_eq!(
            add_media(&mut m, "word/media/image1.png", vec![1]).unwrap(),
            "image1.png"
        );
        assert_eq!(
            add_media(&mut m, "other/image1.png", vec![2]).unwrap(),
            "image1-2.png"
        );
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn a_media_name_is_only_ever_a_file_name() {
        let mut m = Vec::new();
        assert_eq!(
            add_media(&mut m, "../../etc/passwd", vec![]).unwrap(),
            "passwd"
        );
        assert_eq!(add_media(&mut m, "..", vec![]).unwrap(), "image");
        assert_eq!(add_media(&mut m, "a\\b.png", vec![]).unwrap(), "b.png");
    }

    #[test]
    fn an_oversized_entry_is_refused() {
        struct Endless;
        impl std::io::Read for Endless {
            fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
                b.fill(0);
                Ok(b.len())
            }
        }
        assert!(read_capped(Endless).is_none());
        assert_eq!(read_capped(&b"abc"[..]).unwrap(), b"abc");
    }
}
