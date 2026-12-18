// #rem: marks a claim that still needs a source with CITATION NEEDED, bold on yellow.
//   Rome was founded in 753 BC #rem[]
//   #rem[Livy, book 1?]   (prints CITATION NEEDED (Livy, book 1?), the note in brackets after it)
#let rem(..note) = {
  let said = note.pos().filter(n => n != [] and n != [ ] and n != "")
  highlight(fill: rgb("#ffe14d"), text(weight: "bold", fill: black)[CITATION NEEDED#if said.len() > 0 [ (#said.join(" "))]])
}
