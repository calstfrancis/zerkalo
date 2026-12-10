// #rubric: instructions for whoever leads, in crimson italic after a hanging pilcrow.
//   #rubric[The people stand. The leader says]
//   #rubric[First instruction][Second instruction]
// "rubrics" in the status bar hides them in the preview. To leave them out of the PDF too, add below the block:
//   #let rubric(..instruction) = none
#let rubric(..instruction) = {
  // Word and web export ignore placement, so there the mark sits in the line.
  if "zerkalo-html" in sys.inputs {
    for part in instruction.pos() { par[¶ #emph(part)] }
    return
  }
  // Swap this character to change the mark.
  let mark = text(font: "Libertinus Serif", style: "normal")[¶]
  let crimson = rgb("#a51c30")
  block(above: 1em, below: 1em, width: 100%, {
    set text(fill: crimson, style: "italic", size: 0.92em)
    set par(first-line-indent: 0pt, justify: false)
    for (i, part) in instruction.pos().enumerate() {
      if i > 0 { parbreak() }
      place(dx: -1.25em, mark)
      part
    }
  })
}
