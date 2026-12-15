//! Citations a reference manager left in a Word file, brought back as
//! citations.
//!
//! Zotero (and Mendeley, which uses the same format) writes each citation as
//! a Word field whose instruction is `ADDIN ZOTERO_ITEM CSL_CITATION {json}`,
//! with the sources' data in the JSON and the formatted citation as the
//! field's visible text. The reader turns each such field into
//! [`Inline::Cite`]; [`resolve`] then gives every source a key from the
//! person's own bibliography where it is there, and writes the rest out as a
//! `.bib` that goes beside the document.

use super::{Block, Inline};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};

/// One source in a citation.
#[derive(Debug, Clone, PartialEq)]
pub struct CiteItem {
    pub key: String,
    /// What follows the citation's source: a page, a chapter, a remark.
    pub supplement: Option<String>,
    /// The citation leaves the author out ("Smith argues (2019) that …").
    pub year_only: bool,
    /// Words Zotero put before the source ("see", "cf."). A Typst citation
    /// has no place for them, so they are only counted, for the preview.
    pub prefix: Option<String>,
    /// Zotero's copy of the source, as CSL-JSON.
    pub data: Value,
}

/// What a Word field's instruction is, as far as citations go.
pub(crate) enum Field {
    Citation(Vec<CiteItem>),
    Bibliography,
    /// A citation field whose data couldn't be read.
    Unreadable,
    Other,
}

pub(crate) fn classify(instr: &str) -> Field {
    if instr.contains("CSL_CITATION") {
        return match citation(instr) {
            Some(items) if !items.is_empty() => Field::Citation(items),
            _ => Field::Unreadable,
        };
    }
    if instr.contains("ZOTERO_BIBL") || instr.contains("CSL_BIBLIOGRAPHY") {
        return Field::Bibliography;
    }
    Field::Other
}

fn citation(instr: &str) -> Option<Vec<CiteItem>> {
    let after = instr.find("CSL_CITATION")? + "CSL_CITATION".len();
    let start = after + instr[after..].find('{')?;
    let mut de = serde_json::Deserializer::from_str(&instr[start..]);
    let v = Value::deserialize(&mut de).ok()?;
    let shown = v
        .pointer("/properties/plainCitation")
        .or_else(|| v.pointer("/properties/formattedCitation"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let items = v.get("citationItems")?.as_array()?;
    Some(
        items
            .iter()
            .map(|item| {
                let data = item.get("itemData").cloned().unwrap_or(Value::Null);
                let text = |k: &str| item.get(k).and_then(Value::as_str).map(str::trim);
                let locator = item
                    .get("locator")
                    .and_then(|l| {
                        l.as_str()
                            .map(str::to_string)
                            .or(l.as_i64().map(|n| n.to_string()))
                    })
                    .filter(|l| !l.trim().is_empty())
                    .map(|l| locator_text(text("label").unwrap_or("page"), l.trim(), &shown));
                let suffix = text("suffix").filter(|s| !s.is_empty());
                let supplement = match (locator, suffix) {
                    (Some(l), Some(s)) if s.starts_with([',', ';', '.', ')']) => {
                        Some(format!("{l}{s}"))
                    }
                    (Some(l), Some(s)) => Some(format!("{l} {s}")),
                    (Some(l), None) => Some(l),
                    (None, Some(s)) => Some(s.trim_start_matches([',', ' ']).to_string()),
                    (None, None) => None,
                };
                CiteItem {
                    key: candidate_key(&data),
                    supplement,
                    year_only: item.get("suppress-author").and_then(Value::as_bool) == Some(true),
                    prefix: text("prefix").filter(|s| !s.is_empty()).map(str::to_string),
                    data,
                }
            })
            .collect(),
    )
}

/// The locator as the field showed it: "p. 12" where the style wrote the
/// label, a bare "12" where it didn't. Typst prints a supplement as written,
/// so this keeps the reader's page looking as it did.
fn locator_text(label: &str, locator: &str, shown: &str) -> String {
    const WRITTEN: [&str; 18] = [
        "pp.", "p.", "chaps.", "chap.", "ch.", "§§", "§", "sec.", "vols.", "vol.", "nn.", "n.",
        "para.", "¶", "col.", "fig.", "bk.", "vv.",
    ];
    for w in WRITTEN {
        for sep in [" ", "\u{a0}", ""] {
            if shown.contains(&format!("{w}{sep}{locator}")) {
                return format!("{w}{}{locator}", if sep.is_empty() { "" } else { " " });
            }
        }
    }
    let range = locator.contains(['-', '–', ',']);
    let abbr = match label {
        "page" => return locator.to_string(),
        "chapter" => "chap.",
        "section" => "§",
        "volume" => "vol.",
        "note" if range => "nn.",
        "note" => "n.",
        "paragraph" => "para.",
        "line" if range => "ll.",
        "line" => "l.",
        "column" => "col.",
        "figure" => "fig.",
        "book" => "bk.",
        "verse" if range => "vv.",
        "verse" => "v.",
        other => return format!("{other} {locator}"),
    };
    format!("{abbr} {locator}")
}

/// The source's own key, where Better BibTeX (or Zerkalo's export) gave it one.
fn own_key(data: &Value) -> Option<String> {
    let usable = |k: &str| crate::citation_keys::key_problem(k).is_none();
    if let Some(k) = data.get("citation-key").and_then(Value::as_str) {
        if usable(k) {
            return Some(k.to_string());
        }
    }
    let note = data.get("note").and_then(Value::as_str)?;
    note.lines()
        .filter_map(|l| l.trim().strip_prefix("Citation Key:"))
        .map(str::trim)
        .find(|k| usable(k))
        .map(str::to_string)
}

/// The key a source would like: its own where it has one, otherwise its first
/// author's surname and its year.
fn candidate_key(data: &Value) -> String {
    if let Some(k) = own_key(data) {
        return k;
    }
    let name = ["author", "editor"]
        .iter()
        .filter_map(|r| data.get(*r)?.as_array()?.first())
        .find_map(|p| {
            p.get("family")
                .or_else(|| p.get("literal"))
                .and_then(Value::as_str)
        })
        .or_else(|| data.get("title").and_then(Value::as_str))
        .unwrap_or("source");
    let word: String = plain(name)
        .split_whitespace()
        .find(|w| w.len() > 2)
        .unwrap_or("source")
        .to_string();
    let mut key = word;
    if let Some(y) = year(data) {
        key.push_str(&y.to_string());
    }
    key
}

/// Lower-case ASCII letters and digits, accents removed, words kept apart.
fn plain(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.nfkd() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if in_tag => {}
            c if c.is_ascii_alphanumeric() => out.push(c.to_ascii_lowercase()),
            c if c.is_ascii() => out.push(' '),
            _ => {}
        }
    }
    out
}

fn year(data: &Value) -> Option<i32> {
    let issued = data.get("issued")?;
    let first = issued.pointer("/date-parts/0/0");
    if let Some(y) = first.and_then(|v| v.as_i64().or(v.as_str().and_then(|s| s.parse().ok()))) {
        return Some(y as i32);
    }
    let raw = issued
        .get("raw")
        .or_else(|| issued.get("literal"))
        .and_then(Value::as_str)?;
    let digits: Vec<char> = raw.chars().collect();
    digits.windows(4).find_map(|w| {
        w.iter()
            .all(char::is_ascii_digit)
            .then(|| w.iter().collect::<String>().parse().ok())
            .flatten()
    })
}

fn title(data: &Value) -> String {
    plain(data.get("title").and_then(Value::as_str).unwrap_or(""))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The preferences Zotero keeps in the document: which style it was set to
/// and whether that style puts citations in notes.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct DocPrefs {
    pub style_id: Option<String>,
    pub note: bool,
}

/// Reads `ZOTERO_PREF_1`, `ZOTERO_PREF_2`, … out of `docProps/custom.xml`.
pub(crate) fn prefs(custom_xml: &str) -> Option<DocPrefs> {
    let doc = roxmltree::Document::parse(custom_xml).ok()?;
    let mut parts: BTreeMap<u32, String> = BTreeMap::new();
    for p in doc
        .descendants()
        .filter(|n| n.tag_name().name() == "property")
    {
        let Some(n) = p
            .attribute("name")
            .and_then(|n| n.strip_prefix("ZOTERO_PREF_"))
            .and_then(|n| n.parse().ok())
        else {
            continue;
        };
        let text: String = p
            .descendants()
            .filter(|c| c.is_text())
            .filter_map(|c| c.text())
            .collect();
        parts.insert(n, text);
    }
    if parts.is_empty() {
        return None;
    }
    let pref: String = parts.into_values().collect();
    let pref = roxmltree::Document::parse(&pref).ok()?;
    let style_id = pref
        .descendants()
        .find(|n| n.tag_name().name() == "style")
        .and_then(|n| n.attribute("id"))
        .map(str::to_string);
    let note = pref.descendants().any(|n| {
        n.tag_name().name() == "pref"
            && n.attribute("name") == Some("noteType")
            && n.attribute("value").is_some_and(|v| v != "0")
    });
    Some(DocPrefs { style_id, note })
}

/// The Typst style closest to a Zotero style id, if Typst has it built in.
pub fn typst_style(style_id: &str, note: bool) -> Option<String> {
    use hayagriva::archive::ArchivedStyle;
    let name = style_id.trim_end_matches('/').rsplit('/').next()?;
    let known = |n: &str| ArchivedStyle::by_name(n).map(|_| n.to_string());
    known(name)
        .or_else(|| known(name.trim_end_matches("-bibliography")))
        .or_else(|| match name {
            "chicago-note-bibliography" | "chicago-notes-bibliography-subsequent-author-title" => {
                known("chicago-notes")
            }
            "chicago-fullnote-bibliography" => known("chicago-fullnotes"),
            _ => None,
        })
        .or_else(|| note.then(|| "chicago-notes".to_string()))
}

/// What [`resolve`] did, for the import preview.
#[derive(Debug, Default, PartialEq)]
pub struct Resolved {
    /// Citations brought in, counting each field once.
    pub citations: usize,
    /// Sources matched in the person's own bibliography.
    pub matched: usize,
    /// Sources that weren't there, written out as BibTeX.
    pub added: Vec<String>,
    pub bib: String,
    /// Citations with a prefix ("see", "cf.") that a Typst citation can't carry.
    pub prefixes: usize,
}

/// Gives every source in `blocks` a key: the one it has in `library` where the
/// library holds it (by its key or by title and year), otherwise a new one
/// that clashes with nothing, with a BibTeX entry for it in `bib`. In a notes
/// style a footnote that held only a citation becomes the citation itself,
/// since Typst puts it in a note.
pub fn resolve(blocks: &mut [Block], library: Option<&hayagriva::Library>, note: bool) -> Resolved {
    let mut lib_keys: HashSet<String> = HashSet::new();
    let mut by_title: HashMap<(String, Option<i32>), String> = HashMap::new();
    if let Some(lib) = library {
        for e in lib.iter() {
            lib_keys.insert(e.key().to_string());
            if let Some(t) = e.title() {
                let y = e
                    .date()
                    .or_else(|| e.parents().first().and_then(|p| p.date()))
                    .map(|d| d.year);
                let t = plain(&t.value.to_string())
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                by_title
                    .entry((t, y))
                    .or_insert_with(|| e.key().to_string());
            }
        }
    }

    let mut out = Resolved::default();
    // A source is known by its title and year, so citing it twice gives one key.
    let mut chosen: HashMap<(String, Option<i32>), String> = HashMap::new();
    let mut taken: HashSet<String> = lib_keys.clone();
    let mut cite_items = |items: &mut Vec<CiteItem>, out: &mut Resolved| {
        out.citations += 1;
        if items.iter().any(|i| i.prefix.is_some()) {
            out.prefixes += 1;
        }
        for item in items.iter_mut() {
            let id = (title(&item.data), year(&item.data));
            if let Some(k) = chosen.get(&id) {
                item.key = k.clone();
                continue;
            }
            // A made-up key (smith2019) says nothing about which work it is;
            // only the source's own key can be trusted to name the same entry.
            let key = if own_key(&item.data).is_some_and(|k| lib_keys.contains(&k)) {
                out.matched += 1;
                item.key.clone()
            } else if let Some(k) = by_title.get(&id).filter(|_| !id.0.is_empty()) {
                out.matched += 1;
                k.clone()
            } else {
                let mut key = item.key.clone();
                let mut n = 0u8;
                while taken.contains(&key) {
                    key = format!("{}{}", item.key, (b'a' + n) as char);
                    n = n.saturating_add(1);
                }
                taken.insert(key.clone());
                out.bib.push_str(&bibtex(&key, &item.data));
                out.bib.push('\n');
                out.added.push(key.clone());
                key
            };
            chosen.insert(id, key.clone());
            item.key = key;
        }
    };
    walk_blocks(
        blocks,
        note,
        &mut |items, out| cite_items(items, out),
        &mut out,
    );
    out
}

/// What the import flow needs from a Word file's citations.
#[derive(Debug)]
pub struct Prepared {
    pub resolved: Resolved,
    /// The Typst style matching Zotero's, when Typst has one.
    pub style: Option<String>,
}

/// Resolves the document's citations against `library`. `None` when the
/// document has none.
pub fn prepare(
    doc: &mut super::Imported,
    library: Option<&hayagriva::Library>,
) -> Option<Prepared> {
    let prefs = doc.cite_prefs.clone().unwrap_or_default();
    let resolved = resolve(&mut doc.blocks, library, prefs.note);
    if resolved.citations == 0 {
        return None;
    }
    let style = prefs
        .style_id
        .as_deref()
        .and_then(|id| typst_style(id, prefs.note));
    Some(Prepared { resolved, style })
}

impl Prepared {
    /// What to say in the import preview. `file` is the name of the file the
    /// new sources go in.
    pub fn notes(&self, file: &str) -> Vec<String> {
        let r = &self.resolved;
        let plural = |n: usize, one: &str, many: &str| {
            if n == 1 {
                format!("1 {one}")
            } else {
                format!("{n} {many}")
            }
        };
        let mut out = vec![format!(
            "{} from Zotero came in as citations, so {} your bibliography style.",
            plural(r.citations, "citation", "citations"),
            if r.citations == 1 {
                "it follows"
            } else {
                "they follow"
            },
        )];
        if !r.added.is_empty() {
            out.push(format!(
                "{} {} in your bibliography, so {} in {file}, beside the document.",
                plural(r.added.len(), "source", "sources"),
                if r.added.len() == 1 {
                    "wasn't"
                } else {
                    "weren't"
                },
                if r.added.len() == 1 {
                    "it's"
                } else {
                    "they're"
                },
            ));
        }
        if r.prefixes > 0 {
            out.push(format!(
                "{} had words such as \"see\" before the source, which a citation in \
                 Zerkalo can't hold. They were left out, so check those sentences.",
                plural(r.prefixes, "citation", "citations"),
            ));
        }
        out
    }
}

type Visit<'a> = dyn FnMut(&mut Vec<CiteItem>, &mut Resolved) + 'a;

fn walk_blocks(blocks: &mut [Block], note: bool, f: &mut Visit, out: &mut Resolved) {
    for block in blocks {
        match block {
            Block::Heading { body, .. } | Block::Paragraph(body) => {
                walk_inlines(body, note, f, out)
            }
            Block::List { items, .. } => {
                for item in items {
                    walk_blocks(item, note, f, out);
                }
            }
            Block::Quote(inner) => walk_blocks(inner, note, f, out),
            Block::Table { rows } => {
                for cell in rows.iter_mut().flatten() {
                    walk_inlines(cell, note, f, out);
                }
            }
            Block::Code { .. } | Block::Image { .. } | Block::Rule => {}
        }
    }
}

fn walk_inlines(inlines: &mut [Inline], note: bool, f: &mut Visit, out: &mut Resolved) {
    for inline in inlines.iter_mut() {
        if note {
            if let Inline::Footnote(paras) = inline {
                if let Some(items) = only_a_citation(paras) {
                    *inline = Inline::Cite(items);
                }
            }
        }
        match inline {
            Inline::Cite(items) => f(items, out),
            Inline::Bold(inner) | Inline::Italic(inner) => walk_inlines(inner, note, f, out),
            Inline::Link { body, .. } | Inline::Tracked { body, .. } => {
                walk_inlines(body, note, f, out)
            }
            Inline::Footnote(paras) => {
                for p in paras {
                    walk_inlines(p, note, f, out);
                }
            }
            Inline::Text(_) | Inline::Code(_) | Inline::Break => {}
        }
    }
}

/// The citation, when a note holds that and nothing else but its full stop.
fn only_a_citation(paras: &[Vec<Inline>]) -> Option<Vec<CiteItem>> {
    let [para] = paras else { return None };
    let mut cite = None;
    for inline in para {
        match inline {
            Inline::Cite(items) if cite.is_none() => cite = Some(items.clone()),
            Inline::Text(t) if t.trim().trim_end_matches('.').is_empty() => {}
            _ => return None,
        }
    }
    cite
}

/// A BibTeX entry for a CSL-JSON source.
fn bibtex(key: &str, data: &Value) -> String {
    let s = |k: &str| {
        data.get(k)
            .and_then(|v| {
                v.as_str()
                    .map(str::to_string)
                    .or(v.as_i64().map(|n| n.to_string()))
            })
            .map(|v| strip_tags(&v))
            .filter(|v| !v.trim().is_empty())
    };
    let kind = match data.get("type").and_then(Value::as_str).unwrap_or("") {
        "article-journal" | "article-magazine" | "article-newspaper" | "article" | "review"
        | "review-book" => "article",
        "book" | "classic" => "book",
        "chapter" | "entry" | "entry-dictionary" | "entry-encyclopedia" => "incollection",
        "paper-conference" => "inproceedings",
        "thesis" => "thesis",
        "report" => "report",
        "webpage" | "post-weblog" | "post" => "online",
        _ => "misc",
    };
    let names = |role: &str| -> Option<String> {
        let list = data.get(role)?.as_array()?;
        let names: Vec<String> = list
            .iter()
            .filter_map(|p| {
                if let Some(lit) = p.get("literal").and_then(Value::as_str) {
                    return Some(format!("{{{}}}", esc(lit)));
                }
                let family = p.get("family").and_then(Value::as_str)?;
                let particle = p
                    .get("non-dropping-particle")
                    .and_then(Value::as_str)
                    .map(|x| format!("{x} "))
                    .unwrap_or_default();
                let last = format!("{particle}{}", esc(family));
                let given = p
                    .get("given")
                    .and_then(Value::as_str)
                    .filter(|g| !g.is_empty());
                let suffix = p
                    .get("suffix")
                    .and_then(Value::as_str)
                    .filter(|g| !g.is_empty());
                Some(match (given, suffix) {
                    (Some(g), Some(x)) => format!("{last}, {}, {}", esc(x), esc(g)),
                    (Some(g), None) => format!("{last}, {}", esc(g)),
                    _ => format!("{{{last}}}"),
                })
            })
            .collect();
        (!names.is_empty()).then(|| names.join(" and "))
    };

    let mut fields: Vec<(&str, String)> = Vec::new();
    for (role, field) in [
        ("author", "author"),
        ("editor", "editor"),
        ("translator", "translator"),
    ] {
        if let Some(n) = names(role) {
            fields.push((field, n));
        }
    }
    let mut text = |field: &'static str, value: Option<String>| {
        if let Some(v) = value {
            fields.push((field, esc(&v)));
        }
    };
    text("title", s("title"));
    let container = match kind {
        "article" => "journaltitle",
        "incollection" | "inproceedings" => "booktitle",
        _ => "howpublished",
    };
    text(container, s("container-title"));
    text("series", s("collection-title"));
    text("date", date(data));
    text("publisher", s("publisher"));
    text("location", s("publisher-place"));
    text("volume", s("volume"));
    text("number", s("issue").or_else(|| s("number")));
    text("edition", s("edition"));
    text("pages", s("page"));
    text("doi", s("DOI"));
    text("isbn", s("ISBN"));
    text("issn", s("ISSN"));
    text("url", s("URL"));

    let mut out = format!("@{kind}{{{key},\n");
    for (name, value) in fields {
        out.push_str(&format!("  {name} = {{{value}}},\n"));
    }
    out.push_str("}\n");
    out
}

fn esc(s: &str) -> String {
    crate::cited_refs::bibtex_escape(s)
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if in_tag => {}
            c => out.push(c),
        }
    }
    out
}

fn date(data: &Value) -> Option<String> {
    let parts = data.pointer("/issued/date-parts/0")?.as_array()?;
    let nums: Vec<i64> = parts
        .iter()
        .filter_map(|v| v.as_i64().or(v.as_str().and_then(|s| s.parse().ok())))
        .collect();
    match nums.as_slice() {
        [y] => Some(format!("{y:04}")),
        [y, m] => Some(format!("{y:04}-{m:02}")),
        [y, m, d, ..] => Some(format!("{y:04}-{m:02}-{d:02}")),
        [] => year(data).map(|y| y.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instr(items: &str, shown: &str) -> String {
        format!(
            r#"ADDIN ZOTERO_ITEM CSL_CITATION {{"citationID":"a1","properties":{{"formattedCitation":"{shown}","plainCitation":"{shown}","noteIndex":0}},"citationItems":[{items}],"schema":"https://github.com/citation-style-language/schema/raw/master/csl-citation.json"}}"#
        )
    }

    const SMITH: &str = r#"{"id":1,"uris":["http://zotero.org/users/1/items/AB"],"itemData":{"id":1,"type":"book","title":"The Gospel of Mark","author":[{"family":"Smith","given":"Jane"}],"issued":{"date-parts":[["2019"]]},"publisher":"Fortress","publisher-place":"Minneapolis"}"#;

    #[test]
    fn a_zotero_field_gives_its_sources_and_pages() {
        let i = instr(
            &format!(r#"{SMITH},"locator":"12","label":"page"}}"#),
            "(Smith 2019, 12)",
        );
        let Field::Citation(items) = classify(&i) else {
            panic!("not read as a citation")
        };
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].key, "smith2019");
        assert_eq!(items[0].supplement.as_deref(), Some("12"));

        // Where the style writes the label, it's kept.
        let i = instr(
            &format!(r#"{SMITH},"locator":"12-14","label":"page"}}"#),
            "(Smith 2019, pp. 12-14)",
        );
        let Field::Citation(items) = classify(&i) else {
            panic!()
        };
        assert_eq!(items[0].supplement.as_deref(), Some("pp. 12-14"));
    }

    #[test]
    fn better_bibtex_keys_are_used_as_they_are() {
        let data: Value = serde_json::from_str(
            r#"{"title":"X","note":"Some note\nCitation Key: marcus2000mark","author":[{"family":"Marcus"}]}"#,
        )
        .unwrap();
        assert_eq!(candidate_key(&data), "marcus2000mark");
        let data: Value =
            serde_json::from_str(r#"{"citation-key":"hays1989echoes","title":"Echoes"}"#).unwrap();
        assert_eq!(candidate_key(&data), "hays1989echoes");
    }

    #[test]
    fn the_bibliography_field_is_recognised() {
        assert!(matches!(
            classify(
                r#"ADDIN ZOTERO_BIBL {"uncited":[],"omitted":[],"custom":[]} CSL_BIBLIOGRAPHY"#
            ),
            Field::Bibliography
        ));
        assert!(matches!(classify(" PAGE "), Field::Other));
        assert!(matches!(
            classify("ADDIN ZOTERO_ITEM CSL_CITATION {broken"),
            Field::Unreadable
        ));
    }

    #[test]
    fn sources_in_the_library_keep_its_keys_and_the_rest_are_written_out() {
        let lib = hayagriva::io::from_biblatex_str(
            "@book{jsmith, author = {Smith, Jane}, title = {The Gospel of Mark}, date = {2019}}\n\
             @book{smith2020, author = {Smith, Ann}, title = {Other}, date = {2020}}",
        )
        .unwrap();
        let Field::Citation(a) = classify(&instr(&format!("{SMITH}}}"), "x")) else {
            panic!()
        };
        let other = r#"{"id":2,"itemData":{"type":"article-journal","title":"Mark & <i>Q</i>","author":[{"family":"Smith","given":"Ann"}],"issued":{"date-parts":[[2020,3]]},"container-title":"NTS","volume":"5"}}"#;
        let Field::Citation(b) = classify(&instr(other, "x")) else {
            panic!()
        };
        let mut blocks = vec![Block::Paragraph(vec![
            Inline::Cite(a),
            Inline::Text(" and ".into()),
            Inline::Cite(b.clone()),
            Inline::Cite(b),
        ])];
        let r = resolve(&mut blocks, Some(&lib), false);
        assert_eq!(r.citations, 3);
        assert_eq!(r.matched, 1);
        // smith2020 is taken by another work in the library.
        assert_eq!(r.added, vec!["smith2020a".to_string()]);
        assert!(r.bib.contains("@article{smith2020a,"), "{}", r.bib);
        assert!(r.bib.contains("title = {Mark \\& Q}"), "{}", r.bib);
        assert!(r.bib.contains("journaltitle = {NTS}"), "{}", r.bib);
        assert!(r.bib.contains("date = {2020-03}"), "{}", r.bib);
        let Block::Paragraph(p) = &blocks[0] else {
            panic!()
        };
        let keys: Vec<&str> = p
            .iter()
            .filter_map(|i| match i {
                Inline::Cite(items) => Some(items[0].key.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(keys, ["jsmith", "smith2020a", "smith2020a"]);
        // What was written out reads back as a bibliography.
        let back = hayagriva::io::from_biblatex_str(&r.bib).unwrap();
        assert!(back.get("smith2020a").is_some());
    }

    #[test]
    fn a_note_that_was_only_a_citation_becomes_the_citation() {
        let Field::Citation(a) = classify(&instr(&format!("{SMITH}}}"), "x")) else {
            panic!()
        };
        let mut blocks = vec![Block::Paragraph(vec![
            Inline::Text("Mark is early".into()),
            Inline::Footnote(vec![vec![
                Inline::Cite(a.clone()),
                Inline::Text(".".into()),
            ]]),
            Inline::Text(" Or not".into()),
            Inline::Footnote(vec![vec![
                Inline::Text("See ".into()),
                Inline::Cite(a),
                Inline::Text(".".into()),
            ]]),
        ])];
        resolve(&mut blocks, None, true);
        let Block::Paragraph(p) = &blocks[0] else {
            panic!()
        };
        assert!(matches!(p[1], Inline::Cite(_)));
        assert!(matches!(p[3], Inline::Footnote(_)));
    }

    #[test]
    fn zotero_preferences_give_the_style() {
        // As Zerkalo's own export writes them, split mid-element.
        let xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><property fmtid="{D5CDD505-2E9C-101B-9397-08002B2CF9AE}" pid="2" name="ZOTERO_PREF_1"><vt:lpwstr>&lt;data data-version="3"&gt;&lt;session id="X"/&gt;&lt;style id="http://www.zotero.org/styles/chicago-note-bibliography" hasBibliography="1"/&gt;&lt;prefs&gt;&lt;pref </vt:lpwstr></property><property fmtid="{D5CDD505-2E9C-101B-9397-08002B2CF9AE}" pid="3" name="ZOTERO_PREF_2"><vt:lpwstr>name="noteType" value="1"/&gt;&lt;/prefs&gt;&lt;/data&gt;</vt:lpwstr></property></Properties>"#;
        let p = prefs(xml).expect("prefs");
        assert!(p.note);
        assert_eq!(
            typst_style(p.style_id.as_deref().unwrap(), p.note).as_deref(),
            Some("chicago-notes")
        );
        assert_eq!(
            typst_style("http://www.zotero.org/styles/apa", false).as_deref(),
            Some("apa")
        );
        assert_eq!(
            typst_style("http://www.zotero.org/styles/nowhere", false),
            None
        );
    }
}
