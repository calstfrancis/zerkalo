// Typescript — a plain, monospaced CV that reads like a well-kept text file.
// Section labels in brackets, dates first in a fixed column, and Skrizhal's
// tags shown beside each entry. Honest, unfussy, and very easy to scan.
#import "cv-kit.typ": *

#let cv-name     = "Rowan Adebayo-MacLeod"
#let cv-email    = "rowan@example.ca"
#let cv-phone    = "+1 902 555 0147"
#let cv-location = "Halifax, Nova Scotia"
#let cv-links    = "example.ca/rowan"
#let PROFILE = none
#let SHOW-TAGS = true

#let mono = ("Adwaita Mono", "DejaVu Sans Mono")
#let accent = rgb("#c01c28")
#let soft = luma(105)

#set page(paper: "a4", margin: (x: 1.9cm, y: 1.8cm))
#set text(font: mono, size: 8.9pt, lang: "en", region: "ca")
#set par(leading: 0.62em, spacing: 0.6em)

#let date-w = 3.4cm

#let head(title) = {
  v(1.1em, weak: true)
  block(below: 0.6em, sticky: true, text(weight: "bold")[#text(fill: accent)[\[] #lower(title) #text(fill: accent)[\]]])
}

#let tagline(e) = if SHOW-TAGS and e.tags.len() > 0 {
  text(fill: soft, size: 8pt)[ #e.tags.map(t => "#" + t).join(" ")]
}

#let row(when, body) = block(below: 0.7em, breakable: false,
  grid(columns: (date-w, 1fr), text(fill: soft)[#when], body))

#let entry(e) = {
  let when = kit-date(e.raw-date, months: "numeric", sep: "..", ongoing: "")
  if e.shape == "pub" {
    row(when)[#text(weight: "bold")[#e.title]#tagline(e) \ #text(fill: soft)[#((kit-authors(e), e.venue).filter(x => x != none).join(" / "))]#if e.doi != none [ \ #kit-doi(e.doi, fill: accent)]]
  } else if e.shape == "pres" {
    row(when)[#text(weight: "bold")[#e.title]#tagline(e) \ #text(fill: soft)[#((e.role, e.event, e.location).filter(x => x != none).join(" / "))]]
  } else if e.shape == "lang" {
    row([])[#box(width: 4.2cm)[#kit-headline(e)] #text(fill: soft)[#e.proficiency]]
  } else {
    row(when)[
      #text(weight: "bold")[#kit-headline(e)]#if e.field != none [ (#e.field)]#if e.role != none [ :: #e.role]#tagline(e)
      #if kit-where(e) != none [\ #text(fill: soft)[\@ #kit-where(e)]]
      #if e.url != none [\ #kit-link(e.url, fill: accent)]
      #if e.desc.len() > 0 { list(marker: text(fill: accent)[-], indent: 0pt, body-indent: 0.6em, spacing: 0.4em, ..e.desc.map(d => [#d])) }
    ]
  }
}

// ── Header ───────────────────────────────────────────────────────────────
#text(size: 16pt, weight: "bold")[#cv-name]
#linebreak()
#text(fill: soft)[candidate for ministry · community organiser]
#v(0.4em)
#grid(columns: (date-w, 1fr), row-gutter: 0.45em,
  text(fill: soft)[where], cv-location,
  text(fill: soft)[mail], kit-link("mailto:" + cv-email, body: cv-email, fill: accent),
  text(fill: soft)[phone], cv-phone,
  text(fill: soft)[web], kit-link(cv-links, fill: accent))
#v(0.2em)
#line(length: 100%, stroke: (paint: soft, thickness: 0.6pt, dash: "dashed"))

#if PROFILE != none { kit-profile(PROFILE, entry, head) } else {
  kit-section("Ministry", entry, head, category: "Ministry Position")
  kit-section("Work", entry, head, category: "Employment")
  kit-section("Education", entry, head, category: "Education")
  kit-section("Publications", entry, head, category: "Publication")
  kit-section("Talks", entry, head, category: "Presentation")
  kit-section("Service", entry, head, category: ("Service", "Committee Appointment"))
  kit-section("Projects and Volunteering", entry, head, category: ("Project", "Volunteer"))
  kit-section("Awards and Certifications", entry, head, category: ("Award", "Certification"))
  kit-section("Languages", entry, head, category: "Language Skill")
}
