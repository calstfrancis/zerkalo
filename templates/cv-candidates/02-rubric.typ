// Rubric — black text with red rubrics, the way a service book marks what
// to do. Pilcrow-led headings in red small caps, a centred name between
// fine rules, and red separators. Written for ministry and church settings.
#import "cv-kit.typ": *

#let cv-name     = "Rowan Adebayo-MacLeod"
#let cv-email    = "rowan@example.ca"
#let cv-phone    = "+1 902 555 0147"
#let cv-location = "Halifax, Nova Scotia"
#let cv-links    = "example.ca/rowan"
#let cv-line     = "Candidate for Ministry · The United Church of Canada"
#let PROFILE = none

#let rubric = rgb("#a4161a")
#let soft = luma(90)

#set page(paper: "a4", margin: (x: 2.3cm, top: 2cm, bottom: 2.2cm),
  footer: context align(center, text(size: 8pt, fill: rubric)[— #counter(page).display() —]))
#set text(font: "Libertinus Serif", size: 10.5pt, lang: "en", region: "ca")
#set par(leading: 0.62em, spacing: 0.6em)

#let sep = text(fill: rubric)[ · ]

#let head(title) = {
  v(1.2em, weak: true)
  block(below: 0.6em, sticky: true,
    text(fill: rubric, size: 11pt, tracking: 0.08em)[¶ #smallcaps(title)])
}

#let line2(main, when) = grid(columns: (1fr, auto), column-gutter: 1em,
  main, text(style: "italic", fill: soft, size: 9.8pt)[#when])

#let entry(e) = block(below: 0.8em, breakable: false, {
  let when = kit-date(e.raw-date)
  if e.shape == "pub" {
    let a = kit-authors(e)
    line2([“#e.title”], when)
    text(size: 9.8pt)[#if a != none [#a#sep]#if e.venue != none [#emph(e.venue)]#if e.doi != none [#sep#kit-doi(e.doi, fill: rubric)]]
  } else if e.shape == "pres" {
    line2([“#e.title”#if e.role != none [#sep#text(fill: soft)[#e.role]]], when)
    text(size: 9.8pt)[#if e.event != none [#emph(e.event)]#if e.location != none [#sep#e.location]]
  } else if e.shape == "lang" {
    [#strong(kit-headline(e))#if e.proficiency != none [#sep#text(style: "italic")[#e.proficiency]]]
  } else if e.shape == "edu" {
    line2(strong(kit-headline(e)), when)
    text(size: 9.8pt)[#if e.field != none [#e.field#sep]#if kit-where(e) != none [#emph(kit-where(e))]]
    if e.desc.len() > 0 { linebreak(); text(size: 9.5pt, fill: soft)[#e.desc.join(" · ")] }
  } else if e.shape == "award" {
    line2([#strong(e.title)#if e.org != none [#sep#e.org]], when)
  } else if e.shape == "role" {
    line2([#strong(e.title)#if e.role != none [#sep#text(style: "italic")[#e.role]]], when)
    if e.org != none { text(size: 9.8pt, e.org) }
  } else {
    line2(strong(e.title), when)
    text(size: 9.8pt)[#if kit-where(e) != none [#emph(kit-where(e))]#if e.url != none [#kit-link(e.url, fill: rubric)]]
    if e.desc.len() > 0 {
      v(0.25em)
      list(marker: text(fill: rubric)[✠], spacing: 0.32em, indent: 0.4em, ..e.desc.map(d => [#d]))
    }
  }
})

// Languages read better as one line of pairs than as separate blocks.
#let languages(es) = {
  es.map(e => [#strong(kit-headline(e))#if e.proficiency != none [ #text(style: "italic", fill: soft)[(#e.proficiency)]]]).join(sep)
}

// ── Header ───────────────────────────────────────────────────────────────
#align(center)[
  #line(length: 40%, stroke: 0.5pt + rubric)
  #v(0.2em)
  #text(size: 23pt, tracking: 0.04em)[#smallcaps(cv-name)]
  #v(0.1em)
  #text(fill: rubric, size: 10pt, style: "italic")[#cv-line]
  #v(0.1em)
  #text(size: 9.5pt, fill: soft)[#cv-location#sep#kit-link("mailto:" + cv-email, body: cv-email)#sep#cv-phone#sep#kit-link(cv-links)]
  #v(0.15em)
  #line(length: 40%, stroke: 0.5pt + rubric)
]
#v(0.5em)

#if PROFILE != none { kit-profile(PROFILE, entry, head) } else {
  kit-section("Ministry", entry, head, category: "Ministry Position")
  kit-section("Theological and Academic Formation", entry, head, category: "Education")
  kit-section("Service to the Church", entry, head, category: ("Service", "Committee Appointment"))
  kit-section("Leadership in Community", entry, head, category: ("Employment", "Volunteer", "Project"))
  kit-section("Writing", entry, head, category: "Publication")
  kit-section("Preaching and Speaking", entry, head, category: "Presentation")
  kit-section("Training and Recognition", entry, head, category: ("Certification", "Award"))
  kit-section("Languages", entry, head, category: "Language Skill", wrap: languages)
}
