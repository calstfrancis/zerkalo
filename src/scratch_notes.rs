//! Hiding `#scratch` notes and `#rubric` instructions from the preview without
//! touching the document, and showing notes and `#rem` markers that older
//! versions wrote in the current colours.

/// The `sys.inputs` key that asks a compile to leave scratch notes out.
pub const HIDE_INPUT: &str = "zerkalo-hide-scratch";

/// The `sys.inputs` key that asks a compile to leave rubrics out.
pub const HIDE_RUBRICS_INPUT: &str = "zerkalo-hide-rubrics";

/// Like [`hide`], for the `#rubric` definition.
pub fn hide_rubrics(text: &str) -> Option<String> {
    hide_definition(text, "rubric")
}

/// `text` with its `#scratch` definition made to print nothing, or `None` if
/// it has no definition in the shape Zerkalo writes (`#let scratch(..) = {`).
///
/// Every line keeps its length, so positions the compiler reports still match
/// the editor's text: the preview's click-to-source and error locations stay
/// right while notes are hidden.
pub fn hide(text: &str) -> Option<String> {
    hide_definition(text, "scratch")
}

fn hide_definition(text: &str, name: &str) -> Option<String> {
    let hidden = format!("#let {name}(..n)=if 0>1{{");
    let head = format!("#let {name}(");
    let mut changed = false;
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            let body = line.trim_end_matches('\r');
            let indent = body.len() - body.trim_start().len();
            let t = body.trim();
            let shape = t.starts_with(&head) && t.ends_with('{') && t.contains('=');
            if !shape || !body.is_ascii() || body.len() - indent < hidden.len() {
                return line.to_string();
            }
            changed = true;
            let pad = body.len() - indent - hidden.len();
            format!(
                "{}{hidden}{}{}",
                &body[..indent],
                " ".repeat(pad),
                &line[body.len()..]
            )
        })
        .collect();
    changed.then(|| lines.join("\n"))
}

/// The scratch-note and citation-needed definitions earlier versions wrote
/// into a document's setup. A document keeps its own copy, so without this an
/// older one would go on showing grey notes and the bright yellow marker.
const SUPERSEDED_SCRATCH: &str = include_str!("../templates/superseded/scratch-0.68.0.typ");
const SUPERSEDED_REM: [&str; 3] = [
    include_str!("../templates/superseded/rem-0.71.0.typ"),
    include_str!("../templates/superseded/rem-0.71.1.typ"),
    include_str!("../templates/superseded/rem-0.72.0.typ"),
];
const SCRATCH_HELPER: &str = include_str!("../templates/scratch-helper.typ");
const REM_HELPER: &str = include_str!("../templates/rem-helper.typ");
/// The `#rubric` definition 0.73.0 to 0.78.0 wrote, which gives a list or
/// paragraphs inside one rubric a single mark.
const SUPERSEDED_RUBRIC: &str = include_str!("../templates/superseded/rubric-0.73.0.typ");
/// The current `#rubric` code without its comments or indents, small enough to
/// take an older copy's place without moving anything after it.
const RUBRIC_COMPACT: &str = include_str!("../templates/rubric-helper-compact.typ");

/// `text` with every untouched copy of an older `#scratch` or `#rem`
/// definition given the current colours, or `None` when it holds none.
///
/// Only Zerkalo's own text, word for word, is changed: a definition someone
/// has edited is theirs and keeps its look. The file isn't touched, so the
/// preview, export and print all show the new colours while the document stays
/// as it was. Each copy keeps its length and its line count (the shortened
/// first comment line is padded with spaces), so positions the compiler
/// reports still match the editor's text.
pub fn refresh_helpers(text: &str) -> Option<String> {
    if !text.contains("#let scratch(")
        && !text.contains("#let rem(")
        && !text.contains("#let rubric(")
    {
        return None;
    }
    let mut out = None::<String>;
    for (old, new) in superseded_helpers() {
        let current = out.as_deref().unwrap_or(text);
        if current.contains(old.as_str()) {
            out = Some(current.replace(old.as_str(), new));
        }
    }
    let (old, new) = refreshed_rubric();
    let current = out.as_deref().unwrap_or(text);
    if current.contains(old.as_str()) {
        out = Some(current.replace(old.as_str(), new));
    }
    out
}

/// The older `#rubric` definition, with the current code padded to its length
/// and line count: empty lines after it, then spaces on the last one.
fn refreshed_rubric() -> &'static (String, String) {
    static PAIR: std::sync::OnceLock<(String, String)> = std::sync::OnceLock::new();
    PAIR.get_or_init(|| {
        let old = SUPERSEDED_RUBRIC.trim_end();
        let new = RUBRIC_COMPACT.trim_end();
        let extra_lines = old.lines().count() - new.lines().count();
        let mut fitted = format!("{new}{}", "\n".repeat(extra_lines));
        assert!(
            fitted.len() <= old.len(),
            "refreshed rubric outgrew the old one"
        );
        fitted.push_str(&" ".repeat(old.len() - fitted.len()));
        (old.to_string(), fitted)
    })
}

/// Each older definition as a document holds it, with what replaces it there.
fn superseded_helpers() -> &'static [(String, String)] {
    static PAIRS: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    PAIRS.get_or_init(|| {
        let mut pairs = Vec::new();
        let old = SUPERSEDED_SCRATCH.trim_end();
        let new = SCRATCH_HELPER.trim_end();
        let swaps = line_swaps(old, new);
        pairs.push((old.to_string(), refit(old, &swaps, first_line(new))));
        // The current #rem differs from each older one in its first comment
        // line and its highlight call; everything in between stays.
        let rem_swaps = line_swaps(SUPERSEDED_REM[2].trim_end(), REM_HELPER.trim_end());
        let call_swaps: Vec<(String, String)> = rem_swaps
            .iter()
            .skip(1)
            .map(|(o, n)| (call_of(o), call_of(n)))
            .collect();
        for version in SUPERSEDED_REM {
            let version = version.trim_end();
            // 0.72.0 can say `true` there, to hide every marker.
            let shown = version.to_string();
            let hidden = version.replacen("#let rem-hidden = false", "#let rem-hidden = true", 1);
            for old in [shown, hidden] {
                if pairs.iter().any(|(o, _)| *o == old) {
                    continue;
                }
                let new = refit(&old, &call_swaps, first_line(REM_HELPER));
                pairs.push((old, new));
            }
        }
        pairs
    })
}

/// The lines that differ between two versions with the same line count, as
/// (old, new) pairs, the first line included.
fn line_swaps(old: &str, new: &str) -> Vec<(String, String)> {
    assert_eq!(old.lines().count(), new.lines().count());
    old.lines()
        .zip(new.lines())
        .filter(|(o, n)| o != n)
        .map(|(o, n)| (o.to_string(), n.to_string()))
        .collect()
}

/// A changed `#rem` line without its indent and the content after the call,
/// so the swap also finds the call where an older version put it.
fn call_of(line: &str) -> String {
    let t = line.trim_start();
    t[..t.find("[CITATION NEEDED").unwrap_or(t.len())].to_string()
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("")
}

/// `old` with each swap made (the first line, a comment, is replaced by
/// `first`), and the first line padded with spaces to keep the length.
fn refit(old: &str, swaps: &[(String, String)], first: &str) -> String {
    let (head, rest) = old.split_once('\n').unwrap_or((old, ""));
    let mut rest = rest.to_string();
    for (o, n) in swaps {
        if o.as_str() != head {
            assert!(rest.contains(o.as_str()), "superseded helper lacks {o:?}");
            rest = rest.replacen(o.as_str(), n, 1);
        }
    }
    let body = format!("{first}\n{rest}");
    assert!(
        body.len() <= old.len(),
        "refreshed helper outgrew the old one"
    );
    let pad = " ".repeat(old.len() - body.len());
    format!("{first}{pad}\n{rest}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELPER: &str = include_str!("../templates/scratch-helper.typ");

    #[test]
    fn the_definition_line_changes_and_nothing_moves() {
        let doc = format!("{HELPER}\nBody #scratch[note] text.\n");
        let hidden = hide(&doc).expect("definition not found");
        assert_ne!(hidden, doc);
        assert_eq!(hidden.len(), doc.len());
        for (a, b) in doc.lines().zip(hidden.lines()) {
            assert_eq!(a.len(), b.len(), "{a:?} -> {b:?}");
        }
        assert!(hidden.contains("#let scratch(..n)=if 0>1{"));
        assert!(hidden.ends_with("Body #scratch[note] text.\n"));
    }

    #[test]
    fn documents_without_the_definition_are_left_alone() {
        assert_eq!(hide("Just prose.\n"), None);
        assert_eq!(hide("#let scratch(..notes) = none\n"), None);
        assert_eq!(
            hide("#let scratch(..n)={\n}\n"),
            None,
            "too short to rewrite in place"
        );
    }

    #[test]
    fn hidden_notes_leave_the_page_as_if_they_were_not_there() {
        let render = |doc: &str, hidden: bool| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("main.typ");
            std::fs::write(&path, doc).unwrap();
            let mut inputs = std::collections::HashMap::new();
            if hidden {
                inputs.insert(HIDE_INPUT.to_string(), "true".to_string());
            }
            let (pages, _, _) = crate::compiler::compile_to_rgba_pages(
                &path,
                1.0,
                &std::collections::HashMap::new(),
                &inputs,
                None,
            )
            .unwrap();
            pages
                .into_iter()
                .map(|p| p.rgba.to_vec())
                .collect::<Vec<_>>()
        };
        let with_notes = format!(
            "{HELPER}\nFirst paragraph.\n\n#scratch[A note][Another]\n\nSecond.\n\n#scratch[\n  - listed\n]\n"
        );
        let without_notes = format!("{HELPER}\nFirst paragraph.\n\nSecond.\n");
        assert_ne!(render(&with_notes, false), render(&without_notes, false));
        assert_eq!(render(&with_notes, true), render(&without_notes, false));
    }

    /// `text` with trailing spaces taken off its first line.
    fn unpadded(text: &str) -> String {
        let (head, rest) = text.split_once('\n').unwrap();
        format!("{}\n{rest}", head.trim_end())
    }

    #[test]
    fn older_definitions_take_the_current_colours_in_place() {
        for (old, new) in superseded_helpers() {
            let doc = format!("#set page(width: 10cm)\n{old}\n// ZERKALO-TEMPLATE-END\nText.\n");
            let fresh = refresh_helpers(&doc).expect("older definition not found");
            assert_eq!(fresh.len(), doc.len(), "length kept");
            assert_eq!(fresh.lines().count(), doc.lines().count(), "lines kept");
            assert!(fresh.contains(new.as_str()));
            assert!(!fresh.contains("#ffe14d") && !fresh.contains("luma(120)"));
            assert!(fresh.ends_with("// ZERKALO-TEMPLATE-END\nText.\n"));
        }
    }

    #[test]
    fn a_refreshed_definition_is_the_current_one() {
        let scratch = SUPERSEDED_SCRATCH.trim_end();
        assert_eq!(
            unpadded(&refresh_helpers(scratch).unwrap()),
            SCRATCH_HELPER.trim_end()
        );
        let rem = SUPERSEDED_REM[2].trim_end();
        assert_eq!(
            unpadded(&refresh_helpers(rem).unwrap()),
            REM_HELPER.trim_end()
        );
        let hidden = rem.replacen("rem-hidden = false", "rem-hidden = true", 1);
        assert_eq!(
            unpadded(&refresh_helpers(&hidden).unwrap()),
            REM_HELPER
                .replacen("rem-hidden = false", "rem-hidden = true", 1)
                .trim_end()
        );
    }

    #[test]
    fn current_and_edited_definitions_are_left_alone() {
        assert_eq!(refresh_helpers("Just prose.\n"), None);
        assert_eq!(refresh_helpers(SCRATCH_HELPER), None);
        assert_eq!(refresh_helpers(REM_HELPER), None);
        let edited = SUPERSEDED_SCRATCH.replace("luma(120)", "luma(90)");
        assert_eq!(refresh_helpers(&edited), None);
    }

    #[test]
    fn refreshed_notes_can_still_be_hidden() {
        let doc = format!("{SUPERSEDED_SCRATCH}\nBody #scratch[note] text.\n");
        let hidden = hide(&refresh_helpers(&doc).unwrap()).expect("definition not found");
        assert_eq!(hidden.len(), doc.len());
        assert!(hidden.contains("#let scratch(..n)=if 0>1{"));
    }

    /// The pages `doc` renders to, as pixels.
    fn render_pages(doc: &str, inputs: &[(&str, &str)]) -> Vec<Vec<u8>> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.typ");
        std::fs::write(&path, doc).unwrap();
        let inputs = inputs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let (pages, _, _) = crate::compiler::compile_to_rgba_pages(
            &path,
            1.0,
            &std::collections::HashMap::new(),
            &inputs,
            None,
        )
        .unwrap();
        pages.into_iter().map(|p| p.rgba.to_vec()).collect()
    }

    const RUBRIC_HELPER: &str = include_str!("../templates/rubric-helper.typ");

    #[test]
    fn a_rubric_of_several_lines_marks_each_point_and_paragraph() {
        let page = |body: &str| {
            render_pages(
                &format!("{RUBRIC_HELPER}\nBefore.\n\n{body}\n\nAfter.\n"),
                &[],
            )
        };
        let separate = page("#rubric[The people stand.][The leader says]");
        let points = page("#rubric[\n  - The people stand.\n  - The leader says\n]");
        let numbered = page("#rubric[\n  + The people stand.\n  + The leader says\n]");
        let paragraphs = page("#rubric[\n  The people stand.\n\n  The leader says\n]");
        let one = page("#rubric[The people stand. The leader says]");
        assert_eq!(points, separate);
        assert_eq!(numbered, separate);
        assert_eq!(paragraphs, separate);
        assert_ne!(one, separate);
        // Points mixed with plain text, and several brackets each with points.
        assert_eq!(
            page("#rubric[The people stand.\n- The leader says]"),
            separate
        );
        assert_eq!(
            page("#rubric[- The people stand.][- The leader says]"),
            separate
        );
    }

    #[test]
    fn single_line_rubrics_look_as_they_did() {
        let body = "Before.\n\n#rubric[The people stand. The leader says]\n\n#rubric[Stand][*Sit*]\n\nAfter.\n";
        assert_eq!(
            render_pages(&format!("{SUPERSEDED_RUBRIC}\n{body}"), &[]),
            render_pages(&format!("{RUBRIC_HELPER}\n{body}"), &[])
        );
        // Word and web export, which give each part its own ¶ in the line.
        let html = [("zerkalo-html", "true")];
        assert_eq!(
            render_pages(&format!("{SUPERSEDED_RUBRIC}\n{body}"), &html),
            render_pages(&format!("{RUBRIC_HELPER}\n{body}"), &html)
        );
        assert_eq!(
            render_pages(
                &format!("{RUBRIC_HELPER}\n#rubric[\n  - Stand\n  - Sit\n]\n"),
                &html
            ),
            render_pages(&format!("{RUBRIC_HELPER}\n#rubric[Stand][Sit]\n"), &html)
        );
    }

    #[test]
    fn an_older_rubric_definition_takes_the_new_one_in_place() {
        let body =
            "Before.\n\n#rubric[\n  - The people stand.\n  - The leader says\n]\n\n#rubric[Sit]\n";
        let older =
            format!("#set page(width: 10cm)\n{SUPERSEDED_RUBRIC}\n// ZERKALO-TEMPLATE-END\n{body}");
        let fresh = refresh_helpers(&older).expect("older rubric not found");
        assert_eq!(fresh.len(), older.len(), "length kept");
        assert_eq!(fresh.lines().count(), older.lines().count(), "lines kept");
        assert!(fresh.ends_with(&format!("// ZERKALO-TEMPLATE-END\n{body}")));
        let newer =
            format!("#set page(width: 10cm)\n{RUBRIC_HELPER}\n// ZERKALO-TEMPLATE-END\n{body}");
        assert_eq!(render_pages(&fresh, &[]), render_pages(&newer, &[]));
        // Still hidden by the status bar's "rubrics".
        let hidden = hide_rubrics(&fresh).expect("definition not found");
        assert_eq!(hidden.len(), older.len());
        assert!(hidden.contains("#let rubric(..n)=if 0>1{"));
        // The current definition and an edited old one are left alone.
        assert_eq!(refresh_helpers(RUBRIC_HELPER), None);
        assert_eq!(
            refresh_helpers(&SUPERSEDED_RUBRIC.replace("a51c30", "8b0000")),
            None
        );
    }

    #[test]
    fn an_older_document_looks_like_a_new_one() {
        let render = |doc: &str| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("main.typ");
            std::fs::write(&path, doc).unwrap();
            let (pages, _, _) = crate::compiler::compile_to_rgba_pages(
                &path,
                1.0,
                &std::collections::HashMap::new(),
                &std::collections::HashMap::new(),
                None,
            )
            .unwrap();
            pages
                .into_iter()
                .map(|p| p.rgba.to_vec())
                .collect::<Vec<_>>()
        };
        let body = "Text that needs a source #rem[Livy?] here.\n\n#scratch[A note][Another]\n";
        let older = format!("{SUPERSEDED_SCRATCH}\n{}\n{body}", SUPERSEDED_REM[2]);
        let newer = format!("{SCRATCH_HELPER}\n{REM_HELPER}\n{body}");
        assert_eq!(render(&older), render(&newer));
    }
}
