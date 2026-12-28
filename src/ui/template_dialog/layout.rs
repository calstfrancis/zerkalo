//! Columns, figure placement and caption styling for a generated template,
//! plus the "Your template" section: lines of the user's own that Zerkalo
//! carries over untouched whenever it rebuilds the template.
//!
//! Columns and figure placement are plain `#set` lines inside the template
//! block, so the format bar's columns button can change them in place the same
//! way it changes the font or the line spacing. Caption styling is regenerated
//! from a `// @zerkalo-captions:` annotation, read back by [`parse_layout`].

use super::*;

/// Layout choices the Layout tab and the format bar's columns button make.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct LayoutOptions {
    /// 1 or 2.
    pub columns: u32,
    /// The gap between columns; empty for Typst's own (4%).
    pub gutter: String,
    /// Where figures go unless a figure says otherwise: "here", "float" or "wide".
    pub figures: String,
    /// Caption text size relative to the body text; empty for the same size.
    pub caption_size: String,
    /// How the "Figure 1:" part looks: see [`CAPTION_LABEL_OPTIONS`].
    pub caption_label: String,
    /// How the caption's own words look: see [`CAPTION_TEXT_OPTIONS`].
    pub caption_text: String,
}

impl Default for LayoutOptions {
    fn default() -> Self {
        Self {
            columns: 1,
            gutter: String::new(),
            figures: "here".into(),
            caption_size: String::new(),
            caption_label: "plain".into(),
            caption_text: "plain".into(),
        }
    }
}

pub(crate) const COLUMN_OPTIONS: &[(&str, u32)] = &[("One column", 1), ("Two columns", 2)];

pub(crate) const GUTTER_OPTIONS: &[(&str, &str)] =
    &[("Narrow", "3%"), ("Normal", ""), ("Wide", "6%")];

/// Where figures sit. Labels are shared by the Layout tab and the format bar.
pub(crate) const FIGURE_FLOW_OPTIONS: &[(&str, &str)] = &[
    ("Where you put them", "here"),
    ("Top or bottom of the column", "float"),
    ("Across both columns", "wide"),
];

pub(crate) const CAPTION_SIZE_OPTIONS: &[(&str, &str)] = &[
    ("Same as the text", ""),
    ("90%", "0.9em"),
    ("80%", "0.8em"),
    ("70%", "0.7em"),
];

pub(crate) const CAPTION_LABEL_OPTIONS: &[(&str, &str)] = &[
    ("Plain", "plain"),
    ("Bold", "bold"),
    ("Italic", "italic"),
    ("Bold italic", "bold-italic"),
    ("Small capitals", "smallcaps"),
];

pub(crate) const CAPTION_TEXT_OPTIONS: &[(&str, &str)] =
    &[("Plain", "plain"), ("Italic", "italic"), ("Bold", "bold")];

pub(crate) fn option_index<T: PartialEq + Copy>(options: &[(&str, T)], value: T) -> u32 {
    options.iter().position(|(_, v)| *v == value).unwrap_or(0) as u32
}

pub(crate) fn option_value<T: Copy>(options: &[(&str, T)], idx: u32, fallback: T) -> T {
    options
        .get(idx as usize)
        .map(|(_, v)| *v)
        .unwrap_or(fallback)
}

const CAPTIONS_TAG: &str = "// @zerkalo-captions:";
const COLUMNS_PREFIX: &str = "#set page(columns:";
const GUTTER_PREFIX: &str = "#set columns(gutter:";
const FIGURE_PREFIX: &str = "#set figure(placement:";

fn figure_set_line(flow: &str) -> Option<&'static str> {
    match flow {
        "float" => Some("#set figure(placement: auto)"),
        "wide" => Some("#set figure(placement: auto, scope: \"parent\")"),
        _ => None,
    }
}

/// The lines [`generate_typst_template`] puts in the template block for
/// `layout`; empty when everything is at its default.
pub(crate) fn layout_block(layout: &LayoutOptions) -> String {
    let mut out = String::new();
    let columns = layout.columns.clamp(1, 2);
    let figure_line = figure_set_line(&layout.figures);
    if columns > 1 || !layout.gutter.is_empty() || figure_line.is_some() {
        let _ = writeln!(
            out,
            "// Columns and figures (the columns button on the format bar changes these)"
        );
        if columns > 1 {
            let _ = writeln!(out, "{COLUMNS_PREFIX} {columns})");
        }
        if !layout.gutter.is_empty() {
            let _ = writeln!(out, "{GUTTER_PREFIX} {})", layout.gutter);
        }
        if let Some(line) = figure_line {
            let _ = writeln!(out, "{line}");
        }
    }
    out.push_str(&caption_rules(layout));
    out
}

fn caption_rules(layout: &LayoutOptions) -> String {
    let size = layout.caption_size.trim();
    let label = layout.caption_label.as_str();
    let text = layout.caption_text.as_str();
    let styled = label != "plain" || text != "plain";
    if size.is_empty() && !styled {
        return String::new();
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{CAPTIONS_TAG} size={} label={label} text={text}",
        if size.is_empty() { "1em" } else { size }
    );
    if !size.is_empty() {
        let _ = writeln!(out, "#show figure.caption: set text(size: {size})");
    }
    if styled {
        let number = "[#it.supplement~#it.counter.display(it.numbering)]";
        let label_expr = match label {
            "bold" => format!("strong({number})"),
            "italic" => format!("emph({number})"),
            "bold-italic" => format!("strong(emph({number}))"),
            "smallcaps" => format!("smallcaps({number})"),
            _ => number.to_string(),
        };
        let text_expr = match text {
            "italic" => "emph(it.body)",
            "bold" => "strong(it.body)",
            _ => "it.body",
        };
        let _ = writeln!(out, "#show figure.caption: it => context {{");
        let _ = writeln!(
            out,
            "  if it.numbering != none {{ {label_expr} + it.separator }}"
        );
        let _ = writeln!(out, "  {text_expr}");
        let _ = writeln!(out, "}}");
    }
    out
}

/// What the document's own template block says about columns, figures and
/// captions, starting from `base` for anything it doesn't say.
pub(crate) fn parse_layout(content: &str, base: &LayoutOptions) -> LayoutOptions {
    let mut out = base.clone();
    let lines: Vec<&str> = content.lines().collect();
    let Some((begin, end)) = template_block_line_span(&lines) else {
        return out;
    };
    let mut saw_columns = false;
    let mut saw_gutter = false;
    let mut saw_figures = false;
    let mut saw_captions = false;
    for line in &lines[begin..end] {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix(COLUMNS_PREFIX) {
            if let Ok(n) = rest.trim().trim_end_matches(')').trim().parse::<u32>() {
                out.columns = n.clamp(1, 2);
                saw_columns = true;
            }
        } else if let Some(rest) = t.strip_prefix(GUTTER_PREFIX) {
            out.gutter = rest.trim().trim_end_matches(')').trim().to_string();
            saw_gutter = true;
        } else if t.starts_with(FIGURE_PREFIX) {
            out.figures = if t.contains("\"parent\"") {
                "wide".into()
            } else if t.contains("placement: none") {
                "here".into()
            } else {
                "float".into()
            };
            saw_figures = true;
        } else if let Some(rest) = t.strip_prefix(CAPTIONS_TAG) {
            saw_captions = true;
            for pair in rest.split_whitespace() {
                match pair.split_once('=') {
                    Some(("size", v)) => {
                        out.caption_size = if v == "1em" { String::new() } else { v.into() }
                    }
                    Some(("label", v)) => out.caption_label = v.into(),
                    Some(("text", v)) => out.caption_text = v.into(),
                    _ => {}
                }
            }
        }
    }
    // A Zerkalo template block that doesn't mention a setting is at its default:
    // a document's sidecar can't overrule what the document itself shows.
    if !saw_columns {
        out.columns = 1;
    }
    if !saw_gutter {
        out.gutter.clear();
    }
    if !saw_figures {
        out.figures = "here".into();
    }
    if !saw_captions {
        out.caption_size.clear();
        out.caption_label = "plain".into();
        out.caption_text = "plain".into();
    }
    out
}

/// The number of columns the document's template block sets.
pub(crate) fn parse_columns(content: &str) -> u32 {
    parse_layout(content, &LayoutOptions::default()).columns
}

/// The format bar's label for the columns button.
pub(crate) fn columns_label(content: &str) -> &'static str {
    if !content.contains(TEMPLATE_END) {
        return "columns";
    }
    match parse_columns(content) {
        2 => "2 columns",
        _ => "1 column",
    }
}

/// Replaces the template block's line that starts with `prefix` with
/// `new_line`, removes it when `new_line` is `None`, or adds `new_line` at the
/// end of the block when there's none. `None` if the document has no template
/// block.
fn set_block_line(content: &str, prefix: &str, new_line: Option<&str>) -> Option<String> {
    let lines: Vec<&str> = content.lines().collect();
    let (begin, end) = template_block_line_span(&lines)?;
    let target = (begin..end)
        .rev()
        .find(|&i| lines[i].trim_start().starts_with(prefix));
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    match (target, new_line) {
        (Some(i), Some(l)) => out[i] = l.to_string(),
        (Some(i), None) => {
            out.remove(i);
        }
        (None, Some(l)) => out.insert(end, l.to_string()),
        (None, None) => {}
    }
    let mut joined = out.join("\n");
    if content.ends_with('\n') {
        joined.push('\n');
    }
    Some(joined)
}

/// Sets the number of columns for the whole document, in the template block.
pub fn set_template_columns(content: &str, columns: u32) -> Option<String> {
    let columns = columns.clamp(1, 2);
    let lines: Vec<&str> = content.lines().collect();
    let (begin, end) = template_block_line_span(&lines)?;
    let has_line = (begin..end).any(|i| lines[i].trim_start().starts_with(COLUMNS_PREFIX));
    if columns == 1 && !has_line {
        return Some(content.to_string());
    }
    let line = format!("{COLUMNS_PREFIX} {columns})");
    set_block_line(content, COLUMNS_PREFIX, Some(&line))
}

/// Sets where figures go for the whole document, in the template block.
pub fn set_template_figure_flow(content: &str, flow: &str) -> Option<String> {
    set_block_line(content, FIGURE_PREFIX, figure_set_line(flow))
}

/// The named arguments one figure gets for `flow`. Always explicit, so a
/// single figure can differ from the document's setting either way.
fn figure_flow_args(flow: &str) -> &'static str {
    match flow {
        "float" => "placement: auto, scope: \"column\",",
        "wide" => "placement: auto, scope: \"parent\",",
        _ => "placement: none, scope: \"column\",",
    }
}

/// Byte range of the `#figure(` … `)` call that contains `cursor`, if any.
pub(crate) fn figure_call_at(text: &str, cursor: usize) -> Option<(usize, usize)> {
    let cursor = cursor.min(text.len());
    let mut search_end = cursor;
    // The cursor can sit inside the word itself, so look a few bytes past it.
    while search_end < text.len() && search_end < cursor + 8 && text.is_char_boundary(search_end) {
        search_end += 1;
    }
    while !text.is_char_boundary(search_end) {
        search_end -= 1;
    }
    let mut from = search_end;
    while let Some(start) = text[..from].rfind("#figure(") {
        let open = start + "#figure".len();
        if let Some(close) = matching_paren(text, open) {
            if cursor >= start && cursor <= close + 1 {
                return Some((start, close + 1));
            }
        }
        from = start;
    }
    None
}

/// Tracks bracket nesting the way Typst reads it: quotes are strings only in
/// code (inside `(` or `{`, or at the top of an argument list), and in markup
/// (inside `[`) a `(` or `{` opens only right after a `#name`, so the
/// parentheses in a caption's words don't count.
struct Nesting {
    stack: Vec<u8>,
    in_str: bool,
    skip: bool,
}

impl Nesting {
    fn new() -> Self {
        Self {
            stack: Vec::new(),
            in_str: false,
            skip: false,
        }
    }

    /// Feeds byte `i`; returns the depth after it.
    fn step(&mut self, bytes: &[u8], i: usize) -> usize {
        let c = bytes[i];
        if self.skip {
            self.skip = false;
            return self.stack.len();
        }
        if self.in_str {
            if c == b'\\' {
                self.skip = true;
            } else if c == b'"' {
                self.in_str = false;
            }
            return self.stack.len();
        }
        let in_markup = self.stack.last() == Some(&b'[');
        match c {
            b'"' if !in_markup => self.in_str = true,
            b'(' | b'{' if in_markup => {
                if after_hash_name(bytes, i) {
                    self.stack.push(c);
                }
            }
            b'(' | b'[' | b'{' => self.stack.push(c),
            b')' | b']' | b'}' => {
                let want = match c {
                    b')' => b'(',
                    b']' => b'[',
                    _ => b'{',
                };
                if self.stack.last() == Some(&want) {
                    self.stack.pop();
                }
            }
            _ => {}
        }
        self.stack.len()
    }
}

/// Whether the `(` or `{` at `i` follows `#name` (a function call in markup).
fn after_hash_name(bytes: &[u8], i: usize) -> bool {
    let mut j = i;
    while j > 0
        && (bytes[j - 1].is_ascii_alphanumeric() || matches!(bytes[j - 1], b'_' | b'-' | b'.'))
    {
        j -= 1;
    }
    j > 0 && bytes[j - 1] == b'#'
}

/// Index of the `)` matching the `(` at `open`.
fn matching_paren(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    if bytes.get(open) != Some(&b'(') {
        return None;
    }
    let mut n = Nesting::new();
    for i in open..bytes.len() {
        if n.step(bytes, i) == 0 {
            return (bytes[i] == b')').then_some(i);
        }
    }
    None
}

/// Top-level argument spans of the call whose `(` is at `open` and `)` at `close`.
fn top_level_args(text: &str, open: usize, close: usize) -> Vec<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut args = Vec::new();
    let mut n = Nesting::new();
    n.step(bytes, open);
    let mut seg_start = open + 1;
    for i in open + 1..close {
        let was_str = n.in_str;
        let depth = n.step(bytes, i);
        if !was_str && !n.in_str && depth == 1 && bytes[i] == b',' {
            args.push((seg_start, i));
            seg_start = i + 1;
        }
    }
    if !text[seg_start..close].trim().is_empty() {
        args.push((seg_start, close));
    }
    args
}

/// The figure call at `[start, end)` rewritten so it sits where `flow` says,
/// whatever it said before.
pub(crate) fn set_figure_call_flow(call: &str, flow: &str) -> String {
    let open = "#figure".len();
    let Some(close) = matching_paren(call, open) else {
        return call.to_string();
    };
    let args = top_level_args(call, open, close);
    // Ranges to cut, right to left: each `placement:`/`scope:` argument with
    // the comma after it, or the comma before it when it's the last one.
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    for (k, &(s, e)) in args.iter().enumerate() {
        let t = call[s..e].trim_start();
        if !(t.starts_with("placement:") || t.starts_with("scope:")) {
            continue;
        }
        let a = s + (call[s..e].len() - t.len());
        if k + 1 < args.len() {
            // Through the comma, plus a line of its own if it had one.
            let mut b = e + 1;
            let line_start = call[..a].rfind('\n').map_or(0, |p| p + 1);
            let own_line = call[line_start..a].trim().is_empty();
            let rest = &call[b..];
            let ws = rest.len() - rest.trim_start_matches([' ', '\t']).len();
            b += ws;
            if own_line && call[b..].starts_with('\n') {
                cuts.push((line_start, b + 1));
            } else {
                cuts.push((a, b));
            }
        } else {
            let prev_comma = call[..s].rfind(',').filter(|&p| p > open);
            let end_trim = s + call[s..e].trim_end().len();
            match prev_comma {
                Some(p) => cuts.push((p, end_trim)),
                None => cuts.push((a, end_trim)),
            }
        }
    }
    let mut out = call.to_string();
    for &(a, b) in cuts.iter().rev() {
        out.replace_range(a..b, "");
    }
    let args_text = figure_flow_args(flow);
    let after_open = &out[open + 1..];
    if let Some(next_line) = after_open.strip_prefix('\n') {
        let indent: String = next_line
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();
        let indent = if indent.is_empty() {
            "  ".to_string()
        } else {
            indent
        };
        out.insert_str(open + 1, &format!("\n{indent}{args_text}"));
    } else {
        out.insert_str(open + 1, &format!("{args_text} "));
    }
    out
}

// ── Your template ────────────────────────────────────────────────────────────

pub(crate) const USER_SECTION_START: &str =
    "// ── Your template ───────────────────────────────────────────────────";
pub(crate) const USER_SECTION_END: &str =
    "// ── Your template ends ──────────────────────────────────────────────";
const USER_START_PREFIX: &str = "// ── Your template";
const USER_END_PREFIX: &str = "// ── Your template ends";

/// The empty section a new template gets, right after its template block.
pub(crate) fn empty_user_section() -> String {
    format!(
        "{USER_SECTION_START}\n\
         // Your own #set, #show and #let lines go here. Zerkalo leaves everything\n\
         // between this line and \"Your template ends\" alone when you change the\n\
         // document style or update the template. These come after the template's\n\
         // own rules, so where the two disagree, yours win.\n\
         \n\
         {USER_SECTION_END}\n"
    )
}

fn is_start_line(t: &str) -> bool {
    t.starts_with(USER_START_PREFIX) && !t.starts_with(USER_END_PREFIX)
}

/// Byte span of the "Your template" section within `text[..limit]`, from the
/// start of its first line to the end of its closing line. A section whose
/// closing line was deleted runs to the next `// ── ` heading Zerkalo writes,
/// or to `limit`; the flag says whether the closing line was there.
fn user_section_span(text: &str, limit: usize) -> Option<(usize, usize, bool)> {
    let limit = limit.min(text.len());
    let mut offset = 0;
    let mut start = None;
    for line in text[..limit].split_inclusive('\n') {
        let t = line.trim();
        match start {
            None if is_start_line(t) => start = Some(offset),
            Some(s) if t.starts_with(USER_END_PREFIX) => {
                return Some((s, offset + line.len(), true));
            }
            Some(s) if t.starts_with("// ── ") => return Some((s, offset, false)),
            _ => {}
        }
        offset += line.len();
    }
    start.map(|s| (s, limit, false))
}

/// Where a new section goes: just after the template block's closing line and
/// the blank line after it.
fn user_section_insert_at(text: &str) -> Option<usize> {
    let end = text.find(TEMPLATE_END)?;
    let line_end = text[end..].find('\n').map_or(text.len(), |p| end + p + 1);
    let rest = &text[line_end..];
    Some(if rest.starts_with('\n') {
        line_end + 1
    } else {
        line_end
    })
}

/// Adds an empty "Your template" section to freshly generated text.
pub(crate) fn add_empty_user_section(text: String) -> String {
    if user_section_span(&text, text.len()).is_some() {
        return text;
    }
    match user_section_insert_at(&text) {
        Some(at) => {
            let mut out = text;
            out.insert_str(at, &format!("{}\n", empty_user_section()));
            out
        }
        None => text,
    }
}

/// `fresh` (a regenerated preamble) with the "Your template" section from
/// `existing_preamble` in place of its own, so a regeneration never touches it.
pub(crate) fn carry_user_section(existing_preamble: &str, fresh: String) -> String {
    let Some((s, e, closed)) = user_section_span(existing_preamble, existing_preamble.len()) else {
        return fresh;
    };
    let mut kept = existing_preamble[s..e].to_string();
    if !kept.ends_with('\n') {
        kept.push('\n');
    }
    if !closed {
        kept.push_str(USER_SECTION_END);
        kept.push('\n');
    }
    match user_section_span(&fresh, fresh.len()) {
        Some((fs, fe, _)) => {
            let mut out = fresh;
            out.replace_range(fs..fe, &kept);
            out
        }
        None => match user_section_insert_at(&fresh) {
            Some(at) => {
                let mut out = fresh;
                out.insert_str(at, &format!("{kept}\n"));
                out
            }
            None => format!("{kept}\n{fresh}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "// ZERKALO-TEMPLATE-BEGIN\n#set page(paper: \"a4\")\n#set text(size: 12pt)\n// ZERKALO-TEMPLATE-END\n\n// ── Document body\nText\n";

    #[test]
    fn default_layout_writes_nothing() {
        assert_eq!(layout_block(&LayoutOptions::default()), "");
    }

    #[test]
    fn layout_reads_back_what_it_writes() {
        let layout = LayoutOptions {
            columns: 2,
            gutter: "6%".into(),
            figures: "wide".into(),
            caption_size: "0.8em".into(),
            caption_label: "bold".into(),
            caption_text: "italic".into(),
        };
        let doc = DOC.replace(
            "// ZERKALO-TEMPLATE-END",
            &format!("{}// ZERKALO-TEMPLATE-END", layout_block(&layout)),
        );
        assert_eq!(parse_layout(&doc, &LayoutOptions::default()), layout);
    }

    #[test]
    fn document_overrules_a_stale_base() {
        let stale = LayoutOptions {
            columns: 2,
            figures: "float".into(),
            caption_label: "bold".into(),
            ..Default::default()
        };
        assert_eq!(parse_layout(DOC, &stale), LayoutOptions::default());
    }

    #[test]
    fn columns_toggle_in_place() {
        let two = set_template_columns(DOC, 2).unwrap();
        assert!(two.contains("#set page(columns: 2)\n// ZERKALO-TEMPLATE-END"));
        assert_eq!(parse_columns(&two), 2);
        let one = set_template_columns(&two, 1).unwrap();
        assert_eq!(parse_columns(&one), 1);
        assert_eq!(set_template_columns(DOC, 1).unwrap(), DOC);
        assert!(set_template_columns("no block", 2).is_none());
        // Text below the block is never touched.
        let body = "// ZERKALO-TEMPLATE-BEGIN\n// ZERKALO-TEMPLATE-END\n#set page(columns: 3)\n";
        let out = set_template_columns(body, 2).unwrap();
        assert!(out.ends_with("// ZERKALO-TEMPLATE-END\n#set page(columns: 3)\n"));
    }

    #[test]
    fn figure_flow_in_place() {
        let wide = set_template_figure_flow(DOC, "wide").unwrap();
        assert!(wide.contains("#set figure(placement: auto, scope: \"parent\")"));
        let float = set_template_figure_flow(&wide, "float").unwrap();
        assert!(float.contains("#set figure(placement: auto)\n"));
        assert!(!float.contains("parent"));
        let here = set_template_figure_flow(&float, "here").unwrap();
        assert_eq!(here, DOC);
    }

    #[test]
    fn finds_the_figure_around_the_cursor() {
        let text = "Intro #figure(image(\"a.png\"), caption: [It's (see 2]) <a>\nMore #figure(\n  table(columns: 2, [a], [b]),\n  caption: [T],\n)\nEnd";
        let inner = text.find("a.png").unwrap();
        let (s, e) = figure_call_at(text, inner).unwrap();
        assert_eq!(
            &text[s..e],
            "#figure(image(\"a.png\"), caption: [It's (see 2])"
        );
        let second = text.find("table").unwrap();
        let (s2, e2) = figure_call_at(text, second).unwrap();
        assert!(text[s2..e2].starts_with("#figure(\n  table"));
        assert!(text[s2..e2].ends_with("\n)"));
        assert!(figure_call_at(text, 2).is_none());
        assert!(figure_call_at(text, text.len()).is_none());
        // On the word itself.
        assert_eq!(figure_call_at(text, s2 + 2), Some((s2, e2)));
    }

    #[test]
    fn figure_call_flow_replaces_earlier_placement() {
        let one = "#figure(image(\"a.png\"), caption: [A])";
        let wide = set_figure_call_flow(one, "wide");
        assert_eq!(
            wide,
            "#figure(placement: auto, scope: \"parent\", image(\"a.png\"), caption: [A])"
        );
        let here = set_figure_call_flow(&wide, "here");
        assert_eq!(
            here,
            "#figure(placement: none, scope: \"column\", image(\"a.png\"), caption: [A])"
        );
        let multi = "#figure(\n  image(\"a.png\", width: 80%),\n  placement: top,\n  caption: [A],\n  scope: \"parent\"\n)";
        let out = set_figure_call_flow(multi, "float");
        assert_eq!(
            out,
            "#figure(\n  placement: auto, scope: \"column\",\n  image(\"a.png\", width: 80%),\n  caption: [A]\n)"
        );
    }

    #[test]
    fn user_section_survives_a_rebuild() {
        let fresh = add_empty_user_section(
            "// ZERKALO-TEMPLATE-BEGIN\n#set text(size: 11pt)\n// ZERKALO-TEMPLATE-END\n\n#let doc-title = \"T\"\n"
                .to_string(),
        );
        assert!(fresh.contains(&format!(
            "// ZERKALO-TEMPLATE-END\n\n{USER_SECTION_START}\n"
        )));
        let mine = fresh.replace(
            &format!("\n{USER_SECTION_END}"),
            &format!("#show heading: set text(fill: red)\n{USER_SECTION_END}"),
        );
        let rebuilt = add_empty_user_section(
            "// ZERKALO-TEMPLATE-BEGIN\n#set text(size: 14pt)\n// ZERKALO-TEMPLATE-END\n\n#let doc-title = \"U\"\n"
                .to_string(),
        );
        let carried = carry_user_section(&mine, rebuilt);
        assert!(carried.contains("#show heading: set text(fill: red)"));
        assert!(carried.contains("size: 14pt"));
        assert!(carried.contains("doc-title = \"U\""));
        assert_eq!(carried.matches(USER_START_PREFIX).count(), 2);
    }

    #[test]
    fn user_section_without_its_closing_line_is_kept_and_closed() {
        let existing = format!(
            "// ZERKALO-TEMPLATE-BEGIN\n// ZERKALO-TEMPLATE-END\n\n{USER_SECTION_START}\n#set par(justify: true)\n// ── Title block ──\n#let doc-title = \"T\"\n"
        );
        let fresh = add_empty_user_section(
            "// ZERKALO-TEMPLATE-BEGIN\n// ZERKALO-TEMPLATE-END\n\n// ── Title block ──\n#let doc-title = \"U\"\n"
                .to_string(),
        );
        let carried = carry_user_section(&existing, fresh);
        assert!(carried.contains(&format!("#set par(justify: true)\n{USER_SECTION_END}\n")));
        assert_eq!(carried.matches("// ── Title block").count(), 1);
        assert!(carried.contains("doc-title = \"U\""));
    }

    #[test]
    fn older_document_without_a_section_gets_an_empty_one() {
        let fresh = add_empty_user_section(DOC.to_string());
        assert_eq!(carry_user_section(DOC, fresh.clone()), fresh);
    }

    fn settings_with(key: &str, layout: LayoutOptions) -> TemplateSettings {
        let mut s = sidecar_to_settings(&SidecarSettings::default());
        s.title = "A Study".into();
        s.author = "Jane Doe".into();
        s.style_idx = CITATION_STYLES.iter().position(|(_, k)| *k == key).unwrap();
        s.include_abstract = true;
        s.abstract_text = "What this paper finds.".into();
        s.include_keywords = true;
        s.keywords = "columns, captions".into();
        s.layout = layout;
        s
    }

    fn two_column_layout() -> LayoutOptions {
        LayoutOptions {
            columns: 2,
            gutter: "6%".into(),
            figures: "float".into(),
            caption_size: "0.8em".into(),
            caption_label: "smallcaps".into(),
            caption_text: "italic".into(),
        }
    }

    const FIGURES: &str = "#figure(rect(width: 100%, height: 3em), caption: [A box (with brackets).])\n\n#figure(placement: auto, scope: \"parent\", table(columns: 2, [a], [b]), caption: [Wide table])\n\n#figure(rect(), caption: none, numbering: none)\n\n";

    fn compiles(src: &str) {
        use std::collections::HashMap;
        let path = std::env::temp_dir().join(format!(
            "zerkalo_layout_{}_{:?}.typ",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::write(&path, src).unwrap();
        let result =
            crate::compiler::compile_to_pdf_bytes(&path, &HashMap::new(), &HashMap::new(), None);
        let _ = std::fs::remove_file(&path);
        assert!(result.is_ok(), "{:?}\n{src}", result.err());
    }

    #[test]
    fn every_style_compiles_in_two_columns_with_styled_captions() {
        for (_, key) in CITATION_STYLES {
            let doc = generate_typst_template(&settings_with(key, two_column_layout()));
            assert_eq!(
                parse_layout(&doc, &LayoutOptions::default()),
                two_column_layout(),
                "{key}"
            );
            let doc = doc.replacen("Start writing here...", FIGURES, 1);
            assert!(
                doc.contains("#figure("),
                "{key} has a body to put figures in"
            );
            compiles(&doc);
            // Each label style and text style compiles too.
            for (_, label) in CAPTION_LABEL_OPTIONS {
                for (_, text) in CAPTION_TEXT_OPTIONS {
                    if *key != "chicago-notes" {
                        continue;
                    }
                    let layout = LayoutOptions {
                        caption_label: label.to_string(),
                        caption_text: text.to_string(),
                        ..LayoutOptions::default()
                    };
                    let doc = generate_typst_template(&settings_with(key, layout)).replacen(
                        "Start writing here...",
                        FIGURES,
                        1,
                    );
                    compiles(&doc);
                }
            }
        }
    }

    #[test]
    fn ieee_stays_two_columns() {
        let doc = generate_typst_template(&settings_with("ieee", LayoutOptions::default()));
        assert_eq!(parse_columns(&doc), 2);
    }

    #[test]
    fn the_format_bar_edits_compile() {
        let doc = generate_typst_template(&settings_with("apa", LayoutOptions::default()));
        let doc = set_template_columns(&doc, 2).unwrap();
        let doc = set_template_figure_flow(&doc, "wide").unwrap();
        let doc = doc.replacen("Start writing here...", FIGURES, 1);
        let at = doc.find("A box").unwrap();
        let (s, e) = figure_call_at(&doc, at).unwrap();
        let call = set_figure_call_flow(&doc[s..e], "here");
        let doc = format!("{}{}{}", &doc[..s], call, &doc[e..]);
        compiles(&doc);
    }

    #[test]
    fn applying_new_settings_keeps_your_template_lines() {
        let doc =
            generate_typst_template(&settings_with("chicago-notes", LayoutOptions::default()));
        let mine = doc.replacen(
            &format!("\n{USER_SECTION_END}"),
            &format!("#show heading: set text(fill: maroon)\n{USER_SECTION_END}"),
            1,
        );
        let fresh = generate_typst_template(&settings_with("apa", two_column_layout()));
        let (out, outcome) = apply_body_splice_reporting(&mine, &fresh);
        assert_eq!(outcome, SpliceOutcome::Preserved);
        assert!(out.contains("#show heading: set text(fill: maroon)\n// ── Your template ends"));
        assert_eq!(
            out.matches(USER_START_PREFIX).count(),
            2,
            "one section, opened and closed"
        );
        assert_eq!(parse_columns(&out), 2);
        compiles(&out);
    }
}
