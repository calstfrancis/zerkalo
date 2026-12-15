//! `.docx` → the shared import model.
//!
//! A .docx is a ZIP holding `word/document.xml`. Paragraphs are `<w:p>`, runs
//! of consistently-formatted text are `<w:r>`, and a paragraph's role (heading,
//! list item, quote) comes from the style it names in `<w:pStyle>` plus its
//! `<w:numPr>` numbering reference.

use std::collections::HashMap;
use std::path::Path;

use crate::comments::SuggestionKind;

use super::{Block, Imported, Inline, Media};

/// Reads one entry out of a ZIP as bytes.
fn read_entry(zip: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<Vec<u8>> {
    super::read_capped(zip.by_name(name).ok()?)
}

/// Maps a Word style id to a heading level, e.g. `Heading2` / `heading 2` → 2.
///
/// Word writes the style id without a space and the style *name* with one, and
/// localised builds vary further, so both spellings are accepted.
fn heading_level_from_style(style: &str) -> Option<u8> {
    let lower = style.to_lowercase().replace([' ', '-', '_'], "");
    let rest = lower.strip_prefix("heading")?;
    rest.parse::<u8>().ok().filter(|n| (1..=9).contains(n))
}

fn is_quote_style(style: &str) -> bool {
    let lower = style.to_lowercase().replace([' ', '-', '_'], "");
    lower == "quote" || lower == "intensequote" || lower == "blockquote"
}

/// A document's footnotes and endnotes by id, each as its paragraphs.
#[derive(Default)]
struct Notes {
    footnotes: HashMap<String, Vec<Vec<Inline>>>,
    endnotes: HashMap<String, Vec<Vec<Inline>>>,
}

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

/// Reads `word/footnotes.xml` or `word/endnotes.xml` (`kind` is `footnote` or
/// `endnote`) into id → paragraphs. The separator entries Word keeps there have
/// no text and drop out.
fn read_notes(
    zip: &mut zip::ZipArchive<std::fs::File>,
    part: &str,
    kind: &str,
    rels: &HashMap<String, String>,
    unreadable: &mut usize,
) -> HashMap<String, Vec<Vec<Inline>>> {
    let mut map = HashMap::new();
    let Some(text) = read_entry(zip, part).and_then(|b| String::from_utf8(b).ok()) else {
        return map;
    };
    let Ok(doc) = roxmltree::Document::parse(&text) else {
        return map;
    };
    let none = Notes::default();
    for note in doc.descendants().filter(|n| n.tag_name().name() == kind) {
        let Some(id) = note.attribute((W, "id")) else {
            continue;
        };
        let mut fields = Fields::default();
        let paras: Vec<Vec<Inline>> = note
            .children()
            .filter(|c| c.tag_name().name() == "p")
            .map(|p| paragraph_inlines(p, rels, &none, &mut fields))
            .filter(|p| !p.is_empty())
            .collect();
        *unreadable += fields.unreadable;
        if !paras.is_empty() {
            map.insert(id.to_string(), paras);
        }
    }
    map
}

/// Where the reader is among Word's fields, which can run across runs and,
/// for a bibliography, across paragraphs. A field is `fldChar begin`, its
/// instruction in `instrText`, `fldChar separate`, the text it shows, and
/// `fldChar end`; fields can nest.
#[derive(Default)]
struct Fields {
    depth: usize,
    instr: String,
    in_instr: bool,
    /// Inside the shown text of a field that was replaced, so it's skipped.
    hide: bool,
    /// Citation fields whose data couldn't be read; their text comes in as is.
    unreadable: usize,
    cites: usize,
}

impl Fields {
    /// Follows a run's field marks. False when the run's text isn't part of
    /// the document as it comes in.
    fn run(&mut self, r: roxmltree::Node, out: &mut Vec<Inline>) -> bool {
        for c in r.children() {
            match c.tag_name().name() {
                "fldChar" => match c.attribute((W, "fldCharType")) {
                    Some("begin") => {
                        self.depth += 1;
                        if self.depth == 1 {
                            self.instr.clear();
                            self.in_instr = true;
                        }
                    }
                    Some("separate") if self.depth == 1 && self.in_instr => {
                        self.in_instr = false;
                        self.open(out);
                    }
                    Some("end") => {
                        if self.depth == 1 {
                            if self.in_instr {
                                self.in_instr = false;
                                self.open(out);
                            }
                            self.hide = false;
                        }
                        self.depth = self.depth.saturating_sub(1);
                    }
                    _ => {}
                },
                "instrText" if self.depth == 1 && self.in_instr => {
                    self.instr.push_str(c.text().unwrap_or(""))
                }
                _ => {}
            }
        }
        !self.hide && !self.in_instr
    }

    /// The instruction is complete: a citation takes the place of the text the
    /// field shows, and a bibliography's text is left out, since Typst writes it.
    fn open(&mut self, out: &mut Vec<Inline>) {
        let instr = std::mem::take(&mut self.instr);
        self.apply(&instr, out);
    }

    fn apply(&mut self, instr: &str, out: &mut Vec<Inline>) {
        match super::zotero::classify(instr) {
            super::zotero::Field::Citation(items) => {
                out.push(Inline::Cite(items));
                self.cites += 1;
                self.hide = true;
            }
            super::zotero::Field::Bibliography => self.hide = true,
            super::zotero::Field::Unreadable => self.unreadable += 1,
            super::zotero::Field::Other => {}
        }
    }
}

/// Collects the inline runs of one `<w:p>`.
fn paragraph_inlines(
    p: roxmltree::Node,
    rels: &HashMap<String, String>,
    notes: &Notes,
    fields: &mut Fields,
) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::new();

    for node in p.descendants() {
        match node.tag_name().name() {
            "r" if !matches!(
                node.parent().map(|n| n.tag_name().name()),
                Some("hyperlink") | Some("ins") | Some("del") | Some("fldSimple")
            ) =>
            {
                if fields.run(node, &mut out) {
                    push_run(node, notes, &mut out);
                }
            }
            // A field written in one piece; its runs are the text it shows.
            "fldSimple" => {
                let hide_before = fields.hide;
                if !hide_before {
                    fields.apply(node.attribute((W, "instr")).unwrap_or(""), &mut out);
                }
                let replaced = fields.hide && !hide_before;
                fields.hide = hide_before;
                if !replaced && !fields.hide {
                    for r in node.children().filter(|c| c.tag_name().name() == "r") {
                        push_run(r, notes, &mut out);
                    }
                }
            }
            // <w:ins>/<w:del> wrap the runs of an inserted or deleted span.
            // Only their direct <w:r> children are gathered here — the same
            // runs are also visited by the "r" arm above as the outer
            // descendants() walk reaches them, but the guard there excludes
            // an ins/del parent, so this is the only place they're read.
            "ins" | "del" => {
                let kind = if node.tag_name().name() == "ins" {
                    SuggestionKind::Insertion
                } else {
                    SuggestionKind::Deletion
                };
                let mut body = Vec::new();
                for r in node.children().filter(|c| c.tag_name().name() == "r") {
                    if fields.run(r, &mut body) {
                        push_run(r, notes, &mut body);
                    }
                }
                if !body.is_empty() {
                    out.push(Inline::Tracked { kind, body });
                }
            }
            "hyperlink" => {
                let href = node
                    .attribute((
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                        "id",
                    ))
                    .and_then(|id| rels.get(id))
                    .cloned();
                let mut body = Vec::new();
                for r in node.descendants().filter(|n| n.tag_name().name() == "r") {
                    if fields.run(r, &mut body) {
                        push_run(r, notes, &mut body);
                    }
                }
                if body.is_empty() {
                    continue;
                }
                match href {
                    Some(href) => out.push(Inline::Link { href, body }),
                    None => out.extend(body),
                }
            }
            "br" => out.push(Inline::Break),
            _ => {}
        }
    }
    out
}

/// Turns one `<w:r>` into inlines, honouring bold/italic on its run properties. A
/// footnote or endnote reference becomes the note itself, at that point.
fn push_run(r: roxmltree::Node, notes: &Notes, out: &mut Vec<Inline>) {
    for child in r.children() {
        let table = match child.tag_name().name() {
            "footnoteReference" => &notes.footnotes,
            "endnoteReference" => &notes.endnotes,
            _ => continue,
        };
        if let Some(paras) = child.attribute((W, "id")).and_then(|id| table.get(id)) {
            out.push(Inline::Footnote(paras.clone()));
        }
        return;
    }
    let props = r.children().find(|c| c.tag_name().name() == "rPr");
    let has = |name: &str| {
        props
            .map(|p| {
                p.children().any(|c| {
                    c.tag_name().name() == name
                        // <w:b w:val="0"/> switches it back off.
                        && c.attribute((
                            "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
                            "val",
                        ))
                        .map(|v| v != "0" && v != "false")
                        .unwrap_or(true)
                })
            })
            .unwrap_or(false)
    };

    let mut text = String::new();
    for child in r.children() {
        match child.tag_name().name() {
            // Word writes a deleted run's text as <w:delText>, not <w:t>, so
            // that tools reading only <w:t> don't silently double-count it.
            "t" | "delText" => text.push_str(child.text().unwrap_or("")),
            "tab" => text.push('\t'),
            "br" => text.push('\n'),
            _ => {}
        }
    }
    if text.is_empty() {
        return;
    }

    let mut inline = Inline::Text(text);
    if has("i") {
        inline = Inline::Italic(vec![inline]);
    }
    if has("b") {
        inline = Inline::Bold(vec![inline]);
    }
    out.push(inline);
}

/// Reads `word/_rels/document.xml.rels` into id → target, for hyperlinks and
/// images.
fn read_relationships(zip: &mut zip::ZipArchive<std::fs::File>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some(bytes) = read_entry(zip, "word/_rels/document.xml.rels") else {
        return map;
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return map;
    };
    let Ok(doc) = roxmltree::Document::parse(&text) else {
        return map;
    };
    for node in doc
        .descendants()
        .filter(|n| n.tag_name().name() == "Relationship")
    {
        if let (Some(id), Some(target)) = (node.attribute("Id"), node.attribute("Target")) {
            map.insert(id.to_string(), target.to_string());
        }
    }
    map
}

pub fn read(path: &Path) -> Result<Imported, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("Couldn't open the file: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| {
        "This doesn't look like a Word file — it isn't a readable .docx archive.".to_string()
    })?;

    let rels = read_relationships(&mut zip);
    let mut unreadable = 0;
    let notes_in = Notes {
        footnotes: read_notes(
            &mut zip,
            "word/footnotes.xml",
            "footnote",
            &rels,
            &mut unreadable,
        ),
        endnotes: read_notes(
            &mut zip,
            "word/endnotes.xml",
            "endnote",
            &rels,
            &mut unreadable,
        ),
    };
    let cite_prefs = read_entry(&mut zip, "docProps/custom.xml")
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|x| super::zotero::prefs(&x));
    let mut fields = Fields::default();

    let bytes = read_entry(&mut zip, "word/document.xml").ok_or_else(|| {
        "This .docx has no document body (word/document.xml is missing).".to_string()
    })?;
    let text = String::from_utf8(bytes)
        .map_err(|_| "The document's text isn't valid UTF-8.".to_string())?;
    let doc = roxmltree::Document::parse(&text)
        .map_err(|e| format!("The document's XML couldn't be read: {e}"))?;

    let mut blocks: Vec<Block> = Vec::new();
    let mut media: Vec<Media> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    // A run of consecutive list paragraphs is gathered so they become one list
    // rather than one list per line.
    let mut pending_list: Option<(bool, Vec<Vec<Block>>)> = None;

    let body = doc
        .descendants()
        .find(|n| n.tag_name().name() == "body")
        .ok_or_else(|| "This .docx has no document body.".to_string())?;

    for node in body.children() {
        match node.tag_name().name() {
            "p" => {
                let props = node.children().find(|c| c.tag_name().name() == "pPr");
                let style = props
                    .and_then(|p| p.children().find(|c| c.tag_name().name() == "pStyle"))
                    .and_then(|s| {
                        s.attribute((
                            "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
                            "val",
                        ))
                    })
                    .unwrap_or("");
                let is_list = props
                    .map(|p| p.children().any(|c| c.tag_name().name() == "numPr"))
                    .unwrap_or(false);

                let inlines = paragraph_inlines(node, &rels, &notes_in, &mut fields);

                // An image anchored in this paragraph.
                let image_rel = node
                    .descendants()
                    .find(|n| n.tag_name().name() == "blip")
                    .and_then(|b| {
                        b.attribute((
                            "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                            "embed",
                        ))
                    })
                    .and_then(|id| rels.get(id));

                if inlines.is_empty() && image_rel.is_none() {
                    continue;
                }

                let ordered = style.to_lowercase().contains("number");
                if is_list {
                    let entry = pending_list.get_or_insert((ordered, Vec::new()));
                    entry.1.push(vec![Block::Paragraph(inlines)]);
                    continue;
                }
                if let Some((ordered, items)) = pending_list.take() {
                    blocks.push(Block::List { ordered, items });
                }

                if let Some(target) = image_rel {
                    let entry_name = format!("word/{}", target.trim_start_matches("../"));
                    if let Some(data) = read_entry(&mut zip, &entry_name) {
                        if let Some(name) = super::add_media(&mut media, target, data) {
                            blocks.push(Block::Image {
                                src: name,
                                alt: String::new(),
                            });
                        }
                    }
                    if inlines.is_empty() {
                        continue;
                    }
                }

                if let Some(level) = heading_level_from_style(style) {
                    blocks.push(Block::Heading {
                        level,
                        body: inlines,
                    });
                } else if is_quote_style(style) {
                    blocks.push(Block::Quote(vec![Block::Paragraph(inlines)]));
                } else {
                    blocks.push(Block::Paragraph(inlines));
                }
            }
            "tbl" => {
                if let Some((ordered, items)) = pending_list.take() {
                    blocks.push(Block::List { ordered, items });
                }
                let mut rows: Vec<Vec<Vec<Inline>>> = Vec::new();
                for tr in node.children().filter(|c| c.tag_name().name() == "tr") {
                    let mut cells: Vec<Vec<Inline>> = Vec::new();
                    for tc in tr.children().filter(|c| c.tag_name().name() == "tc") {
                        let mut cell: Vec<Inline> = Vec::new();
                        for p in tc.children().filter(|c| c.tag_name().name() == "p") {
                            cell.extend(paragraph_inlines(p, &rels, &notes_in, &mut fields));
                        }
                        cells.push(cell);
                    }
                    if !cells.is_empty() {
                        rows.push(cells);
                    }
                }
                if !rows.is_empty() {
                    blocks.push(Block::Table { rows });
                }
            }
            _ => {}
        }
    }
    if let Some((ordered, items)) = pending_list.take() {
        blocks.push(Block::List { ordered, items });
    }

    // Citation-manager fields keep their formatted text, which comes in, but the
    // link to the reference is in field codes that aren't text. Worth saying, so
    // nobody expects them to follow a change of style. In a notes style the fields
    // sit in the footnotes, so those are checked too.
    let mut lower = text.to_lowercase();
    for part in ["word/footnotes.xml", "word/endnotes.xml"] {
        if let Some(t) = read_entry(&mut zip, part).and_then(|b| String::from_utf8(b).ok()) {
            lower.push_str(&t.to_lowercase());
        }
    }
    unreadable += fields.unreadable;
    let cites = fields.cites
        + notes_in
            .footnotes
            .values()
            .chain(notes_in.endnotes.values())
            .flatten()
            .flatten()
            .filter(|i| matches!(i, Inline::Cite(_)))
            .count();
    if unreadable > 0 {
        notes.push(format!(
            "{unreadable} citation{} from a reference manager couldn't be read, so {} came in \
             as plain text. Replace {} from the Citations panel.",
            if unreadable == 1 { "" } else { "s" },
            if unreadable == 1 { "it" } else { "they" },
            if unreadable == 1 { "it" } else { "them" },
        ));
    } else if cites == 0
        && (lower.contains("zotero")
            || lower.contains("mendeley")
            || lower.contains("addin en.cite"))
    {
        notes.push(
            "This document's citations come from a reference manager. Their text came in \
             as it reads, but not as citations Zerkalo can update: replace them from the \
             Citations panel when you want them to follow your style."
                .into(),
        );
    }
    if blocks.is_empty() {
        return Err("This .docx appears to have no text in it.".to_string());
    }

    let tracked_changes = super::collect_tracked_changes(&blocks);
    Ok(Imported {
        blocks,
        media,
        notes,
        tracked_changes,
        cite_prefs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_styles_are_recognised_in_the_spellings_word_uses() {
        assert_eq!(heading_level_from_style("Heading1"), Some(1));
        assert_eq!(heading_level_from_style("heading 2"), Some(2));
        assert_eq!(heading_level_from_style("Heading-3"), Some(3));
        assert_eq!(heading_level_from_style("Title"), None);
        assert_eq!(heading_level_from_style("Heading0"), None);
        assert_eq!(heading_level_from_style("BodyText"), None);
    }

    #[test]
    fn quote_styles_are_recognised() {
        assert!(is_quote_style("Quote"));
        assert!(is_quote_style("Intense Quote"));
        assert!(!is_quote_style("Heading1"));
    }

    /// Builds a minimal but structurally real .docx in memory.
    fn make_docx(document_xml: &str) -> std::path::PathBuf {
        make_docx_with(document_xml, &[])
    }

    fn make_docx_with(document_xml: &str, parts: &[(&str, &str)]) -> std::path::PathBuf {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!(
            "zerkalo_docx_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.docx");
        let file = std::fs::File::create(&path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts: zip::write::FileOptions<()> = zip::write::FileOptions::default();
        zip.start_file("word/document.xml", opts).unwrap();
        zip.write_all(document_xml.as_bytes()).unwrap();
        for (name, xml) in parts {
            zip.start_file(*name, opts).unwrap();
            zip.write_all(xml.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    fn wrap(inner: &str) -> String {
        format!(
            r#"<?xml version="1.0"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:body>{inner}</w:body></w:document>"#
        )
    }

    #[test]
    fn a_heading_and_a_paragraph_are_read() {
        let path = make_docx(&wrap(
            r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>The Title</w:t></w:r></w:p>
               <w:p><w:r><w:t>Body text here.</w:t></w:r></w:p>"#,
        ));
        let doc = read(&path).expect("should read");
        assert_eq!(
            doc.blocks[0],
            Block::Heading {
                level: 1,
                body: vec![Inline::Text("The Title".into())]
            }
        );
        assert_eq!(
            doc.blocks[1],
            Block::Paragraph(vec![Inline::Text("Body text here.".into())])
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn bold_and_italic_runs_carry_their_formatting() {
        let path = make_docx(&wrap(
            r#"<w:p>
                 <w:r><w:rPr><w:b/></w:rPr><w:t>bold</w:t></w:r>
                 <w:r><w:rPr><w:i/></w:rPr><w:t>italic</w:t></w:r>
                 <w:r><w:rPr><w:b w:val="0"/></w:rPr><w:t>plain</w:t></w:r>
               </w:p>"#,
        ));
        let doc = read(&path).expect("should read");
        let Block::Paragraph(inlines) = &doc.blocks[0] else {
            panic!("expected paragraph")
        };
        assert_eq!(inlines[0], Inline::Bold(vec![Inline::Text("bold".into())]));
        assert_eq!(
            inlines[1],
            Inline::Italic(vec![Inline::Text("italic".into())])
        );
        // w:val="0" turns the property off — treating it as on is a classic
        // OOXML mistake that makes whole documents come out bold.
        assert_eq!(inlines[2], Inline::Text("plain".into()));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn consecutive_list_paragraphs_become_one_list() {
        let path = make_docx(&wrap(
            r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/></w:numPr></w:pPr><w:r><w:t>one</w:t></w:r></w:p>
               <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/></w:numPr></w:pPr><w:r><w:t>two</w:t></w:r></w:p>
               <w:p><w:r><w:t>after</w:t></w:r></w:p>"#,
        ));
        let doc = read(&path).expect("should read");
        match &doc.blocks[0] {
            Block::List { items, .. } => assert_eq!(items.len(), 2, "both items in one list"),
            other => panic!("expected a list, got {other:?}"),
        }
        assert_eq!(
            doc.blocks[1],
            Block::Paragraph(vec![Inline::Text("after".into())])
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_table_is_read_row_by_row() {
        let path = make_docx(&wrap(
            r#"<w:tbl>
                 <w:tr><w:tc><w:p><w:r><w:t>a</w:t></w:r></w:p></w:tc>
                       <w:tc><w:p><w:r><w:t>b</w:t></w:r></w:p></w:tc></w:tr>
               </w:tbl>"#,
        ));
        let doc = read(&path).expect("should read");
        match &doc.blocks[0] {
            Block::Table { rows } => {
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].len(), 2);
            }
            other => panic!("expected a table, got {other:?}"),
        }
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_converted_word_document_compiles() {
        let path = make_docx(&wrap(
            r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Costs &amp; Values</w:t></w:r></w:p>
               <w:p><w:r><w:t>Prices are $5 and $10, mail a@b.com, use #tags.</w:t></w:r></w:p>
               <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/></w:numPr></w:pPr><w:r><w:t>one</w:t></w:r></w:p>
               <w:tbl><w:tr><w:tc><w:p><w:r><w:t>a</w:t></w:r></w:p></w:tc>
                     <w:tc><w:p><w:r><w:t>b</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
        ));
        let doc = read(&path).expect("should read");
        crate::doc_import::tests::assert_compiles(&crate::doc_import::to_typst(&doc));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_file_that_is_not_a_zip_is_reported_in_plain_language() {
        let dir = std::env::temp_dir().join(format!("zerkalo_docx_bad_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("not-really.docx");
        std::fs::write(&path, b"this is just text").unwrap();
        let err = read(&path).expect_err("should fail");
        assert!(err.contains("Word file"), "got: {err}");
        assert!(!err.contains("ZipError"), "internal error leaked: {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_document_is_reported_rather_than_producing_an_empty_file() {
        let path = make_docx(&wrap(""));
        let err = read(&path).expect_err("should fail");
        assert!(err.contains("no text"), "got: {err}");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn an_insertion_run_is_read_as_a_tracked_change_and_kept_in_the_text() {
        let path = make_docx(&wrap(
            r#"<w:p><w:r><w:t>Before </w:t></w:r>
               <w:ins><w:r><w:t>added text</w:t></w:r></w:ins>
               <w:r><w:t> after</w:t></w:r></w:p>"#,
        ));
        let doc = read(&path).expect("should read");
        assert_eq!(doc.tracked_changes.len(), 1);
        assert_eq!(doc.tracked_changes[0].kind, SuggestionKind::Insertion);
        assert_eq!(doc.tracked_changes[0].text, "added text");
        let Block::Paragraph(inlines) = &doc.blocks[0] else {
            panic!("expected paragraph")
        };
        assert!(matches!(
            &inlines[1],
            Inline::Tracked {
                kind: SuggestionKind::Insertion,
                ..
            }
        ));
        let out = super::super::to_typst(&doc);
        assert!(
            out.contains("added text"),
            "insertion should still appear in the rendered text: {out}"
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_deletion_run_uses_deltext_and_is_also_kept_in_the_rendered_text() {
        let path = make_docx(&wrap(
            r#"<w:p><w:del><w:r><w:delText>old phrase</w:delText></w:r></w:del></w:p>"#,
        ));
        let doc = read(&path).expect("should read");
        assert_eq!(doc.tracked_changes.len(), 1);
        assert_eq!(doc.tracked_changes[0].kind, SuggestionKind::Deletion);
        assert_eq!(doc.tracked_changes[0].text, "old phrase");
        let out = super::super::to_typst(&doc);
        assert!(
            out.contains("old phrase"),
            "deletion stays visible until reviewed: {out}"
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_document_with_no_track_changes_has_an_empty_list() {
        let path = make_docx(&wrap(r#"<w:p><w:r><w:t>plain text</w:t></w:r></w:p>"#));
        let doc = read(&path).expect("should read");
        assert!(doc.tracked_changes.is_empty());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_document_with_track_changes_still_compiles() {
        let path = make_docx(&wrap(
            r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Title</w:t></w:r></w:p>
               <w:p><w:r><w:t>Kept. </w:t></w:r>
               <w:ins><w:r><w:t>Added sentence.</w:t></w:r></w:ins>
               <w:del><w:r><w:delText>Removed sentence.</w:delText></w:r></w:del></w:p>"#,
        ));
        let doc = read(&path).expect("should read");
        crate::doc_import::tests::assert_compiles(&crate::doc_import::to_typst(&doc));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn footnotes_and_endnotes_come_in_where_they_were() {
        let footnotes = r#"<?xml version="1.0"?>
<w:footnotes xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:footnote w:type="separator" w:id="-1"><w:p><w:r><w:separator/></w:r></w:p></w:footnote>
<w:footnote w:id="1"><w:p><w:r><w:footnoteRef/></w:r><w:r><w:t xml:space="preserve"> See </w:t></w:r><w:r><w:rPr><w:i/></w:rPr><w:t>The Book</w:t></w:r><w:r><w:t>, 12.</w:t></w:r></w:p>
<w:p><w:r><w:t>A second paragraph.</w:t></w:r></w:p></w:footnote>
</w:footnotes>"#;
        let endnotes = r#"<?xml version="1.0"?>
<w:endnotes xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:endnote w:id="2"><w:p><w:r><w:endnoteRef/></w:r><w:r><w:t>An endnote.</w:t></w:r></w:p></w:endnote>
</w:endnotes>"#;
        let path = make_docx_with(
            &wrap(
                r#"<w:p><w:r><w:t>Claim.</w:t></w:r><w:r><w:rPr><w:rStyle w:val="FootnoteReference"/></w:rPr><w:footnoteReference w:id="1"/></w:r><w:r><w:t xml:space="preserve"> More</w:t></w:r><w:r><w:endnoteReference w:id="2"/></w:r><w:r><w:t>.</w:t></w:r></w:p>"#,
            ),
            &[
                ("word/footnotes.xml", footnotes),
                ("word/endnotes.xml", endnotes),
            ],
        );
        let doc = read(&path).expect("should read");
        let out = crate::doc_import::to_typst(&doc);
        assert!(
            out.contains("Claim.#footnote[See _The Book_, 12.\n\nA second paragraph.] More#footnote[An endnote.]."),
            "{out}"
        );
        assert!(doc.notes.is_empty(), "{:?}", doc.notes);
        crate::doc_import::tests::assert_compiles(&out);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_zotero_field_split_across_runs_becomes_a_citation_and_its_bibliography_drops_out() {
        let json = r#"{"citationID":"x","properties":{"plainCitation":"(Hays 1989, 5)"},"citationItems":[{"id":3,"itemData":{"type":"book","title":"Echoes of Scripture","author":[{"family":"Hays","given":"Richard B."}],"issued":{"date-parts":[[1989]]}},"locator":"5","label":"page"}]}"#
            .replace('"', "&quot;");
        // Word splits an instruction wherever it likes; here, mid-JSON.
        let (a, b) = json.split_at(json.find("itemData").unwrap());
        let doc = wrap(&format!(
            r#"<w:p><w:r><w:t xml:space="preserve">Paul hears Isaiah </w:t></w:r>
               <w:r><w:fldChar w:fldCharType="begin"/></w:r>
               <w:r><w:instrText xml:space="preserve"> ADDIN ZOTERO_ITEM CSL_CITATION {a}</w:instrText></w:r>
               <w:r><w:instrText>{b}</w:instrText></w:r>
               <w:r><w:fldChar w:fldCharType="separate"/></w:r>
               <w:r><w:t>(Hays 1989, 5)</w:t></w:r>
               <w:r><w:fldChar w:fldCharType="end"/></w:r>
               <w:r><w:t>. Then a page field: </w:t></w:r>
               <w:r><w:fldChar w:fldCharType="begin"/></w:r>
               <w:r><w:instrText> PAGE </w:instrText></w:r>
               <w:r><w:fldChar w:fldCharType="separate"/></w:r>
               <w:r><w:t>3</w:t></w:r>
               <w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>
               <w:p><w:r><w:t>Bibliography</w:t></w:r></w:p>
               <w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r>
               <w:r><w:instrText>ADDIN ZOTERO_BIBL {{&quot;uncited&quot;:[]}} CSL_BIBLIOGRAPHY</w:instrText></w:r>
               <w:r><w:fldChar w:fldCharType="separate"/></w:r>
               <w:r><w:t>Hays, Richard B. 1989. Echoes.</w:t></w:r></w:p>
               <w:p><w:r><w:t>Second entry.</w:t></w:r>
               <w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>
               <w:p><w:r><w:t>After.</w:t></w:r></w:p>"#
        ));
        let path = make_docx(&doc);
        let mut doc = read(&path).expect("should read");
        assert!(doc.notes.is_empty(), "{:?}", doc.notes);
        let prepared = super::super::zotero::prepare(&mut doc, None).expect("a citation");
        assert_eq!(prepared.resolved.added, vec!["hays1989".to_string()]);
        let out = crate::doc_import::to_typst(&doc);
        assert!(
            out.contains("Paul hears Isaiah @hays1989[5]. Then a page field: 3"),
            "{out}"
        );
        assert!(
            !out.contains("Second entry") && !out.contains("Echoes"),
            "{out}"
        );
        assert!(
            out.contains("Bibliography") && out.contains("After."),
            "{out}"
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn reference_manager_citations_are_flagged() {
        let path = make_docx(&wrap(
            r#"<w:p><w:r><w:instrText>ADDIN ZOTERO_ITEM CSL_CITATION</w:instrText></w:r>
               <w:r><w:t>Some text</w:t></w:r></w:p>"#,
        ));
        let doc = read(&path).expect("should read");
        assert!(
            doc.notes.iter().any(|n| n.contains("reference manager")),
            "should warn: {:?}",
            doc.notes
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
