//! Pure text rules behind the editor's writing helpers (list continuation,
//! expand-selection, delimiter matching). Offsets are in characters, not bytes,
//! to match GtkTextBuffer.

#[derive(Debug, PartialEq, Eq)]
pub enum Continuation {
    /// Not a list line.
    None,
    /// The item is empty: Enter should end the list instead of adding a marker.
    EndList,
    /// The prefix (indent + marker + space) the next line should start with.
    Next(String),
}

struct ListLine<'a> {
    indent: &'a str,
    marker: String,
    next_marker: String,
    content: &'a str,
}

fn parse_list_line(line: &str) -> Option<ListLine<'_>> {
    let body = line.trim_start_matches([' ', '\t']);
    let indent = &line[..line.len() - body.len()];
    let (marker, next_marker, rest) = if let Some(rest) = body.strip_prefix("- ") {
        ("-".to_string(), "-".to_string(), rest)
    } else if let Some(rest) = body.strip_prefix("+ ") {
        ("+".to_string(), "+".to_string(), rest)
    } else if let Some(rest) = body.strip_prefix("/ ") {
        ("/".to_string(), "/".to_string(), rest)
    } else {
        let digits: String = body.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() || digits.len() > 6 {
            return None;
        }
        let after = &body[digits.len()..];
        let rest = after.strip_prefix(". ")?;
        let n: u64 = digits.parse().ok()?;
        (format!("{digits}."), format!("{}.", n + 1), rest)
    };
    Some(ListLine {
        indent,
        marker,
        next_marker,
        content: rest.trim(),
    })
}

/// What pressing Enter at the end of `line` should do about a list.
pub fn continuation(line: &str) -> Continuation {
    match parse_list_line(line) {
        None => Continuation::None,
        Some(l) if l.content.is_empty() => Continuation::EndList,
        Some(l) => Continuation::Next(format!("{}{} ", l.indent, l.next_marker)),
    }
}

/// Characters of indent + marker + space at the start of a list line.
pub fn list_prefix_chars(line: &str) -> Option<usize> {
    let l = parse_list_line(line)?;
    Some(l.indent.chars().count() + l.marker.chars().count() + 1)
}

/// The prefix itself, for measuring how wide a wrapped line's hanging indent is.
pub fn list_prefix(line: &str) -> Option<String> {
    let n = list_prefix_chars(line)?;
    Some(line.chars().take(n).collect())
}

/// A pasted address that should become a link when it lands on selected text.
pub fn is_bare_url(s: &str) -> bool {
    let s = s.trim();
    (s.starts_with("https://") || s.starts_with("http://"))
        && s.len() > 8
        && !s.chars().any(|c| c.is_whitespace() || c == '"')
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '\''
}

/// Bracket pairs and Typst markup delimiters (`$`, `"`, `*`, `_`) within one
/// paragraph, as `(open, close)` indices into `chars`.
pub fn delimiter_pairs(chars: &[char]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    let mut stack: Vec<(char, usize)> = Vec::new();
    let mut open_markup: [Option<usize>; 4] = [None; 4];
    let markup = ['$', '"', '*', '_'];
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 && chars[i - 1] == '\\' {
            continue;
        }
        match c {
            '(' | '[' | '{' => stack.push((c, i)),
            ')' | ']' | '}' => {
                let want = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if let Some(pos) = stack.iter().rposition(|(o, _)| *o == want) {
                    pairs.push((stack[pos].1, i));
                    stack.truncate(pos);
                }
            }
            _ => {
                if let Some(k) = markup.iter().position(|m| *m == c) {
                    if c == '_' {
                        let prev = i > 0 && is_word(chars[i - 1]);
                        let next = chars.get(i + 1).is_some_and(|n| is_word(*n));
                        if prev && next {
                            continue;
                        }
                    }
                    match open_markup[k].take() {
                        Some(o) => pairs.push((o, i)),
                        None => open_markup[k] = Some(i),
                    }
                }
            }
        }
    }
    pairs
}

/// The partner of the delimiter at `idx` within its paragraph, if it has one.
pub fn matching_delimiter(text: &str, idx: usize) -> Option<usize> {
    let chars: Vec<char> = text.chars().collect();
    let (ps, pe) = paragraph_bounds(&chars, idx.min(chars.len()));
    let slice = &chars[ps..pe];
    let local = idx.checked_sub(ps)?;
    if !matches!(slice.get(local), Some('$' | '"' | '*' | '_')) {
        return None;
    }
    delimiter_pairs(slice).into_iter().find_map(|(a, b)| {
        if a == local {
            Some(b + ps)
        } else if b == local {
            Some(a + ps)
        } else {
            None
        }
    })
}

fn paragraph_bounds(chars: &[char], at: usize) -> (usize, usize) {
    let at = at.min(chars.len());
    let mut s = at;
    while s > 0 {
        if chars[s - 1] == '\n' && (s < 2 || chars[s - 2] == '\n') && s != at {
            break;
        }
        if s >= 2 && chars[s - 1] == '\n' && chars[s - 2] == '\n' {
            break;
        }
        s -= 1;
    }
    let mut e = at;
    while e < chars.len() {
        if chars[e] == '\n' && chars.get(e + 1) == Some(&'\n') {
            break;
        }
        e += 1;
    }
    (s, e)
}

fn heading_level(line: &[char]) -> Option<usize> {
    let n = line.iter().take_while(|c| **c == '=').count();
    (n > 0 && line.get(n) == Some(&' ')).then_some(n)
}

/// The next larger sensible selection around `start..end`: word, the contents
/// of the enclosing delimiters, the delimiters too, the line, the paragraph,
/// the section, the document.
pub fn expand_selection(text: &str, start: usize, end: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let (start, end) = (start.min(len), end.min(len));
    let mut cands: Vec<(usize, usize)> = Vec::new();

    let mut ws = start;
    while ws > 0 && is_word(chars[ws - 1]) {
        ws -= 1;
    }
    let mut we = end;
    while we < len && is_word(chars[we]) {
        we += 1;
    }
    if we > ws {
        cands.push((ws, we));
    }

    let (ps, pe) = paragraph_bounds(&chars, start);
    for (a, b) in delimiter_pairs(&chars[ps..pe]) {
        cands.push((ps + a + 1, ps + b));
        cands.push((ps + a, ps + b + 1));
    }

    let mut ls = start;
    while ls > 0 && chars[ls - 1] != '\n' {
        ls -= 1;
    }
    let mut le = end;
    while le < len && chars[le] != '\n' {
        le += 1;
    }
    cands.push((ls, le));
    if pe > ps {
        cands.push((ps, pe));
    }

    // Section: from the heading at or above to the next heading of the same or
    // higher rank.
    let mut line_starts = vec![0usize];
    for (i, c) in chars.iter().enumerate() {
        if *c == '\n' {
            line_starts.push(i + 1);
        }
    }
    let line_end = |ls: usize| {
        let mut e = ls;
        while e < len && chars[e] != '\n' {
            e += 1;
        }
        e
    };
    let at_line = line_starts
        .partition_point(|&s| s <= start)
        .saturating_sub(1);
    if let Some((hi, level)) = (0..=at_line).rev().find_map(|i| {
        let ls = line_starts[i];
        heading_level(&chars[ls..line_end(ls)]).map(|l| (i, l))
    }) {
        let sec_end = line_starts[hi + 1..]
            .iter()
            .find(|&&ls| heading_level(&chars[ls..line_end(ls)]).is_some_and(|l| l <= level))
            .map(|&ls| ls.saturating_sub(1))
            .unwrap_or(len);
        let mut sec_end = sec_end;
        while sec_end > line_starts[hi] && chars[sec_end - 1] == '\n' {
            sec_end -= 1;
        }
        cands.push((line_starts[hi], sec_end));
    }
    cands.push((0, len));

    cands
        .into_iter()
        .filter(|&(a, b)| a <= start && b >= end && (a, b) != (start, end) && b > a)
        .min_by_key(|&(a, b)| b - a)
}

#[derive(Debug, PartialEq, Eq)]
pub enum VerseEnter {
    None,
    /// Enter at the end of a verse line: the line needs a trailing `\\` first.
    AppendBreak,
    /// Enter on the empty line after a `\\` line: that `\\` would double up
    /// with the stanza break, so it comes off.
    DropBreakAbove,
}

/// What Enter should do to the line break at the cursor, given the document
/// text up to the cursor, which must sit at the end of its line.
pub fn verse_enter(before: &str) -> VerseEnter {
    let mut lines = before.rsplit('\n');
    let current = lines.next().unwrap_or("").trim();
    if current.is_empty() {
        let above_breaks = lines.next().is_some_and(|l| l.trim_end().ends_with('\\'));
        return if above_breaks && in_poem_body(before) {
            VerseEnter::DropBreakAbove
        } else {
            VerseEnter::None
        };
    }
    let skips = current.ends_with('\\')
        || current.ends_with('[')
        || current.starts_with("//")
        || current.starts_with(']');
    if !skips && in_poem_body(before) {
        VerseEnter::AppendBreak
    } else {
        VerseEnter::None
    }
}

/// True when the end of `before` falls inside the second bracket group of the
/// last `#poem[title][body]` (or `#poem-incycle`) — the body verseatile reads
/// line by line.
fn in_poem_body(before: &str) -> bool {
    let open = ["#poem[", "#poem-incycle["]
        .iter()
        .filter_map(|p| before.rfind(p).map(|i| i + p.len() - 1))
        .max();
    let Some(open) = open else {
        return false;
    };
    let mut groups = 0;
    let mut depth = 0;
    let mut chars = before[open..].chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '[' => {
                depth += 1;
                if depth == 1 {
                    groups += 1;
                }
            }
            ']' => {
                depth -= 1;
                if depth == 0 && (groups == 2 || chars.peek() != Some(&'[')) {
                    return false;
                }
            }
            _ => {}
        }
    }
    groups == 2 && depth >= 1
}

/// Wraps `text` in `#scratch[…]`, or unwraps it when it already is one. Returns the
/// replacement and the char range, within it, of the note text to leave selected.
/// A note of several lines goes on lines of its own so a `- ` list inside it parses.
pub fn toggle_scratch(text: &str) -> (String, usize, usize) {
    let trimmed = text.trim();
    if let Some(inner) = trimmed
        .strip_prefix("#scratch[")
        .and_then(|r| r.strip_suffix(']'))
    {
        let inner = inner.strip_prefix('\n').unwrap_or(inner);
        let inner = inner.strip_suffix('\n').unwrap_or(inner);
        return (inner.to_string(), 0, inner.chars().count());
    }
    let open = if text.contains('\n') {
        "#scratch[\n"
    } else {
        "#scratch["
    };
    let close = if text.contains('\n') { "\n]" } else { "]" };
    let start = open.chars().count();
    (
        format!("{open}{text}{close}"),
        start,
        start + text.chars().count(),
    )
}

/// Where a document that has no `#scratch` definition yet should get one, as a char
/// offset: the start of its `// ZERKALO-TEMPLATE-END` line, or the top of the file.
/// `None` when it already defines it. Included files need their own copy, since a
/// `#let` in the main file is not visible inside `#include`.
pub fn scratch_definition_at(text: &str) -> Option<usize> {
    definition_at(text, "scratch")
}

/// Like [`scratch_definition_at`], for the `#rem` citation-needed marker.
pub fn rem_definition_at(text: &str) -> Option<usize> {
    definition_at(text, "rem")
}

/// The `#rem` definition 0.71.0 wrote into documents, which printed only
/// CITATION NEEDED and dropped the note inside the brackets.
const REM_HELPER_0_71_0: &str = "\
// #rem: marks a claim that still needs a source with CITATION NEEDED, bold on yellow.
//   Rome was founded in 753 BC #rem[]
//   #rem[Livy, book 1?]   (what you put inside is a note to yourself; it never prints)
#let rem(..note) = highlight(fill: rgb(\"#ffe14d\"), text(weight: \"bold\", fill: black)[CITATION NEEDED])";

/// Where a document holds the 0.71.0 `#rem` definition, as a char range to
/// replace with the current one: the whole block with its comment when that is
/// untouched, else the `#let` line alone. `None` when it isn't there.
pub fn outdated_rem_definition(text: &str) -> Option<(usize, usize)> {
    let old_let = REM_HELPER_0_71_0.lines().last()?;
    let (start, len) = match text.find(REM_HELPER_0_71_0) {
        Some(p) => (p, REM_HELPER_0_71_0.len()),
        None => (text.find(old_let)?, old_let.len()),
    };
    let s = text[..start].chars().count();
    Some((s, s + text[start..start + len].chars().count()))
}

/// What the citation-needed button types: `#rem[]`, with a space first when it
/// would otherwise run straight on from the word before it.
pub fn rem_marker(before: Option<char>) -> &'static str {
    match before {
        Some(c) if !c.is_whitespace() && !matches!(c, '[' | '(') => " #rem[]",
        _ => "#rem[]",
    }
}

fn definition_at(text: &str, name: &str) -> Option<usize> {
    if text.contains(&format!("#let {name}(")) || text.contains(&format!("#let {name} =")) {
        return None;
    }
    let byte = text
        .find("// ZERKALO-TEMPLATE-END")
        .map(|p| text[..p].rfind('\n').map_or(0, |nl| nl + 1))
        .unwrap_or(0);
    Some(text[..byte].chars().count())
}

/// Line spacing for a passage of whole lines: wrapped in
/// `#[#set par(leading: X, spacing: X)` … `]`, so it changes there and nowhere
/// else. A passage already wrapped this way gets the new value instead, and is
/// unwrapped when `leading` is the document's own spacing (`doc_leading`).
pub fn passage_spacing(text: &str, leading: &str, doc_leading: Option<&str>) -> String {
    const HEAD: &str = "#[#set par(leading: ";
    let back_to_document = doc_leading == Some(leading);
    let head = format!("{HEAD}{leading}, spacing: {leading})");
    let (body, newline) = match text.strip_suffix('\n') {
        Some(b) => (b, "\n"),
        None => (text, ""),
    };
    if let Some((first, rest)) = body.split_once('\n') {
        if first.starts_with(HEAD) {
            if let Some(inner) = rest
                .strip_suffix("\n]")
                .or_else(|| (rest == "]").then_some(""))
            {
                return if back_to_document {
                    format!("{inner}{newline}")
                } else {
                    format!("{head}\n{inner}\n]{newline}")
                };
            }
        }
    }
    if back_to_document {
        return text.to_string();
    }
    format!("{head}\n{body}\n]{newline}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bullets_and_plus_items_continue_with_the_same_marker() {
        assert_eq!(continuation("- apples"), Continuation::Next("- ".into()));
        assert_eq!(
            continuation("  + nested"),
            Continuation::Next("  + ".into())
        );
    }

    #[test]
    fn numbered_items_count_up() {
        assert_eq!(continuation("3. third"), Continuation::Next("4. ".into()));
    }

    #[test]
    fn term_items_continue_as_terms() {
        assert_eq!(
            continuation("/ Term: text"),
            Continuation::Next("/ ".into())
        );
    }

    #[test]
    fn an_empty_item_ends_the_list() {
        assert_eq!(continuation("- "), Continuation::EndList);
        assert_eq!(continuation("  2. "), Continuation::EndList);
    }

    #[test]
    fn ordinary_lines_are_not_lists() {
        assert_eq!(continuation("Just prose"), Continuation::None);
        assert_eq!(continuation("-no space"), Continuation::None);
        assert_eq!(
            continuation("2024. A year"),
            Continuation::Next("2025. ".into())
        );
        assert_eq!(continuation("1.5 metres"), Continuation::None);
    }

    #[test]
    fn the_hanging_prefix_covers_indent_marker_and_space() {
        assert_eq!(list_prefix("  - item").as_deref(), Some("  - "));
        assert_eq!(list_prefix("10. item").as_deref(), Some("10. "));
        assert_eq!(list_prefix("plain"), None);
    }

    #[test]
    fn urls_are_recognised_only_when_bare() {
        assert!(is_bare_url("https://example.org/a?b=1"));
        assert!(is_bare_url("  http://example.org \n"));
        assert!(!is_bare_url("see https://example.org"));
        assert!(!is_bare_url("example.org"));
        assert!(!is_bare_url("https://"));
    }

    #[test]
    fn markup_delimiters_match_within_a_paragraph() {
        let t = "some *bold* and $x$ here";
        assert_eq!(matching_delimiter(t, 5), Some(10));
        assert_eq!(matching_delimiter(t, 10), Some(5));
        assert_eq!(matching_delimiter(t, 16), Some(18));
        assert_eq!(matching_delimiter(t, 0), None);
    }

    #[test]
    fn an_underscore_inside_a_word_is_not_a_delimiter() {
        assert_eq!(matching_delimiter("snake_case_name", 5), None);
        assert_eq!(matching_delimiter("an _emphasised_ word", 3), Some(14));
    }

    #[test]
    fn delimiters_do_not_pair_across_paragraphs() {
        assert_eq!(matching_delimiter("a *b\n\nc* d", 2), None);
    }

    #[test]
    fn expansion_grows_word_then_contents_then_delimiters_then_line() {
        let t = "intro\n\nsay (hello *big* world) now\n\nend";
        let at = t.find("big").unwrap() + 1;
        let word = expand_selection(t, at, at).unwrap();
        assert_eq!(&t[word.0..word.1], "big");
        let step = expand_selection(t, word.0, word.1).unwrap();
        assert_eq!(&t[step.0..step.1], "*big*");
        let step = expand_selection(t, step.0, step.1).unwrap();
        assert_eq!(&t[step.0..step.1], "hello *big* world");
        let step = expand_selection(t, step.0, step.1).unwrap();
        assert_eq!(&t[step.0..step.1], "(hello *big* world)");
        let step = expand_selection(t, step.0, step.1).unwrap();
        assert_eq!(&t[step.0..step.1], "say (hello *big* world) now");
    }

    #[test]
    fn expansion_reaches_section_then_document() {
        let t = "= One\nalpha\n\nbeta\n\n= Two\ngamma";
        let at = t.find("beta").unwrap() + 1;
        let para = expand_selection(t, at, at).unwrap();
        assert_eq!(&t[para.0..para.1], "beta");
        let sec = expand_selection(t, para.0, para.1).unwrap();
        assert_eq!(&t[sec.0..sec.1], "= One\nalpha\n\nbeta");
        let doc = expand_selection(t, sec.0, sec.1).unwrap();
        assert_eq!(doc, (0, t.chars().count()));
        assert_eq!(expand_selection(t, doc.0, doc.1), None);
    }

    #[test]
    fn verse_enter_appends_a_break_inside_a_poem_body() {
        let doc = "#poem[Title][\n  First line";
        assert_eq!(verse_enter(doc), VerseEnter::AppendBreak);
        assert_eq!(
            verse_enter("#poem[Title][\n  A \\\n  B"),
            VerseEnter::AppendBreak
        );
    }

    #[test]
    fn verse_enter_leaves_everything_else_alone() {
        assert_eq!(verse_enter("Just prose"), VerseEnter::None);
        assert_eq!(verse_enter("#poem[Title]["), VerseEnter::None);
        assert_eq!(verse_enter("#poem[A long title"), VerseEnter::None);
        assert_eq!(verse_enter("#poem[T][\n  A \\"), VerseEnter::None);
        assert_eq!(verse_enter("#poem[T][\n  // note"), VerseEnter::None);
        assert_eq!(verse_enter("#poem[T][\n  A\n]"), VerseEnter::None);
        assert_eq!(
            verse_enter("#poem[T][\n  A\n][0101]\nAfter"),
            VerseEnter::None
        );
        assert_eq!(verse_enter("#poem[T][\n  A]"), VerseEnter::None);
    }

    #[test]
    fn verse_enter_drops_the_break_before_a_stanza_gap() {
        assert_eq!(
            verse_enter("#poem[T][\n  A \\\n  B \\\n"),
            VerseEnter::DropBreakAbove
        );
        assert_eq!(verse_enter("Prose \\\n"), VerseEnter::None);
    }

    #[test]
    fn verse_enter_ignores_escaped_brackets_in_the_title() {
        assert_eq!(
            verse_enter("#poem[Odd \\] title][\n  A"),
            VerseEnter::AppendBreak
        );
    }

    #[test]
    fn scratch_wraps_a_selection_and_unwraps_it_again() {
        assert_eq!(
            toggle_scratch("check this"),
            ("#scratch[check this]".into(), 9, 19)
        );
        assert_eq!(
            toggle_scratch("#scratch[check this]"),
            ("check this".into(), 0, 10)
        );
        assert_eq!(toggle_scratch(""), ("#scratch[]".into(), 9, 9));
    }

    #[test]
    fn a_scratch_note_of_several_lines_gets_lines_of_its_own() {
        let (wrapped, s, e) = toggle_scratch("- one\n- two");
        assert_eq!(wrapped, "#scratch[\n- one\n- two\n]");
        assert_eq!(&wrapped[s..e], "- one\n- two");
        assert_eq!(toggle_scratch(&wrapped).0, "- one\n- two");
    }

    #[test]
    fn the_citation_marker_keeps_clear_of_the_word_before_it() {
        assert_eq!(rem_marker(Some('d')), " #rem[]");
        assert_eq!(rem_marker(Some('.')), " #rem[]");
        assert_eq!(rem_marker(Some(' ')), "#rem[]");
        assert_eq!(rem_marker(Some('\n')), "#rem[]");
        assert_eq!(rem_marker(None), "#rem[]");
        let doc = "#let scratch(..notes) = {}\n// ZERKALO-TEMPLATE-END\nText";
        assert_eq!(rem_definition_at(doc), Some(27));
        assert_eq!(rem_definition_at("#let rem(..note) = none\n"), None);
    }

    #[test]
    fn the_0_71_0_citation_marker_is_found_for_updating() {
        let doc = format!("é\n{REM_HELPER_0_71_0}\n// ZERKALO-TEMPLATE-END\n");
        assert_eq!(
            outdated_rem_definition(&doc),
            Some((2, 2 + REM_HELPER_0_71_0.chars().count()))
        );
        let old_let = REM_HELPER_0_71_0.lines().last().unwrap();
        let edited = format!("// my own comment\n{old_let}\n");
        assert_eq!(
            outdated_rem_definition(&edited),
            Some((18, 18 + old_let.len()))
        );
        let current = crate::ui::template_dialog::REM_HELPER;
        assert_eq!(outdated_rem_definition(current), None);
        assert_eq!(outdated_rem_definition("#let rem(..note) = none\n"), None);
    }

    #[test]
    fn a_document_without_scratch_gets_the_definition_in_its_setup() {
        let doc =
            "// ZERKALO-TEMPLATE-BEGIN\n#set text(lang: \"ru\")\n// ZERKALO-TEMPLATE-END\n\nТекст";
        let at = scratch_definition_at(doc).unwrap();
        let byte: usize = doc.chars().take(at).map(char::len_utf8).sum();
        assert!(doc[byte..].starts_with("// ZERKALO-TEMPLATE-END"));
        assert_eq!(scratch_definition_at("= Chapter\n\nText"), Some(0));
        assert_eq!(
            scratch_definition_at("#let scratch(..notes) = none\n"),
            None
        );
    }
    #[test]
    fn a_spaced_passage_really_is_spaced_on_the_page() {
        let height = |doc: &str| {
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
            pages[0].height
        };
        let para = "Words and more words to wrap across several lines. ".repeat(12);
        let doc = format!("#set page(height: auto, width: 300pt)\n{para}\n");
        let spaced = passage_spacing(&format!("{para}\n"), "1.65em", Some("0.65em"));
        let spaced_doc = format!("#set page(height: auto, width: 300pt)\n{spaced}");
        assert!(height(&spaced_doc) > height(&doc) + 20);
    }

    #[test]
    fn a_passage_gets_its_own_spacing_and_can_go_back() {
        let wrapped = passage_spacing("One.\n\nTwo.", "1.65em", Some("0.65em"));
        assert_eq!(
            wrapped,
            "#[#set par(leading: 1.65em, spacing: 1.65em)\nOne.\n\nTwo.\n]"
        );
        assert_eq!(
            passage_spacing(&wrapped, "1.07em", Some("0.65em")),
            "#[#set par(leading: 1.07em, spacing: 1.07em)\nOne.\n\nTwo.\n]"
        );
        assert_eq!(
            passage_spacing(&wrapped, "0.65em", Some("0.65em")),
            "One.\n\nTwo."
        );
        assert_eq!(
            passage_spacing("One.\n", "0.65em", Some("0.65em")),
            "One.\n"
        );
        assert_eq!(
            passage_spacing("One.\n", "1.65em", None),
            "#[#set par(leading: 1.65em, spacing: 1.65em)\nOne.\n]\n"
        );
    }
}
