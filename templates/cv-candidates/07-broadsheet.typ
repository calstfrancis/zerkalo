// Broadsheet — a bold, editorial layout. A big tight name over a heavy rule,
// contact details in a three-part band, and numbered section labels in a
// narrow left column. Confident without colour beyond one orange accent.
#import "cv-kit.typ": *

#let cv-name     = "Rowan Adebayo-MacLeod"
#let cv-email    = "rowan@example.ca"
#let cv-phone    = "+1 902 555 0147"
#let cv-location = "Halifax, Nova Scotia"
#let cv-links    = "example.ca/rowan"
#let cv-summary  = "Organiser turned ministry candidate. Ten years building food and tenant coalitions across Nova Scotia; now training for congregational ministry in the United Church of Canada."
#let PROFILE = none

#let accent = rgb("#e66100")
#let ink = luma(15)
#let soft = luma(95)
#let sans = ("Adwaita Sans", "Inter", "DejaVu Sans")
#let label-w = 3cm
#let n = counter("broadsheet-section")

#set page(paper: "a4", margin: (x: 1.7cm, y: 1.6cm))
#set text(font: "Libertinus Serif", size: 10.3pt, lang: "en", region: "ca")
#set par(leading: 0.6em, spacing: 0.55em)

#let head(title) = {
  n.step()
  v(1.2em, weak: true)
  block(below: 0.55em, sticky: true, {
    line(length: 100%, stroke: 0.6pt + ink)
    v(-0.35em)
    grid(columns: (label-w, 1fr),
      text(font: sans, size: 8pt, weight: "bold", fill: accent)[#context n.display("01")],
      text(font: sans, size: 10pt, weight: "black", tracking: 0.02em)[#upper(title)])
  })
}

#let body-row(body) = grid(columns: (label-w, 1fr), [], body)

#let entry(e) = block(below: 0.8em, breakable: false, body-row({
  let when = kit-years(e.raw-date, sep: "–", ongoing: "now")
  let meta(x) = text(font: sans, size: 8pt, fill: soft)[#x]
  if e.shape == "pub" {
    [*#e.title* ]
    meta[#((kit-authors(e), e.venue, when).filter(x => x != none).join(" / "))]
    if e.doi != none { [ ]; meta(kit-doi(e.doi, fill: accent)) }
  } else if e.shape == "pres" {
    [*#e.title* ]
    meta[#((e.role, e.event, e.location, when).filter(x => x != none).join(" / "))]
  } else if e.shape == "lang" {
    [*#kit-headline(e)* #meta(e.proficiency)]
  } else {
    grid(columns: (1fr, auto), column-gutter: 1em,
      [#text(font: sans, weight: "bold", size: 10pt)[#kit-headline(e)]#if e.field != none [ — #e.field]#if e.role != none [ — #e.role]],
      text(font: sans, weight: "bold", size: 9pt, fill: accent)[#when])
    if kit-where(e) != none { meta(kit-where(e, sep: " / ")); linebreak() }
    if e.desc.len() > 0 { v(0.15em); kit-bullets(e, marker: text(fill: accent)[—], spacing: 0.3em) }
  }
}))

// Languages and short lists flow across columns rather than stacking.
#let inline-list(es) = body-row(es.map(e => [*#kit-headline(e)*#if e.proficiency != none [ #text(font: sans, size: 8pt, fill: soft)[#e.proficiency]]]).join([#h(0.6em)#text(fill: accent)[/]#h(0.6em)]))

// ── Header ───────────────────────────────────────────────────────────────
#text(font: sans, size: 34pt, weight: "black", tracking: -0.02em, fill: ink)[#cv-name]
#v(-0.7em)
#line(length: 100%, stroke: 4pt + ink)
#v(-0.2em)
#grid(columns: (1fr, 1fr, 1fr), column-gutter: 1em,
  text(font: sans, size: 8.5pt)[#text(fill: accent, weight: "bold")[Based in] \ #cv-location],
  text(font: sans, size: 8.5pt)[#text(fill: accent, weight: "bold")[Reach me] \ #kit-link("mailto:" + cv-email, body: cv-email) · #cv-phone],
  text(font: sans, size: 8.5pt)[#text(fill: accent, weight: "bold")[Online] \ #kit-link(cv-links)])
#v(0.6em)
#body-row(text(size: 11.5pt, style: "italic")[#cv-summary])

#if PROFILE != none { kit-profile(PROFILE, entry, head) } else {
  kit-section("Ministry", entry, head, category: "Ministry Position")
  kit-section("Work", entry, head, category: "Employment")
  kit-section("Study", entry, head, category: "Education")
  kit-section("Writing & Talks", entry, head, category: ("Publication", "Presentation"))
  kit-section("Service", entry, head, category: ("Service", "Committee Appointment", "Volunteer", "Project"))
  kit-section("Recognition", entry, head, category: ("Award", "Certification"))
  kit-section("Languages", entry, head, category: "Language Skill", wrap: inline-list)
}
