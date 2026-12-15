use super::*;

fn settings_for(key: &str) -> TemplateSettings {
    let mut s = sidecar_to_settings(&SidecarSettings::default());
    s.title = "A Study".into();
    s.author = "Jane Doe".into();
    s.style_idx = CITATION_STYLES.iter().position(|(_, k)| *k == key).unwrap();
    s.bib_path = Some(PathBuf::from("refs.bib"));
    s.include_bibliography = true;
    s
}

#[test]
fn a_new_document_names_its_reference_list_the_way_the_style_does() {
    for (key, title) in [
        ("apa", "References"),
        ("mla", "Works Cited"),
        ("harvard", "Reference list"),
        ("ieee", "References"),
        ("gost-r-705", "Список использованных источников"),
    ] {
        let doc = generate_typst_template(&settings_for(key));
        assert!(
            doc.contains(&format!("title: \"{title}\"")),
            "{key} should title its reference list \"{title}\""
        );
    }
    let sbl = generate_typst_template(&settings_for("sbl"));
    let bib_line = sbl
        .lines()
        .find(|l| l.starts_with("#bibliography("))
        .expect("SBL writes a bibliography");
    assert!(
        !bib_line.contains("title:"),
        "SBL keeps Typst's \"Bibliography\""
    );
}

#[test]
fn a_new_document_carries_its_title_and_author_for_pdf_readers() {
    let doc = generate_typst_template(&settings_for("chicago-notes"));
    let lets = doc.find("#let doc-date").expect("a date line");
    let meta = doc.find(DOCUMENT_METADATA).expect("document metadata");
    assert!(meta > lets, "the metadata follows the variables it reads");
}

#[test]
fn each_style_uses_the_citation_style_it_is_named_for() {
    assert_eq!(bib_style("asa"), "american-sociological-association");
    assert_eq!(bib_style("harvard"), "harvard-cite-them-right");
    assert_eq!(bib_style("sbl"), "turabian-fullnote-8");
    assert_eq!(bib_style("turabian"), "turabian-fullnote-8");
    assert_eq!(
        bib_style("vancouver"),
        "taylor-and-francis-national-library-of-medicine"
    );
}

#[test]
fn headings_without_numbering_of_their_own_are_not_numbered() {
    let rules = inject_heading_numbering(&heading_styles("ieee"), true, "I.A.1.");
    assert!(rules.contains("#if it.numbering != none ["));
    let decimal = inject_heading_numbering(&heading_styles("apa"), true, "1.");
    assert!(decimal.contains("display(\"1.\")"));
}

#[test]
fn switching_style_rewrites_the_paragraph_rule_and_keeps_the_line_gap() {
    let block = "#set text(font: \"Libertinus Serif\", size: 12pt, lang: \"en\")\n\
                 #set par(leading: 1.65em, spacing: 1.65em, first-line-indent: 1em, justify: true)\n";
    let apa = update_par_for_style(block, "apa");
    assert!(apa.contains("leading: 1.65em, spacing: 1.65em, first-line-indent: (amount: 0.5in, all: true), justify: false"));
    let gost = update_par_for_style(block, "gost-r-705");
    assert!(gost.contains("lang: \"ru\""));
    assert!(gost.contains("justify: true"));
}

#[test]
fn mla_with_its_page_number_at_the_top_right_gets_the_surname_header() {
    let mut s = settings_for("mla");
    s.page_num_pos = 3;
    let doc = generate_typst_template(&s);
    assert!(
        doc.contains("#doc-author.split"),
        "MLA carries the surname header"
    );
}

fn page_parts_for(s: &TemplateSettings) -> crate::page_parts::PageParts {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("refs.bib"),
        "@book{doe2020, author = {Doe, Jane}, title = {A Book}, year = {2020}, publisher = {Example Press}}\n",
    )
    .unwrap();
    let doc = generate_typst_template(s).replace(
        "Start writing here...",
        "#lorem(900) @doe2020\n\n#lorem(300)",
    );
    let path = dir.path().join("main.typ");
    std::fs::write(&path, &doc).unwrap();
    let (_, _, sync) = crate::compiler::compile_to_rgba_pages(
        &path,
        0.1,
        &Default::default(),
        &Default::default(),
        None,
    )
    .unwrap();
    sync.page_parts(&path)
}

#[test]
fn a_generated_apa_paper_counts_the_abstract_but_not_the_title_page_contents_or_references() {
    let mut s = settings_for("apa");
    s.include_title_page = true;
    s.include_abstract = true;
    s.abstract_text = "What this paper argues.".into();
    s.include_toc = true;
    let p = page_parts_for(&s);
    assert_eq!(p.title, 1, "{p:?}");
    assert_eq!(p.contents, 1, "{p:?}");
    assert_eq!(p.bibliography, 1, "{p:?}");
    assert!(
        p.body() >= 3,
        "abstract plus at least two body pages: {p:?}"
    );
}

#[test]
fn a_generated_mla_paper_has_no_title_page_to_leave_out() {
    let mut s = settings_for("mla");
    s.include_title_page = true;
    let p = page_parts_for(&s);
    assert_eq!(p.title, 0, "{p:?}");
    assert_eq!(p.bibliography, 1, "{p:?}");
    assert_eq!(p.body(), p.total - 1, "{p:?}");
}

#[test]
fn a_generated_chicago_paper_leaves_out_its_title_page() {
    let mut s = settings_for("chicago-notes");
    s.include_title_page = true;
    let p = page_parts_for(&s);
    assert_eq!(p.title, 1, "{p:?}");
    assert_eq!(p.bibliography, 1, "{p:?}");
}

#[test]
fn every_kind_of_new_document_can_take_scratch_notes() {
    for kind in [
        BodyKind::Academic,
        BodyKind::Book,
        BodyKind::Letter,
        BodyKind::Poetry,
        BodyKind::Verbatim,
        BodyKind::Cv,
    ] {
        let mut s = settings_for("chicago-notes");
        s.body_kind = kind;
        let doc = generate_typst_template(&s);
        let helper = doc.find("#let scratch(").expect("scratch helper missing");
        assert!(
            helper < doc.find(TEMPLATE_END).unwrap(),
            "helper must sit in the template block"
        );
        let rem = doc.find("#let rem(").expect("rem helper missing");
        assert!(
            rem < doc.find(TEMPLATE_END).unwrap(),
            "{kind:?}: rem must sit in the template block"
        );
    }
}

#[test]
fn scratch_notes_compile_in_every_style() {
    for (_, key) in CITATION_STYLES {
        let mut s = settings_for(key);
        s.include_bibliography = false;
        let doc = generate_typst_template(&s).replacen(
            "Start writing here...",
            "Start writing here... #rem[]\n\nA claim#rem[Livy?]\n\n#scratch[One loose thought]\n\n#scratch[First][Second]\n\n#scratch[\n  - Listed\n  - Already\n]\n",
            1,
        );
        assert!(
            doc.contains("#scratch[First]"),
            "{key}: body placeholder moved"
        );
        let dir =
            std::env::temp_dir().join(format!("zerkalo_scratch_{}_{key}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("main.typ");
        std::fs::write(&path, &doc).unwrap();
        let result = crate::compiler::compile_to_pdf_bytes(
            &path,
            &Default::default(),
            &Default::default(),
            None,
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert!(result.is_ok(), "{key}: {:?}", result.err());
    }
}

#[test]
fn switching_style_leaves_the_scratch_helper_alone() {
    let doc = generate_typst_template(&settings_for("chicago-notes"));
    let switched = replace_heading_styles_in_template(&doc, "apa");
    assert!(switched.contains(SCRATCH_HELPER.trim_end()));
    assert!(switched.contains(REM_HELPER.trim_end()));
}

#[test]
fn switching_style_keeps_the_verbatim_helpers() {
    let mut s = settings_for("chicago-notes");
    s.body_kind = BodyKind::Verbatim;
    let doc = generate_typst_template(&s);
    let switched = replace_heading_styles_in_template(&doc, "apa");
    assert!(switched.contains("#let verbatim-box("));
    assert!(switched.contains("#let scratch("));
    let dir = std::env::temp_dir().join(format!("zerkalo_verbatim_switch_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("main.typ");
    std::fs::write(&path, &switched).unwrap();
    let result = crate::compiler::compile_to_pdf_bytes(
        &path,
        &Default::default(),
        &Default::default(),
        None,
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(result.is_ok(), "{:?}", result.err());
}

#[test]
fn spell_check_sees_only_the_writing_in_a_new_document() {
    let kinds = [
        BodyKind::Academic,
        BodyKind::Book,
        BodyKind::Letter,
        BodyKind::Poetry,
        BodyKind::Verbatim,
        BodyKind::Cv,
    ];
    for kind in kinds {
        for (_, key) in CITATION_STYLES {
            let mut s = settings_for(key);
            s.body_kind = kind;
            let doc = generate_typst_template(&s);
            let body = ["// ── Document body", "// ── Chapters"]
                .iter()
                .filter_map(|m| doc.find(m))
                .min()
                .unwrap_or_else(|| doc.find(TEMPLATE_END).unwrap());
            let body = doc[..body].chars().count();
            for (start, _, word) in crate::spellcheck::extract_words(&doc) {
                assert!(
                    start >= body,
                    "{kind:?}/{key}: template word {word:?} checked"
                );
            }
        }
    }
    let words = |kind| {
        let mut s = settings_for("chicago-notes");
        s.body_kind = kind;
        crate::spellcheck::extract_words(&generate_typst_template(&s))
            .into_iter()
            .map(|w| w.2)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words(BodyKind::Letter),
        ["Start", "writing", "your", "letter", "here", "Sincerely"]
    );
    assert!(words(BodyKind::Cv).is_empty(), "{:?}", words(BodyKind::Cv));
}

#[test]
fn hidden_citation_markers_leave_the_page_as_if_they_were_not_there() {
    let render = |doc: &str| {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.typ");
        std::fs::write(&path, doc).unwrap();
        let (pages, _, _) = crate::compiler::compile_to_rgba_pages(
            &path,
            1.0,
            &Default::default(),
            &Default::default(),
            None,
        )
        .unwrap();
        pages
            .into_iter()
            .map(|p| p.rgba.to_vec())
            .collect::<Vec<_>>()
    };
    let hidden = REM_HELPER.replacen("#let rem-hidden = false", "#let rem-hidden = true", 1);
    assert_ne!(hidden, REM_HELPER);
    for (marked, clean) in [
        (
            "Rome was founded #rem[]. Next\n",
            "Rome was founded. Next\n",
        ),
        ("Next #rem[Livy?] words\n", "Next words\n"),
        ("(753 BC #rem[]), then\n", "(753 BC), then\n"),
        ("then#rem[] more\n", "then more\n"),
        ("and “quoted #rem[]”.\n", "and “quoted”.\n"),
        ("#rem[] Start.\n", "Start.\n"),
        ("_end #rem[]_ and\n", "_end_ and\n"),
    ] {
        let plain = render(&format!("{REM_HELPER}\n{clean}"));
        assert_ne!(
            render(&format!("{REM_HELPER}\n{marked}")),
            plain,
            "{marked:?}"
        );
        assert_eq!(render(&format!("{hidden}\n{marked}")), plain, "{marked:?}");
    }
}

#[test]
fn rubrics_are_a_template_option_that_compiles_and_survives_regeneration() {
    let mut s = settings_for("apa");
    s.include_bibliography = false;
    let off = generate_typst_template(&s);
    assert!(!defines_rubric(&off));
    s.include_rubrics = true;
    let on = generate_typst_template(&s);
    assert!(on.find("#let rubric(").unwrap() < on.find(TEMPLATE_END).unwrap());
    assert!(
        replace_heading_styles_in_template(&on, "chicago-notes").contains(RUBRIC_HELPER.trim_end())
    );

    // Switched off again while the writing still uses one: it must keep working.
    let used = on.replacen("Start writing here...", "#rubric[All stand]", 1);
    let spliced = apply_body_splice(&used, &off);
    assert!(defines_rubric(&spliced));

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("main.typ");
    std::fs::write(&path, &spliced).unwrap();
    let result = crate::compiler::compile_to_pdf_bytes(
        &path,
        &Default::default(),
        &Default::default(),
        None,
    );
    assert!(result.is_ok(), "{:?}", result.err());
}

#[test]
fn hidden_rubrics_leave_the_preview_as_if_they_were_not_there() {
    let render = |doc: &str, hidden: bool| {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.typ");
        std::fs::write(&path, doc).unwrap();
        let mut inputs = std::collections::HashMap::new();
        if hidden {
            inputs.insert(
                crate::scratch_notes::HIDE_RUBRICS_INPUT.to_string(),
                "true".to_string(),
            );
        }
        let (pages, _, _) =
            crate::compiler::compile_to_rgba_pages(&path, 1.0, &Default::default(), &inputs, None)
                .unwrap();
        pages
            .into_iter()
            .map(|p| p.rgba.to_vec())
            .collect::<Vec<_>>()
    };
    let with = format!("{RUBRIC_HELPER}\nFirst.\n\n#rubric[Stand][Sit]\n\nSecond.\n");
    let without = format!("{RUBRIC_HELPER}\nFirst.\n\nSecond.\n");
    assert_ne!(render(&with, false), render(&without, false));
    assert_eq!(render(&with, true), render(&without, false));
}

#[test]
fn web_and_word_export_mark_rubrics_with_a_pilcrow() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("main.typ");
    std::fs::write(
        &path,
        format!("{RUBRIC_HELPER}\n#rubric[All stand][Then sit]\n"),
    )
    .unwrap();
    for compile in [
        crate::compiler::compile_to_html,
        crate::compiler::compile_to_html_for_export,
    ] {
        let html = compile(&path, &Default::default(), &Default::default(), None).unwrap();
        assert!(
            html.contains("All stand") && html.contains("Then sit"),
            "{html}"
        );
        assert_eq!(html.matches('¶').count(), 2, "{html}");
    }
}
