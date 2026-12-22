// Timeline — a clean sans-serif CV where each section runs down a thin rail.
// Current roles get a filled dot, finished ones an open dot, so what you are
// doing now stands out. Uses Adwaita Sans (GNOME's own UI face) when present.
#import "cv-kit.typ": *

#let cv-name     = "Rowan Adebayo-MacLeod"
#let cv-email    = "rowan@example.ca"
#let cv-phone    = "+1 902 555 0147"
#let cv-location = "Halifax, Nova Scotia"
#let cv-links    = "example.ca/rowan"
#let cv-summary  = "Candidate for ministry in the United Church of Canada with a decade of community organising behind me. I bring congregations and neighbourhoods together around food, land and shared care, and I write about process theology for people in the pews."
#let PROFILE = none

#let accent = rgb("#1c71d8")
#let rail = rgb("#c0d6f2")
#let soft = luma(95)

#set page(paper: "a4", margin: (x: 1.9cm, y: 1.8cm))
#set text(font: ("Adwaita Sans", "Inter", "DejaVu Sans"), size: 9.6pt, lang: "en", region: "ca")
#set par(leading: 0.58em, spacing: 0.55em)

#let head(title) = {
  v(1.1em, weak: true)
  block(below: 0.7em, sticky: true,
    text(fill: accent, weight: "bold", size: 10.5pt, tracking: 0.04em)[#upper(title)])
}

#let date-w = 2.5cm

#let node(when, filled, body) = grid(columns: (date-w, 1fr), column-gutter: 0pt,
  pad(right: 10pt, top: 0.1em, align(right, text(size: 8.5pt, fill: soft, weight: "medium")[#when])),
  block(stroke: (left: 1pt + rail), inset: (left: 13pt, bottom: 11pt), width: 100%, {
    place(top + left, dx: -13pt - 4pt, dy: 0.15em,
      circle(radius: 3.5pt, fill: if filled { accent } else { white }, stroke: 1.4pt + accent))
    body
  }))

#let entry(e) = {
  let when = kit-date(e.raw-date, ongoing: "now", sep: " – ")
  if e.shape == "lang" {
    block(below: 0.45em, grid(columns: (date-w, 1fr),
      pad(right: 10pt, align(right, kit-dots(e.level, on: accent, off: rail))),
      pad(left: 13pt)[#text(weight: "semibold")[#kit-headline(e)] #h(0.4em) #text(fill: soft, size: 8.8pt)[#e.proficiency]]))
  } else { node(when, e.ongoing, {
    if e.shape == "pub" {
      text(weight: "semibold")[#e.title]
      linebreak()
      text(size: 8.8pt, fill: soft)[#{
        let bits = (kit-authors(e), e.venue).filter(x => x != none)
        bits.join(" · ")
      }#if e.doi != none [ · #kit-doi(e.doi, fill: accent)]]
    } else if e.shape == "pres" {
      text(weight: "semibold")[#e.title]
      if e.role != none { h(0.4em); box(inset: (x: 4pt, y: 1.5pt), radius: 3pt, fill: rail.lighten(55%), text(size: 7.8pt, fill: accent)[#e.role]) }
      linebreak()
      text(size: 8.8pt, fill: soft)[#((e.event, e.location).filter(x => x != none).join(" · "))]
    } else if e.shape == "edu" {
      text(weight: "semibold")[#kit-headline(e)]
      if e.field != none { text(fill: soft)[ · #e.field] }
      linebreak()
      text(size: 8.8pt, fill: accent)[#kit-where(e, sep: " · ")]
      for d in e.desc { linebreak(); text(size: 8.8pt, fill: soft)[#d] }
    } else if e.shape == "role" or e.shape == "award" {
      text(weight: "semibold")[#e.title]
      if e.role != none { text(fill: soft)[ · #e.role] }
      if e.org != none { linebreak(); text(size: 8.8pt, fill: accent)[#e.org] }
    } else {
      text(weight: "semibold")[#e.title]
      let w = kit-where(e, sep: " · ")
      if w != none { linebreak(); text(size: 8.8pt, fill: accent)[#w] }
      if e.url != none { linebreak(); text(size: 8.8pt)[#kit-link(e.url, fill: accent)] }
      if e.desc.len() > 0 { v(0.3em); kit-bullets(e, marker: text(fill: accent)[›], spacing: 0.3em) }
    }
  }) }
}

// ── Header ───────────────────────────────────────────────────────────────
#grid(columns: (1fr, auto), align: (left + horizon, right + horizon), column-gutter: 1em,
  [
    #text(size: 25pt, weight: "bold", tracking: -0.01em)[#cv-name]
    #v(-0.4em)
    #text(size: 10.5pt, fill: accent, weight: "medium")[Candidate for Ministry · Community Organiser]
  ],
  text(size: 8.8pt, fill: soft)[
    #cv-location \
    #kit-link("mailto:" + cv-email, body: cv-email, fill: accent) \
    #cv-phone \
    #kit-link(cv-links, fill: accent)
  ])
#v(0.6em)
#block(fill: rail.lighten(70%), inset: 10pt, radius: 4pt, width: 100%, text(size: 9.4pt)[#cv-summary])

#if PROFILE != none { kit-profile(PROFILE, entry, head) } else {
  kit-section("Ministry", entry, head, category: "Ministry Position")
  kit-section("Experience", entry, head, category: "Employment")
  kit-section("Education", entry, head, category: "Education")
  kit-section("Writing", entry, head, category: "Publication")
  kit-section("Speaking", entry, head, category: "Presentation")
  kit-section("Service", entry, head, category: ("Service", "Committee Appointment", "Volunteer", "Project"))
  kit-section("Recognition", entry, head, category: ("Award", "Certification"))
  kit-section("Languages", entry, head, category: "Language Skill")
}
