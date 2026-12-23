// ZERKALO-TEMPLATE-BEGIN
// Created with Zerkalo · CV / Résumé
// @zerkalo-style: cv
// @zerkalo-kind: cv
// @zerkalo-cv-style: sidebar
// @zerkalo-version: 0.79.0

#set page(paper: "a4", margin: (x: 1.5cm, y: 1.5cm))
#set text(font: "Libertinus Serif", size: 10.5pt, lang: "en")
#set par(spacing: 0.55em, leading: 0.65em)

// Change CV_STYLE to switch theme: "modern" | "academic" | "classic" | "sidebar"
#let CV_STYLE = "sidebar"

// ── Colour palette ──────────────────────────────────────────────────────
#let cv-accent = if CV_STYLE == "modern" { rgb("#2a5298") } else { black }
#let cv-muted  = if CV_STYLE == "modern" { rgb("#555555") } else { luma(90) }
#let cv-dim    = if CV_STYLE == "modern" { rgb("#888888") } else { luma(130) }

// ── Skrizhal CV data ─────────────────────────────────────────────────────
#import "cv-helpers.typ": cv-section

// ── Layout helpers ───────────────────────────────────────────────────────

#let section(title, body) = {
  if CV_STYLE == "sidebar" {
    heading(level: 2)[#title]
  } else {
    v(0.9em)
    if CV_STYLE == "modern" [
      #grid(columns: (4pt, 1fr), gutter: 0.45em,
        box(height: 0.9em, fill: cv-accent, radius: 1pt),
        text(weight: "bold", size: 9.5pt, fill: cv-accent, tracking: 1pt)[#upper(title)],
      )
      #v(-0.5em)
      #line(length: 100%, stroke: 0.4pt + cv-accent)
    ] else if CV_STYLE == "academic" [
      #text(weight: "bold", size: 10pt)[#smallcaps(upper(title))]
      #v(-0.45em)
      #line(length: 100%, stroke: 1pt)
    ] else [
      #text(weight: "bold", style: "italic")[#title]
      #v(-0.4em)
      #line(length: 100%, stroke: 0.5pt)
    ]
    v(0.4em)
  }
  body
}

#let mylink(url, label) = link(url)[#underline(text(fill: if CV_STYLE == "sidebar" { blue } else { cv-accent }, label))]

#let taglist(items) = {
  if CV_STYLE == "sidebar" {
    list(..items.map(item => [#item]))
  } else {
    text(fill: cv-muted)[#items.join("  ·  ")]
    v(0.15em)
  }
}

// #scratch: notes beside your writing, on a soft sage wash.
//   #scratch[Check the date against the letter]
//   #scratch[First thought][Second thought]
//   #scratch[
//     - Point one
//     - Point two
//   ]
// To hide every note at once (e.g. for a final copy), add this line below the block:
//   #let scratch(..notes) = none
#let scratch(..notes) = {
  let notes = notes.pos()
  let is-list(c) = (
    c.func() == list.item
      or c.func() == list
      or (c.has("children") and c.children.any(x => x.func() == list.item))
  )
  block(
    width: 100%,
    above: 1.1em,
    below: 1.1em,
    inset: (x: 0.7em, y: 0.6em),
    fill: rgb("#cfd9c4"), stroke: (left: 3pt + rgb("#7f9468")),
    {
      set text(size: 0.88em, fill: rgb("#2e3a27"))
      set par(leading: 0.5em, spacing: 0.65em, justify: false, first-line-indent: 0pt)
      set list(marker: sym.bullet, indent: 0.3em, body-indent: 0.5em, spacing: 0.45em)
      if notes.len() == 1 and is-list(notes.first()) { notes.first() } else { list(..notes) }
    },
  )
}
// #rem: CITATION NEEDED, bold on soft ochre.
//   Rome was founded in 753 BC #rem[]
//   #rem[Livy, book 1?]   (prints CITATION NEEDED (Livy, book 1?), the note in brackets after it)
// To hide every marker at once (e.g. for a clean copy), change false to true:
#let rem-hidden = false
#show regex("\s*\u{E000}\s*[.,;:!?)\]’”]*"): it => {
  let after = it.text.split("\u{E000}").last().trim()
  if after != "" { after } else if it.text.contains(regex("\s")) [ ]
}
#let rem(..note) = if rem-hidden { "\u{E000}" } else {
  let said = note.pos().filter(n => n != [] and n != [ ] and n != "")
  highlight(fill: rgb("#ecd9a7"), extent: 1.5pt, radius: 2pt, text(weight: "bold", fill: rgb("#3b3018"))[CITATION NEEDED#if said.len() > 0 [ (#said.join(" "))]])
}
// ZERKALO-TEMPLATE-END

// ── Personal details ─────────────────────────────────────────────────
#let cv-name     = "Jane Doe"
#let cv-email    = "your@email.com"
#let cv-phone    = "+1 555 000 0000"
#let cv-location = "City, Country"
#let cv-links    = "github.com/handle"

#if CV_STYLE == "modern" [
  #align(center)[
    #text(size: 26pt, weight: "bold", tracking: 1pt)[#cv-name]
    #v(0.35em)
    #text(size: 9.5pt, fill: cv-accent)[
      #cv-email #h(0.5em)·#h(0.5em) #cv-phone #h(0.5em)·#h(0.5em) #cv-location #h(0.5em)·#h(0.5em) #cv-links
    ]
  ]
  #v(0.55em)
  #line(length: 100%, stroke: 1.5pt + cv-accent)
] else if CV_STYLE == "academic" [
  #align(center)[
    #text(size: 22pt, weight: "bold")[#smallcaps(cv-name)]
    #v(0.3em)
    #text(size: 9.5pt)[#cv-email · #cv-phone]
    \
    #text(size: 9.5pt)[#cv-location · #cv-links]
  ]
  #v(0.45em)
  #line(length: 100%, stroke: 1pt)
] else if CV_STYLE == "sidebar" [
  #align(center)[
    #text(size: 20pt, weight: "bold")[#cv-name]
    #v(21pt)
    #cv-location · #mylink("mailto:" + cv-email, cv-email) · #cv-phone · #mylink("https://" + cv-links, cv-links)
  ]
  #v(10pt)
  #line(length: 100%)
  #v(5pt)
] else [
  #align(center)[
    #text(size: 22pt, weight: "bold")[#cv-name]
    #v(0.25em)
    #text(size: 9.5pt, fill: cv-muted)[#cv-email · #cv-phone · #cv-location · #cv-links]
  ]
  #v(0.4em)
  #line(length: 100%, stroke: 0.5pt)
]

// ── Document body ─────────────────────────────────────────────────────

// Toggle optional sections per application
#let show-presentations = true
#let show-extracurricular = true

// A brief professional summary, full-width above the two columns
#let cv-summary = "A brief 2–3 sentence professional summary goes here — your background, key strengths, and what you're looking for next."

#section("Profile")[
  #cv-summary
]

#grid(
  columns: (1fr, 2fr),
  gutter: 24pt,

  // ── Left: sidebar ──────────────────────────────────────────────────
  [
    #section("Education")[
      #cv-section(category: "Education", style: CV_STYLE)
    ]

    #section("Skills")[
      #cv-section(category: "Language Skill", style: CV_STYLE, mode: "tags")
    ]

    #section("Interests")[
      #taglist(("Interest one", "Interest two", "Interest three"))
    ]

    #section("Awards")[
      #cv-section(category: ("Award", "Certification"), style: CV_STYLE)
    ]
  ],

  // ── Right: main column ─────────────────────────────────────────────
  [
    #section("Experience")[
      #cv-section(category: ("Employment", "Ministry Position"), style: CV_STYLE)
    ]

    #if show-presentations [
      #section("Presentations & Publications")[
        #cv-section(category: ("Publication", "Presentation"), style: CV_STYLE)
      ]
    ]

    #if show-extracurricular [
      #section("Extracurricular")[
        #cv-section(category: ("Service", "Committee Appointment", "Volunteer", "Project"), style: CV_STYLE)
      ]
    ]
  ],
)
