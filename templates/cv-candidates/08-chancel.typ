// Chancel — a quiet, centred ministry profile for search committees and
// ordination paperwork. Opens with a short statement of call, uses
// centred headings between fine rules, and keeps entries calm and readable.
// Built to pair with a Skrizhal "ministry" profile.
#import "cv-kit.typ": *

#let cv-name     = "Rowan Adebayo-MacLeod"
#let cv-email    = "rowan@example.ca"
#let cv-phone    = "+1 902 555 0147"
#let cv-location = "Halifax, Nova Scotia"
#let cv-links    = "example.ca/rowan"
#let cv-call     = "I am called to a ministry of gathering: helping congregations become places where neighbours meet, food is shared and the work of justice is held in prayer. My years as an organiser taught me to listen first; my theological study has given that listening a language of hope."
// This design shows the ministry profile from Skrizhal by default.
// Set PROFILE to none to use the fixed sections at the bottom instead.
#let PROFILE = "ministry"

#let accent = rgb("#613583")
#let soft = luma(95)

#set page(paper: "a4", margin: (x: 2.6cm, y: 2.2cm),
  footer: context align(center, text(size: 8pt, fill: soft)[#cv-name · page #counter(page).display()]))
#set text(font: "Libertinus Serif", size: 10.8pt, lang: "en", region: "ca")
#set par(leading: 0.66em, spacing: 0.65em)

#let head(title) = {
  v(1.4em, weak: true)
  block(below: 0.8em, sticky: true, align(center, grid(columns: (1fr, auto, 1fr), column-gutter: 0.8em, align: horizon,
    line(length: 100%, stroke: 0.4pt + accent.lighten(40%)),
    text(size: 10.5pt, fill: accent, tracking: 0.14em)[#smallcaps(title)],
    line(length: 100%, stroke: 0.4pt + accent.lighten(40%)))))
}

#let entry(e) = block(below: 0.9em, breakable: false, {
  let when = kit-date(e.raw-date, months: "long", ongoing: "present")
  if e.shape == "pub" {
    let a = kit-authors(e)
    [#if a != none [#a, ]“#e.title,” #if e.venue != none [#emph(e.venue)] (#kit-years(e.raw-date)).]
  } else if e.shape == "pres" {
    [“#e.title,” #if e.event != none [#emph(e.event)]#if e.location != none [, #e.location] (#when)#if e.role != none [, #lower(e.role)].]
  } else if e.shape == "lang" {
    [#kit-headline(e) #text(fill: soft, style: "italic")[(#e.proficiency)]]
  } else {
    text(weight: "semibold")[#kit-headline(e)]
    if e.field != none { [, #e.field] }
    if e.role != none { [, #emph(e.role)] }
    linebreak()
    text(fill: soft, size: 10pt)[#((kit-where(e), when).filter(x => x != none).join(" · "))]
    if e.desc.len() > 0 {
      v(0.25em)
      pad(left: 0.8em, text(size: 10.2pt, e.desc.map(d => [#d]).join(linebreak())))
    }
  }
})

// ── Header ───────────────────────────────────────────────────────────────
#align(center)[
  #text(size: 21pt, tracking: 0.03em)[#cv-name]
  #v(0.15em)
  #text(size: 10pt, fill: accent, style: "italic")[Candidate for Ministry, The United Church of Canada]
  #v(0.15em)
  #text(size: 9pt, fill: soft)[#cv-location · #kit-link("mailto:" + cv-email, body: cv-email) · #cv-phone · #kit-link(cv-links)]
]

#head("Statement of Call")
#pad(x: 1.2cm, text(style: "italic")[#cv-call])

// Falls back to the fixed sections when the CV file has no such profile.
#if PROFILE != none and PROFILE in kit-data.at("_profiles", default: (:)) { kit-profile(PROFILE, entry, head) } else {
  kit-section("Ministry Experience", entry, head, category: "Ministry Position")
  kit-section("Theological Education", entry, head, category: "Education")
  kit-section("Service to the Church", entry, head, category: ("Service", "Committee Appointment"))
  kit-section("Leadership in Community", entry, head, category: ("Employment", "Volunteer"))
  kit-section("Writing and Speaking", entry, head, category: ("Publication", "Presentation"))
  kit-section("Training", entry, head, category: "Certification")
}
#kit-section("Languages", entry, head, category: "Language Skill",
  wrap: es => align(center, es.map(e => [#kit-headline(e) #text(fill: soft, style: "italic")[(#e.proficiency)]]).join([ #text(fill: accent)[·] ])))
