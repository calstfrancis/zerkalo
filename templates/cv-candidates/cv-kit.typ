// cv-kit.typ — shared plumbing for the CV template candidates.
//
// Every candidate design imports this. It reads Skrizhal's CV data the same
// way cv-helpers.typ does (YAML handed over in sys.inputs "skrizhal-cv-data"),
// falls back to the sample file so a candidate previews on its own, and turns
// each raw entry into one tidy dictionary that carries every field Skrizhal
// stores — including the ones the current four styles never show:
// location, degree, field-of-study, venue, event-name, role, language,
// proficiency, author, doi and url.
//
// A design only has to supply two functions:
//   entry(e)          — lays out one normalised entry (see kit-norm)
//   head(title)       — draws a section heading
// and then calls kit-section / kit-profile, which do the filtering, sorting
// and profile rules exactly like cv-helpers.typ and skrizhal-core.

#let kit-data = {
  let raw = sys.inputs.at("skrizhal-cv-data", default: "")
  if raw == "" { yaml("sample-cv-elements.yaml") } else { yaml(bytes(raw)) }
}

#let kit-months = ("Jan", "Feb", "Mar", "Apr", "May", "Jun",
                   "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")
#let kit-months-long = ("January", "February", "March", "April", "May", "June",
                        "July", "August", "September", "October", "November", "December")

// One date point: "2024" -> "2024", "2024-09" -> "Sep 2024",
// "2024-09-15" -> "15 Sep 2024". `months` is "short", "long" or "numeric"
// (numeric keeps Skrizhal's own "2024-09").
#let kit-point(p, months: "short") = {
  let p = str(p).trim()
  if p == "" { return "" }
  let bits = p.split("-")
  if bits.len() == 1 or months == "numeric" { return p }
  let m = int(bits.at(1))
  let name = if months == "long" { kit-months-long.at(m - 1) } else { kit-months.at(m - 1) }
  if bits.len() >= 3 { str(int(bits.at(2))) + " " + name + " " + bits.at(0) }
  else { name + " " + bits.at(0) }
}

// Whole date field as text. Open ranges read "present" (or `ongoing`).
#let kit-date(d, months: "short", sep: " – ", ongoing: "present") = {
  if d == none { return none }
  let d = str(d).trim()
  if d == "" { return none }
  let parts = d.split("/")
  if parts.len() == 1 { return kit-point(parts.at(0), months: months) }
  let a = kit-point(parts.at(0), months: months)
  let b = if parts.at(1).trim() == "" { ongoing } else { kit-point(parts.at(1), months: months) }
  // Same year, month precision: "Sep – Dec 2024" would be nicer, but keep
  // both ends whole so nothing reads ambiguously.
  a + sep + b
}

// Just the years: "2016 – 2024", "2024 – " for ongoing (with `ongoing`).
#let kit-years(d, sep: " – ", ongoing: "") = {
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

#let kit-shape(category) = {
  let c = lower(category)
  if c == "education" { "edu" }
  else if c in ("award", "certification") { "award" }
  else if c == "publication" { "pub" }
  else if c == "presentation" { "pres" }
  else if c == "language skill" { "lang" }
  else if c in ("service", "committee appointment") { "role" }
  else { "job" }
}

#let kit-list(v) = {
  if v == none { () } else if type(v) == array { v.map(str) } else { (str(v),) }
}

#let kit-opt(entry, field) = {
  let v = entry.at(field, default: none)
  if v == none { none } else {
    let s = str(v).trim()
    if s == "" { none } else { s }
  }
}

// Proficiency as a 0–5 score, for dot meters. Understands plain words and
// CEFR levels; anything unknown gets 3 so a meter still draws something sane.
#let kit-level(proficiency) = {
  if proficiency == none { return none }
  let p = lower(proficiency)
  if p.contains("native") or p.contains("mother") or p.contains("c2") or p.contains("bilingual") { 5 }
  else if p.contains("fluent") or p.contains("c1") or p.contains("advanced") or p.contains("professional") { 4 }
  else if p.contains("b2") or p.contains("upper") { 3 }
  else if p.contains("intermediate") or p.contains("b1") or p.contains("conversational") { 3 }
  else if p.contains("reading") { 2 }
  else if p.contains("a2") or p.contains("elementary") or p.contains("basic") { 2 }
  else if p.contains("a1") or p.contains("beginner") { 1 }
  else { 3 }
}

// The normalised entry every design receives.
#let kit-norm(key, entry) = {
  let category = str(entry.at("category", default: entry.at("type", default: "")))
  let shape = kit-shape(category)
  let title = str(entry.at("title", default: key))
  let date = entry.at("date", default: none)
  let date = if date == none { none } else { str(date) }
  let ongoing = date != none and date.contains("/") and date.split("/").at(1).trim() == ""
  (
    key: key,
    category: category,
    shape: shape,
    title: title,
    org: kit-opt(entry, "organization"),
    location: kit-opt(entry, "location"),
    raw-date: date,
    ongoing: ongoing,
    desc: kit-list(entry.at("description", default: none)),
    tags: kit-list(entry.at("tags", default: none)),
    // Education: degree may repeat the title; designs show `degree` first
    // and fall back to the title.
    degree: kit-opt(entry, "degree"),
    field: kit-opt(entry, "field-of-study"),
    venue: kit-opt(entry, "venue"),
    event: kit-opt(entry, "event-name"),
    role: kit-opt(entry, "role"),
    language: if shape == "lang" { kit-opt(entry, "language") } else { none },
    proficiency: kit-opt(entry, "proficiency"),
    level: kit-level(kit-opt(entry, "proficiency")),
    authors: kit-list(entry.at("author", default: none)),
    doi: kit-opt(entry, "doi"),
    url: kit-opt(entry, "url"),
  )
}

// What to print as the entry's main line for each shape.
#let kit-headline(e) = {
  if e.shape == "edu" and e.degree != none { e.degree }
  else if e.shape == "lang" and e.language != none { e.language }
  else { e.title }
}

// "Organisation, Location" joined, skipping whichever is missing.
#let kit-where(e, sep: ", ") = {
  let bits = (e.org, e.location).filter(x => x != none)
  if bits.len() == 0 { none } else { bits.join(sep) }
}

// Authors as "A, B and C".
#let kit-authors(e) = {
  let a = e.authors
  if a.len() == 0 { none }
  else if a.len() == 1 { a.at(0) }
  else { a.slice(0, -1).join(", ") + " and " + a.last() }
}

#let kit-keys(data) = data.keys().filter(k => not k.starts-with("_"))

#let kit-sort-key(data, k) = {
  let d = str(data.at(k).at("date", default: ""))
  let end = d.split("/").last().trim()
  if end == "" and d.contains("/") { "9999" } else if end == "" { "0000" } else { end }
}

#let kit-select(data, category: none, tag: none) = {
  let cats = if category == none { none }
    else if type(category) == array { category.map(lower) }
    else { (lower(category),) }
  let keys = kit-keys(data).filter(k => {
    let entry = data.at(k)
    let c = entry.at("category", default: none)
    let cat-ok = cats == none or (c != none and lower(str(c)) in cats)
    let tag-ok = tag == none or tag in kit-list(entry.at("tags", default: none))
    cat-ok and tag-ok
  })
  let by-date = keys.rev().sorted(key: k => kit-sort-key(data, k)).rev()
  let pinned = by-date.filter(k => data.at(k).at("order", default: none) != none)
    .sorted(key: k => data.at(k).at("order"))
  let rest = by-date.filter(k => data.at(k).at("order", default: none) == none)
  (pinned + rest).map(k => kit-norm(k, data.at(k)))
}

// Entries for one section, already normalised. `empty` is what to show
// when nothing matches (none hides the section entirely).
#let kit-entries(category: none, tag: none, data: kit-data) = kit-select(data, category: category, tag: tag)

// A whole section: heading plus entries, or nothing at all when empty.
#let kit-section(title, entry, head, category: none, tag: none, data: kit-data, wrap: none) = {
  let es = kit-select(data, category: category, tag: tag)
  if es.len() == 0 { return }
  head(title)
  if wrap != none { wrap(es) } else { for e in es { entry(e) } }
}

// A Skrizhal profile, section by section, with the same rules as
// cv-helpers.typ's cv-profile (filters, then include, then exclude).
#let kit-profile(name, entry, head, data: kit-data) = {
  let profiles = data.at("_profiles", default: (:))
  if name not in profiles { return text(fill: red)[Unknown CV profile: #name] }
  for section in profiles.at(name).at("sections", default: ()) {
    let cats = kit-list(section.at("categories", default: none)).map(lower)
    let tags = kit-list(section.at("tags", default: none))
    let inc = kit-list(section.at("include", default: none))
    let exc = kit-list(section.at("exclude", default: none))
    let keys = kit-keys(data).filter(k => {
      let entry = data.at(k)
      let c = entry.at("category", default: none)
      let cat-ok = cats.len() == 0 or (c != none and lower(str(c)) in cats)
      let et = kit-list(entry.at("tags", default: none))
      let tag-ok = tags.len() == 0 or tags.any(t => t in et)
      ((cat-ok and tag-ok) or k in inc) and k not in exc
    })
    let by-date = keys.rev().sorted(key: k => kit-sort-key(data, k)).rev()
    let pinned = by-date.filter(k => data.at(k).at("order", default: none) != none)
      .sorted(key: k => data.at(k).at("order"))
    let rest = by-date.filter(k => data.at(k).at("order", default: none) == none)
    let es = (pinned + rest).map(k => kit-norm(k, data.at(k)))
    if es.len() == 0 { continue }
    let h = section.at("heading", default: "")
    if h != "" { head(h) }
    for e in es { entry(e) }
  }
}

// Description bullets as a list, or none.
#let kit-bullets(e, marker: [•], spacing: 0.35em, indent: 0pt) = {
  if e.desc.len() == 0 { none }
  else { list(marker: marker, spacing: spacing, indent: indent, ..e.desc.map(d => [#d])) }
}

// A five-dot proficiency meter.
#let kit-dots(level, on: black, off: luma(200), size: 4.2pt, gap: 2.2pt) = {
  if level == none { return none }
  box(baseline: -0.1em, stack(dir: ltr, spacing: gap,
    ..range(5).map(i => circle(radius: size / 2, fill: if i < level { on } else { off }, stroke: none))))
}

// A link that prints its target cleanly.
#let kit-link(target, body: none, fill: auto) = {
  let t = if target.starts-with("http") or target.starts-with("mailto:") { target } else { "https://" + target }
  let b = if body == none { target } else { body }
  if fill == auto { link(t, b) } else { link(t, text(fill: fill, b)) }
}

#let kit-doi(doi, fill: auto) = kit-link("https://doi.org/" + doi, body: "doi:" + doi, fill: fill)
