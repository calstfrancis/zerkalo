#let rubric(..instruction) = {
let space = [ ].func(); let points = (list.item, enum.item); let parts = ()
for given in instruction.pos() {
let line = ()
for piece in (if given.has("children") { given.children } else { (given,) }) + (parbreak(),) {
let f = piece.func()
if f in points or f == parbreak {
while line.len() > 0 and line.last().func() == space { let _ = line.pop() }
if line.len() > 0 { parts.push(line.join()) }
line = ()
if f in points { parts.push(piece.body) }
} else if not (f == space and line.len() == 0) { line.push(piece) }
}
}
if "zerkalo-html" in sys.inputs { for part in parts { par[¶ #emph(part)] }; return }
let mark = text(font: "Libertinus Serif", style: "normal")[¶]
block(above: 1em, below: 1em, width: 100%, {
set text(fill: rgb("#a51c30"), style: "italic", size: 0.92em)
set par(first-line-indent: 0pt, justify: false)
for (i, part) in parts.enumerate() { if i > 0 { parbreak() }; place(dx: -1.25em, mark); part }
})
}
