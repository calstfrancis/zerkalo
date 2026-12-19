// #rem: marks a claim that still needs a source with CITATION NEEDED, bold on yellow.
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
  highlight(fill: rgb("#ffe14d"), text(weight: "bold", fill: black)[CITATION NEEDED#if said.len() > 0 [ (#said.join(" "))]])
}
