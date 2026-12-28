//! The Typst document generators — turns a `TemplateSettings` into
//! generated document text, for both the standard body kinds and CV mode,
//! plus the per-citation-style heading rules they share.
//! Split out of `template_dialog.rs` — see HEALTH-PLAN.md Phase 9b.

use super::*;

// ── Template generator ────────────────────────────────────────────────────────

pub fn generate_typst_template(s: &TemplateSettings) -> String {
    // Every template gets an empty "Your template" section after its block;
    // apply_body_splice_reporting carries a document's own one over instead.
    add_empty_user_section(if matches!(s.body_kind, BodyKind::Cv) {
        generate_cv_template(s)
    } else {
        generate_standard_template(s)
    })
}

fn generate_standard_template(s: &TemplateSettings) -> String {
    let style_key = CITATION_STYLES
        .get(s.style_idx)
        .map(|(_, k)| *k)
        .unwrap_or("chicago-notes");
    let style_name = CITATION_STYLES
        .get(s.style_idx)
        .map(|(n, _)| *n)
        .unwrap_or("Chicago");
    let bib = bib_style(style_key);
    let bib_title = bib_title_for_style(style_key);
    let bib_line = if s.include_bibliography {
        s.bib_path.as_ref().map(|p| {
            let target = crate::bibliography::bib_target_path(p);
            let path = typst_str(&target.to_string_lossy());
            if bib_title.is_empty() {
                format!("#bibliography(\"{path}\", style: \"{bib}\")")
            } else {
                format!("#bibliography(\"{path}\", style: \"{bib}\", title: \"{bib_title}\")")
            }
        })
    } else {
        None
    };

    // GOST 7.32 mandates A4, specific margins, and 14 pt body text regardless of form selection.
    let (paper_line, mt, mb, ml, mr, font_size) = if style_key == "gost-r-705" {
        let size = user_length_or(&s.font_size, "pt", "14pt");
        (
            "paper: \"a4\",".to_string(),
            "20mm".to_string(),
            "20mm".to_string(),
            "30mm".to_string(),
            "15mm".to_string(),
            size,
        )
    } else {
        let p = PAPER_SIZES
            .get(s.paper_idx)
            .map(|(_, k)| *k)
            .unwrap_or("us-letter");
        let paper_line = if p == "custom" {
            let w = user_length_or(&s.custom_paper_w, "mm", "210mm");
            let h = user_length_or(&s.custom_paper_h, "mm", "297mm");
            format!("width: {w},\n  height: {h},")
        } else {
            format!("paper: \"{p}\",")
        };
        let (mt, mb, ml, mr) = margin_values(s.margin_idx, &s.custom_margin);
        let size = user_length_or(&s.font_size, "pt", "12pt");
        (paper_line, mt, mb, ml, mr, size)
    };

    let mut out = String::new();

    let _ = writeln!(out, "{TEMPLATE_BEGIN}");
    let _ = writeln!(out, "// Created with Zerkalo · {style_name} style");
    let _ = writeln!(out, "// @zerkalo-style: {style_key}");
    let _ = writeln!(out, "// @zerkalo-version: {}", env!("CARGO_PKG_VERSION"));
    if matches!(s.body_kind, BodyKind::Poetry) {
        let _ = writeln!(out, "// @zerkalo-kind: poetry");
    }
    if matches!(s.body_kind, BodyKind::Verbatim) {
        let _ = writeln!(out, "// @zerkalo-kind: verbatim");
    }
    let _ = writeln!(out);

    if matches!(s.body_kind, BodyKind::Poetry) {
        let _ = writeln!(out, "{VERSEATILE_IMPORT}");
        let _ = writeln!(out, "#show: preset-{}", poetry_preset_key(&s.poetry.preset));
        if s.poetry.number_every > 0 {
            let _ = writeln!(
                out,
                "#verse-numbering(true, modulo: {})",
                s.poetry.number_every
            );
        }
        let _ = writeln!(out);
    }

    // Package imports
    for pkg in &s.packages {
        if let Some(import) = package_import(pkg) {
            let _ = writeln!(out, "{import}");
        }
    }
    if s.packages.contains(&"pkg_droplet".to_string()) {
        let has_font = !s.dropcap_font.is_empty();
        let has_height = s.dropcap_lines != 3;
        let color = user_color(&s.dropcap_color);
        if has_font || has_height || color.is_some() {
            let mut args = Vec::new();
            if has_font {
                args.push(format!("font: \"{}\"", typst_str(&s.dropcap_font)));
            }
            if has_height {
                args.push(format!("height: {}", s.dropcap_lines.clamp(2, 8)));
            }
            if let Some(c) = color {
                args.push(format!("fill: {c}"));
            }
            let _ = writeln!(out, "#let dropcap = dropcap.with({})", args.join(", "));
        }
    }
    if !s.packages.is_empty() {
        let _ = writeln!(out);
    }

    // Page setup
    let page_num_code = page_num_block(s.page_num_pos);
    let _ = writeln!(out, "#set page(");
    let _ = writeln!(out, "  {paper_line}");
    let _ = writeln!(
        out,
        "  margin: (top: {mt}, bottom: {mb}, left: {ml}, right: {mr}),"
    );
    if !page_num_code.is_empty() {
        let _ = writeln!(out, "  {page_num_code}");
    }
    let _ = writeln!(out, ")");
    let _ = writeln!(out);

    // Typography
    // "LaTeX Look" mandates Computer Modern and its own tighter paragraph rhythm
    // (leading, spacing, first-line-indent), regardless of the font/spacing fields.
    if style_key == "latex" {
        let _ = writeln!(
            out,
            "#set text(font: \"New Computer Modern\", size: {font_size}, lang: \"en\")"
        );
        let _ = writeln!(
            out,
            "#set par(leading: 0.55em, spacing: 1.1em, first-line-indent: 1.8em, justify: true)"
        );
        let _ = writeln!(
            out,
            "#show raw: set text(font: \"New Computer Modern Mono\")"
        );
        let _ = writeln!(out, "#show math.equation: set text(weight: \"regular\")");
    } else {
        let font = if s.font.trim().is_empty() {
            "Libertinus Serif"
        } else {
            s.font.trim()
        };
        let leading = user_length_or(&s.spacing, "em", "0.65em");
        let _ = writeln!(
            out,
            "#set text(font: \"{}\", size: {font_size}, lang: \"{}\")",
            typst_str(font),
            crate::style_spec::style_spec(style_key).lang
        );
        // Paragraphs are separated by the indent alone: the gap between them is the
        // line gap, which keeps every line on one grid as APA, MLA and Chicago ask.
        let _ = writeln!(out, "{}", crate::style_spec::par_rule(style_key, &leading));
    }
    if matches!(s.body_kind, BodyKind::Poetry | BodyKind::Verbatim) {
        let _ = writeln!(out, "#set par(first-line-indent: 0pt, justify: false)");
    }
    let _ = writeln!(out);

    // Heading styles (with counter display injected when numbering is enabled)
    let num_fmt = if s.heading_numbering {
        numbering_pattern(&s.numbering_format)
    } else {
        String::new()
    };
    let heading_code = inject_heading_numbering(
        heading_styles(style_key).trim_start_matches('\n'),
        s.heading_numbering,
        &num_fmt,
    );
    let _ = writeln!(out, "{heading_code}");
    let _ = writeln!(out);

    // Heading numbering — user-controlled for all styles (IEEE, GOST, Vancouver default to on)
    if s.heading_numbering {
        let _ = writeln!(out, "#set heading(numbering: \"{num_fmt}\")");
        let _ = writeln!(out);
    }

    // Language support
    for lang in &s.languages {
        if let Some(block) = language_block(lang) {
            let _ = writeln!(out, "{block}");
        }
    }
    if !s.languages.is_empty() {
        let _ = writeln!(out);
    }

    // Columns, figure placement and captions. IEEE is a two-column style.
    let layout = effective_layout(style_key, s);
    let layout_code = layout_block(&layout);
    if !layout_code.is_empty() {
        let _ = writeln!(out, "{layout_code}");
    }

    if matches!(s.body_kind, BodyKind::Verbatim) {
        let _ = writeln!(out, "{VERBATIM_HELPERS}");
    }

    let _ = writeln!(out, "{SCRATCH_HELPER}");
    let _ = writeln!(out, "{REM_HELPER}");
    if s.include_rubrics {
        let _ = writeln!(out, "{RUBRIC_HELPER}");
    }
    let _ = writeln!(out, "{TEMPLATE_END}");
    let _ = writeln!(out);

    // Title block (style-specific) — letters get a letterhead instead of a title
    // page, unaffected by the title-page toggle (it's a different section).
    let title_block = if matches!(s.body_kind, BodyKind::Letter) {
        generate_letter_header(s)
    } else if s.include_title_page && !matches!(s.body_kind, BodyKind::Verbatim) {
        generate_title_page(style_key, s)
    } else {
        // A running header still needs to work with the title page off — see
        // generate_header_only's doc comment.
        generate_header_only(s)
    };
    let _ = write!(out, "{title_block}");

    // In two columns the abstract and keywords sit across the page, above the text.
    let two_columns = layout.columns > 1;

    // Abstract
    if s.include_abstract {
        match style_key {
            "apa" => {
                if two_columns {
                    let _ = writeln!(out, "{FRONT_MATTER_FLOAT_OPEN}");
                }
                let _ = writeln!(out, "#align(center)[*Abstract*]");
                if !s.abstract_text.is_empty() {
                    let _ = writeln!(
                        out,
                        "#[\n  #set par(first-line-indent: 0pt)\n  {}\n]",
                        typst_markup(&s.abstract_text)
                    );
                }
                if s.include_keywords && !s.keywords.is_empty() {
                    let _ = writeln!(out, "#h(0.5in)_Keywords:_ {}", typst_markup(&s.keywords));
                }
                if two_columns {
                    let _ = writeln!(out, "{FRONT_MATTER_FLOAT_CLOSE}");
                }
                let _ = writeln!(out, "#pagebreak()");
                let _ = writeln!(out);
            }
            "ieee" => {
                let _ = writeln!(
                    out,
                    "#text(size: 9pt, weight: \"bold\", style: \"italic\")[Abstract—]#text(size: 9pt, weight: \"bold\")[{}]",
                    typst_markup(&s.abstract_text)
                );
                if s.include_keywords && !s.keywords.is_empty() {
                    let _ = writeln!(
                        out,
                        "\n#text(size: 9pt, weight: \"bold\", style: \"italic\")[Index Terms—]#text(size: 9pt, weight: \"bold\")[{}]",
                        typst_markup(&s.keywords)
                    );
                }
                let _ = writeln!(out);
            }
            _ => {
                if two_columns {
                    let _ = writeln!(out, "{FRONT_MATTER_FLOAT_OPEN}");
                }
                let _ = writeln!(out, "#align(center)[*Abstract*]");
                if !s.abstract_text.is_empty() {
                    // Inset as a share of the text width, not a fixed inch. On A5 or
                    // Legal-with-wide-margins, an inch either side left the abstract in
                    // a column a few characters wide.
                    let _ = writeln!(out, "#block(inset: (x: 8%), width: 100%)[");
                    let _ = writeln!(out, "  {}", typst_markup(&s.abstract_text));
                    let _ = writeln!(out, "]");
                }
                if two_columns {
                    let _ = writeln!(out, "{FRONT_MATTER_FLOAT_CLOSE}");
                }
                let _ = writeln!(out);
            }
        }
    }

    // Keywords
    if s.include_keywords
        && !s.keywords.is_empty()
        && !(matches!(style_key, "apa" | "ieee") && s.include_abstract)
    {
        if two_columns {
            let _ = writeln!(
                out,
                "{FRONT_MATTER_FLOAT_OPEN}_Keywords:_ {}{FRONT_MATTER_FLOAT_CLOSE}",
                typst_markup(&s.keywords)
            );
        } else {
            let _ = writeln!(out, "_Keywords:_ {}", typst_markup(&s.keywords));
        }
        let _ = writeln!(out);
    }

    // Table of contents (always followed by a page break)
    if s.include_toc {
        let _ = writeln!(out, "#outline(depth: {})", s.toc_depth.clamp(1, 6));
        let _ = writeln!(out, "#pagebreak()");
        let _ = writeln!(out);
    }

    // Body
    match s.body_kind {
        BodyKind::Book => {
            let _ = writeln!(out, "// ── Chapters — Zerkalo uses this exact line to find where your chapters start. Leave it in place; everything below it is yours to edit freely.");
            let _ = writeln!(
                out,
                "// ── Chapters ────────────────────────────────────────────────────────"
            );
            let _ = writeln!(out);
            let _ = writeln!(out, "= Chapter One: The Beginning");
            let _ = writeln!(out);
            let _ = writeln!(out, "Start writing your opening chapter here...");
            let _ = writeln!(out);
            let _ = writeln!(out, "#pagebreak()");
            let _ = writeln!(out);
            let _ = writeln!(out, "= Chapter Two");
            let _ = writeln!(out);
            let _ = writeln!(out, "Continue here...");
            let _ = writeln!(out);
            let _ = writeln!(out, "#pagebreak()");
            let _ = writeln!(out);
            let _ = writeln!(
                out,
                "// ── Back matter ─────────────────────────────────────────────────────"
            );
            if let Some(ref line) = bib_line {
                let _ = writeln!(out, "{line}");
            } else {
                let _ = writeln!(
                    out,
                    "// Set your .bib file path in Settings > Extras, then regenerate."
                );
                let _ = writeln!(out, "// #bibliography(\"refs.bib\", style: \"{bib}\")");
            }
        }
        BodyKind::Academic => {
            let _ = writeln!(out, "// ── Document body — Zerkalo uses this exact line to find where your writing starts. Leave it in place; everything below it is yours to edit freely.");
            let _ = writeln!(
                out,
                "// ── Document body ───────────────────────────────────────────────────"
            );
            let _ = writeln!(out);
            if style_key == "apa" {
                if s.include_title_page {
                    let _ = writeln!(out, "#align(center)[#text(weight: \"bold\")[#doc-title]]");
                    let _ = writeln!(out);
                }
                let _ = writeln!(out, "Start writing here...");
            } else {
                let _ = writeln!(out, "= Introduction");
                let _ = writeln!(out);
                let _ = writeln!(out, "Start writing here...");
            }
            let _ = writeln!(out);
            let _ = writeln!(out, "#pagebreak()");
            let _ = writeln!(out);
            let _ = writeln!(
                out,
                "// ── Bibliography ────────────────────────────────────────────────────"
            );
            if let Some(ref line) = bib_line {
                let _ = writeln!(out, "{line}");
            } else {
                let _ = writeln!(
                    out,
                    "// Set your .bib file path in Settings > Extras, then regenerate."
                );
                let _ = writeln!(out, "// #bibliography(\"refs.bib\", style: \"{bib}\")");
            }
        }
        BodyKind::Letter => {
            let _ = writeln!(out, "// ── Document body — Zerkalo uses this exact line to find where your writing starts. Leave it in place; everything below it is yours to edit freely.");
            let _ = writeln!(
                out,
                "// ── Document body ───────────────────────────────────────────────────"
            );
            let _ = writeln!(out);
            let _ = writeln!(out, "Start writing your letter here...");
            let _ = writeln!(out);
            let _ = writeln!(out, "#v(2em)");
            let _ = writeln!(out, "Sincerely,");
            let _ = writeln!(out);
            let _ = writeln!(out, "#v(2.5em)");
            let _ = writeln!(out, "#doc-author");
            let _ = writeln!(out, "#if doc-affil != \"\" [\\ #doc-affil]");
        }
        BodyKind::Poetry => {
            let _ = writeln!(out, "// ── Document body — Zerkalo uses this exact line to find where your writing starts. Leave it in place; everything below it is yours to edit freely.");
            let _ = writeln!(
                out,
                "// ── Document body ───────────────────────────────────────────────────"
            );
            let _ = writeln!(out);
            let _ = write!(out, "{POETRY_STARTER_BODY}");
        }
        BodyKind::Verbatim => {
            let _ = writeln!(out, "// ── Document body — Zerkalo uses this exact line to find where your writing starts. Leave it in place; everything below it is yours to edit freely.");
            let _ = writeln!(
                out,
                "// ── Document body ───────────────────────────────────────────────────"
            );
            let _ = writeln!(out);
            let title = if s.title.trim().is_empty() {
                "Verbatim"
            } else {
                s.title.trim()
            };
            let body = VERBATIM_BODY
                .replace("@@TITLE@@", &field_str(title))
                .replace("@@UNIT@@", &field_str(&s.affiliation))
                .replace("@@AUTHOR@@", &field_str(&s.author))
                .replace("@@DATE@@", &field_str(&default_doc_date(s)));
            let _ = write!(out, "{body}");
        }
        BodyKind::Cv => { /* dispatched to generate_cv_template() above */ }
    }

    out
}

pub(crate) const SCRATCH_HELPER: &str = include_str!("../../../templates/scratch-helper.typ");
pub(crate) const REM_HELPER: &str = include_str!("../../../templates/rem-helper.typ");
pub(crate) const RUBRIC_HELPER: &str = include_str!("../../../templates/rubric-helper.typ");
pub(crate) const VERBATIM_HELPERS: &str = include_str!("../../../templates/verbatim-helpers.typ");
const VERBATIM_BODY: &str = include_str!("../../../templates/verbatim-body.typ");

pub(crate) const VERSEATILE_IMPORT: &str = "#import \"@preview/verseatile:0.2.2\": *";

pub(crate) const POETRY_STARTER_BODY: &str = "\
// Each line of a poem ends in a backslash; a blank line starts a new stanza.
// A third bracket sets per-line indents, e.g. #poem[Title][ ... ][0101].
#poem[Title of the Poem][
  First line of the first stanza \\
  Second line of the first stanza \\
  Third line of the first stanza

  First line of the second stanza \\
  Second line of the second stanza \\
  Third line of the second stanza
]
";

pub(crate) fn poetry_preset_key(preset: &str) -> &'static str {
    POETRY_PRESETS
        .iter()
        .find(|(_, k)| *k == preset)
        .map(|(_, k)| *k)
        .unwrap_or("classic")
}

// ── CV template generator ─────────────────────────────────────────────────────

// ── CV designs ────────────────────────────────────────────────────────────────
// The eight designs after the original four (see CV_STYLE_OPTIONS) keep their
// page setup, header and heading look in cv-helpers.typ, so a CV document only
// needs these hooks. They're constants because `upgrade_cv_preamble_for_designs`
// writes the very same lines into documents made before the designs existed.

/// Which helpers every CV document imports from the injected cv-helpers.typ.
pub(crate) const CV_HELPERS_IMPORT: &str = "#import \"cv-helpers.typ\": cv-section, cv-profile, cv-has-profile, cv-is-design, cv-design-page, cv-design-heading, cv-design-header, cv-design-summary, cv-design-columns";

/// Applies a design's page, fonts and footer; does nothing for the original four.
pub(crate) const CV_DESIGN_PAGE_RULE: &str = "#show: cv-design-page.with(CV_STYLE)";

/// First branch of `#let section(title, body) = {`, ahead of the original
/// styles' `if CV_STYLE == "sidebar" {` branch it continues.
pub(crate) const CV_SECTION_DESIGN_BRANCH: &str = "  if cv-is-design(CV_STYLE) {\n    cv-design-heading(CV_STYLE, title)\n  } else if CV_STYLE == \"sidebar\" {";

/// The personal-details line the designs' header reads, empty by default.
pub(crate) const CV_TAGLINE_DEFAULT: &str = "#let cv-tagline  = \"\"";

/// Opens the header: a design draws its own, the original styles follow.
pub(crate) const CV_DESIGN_HEADER_BRANCH: &str = "#if cv-is-design(CV_STYLE) {\n  cv-design-header(CV_STYLE, name: cv-name, email: cv-email, phone: cv-phone, location: cv-location, links: cv-links, tagline: cv-tagline)\n} else [";

/// The original first header branch, now inside the design branch's else.
pub(crate) const CV_MODERN_HEADER_OPEN: &str = "#if CV_STYLE == \"modern\" [";

/// Whether `style` is one of the cv-helpers.typ designs rather than one of
/// the original four styles.
pub(crate) fn is_cv_design(style: &str) -> bool {
    matches!(
        style,
        "ledger"
            | "timeline"
            | "folio"
            | "compact"
            | "margin"
            | "broadsheet"
            | "chancel"
            | "typescript"
    )
}

/// The shape of a CV style's document body. Styles in the same family share
/// one body, so switching between them only flips CV_STYLE; crossing families
/// regenerates the body (see `EditorPane::apply_cv_style` and
/// `apply_body_splice_reporting`).
pub fn cv_body_family(style: &str) -> &'static str {
    match style {
        "sidebar" => "sidebar",
        "folio" => "folio",
        "compact" => "compact",
        "chancel" => "chancel",
        _ => "flat",
    }
}

/// Brings a CV document made before the designs existed up to date, so it can
/// switch to one from the format bar: imports the design helpers, adds the
/// design branches to `#section` and the header, and defines `cv-tagline`.
/// Returns `None` when the preamble doesn't have the lines "New from Template"
/// wrote (edited by hand), rather than guessing.
pub(crate) fn upgrade_cv_preamble_for_designs(text: &str) -> Option<String> {
    if text.contains(CV_DESIGN_PAGE_RULE) {
        return Some(text.to_string());
    }
    let lines: Vec<&str> = text.lines().collect();
    let import_at = lines
        .iter()
        .position(|l| l.trim_start().starts_with("#import \"cv-helpers.typ\":"))?;
    let section_at = lines
        .iter()
        .position(|l| l.trim() == "#let section(title, body) = {")?;
    if lines.get(section_at + 1).map(|l| l.trim()) != Some("if CV_STYLE == \"sidebar\" {") {
        return None;
    }
    let header_at = lines
        .iter()
        .position(|l| l.trim() == CV_MODERN_HEADER_OPEN)?;
    let links_at = lines
        .iter()
        .position(|l| l.trim_start().starts_with("#let cv-links"))?;
    if !(import_at < section_at && links_at < header_at) {
        return None;
    }
    let has_tagline = lines
        .iter()
        .any(|l| l.trim_start().starts_with("#let cv-tagline"));

    // The original header is one `#if … [ … ] else if … [ … ] else [ … ]`
    // chain ending at the first column-0 `]` after it; the design branch
    // wraps it in an `else [ … ]`, so that `]` gets a partner.
    let header_end = (header_at + 1..lines.len()).find(|&i| lines[i] == "]")?;

    let mut out = String::with_capacity(text.len() + 1024);
    for (i, line) in lines.iter().enumerate() {
        if i == import_at {
            out.push_str(CV_HELPERS_IMPORT);
            out.push('\n');
            out.push_str(CV_DESIGN_PAGE_RULE);
        } else if i == section_at + 1 {
            out.push_str(CV_SECTION_DESIGN_BRANCH);
        } else if i == header_at {
            out.push_str(CV_DESIGN_HEADER_BRANCH);
            out.push('\n');
            out.push_str(line);
        } else if i == header_end {
            out.push_str(line);
            out.push_str("\n]");
        } else {
            out.push_str(line);
        }
        out.push('\n');
        if i == links_at && !has_tagline {
            out.push_str(CV_TAGLINE_DEFAULT);
            out.push('\n');
        }
    }
    if !text.ends_with('\n') {
        out.pop();
    }
    Some(out)
}

/// The format bar's CV style switch, as pure text: retags CV_STYLE and the
/// `@zerkalo-cv-style` marker, adds the design hooks to an older CV first
/// when switching to a design, and rebuilds the body when the two styles'
/// body families differ (see `cv_body_family`). `None` when an older CV's
/// preamble was edited so the hooks can't be added safely.
pub(crate) fn switch_cv_style_text(text: &str, style: &str) -> Option<String> {
    let text = if is_cv_design(style) {
        upgrade_cv_preamble_for_designs(text)?
    } else {
        text.to_string()
    };
    let retagged: String = text
        .lines()
        .map(|line| {
            let t = line.trim_start();
            if t.starts_with("#let CV_STYLE =") {
                format!("#let CV_STYLE = \"{style}\"")
            } else if t.starts_with("// @zerkalo-cv-style:") {
                format!("// @zerkalo-cv-style: {style}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let retagged = if text.ends_with('\n') {
        format!("{retagged}\n")
    } else {
        retagged
    };

    // Two-Column, Folio, Compact and Chancel each have a structurally
    // different body (a #grid split or a profile, written once at
    // document-creation time); every other style shares one flat body and
    // re-styles from it just by flipping CV_STYLE. Crossing between body
    // families needs the body itself rebuilt, or the old layout would stay in
    // place under the new style.
    let old_style = parse_cv_style(&text).unwrap_or_else(|| "modern".to_string());
    if cv_body_family(&old_style) == cv_body_family(style) {
        return Some(retagged);
    }
    Some(match retagged.find("// ── Document body") {
        Some(pos) => format!("{}{}", &retagged[..pos], generate_cv_body(style)),
        None => retagged,
    })
}

pub(crate) fn generate_cv_template(s: &TemplateSettings) -> String {
    // CV_STYLE_OPTIONS is index-aligned with style_idx (see its doc comment).
    let cv_style = CV_STYLE_OPTIONS
        .get(s.style_idx)
        .map(|(_, k, _)| *k)
        .unwrap_or("modern");
    // "custom" is a Zerkalo selector, not a Typst paper name — emitting it as
    // one gives "expected paper name", so it becomes explicit width/height
    // exactly as the academic generator does.
    let paper = PAPER_SIZES
        .get(s.paper_idx)
        .map(|(_, k)| *k)
        .unwrap_or("a4");
    let page_size = if paper == "custom" {
        format!(
            "width: {}, height: {}",
            user_length_or(&s.custom_paper_w, "mm", "210mm"),
            user_length_or(&s.custom_paper_h, "mm", "297mm"),
        )
    } else {
        format!("paper: \"{paper}\"")
    };
    let (margin_x, margin_y) = match s.margin_idx {
        1 => ("1.2cm".to_string(), "1.2cm".to_string()),
        2 => ("2.5cm".to_string(), "2.5cm".to_string()),
        5 => {
            let m = user_length_or(&s.custom_margin, "in", "1.5cm");
            (m.clone(), m)
        }
        _ => ("1.5cm".to_string(), "1.5cm".to_string()),
    };
    // "Linux Libertine" isn't an exact font-family match on any system (the
    // installed/embedded equivalent is named "Libertinus Serif"), so Typst
    // couldn't find it and silently fell back to whatever font its FontBook
    // picked for unknown families — often a mono font, never what was
    // intended. "Libertinus Serif" is embedded directly in the Typst
    // compiler (see typst-kit's `embed-fonts` feature), so it renders
    // correctly regardless of what fonts the host system has installed.
    let font = if s.font.trim().is_empty() || s.font == "Times New Roman" {
        "Libertinus Serif"
    } else {
        s.font.trim()
    };
    let font_size = user_length_or(&s.font_size, "pt", "10.5pt");
    let name = if s.author.is_empty() {
        "Your Name"
    } else {
        &s.author
    };
    // In CV mode the Metadata group's academic-paper rows are relabeled to
    // CV-relevant fields (see the cv_switch handler in TemplateDialog::new):
    // Subtitle -> Email, Course -> Phone, Affiliation -> Location, Professor -> Links.
    let email = if s.subtitle.is_empty() {
        "your@email.com"
    } else {
        &s.subtitle
    };
    let phone = if s.course.is_empty() {
        "+1 555 000 0000"
    } else {
        &s.course
    };
    let location = if s.affiliation.is_empty() {
        "City, Country"
    } else {
        &s.affiliation
    };
    let links = if s.professor.is_empty() {
        "github.com/handle"
    } else {
        &s.professor
    };

    let mut out = String::new();
    let _ = writeln!(out, "{TEMPLATE_BEGIN}");
    let _ = writeln!(out, "// Created with Zerkalo · CV / Résumé");
    let _ = writeln!(out, "// @zerkalo-style: cv");
    let _ = writeln!(out, "// @zerkalo-kind: cv");
    let _ = writeln!(out, "// @zerkalo-cv-style: {cv_style}");
    let _ = writeln!(out, "// @zerkalo-version: {}", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "#set page({page_size}, margin: (x: {margin_x}, y: {margin_y}))"
    );
    let _ = writeln!(
        out,
        "#set text(font: \"{font}\", size: {font_size}, lang: \"en\")",
        font = typst_str(font)
    );
    let _ = writeln!(out, "#set par(spacing: 0.55em, leading: 0.65em)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "// Change CV_STYLE to switch theme: \"modern\" | \"academic\" | \"classic\" | \"sidebar\""
    );
    let _ = writeln!(
        out,
        "// or a design: \"ledger\" | \"timeline\" | \"folio\" | \"compact\" | \"margin\" | \"broadsheet\" | \"chancel\" | \"typescript\""
    );
    let _ = writeln!(out, "#let CV_STYLE = \"{cv_style}\"");
    let _ = writeln!(out);

    // ── Colour palette (derived from CV_STYLE at compile time) ───────────────
    let _ = writeln!(
        out,
        "// ── Colour palette ──────────────────────────────────────────────────────"
    );
    let _ = writeln!(
        out,
        "#let cv-accent = if CV_STYLE == \"modern\" {{ rgb(\"#2a5298\") }} else {{ black }}"
    );
    let _ = writeln!(
        out,
        "#let cv-muted  = if CV_STYLE == \"modern\" {{ rgb(\"#555555\") }} else {{ luma(90) }}"
    );
    let _ = writeln!(
        out,
        "#let cv-dim    = if CV_STYLE == \"modern\" {{ rgb(\"#888888\") }} else {{ luma(130) }}"
    );
    let _ = writeln!(out);

    // ── Skrizhal CV data ──────────────────────────────────────────────────────
    // #cv-section pulls entries from your Skrizhal CV-element file (see
    // Settings → Extras → CV Elements) and formats them for CV_STYLE above —
    // no need to hand-write each job/degree/award as Typst source.
    let _ = writeln!(
        out,
        "// ── Skrizhal CV data ─────────────────────────────────────────────────────"
    );
    let _ = writeln!(out, "{CV_HELPERS_IMPORT}");
    let _ = writeln!(
        out,
        "// Designs (Ledger, Timeline, …) bring their own page, fonts and footer:"
    );
    let _ = writeln!(out, "{CV_DESIGN_PAGE_RULE}");
    let _ = writeln!(out);

    // ── Helper functions ─────────────────────────────────────────────────────
    let _ = writeln!(
        out,
        "// ── Layout helpers ───────────────────────────────────────────────────────"
    );
    let _ = writeln!(out);

    // #section — sidebar style uses a plain native heading (no rule, no manual
    // spacing) to match a hand-written CV's `== Heading` exactly.
    let _ = writeln!(out, "#let section(title, body) = {{");
    let _ = writeln!(out, "{CV_SECTION_DESIGN_BRANCH}");
    let _ = writeln!(out, "    heading(level: 2)[#title]");
    let _ = writeln!(out, "  }} else {{");
    let _ = writeln!(out, "    v(0.9em)");
    let _ = writeln!(out, "    if CV_STYLE == \"modern\" [");
    let _ = writeln!(out, "      #grid(columns: (4pt, 1fr), gutter: 0.45em,");
    let _ = writeln!(
        out,
        "        box(height: 0.9em, fill: cv-accent, radius: 1pt),"
    );
    let _ = writeln!(out, "        text(weight: \"bold\", size: 9.5pt, fill: cv-accent, tracking: 1pt)[#upper(title)],");
    let _ = writeln!(out, "      )");
    let _ = writeln!(out, "      #v(-0.5em)");
    let _ = writeln!(out, "      #line(length: 100%, stroke: 0.4pt + cv-accent)");
    let _ = writeln!(out, "    ] else if CV_STYLE == \"academic\" [");
    let _ = writeln!(
        out,
        "      #text(weight: \"bold\", size: 10pt)[#smallcaps(upper(title))]"
    );
    let _ = writeln!(out, "      #v(-0.45em)");
    let _ = writeln!(out, "      #line(length: 100%, stroke: 1pt)");
    let _ = writeln!(out, "    ] else [");
    let _ = writeln!(
        out,
        "      #text(weight: \"bold\", style: \"italic\")[#title]"
    );
    let _ = writeln!(out, "      #v(-0.4em)");
    let _ = writeln!(out, "      #line(length: 100%, stroke: 0.5pt)");
    let _ = writeln!(out, "    ]");
    let _ = writeln!(out, "    v(0.4em)");
    let _ = writeln!(out, "  }}");
    let _ = writeln!(out, "  body");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);

    // #mylink — clickable link, underlined; sidebar uses a plain blue to match a
    // hand-written CV's link colour, other styles pick up the CV's own accent.
    let _ = writeln!(out, "#let mylink(url, label) = link(url)[#underline(text(fill: if CV_STYLE == \"sidebar\" {{ blue }} else {{ cv-accent }}, label))]");
    let _ = writeln!(out);

    // #taglist — plain list with no category label (Interests, etc., that
    // aren't backed by a Skrizhal category); sidebar renders real bullet
    // points, other styles a single dot-joined line.
    let _ = writeln!(out, "#let taglist(items) = {{");
    let _ = writeln!(out, "  if CV_STYLE == \"sidebar\" {{");
    let _ = writeln!(out, "    list(..items.map(item => [#item]))");
    let _ = writeln!(out, "  }} else {{");
    let _ = writeln!(out, "    text(fill: cv-muted)[#items.join(\"  ·  \")]");
    let _ = writeln!(out, "    v(0.15em)");
    let _ = writeln!(out, "  }}");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);

    let _ = writeln!(out, "{SCRATCH_HELPER}");
    let _ = writeln!(out, "{REM_HELPER}");
    let _ = writeln!(out, "{TEMPLATE_END}");
    let _ = writeln!(out);

    // ── Personal details + styled header ────────────────────────────────────
    let _ = writeln!(
        out,
        "// ── Personal details ─────────────────────────────────────────────────"
    );
    let _ = writeln!(out, "#let cv-name     = \"{}\"", typst_str(name));
    let _ = writeln!(out, "#let cv-email    = \"{}\"", typst_str(email));
    let _ = writeln!(out, "#let cv-phone    = \"{}\"", typst_str(phone));
    let _ = writeln!(out, "#let cv-location = \"{}\"", typst_str(location));
    let _ = writeln!(out, "#let cv-links    = \"{}\"", typst_str(links));
    let _ = writeln!(
        out,
        "// A short line under your name, e.g. your role (shown by the designs)"
    );
    let _ = writeln!(out, "{CV_TAGLINE_DEFAULT}");
    let _ = writeln!(out);

    // Designs draw their own header (cv-helpers.typ's cv-design-header).
    let _ = writeln!(out, "{CV_DESIGN_HEADER_BRANCH}");
    // Modern header: large tracked name, accent-colored contact row, thick rule
    let _ = writeln!(out, "{CV_MODERN_HEADER_OPEN}");
    let _ = writeln!(out, "  #align(center)[");
    let _ = writeln!(
        out,
        "    #text(size: 26pt, weight: \"bold\", tracking: 1pt)[#cv-name]"
    );
    let _ = writeln!(out, "    #v(0.35em)");
    let _ = writeln!(out, "    #text(size: 9.5pt, fill: cv-accent)[");
    let _ = writeln!(out, "      #cv-email #h(0.5em)·#h(0.5em) #cv-phone #h(0.5em)·#h(0.5em) #cv-location #h(0.5em)·#h(0.5em) #cv-links");
    let _ = writeln!(out, "    ]");
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "  #v(0.55em)");
    let _ = writeln!(out, "  #line(length: 100%, stroke: 1.5pt + cv-accent)");
    // Academic header: smallcaps name, two-line contact, 1pt rule
    let _ = writeln!(out, "] else if CV_STYLE == \"academic\" [");
    let _ = writeln!(out, "  #align(center)[");
    let _ = writeln!(
        out,
        "    #text(size: 22pt, weight: \"bold\")[#smallcaps(cv-name)]"
    );
    let _ = writeln!(out, "    #v(0.3em)");
    let _ = writeln!(out, "    #text(size: 9.5pt)[#cv-email · #cv-phone]");
    let _ = writeln!(out, "    \\");
    let _ = writeln!(out, "    #text(size: 9.5pt)[#cv-location · #cv-links]");
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "  #v(0.45em)");
    let _ = writeln!(out, "  #line(length: 100%, stroke: 1pt)");
    // Sidebar header: matches a plain hand-written CV — 20pt name, tight gap,
    // location-first contact line in the default ink colour, one thin rule after.
    let _ = writeln!(out, "] else if CV_STYLE == \"sidebar\" [");
    let _ = writeln!(out, "  #align(center)[");
    let _ = writeln!(out, "    #text(size: 20pt, weight: \"bold\")[#cv-name]");
    let _ = writeln!(out, "    #v(21pt)");
    let _ = writeln!(out, "    #cv-location · #mylink(\"mailto:\" + cv-email, cv-email) · #cv-phone · #mylink(\"https://\" + cv-links, cv-links)");
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "  #v(10pt)");
    let _ = writeln!(out, "  #line(length: 100%)");
    let _ = writeln!(out, "  #v(5pt)");
    // Classic header: centered name, muted contact, thin rule
    let _ = writeln!(out, "] else [");
    let _ = writeln!(out, "  #align(center)[");
    let _ = writeln!(out, "    #text(size: 22pt, weight: \"bold\")[#cv-name]");
    let _ = writeln!(out, "    #v(0.25em)");
    let _ = writeln!(
        out,
        "    #text(size: 9.5pt, fill: cv-muted)[#cv-email · #cv-phone · #cv-location · #cv-links]"
    );
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "  #v(0.4em)");
    let _ = writeln!(out, "  #line(length: 100%, stroke: 0.5pt)");
    let _ = writeln!(out, "]");
    // Closes CV_DESIGN_HEADER_BRANCH's `else [`.
    let _ = writeln!(out, "]");
    let _ = writeln!(out);
    out.push_str(&generate_cv_body(cv_style));
    out
}

/// The document body for a CV, dispatched purely on `cv_style` — no personal
/// details or page setup, so it can be regenerated on its own when the user
/// switches CV style on an existing document (see `EditorPane::apply_cv_style`)
/// without touching the preamble. "sidebar" (Two-Column) is the only style
/// with a structurally different, columnar body; the others share one flat,
/// single-column body and only differ in the (already CV_STYLE-conditional,
/// no regeneration needed) header colors/fonts above this point.
pub fn generate_cv_body(cv_style: &str) -> String {
    let mut out = String::new();
    let family = cv_body_family(cv_style);
    if family == "flat" {
        let _ = writeln!(out, "#v(0.6em)");
        let _ = writeln!(out);
    }

    // ── Document body ────────────────────────────────────────────────────────
    let _ = writeln!(
        out,
        "// ── Document body ─────────────────────────────────────────────────────"
    );
    let _ = writeln!(out);

    match family {
        "sidebar" => return generate_cv_sidebar_body(out),
        "folio" => return generate_cv_folio_body(out),
        "compact" => return generate_cv_compact_body(out),
        "chancel" => return generate_cv_chancel_body(out),
        _ => {}
    }

    let _ = writeln!(out, "// Toggle optional sections per application");
    let _ = writeln!(out, "#let show-presentations = true");
    let _ = writeln!(out, "#let show-extracurricular = true");
    let _ = writeln!(out);
    if is_cv_design(cv_style) {
        let _ = writeln!(
            out,
            "// A short summary under your name. Leave it empty to hide it."
        );
        let _ = writeln!(out, "#let cv-summary = \"\"");
        let _ = writeln!(out, "#cv-design-summary(CV_STYLE, cv-summary)");
        let _ = writeln!(out);
    }
    let _ = writeln!(out, "#section(\"Experience\")[");
    let _ = writeln!(
        out,
        "  #cv-section(category: (\"Employment\", \"Ministry Position\"), style: CV_STYLE)"
    );
    let _ = writeln!(out, "]");
    let _ = writeln!(out);
    let _ = writeln!(out, "#section(\"Education\")[");
    let _ = writeln!(
        out,
        "  #cv-section(category: \"Education\", style: CV_STYLE)"
    );
    let _ = writeln!(out, "]");
    let _ = writeln!(out);
    // Designs show each language's level, so the section says what it holds.
    let skills = if is_cv_design(cv_style) {
        "Languages"
    } else {
        "Skills"
    };
    let _ = writeln!(out, "#section(\"{skills}\")[");
    let _ = writeln!(
        out,
        "  #cv-section(category: \"Language Skill\", style: CV_STYLE, mode: \"tags\")"
    );
    let _ = writeln!(out, "]");
    let _ = writeln!(out);
    let _ = writeln!(out, "#section(\"Awards & Honours\")[");
    let _ = writeln!(
        out,
        "  #cv-section(category: (\"Award\", \"Certification\"), style: CV_STYLE)"
    );
    let _ = writeln!(out, "]");
    let _ = writeln!(out);
    let _ = writeln!(out, "#if show-presentations [");
    let _ = writeln!(out, "  #section(\"Presentations & Publications\")[");
    let _ = writeln!(
        out,
        "    #cv-section(category: (\"Publication\", \"Presentation\"), style: CV_STYLE)"
    );
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "]");
    let _ = writeln!(out);
    let _ = writeln!(out, "#if show-extracurricular [");
    let _ = writeln!(out, "  #section(\"Extracurricular\")[");
    let _ = writeln!(out, "    #cv-section(category: (\"Service\", \"Committee Appointment\", \"Volunteer\", \"Project\"), style: CV_STYLE)");
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "]");

    out
}

// ── CV: two-column sidebar layout ─────────────────────────────────────────────
// A distinct body shape from the single-column styles above: sidebar (education,
// skills, interests, awards) beside a main column (experience, presentations,
// extracurricular). Reuses the same #section/#taglist helpers and #cv-section
// import already written into the TEMPLATE block, so switching CV_STYLE
// afterwards still recolors it correctly.
pub(crate) fn generate_cv_sidebar_body(mut out: String) -> String {
    let _ = writeln!(out, "// Toggle optional sections per application");
    let _ = writeln!(out, "#let show-presentations = true");
    let _ = writeln!(out, "#let show-extracurricular = true");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "// A brief professional summary, full-width above the two columns"
    );
    let _ = writeln!(out, "#let cv-summary = \"A brief 2\u{2013}3 sentence professional summary goes here \u{2014} your background, key strengths, and what you're looking for next.\"");
    let _ = writeln!(out);
    let _ = writeln!(out, "#section(\"Profile\")[");
    let _ = writeln!(out, "  #cv-summary");
    let _ = writeln!(out, "]");
    let _ = writeln!(out);
    let _ = writeln!(out, "#grid(");
    let _ = writeln!(out, "  columns: (1fr, 2fr),");
    let _ = writeln!(out, "  gutter: 24pt,");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "  // ── Left: sidebar ──────────────────────────────────────────────────"
    );
    let _ = writeln!(out, "  [");
    let _ = writeln!(out, "    #section(\"Education\")[");
    let _ = writeln!(
        out,
        "      #cv-section(category: \"Education\", style: CV_STYLE)"
    );
    let _ = writeln!(out, "    ]");
    let _ = writeln!(out);
    let _ = writeln!(out, "    #section(\"Skills\")[");
    let _ = writeln!(
        out,
        "      #cv-section(category: \"Language Skill\", style: CV_STYLE, mode: \"tags\")"
    );
    let _ = writeln!(out, "    ]");
    let _ = writeln!(out);
    let _ = writeln!(out, "    #section(\"Interests\")[");
    let _ = writeln!(
        out,
        "      #taglist((\"Interest one\", \"Interest two\", \"Interest three\"))"
    );
    let _ = writeln!(out, "    ]");
    let _ = writeln!(out);
    let _ = writeln!(out, "    #section(\"Awards\")[");
    let _ = writeln!(
        out,
        "      #cv-section(category: (\"Award\", \"Certification\"), style: CV_STYLE)"
    );
    let _ = writeln!(out, "    ]");
    let _ = writeln!(out, "  ],");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "  // ── Right: main column ─────────────────────────────────────────────"
    );
    let _ = writeln!(out, "  [");
    let _ = writeln!(out, "    #section(\"Experience\")[");
    let _ = writeln!(
        out,
        "      #cv-section(category: (\"Employment\", \"Ministry Position\"), style: CV_STYLE)"
    );
    let _ = writeln!(out, "    ]");
    let _ = writeln!(out);
    let _ = writeln!(out, "    #if show-presentations [");
    let _ = writeln!(out, "      #section(\"Presentations & Publications\")[");
    let _ = writeln!(
        out,
        "        #cv-section(category: (\"Publication\", \"Presentation\"), style: CV_STYLE)"
    );
    let _ = writeln!(out, "      ]");
    let _ = writeln!(out, "    ]");
    let _ = writeln!(out);
    let _ = writeln!(out, "    #if show-extracurricular [");
    let _ = writeln!(out, "      #section(\"Extracurricular\")[");
    let _ = writeln!(out, "        #cv-section(category: (\"Service\", \"Committee Appointment\", \"Volunteer\", \"Project\"), style: CV_STYLE)");
    let _ = writeln!(out, "      ]");
    let _ = writeln!(out, "    ]");
    let _ = writeln!(out, "  ],");
    let _ = writeln!(out, ")");

    out
}

// ── CV: design bodies ─────────────────────────────────────────────────────────
// Folio, Compact and Chancel each lay the page out differently enough to need
// their own body; the other designs share the flat body above. All of them
// still use #section and #cv-section, so the entries come from Skrizhal.

fn write_lines(out: &mut String, lines: &[&str]) {
    for line in lines {
        let _ = writeln!(out, "{line}");
    }
}

/// Folio: sidebar (name, contact, education, languages, recognition) beside
/// a main column.
pub(crate) fn generate_cv_folio_body(mut out: String) -> String {
    write_lines(
        &mut out,
        &[
            "// Toggle optional sections per application",
            "#let show-presentations = true",
            "#let show-extracurricular = true",
            "",
            "// A brief profile at the top of the main column. Leave it empty to hide it.",
            "#let cv-summary = \"A brief 2\u{2013}3 sentence summary goes here \u{2014} your background, key strengths, and what you're looking for next.\"",
            "",
            "#cv-design-columns(CV_STYLE,",
            "  // ── Sidebar ────────────────────────────────────────────────────────",
            "  [",
            "    #cv-design-header(CV_STYLE, name: cv-name, email: cv-email, phone: cv-phone, location: cv-location, links: cv-links, tagline: cv-tagline, side: true)",
            "    #section(\"Education\")[",
            "      #cv-section(category: \"Education\", style: CV_STYLE)",
            "    ]",
            "    #section(\"Languages\")[",
            "      #cv-section(category: \"Language Skill\", style: CV_STYLE, mode: \"tags\")",
            "    ]",
            "    #section(\"Recognition\")[",
            "      #cv-section(category: (\"Award\", \"Certification\"), style: CV_STYLE)",
            "    ]",
            "  ],",
            "  // ── Main column ────────────────────────────────────────────────────",
            "  [",
            "    #if cv-summary != \"\" [",
            "      #section(\"Profile\")[#cv-summary]",
            "    ]",
            "    #section(\"Experience\")[",
            "      #cv-section(category: (\"Employment\", \"Ministry Position\"), style: CV_STYLE)",
            "    ]",
            "    #if show-presentations [",
            "      #section(\"Writing & Speaking\")[",
            "        #cv-section(category: (\"Publication\", \"Presentation\"), style: CV_STYLE)",
            "      ]",
            "    ]",
            "    #if show-extracurricular [",
            "      #section(\"Service & Community\")[",
            "        #cv-section(category: (\"Service\", \"Committee Appointment\", \"Volunteer\", \"Project\"), style: CV_STYLE)",
            "      ]",
            "    ]",
            "  ],",
            ")",
        ],
    );
    out
}

/// Compact: one dense page, short sections side by side.
pub(crate) fn generate_cv_compact_body(mut out: String) -> String {
    write_lines(
        &mut out,
        &[
            "// Toggle optional sections per application",
            "#let show-presentations = true",
            "#let show-extracurricular = true",
            "",
            "// A short summary under your name. Leave it empty to hide it.",
            "#let cv-summary = \"\"",
            "#cv-design-summary(CV_STYLE, cv-summary)",
            "",
            "#section(\"Experience\")[",
            "  #cv-section(category: (\"Employment\", \"Ministry Position\"), style: CV_STYLE)",
            "]",
            "",
            "#section(\"Education\")[",
            "  #cv-section(category: \"Education\", style: CV_STYLE)",
            "]",
            "",
            "#grid(columns: (1fr, 1fr), column-gutter: 1.2em,",
            "  [",
            "    #if show-presentations [",
            "      #section(\"Writing & Speaking\")[",
            "        #cv-section(category: (\"Publication\", \"Presentation\"), style: CV_STYLE)",
            "      ]",
            "    ]",
            "  ],",
            "  [",
            "    #if show-extracurricular [",
            "      #section(\"Service\")[",
            "        #cv-section(category: (\"Service\", \"Committee Appointment\", \"Volunteer\", \"Project\"), style: CV_STYLE)",
            "      ]",
            "    ]",
            "  ],",
            ")",
            "",
            "#grid(columns: (1fr, 1fr), column-gutter: 1.2em,",
            "  [",
            "    #section(\"Awards & Honours\")[",
            "      #cv-section(category: (\"Award\", \"Certification\"), style: CV_STYLE)",
            "    ]",
            "  ],",
            "  [",
            "    #section(\"Languages\")[",
            "      #cv-section(category: \"Language Skill\", style: CV_STYLE, mode: \"tags\")",
            "    ]",
            "  ],",
            ")",
        ],
    );
    out
}

/// Chancel: a statement of call, then a Skrizhal profile when the CV file has
/// the one named in CV_PROFILE, or fixed ministry sections when it doesn't.
pub(crate) fn generate_cv_chancel_body(mut out: String) -> String {
    write_lines(
        &mut out,
        &[
            "// Toggle optional sections per application (used when no profile is set)",
            "#let show-presentations = true",
            "#let show-extracurricular = true",
            "",
            "// Your statement of call. Leave it empty to hide it.",
            "#let cv-call = \"A few sentences on your sense of call \u{2014} what draws you to ministry and what you hope to offer.\"",
            "#if cv-call != \"\" [",
            "  #section(\"Statement of Call\")[#cv-design-summary(CV_STYLE, cv-call)]",
            "]",
            "",
            "// Lay the CV out from a Skrizhal profile (made in Skrizhal's CV Profiles",
            "// dialog). Set to \"\" to always use the sections below.",
            "#let CV_PROFILE = \"ministry\"",
            "",
            "#if cv-has-profile(CV_PROFILE) {",
            "  cv-profile(CV_PROFILE, style: CV_STYLE)",
            "} else [",
            "  #section(\"Ministry Experience\")[",
            "    #cv-section(category: \"Ministry Position\", style: CV_STYLE)",
            "  ]",
            "  #section(\"Education\")[",
            "    #cv-section(category: \"Education\", style: CV_STYLE)",
            "  ]",
            "  #section(\"Leadership in Community\")[",
            "    #cv-section(category: (\"Employment\", \"Volunteer\", \"Project\"), style: CV_STYLE)",
            "  ]",
            "  #if show-extracurricular [",
            "    #section(\"Service to the Church\")[",
            "      #cv-section(category: (\"Service\", \"Committee Appointment\"), style: CV_STYLE)",
            "    ]",
            "  ]",
            "  #if show-presentations [",
            "    #section(\"Writing & Speaking\")[",
            "      #cv-section(category: (\"Publication\", \"Presentation\"), style: CV_STYLE)",
            "    ]",
            "  ]",
            "  #section(\"Training & Recognition\")[",
            "    #cv-section(category: (\"Certification\", \"Award\"), style: CV_STYLE)",
            "  ]",
            "  #section(\"Languages\")[",
            "    #cv-section(category: \"Language Skill\", style: CV_STYLE, mode: \"tags\")",
            "  ]",
            "]",
        ],
    );
    out
}

/// The running-header block (see `header_block`) references `#doc-title`/
/// `#doc-author`/etc., which otherwise only exist inside the title-page or
/// letterhead blocks — so with the title page off and no letterhead, a
/// chosen running header was silently dropped: `header_block` was never
/// even called, since it only lived inside `generate_title_page`/
/// `generate_letter_header`. That also broke round-tripping for every
/// metadata field, not just the header — `parse_meta` and
/// `parse_header_style` both scan the whole document for exact text those
/// two functions emit, and nothing was ever written for either to find, so
/// Title/Author/Affiliation/etc. *and* the header style all read back as
/// blank/"None" every time the dialog reopened.
///
/// Skipped only when there's truly nothing to preserve: no header chosen
/// *and* every metadata field is blank. Originally this skipped whenever no
/// header was chosen, full stop — but a document can have real title/author
/// typed in at creation with the header left "None", and since these `#let`
/// bindings are the *only* place that metadata is ever written when there's
/// no title page either, skipping them silently discarded it. The document
/// then had no way to recover its own title/author the next time the dialog
/// opened (`parse_meta` had nothing to find), and turning the header on
/// later rendered it with blank/"Untitled" text instead of the real values.
/// Gives the PDF its title and author, which readers show in place of the file
/// name and which an accessible (PDF/UA) export requires.
/// Opens a full-width float for front matter in a two-column document.
pub(crate) const FRONT_MATTER_FLOAT_OPEN: &str =
    "#place(top, scope: \"parent\", float: true, clearance: 1.2em, block(width: 100%)[";
/// Closes [`FRONT_MATTER_FLOAT_OPEN`].
pub(crate) const FRONT_MATTER_FLOAT_CLOSE: &str = "])";

/// The layout a template is generated with: the settings' own, except that
/// IEEE is always set in two columns.
pub(crate) fn effective_layout(style_key: &str, s: &TemplateSettings) -> LayoutOptions {
    let mut layout = s.layout.clone();
    if style_key == "ieee" && layout.columns < 2 {
        layout.columns = 2;
    }
    layout
}

pub(crate) const DOCUMENT_METADATA: &str =
    "#set document(title: doc-title, author: if doc-author == \"\" { () } else { doc-author })";

pub(crate) fn generate_header_only(s: &TemplateSettings) -> String {
    let mut out = String::new();
    let has_metadata = !s.title.is_empty()
        || !s.subtitle.is_empty()
        || !s.author.is_empty()
        || !s.affiliation.is_empty()
        || !s.course.is_empty()
        || !s.professor.is_empty();
    if s.header_style == 0 && !has_metadata {
        return out;
    }
    let _ = writeln!(
        out,
        "#let doc-title = \"{}\"",
        field_str(if s.title.is_empty() {
            "Untitled"
        } else {
            &s.title
        })
    );
    let _ = writeln!(out, "#let doc-subtitle = \"{}\"", field_str(&s.subtitle));
    let _ = writeln!(out, "#let doc-author = \"{}\"", field_str(&s.author));
    let _ = writeln!(out, "#let doc-affil = \"{}\"", field_str(&s.affiliation));
    let _ = writeln!(out, "#let doc-course = \"{}\"", field_str(&s.course));
    let _ = writeln!(out, "#let doc-professor = \"{}\"", field_str(&s.professor));
    let date_val = default_doc_date(s);
    let _ = writeln!(out, "#let doc-date = \"{}\"", field_str(&date_val));
    let _ = writeln!(out, "{DOCUMENT_METADATA}");
    if let Some(hdr) = style_header_block(s) {
        let _ = writeln!(out, "{hdr}");
    }
    let _ = writeln!(out);
    out
}

pub(crate) fn generate_title_page(style_key: &str, s: &TemplateSettings) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "// ── Title block ─────────────────────────────────────────────────────"
    );

    // Live metadata variables — editing these directly updates the rendered title page.
    let _ = writeln!(out, "// Edit these variables to update the title page:");
    let _ = writeln!(
        out,
        "#let doc-title = \"{}\"",
        field_str(if s.title.is_empty() {
            "Untitled"
        } else {
            &s.title
        })
    );
    let _ = writeln!(out, "#let doc-subtitle = \"{}\"", field_str(&s.subtitle));
    let _ = writeln!(out, "#let doc-author = \"{}\"", field_str(&s.author));
    let _ = writeln!(out, "#let doc-affil = \"{}\"", field_str(&s.affiliation));
    let _ = writeln!(out, "#let doc-course = \"{}\"", field_str(&s.course));
    let _ = writeln!(out, "#let doc-professor = \"{}\"", field_str(&s.professor));
    let date_val = default_doc_date(s);
    let _ = writeln!(out, "#let doc-date = \"{}\"", field_str(&date_val));
    let _ = writeln!(out, "{DOCUMENT_METADATA}");
    if let Some(hdr) = style_header_block(s) {
        let _ = writeln!(out, "{hdr}");
    }
    let _ = writeln!(out);

    match style_key {
        // MLA: no separate title page — left-aligned header block then centred title
        "mla" => {
            let two_columns = effective_layout(style_key, s).columns > 1;
            if two_columns {
                let _ = writeln!(out, "{FRONT_MATTER_FLOAT_OPEN}");
            }
            // The un-indented heading block is scoped inside its own content
            // block. As a bare top-level `#set` it turned off first-line
            // indentation for the entire document — MLA's own requirement is a
            // half-inch indent on every body paragraph, so the one style that
            // most insists on indentation was the only one generated without it.
            let _ = writeln!(out, "#block[");
            let _ = writeln!(out, "  #set par(first-line-indent: 0pt)");
            let _ = writeln!(out, "  #if doc-author != \"\" [#doc-author \\ ]");
            let _ = writeln!(out, "  #if doc-affil != \"\" [#doc-affil \\ ]");
            let _ = writeln!(out, "  #if doc-course != \"\" [#doc-course \\ ]");
            let _ = writeln!(out, "  #if doc-professor != \"\" [#doc-professor \\ ]");
            let _ = writeln!(out, "  #if doc-date != \"\" [#doc-date]");
            let _ = writeln!(out, "]");
            let _ = writeln!(out);
            let _ = writeln!(out, "#block(width: 100%)[");
            let _ = writeln!(out, "  #set par(first-line-indent: 0pt)");
            let _ = writeln!(out, "  #align(center)[#doc-title]");
            let _ = writeln!(out, "  #if doc-subtitle != \"\" [#align(center)[#text(style: \"italic\")[#doc-subtitle]]]");
            let _ = writeln!(out, "]");
            if two_columns {
                let _ = writeln!(out, "{FRONT_MATTER_FLOAT_CLOSE}");
            }
            let _ = writeln!(out);
        }
        // IEEE: no title page — the title block spans both columns above the text
        "ieee" => {
            let _ = writeln!(
                out,
                "#place(top + center, scope: \"parent\", float: true, clearance: 1.5em)["
            );
            let _ = writeln!(out, "  #set par(first-line-indent: 0pt, justify: false)");
            let _ = writeln!(out, "  #text(size: 24pt)[#doc-title]");
            let _ = writeln!(out, "  #if doc-subtitle != \"\" [\\ #text(size: 14pt, style: \"italic\")[#doc-subtitle]]");
            let _ = writeln!(
                out,
                "  #if doc-author != \"\" [#v(0.6em) #text(size: 11pt)[#doc-author]]"
            );
            let _ = writeln!(
                out,
                "  #if doc-affil != \"\" [\\ #text(size: 10pt, style: \"italic\")[#doc-affil]]"
            );
            let _ = writeln!(out, "]");
            let _ = writeln!(out);
        }
        // APA student title page (APA 7 §2.3): no running head, bold title a few
        // lines down, then author, affiliation, course, instructor and date.
        // ASA and Harvard share the layout; neither prescribes one of its own.
        "apa" | "asa" | "harvard" => {
            // A float across the page, so the title page stays whole when the
            // document is set in two columns; on one column it looks the same.
            let _ = writeln!(out, "#place(top + center, scope: \"parent\", float: true)[");
            let _ = writeln!(out, "  #set align(center)");
            let _ = writeln!(out, "  #set par(first-line-indent: 0pt)");
            let _ = writeln!(out, "  #v(1.5in)");
            let _ = writeln!(out, "  #text(weight: \"bold\")[#doc-title]");
            let _ = writeln!(
                out,
                "  #if doc-subtitle != \"\" [\\ #text(style: \"italic\")[#doc-subtitle]]"
            );
            let _ = writeln!(out, "  #v(1em)");
            let _ = writeln!(out, "  #if doc-author != \"\" [#doc-author]");
            let _ = writeln!(out, "  #if doc-affil != \"\" [\\ #doc-affil]");
            let _ = writeln!(out, "  #if doc-course != \"\" [\\ #doc-course]");
            let _ = writeln!(out, "  #if doc-professor != \"\" [\\ #doc-professor]");
            let _ = writeln!(out, "  #if doc-date != \"\" [\\ #doc-date]");
            let _ = writeln!(out, "]");
            let _ = writeln!(out);
            let _ = writeln!(out, "#pagebreak()");
            let _ = writeln!(out);
        }
        // SBL Student Supplement §2.8: everything in capitals, centred, about two
        // inches between elements.
        "sbl" => {
            // columns: 1 keeps a title page whole in a two-column document.
            let _ = writeln!(
                out,
                "#page(header: none, footer: none, numbering: none, columns: 1)["
            );
            let _ = writeln!(out, "  #set align(center)");
            let _ = writeln!(out, "  #set par(first-line-indent: 0pt)");
            let _ = writeln!(out, "  #v(1in)");
            let _ = writeln!(out, "  #if doc-affil != \"\" [#upper[#doc-affil]]");
            let _ = writeln!(out, "  #v(1fr)");
            let _ = writeln!(out, "  #upper[#doc-title]");
            let _ = writeln!(out, "  #if doc-subtitle != \"\" [\\ #upper[#doc-subtitle]]");
            let _ = writeln!(out, "  #v(1fr)");
            let _ = writeln!(out, "  #if doc-professor != \"\" [#upper[Submitted to #doc-professor] \\ ]#upper[in partial fulfillment of]");
            let _ = writeln!(out, "  #if doc-course != \"\" [\\ #upper[#doc-course]]");
            let _ = writeln!(out, "  #v(1fr)");
            let _ = writeln!(out, "  BY \\ #upper[#doc-author]");
            let _ = writeln!(out, "  #v(1fr)");
            let _ = writeln!(out, "  #if doc-date != \"\" [#upper[#doc-date]]");
            let _ = writeln!(out, "]");
            let _ = writeln!(out);
            let _ = writeln!(out, "#counter(page).update(1)");
            let _ = writeln!(out, "#pagebreak()");
            let _ = writeln!(out);
        }
        // GOST R 7.0-5: structured cover page
        "gost-r-705" => {
            // columns: 1 keeps a title page whole in a two-column document.
            let _ = writeln!(
                out,
                "#page(header: none, footer: none, numbering: none, columns: 1)["
            );
            let _ = writeln!(out, "  #set align(center)");
            let _ = writeln!(
                out,
                "  #if doc-affil != \"\" [#text(size: 14pt)[#upper[#doc-affil]] #v(1em)]"
            );
            let _ = writeln!(out, "  #v(3cm)");
            let _ = writeln!(out, "  #text(size: 16pt, weight: \"bold\")[#doc-title]");
            let _ = writeln!(
                out,
                "  #if doc-subtitle != \"\" [#v(0.5cm) #text(size: 12pt)[#doc-subtitle]]"
            );
            let _ = writeln!(out, "  #v(3cm)");
            let _ = writeln!(out, "  #set align(right)");
            let _ = writeln!(out, "  #if doc-author != \"\" [#doc-author]");
            let _ = writeln!(out, "  #v(1fr)");
            let _ = writeln!(out, "  #set align(center)");
            let _ = writeln!(out, "  #if doc-date != \"\" [#doc-date]");
            let _ = writeln!(out, "]");
            let _ = writeln!(out);
            let _ = writeln!(out, "#counter(page).update(1)");
            let _ = writeln!(out, "#pagebreak()");
            let _ = writeln!(out);
        }
        // SBL, Chicago, Turabian, and everything else: full separate title page
        _ => {
            // columns: 1 keeps a title page whole in a two-column document.
            let _ = writeln!(
                out,
                "#page(header: none, footer: none, numbering: none, columns: 1)["
            );
            let _ = writeln!(out, "  #set align(center)");
            let _ = writeln!(out, "  #v(1fr)");
            let _ = writeln!(out, "  #text(size: 16pt, weight: \"bold\")[#doc-title]");
            let _ = writeln!(out, "  #if doc-subtitle != \"\" [\\ #text(size: 13pt, style: \"italic\")[#doc-subtitle]]");
            let _ = writeln!(out, "  #v(2fr)");
            let _ = writeln!(out, "  #if doc-author != \"\" [#doc-author]");
            let _ = writeln!(
                out,
                "  #if doc-affil != \"\" [\\ #text(style: \"italic\")[#doc-affil]]"
            );
            let _ = writeln!(out, "  #if doc-course != \"\" [\\ #doc-course]");
            let _ = writeln!(out, "  #if doc-professor != \"\" [\\ #doc-professor]");
            let _ = writeln!(out, "  #if doc-date != \"\" [\\ #doc-date]");
            let _ = writeln!(out, "  #v(1fr)");
            let _ = writeln!(out, "]");
            let _ = writeln!(out);
            let _ = writeln!(out, "#counter(page).update(1)");
            let _ = writeln!(out, "#pagebreak()");
            let _ = writeln!(out);
        }
    }

    out
}

/// Letterhead for `BodyKind::Letter` — no separate title page. Straight into
/// a date, a recipient block, and a salutation, the way an actual letter opens.
pub(crate) fn generate_letter_header(s: &TemplateSettings) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "// ── Title block ─────────────────────────────────────────────────────"
    );
    let _ = writeln!(out, "// Edit these variables to update the letterhead:");
    let _ = writeln!(
        out,
        "#let doc-title = \"{}\"",
        field_str(if s.title.is_empty() {
            "Untitled"
        } else {
            &s.title
        })
    );
    let _ = writeln!(out, "#let doc-subtitle = \"{}\"", field_str(&s.subtitle));
    let _ = writeln!(out, "#let doc-author = \"{}\"", field_str(&s.author));
    let _ = writeln!(out, "#let doc-affil = \"{}\"", field_str(&s.affiliation));
    let _ = writeln!(out, "#let doc-course = \"{}\"", field_str(&s.course));
    let _ = writeln!(out, "#let doc-professor = \"{}\"", field_str(&s.professor));
    let date_val = default_doc_date(s);
    let _ = writeln!(out, "#let doc-date = \"{}\"", field_str(&date_val));
    let _ = writeln!(out, "{DOCUMENT_METADATA}");
    if let Some(hdr) = header_block(s.header_style) {
        let _ = writeln!(out, "{hdr}");
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "#if doc-date != \"\" [#doc-date]");
    let _ = writeln!(out, "#v(1.5em)");
    let _ = writeln!(out);
    let _ = writeln!(out, "Recipient Name \\");
    let _ = writeln!(out, "Recipient Title \\");
    let _ = writeln!(out, "Recipient Institution \\");
    let _ = writeln!(out, "Street Address \\");
    let _ = writeln!(out, "City, State ZIP");
    let _ = writeln!(out);
    let _ = writeln!(out, "#v(1em)");
    let _ = writeln!(out, "Dear Recipient Name,");
    let _ = writeln!(out);

    out
}

/// Rebuild the title page in `content` for a new style, preserving existing metadata.
/// Called by apply_style so the title page layout updates when the style dropdown changes.
pub fn rebuild_title_page_for_style(content: &str, new_style_key: &str) -> String {
    let s = TemplateSettings {
        title: parse_meta(content, "title"),
        subtitle: parse_meta(content, "subtitle"),
        author: parse_meta(content, "author"),
        affiliation: parse_meta(content, "affiliation"),
        course: parse_meta(content, "course"),
        professor: parse_meta(content, "professor"),
        date: parse_meta(content, "date"),
        // Remaining fields are not used by generate_title_page
        style_idx: 0,
        paper_idx: 0,
        margin_idx: 0,
        custom_paper_w: String::new(),
        custom_paper_h: String::new(),
        custom_margin: String::new(),
        font: String::new(),
        font_size: String::new(),
        spacing: String::new(),
        page_num_pos: 0,
        header_style: 0,
        include_toc: false,
        toc_depth: 2,
        include_abstract: false,
        abstract_text: String::new(),
        include_keywords: false,
        keywords: String::new(),
        heading_numbering: false,
        numbering_format: String::new(),
        languages: vec![],
        packages: vec![],
        dropcap_font: String::new(),
        dropcap_lines: 3,
        dropcap_color: String::new(),
        body_kind: BodyKind::Academic,
        poetry: Default::default(),
        bib_path: None,
        include_title_page: true,
        include_bibliography: true,
        include_rubrics: false,
        layout: Default::default(),
    };
    let new_page = generate_title_page(new_style_key, &s);
    // Wrap with a fake TEMPLATE_END so replace_title_page can locate the zone start
    let fake = format!("{TEMPLATE_END}\n\n{new_page}");
    replace_title_page(content, &fake)
}

pub(crate) fn margin_values(idx: usize, custom_in: &str) -> (String, String, String, String) {
    match idx {
        1 => (
            "0.5in".into(),
            "0.5in".into(),
            "0.5in".into(),
            "0.5in".into(),
        ),
        2 => ("1in".into(), "1in".into(), "2in".into(), "2in".into()),
        3 => (
            "1.75in".into(),
            "1.75in".into(),
            "1.75in".into(),
            "1.75in".into(),
        ),
        // Right margin is a relative length — Typst resolves 33% against the
        // page width directly, so this stays correct across paper sizes.
        4 => (
            "1.25in".into(),
            "1.25in".into(),
            "1.25in".into(),
            "33%".into(),
        ),
        5 => {
            let m = user_length_or(custom_in, "in", "1in");
            (m.clone(), m.clone(), m.clone(), m)
        }
        _ => ("1in".into(), "1in".into(), "1.25in".into(), "1.25in".into()),
    }
}

/// Resolves the Font size ComboRow selection to a Typst size string, reading
/// the custom SpinRow's value when "Custom…" (index 4) is selected.
pub(crate) fn resolve_font_size(selected: u32, custom_pt: f64) -> String {
    match selected {
        0 => "10pt".to_string(),
        1 => "11pt".to_string(),
        3 => "14pt".to_string(),
        4 => format!("{}pt", custom_pt as i64),
        _ => "12pt".to_string(),
    }
}

pub(crate) fn page_num_block(pos: u32) -> &'static str {
    // Returns parameters to embed inside #set page(...).
    // The \n  keeps correct indentation when inserted as a single writeln line.
    match pos {
        0 => "numbering: \"1\",\n  number-align: bottom + center,",
        1 => "numbering: \"1\",\n  number-align: bottom + right,",
        2 => "numbering: \"1\",\n  number-align: top + center,",
        3 => "numbering: \"1\",\n  number-align: top + right,",
        _ => "",
    }
}

/// Today's date in the order the style writes it: MLA puts the day first.
pub(crate) fn default_doc_date(s: &TemplateSettings) -> String {
    if !s.date.is_empty() {
        return s.date.clone();
    }
    let key = CITATION_STYLES.get(s.style_idx).map(|(_, k)| *k);
    if key == Some("mla") && !matches!(s.body_kind, BodyKind::Letter) {
        Local::now().format("%-d %B %Y").to_string()
    } else {
        Local::now().format("%B %-d, %Y").to_string()
    }
}

/// The running header for a document: the one chosen in the dialog, or for MLA
/// with its page number at the top right the "Surname 1" header MLA requires.
pub(crate) fn style_header_block(s: &TemplateSettings) -> Option<String> {
    if let Some(h) = header_block(s.header_style) {
        return Some(h);
    }
    let key = CITATION_STYLES.get(s.style_idx).map(|(_, k)| *k);
    (key == Some("mla") && s.page_num_pos == 3).then(|| {
        String::from("#set page(numbering: none, header: align(right)[#doc-author.split(\" \").last() #context counter(page).display(\"1\")])")
    })
}

pub(crate) fn header_block(style: u32) -> Option<String> {
    match style {
        0 => None,
        1 => Some(String::from("#set page(header: align(center)[#doc-title])")),
        2 => Some(String::from("#set page(header: align(center)[#doc-author])")),
        3 => Some(String::from(
            "#set page(header: context {\n  let hs = query(heading.where(level: 1).before(here()))\n  if hs.len() > 0 { align(center, hs.last().body) }\n})"
        )),
        4 => Some(String::from("#set page(header: align(center)[#doc-title \u{b7} #doc-author])")),
        5 => Some(String::from(
            "#set page(header: context {\n  let hs = query(heading.where(level: 1).before(here()))\n  let sec = if hs.len() > 0 { [ \u{b7} ] + hs.last().body } else { [] }\n  align(center)[#doc-title#sec]\n})"
        )),
        6 => Some(String::from(
            "#set page(header: context {\n  let hs = query(heading.where(level: 1).before(here()))\n  let sec = if hs.len() > 0 { [ \u{b7} ] + hs.last().body } else { [] }\n  align(center)[#doc-author#sec]\n})"
        )),
        7 => Some(String::from("#set page(header: align(center)[#doc-author \u{b7} #doc-title])")),
        _ => None,
    }
}

pub(crate) fn default_dropcap_lines() -> u32 {
    3
}

/// Serde default for sidecar fields added after both the title page and the
/// bibliography were always emitted unconditionally — a sidecar saved before
/// either toggle existed must still produce the document it always did.
pub(crate) fn default_true() -> bool {
    true
}

pub fn bib_style(style_key: &str) -> &'static str {
    crate::style_spec::style_spec(style_key).csl
}

pub(crate) fn package_import(key: &str) -> Option<&'static str> {
    match key {
        "pkg_droplet" => Some("#import \"@preview/droplet:0.3.1\": dropcap"),
        "pkg_codly" => Some("#import \"@preview/codly:1.3.0\": *\n#show: codly-init.with()"),
        "pkg_showybox" => Some("#import \"@preview/showybox:2.0.4\": showybox"),
        "pkg_gentle" => Some("#import \"@preview/gentle-clues:1.2.0\": *"),
        "pkg_tablex" => Some("#import \"@preview/tablex:0.0.9\": tablex, cellx"),
        // Margin notes number in the same sequence as footnotes and citations: `note`
        // steps the footnote counter itself and both of marginalia's marks show that
        // counter. (Handing marginalia `counter(footnote)` directly instead misplaces the
        // notes down the page.) Word export compiles to HTML, where a margin note becomes
        // an ordinary footnote instead. `<zk-note-mark>` lets Zerkalo put commas between
        // adjacent marks of any kind; the word joiner keeps the mark on the same line as
        // the word before it.
        "pkg_marginalia" => Some(
            "#import \"@preview/marginalia:0.3.1\" as marginalia: notefigure, wideblock\n\
             #show: marginalia.setup.with()\n\
             #let note(..args) = context {\n  \
             if target() == \"html\" { return footnote(args.pos().last()) }\n  \
             sym.wj\n  \
             counter(footnote).step()\n  \
             let mark = (..n) => context super(numbering(\"1\", ..counter(footnote).get()))\n  \
             marginalia.note.with(numbering: mark, anchor-numbering: (..n) => [#mark()<zk-note-mark>])(..args)\n\
             }",
        ),
        "pkg_drafting" => Some("#import \"@preview/drafting:0.2.2\": *"),
        _ => None,
    }
}

/// Fonts that set pointed and cantillated Hebrew well, best first.
pub(crate) const HEBREW_FONTS: &[&str] = &[
    "SBL Hebrew",
    "Ezra SIL",
    "Taamey Frank CLM",
    "Noto Serif Hebrew",
    "Frank Ruehl CLM",
    "David CLM",
];

/// Fonts with full polytonic Greek, tried after the body font.
const GREEK_FONTS: &[&str] = &[
    "SBL Greek",
    "Gentium Plus",
    "Gentium Book Plus",
    "GFS Artemisia",
    "Cardo",
    "Linux Libertine O",
];

fn font_list(fonts: &[&str]) -> String {
    fonts
        .iter()
        .map(|f| format!("\"{f}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `#he[...]` for a word in a sentence and `#he-block[...]` for a verse or
/// more set right to left on its own lines. Only installed Hebrew fonts are
/// named, so the preview isn't full of warnings; with none, Typst finds any
/// font that has Hebrew.
fn hebrew_block() -> String {
    let found = crate::compiler::installed_families(HEBREW_FONTS);
    let (font, note) = if found.is_empty() {
        (
            String::new(),
            "// No Hebrew font made for pointing was found. Ezra SIL or SBL Hebrew sets vowels and accents best.\n",
        )
    } else {
        (format!("font: ({},), ", font_list(&found)), "")
    };
    format!(
        "// Hebrew. #he[שָׁלוֹם] for a word in a sentence; #he-block[...] for a verse or more, set right to left.\n\
         {note}\
         #let he(content) = text(lang: \"he\", dir: rtl, {font}content)\n\
         #let he-block(content) = block(width: 100%, above: 1em, below: 1em, {{\n  \
         set text(lang: \"he\", dir: rtl, {font}size: 1.1em)\n  \
         set par(justify: false, first-line-indent: 0pt)\n  \
         content\n\
         }})"
    )
}

/// `#el[...]` for Greek. The body font is tried first, since many book faces
/// (EB Garamond, Cardo, Libertinus) have polytonic Greek of their own; the
/// Greek fonts here fill in when it doesn't.
fn greek_block() -> String {
    let found = crate::compiler::installed_families(GREEK_FONTS);
    let extra = if found.is_empty() {
        String::new()
    } else {
        format!(", {}", font_list(&found))
    };
    format!(
        "// Ancient Greek. Usage: #el[λόγος]. Your body font is used when it has the letter, otherwise a Greek font.\n\
         #let el(content) = context {{\n  \
         let body = if type(text.font) == array {{ text.font }} else {{ (text.font,) }}\n  \
         text(lang: \"grc\", font: (..body{extra}), content)\n\
         }}"
    )
}

pub(crate) fn language_block(lang_key: &str) -> Option<String> {
    // Each block sets up inline helpers for inserting foreign-script words inside
    // English text. Usage: #ru[Привет], #he[שלום], etc.
    // The document language/direction is NOT changed globally.
    let fixed: Option<&'static str> = match lang_key {
        "lang_ru" => Some(
            "// Russian inline helper — wraps Cyrillic words with the right font.\n\
             // Needs a font with Cyrillic coverage (Linux Libertine O, FreeSerif, XITS, etc.).\n\
             // Usage: #ru[Привет мир]\n\
             #let ru(content) = text(\n\
               lang: \"ru\",\n\
               font: (\"Linux Libertine O\", \"FreeSerif\", \"XITS\"),\n\
               content\n\
             )",
        ),
        "lang_he" => return Some(hebrew_block()),
        "lang_el" => return Some(greek_block()),
        "lang_ja" => Some(
            "// Japanese inline helper — install Noto Serif CJK JP (or Source Han Serif JP).\n\
             // Linux/openSUSE: zypper install google-noto-serif-cjk-fonts\n\
             // Usage: #ja[日本語]\n\
             #let ja(content) = text(\n\
               lang: \"ja\",\n\
               font: (\"Noto Serif CJK JP\", \"Source Han Serif JP\"),\n\
               content\n\
             )",
        ),
        "lang_sa" => Some(
            "// Sanskrit / Devanagari inline helper — install Noto Serif Devanagari.\n\
             // Linux/openSUSE: zypper install google-noto-serif-devanagari-fonts\n\
             // Usage: #sa[संस्कृत]\n\
             #let sa(content) = text(\n\
               lang: \"sa\",\n\
               font: (\"Noto Serif Devanagari\", \"Sanskrit 2003\"),\n\
               content\n\
             )",
        ),
        "lang_bo" => Some(
            "// Tibetan inline helper — install Noto Serif Tibetan.\n\
             // Linux/openSUSE: zypper install google-noto-serif-tibetan-fonts\n\
             // Usage: #bo[བོད་སྐད]\n\
             #let bo(content) = text(\n\
               lang: \"bo\",\n\
               font: \"Noto Serif Tibetan\",\n\
               content\n\
             )",
        ),
        "lang_zh" => Some(
            "// Chinese (Simplified) inline helper — install Noto Serif CJK SC.\n\
             // Linux/openSUSE: zypper install google-noto-serif-cjk-fonts\n\
             // Usage: #zh[中文]\n\
             #let zh(content) = text(\n\
               lang: \"zh\",\n\
               font: (\"Noto Serif CJK SC\", \"Source Han Serif SC\"),\n\
               content\n\
             )",
        ),
        _ => None,
    };
    fixed.map(str::to_string)
}

pub fn heading_styles(style_key: &str) -> String {
    super::headings::heading_styles(style_key)
}

// Returns (numbering_on, format_string) by scanning the template block for
// `#set heading(numbering: "...")`.
pub(crate) fn extract_heading_numbering(block: &str) -> (bool, String) {
    for line in block.lines() {
        if let Some(rest) = line.trim().strip_prefix("#set heading(numbering: \"") {
            if let Some(end) = rest.find('"') {
                return (true, rest[..end].to_string());
            }
        }
    }
    (false, String::new())
}

// Injects a counter display before each heading body reference when numbering
// is enabled. Headings without numbering of their own (a bibliography) skip it.
// IEEE shows only a heading's own label (I. / A. / 1)), not the whole chain.
pub(crate) fn inject_heading_numbering(rules: &str, numbering_on: bool, format: &str) -> String {
    if !numbering_on {
        return rules.to_string();
    }
    let fmt = if format.is_empty() { "1." } else { format };
    let shown = if fmt == "I.A.1." {
        "(..n) => { let n = n.pos(); if n.len() == 1 { numbering(\"I.\", n.at(0)) } else if n.len() == 2 { numbering(\"A.\", n.at(1)) } else { numbering(\"1)\", n.last()) } }".to_string()
    } else {
        format!("\"{fmt}\"")
    };
    let prefix =
        format!("#if it.numbering != none [#context counter(heading).display({shown})#h(0.3em)]");
    rules
        .replace("#upper(it.body)", &format!("{prefix}#upper(it.body)"))
        .replace("#text(it.body)", &format!("{prefix}#text(it.body)"))
        .replace("#it.body", &format!("{prefix}#it.body"))
}

#[cfg(test)]
mod biblical_language_tests {
    #[test]
    fn hebrew_and_greek_helpers_compile() {
        let dir = std::env::temp_dir().join(format!("zk_he_el_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let doc = dir.join("main.typ");
        std::fs::write(
            &doc,
            format!(
                "#set text(font: \"Libertinus Serif\")\n{}\n{}\nWord #he[שָׁלוֹם] and #el[λόγος].\n\n#he-block[בְּרֵאשִׁית בָּרָא אֱלֹהִים]\n",
                super::hebrew_block(),
                super::greek_block()
            ),
        )
        .unwrap();
        let r = crate::compiler::compile_to_pdf_bytes(
            &doc,
            &std::collections::HashMap::new(),
            &std::collections::HashMap::new(),
            None,
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert!(r.is_ok(), "{:?}", r.err());
    }
}
