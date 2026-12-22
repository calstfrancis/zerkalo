// Margin — headings hang in a wide left margin and the entries run in a
// single column beside them. Set in New Computer Modern for a scholarly,
// typeset look. Good for long academic CVs that run to several pages.
#import "cv-kit.typ": *

#let cv-name     = "Rowan Adebayo-MacLeod"
#let cv-email    = "rowan@example.ca"
#let cv-phone    = "+1 902 555 0147"
#let cv-location = "Halifax, Nova Scotia"
#let cv-links    = "example.ca/rowan"
#let PROFILE = none

#let gutter = 4.4cm     // left margin that holds the headings
#let head-w = 3.5cm
#let accent = rgb("#3d3846")
#let soft = luma(100)

#set page(paper: "a4", margin: (left: gutter, right: 1.9cm, y: 2cm),
  header: context if counter(page).get().first() > 1 [
    #set text(size: 8pt, fill: soft)
    #h(1fr) #smallcaps(cv-name) — curriculum vitae
  ])
#set text(font: "New Computer Modern", size: 10.4pt, lang: "en", region: "ca")
#set par(leading: 0.6em, spacing: 0.6em)

#let head(title) = {
  v(1.3em, weak: true)
  block(below: 0.55em, sticky: true, height: 0pt,
    place(top + left, dx: -(gutter - 0.5cm), dy: 0.62em,
      box(width: head-w, align(right, text(size: 10.5pt, weight: "bold", fill: accent)[#title]))))
  v(0pt)
}

#let dated(main, when) = grid(columns: (1fr, auto), column-gutter: 1em, main, text(fill: soft)[#when])

#let entry(e) = block(below: 0.8em, breakable: false, {
  let when = kit-years(e.raw-date, sep: "–", ongoing: "")
  if e.shape == "pub" {
    let a = kit-authors(e)
    dated([#if a != none [#a. ]“#e.title.” #if e.venue != none [#emph(e.venue).]], when)
    if e.doi != none { text(size: 9pt)[#kit-doi(e.doi)] }
  } else if e.shape == "pres" {
    dated([“#e.title.” #if e.event != none [#emph(e.event)]#if e.location != none [, #e.location].#if e.role != none [ #text(fill: soft)[#e.role.]]], when)
  } else if e.shape == "lang" {
    grid(columns: (4cm, 1fr), [#kit-headline(e)], text(style: "italic", fill: soft)[#e.proficiency])
  } else if e.shape == "edu" {
    dated([*#kit-headline(e)*#if e.field != none [, #e.field]], when)
    if kit-where(e) != none { emph(kit-where(e)) }
    for d in e.desc { linebreak(); text(size: 9.6pt, fill: soft)[#d] }
  } else {
    dated([*#e.title*#if e.role != none [, #e.role]], when)
    if kit-where(e) != none { emph(kit-where(e)) }
    if e.desc.len() > 0 { v(0.2em); kit-bullets(e, marker: [∙], spacing: 0.3em) }
  }
})

// ── Header ───────────────────────────────────────────────────────────────
#block(below: 1.2em, {
  place(top + left, dx: -(gutter - 0.5cm),
    box(width: head-w, align(right, text(size: 8.8pt, fill: soft)[
      #cv-location \ #cv-phone \ #kit-link("mailto:" + cv-email, body: cv-email) \ #kit-link(cv-links)
    ])))
  text(size: 22pt, weight: "bold", fill: accent)[#cv-name]
  linebreak()
  text(size: 11pt, style: "italic")[Curriculum Vitae]
  v(0.3em)
  line(length: 100%, stroke: 0.4pt + soft)
})

#if PROFILE != none { kit-profile(PROFILE, entry, head) } else {
  kit-section("Education", entry, head, category: "Education")
  kit-section("Ministry", entry, head, category: "Ministry Position")
  kit-section("Employment", entry, head, category: "Employment")
  kit-section("Publications", entry, head, category: "Publication")
  kit-section("Presentations", entry, head, category: "Presentation")
  kit-section("Honours", entry, head, category: ("Award", "Certification"))
  kit-section("Service", entry, head, category: ("Service", "Committee Appointment"))
  kit-section("Community", entry, head, category: ("Volunteer", "Project"))
  kit-section("Languages", entry, head, category: "Language Skill")
}
