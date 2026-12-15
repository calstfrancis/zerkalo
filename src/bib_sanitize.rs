//! Makes a `.bib` file's date field as forgiving to read as Zotero/BetterBibTeX
//! itself is to write — Typst's own bibliography loader is strict about date
//! syntax and fails the parse of the *entire file* over one bad entry (see
//! `KILLER-APP-PLAN.md`-adjacent bug report, 2026-08-18: a single
//! `year = {Winter/Spring 2001}` from a Zotero export took down every
//! citation in the document, not just that one), while Zerkalo's own citation
//! panel (via the same `biblatex` crate, used more leniently here) reads the
//! same file without complaint.

use biblatex::{Bibliography, Chunks, ChunksExt, PermissiveType};

/// Rewrites `content` so any entry whose date/year field `biblatex` can't
/// interpret as a proper date has *that one field* replaced with a plain
/// 4-digit year extracted from the same text (or emptied out, if no
/// plausible year is found in it at all). Every other byte of the file —
/// including every other field of the same entry, and every other entry
/// entirely — is left untouched.
///
/// Returns `None` when nothing needed fixing (the caller should just use the
/// original file as-is), or when the file doesn't parse as valid BibTeX
/// syntax at all — a different, syntax-level problem this can't repair.
pub fn sanitize_bib(content: &str) -> Option<String> {
    let bib = Bibliography::parse(content).ok()?;

    let mut fixes: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    for entry in bib.iter() {
        let needs_fix = matches!(entry.date(), Err(_) | Ok(PermissiveType::Chunks(_)));
        if !needs_fix {
            continue;
        }
        let Some((_, chunks)) = entry
            .fields
            .get_key_value("date")
            .or_else(|| entry.fields.get_key_value("year"))
        else {
            continue;
        };
        let Some(span) = chunks_span(chunks) else {
            continue;
        };
        let replacement = extract_year(&content[span.clone()]).unwrap_or_default();
        fixes.push((span, replacement));
    }

    if fixes.is_empty() {
        return None;
    }

    fixes.sort_by_key(|(span, _)| span.start);
    let mut out = String::with_capacity(content.len());
    let mut pos = 0;
    for (span, replacement) in fixes {
        out.push_str(&content[pos..span.start]);
        out.push_str(&replacement);
        pos = span.end;
    }
    out.push_str(&content[pos..]);
    Some(out)
}

/// Title fields hayagriva reads, each with the subtitle and title addendum
/// that biblatex prints after it but hayagriva 0.10 ignores
/// ("Ignoring subtitle and titleaddon for now", `interop.rs`).
const TITLE_PARTS: &[(&str, &str, &str)] = &[
    ("title", "subtitle", "titleaddon"),
    ("booktitle", "booksubtitle", "booktitleaddon"),
    ("maintitle", "mainsubtitle", "maintitleaddon"),
    ("journaltitle", "journalsubtitle", "journaltitleaddon"),
];

/// Folds each subtitle and title addendum into its title the way biblatex
/// prints them ("Title: Subtitle. Addendum"), so a citation built by Typst
/// doesn't silently lose them. Only the title fields change; the subtitle
/// fields stay where they are. `None` when nothing needed folding or the file
/// doesn't parse.
pub fn fold_subtitles(content: &str) -> Option<String> {
    let bib = Bibliography::parse(content).ok()?;
    let mut fixes: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    for entry in bib.iter() {
        for (title, sub, addon) in TITLE_PARTS {
            let Some(title_span) = entry
                .fields
                .get(*title)
                .and_then(|c| balanced_span(content, c))
            else {
                continue;
            };
            let part = |field: &str| {
                entry
                    .fields
                    .get(field)
                    .and_then(|c| balanced_span(content, c))
                    .map(|r| content[r].trim().to_string())
                    .filter(|t| !t.is_empty())
            };
            let (sub, addon) = (part(sub), part(addon));
            if sub.is_none() && addon.is_none() {
                continue;
            }
            let mut folded = content[title_span.clone()].trim_end().to_string();
            if let Some(sub) = sub {
                folded.push_str(if ends_in_stop(&folded) { " " } else { ": " });
                folded.push_str(&sub);
            }
            if let Some(addon) = addon {
                folded.push_str(if ends_in_stop(&folded) { " " } else { ". " });
                folded.push_str(&addon);
            }
            fixes.push((title_span, folded));
        }
    }
    apply(content, fixes)
}

/// Everything Typst should read in place of a `.bib` file: malformed dates
/// made readable ([`sanitize_bib`]) and subtitles folded into their titles
/// ([`fold_subtitles`]). `None` when the file is right as it is.
pub fn prepare_for_typst(content: &str) -> Option<String> {
    match sanitize_bib(content) {
        Some(fixed) => Some(fold_subtitles(&fixed).unwrap_or(fixed)),
        None => fold_subtitles(content),
    }
}

/// biblatex fields that Typst's citations leave out, for an entry, in the
/// words the Citations panel shows them in. Each one is something a reader
/// of the citation would otherwise never know was there: the original date
/// of a reprint (Barth, Calvin), a newspaper or magazine article's kind, or
/// an editor who revised or redacted rather than edited.
pub fn ignored_fields(entry: &biblatex::Entry) -> Vec<&'static str> {
    const FIELDS: &[(&str, &str)] = &[
        ("origdate", "original date"),
        ("origyear", "original date"),
        ("origpublisher", "original publisher"),
        ("origlocation", "original place"),
        ("origtitle", "original title"),
        ("origlanguage", "original language"),
        ("entrysubtype", "kind of article"),
        ("related", "related work"),
    ];
    let mut out: Vec<&'static str> = Vec::new();
    for (field, words) in FIELDS {
        if entry.fields.contains_key(*field) && !out.contains(words) {
            out.push(words);
        }
    }
    for field in ["editortype", "editoratype", "editorbtype", "editorctype"] {
        let role = entry
            .fields
            .get(field)
            .map(|c| c.format_verbatim().trim().to_ascii_lowercase());
        // hayagriva prints these three as a plain editor.
        if matches!(
            role.as_deref(),
            Some("redactor" | "reviser" | "continuator")
        ) && !out.contains(&"editor's role")
        {
            out.push("editor's role");
        }
    }
    out
}

fn ends_in_stop(text: &str) -> bool {
    text.trim_end_matches('}').ends_with(['?', '!', '.', ':'])
}

/// [`chunks_span`], widened over any closing braces it left outside, so the
/// text it covers can be moved elsewhere without unbalancing the file. The
/// biblatex crate's span for a final braced chunk stops before its `}`.
fn balanced_span(content: &str, chunks: &Chunks) -> Option<std::ops::Range<usize>> {
    let span = chunks_span(chunks)?;
    let mut depth = 0i32;
    let mut escaped = false;
    for ch in content[span.clone()].chars() {
        match ch {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
    }
    let mut end = span.end;
    let bytes = content.as_bytes();
    while depth > 0 && end < bytes.len() && bytes[end] == b'}' {
        end += 1;
        depth -= 1;
    }
    (depth == 0).then_some(span.start..end)
}

fn apply(content: &str, mut fixes: Vec<(std::ops::Range<usize>, String)>) -> Option<String> {
    if fixes.is_empty() {
        return None;
    }
    fixes.sort_by_key(|(span, _)| span.start);
    let mut out = String::with_capacity(content.len() + 64);
    let mut pos = 0;
    for (span, replacement) in fixes {
        if span.start < pos {
            continue;
        }
        out.push_str(&content[pos..span.start]);
        out.push_str(&replacement);
        pos = span.end;
    }
    out.push_str(&content[pos..]);
    Some(out)
}

/// The union byte span, in the original source, covered by a field's chunks —
/// where to cut the replacement text in.
fn chunks_span(chunks: &Chunks) -> Option<std::ops::Range<usize>> {
    let start = chunks.iter().map(|c| c.span.start).min()?;
    let end = chunks.iter().map(|c| c.span.end).max()?;
    Some(start..end)
}

/// The first run of 4 digits that reads as a plausible publication year
/// (1000-2999, a generous bound rather than hard-coding "this century") found
/// anywhere in `raw` — picks up "2001" out of "Winter/Spring 2001", the first
/// year out of a "2019-2020" range, and so on.
fn extract_year(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    for i in 0..bytes.len() {
        if i + 4 <= bytes.len() && bytes[i..i + 4].iter().all(u8::is_ascii_digit) {
            let candidate = &raw[i..i + 4];
            if let Ok(n) = candidate.parse::<u32>() {
                if (1000..=2999).contains(&n) {
                    return Some(candidate.to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_season_style_date_is_reduced_to_a_plain_year() {
        let content =
            "@article{key,\n  title = {T},\n  author = {A},\n  year = {Winter/Spring 2001},\n}\n";
        let fixed = sanitize_bib(content).expect("should have fixed something");
        assert!(fixed.contains("year = {2001}"), "got: {fixed}");
        assert!(
            fixed.contains("title = {T}"),
            "unrelated fields must survive: {fixed}"
        );
        // Re-parsing the fixed output must produce a clean, typed date now.
        let bib = Bibliography::parse(&fixed).unwrap();
        let entry = bib.get("key").unwrap();
        assert!(
            matches!(entry.date(), Ok(PermissiveType::Typed(_))),
            "should now parse as a real date"
        );
    }

    #[test]
    fn a_clean_entry_is_reported_as_needing_no_fix() {
        let content = "@article{key,\n  title = {T},\n  author = {A},\n  year = {2020},\n}\n";
        assert!(sanitize_bib(content).is_none());
    }

    #[test]
    fn only_the_broken_entry_is_touched_others_are_byte_identical() {
        let content = "@article{good,\n  title = {Fine},\n  year = {2019},\n}\n\n\
                        @article{bad,\n  title = {Broken},\n  year = {Autumn 2020},\n}\n";
        let fixed = sanitize_bib(content).unwrap();
        assert!(fixed.contains("@article{good,\n  title = {Fine},\n  year = {2019},\n}"));
        assert!(fixed.contains("year = {2020}"));
        assert!(!fixed.contains("Autumn"));
    }

    #[test]
    fn a_date_with_no_extractable_year_is_emptied_rather_than_left_broken() {
        let content = "@article{key,\n  title = {T},\n  author = {A},\n  year = {n.d.},\n}\n";
        let fixed = sanitize_bib(content).unwrap();
        assert!(fixed.contains("year = {}"), "got: {fixed}");
    }

    #[test]
    fn genuinely_broken_bibtex_syntax_is_left_for_the_caller_to_report() {
        // An unbraced value containing a comma desyncs field parsing at the
        // syntax level — not something a date-field fix can repair.
        let content = "@article{key,\n  title = Some Title, With Commas,\n  year = {2020},\n}\n";
        assert!(sanitize_bib(content).is_none());
    }

    #[test]
    fn a_plain_year_range_is_already_valid_biblatex_and_needs_no_fix() {
        // "2019-2020" is documented BibLaTeX date-range syntax and parses as
        // a proper typed date on its own — nothing for this to do.
        let content = "@article{key,\n  title = {T},\n  year = {2019-2020},\n}\n";
        assert!(sanitize_bib(content).is_none());
    }

    #[test]
    fn a_season_prefixed_range_keeps_the_first_year() {
        let content = "@article{key,\n  title = {T},\n  year = {Winter 2019-Spring 2020},\n}\n";
        let fixed = sanitize_bib(content).unwrap();
        assert!(fixed.contains("year = {2019}"), "got: {fixed}");
    }

    #[test]
    fn a_subtitle_and_addendum_join_the_title_as_biblatex_prints_them() {
        let content = "@book{barth,\n  title = {Church Dogmatics},\n  subtitle = {The Doctrine of the Word of God},\n  titleaddon = {Volume I.1},\n}\n";
        let out = fold_subtitles(content).expect("folded");
        assert!(
            out.contains("title = {Church Dogmatics: The Doctrine of the Word of God. Volume I.1}"),
            "{out}"
        );
        assert!(out.contains("subtitle = {The Doctrine of the Word of God}"));
        let typst = hayagriva::io::from_biblatex_str(&out).unwrap();
        let title = typst
            .get("barth")
            .unwrap()
            .title()
            .unwrap()
            .value
            .to_string();
        assert_eq!(
            title,
            "Church Dogmatics: The Doctrine of the Word of God. Volume I.1"
        );
    }

    #[test]
    fn a_title_ending_in_a_question_takes_no_colon() {
        let content = "@article{q,\n  title = {Who Is Jesus?},\n  subtitle = {A Reply},\n}\n";
        assert!(fold_subtitles(content)
            .unwrap()
            .contains("{Who Is Jesus? A Reply}"));
    }

    #[test]
    fn a_braced_title_stays_balanced_when_its_subtitle_joins_it() {
        let content = "@book{m,\n  title = {The {Matrix}},\n  subtitle = {A Study},\n  booktitle = {{Proceedings}},\n  booksubtitle = {Part Two},\n}\n";
        let out = fold_subtitles(content).unwrap();
        assert!(out.contains("title = {The {Matrix}: A Study}"), "{out}");
        assert!(
            out.contains("booktitle = {{Proceedings}: Part Two}"),
            "{out}"
        );
        assert!(Bibliography::parse(&out).is_ok(), "still parses: {out}");
    }

    #[test]
    fn an_entry_with_no_subtitle_is_left_alone() {
        let content = "@book{a,\n  title = {Plain},\n  year = {2020},\n}\n";
        assert!(fold_subtitles(content).is_none());
        assert!(prepare_for_typst(content).is_none());
    }

    #[test]
    fn a_bad_date_and_a_subtitle_are_both_mended() {
        let content = "@book{a,\n  title = {T},\n  subtitle = {S},\n  year = {Spring 2001},\n}\n";
        let out = prepare_for_typst(content).unwrap();
        assert!(
            out.contains("title = {T: S}") && out.contains("year = {2001}"),
            "{out}"
        );
    }

    #[test]
    fn fields_citations_leave_out_are_named() {
        let content = "@book{calvin,\n  title = {Institutes},\n  origdate = {1559},\n  origpublisher = {Robert Estienne},\n  editortype = {reviser},\n}\n\n@article{plain,\n  title = {T},\n  editortype = {editor},\n}\n";
        let bib = Bibliography::parse(content).unwrap();
        assert_eq!(
            ignored_fields(bib.get("calvin").unwrap()),
            vec!["original date", "original publisher", "editor's role"]
        );
        assert!(ignored_fields(bib.get("plain").unwrap()).is_empty());
    }
}
