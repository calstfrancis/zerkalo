// Ledger — a traditional academic CV. Dates sit in their own left column,
// so a committee can read the chronology at a glance; everything else is
// quiet serif type with small-caps headings.
#import "cv-kit.typ": *

// ── Personal details ─────────────────────────────────────────────────────
#let cv-name     = "Rowan Adebayo-MacLeod"
#let cv-email    = "rowan@example.ca"
#let cv-phone    = "+1 902 555 0147"
#let cv-location = "Halifax, Nova Scotia"
#let cv-links    = "example.ca/rowan"
// Set to a Skrizhal profile name (e.g. "ministry") to lay the CV out from
// that profile instead of the sections below.
#let PROFILE = none

#set page(paper: "a4", margin: (x: 2.2cm, y: 2cm),
  footer: context [#set text(size: 8pt, fill: luma(120)); #h(1fr) #cv-name · #counter(page).display("1 of 1", both: true)])
#set text(font: "Libertinus Serif", size: 10.5pt, lang: "en", region: "ca")
#set par(leading: 0.6em, spacing: 0.6em, justify: false)

#let date-col = 2.9cm
#let ink = luma(25)
#let soft = luma(95)

#let head(title) = {
  v(1.1em, weak: true)
  block(below: 0.7em, sticky: true)[
    #text(size: 11.5pt, tracking: 0.06em)[#smallcaps(title)]
    #v(-0.55em)
    #line(length: 100%, stroke: 0.5pt + ink)
  ]
}

#let row(when, body) = block(below: 0.75em, breakable: false,
  grid(columns: (date-col, 1fr), column-gutter: 0.6em,
    align(left, text(fill: soft, size: 9.5pt)[#when]), body))

#let entry(e) = {
  let when = kit-years(e.raw-date, ongoing: "")
  if e.shape == "pub" {
    row(when)[
      #let a = kit-authors(e)
      #if a != none [#a. ]“#e.title.” #if e.venue != none [#emph(e.venue).]
      #if e.doi != none [ #text(size: 9pt, fill: soft)[#kit-doi(e.doi)]]
    ]
  } else if e.shape == "pres" {
    row(when)[
      “#e.title.” #if e.event != none [#emph(e.event)]#if e.location != none [, #e.location].
      #if e.role != none [#text(fill: soft)[(#e.role)]]
    ]
  } else if e.shape == "lang" {
    row([])[*#kit-headline(e)*#if e.proficiency != none [ — #e.proficiency]]
  } else if e.shape == "edu" {
    row(when)[
      *#kit-headline(e)*#if e.field != none [, #e.field] \
      #if kit-where(e) != none [#emph(kit-where(e))]
      #if e.desc.len() > 0 [#v(0.2em) #text(size: 9.8pt, fill: soft)[#e.desc.join(". ")]]
    ]
  } else if e.shape == "award" {
    row(when)[*#e.title*#if e.org != none [, #emph(e.org)]]
  } else if e.shape == "role" {
    row(when)[*#e.title*#if e.role != none [ (#e.role)]#if e.org != none [, #emph(e.org)]]
  } else {
    row(when)[
      *#e.title*#if e.org != none [, #emph(e.org)]#if e.location != none [, #e.location]
      #if e.desc.len() > 0 { v(0.15em); kit-bullets(e, marker: [–], spacing: 0.3em) }
    ]
  }
}

// ── Header ───────────────────────────────────────────────────────────────
#grid(columns: (1fr, auto), align: (left + bottom, right + bottom),
  text(size: 24pt)[#smallcaps(cv-name)],
  text(size: 9.5pt, fill: soft)[
    #cv-location \ #kit-link("mailto:" + cv-email, body: cv-email) \ #cv-phone \ #kit-link(cv-links)
  ])
#v(0.3em)
#line(length: 100%, stroke: 1.2pt + ink)
#v(0.4em)

// ── Body ─────────────────────────────────────────────────────────────────
#if PROFILE != none { kit-profile(PROFILE, entry, head) } else {
  kit-section("Education", entry, head, category: "Education")
  kit-section("Ministry Experience", entry, head, category: "Ministry Position")
  kit-section("Professional Experience", entry, head, category: "Employment")
  kit-section("Publications", entry, head, category: "Publication")
  kit-section("Presentations", entry, head, category: "Presentation")
  kit-section("Awards and Certifications", entry, head, category: ("Award", "Certification"))
  kit-section("Service", entry, head, category: ("Service", "Committee Appointment"))
  kit-section("Community Involvement", entry, head, category: ("Volunteer", "Project"))
  kit-section("Languages", entry, head, category: "Language Skill")
}
