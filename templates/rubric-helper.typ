// #rubric: instructions for whoever leads, in crimson italic after a hanging pilcrow.
//   #rubric[The people stand. The leader says]
//   #rubric[First instruction][Second instruction]
//   #rubric[
//     - The people stand.
//     - The leader says
//   ]
// Each - point, and each paragraph after a blank line, gets a mark of its own.
// "rubrics" in the status bar hides them in the preview. To leave them out of the PDF too, add below the block:
//   #let rubric(..instruction) = none
#let rubric(..instruction) = {
  let space = [ ].func()
  let points = (list.item, enum.item)
  let parts = ()
  for given in instruction.pos() {
    let line = ()
    let pieces = if given.has("children") { given.children } else { (given,) }
    for piece in pieces + (parbreak(),) {
      let f = piece.func()
      if f in points or f == parbreak {
        while line.len() > 0 and line.last().func() == space { let _ = line.pop() }
        if line.len() > 0 { parts.push(line.join()) }
        line = ()
        if f in points { parts.push(piece.body) }
      } else if not (f == space and line.len() == 0) {
        line.push(piece)
      }
    }
  }
  // Word and web export ignore placement, so there the mark sits in the line.
  if "zerkalo-html" in sys.inputs {
    for part in parts { par[¶ #emph(part)] }
    return
  }
  // Swap this character to change the mark.
  let mark = text(font: "Libertinus Serif", style: "normal")[¶]
  let crimson = rgb("#a51c30")
  block(above: 1em, below: 1em, width: 100%, {
    set text(fill: crimson, style: "italic", size: 0.92em)
    set par(first-line-indent: 0pt, justify: false)
    for (i, part) in parts.enumerate() {
      if i > 0 { parbreak() }
      place(dx: -1.25em, mark)
      part
    }
  })
}
