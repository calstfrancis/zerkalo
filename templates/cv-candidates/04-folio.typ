// Folio — two columns with a tinted sidebar running the full page height.
// The sidebar holds the quick facts (contact, education, languages with
// level dots, recognition); the main column tells the story. Sans headings
// over a serif body.
#import "cv-kit.typ": *

#let cv-name     = "Rowan Adebayo-MacLeod"
#let cv-email    = "rowan@example.ca"
#let cv-phone    = "+1 902 555 0147"
#let cv-location = "Halifax, Nova Scotia"
#let cv-links    = "example.ca/rowan"
#let cv-summary  = "Ministry candidate and long-time community organiser. I help congregations and neighbourhoods build the relationships that let them act together, and I write about process theology for ordinary readers."
#let PROFILE = none   // a profile fills the main column; the sidebar stays as is

#let side-w = 6.3cm
#let tint = rgb("#efe9e1")
#let accent = rgb("#7a4a2b")
#let soft = luma(90)
#let sans = ("Adwaita Sans", "Inter", "DejaVu Sans")

#set page(paper: "a4", margin: (left: 0pt, right: 1.7cm, y: 1.6cm),
  background: place(left + top, rect(width: side-w, height: 100%, fill: tint)))
#set text(font: "Libertinus Serif", size: 10.3pt, lang: "en", region: "ca")
#set par(leading: 0.6em, spacing: 0.55em)

#let head(title) = {
  v(1em, weak: true)
  block(below: 0.6em, sticky: true, text(font: sans, size: 9pt, weight: "bold", fill: accent, tracking: 0.12em)[#upper(title)])
}

#let meta(body) = text(font: sans, size: 8.2pt, fill: soft)[#body]

// Main-column entries.
#let entry(e) = block(below: 0.85em, breakable: false, {
  let when = kit-date(e.raw-date)
  if e.shape == "pub" {
    let a = kit-authors(e)
    [#if a != none [#a. ]“#e.title.” #if e.venue != none [#emph(e.venue)]]
    linebreak()
    meta[#when#if e.doi != none [ · #kit-doi(e.doi, fill: accent)]]
  } else if e.shape == "pres" {
    [“#e.title”#if e.role != none [ #meta[(#e.role)]]]
    linebreak()
    meta[#((e.event, e.location, when).filter(x => x != none).join(" · "))]
  } else {
    grid(columns: (1fr, auto), column-gutter: 1em,
      text(weight: "bold")[#kit-headline(e)#if e.role != none [, #e.role]],
      meta[#when])
    let w = kit-where(e)
    if w != none { text(style: "italic")[#w]; linebreak() }
    if e.url != none { meta[#kit-link(e.url, fill: accent)] }
    if e.desc.len() > 0 { v(0.2em); kit-bullets(e, marker: text(fill: accent)[▪], spacing: 0.3em) }
  }
})

// Sidebar entries: stacked, compact, no bullets.
#let side-entry(e) = block(below: 0.75em, breakable: false, {
  if e.shape == "lang" {
    grid(columns: (1fr, auto), align: (left, right + horizon),
      text(font: sans, size: 8.8pt, weight: "medium")[#kit-headline(e)],
      kit-dots(e.level, on: accent, off: tint.darken(18%), size: 4.6pt))
    if e.proficiency != none { meta[#e.proficiency] }
  } else {
    text(font: sans, size: 8.8pt, weight: "semibold")[#kit-headline(e)]
    linebreak()
    if e.field != none { text(size: 9.2pt)[#e.field]; linebreak() }
    if e.org != none { text(size: 9.2pt, style: "italic")[#e.org]; linebreak() }
    meta[#kit-years(e.raw-date, ongoing: "now")]
  }
})

#let side-head(title) = block(above: 1.1em, below: 0.55em, sticky: true,
  text(font: sans, size: 8.5pt, weight: "bold", fill: accent, tracking: 0.12em)[#upper(title)])

#grid(columns: (side-w, 1fr), column-gutter: 0.9cm,
  // ── Sidebar ────────────────────────────────────────────────────────────
  pad(left: 1.3cm, right: 0.6cm, {
    text(font: sans, size: 16pt, weight: "bold", fill: accent)[#cv-name]
    v(0.2em)
    text(font: sans, size: 8.6pt)[Candidate for Ministry]
    side-head("Contact")
    text(font: sans, size: 8.4pt)[
      #cv-location \
      #kit-link("mailto:" + cv-email, body: cv-email, fill: accent) \
      #cv-phone \
      #kit-link(cv-links, fill: accent)
    ]
    kit-section("Education", side-entry, side-head, category: "Education")
    kit-section("Languages", side-entry, side-head, category: "Language Skill")
    kit-section("Recognition", side-entry, side-head, category: ("Award", "Certification"))
  }),
  // ── Main column ────────────────────────────────────────────────────────
  {
    head("Profile")
    cv-summary
    if PROFILE != none { kit-profile(PROFILE, entry, head) } else {
      kit-section("Ministry", entry, head, category: "Ministry Position")
      kit-section("Experience", entry, head, category: "Employment")
      kit-section("Writing", entry, head, category: "Publication")
      kit-section("Speaking", entry, head, category: "Presentation")
      kit-section("Service and Community", entry, head, category: ("Service", "Committee Appointment", "Volunteer", "Project"))
    }
  },
)
