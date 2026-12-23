// cv-helpers.typ — renders Skrizhal CV elements in Zerkalo's CV mode.
//
// Made available automatically (no on-disk copy needed) whenever a
// document's cv_elements_path resolves: Zerkalo injects this file's content
// at the virtual path "cv-helpers.typ" next to the document, and the actual
// CV data as a YAML string via `sys.inputs.at("skrizhal-cv-data")` — see
// `effective_cv_elements` in src/ui/app_window.rs. Bring the functions below
// into scope with:
//
//   #import "cv-helpers.typ": cv-entry, cv-section
//
// Categories are canonical Title Case strings ("Ministry Position", not
// "ministry-position") — see skrizhal-core's registry.
//
// Every renderer below takes a `style` string — "modern" | "academic" |
// "classic" | "sidebar", or one of the designs in cv-design-styles — matching the CV_STYLE constant that "New from
// Template" writes into the document, so `#cv-section(..., style: CV_STYLE)`
// picks up the same per-style formatting the old hand-written #job/#edu/
// #award/#presentation functions used to.

#let cv-data = {
  let raw = sys.inputs.at("skrizhal-cv-data", default: "")
  if raw == "" { (:) } else { yaml(bytes(raw)) }
}

// "2020" -> "2020"; "2020-01/2022-12" -> "2020-01 – 2022-12";
// "2023/" (ongoing) -> "2023 – Present". Matches Skrizhal's stored format
// exactly (a single value, a closed range, or an open-ended range).
#let cv-date-text(date) = {
  if date == none or date == "" { return none }
  // An unquoted single-year date (`date: 2020`) parses as a Typst integer,
  // not a string — unlike skrizhal-core's Rust YAML parsing, which
  // round-trips through text specifically to coerce this leniently (see
  // skrizhal-core's parse_str). Coerce here too so `.split` doesn't fail.
  let date = str(date)
  let parts = date.split("/")
  if parts.len() == 1 {
    parts.at(0)
  } else if parts.at(1) == "" {
    parts.at(0) + " – Present"
  } else {
    parts.at(0) + " – " + parts.at(1)
  }
}

// Accent/muted/dim colors per style — "modern" gets a blue accent, the
// others stay black/gray-scale. Mirrors the CV_STYLE-derived color lets
// "New from Template" used to write directly into the document.
#let cv-palette(style) = (
  accent: if style == "modern" { rgb("#2a5298") } else { black },
  muted: if style == "modern" { rgb("#555555") } else { luma(90) },
  dim: if style == "modern" { rgb("#888888") } else { luma(130) },
)

// Which visual shape a category renders as. Unrecognized categories fall
// back to the generic "job" shape (title / organization / date / bullets),
// which fits most freeform categories fine.
//
// Case-insensitive: Skrizhal's category field is free-text (with a
// suggestion popover, not a hard enum), and skrizhal-core's own registry
// lookup is deliberately case-insensitive so a hand-typed "education"
// still resolves — this needs to match that leniency, or a
// differently-cased category silently renders with the wrong shape.
#let cv-shape-for-category(category) = {
  let c = lower(category)
  if c == "education" { "edu" }
  else if c in ("award", "certification") { "award" }
  else if c in ("publication", "presentation") { "presentation" }
  else if c == "language skill" { "tag" }
  else { "job" }
}

// Bullet list from a Skrizhal `description` field, or `none` if empty —
// shared by every shape below so each just asks for "the description block".
//
// Skrizhal's schema deliberately allows `description` to be a single scalar
// string as shorthand for a one-line list (see skrizhal-core's `OneOrMany`) —
// Typst's yaml() reader then hands this a str, not an array, which has no
// .map() method. Normalize to an array first so a single-line description
// doesn't crash every CV style (modern/academic/classic/sidebar all share
// this helper).
#let cv-desc-block(entry) = {
  let raw = entry.at("description", default: ())
  let items = if type(raw) == str { (raw,) } else { raw }
  if items.len() == 0 { none } else { list(..items.map(d => [#d])) }
}

// ══ CV designs ═══════════════════════════════════════════════════════════
//
// Eight full designs beyond the four original styles: Ledger, Timeline,
// Folio, Compact, Margin, Broadsheet, Chancel and Typescript. Unlike the
// original four — whose page setup, header and #section helper are written
// into the document by "New from Template" — a design keeps all of that
// here, so switching CV_STYLE between designs needs no regeneration. The
// document only calls in:
//
//   #show: cv-design-page.with(CV_STYLE)      page, fonts, footer
//   cv-design-heading(CV_STYLE, title)        from its #section helper
//   cv-design-header(CV_STYLE, name: ..)      name and contact block
//
// and #cv-section / #cv-profile dispatch here for entries. Every design
// shows the Skrizhal fields the original four leave out: location, degree,
// field-of-study, venue, event-name, role, proficiency, author, doi, url.

#let cv-design-styles = ("ledger", "timeline", "folio", "compact", "margin", "broadsheet", "chancel", "typescript")
#let cv-is-design(style) = style in cv-design-styles

// Folio's sidebar draws headings and entries differently from its main
// column; the column helper flips this while laying the sidebar out.
#let cv-side = state("zerkalo-cv-side", false)
// The name, for running footers (the header records it).
#let cv-name-state = state("zerkalo-cv-name", "")

#let cv-sans = ("Adwaita Sans", "Inter", "Cantarell", "DejaVu Sans")
#let cv-mono = ("Adwaita Mono", "DejaVu Sans Mono")

// ── Entry plumbing ───────────────────────────────────────────────────────

#let cv-k-months = ("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")
#let cv-k-months-long = ("January", "February", "March", "April", "May", "June",
  "July", "August", "September", "October", "November", "December")

// "2024" -> "2024"; "2024-09" -> "Sep 2024"; "2024-09-15" -> "15 Sep 2024".
// `months`: "short", "long" or "numeric" (keeps Skrizhal's "2024-09").
#let cv-k-point(p, months: "short") = {
  let p = str(p).trim()
  if p == "" { return "" }
  let bits = p.split("-")
  if bits.len() == 1 or months == "numeric" { return p }
  let m = int(bits.at(1))
  if m < 1 or m > 12 { return p }
  let name = if months == "long" { cv-k-months-long.at(m - 1) } else { cv-k-months.at(m - 1) }
  if bits.len() >= 3 { str(int(bits.at(2))) + " " + name + " " + bits.at(0) } else { name + " " + bits.at(0) }
}

#let cv-k-date(d, months: "short", sep: " – ", ongoing: "present") = {
  if d == none { return none }
  let d = str(d).trim()
  if d == "" { return none }
  let parts = d.split("/")
  if parts.len() == 1 { return cv-k-point(parts.at(0), months: months) }
  let a = cv-k-point(parts.at(0), months: months)
  let b = if parts.at(1).trim() == "" { ongoing } else { cv-k-point(parts.at(1), months: months) }
  a + sep + b
}

#let cv-k-years(d, sep: " – ", ongoing: "") = {
  if d == none { return none }
  let d = str(d).trim()
  if d == "" { return none }
  let parts = d.split("/")
  let y(p) = p.trim().split("-").at(0)
  if parts.len() == 1 { return y(parts.at(0)) }
  let a = y(parts.at(0))
  let b = if parts.at(1).trim() == "" { ongoing } else { y(parts.at(1)) }
  if a == b { a } else { a + sep + b }
}

#let cv-k-shape(category) = {
  let c = lower(category)
  if c == "education" { "edu" }
  else if c in ("award", "certification") { "award" }
  else if c == "publication" { "pub" }
  else if c == "presentation" { "pres" }
  else if c == "language skill" { "lang" }
  else if c in ("service", "committee appointment") { "role" }
  else { "job" }
}

#let cv-k-list(v) = if v == none { () } else if type(v) == array { v.map(str) } else { (str(v),) }

#let cv-k-opt(entry, field) = {
  let v = entry.at(field, default: none)
  if v == none { none } else {
    let s = str(v).trim()
    if s == "" { none } else { s }
  }
}

// Proficiency as 0–5 for dot meters: plain words and CEFR levels.
#let cv-k-level(p) = {
  if p == none { return none }
  let p = lower(p)
  if p.contains("native") or p.contains("mother") or p.contains("c2") or p.contains("bilingual") { 5 }
  else if p.contains("fluent") or p.contains("c1") or p.contains("advanced") or p.contains("professional") { 4 }
  else if p.contains("b2") or p.contains("upper") or p.contains("intermediate") or p.contains("b1") or p.contains("conversational") { 3 }
  else if p.contains("reading") or p.contains("a2") or p.contains("elementary") or p.contains("basic") { 2 }
  else if p.contains("a1") or p.contains("beginner") { 1 }
  else { 3 }
}

// One raw Skrizhal entry as a tidy dictionary with every field it can carry.
#let cv-k-norm(entry, key: "") = {
  let category = str(entry.at("category", default: entry.at("type", default: "")))
  let shape = cv-k-shape(category)
  let date = entry.at("date", default: none)
  let date = if date == none { none } else { str(date) }
  (
    key: key,
    category: category,
    shape: shape,
    title: str(entry.at("title", default: key)),
    org: cv-k-opt(entry, "organization"),
    location: cv-k-opt(entry, "location"),
    raw-date: date,
    ongoing: date != none and date.contains("/") and date.split("/").at(1).trim() == "",
    desc: cv-k-list(entry.at("description", default: none)),
    tags: cv-k-list(entry.at("tags", default: none)),
    degree: cv-k-opt(entry, "degree"),
    field: cv-k-opt(entry, "field-of-study"),
    venue: cv-k-opt(entry, "venue"),
    event: cv-k-opt(entry, "event-name"),
    role: cv-k-opt(entry, "role"),
    language: if shape == "lang" { cv-k-opt(entry, "language") } else { none },
    proficiency: cv-k-opt(entry, "proficiency"),
    level: cv-k-level(cv-k-opt(entry, "proficiency")),
    authors: cv-k-list(entry.at("author", default: none)),
    doi: cv-k-opt(entry, "doi"),
    url: cv-k-opt(entry, "url"),
  )
}

#let cv-k-headline(e) = {
  if e.shape == "edu" and e.degree != none { e.degree }
  else if e.shape == "lang" and e.language != none { e.language }
  else { e.title }
}

#let cv-k-where(e, sep: ", ") = {
  let bits = (e.org, e.location).filter(x => x != none)
  if bits.len() == 0 { none } else { bits.join(sep) }
}

#let cv-k-authors(e) = {
  let a = e.authors
  if a.len() == 0 { none }
  else if a.len() == 1 { a.at(0) }
  else { a.slice(0, -1).join(", ") + " and " + a.last() }
}

#let cv-k-join(items, sep) = {
  let bits = items.filter(x => x != none)
  if bits.len() == 0 { none } else { bits.join(sep) }
}

#let cv-k-bullets(e, marker: [•], spacing: 0.32em, indent: 0pt) = {
  if e.desc.len() == 0 { none } else { list(marker: marker, spacing: spacing, indent: indent, ..e.desc.map(d => [#d])) }
}

#let cv-k-dots(level, on: black, off: luma(200), size: 4.4pt, gap: 2.2pt) = {
  if level == none { return none }
  box(baseline: -0.1em, stack(dir: ltr, spacing: gap,
    ..range(5).map(i => circle(radius: size / 2, fill: if i < level { on } else { off }, stroke: none))))
}

#let cv-k-link(target, body: none, fill: auto) = {
  let t = if target.starts-with("http") or target.starts-with("mailto:") { target } else { "https://" + target }
  let b = if body == none { target } else { body }
  if fill == auto { link(t, b) } else { link(t, text(fill: fill, b)) }
}

#let cv-k-doi(doi, fill: auto) = cv-k-link("https://doi.org/" + doi, body: "doi:" + doi, fill: fill)

// Every Skrizhal tag in use, sorted — Compact prints these as keywords.
#let cv-k-all-tags(data) = {
  let seen = ()
  for k in data.keys().filter(k => not k.starts-with("_")) {
    let entry = data.at(k)
    if type(entry) != dictionary { continue }
    for t in cv-k-list(entry.at("tags", default: none)) {
      if t not in seen and t != "current" { seen.push(t) }
    }
  }
  seen.sorted()
}

// ── Ledger: dates in a left column, serif, small-caps headings ───────────
#let cv-ledger = (ink: luma(25), soft: luma(95), date-col: 2.9cm)

#let cv-ledger-row(when, body) = block(below: 0.75em, breakable: false,
  grid(columns: (cv-ledger.date-col, 1fr), column-gutter: 0.6em,
    text(fill: cv-ledger.soft, size: 0.9em)[#when], body))

#let cv-ledger-entry(e) = {
  let soft = cv-ledger.soft
  let when = cv-k-years(e.raw-date)
  if e.shape == "pub" {
    let a = cv-k-authors(e)
    cv-ledger-row(when)[#if a != none [#a. ]“#e.title.” #if e.venue != none [#emph(e.venue).]#if e.doi != none [ #text(size: 0.86em, fill: soft)[#cv-k-doi(e.doi)]]]
  } else if e.shape == "pres" {
    cv-ledger-row(when)[“#e.title.” #if e.event != none [#emph(e.event)]#if e.location != none [, #e.location].#if e.role != none [ #text(fill: soft)[(#e.role)]]]
  } else if e.shape == "lang" {
    cv-ledger-row([])[*#cv-k-headline(e)*#if e.proficiency != none [ — #e.proficiency]]
  } else if e.shape == "edu" {
    cv-ledger-row(when)[
      *#cv-k-headline(e)*#if e.field != none [, #e.field]
      #if cv-k-where(e) != none [\ #emph(cv-k-where(e))]
      #if e.desc.len() > 0 [\ #text(size: 0.93em, fill: soft)[#e.desc.join(". ")]]
    ]
  } else if e.shape == "award" {
    cv-ledger-row(when)[*#e.title*#if e.org != none [, #emph(e.org)]]
  } else if e.shape == "role" {
    cv-ledger-row(when)[*#e.title*#if e.role != none [ (#e.role)]#if e.org != none [, #emph(e.org)]]
  } else {
    cv-ledger-row(when)[
      *#e.title*#if e.org != none [, #emph(e.org)]#if e.location != none [, #e.location]
      #if e.url != none [\ #text(size: 0.9em)[#cv-k-link(e.url)]]
      #if e.desc.len() > 0 { v(0.15em); cv-k-bullets(e, marker: [–], spacing: 0.3em) }
    ]
  }
}

// ── Timeline: sans, entries run down a rail, current roles filled ────────
#let cv-timeline = (accent: rgb("#1c71d8"), rail: rgb("#c0d6f2"), soft: luma(95), date-w: 2.5cm)

#let cv-timeline-entry(e) = {
  let (accent, rail, soft, date-w) = (cv-timeline.accent, cv-timeline.rail, cv-timeline.soft, cv-timeline.date-w)
  let small(body) = text(size: 0.92em, fill: soft, body)
  if e.shape == "lang" {
    block(below: 0.45em, grid(columns: (date-w, 1fr),
      pad(right: 10pt, align(right, cv-k-dots(e.level, on: accent, off: rail))),
      pad(left: 13pt)[#text(weight: "semibold")[#cv-k-headline(e)] #h(0.4em) #small(e.proficiency)]))
  } else {
    let when = cv-k-date(e.raw-date, ongoing: "now")
    grid(columns: (date-w, 1fr),
      pad(right: 10pt, top: 0.1em, align(right, text(size: 0.88em, fill: soft, weight: "medium")[#when])),
      block(stroke: (left: 1pt + rail), inset: (left: 13pt, bottom: 11pt), width: 100%, breakable: false, {
        place(top + left, dx: -17pt, dy: 0.15em,
          circle(radius: 3.5pt, fill: if e.ongoing { accent } else { white }, stroke: 1.4pt + accent))
        if e.shape == "pub" {
          text(weight: "semibold")[#e.title]
          linebreak()
          small[#cv-k-join((cv-k-authors(e), e.venue), " · ")#if e.doi != none [ · #cv-k-doi(e.doi, fill: accent)]]
        } else if e.shape == "pres" {
          text(weight: "semibold")[#e.title]
          if e.role != none { h(0.4em); box(inset: (x: 4pt, y: 1.5pt), radius: 3pt, fill: rail.lighten(55%), text(size: 0.8em, fill: accent)[#e.role]) }
          linebreak()
          small(cv-k-join((e.event, e.location), " · "))
        } else if e.shape == "edu" {
          text(weight: "semibold")[#cv-k-headline(e)]
          if e.field != none { text(fill: soft)[ · #e.field] }
          if cv-k-where(e) != none { linebreak(); text(size: 0.92em, fill: accent)[#cv-k-where(e, sep: " · ")] }
          for d in e.desc { linebreak(); small(d) }
        } else if e.shape == "role" or e.shape == "award" {
          text(weight: "semibold")[#e.title]
          if e.role != none { text(fill: soft)[ · #e.role] }
          if e.org != none { linebreak(); text(size: 0.92em, fill: accent)[#e.org] }
        } else {
          text(weight: "semibold")[#e.title]
          if cv-k-where(e) != none { linebreak(); text(size: 0.92em, fill: accent)[#cv-k-where(e, sep: " · ")] }
          if e.url != none { linebreak(); text(size: 0.92em)[#cv-k-link(e.url, fill: accent)] }
          if e.desc.len() > 0 { v(0.3em); cv-k-bullets(e, marker: text(fill: accent)[›], spacing: 0.3em) }
        }
      }))
  }
}

// ── Folio: tinted full-height sidebar beside a main column ───────────────
#let cv-folio = (side-w: 6.3cm, tint: rgb("#efe9e1"), accent: rgb("#7a4a2b"), soft: luma(90))

#let cv-folio-meta(body) = text(font: cv-sans, size: 0.8em, fill: cv-folio.soft, body)

#let cv-folio-main-entry(e) = block(below: 0.85em, breakable: false, {
  let accent = cv-folio.accent
  let when = cv-k-date(e.raw-date)
  if e.shape == "pub" {
    let a = cv-k-authors(e)
    [#if a != none [#a. ]“#e.title.” #if e.venue != none [#emph(e.venue)]]
    linebreak()
    cv-folio-meta[#when#if e.doi != none [ · #cv-k-doi(e.doi, fill: accent)]]
  } else if e.shape == "pres" {
    [“#e.title”#if e.role != none [ #cv-folio-meta[(#e.role)]]]
    linebreak()
    cv-folio-meta(cv-k-join((e.event, e.location, when), " · "))
  } else if e.shape == "lang" {
    [*#cv-k-headline(e)* #cv-folio-meta(e.proficiency)]
  } else {
    grid(columns: (1fr, auto), column-gutter: 1em,
      text(weight: "bold")[#cv-k-headline(e)#if e.field != none [, #e.field]#if e.role != none [, #e.role]],
      cv-folio-meta(when))
    if cv-k-where(e) != none { text(style: "italic")[#cv-k-where(e)]; linebreak() }
    if e.url != none { cv-folio-meta(cv-k-link(e.url, fill: accent)) }
    if e.desc.len() > 0 { v(0.2em); cv-k-bullets(e, marker: text(fill: accent)[▪], spacing: 0.3em) }
  }
})

#let cv-folio-side-entry(e) = block(below: 0.75em, breakable: false, {
  if e.shape == "lang" {
    grid(columns: (1fr, auto), align: (left, right + horizon),
      text(font: cv-sans, size: 0.86em, weight: "medium")[#cv-k-headline(e)],
      cv-k-dots(e.level, on: cv-folio.accent, off: cv-folio.tint.darken(18%), size: 4.6pt))
    if e.proficiency != none { cv-folio-meta(e.proficiency) }
  } else {
    text(font: cv-sans, size: 0.86em, weight: "semibold")[#cv-k-headline(e)#if e.role != none [, #e.role]]
    linebreak()
    if e.field != none { text(size: 0.9em)[#e.field]; linebreak() }
    if e.org != none { text(size: 0.9em, style: "italic")[#e.org]; linebreak() }
    cv-folio-meta(cv-k-years(e.raw-date, ongoing: "now"))
  }
})

#let cv-folio-entry(e) = context if cv-side.get() { cv-folio-side-entry(e) } else { cv-folio-main-entry(e) }

// ── Compact: dense one-page résumé ───────────────────────────────────────
#let cv-compact = (accent: rgb("#26a269"), bar: luma(238), soft: luma(100))

#let cv-compact-entry(e) = block(below: 0.55em, breakable: false, {
  let (accent, soft) = (cv-compact.accent, cv-compact.soft)
  let when = cv-k-date(e.raw-date, months: "numeric", sep: "–", ongoing: "now")
  let top(lhs) = grid(columns: (1fr, auto), column-gutter: 0.8em, lhs, text(fill: soft, size: 0.9em)[#when])
  if e.shape == "pub" {
    top[*#e.title*#if e.venue != none [ #text(fill: soft)[— #e.venue]]]
    text(size: 0.9em, fill: soft)[#cv-k-authors(e)#if e.doi != none [ · #cv-k-doi(e.doi, fill: accent)]]
  } else if e.shape == "pres" {
    top[*#e.title*#if e.role != none [ · #e.role]]
    text(size: 0.9em, fill: soft)[#cv-k-join((e.event, e.location), ", ")]
  } else if e.shape == "lang" {
    [*#cv-k-headline(e)* #text(fill: soft)[#e.proficiency]]
  } else {
    top[*#cv-k-headline(e)*#if e.field != none [, #e.field]#if e.role != none [ · #e.role]#if cv-k-where(e) != none [ #text(fill: accent)[| #cv-k-where(e)]]]
    if e.url != none { text(size: 0.9em)[#cv-k-link(e.url, fill: accent)] }
    if e.desc.len() > 0 { list(marker: text(fill: accent)[–], spacing: 0.25em, indent: 0.2em, ..e.desc.map(d => [#d])) }
  }
})

// ── Margin: headings hang in a wide left margin ──────────────────────────
#let cv-margin = (gutter: 4.4cm, head-w: 3.5cm, accent: rgb("#3d3846"), soft: luma(100))

#let cv-margin-entry(e) = block(below: 0.8em, breakable: false, {
  let soft = cv-margin.soft
  let when = cv-k-years(e.raw-date, sep: "–")
  let dated(main) = grid(columns: (1fr, auto), column-gutter: 1em, main, text(fill: soft)[#when])
  if e.shape == "pub" {
    let a = cv-k-authors(e)
    dated[#if a != none [#a. ]“#e.title.” #if e.venue != none [#emph(e.venue).]]
    if e.doi != none { text(size: 0.87em)[#cv-k-doi(e.doi)] }
  } else if e.shape == "pres" {
    dated[“#e.title.” #if e.event != none [#emph(e.event)]#if e.location != none [, #e.location].#if e.role != none [ #text(fill: soft)[#e.role.]]]
  } else if e.shape == "lang" {
    grid(columns: (4cm, 1fr), [#cv-k-headline(e)], text(style: "italic", fill: soft)[#e.proficiency])
  } else {
    dated[*#cv-k-headline(e)*#if e.field != none [, #e.field]#if e.role != none [, #e.role]]
    if cv-k-where(e) != none { emph(cv-k-where(e)) }
    if e.url != none { linebreak(); cv-k-link(e.url) }
    if e.shape == "edu" {
      for d in e.desc { linebreak(); text(size: 0.92em, fill: soft)[#d] }
    } else if e.desc.len() > 0 { v(0.2em); cv-k-bullets(e, marker: [∙], spacing: 0.3em) }
  }
})

// ── Broadsheet: bold editorial, numbered sections ────────────────────────
#let cv-broadsheet = (accent: rgb("#e66100"), ink: luma(15), soft: luma(95), label-w: 3cm)
#let cv-broadsheet-n = counter("zerkalo-cv-broadsheet")

#let cv-broadsheet-row(body) = grid(columns: (cv-broadsheet.label-w, 1fr), [], body)
#let cv-broadsheet-meta(x) = text(font: cv-sans, size: 0.78em, fill: cv-broadsheet.soft, x)

#let cv-broadsheet-entry(e) = block(below: 0.8em, breakable: false, cv-broadsheet-row({
  let accent = cv-broadsheet.accent
  let when = cv-k-years(e.raw-date, sep: "–", ongoing: "now")
  if e.shape == "pub" {
    [*#e.title* ]
    cv-broadsheet-meta(cv-k-join((cv-k-authors(e), e.venue, when), " / "))
    if e.doi != none { [ ]; cv-broadsheet-meta(cv-k-doi(e.doi, fill: accent)) }
  } else if e.shape == "pres" {
    [*#e.title* ]
    cv-broadsheet-meta(cv-k-join((e.role, e.event, e.location, when), " / "))
  } else if e.shape == "lang" {
    [*#cv-k-headline(e)* #cv-broadsheet-meta(e.proficiency)]
  } else {
    grid(columns: (1fr, auto), column-gutter: 1em,
      [#text(font: cv-sans, weight: "bold")[#cv-k-headline(e)]#if e.field != none [ — #e.field]#if e.role != none [ — #e.role]],
      text(font: cv-sans, weight: "bold", size: 0.88em, fill: accent)[#when])
    if cv-k-where(e) != none { cv-broadsheet-meta(cv-k-where(e, sep: " / ")); linebreak() }
    if e.url != none { cv-broadsheet-meta(cv-k-link(e.url, fill: accent)); linebreak() }
    if e.desc.len() > 0 { v(0.15em); cv-k-bullets(e, marker: text(fill: accent)[—], spacing: 0.3em) }
  }
}))

// ── Chancel: quiet, centred ministry profile ─────────────────────────────
#let cv-chancel = (accent: rgb("#613583"), soft: luma(95))

#let cv-chancel-entry(e) = block(below: 0.9em, breakable: false, {
  let soft = cv-chancel.soft
  let when = cv-k-date(e.raw-date, months: "long")
  if e.shape == "pub" {
    let a = cv-k-authors(e)
    [#if a != none [#a, ]“#e.title,” #if e.venue != none [#emph(e.venue)] (#cv-k-years(e.raw-date)).]
    if e.doi != none { [ ]; text(fill: soft)[#cv-k-doi(e.doi)] }
  } else if e.shape == "pres" {
    [“#e.title,” #if e.event != none [#emph(e.event)]#if e.location != none [, #e.location]#if when != none [ (#when)]#if e.role != none [, #lower(e.role)].]
  } else if e.shape == "lang" {
    [#cv-k-headline(e) #text(fill: soft, style: "italic")[(#e.proficiency)]]
  } else {
    text(weight: "semibold")[#cv-k-headline(e)]
    if e.field != none { [, #e.field] }
    if e.role != none { [, #emph(e.role)] }
    let meta = cv-k-join((cv-k-where(e), when), " · ")
    if meta != none { linebreak(); text(fill: soft, size: 0.93em)[#meta] }
    if e.url != none { linebreak(); text(size: 0.93em)[#cv-k-link(e.url)] }
    if e.desc.len() > 0 {
      v(0.25em)
      pad(left: 0.8em, text(size: 0.95em, e.desc.map(d => [#d]).join(linebreak())))
    }
  }
})

// ── Typescript: monospaced, tags shown beside entries ────────────────────
#let cv-typescript = (accent: rgb("#c01c28"), soft: luma(105), date-w: 3.4cm)

#let cv-typescript-tags(e) = if e.tags.len() > 0 {
  text(fill: cv-typescript.soft, size: 0.9em)[ #e.tags.map(t => "#" + t).join(" ")]
}

#let cv-typescript-row(when, body) = block(below: 0.7em, breakable: false,
  grid(columns: (cv-typescript.date-w, 1fr), text(fill: cv-typescript.soft)[#when], body))

#let cv-typescript-entry(e) = {
  let (accent, soft) = (cv-typescript.accent, cv-typescript.soft)
  let when = cv-k-date(e.raw-date, months: "numeric", sep: "..", ongoing: "")
  if e.shape == "pub" {
    cv-typescript-row(when)[#text(weight: "bold")[#e.title]#cv-typescript-tags(e) \ #text(fill: soft)[#cv-k-join((cv-k-authors(e), e.venue), " / ")]#if e.doi != none [ \ #cv-k-doi(e.doi, fill: accent)]]
  } else if e.shape == "pres" {
    cv-typescript-row(when)[#text(weight: "bold")[#e.title]#cv-typescript-tags(e) \ #text(fill: soft)[#cv-k-join((e.role, e.event, e.location), " / ")]]
  } else if e.shape == "lang" {
    cv-typescript-row([])[#box(width: 4.2cm)[#cv-k-headline(e)] #text(fill: soft)[#e.proficiency]]
  } else {
    cv-typescript-row(when)[
      #text(weight: "bold")[#cv-k-headline(e)]#if e.field != none [ (#e.field)]#if e.role != none [ :: #e.role]#cv-typescript-tags(e)
      #if cv-k-where(e) != none [\ #text(fill: soft)[\@ #cv-k-where(e)]]
      #if e.url != none [\ #cv-k-link(e.url, fill: accent)]
      #if e.desc.len() > 0 { list(marker: text(fill: accent)[-], indent: 0pt, body-indent: 0.6em, spacing: 0.4em, ..e.desc.map(d => [#d])) }
    ]
  }
}

// ── Dispatch ─────────────────────────────────────────────────────────────

// One normalised entry in `style`.
#let cv-design-entry(style, e) = {
  if style == "ledger" { cv-ledger-entry(e) }
  else if style == "timeline" { cv-timeline-entry(e) }
  else if style == "folio" { cv-folio-entry(e) }
  else if style == "compact" { cv-compact-entry(e) }
  else if style == "margin" { cv-margin-entry(e) }
  else if style == "broadsheet" { cv-broadsheet-entry(e) }
  else if style == "chancel" { cv-chancel-entry(e) }
  else if style == "typescript" { cv-typescript-entry(e) }
}

// A list of language entries. Most designs give each its own row; a few
// read better as one flowing line.
#let cv-design-langs(style, es) = {
  if style == "broadsheet" {
    cv-broadsheet-row(es.map(e => [*#cv-k-headline(e)*#if e.proficiency != none [ #cv-broadsheet-meta(e.proficiency)]]).join([#h(0.6em)#text(fill: cv-broadsheet.accent)[/]#h(0.6em)]))
  } else if style == "chancel" {
    align(center, es.map(e => [#cv-k-headline(e)#if e.proficiency != none [ #text(fill: cv-chancel.soft, style: "italic")[(#e.proficiency)]]]).join([ #text(fill: cv-chancel.accent)[·] ]))
  } else {
    for e in es { cv-design-entry(style, e) }
  }
}

// Section heading in `style`.
#let cv-design-heading(style, title) = {
  if style == "ledger" {
    v(1.1em, weak: true)
    block(below: 0.7em, sticky: true)[
      #text(size: 1.1em, tracking: 0.06em)[#smallcaps(title)]
      #v(-0.55em)
      #line(length: 100%, stroke: 0.5pt + cv-ledger.ink)
    ]
  } else if style == "timeline" {
    v(1.1em, weak: true)
    block(below: 0.7em, sticky: true,
      text(fill: cv-timeline.accent, weight: "bold", size: 1.09em, tracking: 0.04em)[#upper(title)])
  } else if style == "folio" {
    context if cv-side.get() {
      block(above: 1.1em, below: 0.55em, sticky: true,
        text(font: cv-sans, size: 0.83em, weight: "bold", fill: cv-folio.accent, tracking: 0.12em)[#upper(title)])
    } else {
      v(1em, weak: true)
      block(below: 0.6em, sticky: true,
        text(font: cv-sans, size: 0.87em, weight: "bold", fill: cv-folio.accent, tracking: 0.12em)[#upper(title)])
    }
  } else if style == "compact" {
    v(0.8em, weak: true)
    block(below: 0.5em, sticky: true, width: 100%, fill: cv-compact.bar, inset: (x: 5pt, y: 3.5pt), radius: 2pt,
      text(weight: "bold", size: 0.98em, tracking: 0.06em)[#text(fill: cv-compact.accent)[■] #h(0.2em) #upper(title)])
  } else if style == "margin" {
    v(1.3em, weak: true)
    block(below: 0.55em, sticky: true, height: 0pt,
      place(top + left, dx: -(cv-margin.gutter - 0.5cm), dy: 0.62em,
        box(width: cv-margin.head-w, align(right, text(size: 1.01em, weight: "bold", fill: cv-margin.accent)[#title]))))
    v(0pt)
  } else if style == "broadsheet" {
    cv-broadsheet-n.step()
    v(1.2em, weak: true)
    block(below: 0.55em, sticky: true, {
      line(length: 100%, stroke: 0.6pt + cv-broadsheet.ink)
      v(-0.35em)
      grid(columns: (cv-broadsheet.label-w, 1fr),
        text(font: cv-sans, size: 0.78em, weight: "bold", fill: cv-broadsheet.accent)[#context cv-broadsheet-n.display("01")],
        text(font: cv-sans, size: 0.97em, weight: "black", tracking: 0.02em)[#upper(title)])
    })
  } else if style == "chancel" {
    v(1.4em, weak: true)
    let rule = line(length: 100%, stroke: 0.4pt + cv-chancel.accent.lighten(40%))
    block(below: 0.8em, sticky: true, grid(columns: (1fr, auto, 1fr), column-gutter: 0.8em, align: horizon,
      rule, text(size: 0.97em, fill: cv-chancel.accent, tracking: 0.14em)[#smallcaps(title)], rule))
  } else if style == "typescript" {
    v(1.1em, weak: true)
    block(below: 0.6em, sticky: true, text(weight: "bold")[#text(fill: cv-typescript.accent)[\[] #lower(title) #text(fill: cv-typescript.accent)[\]]])
  } else {
    heading(level: 2, title)
  }
}

// Page setup, fonts and running footer. A design's own type and margins
// win over the document's #set rules above it; the paper size is kept.
#let cv-design-page(style, body) = {
  let name-footer(f) = context {
    let n = cv-name-state.final()
    f(n, counter(page).get().first(), counter(page).final().first())
  }
  if style == "ledger" {
    set page(margin: (x: 2.2cm, y: 2cm),
      footer: name-footer((n, p, t) => [#set text(size: 8pt, fill: luma(120)); #h(1fr) #n · #p of #t]))
    set text(font: "Libertinus Serif", size: 10.5pt)
    set par(leading: 0.6em, spacing: 0.6em, justify: false)
    body
  } else if style == "timeline" {
    set page(margin: (x: 1.9cm, y: 1.8cm))
    set text(font: cv-sans, size: 9.6pt)
    set par(leading: 0.58em, spacing: 0.55em, justify: false)
    body
  } else if style == "folio" {
    set page(margin: (left: 0pt, right: 1.7cm, y: 1.6cm),
      background: place(left + top, rect(width: cv-folio.side-w, height: 100%, fill: cv-folio.tint)))
    set text(font: "Libertinus Serif", size: 10.3pt)
    set par(leading: 0.6em, spacing: 0.55em, justify: false)
    body
  } else if style == "compact" {
    set page(margin: (x: 1.5cm, y: 1.3cm))
    set text(font: cv-sans, size: 8.8pt)
    set par(leading: 0.5em, spacing: 0.5em, justify: false)
    body
  } else if style == "margin" {
    set page(margin: (left: cv-margin.gutter, right: 1.9cm, y: 2cm),
      header: name-footer((n, p, t) => if p > 1 [#set text(size: 8pt, fill: luma(100)); #h(1fr) #smallcaps(n) — curriculum vitae]))
    set text(font: "New Computer Modern", size: 10.4pt)
    set par(leading: 0.6em, spacing: 0.6em, justify: false)
    body
  } else if style == "broadsheet" {
    set page(margin: (x: 1.7cm, y: 1.6cm))
    set text(font: "Libertinus Serif", size: 10.3pt)
    set par(leading: 0.6em, spacing: 0.55em, justify: false)
    body
  } else if style == "chancel" {
    set page(margin: (x: 2.6cm, y: 2.2cm),
      footer: name-footer((n, p, t) => align(center, text(size: 8pt, fill: luma(95))[#n · page #p])))
    set text(font: "Libertinus Serif", size: 10.8pt)
    set par(leading: 0.66em, spacing: 0.65em, justify: false)
    body
  } else if style == "typescript" {
    set page(margin: (x: 1.9cm, y: 1.8cm))
    set text(font: cv-mono, size: 8.9pt)
    set par(leading: 0.62em, spacing: 0.6em, justify: false)
    body
  } else {
    body
  }
}

// Name and contact block. Folio draws it in the sidebar instead, so its
// header is empty unless asked for with `side: true`.
#let cv-design-header(style, name: "", email: "", phone: "", location: "", links: "", tagline: "", data: cv-data, side: false) = {
  cv-name-state.update(name)
  let has(s) = s != none and s != ""
  let mail = if has(email) { (fill: auto) => cv-k-link("mailto:" + email, body: email, fill: fill) } else { (fill: auto) => none }
  let web = if has(links) { (fill: auto) => cv-k-link(links, fill: fill) } else { (fill: auto) => none }
  let stack-lines(..xs) = xs.pos().filter(x => x != none and x != "").join(linebreak())
  if style == "ledger" {
    grid(columns: (1fr, auto), align: (left + bottom, right + bottom),
      [#text(size: 24pt)[#smallcaps(name)]#if has(tagline) [\ #text(size: 10pt, style: "italic", fill: cv-ledger.soft)[#tagline]]],
      text(size: 9.5pt, fill: cv-ledger.soft, stack-lines(location, mail(), phone, web())))
    v(0.3em)
    line(length: 100%, stroke: 1.2pt + cv-ledger.ink)
    v(0.4em)
  } else if style == "timeline" {
    let accent = cv-timeline.accent
    grid(columns: (1fr, auto), align: (left + horizon, right + horizon), column-gutter: 1em,
      [
        #text(size: 25pt, weight: "bold", tracking: -0.01em)[#name]
        #if has(tagline) [#v(-0.4em) #text(size: 10.5pt, fill: accent, weight: "medium")[#tagline]]
      ],
      text(size: 8.8pt, fill: cv-timeline.soft, stack-lines(location, mail(fill: accent), phone, web(fill: accent))))
    v(0.6em)
  } else if style == "folio" {
    if side {
      let accent = cv-folio.accent
      text(font: cv-sans, size: 16pt, weight: "bold", fill: accent)[#name]
      if has(tagline) { v(0.2em); text(font: cv-sans, size: 8.6pt)[#tagline] }
      block(above: 1.1em, below: 0.55em, text(font: cv-sans, size: 8.5pt, weight: "bold", fill: accent, tracking: 0.12em)[CONTACT])
      text(font: cv-sans, size: 8.4pt, stack-lines(location, mail(fill: accent), phone, web(fill: accent)))
    }
  } else if style == "compact" {
    let accent = cv-compact.accent
    grid(columns: (1fr, auto), align: (left + bottom, right + bottom),
      [#text(size: 20pt, weight: "bold")[#name]#if has(tagline) [\ #text(fill: accent, weight: "medium")[#tagline]]],
      text(size: 8.2pt)[#cv-k-join((location, phone), " · ") \ #mail(fill: accent)#if has(email) and has(links) [ · ]#web(fill: accent)])
    v(0.15em)
    line(length: 100%, stroke: 1.5pt + accent)
    let tags = cv-k-all-tags(data)
    if tags.len() > 0 {
      v(0.2em)
      tags.map(t => box(inset: (x: 4pt, y: 1.5pt), radius: 6pt, stroke: 0.5pt + accent, text(size: 7.6pt, fill: accent)[#t])).join(h(3pt))
    }
  } else if style == "margin" {
    block(below: 1.2em, {
      place(top + left, dx: -(cv-margin.gutter - 0.5cm),
        box(width: cv-margin.head-w, align(right, text(size: 8.8pt, fill: cv-margin.soft, stack-lines(location, phone, mail(), web())))))
      text(size: 22pt, weight: "bold", fill: cv-margin.accent)[#name]
      linebreak()
      text(size: 11pt, style: "italic")[#if has(tagline) { tagline } else [Curriculum Vitae]]
      v(0.3em)
      line(length: 100%, stroke: 0.4pt + cv-margin.soft)
    })
  } else if style == "broadsheet" {
    let accent = cv-broadsheet.accent
    text(font: cv-sans, size: 34pt, weight: "black", tracking: -0.02em, fill: cv-broadsheet.ink)[#name]
    v(-0.7em)
    line(length: 100%, stroke: 4pt + cv-broadsheet.ink)
    v(-0.2em)
    let cell(label, body) = text(font: cv-sans, size: 8.5pt)[#text(fill: accent, weight: "bold")[#label] \ #body]
    grid(columns: (1fr, 1fr, 1fr), column-gutter: 1em,
      cell("Based in", location),
      cell("Reach me", cv-k-join((mail(), if has(phone) { phone }), " · ")),
      cell("Online", web()))
    if has(tagline) { v(0.4em); cv-broadsheet-row(text(font: cv-sans, size: 10pt, weight: "bold")[#tagline]) }
  } else if style == "chancel" {
    align(center)[
      #text(size: 21pt, tracking: 0.03em)[#name]
      #if has(tagline) [#v(0.15em) #text(size: 10pt, fill: cv-chancel.accent, style: "italic")[#tagline]]
      #v(0.15em)
      #text(size: 9pt, fill: cv-chancel.soft)[#cv-k-join((location, mail(), phone, web()), " · ")]
    ]
  } else if style == "typescript" {
    let (accent, soft) = (cv-typescript.accent, cv-typescript.soft)
    text(size: 16pt, weight: "bold")[#name]
    if has(tagline) { linebreak(); text(fill: soft)[#lower(tagline)] }
    v(0.4em)
    grid(columns: (cv-typescript.date-w, 1fr), row-gutter: 0.45em,
      ..(("where", location), ("mail", mail(fill: accent)), ("phone", phone), ("web", web(fill: accent)))
        .filter(p => p.at(1) != none and p.at(1) != "")
        .map(p => (text(fill: soft)[#p.at(0)], p.at(1))).flatten())
    v(0.2em)
    line(length: 100%, stroke: (paint: soft, thickness: 0.6pt, dash: "dashed"))
  }
}

// A short summary paragraph, styled to suit. Empty text shows nothing.
#let cv-design-summary(style, body) = {
  if body == none or body == "" or body == [] { return }
  if style == "timeline" {
    block(fill: cv-timeline.rail.lighten(70%), inset: 10pt, radius: 4pt, width: 100%, text(size: 0.98em)[#body])
  } else if style == "broadsheet" {
    v(0.4em)
    cv-broadsheet-row(text(size: 11.5pt, style: "italic")[#body])
  } else if style == "chancel" {
    pad(x: 1.2cm, text(style: "italic")[#body])
  } else if style == "compact" {
    v(0.3em)
    text(size: 0.95em)[#body]
  } else {
    block(above: 0.6em, below: 0.6em)[#body]
  }
}

// Folio's two columns: `side` in the tinted sidebar, `main` beside it.
// Other styles just stack the two, main first.
#let cv-design-columns(style, side, main) = {
  if style == "folio" {
    grid(columns: (cv-folio.side-w, 1fr), column-gutter: 0.9cm,
      pad(left: 1.3cm, right: 0.6cm, { cv-side.update(true); side; cv-side.update(false) }),
      main)
  } else {
    main
    side
  }
}

// Whether the data file defines a profile called `name`.
#let cv-has-profile(name, data: cv-data) = name != none and name != "" and name in data.at("_profiles", default: (:))

// title / organization / date / bullets — Employment, Ministry Position,
// Volunteer, Project, Service, Committee Appointment, and anything unmapped.
#let cv-render-job(style, p, title, org, years, desc) = {
  if style == "modern" {
    grid(columns: (1fr, auto),
      [*#title*#if org != none [ #h(0.3em)#text(fill: p.accent, size: 9.5pt)[#org]]],
      text(size: 9pt, fill: p.dim, style: "italic")[#years],
    )
  } else if style == "academic" {
    grid(columns: (1fr, auto),
      [*#title*#if org != none [ #h(0.3em)#text(style: "italic")[#org]]],
      text(style: "italic", fill: p.muted)[#years],
    )
  } else if style == "sidebar" {
    if org != none { [*#title* --- #org] } else { [*#title*] }
    linebreak()
    text(style: "italic")[#years]
  } else {
    grid(columns: (1fr, auto),
      [*#title*#if org != none [ #h(0.25em)#text(fill: p.muted)[—]#h(0.25em)#org]],
      text(fill: p.muted, style: "italic")[#years],
    )
  }
  v(0.2em)
  desc
  v(0.5em)
}

// degree / institution / date / optional note — Education.
#let cv-render-edu(style, p, degree, institution, years, note) = {
  if style == "modern" {
    grid(columns: (1fr, auto),
      [*#degree*#if institution != none [ #h(0.3em)#text(fill: p.accent, size: 9.5pt)[#institution]]],
      text(size: 9pt, fill: p.dim, style: "italic")[#years],
    )
  } else if style == "academic" {
    grid(columns: (1fr, auto),
      [*#degree*#if institution != none [ #h(0.3em)#text(style: "italic")[#institution]]],
      text(style: "italic", fill: p.muted)[#years],
    )
  } else if style == "sidebar" {
    // Title / Organization / Date, each its own line — an optional note
    // (from the entry's description) comes after, so it never disrupts
    // that three-line rhythm.
    [*#degree*]
    linebreak()
    if institution != none { [#institution]; linebreak() }
    [#years]
  } else {
    grid(columns: (1fr, auto),
      [*#degree*#if institution != none [ #h(0.25em)#text(fill: p.muted)[—]#h(0.25em)#institution]],
      text(fill: p.muted, style: "italic")[#years],
    )
  }
  if note != none { v(0.15em); note }
  v(0.45em)
}

// title / awarding org / date / optional description — Award, Certification.
#let cv-render-award(style, p, title, org, years, desc) = {
  if style == "modern" {
    grid(columns: (1fr, auto),
      [*#title*#if org != none [ #h(0.3em)#text(fill: p.accent, size: 9.5pt)[#org]]],
      text(size: 9pt, fill: p.dim, style: "italic")[#years],
    )
  } else if style == "academic" {
    grid(columns: (1fr, auto),
      [*#title*#if org != none [ #h(0.3em)#text(style: "italic")[#org]]],
      text(style: "italic", fill: p.muted)[#years],
    )
  } else if style == "sidebar" {
    // Title / Organization / Date, each its own line — matches the layout
    // used for education entries.
    [*#title*]
    linebreak()
    if org != none { [#org]; linebreak() }
    [#years]
  } else {
    grid(columns: (1fr, auto),
      [*#title*#if org != none [ #h(0.25em)#text(fill: p.muted)[—]#h(0.25em)#org]],
      text(fill: p.muted, style: "italic")[#years],
    )
  }
  if desc != none { v(0.15em); desc }
  v(0.45em)
}

// role / venue / title / date — Publication, Presentation. Role comes from
// an `extra` field (e.g. `role: Panelist` in the YAML) since it isn't one of
// Skrizhal's modeled fields; defaults to "Presenter".
#let cv-render-presentation(style, p, role, venue, title, years) = {
  if style == "sidebar" {
    [*#role* #h(0.25em)#venue, #text(style: "italic")["#title"]]
    linebreak()
    text(style: "italic")[#years]
  } else {
    grid(columns: (1fr, auto),
      [*#role* #h(0.25em)#venue, #text(style: "italic")["#title"]],
      text(fill: p.muted, style: "italic")[#years],
    )
  }
  v(0.35em)
}

// Renders one CV entry (a raw Skrizhal dict, as found in `cv-data`),
// dispatching on its category to the shape renderers above.
#let cv-entry-render(entry, style: "modern") = {
  if cv-is-design(style) { return cv-design-entry(style, cv-k-norm(entry)) }
  let p = cv-palette(style)
  let category = entry.at("category", default: "")
  let shape = cv-shape-for-category(category)
  let title = entry.at("title", default: "")
  let org = entry.at("organization", default: none)
  let years = cv-date-text(entry.at("date", default: none))
  let desc = cv-desc-block(entry)

  if shape == "edu" {
    cv-render-edu(style, p, title, org, years, desc)
  } else if shape == "award" {
    cv-render-award(style, p, title, org, years, desc)
  } else if shape == "presentation" {
    let role = entry.at("role", default: "Presenter")
    let venue = if org == none { "" } else { org }
    cv-render-presentation(style, p, role, venue, title, years)
  } else {
    cv-render-job(style, p, title, org, years, desc)
  }
}

// Renders a single entry by key, dispatching on category. Unknown keys show
// a visible red error in the compiled document rather than failing silently
// (a renamed or deleted Skrizhal entry should be obvious at a glance).
#let cv-entry(key, data: cv-data, style: "modern") = {
  if key not in data {
    return text(fill: red)[Unknown CV entry: #key]
  }
  cv-entry-render(data.at(key), style: style)
}

// Every key in the data file that is an actual CV entry.
//
// Underscore-prefixed keys are reserved for configuration — `_profiles`
// today, possibly more later — and are emphatically *not* entries: without
// this filter `cv-section` would hand the profiles block to the entry
// renderer and print nonsense into the document.
#let cv-entry-keys(data) = data.keys().filter(k => not k.starts-with("_"))

// Comma/dot-joined line of entry titles (sidebar style: real bullets) — for
// tag-shaped categories like Language Skill, where each entry is a single
// short line rather than a dated card.
#let cv-tags-line(style, items) = {
  if items.len() == 0 {
    text(style: "italic", fill: luma(150))[No entries yet.]
  } else if style == "sidebar" {
    list(..items.map(item => [#item]))
  } else {
    text(fill: luma(110))[#items.join("  ·  ")]
    v(0.15em)
  }
}

// Renders every entry matching `category` and/or `tag` (both optional —
// omitting both renders everything), most-recent-first by date. `category`
// accepts either a single category name or an array of them (e.g. combining
// Employment and Ministry Position into one "Experience" section, sorted
// together rather than in separate blocks). `mode: "tags"` renders a single
// comma/bullet line of titles instead of full entry cards — for tag-shaped
// categories like Language Skill.
#let cv-section(category: none, tag: none, data: cv-data, style: "modern", mode: "entries") = {
  // Lower-cased once so an entry's differently-cased category (see
  // cv-shape-for-category) doesn't get silently excluded from the section
  // it actually belongs in.
  let categories = if category == none { none }
    else if type(category) == array { category.map(lower) }
    else { (lower(category),) }
  let keys = cv-entry-keys(data).filter(k => {
    let entry = data.at(k)
    let entry-category = entry.at("category", default: none)
    let category-ok = categories == none or (entry-category != none and lower(entry-category) in categories)
    let entry-tags = entry.at("tags", default: ())
    let tag-ok = tag == none or tag in entry-tags
    category-ok and tag-ok
  })
  // Reversed first so that, after the final .rev(), entries with the same
  // date (or none, like languages) keep the order they have in the file.
  let sorted = keys.rev().sorted(key: k => {
    // str(): an unquoted `date: 2020` reads as an integer.
    let d = str(data.at(k).at("date", default: ""))
    let end = d.split("/").last()
    if end == "" { "9999" } else { end }
  }).rev()

  if cv-is-design(style) {
    // Designs show language levels, so "tags" mode gives them their own
    // language layout rather than a bare line of titles.
    let es = sorted.map(k => cv-k-norm(data.at(k), key: k))
    if es.len() == 0 { text(style: "italic", fill: luma(150))[No entries yet.] }
    else if mode == "tags" or es.all(e => e.shape == "lang") { cv-design-langs(style, es) }
    else { for e in es { cv-design-entry(style, e) } }
  } else if mode == "tags" {
    cv-tags-line(style, sorted.map(k => data.at(k).at("title", default: k)))
  } else if sorted.len() == 0 {
    text(style: "italic", fill: luma(150))[No entries yet.]
  } else {
    for k in sorted {
      cv-entry-render(data.at(k), style: style)
    }
  }
}

// Renders a whole named CV profile: every section, in the profile's own
// order, each with its heading. A profile is stored in the data file under
// the reserved `_profiles` key and edited in Skrizhal's "CV Profiles"
// dialog — see skrizhal-core's `profile.rs`, whose `resolve_section` this
// deliberately mirrors rule for rule.
//
// Why this exists at all: `cv-section` filters, and a filter can't express
// "this CV, in this order, with these entries and not those." A profile
// adds ordering plus explicit include/exclude, so the one-off exception
// ("drop that job from this CV only") doesn't require inventing a
// single-use tag.
#let cv-profile(name, data: cv-data, style: "modern", level: 2) = {
  let profiles = data.at("_profiles", default: (:))
  if name not in profiles {
    return text(fill: red)[Unknown CV profile: #name]
  }

  for section in profiles.at(name).at("sections", default: ()) {
    let categories = section.at("categories", default: ()).map(lower)
    let tags = section.at("tags", default: ())
    // `include` is a Typst keyword and cannot be bound as an identifier —
    // the YAML field is still named `include`, only this local differs.
    let included = section.at("include", default: ())
    let excluded = section.at("exclude", default: ())

    // Filters, then explicit includes, then explicit excludes — the same
    // precedence skrizhal-core applies, so exclude always wins.
    let keys = cv-entry-keys(data).filter(k => {
      let entry = data.at(k)
      let entry-category = entry.at("category", default: none)
      let category-ok = categories.len() == 0 or (
        entry-category != none and lower(entry-category) in categories
      )
      let entry-tags = entry.at("tags", default: ())
      let tag-ok = tags.len() == 0 or tags.any(t => t in entry-tags)
      ((category-ok and tag-ok) or k in included) and k not in excluded
    })

    // Chronological first, so that the `order` pass below — which is stable —
    // leaves equally-ordered entries in most-recent-first order, matching
    // skrizhal-core's tiebreak.
    let by-date = keys.sorted(key: k => {
      let d = str(data.at(k).at("date", default: ""))
      let end = d.split("/").last()
      if end == "" { "9999" } else { end }
    }).rev()

    // `order` is an opt-in override: entries carrying one lead, ascending,
    // and everything else keeps its chronological position behind them.
    let pinned = by-date.filter(k => data.at(k).at("order", default: none) != none)
      .sorted(key: k => data.at(k).at("order"))
    let unpinned = by-date.filter(k => data.at(k).at("order", default: none) == none)
    let sorted = pinned + unpinned

    let heading-text = section.at("heading", default: "")
    if heading-text != "" {
      if cv-is-design(style) { cv-design-heading(style, heading-text) } else { heading(level: level, heading-text) }
    }
    if sorted.len() == 0 {
      text(style: "italic", fill: luma(150))[No entries yet.]
    } else if cv-is-design(style) and sorted.all(k => cv-k-shape(str(data.at(k).at("category", default: ""))) == "lang") {
      cv-design-langs(style, sorted.map(k => cv-k-norm(data.at(k), key: k)))
    } else {
      for k in sorted {
        cv-entry-render(data.at(k), style: style)
      }
    }
  }
}
