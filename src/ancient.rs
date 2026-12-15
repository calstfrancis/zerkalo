//! Josephus, Philo, the Mishnah and Talmuds, and early Christian writers, cited
//! the SBL way (SBL Handbook of Style, 2nd ed., chapter 8).
//!
//! The helper adds `#src("Ant.", "18.116–119")`, which prints
//! "Josephus, *Ant.* 18.116–119", and an abbreviations list built from the
//! works the paper actually cites. Works with a named author have their
//! abbreviated title in italics; anonymous works (the Apostolic Fathers, the
//! rabbinic tractates) are in roman type. Each citation also notes itself for
//! the index of ancient sources (`scripture::index_helper`), which lists it
//! under Josephus, Philo, Rabbinic Works or Early Christian Writings.

use std::ops::Range;

/// Where a work goes in the index, in this order after the Bible.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Josephus,
    Philo,
    Rabbinic,
    EarlyChristian,
}

impl Group {
    pub fn heading(self) -> &'static str {
        match self {
            Group::Josephus => "Josephus",
            Group::Philo => "Philo",
            Group::Rabbinic => "Rabbinic Works",
            Group::EarlyChristian => "Early Christian Writings",
        }
    }
}

pub struct Work {
    pub group: Group,
    /// Printed before the title, followed by a comma; empty for anonymous works.
    pub author: &'static str,
    pub abbr: &'static str,
    /// What the abbreviations list says the abbreviation stands for.
    pub title: &'static str,
    pub italic: bool,
}

const fn w(
    group: Group,
    author: &'static str,
    abbr: &'static str,
    title: &'static str,
    italic: bool,
) -> Work {
    Work {
        group,
        author,
        abbr,
        title,
        italic,
    }
}

use Group::*;

/// The works with a fixed author or title. Rabbinic tractates are in
/// [`TRACTATES`] and are combined with m., t., b. and y.
pub const WORKS: &[Work] = &[
    w(Josephus, "Josephus", "Ant.", "Jewish Antiquities", true),
    w(Josephus, "Josephus", "J.W.", "Jewish War", true),
    w(Josephus, "Josephus", "Life", "The Life", true),
    w(Josephus, "Josephus", "Ag. Ap.", "Against Apion", true),
    w(Philo, "Philo", "Opif.", "De opificio mundi", true),
    w(Philo, "Philo", "Leg.", "Legum allegoriae", true),
    w(Philo, "Philo", "Cher.", "De cherubim", true),
    w(
        Philo,
        "Philo",
        "Sacr.",
        "De sacrificiis Abelis et Caini",
        true,
    ),
    w(
        Philo,
        "Philo",
        "Det.",
        "Quod deterius potiori insidari soleat",
        true,
    ),
    w(Philo, "Philo", "Post.", "De posteritate Caini", true),
    w(Philo, "Philo", "Gig.", "De gigantibus", true),
    w(Philo, "Philo", "Deus", "Quod Deus sit immutabilis", true),
    w(Philo, "Philo", "Agr.", "De agricultura", true),
    w(Philo, "Philo", "Plant.", "De plantatione", true),
    w(Philo, "Philo", "Ebr.", "De ebrietate", true),
    w(Philo, "Philo", "Sobr.", "De sobrietate", true),
    w(Philo, "Philo", "Conf.", "De confusione linguarum", true),
    w(Philo, "Philo", "Migr.", "De migratione Abrahami", true),
    w(
        Philo,
        "Philo",
        "Her.",
        "Quis rerum divinarum heres sit",
        true,
    ),
    w(
        Philo,
        "Philo",
        "Congr.",
        "De congressu eruditionis gratia",
        true,
    ),
    w(Philo, "Philo", "Fug.", "De fuga et inventione", true),
    w(Philo, "Philo", "Mut.", "De mutatione nominum", true),
    w(Philo, "Philo", "Somn.", "De somniis", true),
    w(Philo, "Philo", "Abr.", "De Abrahamo", true),
    w(Philo, "Philo", "Ios.", "De Iosepho", true),
    w(Philo, "Philo", "Mos.", "De vita Mosis", true),
    w(Philo, "Philo", "Decal.", "De decalogo", true),
    w(Philo, "Philo", "Spec.", "De specialibus legibus", true),
    w(Philo, "Philo", "Virt.", "De virtutibus", true),
    w(Philo, "Philo", "Praem.", "De praemiis et poenis", true),
    w(Philo, "Philo", "Prob.", "Quod omnis probus liber sit", true),
    w(Philo, "Philo", "Contempl.", "De vita contemplativa", true),
    w(Philo, "Philo", "Aet.", "De aeternitate mundi", true),
    w(Philo, "Philo", "Flacc.", "In Flaccum", true),
    w(Philo, "Philo", "Hypoth.", "Hypothetica", true),
    w(Philo, "Philo", "Legat.", "Legatio ad Gaium", true),
    w(Philo, "Philo", "Prov.", "De providentia", true),
    w(
        Philo,
        "Philo",
        "QG",
        "Quaestiones et solutiones in Genesin",
        true,
    ),
    w(
        Philo,
        "Philo",
        "QE",
        "Quaestiones et solutiones in Exodum",
        true,
    ),
    w(Philo, "Philo", "Anim.", "De animalibus", true),
    w(EarlyChristian, "", "1 Clem.", "1 Clement", false),
    w(EarlyChristian, "", "2 Clem.", "2 Clement", false),
    w(EarlyChristian, "", "Did.", "Didache", false),
    w(EarlyChristian, "", "Barn.", "Barnabas", false),
    w(EarlyChristian, "", "Diogn.", "Diognetus", false),
    w(
        EarlyChristian,
        "",
        "Herm. Vis.",
        "Shepherd of Hermas, Vision",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Herm. Mand.",
        "Shepherd of Hermas, Mandate",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Herm. Sim.",
        "Shepherd of Hermas, Similitude",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Ign. Eph.",
        "Ignatius, To the Ephesians",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Ign. Magn.",
        "Ignatius, To the Magnesians",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Ign. Trall.",
        "Ignatius, To the Trallians",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Ign. Rom.",
        "Ignatius, To the Romans",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Ign. Phld.",
        "Ignatius, To the Philadelphians",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Ign. Smyrn.",
        "Ignatius, To the Smyrnaeans",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Ign. Pol.",
        "Ignatius, To Polycarp",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Pol. Phil.",
        "Polycarp, To the Philippians",
        false,
    ),
    w(
        EarlyChristian,
        "",
        "Mart. Pol.",
        "Martyrdom of Polycarp",
        false,
    ),
    w(EarlyChristian, "Justin", "1 Apol.", "Apologia i", true),
    w(EarlyChristian, "Justin", "2 Apol.", "Apologia ii", true),
    w(
        EarlyChristian,
        "Justin",
        "Dial.",
        "Dialogus cum Tryphone",
        true,
    ),
    w(
        EarlyChristian,
        "Irenaeus",
        "Haer.",
        "Adversus haereses",
        true,
    ),
    w(
        EarlyChristian,
        "Clement of Alexandria",
        "Protr.",
        "Protrepticus",
        true,
    ),
    w(
        EarlyChristian,
        "Clement of Alexandria",
        "Paed.",
        "Paedagogus",
        true,
    ),
    w(
        EarlyChristian,
        "Clement of Alexandria",
        "Strom.",
        "Stromateis",
        true,
    ),
    w(EarlyChristian, "Tertullian", "Apol.", "Apologeticus", true),
    w(
        EarlyChristian,
        "Tertullian",
        "Praescr.",
        "De praescriptione haereticorum",
        true,
    ),
    w(
        EarlyChristian,
        "Tertullian",
        "Marc.",
        "Adversus Marcionem",
        true,
    ),
    w(EarlyChristian, "Tertullian", "Bapt.", "De baptismo", true),
    w(EarlyChristian, "Origen", "Princ.", "De principiis", true),
    w(EarlyChristian, "Origen", "Cels.", "Contra Celsum", true),
    w(
        EarlyChristian,
        "Origen",
        "Comm. Jo.",
        "Commentarii in evangelium Joannis",
        true,
    ),
    w(
        EarlyChristian,
        "Cyprian",
        "Unit. eccl.",
        "De catholicae ecclesiae unitate",
        true,
    ),
    w(
        EarlyChristian,
        "Eusebius",
        "Hist. eccl.",
        "Historia ecclesiastica",
        true,
    ),
    w(
        EarlyChristian,
        "Eusebius",
        "Praep. ev.",
        "Praeparatio evangelica",
        true,
    ),
    w(
        EarlyChristian,
        "Athanasius",
        "Inc.",
        "De incarnatione",
        true,
    ),
    w(
        EarlyChristian,
        "Athanasius",
        "C. Ar.",
        "Orationes contra Arianos",
        true,
    ),
    w(
        EarlyChristian,
        "Gregory of Nyssa",
        "Vit. Mos.",
        "De vita Mosis",
        true,
    ),
    w(
        EarlyChristian,
        "John Chrysostom",
        "Hom. Matt.",
        "Homiliae in Matthaeum",
        true,
    ),
    w(
        EarlyChristian,
        "Augustine",
        "Conf.",
        "Confessionum libri XIII",
        true,
    ),
    w(EarlyChristian, "Augustine", "Civ.", "De civitate Dei", true),
    w(
        EarlyChristian,
        "Augustine",
        "Doctr. chr.",
        "De doctrina christiana",
        true,
    ),
    w(EarlyChristian, "Augustine", "Trin.", "De Trinitate", true),
    w(
        EarlyChristian,
        "Augustine",
        "Enchir.",
        "Enchiridion de fide, spe et caritate",
        true,
    ),
    w(EarlyChristian, "Augustine", "Ep.", "Epistulae", true),
];

/// The tractates of the Mishnah, Tosefta and Talmuds: abbreviation and name.
pub const TRACTATES: &[(&str, &str)] = &[
    ("Ber.", "Berakot"),
    ("Peʾah", "Peʾah"),
    ("Demai", "Demai"),
    ("Kil.", "Kilʾayim"),
    ("Šeb.", "Šebiʿit"),
    ("Ter.", "Terumot"),
    ("Maʿaś.", "Maʿaśerot"),
    ("Maʿaś. Š.", "Maʿaśer Šeni"),
    ("Ḥal.", "Ḥallah"),
    ("ʿOr.", "ʿOrlah"),
    ("Bik.", "Bikkurim"),
    ("Šabb.", "Šabbat"),
    ("ʿErub.", "ʿErubin"),
    ("Pesaḥ.", "Pesaḥim"),
    ("Šeqal.", "Šeqalim"),
    ("Yoma", "Yoma"),
    ("Sukkah", "Sukkah"),
    ("Beṣah", "Beṣah"),
    ("Roš Haš.", "Roš Haššanah"),
    ("Taʿan.", "Taʿanit"),
    ("Meg.", "Megillah"),
    ("Moʿed Qaṭ.", "Moʿed Qaṭan"),
    ("Ḥag.", "Ḥagigah"),
    ("Yebam.", "Yebamot"),
    ("Ketub.", "Ketubbot"),
    ("Ned.", "Nedarim"),
    ("Naz.", "Nazir"),
    ("Soṭah", "Soṭah"),
    ("Giṭ.", "Giṭṭin"),
    ("Qidd.", "Qiddušin"),
    ("B. Qam.", "Baba Qamma"),
    ("B. Meṣ.", "Baba Meṣiʿa"),
    ("B. Bat.", "Baba Batra"),
    ("Sanh.", "Sanhedrin"),
    ("Mak.", "Makkot"),
    ("Šebu.", "Šebuʿot"),
    ("ʿEd.", "ʿEduyyot"),
    ("ʿAbod. Zar.", "ʿAbodah Zarah"),
    ("ʾAbot", "ʾAbot"),
    ("Hor.", "Horayot"),
    ("Zebaḥ.", "Zebaḥim"),
    ("Menaḥ.", "Menaḥot"),
    ("Ḥul.", "Ḥullin"),
    ("Bek.", "Bekorot"),
    ("ʿArak.", "ʿArakin"),
    ("Tem.", "Temurah"),
    ("Ker.", "Keritot"),
    ("Meʿil.", "Meʿilah"),
    ("Tamid", "Tamid"),
    ("Mid.", "Middot"),
    ("Qinnim", "Qinnim"),
    ("Kelim", "Kelim"),
    ("ʾOhal.", "ʾOhalot"),
    ("Negaʿim", "Negaʿim"),
    ("Parah", "Parah"),
    ("Ṭehar.", "Ṭeharot"),
    ("Miqw.", "Miqwaʾot"),
    ("Nid.", "Niddah"),
    ("Makš.", "Makširin"),
    ("Zabim", "Zabim"),
    ("Ṭ. Yom", "Ṭebul Yom"),
    ("Yad.", "Yadayim"),
    ("ʿUq.", "ʿUqṣin"),
];

/// The four rabbinic collections: prefix and name.
pub const COLLECTIONS: &[(&str, &str)] = &[
    ("m.", "Mishnah"),
    ("t.", "Tosefta"),
    ("b.", "Babylonian Talmud"),
    ("y.", "Jerusalem Talmud"),
];

/// How a name is matched, here and in the Typst helper, so "Shabb", "šabb."
/// and "Šabb." are one tractate and "Hist eccl" finds *Hist. eccl.*.
#[cfg(test)]
pub fn key(s: &str) -> String {
    let bare: String = s
        .to_lowercase()
        .chars()
        .filter(|c| !matches!(c, ' ' | '.' | '\u{a0}' | 'ʿ' | 'ʾ' | '\'' | '’' | '‘'))
        .collect();
    bare.replace("sh", "s")
        .chars()
        .map(|c| match c {
            'š' | 'ś' | 'ṣ' => 's',
            'ḥ' => 'h',
            'ṭ' => 't',
            _ => c,
        })
        .collect()
}

pub const HELPER_HEAD: &str = "// Ancient sources.";
pub const LIST_CALL: &str = "#abbreviations-of-ancient-sources()";

fn typst_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The Typst helper: the works, `#src` and the abbreviations list.
pub fn helper() -> String {
    let mut rows = Vec::new();
    for (i, work) in WORKS.iter().enumerate() {
        rows.push(format!(
            "  (abbr: {}, author: {}, title: {}, italic: {}, part: {}, order: {i}),",
            typst_str(work.abbr),
            typst_str(work.author),
            typst_str(work.title),
            work.italic,
            typst_str(work.group.heading()),
        ));
    }
    let base = WORKS.len();
    for (c, (prefix, collection)) in COLLECTIONS.iter().enumerate() {
        for (t, (abbr, name)) in TRACTATES.iter().enumerate() {
            rows.push(format!(
                "  (abbr: {}, author: \"\", title: {}, italic: false, part: \"{}\", order: {}),",
                typst_str(&format!("{prefix} {abbr}")),
                typst_str(&format!("{collection} {name}")),
                Rabbinic.heading(),
                base + c * TRACTATES.len() + t,
            ));
        }
    }
    let group_order = [Josephus, Philo, Rabbinic, EarlyChristian]
        .iter()
        .map(|g| typst_str(g.heading()))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        r##"{HELPER_HEAD} #src("Ant.", "18.116") prints "Josephus, Ant. 18.116" the SBL way;
// #src("Philo Conf.", "5") names the author where two works share an abbreviation,
// and author: false leaves the author out. The list call prints the abbreviations used.
// Typst takes a semicolon straight after #src(…) as the end of the call, so write \;
// to print one: (#src("Ant.", "18.116")\; #src("m. Ber.", "2:3")).
#let zk-ancient-works = (
{rows}
)
#let zk-ancient-parts = ({group_order},)
#let zk-ancient-key(s) = {{
  let k = lower(s).replace(regex("[ .\u{{a0}}ʿʾ'’‘]"), "").replace("sh", "s")
  k.replace(regex("[šśṣ]"), "s").replace("ḥ", "h").replace("ṭ", "t")
}}
#let zk-ancient-lookup = {{
  let d = (:)
  for (i, w) in zk-ancient-works.enumerate() {{
    let k = zk-ancient-key(w.abbr)
    d.insert(k, d.at(k, default: ()) + (i,))
    if w.author != "" {{
      let k = zk-ancient-key(w.author + w.abbr)
      d.insert(k, d.at(k, default: ()) + (i,))
    }}
  }}
  d
}}
#let zk-ancient-number(s) = {{
  let n = s.match(regex("^(\\d+)([ab])?(?:[.:](\\d+))?"))
  if n == none {{ return 0 }}
  let side = if n.captures.at(1) == "b" {{ 1 }} else {{ 0 }}
  let rest = if n.captures.at(2) == none {{ 0 }} else {{ int(n.captures.at(2)) }}
  (int(n.captures.at(0)) * 2 + side) * 10000 + rest
}}
#let src(work, loc, author: auto) = {{
  let found = zk-ancient-lookup.at(zk-ancient-key(work), default: ())
  if found.len() == 0 {{
    panic("#src doesn't know \"" + work + "\": use its SBL abbreviation, such as \"Ant.\", \"Opif.\", \"m. Ber.\" or \"Hist. eccl.\"")
  }}
  if found.len() > 1 {{
    let who = found.map(i => zk-ancient-works.at(i).author).join(" or ")
    panic("\"" + work + "\" could be " + who + ": write the author too, as #src(\"" + zk-ancient-works.at(found.at(0)).author + " " + work + "\", …)")
  }}
  let i = found.at(0)
  let w = zk-ancient-works.at(i)
  let loc = str(loc).replace(regex("[-—]"), "–")
  let title = if w.italic {{ emph(w.abbr) }} else {{ [#w.abbr] }}
  let show-author = if author == auto {{ w.author != "" }} else {{ author and w.author != "" }}
  let short = title + if loc == "" {{ [] }} else {{ [~#loc] }}
  if show-author [#w.author, ] 
  short
  let part = zk-ancient-parts.position(p => p == w.part)
  [#metadata((
    id: w.abbr + " " + loc,
    key: (part + 1) * 100000000000000 + w.order * 100000000 + zk-ancient-number(loc),
    part: w.part,
    short: short,
    abbr: i,
  ))<zk-ancient>]
}}
#let abbreviations-of-ancient-sources(title: [Abbreviations]) = context {{
  let used = ()
  for f in query(<zk-ancient>) {{
    if f.value.abbr not in used {{ used.push(f.value.abbr) }}
  }}
  if used.len() == 0 {{ return }}
  heading(numbering: none, title)
  let rows = used.map(i => zk-ancient-works.at(i)).sorted(key: w => zk-ancient-key(w.abbr))
  grid(
    columns: (auto, 1fr),
    column-gutter: 1.5em,
    row-gutter: 0.65em,
    ..rows.map(w => (
      if w.italic {{ emph(w.abbr) }} else {{ [#w.abbr] }},
      if w.author != "" {{ [#w.author, #emph(w.title)] }} else {{ [#w.title] }},
    )).flatten(),
  )
}}"##,
        rows = rows.join("\n"),
    )
}

/// The edits that set the helper up in `text`: the helper at the end of the
/// setup, and the abbreviations list just before the bibliography (or at the
/// end). Parts already there are left alone.
pub fn helper_edits(text: &str) -> Vec<(Range<usize>, String)> {
    let mut edits = Vec::new();
    if !text.contains(HELPER_HEAD) {
        let at = crate::scripture::setup_end(text);
        edits.push((at..at, format!("{}\n", helper())));
    }
    if !text.lines().any(|l| l.trim() == LIST_CALL) {
        let bib = text
            .match_indices("#bibliography(")
            .map(|(i, _)| i)
            .find(|&i| {
                text[..i]
                    .rsplit('\n')
                    .next()
                    .is_some_and(|l| l.trim().is_empty())
            });
        match bib {
            Some(i) => edits.push((i..i, format!("{LIST_CALL}\n\n"))),
            None => {
                let lead = if text.ends_with('\n') { "\n" } else { "\n\n" };
                edits.push((text.len()..text.len(), format!("{lead}{LIST_CALL}\n")));
            }
        }
    }
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    edits
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn compiled_text(doc: &str) -> String {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.typ");
        std::fs::write(&path, doc).unwrap();
        let (_, _, sync) = crate::compiler::compile_to_rgba_pages(
            &path,
            0.1,
            &HashMap::new(),
            &HashMap::new(),
            None,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let layer = sync.text_layer();
        let (a, b) = layer.everything().expect("some text");
        layer.text_between(a, b).replace('\u{a0}', " ")
    }

    fn with_helper(body: &str) -> String {
        let text = format!("#set page(height: 30cm)\n\n{body}\n");
        crate::scripture::apply(&text, &helper_edits(&text))
    }

    #[test]
    fn every_abbreviation_is_known_once_or_with_its_author() {
        let mut seen: HashMap<String, Vec<&str>> = HashMap::new();
        for w in WORKS {
            seen.entry(key(w.abbr)).or_default().push(w.author);
        }
        for (k, authors) in &seen {
            if authors.len() > 1 {
                assert!(
                    authors.iter().all(|a| !a.is_empty()),
                    "{k} is shared, so each must have an author to tell them apart"
                );
            }
        }
        let mut tractates = std::collections::HashSet::new();
        for (abbr, _) in TRACTATES {
            assert!(tractates.insert(key(abbr)), "{abbr} twice");
        }
    }

    #[test]
    fn ascii_spellings_find_the_tractate() {
        assert_eq!(key("Shabb."), key("Šabb."));
        assert_eq!(key("Rosh Hash."), key("Roš Haš."));
        assert_eq!(key("Pesah"), key("Pesaḥ."));
        assert_eq!(key("B Mes"), key("B. Meṣ."));
    }

    #[test]
    fn the_typst_key_matches_this_one() {
        let names = [
            "b. Shabb.",
            "b. Šabb.",
            "Rosh Hash.",
            "Hist eccl",
            "Philo Conf.",
        ];
        let calls: Vec<String> = names
            .iter()
            .map(|n| format!("[<#zk-ancient-key({})>]", typst_str(n)))
            .collect();
        let text = compiled_text(&with_helper(&calls.join(" ")));
        for n in names {
            assert!(text.contains(&format!("<{}>", key(n))), "{n}: {text}");
        }
    }

    #[test]
    fn citations_print_the_sbl_way() {
        let doc = with_helper(
            "A #src(\"Ant.\", \"18.116-119\") B #src(\"m. Ber.\", \"2:3\") \
             C #src(\"b. Shabb.\", \"31a\") D #src(\"Hist eccl\", \"3.39.15\") \
             E #src(\"Did.\", \"9.1\") F #src(\"Augustine Conf.\", \"8.12.29\") \
             G #src(\"Opif.\", \"3\", author: false)",
        );
        let text = compiled_text(&doc);
        for want in [
            "Josephus, Ant. 18.116–119",
            "m. Ber. 2:3",
            "b. Šabb. 31a",
            "Eusebius, Hist. eccl. 3.39.15",
            "Did. 9.1",
            "Augustine, Conf. 8.12.29",
            "G Opif. 3",
        ] {
            assert!(text.contains(want), "{want:?} not in {text:?}");
        }
    }

    #[test]
    fn the_list_names_only_what_was_cited_in_order() {
        let doc = with_helper(
            "#src(\"Ant.\", \"1.1\") #src(\"Ant.\", \"2.2\") #src(\"m. Ber.\", \"1:1\")",
        );
        let text = compiled_text(&doc);
        let list = &text[text.find("Abbreviations").expect("a list")..];
        let ant = list
            .find("Josephus, Jewish Antiquities")
            .expect("Ant. listed");
        let ber = list.find("Mishnah Berakot").expect("m. Ber. listed");
        assert!(ant < ber, "{list}");
        assert_eq!(list.matches("Jewish Antiquities").count(), 1);
        assert!(!list.contains("Philo"));
    }

    #[test]
    fn a_shared_abbreviation_asks_for_the_author() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.typ");
        std::fs::write(&path, with_helper("#src(\"Conf.\", \"1\")")).unwrap();
        let err = crate::compiler::compile_to_rgba_pages(
            &path,
            0.1,
            &HashMap::new(),
            &HashMap::new(),
            None,
        )
        .err()
        .expect("an error");
        assert!(err.contains("Philo or Augustine"), "{err}");
    }

    #[test]
    fn the_index_lists_other_ancient_sources_after_the_bible() {
        let body = "Rom 8:28 and #src(\"Ant.\", \"18.116\") and #src(\"Ant.\", \"2.5\") and \
                    #src(\"1 Clem.\", \"5.4\") and #src(\"m. Ber.\", \"2:3\")";
        let doc = crate::scripture::add_index(&with_helper(body));
        let text = compiled_text(&doc);
        let index = &text[text.find("Index of Ancient Sources").expect("index")..];
        let order = [
            "New Testament",
            "Rom 8:28",
            "Josephus",
            "Ant. 2.5",
            "Ant. 18.116",
            "Rabbinic Works",
            "m. Ber. 2:3",
            "Early Christian Writings",
            "1 Clem. 5.4",
        ];
        let mut at = 0;
        for o in order {
            let p = index[at..]
                .find(o)
                .unwrap_or_else(|| panic!("{o:?} after {at} in {index:?}"));
            at += p + o.len();
        }
    }

    #[test]
    fn setting_it_up_twice_changes_nothing() {
        let once = with_helper("Text\n\n#bibliography(\"refs.bib\")");
        assert!(
            once.contains(&format!("{LIST_CALL}\n\n#bibliography(")),
            "{once}"
        );
        assert!(helper_edits(&once).is_empty());
    }
}
