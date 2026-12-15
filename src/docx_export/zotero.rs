//! Zotero citation fields in the Word file, so a copy sent to a professor or an
//! editor still works with Zotero's Word plugin: Refresh restyles the citations,
//! Add/Edit Citation edits them, and the bibliography follows.
//!
//! Each citation Typst printed becomes an `ADDIN ZOTERO_ITEM CSL_CITATION` field
//! whose JSON carries the source's details (CSL-JSON, taken from your library),
//! so the Word file is complete on a computer whose Zotero doesn't have your
//! library. The reference list becomes an `ADDIN ZOTERO_BIBL` field, and the
//! document's style is set in Zotero's own document preferences.
//!
//! The field shows exactly what Typst printed, and its recorded text matches, so
//! Zotero doesn't take the file's citations for hand-edited ones.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use hayagriva::types::{EntryType, Person};
use hayagriva::{Entry, Library};
use serde_json::{json, Map, Value};

use super::convert::{Block, Doc, PStyle, Para, Run};

/// The bibliographies `root_file` cites from: each file's `#bibliography(...)`
/// (or the commented-out line a document without a list keeps), else the
/// configured one, as the preview compile picks it.
pub fn libraries(
    root_file: &Path,
    overrides: &HashMap<PathBuf, String>,
    configured: Option<&Path>,
) -> Vec<Library> {
    let project_root = root_file.parent().unwrap_or(Path::new("."));
    let mut paths: Vec<PathBuf> = Vec::new();
    for (file, disk) in crate::project::manuscript_files(root_file, project_root) {
        let text = overrides.get(&file).unwrap_or(&disk);
        let named = crate::styles::find_bibliography_path(text).or_else(|| {
            let line = text.lines().find_map(|l| {
                let rest = l.trim_start().strip_prefix("//")?;
                let rest = rest.trim_start_matches('/').trim_start();
                rest.starts_with("#bibliography(").then_some(rest)
            })?;
            crate::styles::find_bibliography_path(line)
        });
        if let Some(named) = named {
            let named = Path::new(named);
            let dir = file.parent().unwrap_or(project_root);
            let path = if named.is_absolute() {
                named.to_path_buf()
            } else {
                dir.join(named)
            };
            if path.is_file() && !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    if paths.is_empty() {
        if let Some(source) = crate::bib_source::resolve(None, configured, None, project_root) {
            paths.push(crate::bibliography::bib_target_path(&source.path));
        }
    }
    paths
        .iter()
        .filter_map(|p| crate::word_cites::read_library(p))
        .collect()
}

/// The CSL id (a zotero.org address) and whether it's a note style, for the
/// document's citation style.
pub fn style_of(root_file: &Path, content: &str) -> Option<(String, bool)> {
    let project_root = root_file.parent();
    let name = crate::word_cites::style_name(content, root_file, project_root)?;
    let style = crate::word_cites::load_style(&name, root_file, project_root)?;
    let note = style.info.category.iter().any(|c| {
        matches!(
            c,
            hayagriva::citationberg::StyleCategory::CitationFormat {
                format: hayagriva::citationberg::CitationFormat::Note
            }
        )
    });
    Some((style.info.id.clone(), note))
}

/// Turns the citations in `doc` into Zotero fields. Returns why it couldn't, in
/// a plain sentence for the export log, and changes nothing then.
pub fn attach(
    doc: &mut Doc,
    libraries: &[Library],
    style: Option<(String, bool)>,
) -> Result<usize, String> {
    if doc.cite_links.is_empty() {
        return Ok(0);
    }
    if doc.cite_links.len() != doc.cites.len() {
        return Err(format!(
            "Citations are plain text, not Zotero citations: {} citations printed {} links, \
             so Zerkalo couldn't tell which was which",
            doc.cites.len(),
            doc.cite_links.len()
        ));
    }
    // Each bibliography entry must be one key, and each key one entry.
    let mut key_of: HashMap<&str, &str> = HashMap::new();
    let mut link_of: HashMap<&str, &str> = HashMap::new();
    for (link, (key, _)) in doc.cite_links.iter().zip(&doc.cites) {
        if *key_of.entry(link).or_insert(key) != key || *link_of.entry(key).or_insert(link) != link
        {
            return Err(
                "Citations are plain text, not Zotero citations: Zerkalo couldn't match them \
                 to your sources"
                    .into(),
            );
        }
    }
    let entries: HashMap<String, Value> = doc
        .cites
        .iter()
        .filter_map(|(key, _)| {
            let entry = libraries.iter().find_map(|l| l.get(key))?;
            Some((key.clone(), item_data(key, entry)))
        })
        .collect();

    let cites = doc.cites.clone();
    let mut made = 0;
    let mut next_id = 0usize;
    let mut fields = |runs: &mut Vec<Run>, note: usize| {
        let (out, n) = with_fields(std::mem::take(runs), &cites, &entries, note, &mut next_id);
        *runs = out;
        made += n;
    };
    for block in &mut doc.blocks {
        match block {
            Block::Para(p) => fields(&mut p.runs, 0),
            Block::Table(rows) => {
                for cell in rows.iter_mut().flatten() {
                    for p in &mut cell.paras {
                        fields(&mut p.runs, 0);
                    }
                }
            }
            _ => {}
        }
    }
    for (i, note) in doc.notes.iter_mut().enumerate() {
        let last = note.paras.len().saturating_sub(1);
        for (j, p) in note.paras.iter_mut().enumerate() {
            if j == last {
                take_final_full_stop(&mut p.runs);
            }
            fields(&mut p.runs, i + 1);
        }
    }
    if made == 0 {
        return Ok(0);
    }
    wrap_bibliography(&mut doc.blocks);
    let (id, note) = style.unwrap_or_else(|| {
        (
            "http://www.zotero.org/styles/chicago-note-bibliography".into(),
            true,
        )
    });
    doc.zotero_pref = Some(pref(&id, note));
    Ok(made)
}

/// In a note, a citation that ends the note takes the full stop after it, as
/// Zotero's own note citations do, so a refresh doesn't print two.
fn take_final_full_stop(runs: &mut [Run]) {
    let Some(last) = runs
        .iter()
        .rposition(|r| !matches!(r, Run::Text(t, _) if t.trim().is_empty()))
    else {
        return;
    };
    if last == 0 {
        return;
    }
    let before = is_cite(&runs[last - 1]);
    if let (Run::Text(t, f), Some(c)) = (&runs[last], before) {
        if t.trim() == "." && f.cite.is_none() {
            let mut f = *f;
            f.cite = Some(c);
            runs[last] = Run::Text(t.clone(), f);
        }
    }
}

fn is_cite(run: &Run) -> Option<u32> {
    match run {
        Run::Text(_, f) => f.cite,
        _ => None,
    }
}

fn text_of(run: &Run) -> &str {
    match run {
        Run::Text(t, _) => t,
        _ => "",
    }
}

/// `runs` with each group of adjacent citations ("(Alpha 2001; Beta 2002)")
/// wrapped in one field. Separators and the brackets around the group go inside.
fn with_fields(
    runs: Vec<Run>,
    cites: &[(String, String)],
    entries: &HashMap<String, Value>,
    note: usize,
    next_id: &mut usize,
) -> (Vec<Run>, usize) {
    let mut runs = runs;
    let mut out = Vec::with_capacity(runs.len());
    let mut made = 0;
    let mut i = 0;
    while i < runs.len() {
        if is_cite(&runs[i]).is_none() {
            out.push(runs[i].clone());
            i += 1;
            continue;
        }
        // The group: citation runs, and separators between them.
        let mut end = i;
        let mut j = i;
        while j < runs.len() {
            if is_cite(&runs[j]).is_some() {
                end = j;
                j += 1;
            } else if matches!(text_of(&runs[j]).trim(), ";" | "," | "")
                && matches!(&runs[j], Run::Text(..))
            {
                j += 1;
            } else {
                break;
            }
        }
        let mut group: Vec<Run> = runs[i..=end].to_vec();
        let mut ids: Vec<u32> = Vec::new();
        for r in &group {
            if let Some(c) = is_cite(r) {
                if ids.last() != Some(&c) {
                    ids.push(c);
                }
            }
        }
        let keys: Option<Vec<&(String, String)>> =
            ids.iter().map(|&c| cites.get(c as usize)).collect();
        let Some(keys) = keys.filter(|k| k.iter().all(|(key, _)| entries.contains_key(key))) else {
            out.extend(group);
            i = end + 1;
            continue;
        };
        // An opening bracket just before, and the closing one just after.
        if let Some(Run::Text(t, f)) = out.last_mut() {
            if t.ends_with(['(', '[']) {
                let bracket = t.pop().map(String::from).unwrap_or_default();
                group.insert(0, Run::Text(bracket, *f));
            }
        }
        if let Some(Run::Text(t, f)) = runs.get_mut(end + 1) {
            if t.starts_with([')', ']']) {
                group.push(Run::Text(t.remove(0).to_string(), *f));
            }
        }
        let plain: String = group.iter().map(text_of).collect();
        *next_id += 1;
        out.push(Run::FieldBegin(citation_instr(
            &keys, entries, &plain, note, *next_id,
        )));
        out.extend(group);
        out.push(Run::FieldEnd);
        made += 1;
        i = end + 1;
    }
    out.retain(|r| !matches!(r, Run::Text(t, _) if t.is_empty()));
    (out, made)
}

fn citation_instr(
    keys: &[&(String, String)],
    entries: &HashMap<String, Value>,
    plain: &str,
    note: usize,
    n: usize,
) -> String {
    let items: Vec<Value> = keys
        .iter()
        .map(|(key, supplement)| {
            let mut item = Map::new();
            item.insert("id".into(), json!(key));
            item.insert("itemData".into(), entries[key].clone());
            match locator(supplement) {
                Some((label, loc)) => {
                    item.insert("locator".into(), json!(loc));
                    item.insert("label".into(), json!(label));
                }
                None if !supplement.is_empty() => {
                    item.insert("suffix".into(), json!(supplement));
                }
                None => {}
            }
            Value::Object(item)
        })
        .collect();
    let citation = json!({
        "citationID": format!("zk{n:06}"),
        "properties": {
            "formattedCitation": plain,
            "plainCitation": plain,
            "noteIndex": note,
        },
        "citationItems": items,
        "schema": "https://github.com/citation-style-language/schema/raw/master/csl-citation.json",
    });
    format!("ADDIN ZOTERO_ITEM CSL_CITATION {citation}")
}

/// A supplement's locator in Zotero's terms: "p. 12" → ("page", "12").
fn locator(supplement: &str) -> Option<(&'static str, String)> {
    let s = supplement.trim();
    if s.is_empty() {
        return None;
    }
    const LABELS: &[(&str, &str)] = &[
        ("pp.", "page"),
        ("p.", "page"),
        ("chaps.", "chapter"),
        ("chap.", "chapter"),
        ("ch.", "chapter"),
        ("§§", "section"),
        ("§", "section"),
        ("sec.", "section"),
        ("vols.", "volume"),
        ("vol.", "volume"),
        ("nn.", "note"),
        ("n.", "note"),
        ("paras.", "paragraph"),
        ("para.", "paragraph"),
        ("¶", "paragraph"),
        ("ll.", "line"),
        ("l.", "line"),
        ("cols.", "column"),
        ("col.", "column"),
        ("figs.", "figure"),
        ("fig.", "figure"),
        ("bk.", "book"),
    ];
    let (label, rest) = LABELS
        .iter()
        .find_map(|(prefix, label)| s.strip_prefix(prefix).map(|r| (*label, r.trim())))
        .unwrap_or(("page", s));
    let roman = |c: char| "ivxlcdm".contains(c.to_ascii_lowercase());
    let place = rest
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_digit() || roman(c))
        && rest
            .split(|c: char| !c.is_alphabetic())
            .all(|w| w.chars().count() <= 2 || w.chars().all(roman));
    place.then(|| (label, rest.to_string()))
}

/// The reference list, from its first paragraph to its last, as one field.
fn wrap_bibliography(blocks: &mut [Block]) {
    let is_bib = |b: &Block| {
        matches!(
            b,
            Block::Para(Para {
                style: PStyle::Bibliography,
                ..
            })
        )
    };
    let (Some(first), Some(last)) = (
        blocks.iter().position(is_bib),
        blocks.iter().rposition(is_bib),
    ) else {
        return;
    };
    if let Block::Para(p) = &mut blocks[first] {
        p.runs.insert(
            0,
            Run::FieldBegin(
                r#"ADDIN ZOTERO_BIBL {"uncited":[],"omitted":[],"custom":[]} CSL_BIBLIOGRAPHY"#
                    .into(),
            ),
        );
    }
    if let Block::Para(p) = &mut blocks[last] {
        p.runs.push(Run::FieldEnd);
    }
}

/// Zotero's document preferences: the style, fields (not bookmarks), and
/// footnotes for a note style.
fn pref(style_id: &str, note: bool) -> String {
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('<', "&lt;")
    };
    let note_pref = if note {
        r#"<pref name="noteType" value="1"/>"#
    } else {
        ""
    };
    format!(
        r#"<data data-version="3" zotero-version="7.0"><session id="{session}"/><style id="{id}" locale="en-US" hasBibliography="1" bibliographyStyleHasBeenSet="1"/><prefs><pref name="fieldType" value="Field"/>{note_pref}</prefs></data>"#,
        session = session_id(style_id),
        id = esc(style_id),
    )
}

/// Eight letters and digits, different from file to file.
fn session_id(seed: &str) -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write(seed.as_bytes());
    let mut n = h.finish();
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    (0..8)
        .map(|_| {
            let c = alphabet[(n % alphabet.len() as u64) as usize] as char;
            n /= alphabet.len() as u64;
            c
        })
        .collect()
}

/// Zotero keeps its preferences in custom document properties of at most 255
/// characters each: `ZOTERO_PREF_1`, `ZOTERO_PREF_2`…
pub fn pref_chunks(pref: &str) -> Vec<String> {
    let chars: Vec<char> = pref.chars().collect();
    chars.chunks(255).map(|c| c.iter().collect()).collect()
}

fn person(p: &Person) -> Value {
    let mut m = Map::new();
    match &p.given_name {
        Some(given) => {
            m.insert("family".into(), json!(p.name));
            m.insert("given".into(), json!(given));
        }
        None => {
            m.insert("literal".into(), json!(p.name));
        }
    }
    if let Some(prefix) = &p.prefix {
        m.insert("non-dropping-particle".into(), json!(prefix));
    }
    if let Some(suffix) = &p.suffix {
        m.insert("suffix".into(), json!(suffix));
    }
    Value::Object(m)
}

fn csl_type(e: &Entry) -> &'static str {
    let parent = e.parents().first().map(|p| *p.entry_type());
    match (e.entry_type(), parent) {
        (EntryType::Article, Some(EntryType::Newspaper)) => "article-newspaper",
        (EntryType::Article, Some(EntryType::Periodical)) => "article-journal",
        (EntryType::Article, Some(EntryType::Blog)) => "post-weblog",
        (EntryType::Article, Some(EntryType::Proceedings | EntryType::Conference)) => {
            "paper-conference"
        }
        (EntryType::Article, _) => "article",
        (EntryType::Chapter | EntryType::Anthos, Some(EntryType::Proceedings)) => {
            "paper-conference"
        }
        (EntryType::Chapter | EntryType::Anthos, _) => "chapter",
        (EntryType::Entry, _) => "entry-encyclopedia",
        (EntryType::Book | EntryType::Anthology | EntryType::Reference, _) => "book",
        (EntryType::Proceedings, _) => "book",
        (EntryType::Thesis, _) => "thesis",
        (EntryType::Report, _) => "report",
        (EntryType::Web, _) => "webpage",
        (EntryType::Manuscript, _) => "manuscript",
        (EntryType::Periodical, _) => "periodical",
        (EntryType::Patent, _) => "patent",
        (EntryType::Case, _) => "legal_case",
        (EntryType::Legislation, _) => "legislation",
        (EntryType::Post | EntryType::Thread, _) => "post",
        (EntryType::Artwork, _) => "graphic",
        _ => "document",
    }
}

/// A source's details as CSL-JSON, as Zotero stores them in a citation.
pub fn item_data(key: &str, e: &Entry) -> Value {
    let mut m = Map::new();
    m.insert("id".into(), json!(key));
    m.insert("citation-key".into(), json!(key));
    m.insert("type".into(), json!(csl_type(e)));
    if let Some(t) = e.title() {
        m.insert("title".into(), json!(t.to_string()));
    }
    let names = |list: Option<&[Person]>| -> Option<Value> {
        let list = list.filter(|l| !l.is_empty())?;
        Some(Value::Array(list.iter().map(person).collect()))
    };
    if let Some(a) = names(e.authors()) {
        m.insert("author".into(), a);
    }
    let parent = e.parents().first();
    if let Some(ed) = names(e.editors()).or_else(|| names(parent.and_then(|p| p.editors()))) {
        m.insert("editor".into(), ed);
    }
    if let Some(p) = parent {
        if let Some(t) = p.title() {
            m.insert("container-title".into(), json!(t.to_string()));
        }
        if let Some(t) = p.parents().first().and_then(|g| g.title()) {
            m.insert("collection-title".into(), json!(t.to_string()));
        }
    }
    if let Some(d) = e.map(|x| x.date()) {
        let mut parts = vec![json!(d.year)];
        if let Some(month) = d.month {
            parts.push(json!(month + 1));
            if let Some(day) = d.day {
                parts.push(json!(day + 1));
            }
        }
        m.insert("issued".into(), json!({ "date-parts": [parts] }));
    }
    if let Some(publisher) = e.map(|x| x.publisher()) {
        if let Some(name) = publisher.name() {
            m.insert("publisher".into(), json!(name.to_string()));
        }
        if let Some(place) = publisher.location() {
            m.insert("publisher-place".into(), json!(place.to_string()));
        }
    }
    if !m.contains_key("publisher-place") {
        if let Some(place) = e.map(|x| x.location()) {
            m.insert("publisher-place".into(), json!(place.to_string()));
        }
    }
    if let Some(v) = e.map(|x| x.volume()) {
        m.insert("volume".into(), json!(v.to_string()));
    }
    if let Some(v) = e.map(|x| x.issue()) {
        m.insert("issue".into(), json!(v.to_string()));
    }
    if let Some(v) = e.page_range() {
        m.insert("page".into(), json!(v.to_string()));
    }
    if let Some(v) = e.edition() {
        m.insert("edition".into(), json!(v.to_string()));
    }
    if let Some(v) = e.doi() {
        m.insert("DOI".into(), json!(v));
    }
    if let Some(v) = e.isbn() {
        m.insert("ISBN".into(), json!(v));
    }
    if let Some(v) = e.issn().or_else(|| parent.and_then(|p| p.issn())) {
        m.insert("ISSN".into(), json!(v));
    }
    if let Some(u) = e.url() {
        m.insert("URL".into(), json!(u.value.to_string()));
    }
    Value::Object(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplements_become_zotero_locators() {
        assert_eq!(locator("p. 12"), Some(("page", "12".into())));
        assert_eq!(locator("pp. 12–15"), Some(("page", "12–15".into())));
        assert_eq!(locator("12"), Some(("page", "12".into())));
        assert_eq!(locator("chap. 3"), Some(("chapter", "3".into())));
        assert_eq!(locator("§ 4.2"), Some(("section", "4.2".into())));
        assert_eq!(locator("xiv"), Some(("page", "xiv".into())));
        assert_eq!(locator("see also chapter 2"), None);
        assert_eq!(locator(""), None);
    }

    #[test]
    fn long_preferences_are_split_as_zotero_reads_them() {
        let pref = "x".repeat(600);
        let chunks = pref_chunks(&pref);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks.concat(), pref);
        assert!(chunks.iter().all(|c| c.len() <= 255));
    }

    #[test]
    fn a_chapter_carries_its_book_and_editors() {
        let lib = hayagriva::io::from_biblatex_str(
            "@incollection{c, author={Doe, Jane}, title={The Chapter}, booktitle={The Book}, \
             editor={Roe, Rick}, publisher={Fortress}, address={Minneapolis}, year={2019}, pages={10--20}}",
        )
        .unwrap();
        let item = item_data("c", lib.get("c").unwrap());
        assert_eq!(item["type"], "chapter");
        assert_eq!(item["container-title"], "The Book");
        assert_eq!(item["editor"][0]["family"], "Roe");
        assert_eq!(item["publisher"], "Fortress");
        assert_eq!(item["publisher-place"], "Minneapolis");
        assert!(matches!(item["page"].as_str(), Some("10–20" | "10-20")));
    }
}
