// Compact — a dense, one-page résumé for job and placement applications.
// Small sans type, each entry on two lines, and short sections (recognition,
// languages, service) set side by side so everything fits on A4.
#import "cv-kit.typ": *

#let cv-name     = "Rowan Adebayo-MacLeod"
#let cv-email    = "rowan@example.ca"
#let cv-phone    = "+1 902 555 0147"
#let cv-location = "Halifax, NS"
#let cv-links    = "example.ca/rowan"
#let PROFILE = none

#let accent = rgb("#26a269")
#let bar = luma(238)
#let soft = luma(100)

#set page(paper: "a4", margin: (x: 1.5cm, y: 1.3cm))
#set text(font: ("Adwaita Sans", "Inter", "DejaVu Sans"), size: 8.8pt, lang: "en", region: "ca")
#set par(leading: 0.5em, spacing: 0.5em)

#let head(title) = {
  v(0.8em, weak: true)
  block(below: 0.5em, sticky: true, width: 100%, fill: bar, inset: (x: 5pt, y: 3.5pt), radius: 2pt,
    text(weight: "bold", size: 8.6pt, tracking: 0.06em)[#text(fill: accent)[■] #h(0.2em) #upper(title)])
}

#let entry(e) = block(below: 0.55em, breakable: false, {
  let when = kit-date(e.raw-date, months: "numeric", sep: "–", ongoing: "now")
  let top(lhs) = grid(columns: (1fr, auto), column-gutter: 0.8em, lhs, text(fill: soft, size: 8pt)[#when])
  if e.shape == "pub" {
    top[*#e.title* #text(fill: soft)[— #e.venue]]
    let a = kit-authors(e)
    text(size: 8pt, fill: soft)[#if a != none [#a]#if e.doi != none [ · #kit-doi(e.doi, fill: accent)]]
  } else if e.shape == "pres" {
    top[*#e.title*#if e.role != none [ · #e.role]]
    text(size: 8pt, fill: soft)[#((e.event, e.location).filter(x => x != none).join(", "))]
  } else if e.shape == "lang" {
    [*#kit-headline(e)* #text(fill: soft)[#e.proficiency]]
  } else {
    top[*#kit-headline(e)*#if e.field != none [, #e.field]#if e.role != none [ · #e.role]#if kit-where(e) != none [ #text(fill: accent)[| #kit-where(e)]]]
    if e.desc.len() > 0 {
      list(marker: text(fill: accent)[–], spacing: 0.25em, indent: 0.2em, ..e.desc.map(d => [#d]))
    }
  }
})

// Tag cloud of every tag in use — Skrizhal's tags double as keywords here.
#let keywords(data: kit-data) = {
  let seen = ()
  for k in kit-keys(data) {
    for t in kit-list(data.at(k).at("tags", default: none)) {
      if t not in seen and t != "current" { seen.push(t) }
    }
  }
  seen.sorted().map(t => box(inset: (x: 4pt, y: 1.5pt), radius: 6pt, stroke: 0.5pt + accent, text(size: 7.6pt, fill: accent)[#t])).join(h(3pt))
}

// ── Header ───────────────────────────────────────────────────────────────
#grid(columns: (1fr, auto), align: (left + bottom, right + bottom),
  [#text(size: 20pt, weight: "bold")[#cv-name] \ #text(fill: accent, weight: "medium")[Candidate for Ministry · Community Organiser]],
  text(size: 8.2pt)[#cv-location · #cv-phone \ #kit-link("mailto:" + cv-email, body: cv-email, fill: accent) · #kit-link(cv-links, fill: accent)])
#v(0.15em)
#line(length: 100%, stroke: 1.5pt + accent)
#v(0.2em)
#keywords()

#if PROFILE != none { kit-profile(PROFILE, entry, head) } else {
  kit-section("Experience", entry, head, category: ("Ministry Position", "Employment"))
  kit-section("Education", entry, head, category: "Education")
  grid(columns: (1fr, 1fr), column-gutter: 1.2em, {
    kit-section("Writing and Speaking", entry, head, category: ("Publication", "Presentation"))
  }, {
    kit-section("Service", entry, head, category: ("Service", "Committee Appointment", "Volunteer", "Project"))
  })
  grid(columns: (1fr, 1fr), column-gutter: 1.2em, {
    kit-section("Recognition", entry, head, category: ("Award", "Certification"))
  }, {
    kit-section("Languages", entry, head, category: "Language Skill")
  })
}
