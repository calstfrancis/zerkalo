//! Passages highlighted in Kartoteka, ready to quote.
//!
//! Kartoteka keeps a reader's highlights and margin notes for each source in
//! the vault. Each one becomes a block quote with its citation and page
//! already filled in, the way Kartoteka's own "Copy as Typst" writes it. The
//! page is the one printed on the page where the PDF says what that is (its
//! page labels, or the numbering set by hand in Kartoteka), so a highlight on
//! the PDF's 23rd page of a book whose first 16 pages are front matter cites
//! page 7, not 23.

use std::path::Path;

use fond_bib::AnnotationSidecar;

/// One highlight or note, and the Typst that quotes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    /// The printed page (or, without one, the PDF's own page number).
    pub page: Option<String>,
    /// The highlighted passage.
    pub text: Option<String>,
    /// What the reader wrote beside it.
    pub note: Option<String>,
    pub typst: String,
}

/// How many highlights and notes the vault holds for `key`, for the list of
/// sources. Reads only the annotations file.
pub fn count(library: &fond_bib::Library, key: &str) -> usize {
    library
        .load_annotations(key)
        .ok()
        .flatten()
        .map(|s| {
            s.annotations
                .iter()
                .filter(|a| {
                    let has =
                        |t: &Option<String>| t.as_deref().is_some_and(|t| !t.trim().is_empty());
                    has(&a.snippet) || has(&a.note)
                })
                .count()
        })
        .unwrap_or(0)
}

/// The quotations for `key` in the vault at `vault`, PDF highlights in page
/// order and then an EPUB's. Reads the source's PDF for its page numbering,
/// so call it off the main thread.
pub fn of_entry(vault: &Path, key: &str) -> Result<Vec<Quote>, String> {
    let library = fond_bib::Library::open(vault)
        .map_err(|e| format!("Couldn't open the Kartoteka vault: {e}"))?;
    let Some(sidecar) = library
        .load_annotations(key)
        .map_err(|e| format!("Couldn't read the highlights for {key}: {e}"))?
    else {
        return Ok(Vec::new());
    };
    let labels = if sidecar.annotations.iter().any(|a| a.page.is_some()) {
        page_labels(&library, key)
    } else {
        Vec::new()
    };
    Ok(quotes(&sidecar, &labels))
}

fn quotes(sidecar: &AnnotationSidecar, labels: &[Option<String>]) -> Vec<Quote> {
    let mut annotations = sidecar.annotations.clone();
    // PDF ones by page; then an EPUB's, by chapter and when they were made.
    annotations.sort_by(|a, b| {
        (a.page.is_none(), a.page, &a.chapter, &a.created).cmp(&(
            b.page.is_none(),
            b.page,
            &b.chapter,
            &b.created,
        ))
    });
    let clean = |t: &Option<String>| {
        t.as_deref()
            .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|t| !t.is_empty())
    };
    annotations
        .into_iter()
        .filter_map(|a| {
            let page = a.page.map(|p| {
                labels
                    .get((p as usize).saturating_sub(1))
                    .cloned()
                    .flatten()
                    .unwrap_or_else(|| p.to_string())
            });
            let text = clean(&a.snippet);
            let note = clean(&a.note);
            let one = AnnotationSidecar {
                annotations: vec![a],
                ..sidecar.clone()
            };
            let typst = one.to_typst(Some(labels)).trim_end().to_string();
            (!typst.is_empty()).then_some(Quote {
                page,
                text,
                note,
                typst,
            })
        })
        .collect()
}

/// The printed page numbers of `key`'s PDF, one per page: the PDF's own page
/// labels, or else the numbering set by hand in Kartoteka. Empty when neither
/// is there, so the PDF's page numbers are used.
fn page_labels(library: &fond_bib::Library, key: &str) -> Vec<Option<String>> {
    let Some(note) = library.load_note(key).ok().flatten() else {
        return Vec::new();
    };
    let Some(bytes) = note.frontmatter.attachments.iter().find_map(|att| {
        let hex = att
            .hash
            .split_once(':')
            .map_or(att.hash.as_str(), |(_, h)| h);
        std::fs::read(library.attachment_blob_path(hex)).ok()
    }) else {
        return Vec::new();
    };
    let Ok(doc) = lopdf::Document::load_mem(&bytes) else {
        return Vec::new();
    };
    let count = doc.get_pages().len();
    let native = pdf_page_labels(&doc, count);
    if native.iter().any(Option::is_some) {
        return native;
    }
    note.frontmatter
        .page_label_override
        .map(|o| o.apply(count.min(u16::MAX as usize) as u16))
        .unwrap_or_default()
}

/// Reads a PDF's `/PageLabels` number tree (PDF 1.7 §12.4.2) into one label
/// per page.
fn pdf_page_labels(doc: &lopdf::Document, count: usize) -> Vec<Option<String>> {
    let Some(tree) = doc
        .catalog()
        .ok()
        .and_then(|c| c.get(b"PageLabels").ok())
        .and_then(|o| doc.dereference(o).ok())
        .and_then(|(_, o)| o.as_dict().ok())
    else {
        return Vec::new();
    };
    let mut ranges: Vec<(usize, Option<u8>, String, i64)> = Vec::new();
    collect_ranges(doc, tree, &mut ranges, 0);
    if ranges.is_empty() {
        return Vec::new();
    }
    ranges.sort_by_key(|r| r.0);
    (0..count)
        .map(|i| {
            let (start, style, prefix, first) = ranges.iter().rev().find(|r| r.0 <= i)?;
            let n = first + (i - start) as i64;
            let number = match style {
                Some(b'D') => n.to_string(),
                Some(b'r') => roman(n).to_lowercase(),
                Some(b'R') => roman(n),
                Some(b'a') => letters(n).to_lowercase(),
                Some(b'A') => letters(n),
                _ => String::new(),
            };
            let label = format!("{prefix}{number}");
            (!label.is_empty()).then_some(label)
        })
        .collect()
}

fn collect_ranges(
    doc: &lopdf::Document,
    node: &lopdf::Dictionary,
    out: &mut Vec<(usize, Option<u8>, String, i64)>,
    depth: usize,
) {
    if depth > 16 {
        return;
    }
    let deref = |o: &lopdf::Object| doc.dereference(o).ok().map(|(_, o)| o.clone());
    if let Some(nums) = node
        .get(b"Nums")
        .ok()
        .and_then(deref)
        .and_then(|o| o.as_array().ok().cloned())
    {
        for pair in nums.chunks(2) {
            let [index, label] = pair else { continue };
            let (Ok(index), Some(label)) = (index.as_i64(), deref(label)) else {
                continue;
            };
            let Ok(label) = label.as_dict() else { continue };
            let style = label
                .get(b"S")
                .ok()
                .and_then(|s| s.as_name().ok())
                .and_then(|s| s.first().copied());
            let prefix = label
                .get(b"P")
                .ok()
                .and_then(deref)
                .and_then(|p| p.as_str().ok().map(pdf_text))
                .unwrap_or_default();
            let first = label
                .get(b"St")
                .ok()
                .and_then(|s| s.as_i64().ok())
                .unwrap_or(1);
            out.push((index.max(0) as usize, style, prefix, first));
        }
    }
    if let Some(kids) = node
        .get(b"Kids")
        .ok()
        .and_then(deref)
        .and_then(|o| o.as_array().ok().cloned())
    {
        for kid in kids {
            if let Some(kid) = deref(&kid) {
                if let Ok(kid) = kid.as_dict() {
                    collect_ranges(doc, kid, out, depth + 1);
                }
            }
        }
    }
}

/// A PDF text string: UTF-16 with its byte-order mark, or else one byte a
/// character.
fn pdf_text(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = rest
            .chunks(2)
            .filter(|c| c.len() == 2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    bytes.iter().map(|&b| b as char).collect()
}

fn roman(mut n: i64) -> String {
    if !(1..4000).contains(&n) {
        return n.to_string();
    }
    let mut out = String::new();
    for (value, numeral) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while n >= value {
            out.push_str(numeral);
            n -= value;
        }
    }
    out
}

/// A, B, … Z, then AA, BB, … ZZ, then AAA, as PDF numbers pages by letter.
fn letters(n: i64) -> String {
    if n < 1 {
        return n.to_string();
    }
    let n = (n - 1) as usize;
    let letter = (b'A' + (n % 26) as u8) as char;
    std::iter::repeat_n(letter, n / 26 + 1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use fond_bib::{Annotation, AnnotationKind};

    fn note(id: &str, page: Option<u32>, snippet: Option<&str>, note: Option<&str>) -> Annotation {
        Annotation {
            extra: Default::default(),
            id: id.into(),
            kind: AnnotationKind::Highlight,
            page,
            chapter: page.is_none().then(|| "OEBPS/ch1.xhtml".into()),
            quadpoints: Vec::new(),
            snippet: snippet.map(Into::into),
            snippet_prefix: None,
            snippet_suffix: None,
            color: None,
            note: note.map(Into::into),
            created: None,
            modified: None,
        }
    }

    #[test]
    fn highlights_become_quotes_cited_at_their_printed_page() {
        let sidecar = AnnotationSidecar {
            extra: Default::default(),
            schema: 1,
            key: "cone1970black".into(),
            pdf_hash: None,
            annotations: vec![
                note(
                    "2",
                    Some(23),
                    Some("the gospel of Jesus is a\ngospel of liberation"),
                    Some("core thesis"),
                ),
                note("1", Some(3), Some("Preface words"), None),
                note("3", None, Some("From the e-book"), None),
                note("4", Some(30), None, None),
            ],
        };
        let mut labels: Vec<Option<String>> = vec![None; 40];
        labels[2] = Some("iii".into());
        labels[22] = Some("7".into());
        let q = quotes(&sidecar, &labels);
        assert_eq!(q.len(), 3, "an empty highlight is left out: {q:?}");
        assert_eq!(q[0].page.as_deref(), Some("iii"));
        assert_eq!(q[1].page.as_deref(), Some("7"));
        assert_eq!(
            q[1].text.as_deref(),
            Some("the gospel of Jesus is a gospel of liberation")
        );
        assert_eq!(q[1].note.as_deref(), Some("core thesis"));
        assert!(
            q[1].typst.contains("@cone1970black[p. 7]"),
            "{}",
            q[1].typst
        );
        assert!(
            q[1].typst.starts_with("#quote(block: true"),
            "{}",
            q[1].typst
        );
        assert!(q[1].typst.ends_with("core thesis"), "{}", q[1].typst);
        assert_eq!(q[2].page, None);
        assert!(q[2].typst.contains("[@cone1970black]"), "{}", q[2].typst);
    }

    #[test]
    fn a_quote_compiles_in_a_document() {
        let sidecar = AnnotationSidecar {
            extra: Default::default(),
            schema: 1,
            key: "cone".into(),
            pdf_hash: None,
            annotations: vec![note(
                "1",
                Some(5),
                Some("Black theology [is] a #theology"),
                Some("cf. Gutiérrez"),
            )],
        };
        let q = quotes(&sidecar, &[]);
        let dir = std::env::temp_dir().join(format!("zerkalo_quote_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("refs.bib"),
            "@book{cone, author={Cone, James H.}, title={A Black Theology of Liberation}, year={1970}}\n",
        )
        .unwrap();
        let doc = dir.join("main.typ");
        std::fs::write(
            &doc,
            format!(
                "{}\n\n#bibliography(\"refs.bib\", style: \"chicago-notes\")\n",
                q[0].typst
            ),
        )
        .unwrap();
        let pdf = crate::compiler::compile_to_pdf_bytes(
            &doc,
            &std::collections::HashMap::new(),
            &std::collections::HashMap::new(),
            None,
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert!(pdf.is_ok(), "{}\n{:?}", q[0].typst, pdf.err());
    }

    #[test]
    fn a_vaults_highlights_are_counted_and_read() {
        let dir = std::env::temp_dir().join(format!("zerkalo_quote_vault_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let library = fond_bib::Library::init(&dir).unwrap();
        let entries = hayagriva::io::from_yaml_str(
            "cone:\n  type: book\n  title: A Black Theology of Liberation\n  author: Cone, James H.\n  date: 1970\n",
        )
        .unwrap();
        library.write_entry(entries.get("cone").unwrap()).unwrap();
        library
            .write_annotations(&AnnotationSidecar {
                extra: Default::default(),
                schema: 1,
                key: "cone".into(),
                pdf_hash: None,
                annotations: vec![
                    note(
                        "1",
                        Some(12),
                        Some("Theology is a passionate language"),
                        None,
                    ),
                    note("2", Some(4), None, Some("compare Gutiérrez")),
                    note("3", Some(9), None, None),
                ],
            })
            .unwrap();
        let loaded = crate::bibliography::try_load(&dir).unwrap();
        let q = of_entry(&dir, "cone").unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            loaded.iter().find(|e| e.key == "cone").map(|e| e.quotes),
            Some(2)
        );
        assert_eq!(q.len(), 2);
        assert_eq!(q[0].typst, "compare Gutiérrez @cone[p. 4]");
        assert!(q[1].typst.contains("@cone[p. 12]"), "{}", q[1].typst);
    }

    #[test]
    fn pdf_page_labels_follow_their_ranges() {
        use lopdf::{dictionary, Document, Object};
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let kids: Vec<Object> = (0..6)
            .map(|_| {
                doc.add_object(dictionary! { "Type" => "Page", "Parent" => pages_id })
                    .into()
            })
            .collect();
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => 6 }),
        );
        let labels = dictionary! {
            "Nums" => vec![
                0.into(), Object::Dictionary(dictionary! { "S" => "r" }),
                2.into(), Object::Dictionary(dictionary! { "S" => "D", "St" => 10 }),
                5.into(), Object::Dictionary(dictionary! { "S" => "A", "P" => Object::string_literal("App. ") }),
            ]
        };
        let catalog = doc.add_object(dictionary! {
            "Type" => "Catalog", "Pages" => pages_id, "PageLabels" => labels,
        });
        doc.trailer.set("Root", catalog);
        let got = pdf_page_labels(&doc, doc.get_pages().len());
        let want = ["i", "ii", "10", "11", "12", "App. A"];
        assert_eq!(got, want.map(|s| Some(s.to_string())).to_vec());
        assert_eq!(letters(28), "BB");
    }
}
