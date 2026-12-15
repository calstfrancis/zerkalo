//! Hiding `#scratch` notes and `#rubric` instructions from the preview without
//! touching the document.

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
}
