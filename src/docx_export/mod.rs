//! Word export built into Zerkalo — no pandoc. The document is compiled to HTML by the
//! same Typst compiler as the PDF (so citations are formatted identically), with a few
//! export-only adjustments (see `compiler::compile_to_html_for_export`), and that
//! structured output is written out as a `.docx` whose every paragraph uses a named
//! style.
//!
//! Two targets, because InDesign and Canva handle notes differently: InDesign places a
//! Word file's footnotes as real, reflowing footnotes, while Canva has no notes at all
//! and drops them — so the Canva file carries them as numbered endnotes in plain text.

mod convert;
mod html;
mod package;
mod source;
mod zotero;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    InDesign,
    Canva,
    /// A file to hand in or send to a professor: real footnotes, the document's own
    /// margins and line spacing as Word's Single/1.5/Double, its page numbers, and
    /// its page breaks, with a title page kept off the page count.
    Submission,
}

pub struct Exported {
    pub bytes: Vec<u8>,
    /// Plain-language notes for the export log (things converted or left out).
    pub notes: Vec<String>,
}

pub fn export(
    root_file: &Path,
    overrides: &HashMap<PathBuf, String>,
    sys_inputs: &HashMap<String, String>,
    extra_root: Option<&Path>,
    target: Target,
) -> Result<Exported, String> {
    let content = match overrides.get(root_file) {
        Some(c) => c.clone(),
        None => std::fs::read_to_string(root_file)
            .map_err(|e| format!("Couldn't read {}: {e}", root_file.display()))?,
    };
    let (prepared, looks) = source::prepare(&content);
    let mut overrides = overrides.clone();
    overrides.insert(root_file.to_path_buf(), prepared);
    let html =
        crate::compiler::compile_to_html_for_export(root_file, &overrides, sys_inputs, extra_root)?;
    let mut doc = convert::convert(&html::parse(&html));
    let mut zotero_note = None;
    if target == Target::Submission {
        let libraries = zotero::libraries(root_file, &overrides, extra_root);
        let style = zotero::style_of(root_file, &content);
        zotero_note = match zotero::attach(&mut doc, &libraries, style) {
            Ok(0) => None,
            Ok(n) => Some(format!(
                "{n} citation{} work with Zotero's Word plugin, so whoever has the file can \
                 restyle or edit them",
                if n == 1 { "" } else { "s" }
            )),
            Err(why) => Some(why),
        };
    }
    let bytes = package::write(&doc, &looks, target)?;
    let mut notes = doc.warnings;
    notes.extend(zotero_note);
    if target == Target::Submission && doc.style.page_number == convert::PageNumber::None {
        notes.push("The document shows no page numbers, so neither does the Word file".into());
    }
    if target == Target::Canva && !doc.notes.is_empty() {
        notes.push(format!(
            "{} note(s) placed as endnotes at the end — Canva has no footnotes",
            doc.notes.len()
        ));
    }
    Ok(Exported { bytes, notes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read as _;

    fn project(tag: &str, doc: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zerkalo_docx_{tag}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("refs.bib"),
            "@book{a, author={Alpha, Ann}, title={First}, year={2001}, publisher={P}}\n\
             @book{b, author={Beta, Bob}, title={Second}, year={2002}, publisher={P}}\n",
        )
        .unwrap();
        let path = dir.join("main.typ");
        std::fs::write(&path, doc).unwrap();
        path
    }

    fn part(bytes: &[u8], name: &str) -> String {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut out = String::new();
        zip.by_name(name).unwrap().read_to_string(&mut out).unwrap();
        out
    }

    const DOC: &str =
        "#show heading.where(level: 1): it => align(center, text(weight: \"bold\", it.body))\n\
                       = Chapter\n\
                       Text@a with a note#footnote[A _plain_ note.] and @b.\n\n\
                       Second paragraph.\n\n\
                       #bibliography(\"refs.bib\", style: \"chicago-notes\")\n";

    #[test]
    fn indesign_target_writes_real_footnotes_and_named_styles() {
        let path = project("indesign", DOC);
        let out = export(
            &path,
            &HashMap::new(),
            &HashMap::new(),
            None,
            Target::InDesign,
        )
        .unwrap();
        let body = part(&out.bytes, "word/document.xml");
        let notes = part(&out.bytes, "word/footnotes.xml");
        let styles = part(&out.bytes, "word/styles.xml");
        assert_eq!(body.matches("<w:footnoteReference").count(), 3, "{body}");
        assert_eq!(notes.matches("<w:footnoteRef/>").count(), 3);
        assert!(notes.contains("Ann Alpha") && notes.contains("plain"));
        assert!(body.contains(r#"<w:pStyle w:val="Heading1"/>"#));
        assert!(body.contains(r#"<w:pStyle w:val="FirstParagraph"/>"#));
        assert!(body.contains(r#"<w:pStyle w:val="BodyText"/>"#));
        assert!(body.contains(r#"<w:pStyle w:val="Bibliography"/>"#));
        let h1 = &styles[styles.find(r#"w:styleId="Heading1""#).unwrap()..];
        let h1 = &h1[..h1.find("</w:style>").unwrap()];
        assert!(h1.contains(r#"<w:jc w:val="center"/>"#), "{h1}");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_commented_out_bibliography_keeps_the_notes_and_drops_the_list() {
        let path = project("nobib", &DOC.replace("#bibliography", "// #bibliography"));
        let out = export(
            &path,
            &HashMap::new(),
            &HashMap::new(),
            None,
            Target::InDesign,
        )
        .unwrap();
        let body = part(&out.bytes, "word/document.xml");
        let notes = part(&out.bytes, "word/footnotes.xml");
        assert_eq!(body.matches("<w:footnoteReference").count(), 3, "{body}");
        assert!(notes.contains("Ann Alpha"), "{notes}");
        assert!(
            !body.contains(r#"<w:pStyle w:val="Bibliography"/>"#),
            "{body}"
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn canva_target_puts_numbered_notes_at_the_end() {
        let path = project("canva", DOC);
        let out = export(&path, &HashMap::new(), &HashMap::new(), None, Target::Canva).unwrap();
        let body = part(&out.bytes, "word/document.xml");
        assert!(!body.contains("<w:footnoteReference"));
        assert_eq!(
            body.matches(r#"<w:rStyle w:val="NoteReference"/>"#).count(),
            3
        );
        let notes_at = body.find(">Notes<").expect("a Notes heading");
        assert!(body[notes_at..].contains("1. "));
        assert!(body[notes_at..].contains("A plain note") || body[notes_at..].contains("plain"));
        assert!(out.notes.iter().any(|n| n.contains("endnotes")));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    /// A paper as Zerkalo's SBL template writes it: title page, then the body
    /// numbered from 1, double-spaced, with single-spaced notes and bibliography.
    const PAPER: &str = r#"#set page(paper: "us-letter", margin: (top: 1in, bottom: 1in, left: 1.5in, right: 1in), numbering: "1", number-align: bottom + center)
#set text(size: 12pt)
#set par(leading: 1.65em, spacing: 1.65em, first-line-indent: 0.5in)
#show bibliography: set par(leading: 0.65em, spacing: 1.2em)
#set footnote.entry(gap: 0.65em)
#show footnote.entry: it => {
  set par(first-line-indent: (amount: 0.5in, all: true), leading: 0.65em, spacing: 0.65em, justify: false)
  it
}
#page(header: none, footer: none, numbering: none)[
  #set align(center)
  A STUDY OF THINGS
]
#counter(page).update(1)
#pagebreak()

= Introduction
Text@a with a note.

#quote(block: true)[A long quotation that runs on for a while.]

More text.

#pagebreak()

#bibliography("refs.bib", style: "chicago-notes")
"#;

    #[test]
    fn a_hand_in_file_keeps_the_papers_layout() {
        let path = project("submission", PAPER);
        let out = export(
            &path,
            &HashMap::new(),
            &HashMap::new(),
            None,
            Target::Submission,
        )
        .unwrap();
        let body = part(&out.bytes, "word/document.xml");
        let styles = part(&out.bytes, "word/styles.xml");
        let footer = part(&out.bytes, "word/footer1.xml");
        let rels = part(&out.bytes, "word/_rels/document.xml.rels");
        let types = part(&out.bytes, "[Content_Types].xml");

        // Two sections: the title page with no footer, then the paper from page 1.
        assert_eq!(body.matches("<w:sectPr>").count(), 2, "{body}");
        let first = &body[body.find("<w:sectPr>").unwrap()..];
        let first = &first[..first.find("</w:sectPr>").unwrap()];
        assert!(!first.contains("footerReference"), "{first}");
        let last = &body[body.rfind("<w:sectPr>").unwrap()..];
        assert!(last.contains(r#"<w:footerReference w:type="default" r:id="rIdPageNumber"/>"#));
        assert!(last.contains(r#"<w:pgNumType w:start="1"/>"#));
        assert!(
            last.contains(r#"w:top="1440" w:right="1440" w:bottom="1440" w:left="2160""#),
            "{last}"
        );
        assert!(
            last.contains(r#"<w:pgSz w:w="12240" w:h="15840"/>"#),
            "{last}"
        );
        // The page break before the bibliography becomes a break on its heading.
        assert_eq!(body.matches("<w:pageBreakBefore/>").count(), 1, "{body}");
        assert!(body.contains("<w:footnoteReference"));

        assert!(footer.contains(r#"<w:jc w:val="center"/>"#) && footer.contains(" PAGE "));
        assert!(
            rels.contains(r#"relationships/footer" Target="footer1.xml""#),
            "{rels}"
        );
        assert!(types.contains("/word/footer1.xml"));

        // Double-spaced body; single-spaced notes, block quotes and bibliography.
        let defaults = &styles[..styles.find("</w:docDefaults>").unwrap()];
        assert!(
            defaults.contains(r#"w:line="480" w:lineRule="auto""#),
            "{defaults}"
        );
        for id in ["FootnoteText", "BlockQuote", "Bibliography"] {
            let st = &styles[styles.find(&format!(r#"w:styleId="{id}""#)).unwrap()..];
            let st = &st[..st.find("</w:style>").unwrap()];
            assert!(
                st.contains(r#"w:line="240" w:lineRule="auto""#),
                "{id}: {st}"
            );
        }
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn an_mla_header_carries_the_surname_and_page_number() {
        let doc = "#set page(numbering: none, header: align(right)[Smith #context counter(page).display(\"1\")])\n\
                   #set par(leading: 1.65em, spacing: 1.65em)\n\
                   Body.\n";
        let path = project("mla", doc);
        let out = export(
            &path,
            &HashMap::new(),
            &HashMap::new(),
            None,
            Target::Submission,
        )
        .unwrap();
        let header = part(&out.bytes, "word/header1.xml");
        assert!(header.contains(r#"<w:jc w:val="right"/>"#), "{header}");
        assert!(header.contains(">Smith </w:t>") && header.contains(" PAGE "));
        let body = part(&out.bytes, "word/document.xml");
        assert!(body.contains("headerReference"));
        assert!(!body.contains("pgNumType"));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn the_layout_targets_ignore_page_breaks_and_keep_plain_margins() {
        let path = project("plain", PAPER);
        let out = export(
            &path,
            &HashMap::new(),
            &HashMap::new(),
            None,
            Target::InDesign,
        )
        .unwrap();
        let body = part(&out.bytes, "word/document.xml");
        assert_eq!(body.matches("<w:sectPr>").count(), 1);
        assert!(!body.contains("pageBreakBefore") && !body.contains("footerReference"));
        assert!(body.contains(r#"w:left="1440""#));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn line_spacing_snaps_to_what_a_submission_rule_names() {
        use super::package::line_multiple;
        assert_eq!(line_multiple(0.65 * 12.0, 12.0), 1.0);
        assert_eq!(line_multiple(1.07 * 12.0, 12.0), 1.5);
        assert_eq!(line_multiple(1.65 * 12.0, 12.0), 2.0);
        assert_eq!(line_multiple(0.4 * 12.0, 12.0), 1.0);
    }

    /// Writes `ZKDOCX_DOC` (a .typ path) out as `ZKDOCX_OUT`, for opening by hand
    /// (`cargo test -- --ignored`).
    #[test]
    #[ignore]
    fn export_for_inspection() {
        let src = PathBuf::from(std::env::var("ZKDOCX_DOC").unwrap());
        let target = if std::env::var("ZKDOCX_CANVA").is_ok() {
            Target::Canva
        } else if std::env::var("ZKDOCX_SUBMISSION").is_ok() {
            Target::Submission
        } else {
            Target::InDesign
        };
        let out = export(&src, &HashMap::new(), &HashMap::new(), None, target).unwrap();
        std::fs::write(std::env::var("ZKDOCX_OUT").unwrap(), out.bytes).unwrap();
        eprintln!("notes: {:?}", out.notes);
    }

    /// The JSON of every Zotero citation field in `xml`, in order.
    fn zotero_citations(xml: &str) -> Vec<serde_json::Value> {
        xml.match_indices("ADDIN ZOTERO_ITEM CSL_CITATION ")
            .map(|(i, m)| {
                let rest = &xml[i + m.len()..];
                let json = &rest[..rest.find("</w:instrText>").unwrap()];
                let json = json
                    .trim_end()
                    .replace("&quot;", "\"")
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&");
                serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}: {json}"))
            })
            .collect()
    }

    #[test]
    fn a_word_file_to_hand_in_keeps_its_citations_live_for_zotero() {
        let path = project("zotero_notes", DOC);
        let out = export(
            &path,
            &HashMap::new(),
            &HashMap::new(),
            None,
            Target::Submission,
        )
        .unwrap();
        let notes = part(&out.bytes, "word/footnotes.xml");
        let fields = zotero_citations(&notes);
        assert_eq!(fields.len(), 2, "{notes}");
        let first = &fields[0];
        assert_eq!(first["properties"]["noteIndex"], 1);
        let item = &first["citationItems"][0]["itemData"];
        assert_eq!(item["citation-key"], "a");
        assert_eq!(item["title"], "First");
        assert_eq!(item["author"][0]["family"], "Alpha");
        assert_eq!(item["issued"]["date-parts"][0][0], 2001);
        assert_eq!(fields[1]["citationItems"][0]["itemData"]["title"], "Second");
        // What Zotero recorded matches what the field shows, full stop included.
        let shown = first["properties"]["plainCitation"].as_str().unwrap();
        assert!(
            shown.starts_with("Ann Alpha") && shown.ends_with('.'),
            "{shown}"
        );
        assert_eq!(notes.matches(r#"w:fldCharType="begin""#).count(), 2);
        assert_eq!(notes.matches(r#"w:fldCharType="end""#).count(), 2);
        let body = part(&out.bytes, "word/document.xml");
        assert!(body.contains("ADDIN ZOTERO_BIBL"), "{body}");
        assert_eq!(body.matches(r#"w:fldCharType="begin""#).count(), 1);
        assert_eq!(body.matches(r#"w:fldCharType="end""#).count(), 1);
        let custom = part(&out.bytes, "docProps/custom.xml");
        assert!(custom.contains("ZOTERO_PREF_1"), "{custom}");
        assert!(custom.contains("chicago"), "{custom}");
        assert!(custom.contains("noteType"), "{custom}");
        assert!(part(&out.bytes, "_rels/.rels").contains("docProps/custom.xml"));
        assert!(part(&out.bytes, "[Content_Types].xml").contains("/docProps/custom.xml"));
        assert!(
            out.notes.iter().any(|n| n.contains("Zotero")),
            "{:?}",
            out.notes
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn grouped_author_date_citations_are_one_zotero_citation_with_their_pages() {
        let path = project(
            "zotero_ad",
            "Claim @a[p. 12] and more @a @b.\n\n#bibliography(\"refs.bib\", style: \"chicago-author-date\")\n",
        );
        let out = export(
            &path,
            &HashMap::new(),
            &HashMap::new(),
            None,
            Target::Submission,
        )
        .unwrap();
        let body = part(&out.bytes, "word/document.xml");
        let fields = zotero_citations(&body);
        assert_eq!(fields.len(), 2, "{body}");
        assert_eq!(fields[0]["citationItems"][0]["locator"], "12");
        assert_eq!(fields[0]["citationItems"][0]["label"], "page");
        assert_eq!(fields[0]["properties"]["noteIndex"], 0);
        let shown = fields[0]["properties"]["plainCitation"].as_str().unwrap();
        assert!(shown.starts_with('(') && shown.ends_with(')'), "{shown}");
        assert_eq!(fields[1]["citationItems"].as_array().unwrap().len(), 2);
        let custom = part(&out.bytes, "docProps/custom.xml");
        assert!(custom.contains("chicago-author-date") && !custom.contains("noteType"));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn citations_come_back_as_citations_when_the_word_file_is_imported() {
        let author_date =
            "Claim @a[p. 12] and more @a @b.\n\n#bibliography(\"refs.bib\", style: \"chicago-author-date\")\n";
        for (tag, doc, style) in [
            ("zotero_back_notes", DOC, "chicago-notes"),
            ("zotero_back_ad", author_date, "chicago-author-date"),
        ] {
            let path = project(tag, doc);
            let out = export(
                &path,
                &HashMap::new(),
                &HashMap::new(),
                None,
                Target::Submission,
            )
            .unwrap();
            let docx = path.with_file_name("back.docx");
            std::fs::write(&docx, &out.bytes).unwrap();
            let mut imported = crate::doc_import::docx::read(&docx).unwrap();
            let lib = crate::word_cites::read_library(&path.with_file_name("refs.bib")).unwrap();
            let prepared = crate::doc_import::zotero::prepare(&mut imported, Some(&lib))
                .expect("the citations should be found");
            assert!(prepared.resolved.added.is_empty(), "{prepared:?}");
            assert_eq!(prepared.style.as_deref(), Some(style));
            let body = crate::doc_import::to_typst(&imported);
            // Typst writes the bibliography, so Word's copy of it stays out.
            assert!(!body.contains("Alpha, Ann"), "{body}");
            if style == "chicago-notes" {
                // The citations' notes are Typst's to make again; the
                // writer's own note stays a note.
                assert!(body.contains("Text@a with a note#footnote["), "{body}");
                assert!(body.contains("note.] and@b."), "{body}");
            } else {
                assert!(body.contains("Claim @a[p. 12] and more @a @b."), "{body}");
            }
            let back = path.with_file_name("back.typ");
            std::fs::write(
                &back,
                format!("{body}\n#bibliography(\"refs.bib\", style: \"{style}\")\n"),
            )
            .unwrap();
            let pdf = crate::compiler::compile_to_pdf_bytes(
                &back,
                &HashMap::new(),
                &HashMap::new(),
                None,
            );
            assert!(pdf.is_ok(), "{body}\n{:?}", pdf.err());
            let _ = std::fs::remove_dir_all(path.parent().unwrap());
        }
    }

    #[test]
    fn only_the_file_to_hand_in_has_zotero_fields() {
        let path = project("zotero_indesign", DOC);
        let out = export(
            &path,
            &HashMap::new(),
            &HashMap::new(),
            None,
            Target::InDesign,
        )
        .unwrap();
        assert!(!part(&out.bytes, "word/footnotes.xml").contains("ZOTERO"));
        assert!(!part(&out.bytes, "word/document.xml").contains("ZOTERO"));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
