//! Bible references written the SBL way, and an Index of Ancient Sources.
//!
//! [`tidy`] finds references in a document's prose ("Rom. 8.28-30",
//! "Romans 8:28—30", "I Cor 13") and gives the edits that write them as the
//! SBL Handbook of Style (2nd ed.) asks: the book abbreviated when a chapter
//! follows ("Rom 8:28–30"), spelled out when it starts a sentence ("First
//! Corinthians 13"), a colon between chapter and verse and an en dash in a
//! range. [`index_helper`] is the Typst that notes each reference as the
//! document is laid out and prints them in canonical order with their pages.

use std::ops::Range;

/// One book: how many numbered books share the name (1 Samuel, 2 Samuel…;
/// 0 for an unnumbered book), its SBL abbreviation and full name without the
/// number, which part of the canon it belongs to, and other ways people write
/// it.
struct Book {
    count: u8,
    abbr: &'static str,
    name: &'static str,
    part: Part,
    aliases: &'static [&'static str],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    HebrewBible,
    Deuterocanon,
    NewTestament,
}

impl Part {
    pub fn heading(self) -> &'static str {
        match self {
            Part::HebrewBible => "Hebrew Bible/Old Testament",
            Part::Deuterocanon => "Deuterocanonical Works",
            Part::NewTestament => "New Testament",
        }
    }
}

const fn b(
    count: u8,
    abbr: &'static str,
    name: &'static str,
    part: Part,
    aliases: &'static [&'static str],
) -> Book {
    Book {
        count,
        abbr,
        name,
        part,
        aliases,
    }
}

use Part::{Deuterocanon as D, HebrewBible as H, NewTestament as N};

/// In canonical order (SBLHS² §8.3).
const BOOKS: &[Book] = &[
    b(0, "Gen", "Genesis", H, &["Gn", "Ge"]),
    b(0, "Exod", "Exodus", H, &["Ex", "Exo"]),
    b(0, "Lev", "Leviticus", H, &["Lv"]),
    b(0, "Num", "Numbers", H, &["Nm", "Nu"]),
    b(0, "Deut", "Deuteronomy", H, &["Dt"]),
    b(0, "Josh", "Joshua", H, &["Jos"]),
    b(0, "Judg", "Judges", H, &["Jdg", "Jg"]),
    b(0, "Ruth", "Ruth", H, &["Ru"]),
    b(2, "Sam", "Samuel", H, &["Sa", "Sm"]),
    b(2, "Kgs", "Kings", H, &["Ki", "Kgdms"]),
    b(2, "Chr", "Chronicles", H, &["Ch", "Chron"]),
    b(0, "Ezra", "Ezra", H, &["Ezr"]),
    b(0, "Neh", "Nehemiah", H, &["Ne"]),
    b(0, "Esth", "Esther", H, &["Est", "Es"]),
    b(0, "Job", "Job", H, &["Jb"]),
    b(0, "Ps", "Psalms", H, &["Pss", "Psalm", "Psa", "Pslm"]),
    b(0, "Prov", "Proverbs", H, &["Pr", "Prv"]),
    b(
        0,
        "Eccl",
        "Ecclesiastes",
        H,
        &["Ec", "Ecc", "Qoh", "Qoheleth"],
    ),
    b(
        0,
        "Song",
        "Song of Songs",
        H,
        &["Song of Solomon", "Canticles", "Cant"],
    ),
    b(0, "Isa", "Isaiah", H, &["Is"]),
    b(0, "Jer", "Jeremiah", H, &["Je", "Jr"]),
    b(0, "Lam", "Lamentations", H, &["La"]),
    b(0, "Ezek", "Ezekiel", H, &["Eze", "Ezk"]),
    b(0, "Dan", "Daniel", H, &["Dn", "Da"]),
    b(0, "Hos", "Hosea", H, &["Ho"]),
    b(0, "Joel", "Joel", H, &["Jl"]),
    b(0, "Amos", "Amos", H, &["Am"]),
    b(0, "Obad", "Obadiah", H, &["Ob", "Obd"]),
    b(0, "Jonah", "Jonah", H, &["Jon", "Jnh"]),
    b(0, "Mic", "Micah", H, &["Mi"]),
    b(0, "Nah", "Nahum", H, &["Na"]),
    b(0, "Hab", "Habakkuk", H, &["Hb"]),
    b(0, "Zeph", "Zephaniah", H, &["Zep", "Zp"]),
    b(0, "Hag", "Haggai", H, &["Hg"]),
    b(0, "Zech", "Zechariah", H, &["Zec", "Zc"]),
    b(0, "Mal", "Malachi", H, &["Ml"]),
    b(0, "Tob", "Tobit", D, &["Tb"]),
    b(0, "Jdt", "Judith", D, &["Jth"]),
    b(0, "Add Esth", "Additions to Esther", D, &["Rest of Esther"]),
    b(0, "Wis", "Wisdom of Solomon", D, &["Wisdom", "Ws"]),
    b(
        0,
        "Sir",
        "Sirach",
        D,
        &["Ecclesiasticus", "Ecclus", "Ben Sira"],
    ),
    b(0, "Bar", "Baruch", D, &[]),
    b(
        0,
        "Ep Jer",
        "Epistle of Jeremiah",
        D,
        &["Letter of Jeremiah", "Let Jer"],
    ),
    b(0, "Pr Azar", "Prayer of Azariah", D, &[]),
    b(0, "Sus", "Susanna", D, &[]),
    b(0, "Bel", "Bel and the Dragon", D, &[]),
    b(4, "Macc", "Maccabees", D, &["Mac", "Ma"]),
    b(2, "Esd", "Esdras", D, &[]),
    b(0, "Pr Man", "Prayer of Manasseh", D, &[]),
    b(0, "Matt", "Matthew", N, &["Mt", "Mat"]),
    b(0, "Mark", "Mark", N, &["Mk", "Mrk"]),
    b(0, "Luke", "Luke", N, &["Lk", "Luk"]),
    b(0, "John", "John", N, &["Jn", "Jhn"]),
    b(0, "Acts", "Acts", N, &["Ac"]),
    b(0, "Rom", "Romans", N, &["Ro", "Rm"]),
    b(2, "Cor", "Corinthians", N, &["Co"]),
    b(0, "Gal", "Galatians", N, &["Ga"]),
    b(0, "Eph", "Ephesians", N, &["Ep"]),
    b(0, "Phil", "Philippians", N, &["Php", "Pp"]),
    b(0, "Col", "Colossians", N, &[]),
    b(2, "Thess", "Thessalonians", N, &["Th", "Thes"]),
    b(2, "Tim", "Timothy", N, &["Ti", "Tm"]),
    b(0, "Titus", "Titus", N, &["Tit"]),
    b(0, "Phlm", "Philemon", N, &["Phm", "Philem"]),
    b(0, "Heb", "Hebrews", N, &["He"]),
    b(0, "Jas", "James", N, &["Jm"]),
    b(2, "Pet", "Peter", N, &["Pe", "Pt"]),
    b(3, "John", "John", N, &["Jn", "Jhn"]),
    b(0, "Jude", "Jude", N, &["Jud"]),
    b(
        0,
        "Rev",
        "Revelation",
        N,
        &["Re", "Rv", "Apoc", "Apocalypse"],
    ),
];

/// Names that are also ordinary words or first names. Written with only a
/// chapter after them ("Mark 4", "Job 3") they are more likely prose than a
/// reference, so they count only with a verse ("Mark 4:3").
const NEEDS_VERSE: &[&str] = &[
    "Ruth", "Job", "Amos", "Joel", "Ezra", "Song", "Mark", "John", "Luke", "Acts", "Titus", "Bar",
    "Bel", "Sir", "Wisdom", "Wis", "Numbers", "Judges", "Jon", "Hab", "Hag", "Dan", "Lam", "Mic",
    "Rev", "Sus", "Col", "Phil", "Num", "Mal", "Gal", "Pet",
];

const ORDINALS: [&str; 4] = ["First", "Second", "Third", "Fourth"];
const ROMAN: [&str; 4] = ["I", "II", "III", "IV"];
const SUFFIXED: [&str; 4] = ["1st", "2nd", "3rd", "4th"];

/// A book as cited: one of the numbered books counts as its own entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cited {
    book: usize,
    /// 1–4 for a numbered book, else 0.
    number: u8,
}

impl Cited {
    fn book(&self) -> &'static Book {
        &BOOKS[self.book]
    }

    pub fn abbr(&self) -> String {
        numbered(self.number, self.book().abbr)
    }

    pub fn name(&self) -> String {
        numbered(self.number, self.book().name)
    }

    /// How the book is written at the start of a sentence: "First Corinthians".
    pub fn spelled_out(&self) -> String {
        match self.number {
            0 => self.book().name.to_string(),
            n => format!("{} {}", ORDINALS[n as usize - 1], self.book().name),
        }
    }

    /// Books of one chapter (Obadiah, Philemon, 2–3 John, Jude…) cite verses
    /// straight after the name.
    pub fn single_chapter(&self) -> bool {
        matches!(
            (self.book().abbr, self.number),
            ("Obad", _)
                | ("Phlm", _)
                | ("Jude", _)
                | ("Ep Jer", _)
                | ("Pr Azar", _)
                | ("Sus", _)
                | ("Bel", _)
                | ("Pr Man", _)
                | ("John", 2)
                | ("John", 3)
        )
    }
}

fn numbered(n: u8, s: &str) -> String {
    if n == 0 {
        s.to_string()
    } else {
        format!("{n} {s}")
    }
}

/// Every way a book is written, longest first so "Song of Songs" wins over
/// "Song" and "1 Corinthians" over "1 Cor".
fn forms() -> &'static [(String, Cited, bool)] {
    static FORMS: std::sync::OnceLock<Vec<(String, Cited, bool)>> = std::sync::OnceLock::new();
    FORMS.get_or_init(|| {
        let mut out = Vec::new();
        for (i, book) in BOOKS.iter().enumerate() {
            let names: Vec<&str> = [book.abbr, book.name]
                .into_iter()
                .chain(book.aliases.iter().copied())
                .collect();
            if book.count == 0 {
                for n in names {
                    let loose = NEEDS_VERSE.contains(&n) || (n.len() <= 2 && n != book.abbr);
                    out.push((n.to_string(), Cited { book: i, number: 0 }, loose));
                }
                continue;
            }
            for number in 1..=book.count {
                let cited = Cited { book: i, number };
                let k = number as usize - 1;
                for n in &names {
                    for prefix in [
                        format!("{number} "),
                        format!("{number}"),
                        format!("{} ", ROMAN[k]),
                        format!("{} ", ORDINALS[k]),
                        format!("{} ", SUFFIXED[k]),
                    ] {
                        out.push((format!("{prefix}{n}"), cited, false));
                    }
                }
            }
        }
        out.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(&b.0)));
        out.dedup_by(|a, b| a.0 == b.0);
        out
    })
}

/// A reference found in the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// Bytes the whole reference covers, book to last verse.
    pub range: Range<usize>,
    pub book: Cited,
    /// The chapters and verses, written the SBL way: "8:28–30, 32; 9:1".
    pub spec: String,
    pub chapter: u32,
    pub verse: u32,
    /// More than one chapter, without verses ("Pss 1–2"): Psalms takes "Pss".
    pub several_chapters: bool,
    pub starts_sentence: bool,
    /// The space between book and chapter was `~` or a no-break space.
    pub fixed_space: Option<char>,
}

impl Reference {
    /// The reference as SBL writes it here.
    pub fn sbl(&self) -> String {
        let book = if self.starts_sentence {
            let name = self.book.spelled_out();
            if self.book.book().abbr == "Ps" && !self.several_chapters {
                "Psalm".to_string()
            } else {
                name
            }
        } else if self.book.book().abbr == "Ps" && self.several_chapters {
            "Pss".to_string()
        } else {
            self.book.abbr()
        };
        let space = self.fixed_space.map_or(" ".to_string(), String::from);
        format!("{book}{space}{}", self.spec)
    }
}

/// Every reference in the prose of a Typst document, in order. Comments,
/// raw text and the lines that set the document up (`#set`, `#let`…) are
/// left out, as are labels and citation keys.
pub fn find(text: &str) -> Vec<Reference> {
    let prose = prose_mask(text);
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if !text.is_char_boundary(i) || !prose[i] {
            i += 1;
            continue;
        }
        let before = text[..i].chars().next_back();
        if before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '@' | '<' | '_' | '#' | '/')) {
            i += 1;
            continue;
        }
        if let Some(r) = reference_at(text, i, &prose) {
            i = r.range.end;
            out.push(r);
        } else {
            i += 1;
        }
    }
    out
}

/// The edits that write every reference the SBL way, as byte ranges and
/// their new text, in order. A reference already right gets no edit.
pub fn tidy(text: &str) -> Vec<(Range<usize>, String)> {
    find(text)
        .into_iter()
        .filter_map(|r| {
            let new = r.sbl();
            (text[r.range.clone()] != new).then_some((r.range, new))
        })
        .collect()
}

/// `text` with [`tidy`]'s edits made.
pub fn apply(text: &str, edits: &[(Range<usize>, String)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (range, new) in edits {
        out.push_str(&text[at..range.start]);
        out.push_str(new);
        at = range.end;
    }
    out.push_str(&text[at..]);
    out
}

fn reference_at(text: &str, start: usize, prose: &[bool]) -> Option<Reference> {
    let rest = &text[start..];
    let (form, cited, loose) = forms()
        .iter()
        .find(|(f, ..)| rest.starts_with(f.as_str()))?;
    let mut p = start + form.len();
    // "Rom." with its full stop.
    if text[p..].starts_with('.') {
        p += 1;
    }
    let after_book = p;
    let mut fixed_space = None;
    let mut spaces = 0;
    while let Some(c) = text[p..].chars().next() {
        match c {
            ' ' => {}
            '~' | '\u{a0}' => fixed_space = Some(c),
            _ => break,
        }
        p += c.len_utf8();
        spaces += 1;
    }
    if spaces == 0 || spaces > 2 {
        return None;
    }
    let mut spec = String::new();
    let (chapter, n) = number(&text[p..])?;
    p += n;
    spec.push_str(&chapter.to_string());
    let mut verse = 0;
    if let Some((v, n)) = verse_part(&text[p..]) {
        verse = v.0;
        spec.push(':');
        spec.push_str(&v.1);
        p += n;
    } else if *loose {
        return None;
    }
    let mut several_chapters = false;
    let mut has_verse = verse > 0;
    loop {
        let here = &text[p..];
        if let Some((written, n)) = range_part(here) {
            if !has_verse && !written.contains(':') {
                several_chapters = true;
            }
            spec.push('–');
            spec.push_str(&written);
            p += n;
            continue;
        }
        if let Some((written, n)) = list_part(here) {
            spec.push_str(", ");
            spec.push_str(&written);
            if written.contains(':') {
                has_verse = true;
            }
            p += n;
            continue;
        }
        if let Some((written, n)) = next_chapter_part(here) {
            spec.push_str("; ");
            spec.push_str(&written);
            has_verse = true;
            p += n;
            continue;
        }
        break;
    }
    if text[p..]
        .chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric())
    {
        return None;
    }
    if !prose[start..p].iter().all(|&x| x) {
        return None;
    }
    let single = cited.single_chapter() && verse == 0;
    let _ = after_book;
    Some(Reference {
        range: start..p,
        book: *cited,
        spec,
        chapter: if single { 1 } else { chapter },
        verse: if single { chapter } else { verse },
        several_chapters,
        starts_sentence: starts_sentence(&text[..start]),
        fixed_space,
    })
}

/// 1–3 digits, not followed by another digit.
fn number(s: &str) -> Option<(u32, usize)> {
    let n = s.bytes().take_while(u8::is_ascii_digit).count();
    if n == 0 || n > 3 {
        return None;
    }
    Some((s[..n].parse().ok()?, n))
}

/// ":28" or ".28", with an optional part letter ("28a"). Gives the verse
/// number, the verse as written ("28a") and the bytes read.
fn verse_part(s: &str) -> Option<((u32, String), usize)> {
    let sep = s.chars().next()?;
    if sep != ':' && sep != '.' {
        return None;
    }
    let (v, n) = number(&s[1..])?;
    let mut written = v.to_string();
    let mut used = 1 + n;
    if let Some(c) = s[used..].chars().next() {
        if matches!(c, 'a'..='c')
            && !s[used + 1..]
                .chars()
                .next()
                .is_some_and(|d| d.is_alphanumeric())
        {
            written.push(c);
            used += 1;
        }
    }
    Some(((v, written), used))
}

/// A chapter or chapter:verse, as written after a dash or comma.
fn place(s: &str) -> Option<(String, usize)> {
    let (n, mut used) = number(s)?;
    let mut written = n.to_string();
    if let Some(((_, v), m)) = verse_part(&s[used..]) {
        written.push(':');
        written.push_str(&v);
        used += m;
    } else if let Some(c) = s[used..].chars().next() {
        if matches!(c, 'a'..='c')
            && !s[used + 1..]
                .chars()
                .next()
                .is_some_and(|d| d.is_alphanumeric())
        {
            written.push(c);
            used += 1;
        }
    }
    Some((written, used))
}

/// "-30", "–30", "--30", "—9:2", " - 30".
fn range_part(s: &str) -> Option<(String, usize)> {
    let trimmed = s.trim_start_matches(' ');
    let mut used = s.len() - trimmed.len();
    let dash = ["--", "-", "–", "—"]
        .into_iter()
        .find(|d| trimmed.starts_with(d))?;
    used += dash.len();
    let after = &s[used..];
    let t = after.trim_start_matches(' ');
    used += after.len() - t.len();
    let (written, n) = place(t)?;
    Some((written, used + n))
}

/// ", 32" or ",32": another verse or verse range in the same chapter. A
/// four-digit number (a year) ends the reference instead.
fn list_part(s: &str) -> Option<(String, usize)> {
    let rest = s.strip_prefix(',')?;
    let t = rest.trim_start_matches(' ');
    let used = 1 + rest.len() - t.len();
    if used > 2 {
        return None;
    }
    let (mut written, n) = place(t)?;
    let mut total = used + n;
    if let Some((r, m)) = range_part(&s[total..]) {
        written.push('–');
        written.push_str(&r);
        total += m;
    }
    Some((written, total))
}

/// "; 9:1": a verse in a later chapter of the same book. Needs the colon, so
/// "Rom 8:28; 1 Cor 2:9" and "Rom 8:28; see also…" end where they should.
fn next_chapter_part(s: &str) -> Option<(String, usize)> {
    let rest = s.strip_prefix(';')?;
    let t = rest.trim_start_matches(' ');
    let used = 1 + rest.len() - t.len();
    let (written, n) = place(t)?;
    if !written.contains(':') {
        return None;
    }
    Some((written, used + n))
}

/// Whether text ending here leaves the next word at the start of a sentence:
/// after a full stop, question or exclamation mark, at the start of a
/// paragraph, a heading or a list item. Not inside brackets or straight after
/// `[`, where a note or a parenthesis starts but a sentence may not.
fn starts_sentence(before: &str) -> bool {
    let trimmed = before.trim_end_matches([' ', '\t']);
    if trimmed.is_empty() {
        return true;
    }
    if let Some(upto) = trimmed.strip_suffix('\n') {
        let line_start = upto.rfind('\n').map_or(0, |p| p + 1);
        let previous = upto[line_start..].trim();
        return previous.is_empty()
            || previous.starts_with('=')
            || previous.ends_with(['.', '?', '!']);
    }
    let line_start = trimmed.rfind('\n').map_or(0, |p| p + 1);
    let line = trimmed[line_start..].trim_start();
    if !line.is_empty() && line.chars().all(|c| c == '=') {
        return true;
    }
    let last = trimmed.chars().next_back();
    let quoted_end = trimmed
        .trim_end_matches(['"', '\'', '”', '’', ')'])
        .ends_with(['.', '?', '!']);
    match last {
        Some('.' | '?' | '!') => !ends_with_abbreviation(trimmed),
        Some('"' | '\'' | '”' | '’') => quoted_end,
        _ => false,
    }
}

/// "cf." and "e.g." end with a full stop but don't end a sentence.
fn ends_with_abbreviation(s: &str) -> bool {
    let word = s
        .rsplit(|c: char| c.is_whitespace() || c == '(' || c == '[')
        .next()
        .unwrap_or("")
        .to_lowercase();
    matches!(
        word.as_str(),
        "cf." | "e.g." | "i.e." | "see." | "esp." | "vol." | "p." | "pp." | "ch." | "v." | "vv."
    ) || forms()
        .iter()
        .any(|(f, ..)| word == format!("{}.", f.to_lowercase()))
}

/// Which bytes are prose a reference could be in.
fn prose_mask(text: &str) -> Vec<bool> {
    let mut mask = vec![true; text.len()];
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut line_start = true;
    while i < bytes.len() {
        if !text.is_char_boundary(i) {
            i += 1;
            continue;
        }
        if line_start {
            let indent = text[i..]
                .bytes()
                .take_while(|b| *b == b' ' || *b == b'\t')
                .count();
            let line = &text[i + indent..];
            let setup = [
                "#set ",
                "#let ",
                "#show",
                "#import",
                "#include",
                "#bibliography",
            ]
            .iter()
            .any(|p| line.starts_with(p));
            if setup {
                // The whole definition, over as many lines as its brackets run.
                let end = definition_end(text, i + indent);
                mask[i..end].iter_mut().for_each(|m| *m = false);
                i = end;
                continue;
            }
        }
        line_start = false;
        let rest = &text[i..];
        let skip = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            rest.find("*/").map_or(rest.len(), |e| e + 2)
        } else if let Some(raw) = rest.strip_prefix("```") {
            raw.find("```").map_or(rest.len(), |e| e + 6)
        } else if let Some(raw) = rest.strip_prefix('`') {
            raw.find('`').map_or(rest.len(), |e| e + 2)
        } else if let Some(label) = rest.strip_prefix('<') {
            // A label: <rom-8>.
            let n = label
                .find(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.')))
                .unwrap_or(label.len());
            if label[n..].starts_with('>') {
                n + 2
            } else {
                1
            }
        } else if rest.starts_with("\"") && in_code_call(&text[..i]) {
            rest[1..].find('"').map_or(rest.len(), |e| e + 2)
        } else {
            0
        };
        if skip > 0 {
            mask[i..i + skip].iter_mut().for_each(|m| *m = false);
            i += skip;
        } else {
            if bytes[i] == b'\n' {
                line_start = true;
            }
            i += 1;
        }
    }
    mask
}

/// Where a setup line that starts at `from` ends: the end of its line, or of
/// the line where the brackets it opens close. Brackets inside strings and
/// comments don't count.
fn definition_end(text: &str, from: usize) -> usize {
    let mut depth = 0i32;
    let mut in_string = false;
    let mut chars = text[from..].char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if in_string {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '/' if text[from + i..].starts_with("//") => {
                while chars.peek().is_some_and(|(_, c)| *c != '\n') {
                    chars.next();
                }
            }
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '\n' if depth <= 0 => return from + i,
            _ => {}
        }
    }
    text.len()
}

/// Inside the parentheses of a `#func(` call on this line, where a quoted
/// string is an argument, not prose.
fn in_code_call(before: &str) -> bool {
    let line = &before[before.rfind('\n').map_or(0, |p| p + 1)..];
    let mut depth = 0i32;
    let mut code = false;
    for (i, c) in line.char_indices() {
        match c {
            '(' if code || line[..i].ends_with(|c: char| c.is_alphanumeric() || c == '-') => {
                depth += 1;
                code = true;
            }
            ')' if depth > 0 => depth -= 1,
            '[' if depth > 0 => {}
            _ => {}
        }
    }
    depth > 0
}

// ── The index ────────────────────────────────────────────────────────────────

/// The words that start the helper in a document, for finding it again.
pub const HELPER_HEAD: &str = "// Index of ancient sources.";
pub const SHOW_LINE: &str = "#show: scripture-refs";
pub const INDEX_CALL: &str = "#index-of-ancient-sources()";

/// The forms the index recognises: SBL abbreviations and full names, since
/// [`tidy`] writes references in one or the other. Grouped so the regex can
/// ask for a verse after the names that need one.
fn index_forms() -> (Vec<String>, Vec<String>) {
    let (mut strict, mut loose) = (Vec::new(), Vec::new());
    for (i, book) in BOOKS.iter().enumerate() {
        let numbers: Vec<u8> = if book.count == 0 {
            vec![0]
        } else {
            (1..=book.count).collect()
        };
        for number in numbers {
            let c = Cited { book: i, number };
            let mut names = vec![c.abbr(), c.name(), c.spelled_out()];
            if book.abbr == "Ps" {
                names.extend(["Pss".into(), "Psalm".into()]);
            }
            for n in names {
                let needs_verse = number == 0 && NEEDS_VERSE.contains(&n.as_str());
                let list = if needs_verse { &mut loose } else { &mut strict };
                if !list.contains(&n) {
                    list.push(n);
                }
            }
        }
    }
    for l in [&mut strict, &mut loose] {
        l.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
    }
    (strict, loose)
}

/// The regex the index's show rule looks for, in Rust regex syntax.
pub fn index_regex() -> String {
    let (strict, loose) = index_forms();
    let alt = |l: &[String]| {
        l.iter()
            .map(|n| regex::escape(n).replace(' ', "[ \\x{a0}]"))
            .collect::<Vec<_>>()
            .join("|")
    };
    let sp = "[ \\x{a0}]";
    let v = "(?:[:.]\\d{1,3}[a-c]?)";
    let place = format!("\\d{{1,3}}{v}?");
    let range = format!("(?:{sp}?[-–—]{sp}?{place})");
    let list = format!("(?:,{sp}?{place}{range}?)");
    let more = format!("(?:;{sp}\\d{{1,3}}:\\d{{1,3}}[a-c]?{range}?{list}*)");
    format!(
        "\\b(?:(?:{}){sp}\\d{{1,3}}{v}?|(?:{}){sp}\\d{{1,3}}{v}){range}?{list}*{more}*",
        alt(&strict),
        alt(&loose)
    )
}

/// The Typst that makes the index work: `#show: scripture-refs` near the top
/// notes each reference as the document is laid out (not in the
/// bibliography, the table of contents or the index itself), and
/// `#index-of-ancient-sources()` prints them in canonical order under
/// Hebrew Bible, Deuterocanonical Works and New Testament, with their pages.
pub fn index_helper() -> String {
    let mut books = Vec::new();
    let mut parts = Vec::new();
    let mut last_part = None;
    for (i, book) in BOOKS.iter().enumerate() {
        let numbers: Vec<u8> = if book.count == 0 {
            vec![0]
        } else {
            (1..=book.count).collect()
        };
        for number in numbers {
            let c = Cited { book: i, number };
            if last_part != Some(book.part) {
                parts.push(format!("({}, \"{}\")", books.len(), book.part.heading()));
                last_part = Some(book.part);
            }
            let mut forms = vec![c.abbr(), c.name()];
            if book.abbr == "Ps" {
                forms.extend(["Pss".into(), "Psalm".into()]);
            }
            books.push(format!(
                "({})",
                forms
                    .iter()
                    .map(|f| format!("\"{f}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    let mut book_lines = String::new();
    let mut line = String::from(" ");
    for entry in books {
        if line.len() + entry.len() > 96 {
            book_lines.push_str(line.trim_end());
            book_lines.push('\n');
            line = String::from(" ");
        }
        line.push(' ');
        line.push_str(&entry);
        line.push(',');
    }
    book_lines.push_str(line.trim_end());
    let typst_regex = index_regex().replace('\\', "\\\\");
    format!(
        r#"{HELPER_HEAD} The show rule below the setup notes each Bible reference written
// the SBL way; the index call at the end of the document lists them in canonical order with their pages.
#let zk-scripture-books = (
{book_lines}
)
#let zk-scripture-parts = ({parts})
#let zk-scripture-key(s) = {{
  let k = lower(s.replace(regex("[ .\u{{a0}}]+"), " ").trim())
  for (w, d) in (("first ", "1 "), ("second ", "2 "), ("third ", "3 "), ("fourth ", "4 ")) {{
    if k.starts-with(w) {{ k = d + k.slice(w.len()) }}
  }}
  k
}}
#let zk-scripture-lookup = {{
  let d = (:)
  for (i, forms) in zk-scripture-books.enumerate() {{
    for f in forms {{ d.insert(zk-scripture-key(f), i) }}
  }}
  d
}}
#let zk-scripture-quiet = state("zk-scripture-quiet", false)
#let zk-scripture-hush(it) = zk-scripture-quiet.update(true) + it + zk-scripture-quiet.update(false)
#let scripture-refs(body) = {{
  show bibliography: zk-scripture-hush
  show outline: zk-scripture-hush
  show regex("{typst_regex}"): it => {{
    let m = it.text.match(regex("^(.+?)[ \u{{a0}}](\\d.*)$"))
    let i = if m == none {{ none }} else {{ zk-scripture-lookup.at(zk-scripture-key(m.captures.at(0)), default: none) }}
    if i == none {{ return it }}
    let spec = m.captures.at(1)
    it + context if not zk-scripture-quiet.get() [#metadata((book: i, spec: spec))<zk-scripture>]
  }}
  body
}}
#let index-of-ancient-sources(title: [Index of Ancient Sources]) = context {{
  // Bible references, and Josephus, Philo, rabbinic and early Christian works
  // cited with the ancient sources helper's #src, which describe themselves.
  let found = query(<zk-scripture>)
  let others = query(<zk-ancient>)
  if found.len() + others.len() == 0 {{ return }}
  let page-of(loc) = {{
    let pattern = loc.page-numbering()
    numbering(if pattern == none {{ "1" }} else {{ pattern }}, ..counter(page).at(loc))
  }}
  let items = ()
  for f in found {{
    let v = f.value
    let spec = v.spec.replace(regex("[-—]"), "–").replace(".", ":")
    let label = zk-scripture-books.at(v.book).at(0) + " " + spec
    let n = spec.match(regex("^(\\d+)(?::(\\d+))?"))
    let key = v.book * 1000000 + int(n.captures.at(0)) * 1000 + if n.captures.at(1) == none {{ 0 }} else {{ int(n.captures.at(1)) }}
    let part = zk-scripture-parts.filter(x => x.at(0) <= v.book).last().at(1)
    items.push((id: label, key: key, part: part, label: label, loc: f.location()))
  }}
  for f in others {{
    let v = f.value
    items.push((id: v.id, key: v.key, part: v.part, label: v.short, loc: f.location()))
  }}
  let entries = (:)
  for it in items {{
    let e = entries.at(it.id, default: (key: it.key, part: it.part, label: it.label, pages: ()))
    let page = page-of(it.loc)
    if page not in e.pages {{ e.pages.push(page) }}
    entries.insert(it.id, e)
  }}
  heading(numbering: none, title)
  zk-scripture-quiet.update(true)
  let part = none
  for e in entries.values().sorted(key: e => e.key) {{
    if e.part != part {{
      part = e.part
      heading(level: 2, numbering: none, outlined: false, bookmarked: false, part)
    }}
    block(spacing: 0.5em, e.label + box(width: 1fr, repeat(gap: 0.3em)[.]) + e.pages.join(", "))
  }}
  zk-scripture-quiet.update(false)
}}"#,
        parts = parts.join(", "),
    )
}

/// The edits that set the index up in `text`: references tidied, the helper
/// and its `#show` line added to the setup (where `#scratch` and `#rem` go),
/// and the index printed at the end, after the bibliography. Parts already
/// there are left as they are, so running it again changes nothing.
pub fn index_edits(text: &str) -> Vec<(Range<usize>, String)> {
    let mut edits = tidy(text);
    let has_line = |line: &str| text.lines().any(|l| l.trim() == line);
    if !text.contains(HELPER_HEAD) {
        let at = setup_end(text);
        edits.push((at..at, format!("{}\n{SHOW_LINE}\n", index_helper())));
    } else if !has_line(SHOW_LINE) {
        let at = helper_end(text).unwrap_or_else(|| setup_end(text));
        edits.push((at..at, format!("{SHOW_LINE}\n")));
    }
    if !has_line(INDEX_CALL) {
        let lead = if text.ends_with('\n') { "\n" } else { "\n\n" };
        edits.push((text.len()..text.len(), format!("{lead}{INDEX_CALL}\n")));
    }
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    edits
}

/// `text` with [`index_edits`] made.
#[cfg(test)]
pub fn add_index(text: &str) -> String {
    apply(text, &index_edits(text))
}

/// Just after the helper's last line, where its show line belongs.
fn helper_end(text: &str) -> Option<usize> {
    let start = text.find(HELPER_HEAD)?;
    let def = text[start..].find("#let index-of-ancient-sources(")? + start;
    let close = text[def..].find("\n}")? + def + 2;
    Some(
        text[close..]
            .find('\n')
            .map_or(text.len(), |n| close + n + 1),
    )
}

/// Where the document's setup ends: before Zerkalo's template end marker,
/// or else after the opening run of `#import`/`#set`/`#let`/`#show` lines.
pub(crate) fn setup_end(text: &str) -> usize {
    if let Some(p) = text.find("// ZERKALO-TEMPLATE-END") {
        return text[..p].rfind('\n').map_or(0, |nl| nl + 1);
    }
    let mut at = 0;
    let mut depth = 0i32;
    for line in text.split_inclusive('\n') {
        let t = line.trim_start();
        let setup = depth > 0
            || t.starts_with("#import")
            || t.starts_with("#set ")
            || t.starts_with("#let ")
            || t.starts_with("#show")
            || t.starts_with("//")
            || t.trim().is_empty() && at > 0;
        if !setup {
            break;
        }
        for c in line.chars() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
        }
        at += line.len();
    }
    // Leave a blank line before the body where there is one.
    at
}

/// Translations a paper might name, so it says which one it quotes.
pub const TRANSLATIONS: &[&str] = &[
    "NRSVue",
    "NRSV",
    "RSV",
    "ESV",
    "NIV",
    "KJV",
    "NKJV",
    "NASB",
    "CEB",
    "NJPS",
    "JPS",
    "NAB",
    "NABRE",
    "REB",
    "NJB",
    "JB",
    "NET",
    "NLT",
    "CSB",
    "HCSB",
    "LXX",
    "MT",
    "NA28",
    "UBS5",
    "BHS",
    "BHQ",
    "my translation",
    "my own translation",
    "author's translation",
    "translation mine",
    "translations are mine",
    "translations mine",
];

/// Whether the document names a translation anywhere.
pub fn names_a_translation(text: &str) -> bool {
    TRANSLATIONS.iter().any(|t| {
        text.match_indices(t).any(|(i, _)| {
            let before = text[..i].chars().next_back();
            let after = text[i + t.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tidied(s: &str) -> String {
        apply(s, &tidy(s))
    }

    #[test]
    fn references_are_written_the_sbl_way() {
        assert_eq!(
            tidied("as in Rom. 8.28-30 and 1 Corinthians 13 and Gen 1:1—2:4a."),
            "as in Rom 8:28–30 and 1 Cor 13 and Gen 1:1–2:4a."
        );
        assert_eq!(
            tidied("see Matt 5:3,5, 7 - 9; 6:1 and Isaiah 40:1."),
            "see Matt 5:3, 5, 7–9; 6:1 and Isa 40:1."
        );
        assert_eq!(
            tidied("compare II Cor 4:7 with Ps 23"),
            "compare 2 Cor 4:7 with Ps 23"
        );
    }

    #[test]
    fn a_book_that_starts_a_sentence_is_spelled_out() {
        assert_eq!(
            tidied("That is clear. 1 Cor 13:4 says so. Rom 8 too."),
            "That is clear. First Corinthians 13:4 says so. Romans 8 too."
        );
        assert_eq!(tidied("Ps 23 is short."), "Psalm 23 is short.");
        assert_eq!(tidied("(cf. Rom. 8:28)"), "(cf. Rom 8:28)");
        assert_eq!(
            tidied("= Exegesis\nGen 1:1 opens."),
            "= Exegesis\nGenesis 1:1 opens."
        );
    }

    #[test]
    fn several_psalms_are_pss() {
        assert_eq!(tidied("in Psalms 1-2"), "in Pss 1–2");
        assert_eq!(tidied("in Psalm 23:1"), "in Ps 23:1");
    }

    #[test]
    fn already_right_references_are_left_alone() {
        let s = "As Rom 8:28–30 and 1 Cor 13 show; Pss 1–2.";
        assert!(tidy(s).is_empty(), "{:?}", tidy(s));
        let s = "Romans 8:28 opens it. John 3:16 too.";
        assert!(tidy(s).is_empty(), "{:?}", tidy(s));
    }

    #[test]
    fn ordinary_words_and_names_are_not_references() {
        for s in [
            "Mark 4 people for the job.",
            "a Job 3 times",
            "I wrote Is 4 times",
            "Acts 2019 conference",
            "see Rom 8, 2019 was hard",
            "@rom8:28 and <gen-1:1>",
            "Romania 3:4",
        ] {
            let found = find(s);
            assert!(
                found.iter().all(|r| !s[r.range.clone()].contains("2019")),
                "{s}: {found:?}"
            );
            if !s.starts_with("see Rom") {
                assert!(found.is_empty(), "{s}: {found:?}");
            }
        }
        assert_eq!(find("Mark 4:3 says")[0].spec, "4:3");
        assert_eq!(
            tidied("see Rom 8, 2019 was hard"),
            "see Rom 8, 2019 was hard"
        );
    }

    #[test]
    fn code_comments_and_raw_text_are_left_alone() {
        let s = "#set page(header: [Rom. 8.28])\n// Rom. 8.28\n`Rom. 8.28` and #cite(<k>, supplement: \"Rom. 8.28\")\nBut Rom. 8.28 here.\n";
        let edits = tidy(s);
        assert_eq!(edits.len(), 1, "{edits:?}");
        assert!(tidied(s).ends_with("But Rom 8:28 here.\n"));
    }

    #[test]
    fn a_one_chapter_book_cites_its_verse() {
        let r = &find("see Jude 6 and Phlm 10")[0];
        assert_eq!((r.chapter, r.verse), (1, 6));
    }

    #[test]
    fn the_index_regex_is_valid_and_finds_tidy_references() {
        let re = regex::Regex::new(&index_regex()).unwrap();
        let s = "First Corinthians 13:4–7 and Rom 8:28, 30; 9:1 and Pss 1–2 but not Mark 4 people.";
        let found: Vec<&str> = re.find_iter(s).map(|m| m.as_str()).collect();
        assert_eq!(
            found,
            ["First Corinthians 13:4–7", "Rom 8:28, 30; 9:1", "Pss 1–2"]
        );
    }

    #[test]
    fn adding_the_index_twice_changes_nothing_more() {
        let doc = "#set page(numbering: \"1\")\n\nAs Rom. 8.28 says.\n";
        let once = add_index(doc);
        assert!(once.contains(SHOW_LINE) && once.contains(INDEX_CALL));
        assert!(once.contains("As Rom 8:28 says."));
        assert!(once.find(SHOW_LINE) < once.find("As Rom"));
        assert_eq!(add_index(&once), once);
    }

    #[test]
    fn a_translation_is_noticed_when_named() {
        assert!(names_a_translation("Quotations follow the NRSVue."));
        assert!(names_a_translation("(my translation)"));
        assert!(!names_a_translation("ANRSVue NIVEA"));
    }

    #[test]
    fn the_index_lists_references_in_canonical_order_with_pages() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.typ");
        let doc = add_index(
            "#set page(numbering: \"1\", height: 12cm)\n\n\
             As Rom. 8.28 says, and 1 Cor 13:4--7.\n#pagebreak()\n\
             Gen 1:1 comes first. So does Rom 8:28 again.#footnote[See Ps 23.]\n",
        );
        std::fs::write(&path, &doc).unwrap();
        let (_, _, sync) = crate::compiler::compile_to_rgba_pages(
            &path,
            0.1,
            &Default::default(),
            &Default::default(),
            None,
        )
        .unwrap();
        let layer = sync.text_layer();
        let (a, b) = layer.everything().unwrap();
        let text = layer.text_between(a, b);
        let index = &text[text.find("Index of Ancient Sources").expect(&text)..];
        let at = |s: &str| {
            index
                .find(s)
                .unwrap_or_else(|| panic!("{s} not in {index}"))
        };
        assert!(at("Hebrew Bible/Old Testament") < at("Gen 1:1"));
        assert!(at("Gen 1:1") < at("Ps 23"));
        assert!(at("Ps 23") < at("New Testament"));
        assert!(at("New Testament") < at("Rom 8:28"));
        assert!(at("Rom 8:28") < at("1 Cor 13:4–7"));
        let rom = &index[at("Rom 8:28")..];
        let line = &rom[..rom.find('\n').unwrap_or(rom.len())];
        assert!(line.trim_end().ends_with("1, 2"), "{line:?}");
        assert_eq!(index.matches("Rom 8:28").count(), 1, "{index}");
    }
}
