//! SBL Handbook of Style (2nd ed.) touches that the citation style itself
//! can't make: abbreviated journal and series titles ("*JBL* 138 (2019)",
//! "WBC 24"), no issue number when a journal volume has one, and a series
//! number written straight after the series without "no.".
//!
//! Applied to a `.bib` file's text only while it is being read for an SBL
//! document, so the file on disk is never changed. A `shortjournal` or
//! `shortseries` field in the entry wins over the table here.

use biblatex::{Bibliography, ChunksExt};

/// Journal titles and their SBLHS² abbreviations.
const JOURNALS: &[(&str, &str)] = &[
    ("Andrews University Seminary Studies", "AUSS"),
    ("Anglican Theological Review", "ATR"),
    ("Biblica", "Bib"),
    ("Biblical Archaeologist", "BA"),
    ("Biblical Archaeology Review", "BAR"),
    ("Biblical Interpretation", "BibInt"),
    ("Biblical Theology Bulletin", "BTB"),
    ("Biblische Zeitschrift", "BZ"),
    ("Bibliotheca Sacra", "BSac"),
    ("Bulletin for Biblical Research", "BBR"),
    (
        "Bulletin of the American Schools of Oriental Research",
        "BASOR",
    ),
    ("Calvin Theological Journal", "CTJ"),
    ("Catholic Biblical Quarterly", "CBQ"),
    ("Church History", "CH"),
    ("Concordia Theological Quarterly", "CTQ"),
    ("Currents in Biblical Research", "CurBR"),
    ("Dead Sea Discoveries", "DSD"),
    ("Early Christianity", "EC"),
    ("Ecumenical Review", "EcR"),
    ("Evangelische Theologie", "EvT"),
    ("Ex Auditu", "ExAud"),
    ("Expository Times", "ExpTim"),
    ("Hebrew Studies", "HS"),
    ("Hebrew Union College Annual", "HUCA"),
    ("Harvard Theological Review", "HTR"),
    ("Horizons in Biblical Theology", "HBT"),
    ("International Journal of Systematic Theology", "IJST"),
    ("Interpretation", "Int"),
    ("Irish Biblical Studies", "IBS"),
    ("Israel Exploration Journal", "IEJ"),
    ("Jewish Quarterly Review", "JQR"),
    ("Journal for the Study of Judaism", "JSJ"),
    ("Journal for the Study of the Historical Jesus", "JSHJ"),
    ("Journal for the Study of the New Testament", "JSNT"),
    ("Journal for the Study of the Old Testament", "JSOT"),
    ("Journal for the Study of the Pseudepigrapha", "JSP"),
    ("Journal of Ancient Near Eastern Religions", "JANER"),
    ("Journal of Biblical Literature", "JBL"),
    ("Journal of Early Christian Studies", "JECS"),
    ("Journal of Ecclesiastical History", "JEH"),
    ("Journal of Feminist Studies in Religion", "JFSR"),
    ("Journal of Greco-Roman Christianity and Judaism", "JGRChJ"),
    ("Journal of Hebrew Scriptures", "JHebS"),
    ("Journal of Jewish Studies", "JJS"),
    ("Journal of Near Eastern Studies", "JNES"),
    ("Journal of Northwest Semitic Languages", "JNSL"),
    ("Journal of Pentecostal Theology", "JPT"),
    ("Journal of Religion", "JR"),
    ("Journal of Religious Ethics", "JRE"),
    ("Journal of Semitic Studies", "JSS"),
    ("Journal of the American Academy of Religion", "JAAR"),
    ("Journal of the American Oriental Society", "JAOS"),
    ("Journal of the Evangelical Theological Society", "JETS"),
    ("Journal of Theological Interpretation", "JTI"),
    ("Journal of Theological Studies", "JTS"),
    ("Laval théologique et philosophique", "LTP"),
    ("Near Eastern Archaeology", "NEA"),
    ("Neotestamentica", "Neot"),
    ("New Testament Studies", "NTS"),
    ("Novum Testamentum", "NovT"),
    ("Old Testament Essays", "OTE"),
    ("Pro Ecclesia", "ProEccl"),
    ("Restoration Quarterly", "ResQ"),
    ("Review and Expositor", "RevExp"),
    ("Revue biblique", "RB"),
    ("Revue de Qumran", "RevQ"),
    ("Science et Esprit", "ScEs"),
    ("Scottish Journal of Theology", "SJT"),
    ("Southwestern Journal of Theology", "SwJT"),
    ("Studia Theologica", "ST"),
    ("Studies in Religion/Sciences religieuses", "SR"),
    ("Studies in Religion / Sciences religieuses", "SR"),
    ("Theological Studies", "TS"),
    ("Theologische Literaturzeitung", "TLZ"),
    ("Theologische Zeitschrift", "TZ"),
    ("Theology Today", "ThTo"),
    ("Toronto Journal of Theology", "TJT"),
    ("Trinity Journal", "TJ"),
    ("Tyndale Bulletin", "TynBul"),
    ("Ugarit-Forschungen", "UF"),
    ("Vetus Testamentum", "VT"),
    ("Vigiliae Christianae", "VC"),
    ("Westminster Theological Journal", "WTJ"),
    ("Word and World", "WW"),
    ("Zeitschrift für die alttestamentliche Wissenschaft", "ZAW"),
    ("Zeitschrift für die neutestamentliche Wissenschaft", "ZNW"),
    (
        "Zeitschrift für die neutestamentliche Wissenschaft und die Kunde der älteren Kirche",
        "ZNW",
    ),
];

/// Series titles and their SBLHS² abbreviations.
const SERIES: &[(&str, &str)] = &[
    ("Abingdon New Testament Commentaries", "ANTC"),
    ("Abingdon Old Testament Commentaries", "AOTC"),
    ("Analecta Biblica", "AnBib"),
    ("Anchor Bible", "AB"),
    ("Anchor Yale Bible", "AYB"),
    ("Ancient Christian Writers", "ACW"),
    ("Ancient Near Eastern Monographs", "ANEM"),
    ("Baker Exegetical Commentary on the New Testament", "BECNT"),
    (
        "Beihefte zur Zeitschrift für die alttestamentliche Wissenschaft",
        "BZAW",
    ),
    (
        "Beihefte zur Zeitschrift für die neutestamentliche Wissenschaft",
        "BZNW",
    ),
    ("Biblical Interpretation Series", "BibInt"),
    ("Biblischer Kommentar, Altes Testament", "BKAT"),
    ("Black's New Testament Commentaries", "BNTC"),
    ("Coniectanea Biblica: New Testament Series", "ConBNT"),
    ("Coniectanea Biblica: Old Testament Series", "ConBOT"),
    ("Continental Commentaries", "CC"),
    ("Early Judaism and Its Literature", "EJL"),
    (
        "Evangelisch-katholischer Kommentar zum Neuen Testament",
        "EKKNT",
    ),
    ("Fathers of the Church", "FC"),
    ("Feminist Companion to the Bible", "FCB"),
    (
        "Forschungen zur Religion und Literatur des Alten und Neuen Testaments",
        "FRLANT",
    ),
    ("Guides to Biblical Scholarship", "GBS"),
    ("Handbuch zum Alten Testament", "HAT"),
    ("Handbuch zum Neuen Testament", "HNT"),
    ("Hebrew Bible Monographs", "HBM"),
    ("Hermeneia", "Herm"),
    (
        "Herders Theologischer Kommentar zum Alten Testament",
        "HThKAT",
    ),
    (
        "Interpretation: A Bible Commentary for Teaching and Preaching",
        "IBC",
    ),
    ("International Critical Commentary", "ICC"),
    (
        "Journal for the Study of the New Testament Supplement Series",
        "JSNTSup",
    ),
    (
        "Journal for the Study of the Old Testament Supplement Series",
        "JSOTSup",
    ),
    (
        "Kritisch-exegetischer Kommentar über das Neue Testament",
        "KEK",
    ),
    ("Library of Hebrew Bible/Old Testament Studies", "LHBOTS"),
    ("Library of New Testament Studies", "LNTS"),
    ("Loeb Classical Library", "LCL"),
    ("New International Commentary on the New Testament", "NICNT"),
    ("New International Commentary on the Old Testament", "NICOT"),
    ("New International Greek Testament Commentary", "NIGTC"),
    ("New Testament Library", "NTL"),
    ("NIV Application Commentary", "NIVAC"),
    ("Old Testament Library", "OTL"),
    ("Orbis Biblicus et Orientalis", "OBO"),
    ("Overtures to Biblical Theology", "OBT"),
    ("Pillar New Testament Commentary", "PNTC"),
    ("Sacra Pagina", "SP"),
    ("Semeia Studies", "SemeiaSt"),
    ("Smyth & Helwys Bible Commentary", "SHBC"),
    (
        "Society for New Testament Studies Monograph Series",
        "SNTSMS",
    ),
    (
        "Society of Biblical Literature Dissertation Series",
        "SBLDS",
    ),
    ("Studies in Biblical Theology", "SBT"),
    ("Studies in Theological Interpretation", "STI"),
    ("Studies on the Texts of the Desert of Judah", "STDJ"),
    ("Supplements to Novum Testamentum", "NovTSup"),
    ("Supplements to Vetus Testamentum", "VTSup"),
    ("Tyndale New Testament Commentaries", "TNTC"),
    ("Tyndale Old Testament Commentaries", "TOTC"),
    ("Word Biblical Commentary", "WBC"),
    ("Writings from the Ancient World", "WAW"),
    (
        "Wissenschaftliche Untersuchungen zum Neuen Testament",
        "WUNT",
    ),
];

/// Case, spacing, "&"/"and", a leading "The" and a trailing full stop don't
/// keep a title from being found.
fn normalize(title: &str) -> String {
    let t = title
        .replace(['{', '}'], "")
        .replace('&', " and ")
        .to_lowercase();
    let words: Vec<&str> = t.split_whitespace().collect();
    let words = match words.first() {
        Some(&"the") => &words[1..],
        _ => &words[..],
    };
    words.join(" ").trim_end_matches('.').to_string()
}

fn lookup(table: &'static [(&'static str, &'static str)], title: &str) -> Option<&'static str> {
    let want = normalize(title);
    table
        .iter()
        .find(|(full, _)| normalize(full) == want)
        .map(|(_, abbr)| *abbr)
}

/// The byte span of a field's value in the source, without its braces.
fn value_span(chunks: &biblatex::Chunks) -> Option<std::ops::Range<usize>> {
    let start = chunks.iter().map(|c| c.span.start).min()?;
    let end = chunks.iter().map(|c| c.span.end).max()?;
    Some(start..end)
}

/// The span of a whole field, from the comma before it to its closing brace
/// or quote, so removing it leaves the entry well formed.
fn field_span(content: &str, value: &std::ops::Range<usize>) -> Option<std::ops::Range<usize>> {
    let before = &content[..value.start];
    let eq = before.rfind('=')?;
    let comma = before[..eq].rfind(',')?;
    let mut end = value.end;
    let rest = &content[end..];
    let skipped = rest.len() - rest.trim_start().len();
    if matches!(rest.trim_start().chars().next(), Some('}') | Some('"')) {
        // Only the value's own closing delimiter, never the entry's: the
        // value opened with one just before `value.start`.
        let opener = before.trim_end().chars().last();
        if matches!(opener, Some('{') | Some('"')) {
            end += skipped + 1;
        }
    }
    Some(comma..end)
}

/// The `.bib` text as an SBL document should read it, or `None` when
/// nothing changes (or the file doesn't parse).
pub fn abbreviate_bib(content: &str) -> Option<String> {
    let bib = Bibliography::parse(content).ok()?;
    let mut edits: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    for entry in bib.iter() {
        let field = |name: &str| entry.fields.get(name);
        let text = |name: &str| field(name).map(|c| c.format_verbatim());
        let span = |name: &str| field(name).and_then(value_span);
        let is_article = matches!(entry.entry_type, biblatex::EntryType::Article);

        let journal_key = ["journaltitle", "journal"]
            .into_iter()
            .find(|k| field(k).is_some());
        if let Some(key) = journal_key {
            let full = text(key).unwrap_or_default();
            let short = text("shortjournal")
                .filter(|s| !s.trim().is_empty())
                .or_else(|| lookup(JOURNALS, &full).map(str::to_string));
            if let (Some(short), Some(at)) = (short, span(key)) {
                if short != full {
                    edits.push((at, short));
                }
            }
        }

        let number_key = ["number", "issue"].into_iter().find(|k| field(k).is_some());
        if is_article {
            // SBLHS² 6.3.1: the volume alone, without the issue, when there
            // is a volume.
            if field("volume").is_some() {
                for key in ["number", "issue"] {
                    if let Some(whole) = span(key).and_then(|v| field_span(content, &v)) {
                        edits.push((whole, String::new()));
                    }
                }
            }
        } else if let Some(series_at) = span("series") {
            let full = text("series").unwrap_or_default();
            let short = text("shortseries")
                .filter(|s| !s.trim().is_empty())
                .or_else(|| lookup(SERIES, &full).map(str::to_string))
                .unwrap_or_else(|| full.clone());
            // "WBC 24": the number follows the series with no "no.".
            let number = number_key.and_then(|k| text(k).map(|n| (k, n)));
            let written = match &number {
                Some((_, n)) if !n.trim().is_empty() => format!("{short} {}", n.trim()),
                _ => short.clone(),
            };
            if written != full {
                edits.push((series_at, written));
            }
            if let Some((key, _)) = number {
                if let Some(whole) = span(key).and_then(|v| field_span(content, &v)) {
                    edits.push((whole, String::new()));
                }
            }
        }
    }
    if edits.is_empty() {
        return None;
    }
    edits.sort_by_key(|(r, _)| r.start);
    let mut out = String::with_capacity(content.len());
    let mut pos = 0;
    for (range, text) in edits {
        if range.start < pos {
            continue;
        }
        out.push_str(&content[pos..range.start]);
        out.push_str(&text);
        pos = range.end;
    }
    out.push_str(&content[pos..]);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_journal_is_abbreviated_and_loses_its_issue() {
        let bib = "@article{j, author={Smith, John}, title={T}, journal={Journal of Biblical Literature}, volume={138}, number={2}, year={2019}}\n";
        let out = abbreviate_bib(bib).unwrap();
        assert!(out.contains("journal={JBL}"), "{out}");
        assert!(!out.contains("number"), "{out}");
        let parsed = Bibliography::parse(&out).unwrap();
        assert!(parsed.get("j").is_some());
    }

    #[test]
    fn shortjournal_wins_and_an_issue_stays_without_a_volume() {
        let bib = "@article{j, title={T}, journaltitle={The Expository Times}, shortjournal={ExpT}, number = 4, year={2019}}\n";
        let out = abbreviate_bib(bib).unwrap();
        assert!(out.contains("journaltitle={ExpT}"), "{out}");
        assert!(out.contains("number = 4"), "{out}");
    }

    #[test]
    fn a_series_number_follows_the_abbreviation() {
        let bib = "@book{w,\n  title = {Isaiah 1--33},\n  series = {Word Biblical Commentary},\n  number = {24},\n  year = {2005}\n}\n";
        let out = abbreviate_bib(bib).unwrap();
        assert!(out.contains("series = {WBC 24}"), "{out}");
        assert!(!out.contains("number"), "{out}");
        assert!(
            Bibliography::parse(&out).unwrap().get("w").is_some(),
            "{out}"
        );
    }

    #[test]
    fn an_unknown_journal_is_left_alone() {
        let bib = "@article{j, title={T}, journal={Parish Newsletter}, year={2019}}\n";
        assert!(abbreviate_bib(bib).is_none());
    }

    #[test]
    fn lookups_ignore_case_and_a_leading_the() {
        assert_eq!(lookup(JOURNALS, "the expository times"), Some("ExpTim"));
        assert_eq!(
            lookup(SERIES, "Smyth and Helwys Bible Commentary"),
            Some("SHBC")
        );
    }
}
