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
