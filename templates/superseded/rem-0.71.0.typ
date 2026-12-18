// #rem: marks a claim that still needs a source with CITATION NEEDED, bold on yellow.
//   Rome was founded in 753 BC #rem[]
//   #rem[Livy, book 1?]   (what you put inside is a note to yourself; it never prints)
#let rem(..note) = highlight(fill: rgb("#ffe14d"), text(weight: "bold", fill: black)[CITATION NEEDED])
