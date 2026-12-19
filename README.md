# Zerkalo

A contemplative [Typst](https://typst.app) editor built with Rust, GTK4, and libadwaita.
Live preview · Document library · Academic styles · LSP completions · Git-backed sync & history.

Zerkalo embeds the Typst compiler directly — there's no external `typst` binary to install, and no
raw markup dead-end: a live preview pane always shows the real formatting next to what you type.

---

## Features

### Editor
| Feature | Detail |
|---|---|
| **Multi-file tabs** | A tab bar of equal-width tabs above the editor: drag to reorder, close button on each, right-click for Duplicate / Close / Close Others / Close to the Right / Delete; unsaved dot; error icon on compile failure; project file tree as a sidebar page |
| **Syntax highlighting** | Full Typst grammar via GtkSourceView 5 |
| **Inline completions** | `#` shows the best match dim after the cursor, previewing what will be inserted; Tab accepts, and a compact ranked list joins in after two characters. Backed by [tinymist](https://github.com/Myriad-Dreamin/tinymist) where available |
| **Built-in snippets** | Academic snippets (figure, table, footnote, bibliography, …) prepended to the LSP popup |
| **Citation autocomplete** | `@` (BibTeX keys) and `!` (Skrizhal CV entries) behave the same way — inline suggestion, description in the status bar |
| **Bibliography sources** | A `.bib` file — including a library exported from Zotero, Mendeley, or any other reference manager as BibTeX — a Hayagriva `.yaml` file, or a [Kartoteka](https://github.com/calstfrancis/kartoteka) vault folder — vault entries refresh live via `fond-vault`'s filesystem watch, no restart needed. Compiles read a vault from its entries, so an edit in Kartoteka reaches the preview straight away, and a change to any bibliography (a Zotero auto-export, say) recompiles the preview within about a second |
| **One Sources menu** | The Citations panel has a single **Sources** menu: choose a file, choose a Kartoteka vault, start a new bibliography, connect Zotero, pick a citation from Zotero, freeze for submission. The document's own `#bibliography(...)` line wins; then the project setting, then Settings, then a bibliography found in the project folder (skipping the cited-references files Export and Freeze write, so exporting never changes your source). Comment the `#bibliography` line out to drop the reference list: citations and footnotes keep working from the file it named (or your vault) |
| **Zotero (Better BibTeX)** | *Connect Zotero…* explains keeping a Better BibTeX export up to date inside your folder. With Zotero open, *Pick from Zotero…* opens Zotero's own picker and inserts `@key`s. Talks only to Zotero on this computer |
| **A copy that travels** | Choose a bibliography that lives outside the project and Zerkalo keeps an up-to-date copy inside it (`references.bib`, marked as Zerkalo's), points the document at it by a relative path, and so it compiles on any computer your folder syncs to. It only ever rewrites a file it made itself. Uncheck *Keep a copy in the project* to keep it linked instead |
| **Freeze for submission** | Writes a small `<document>-references.bib` holding only what the document cites and points the document at it (undoable) — one complete bibliography to hand in with the essay |
| **Get latest from GitHub** | ☰ → *Get latest from GitHub* brings everything backed up online down to this computer and sends nothing back — for sitting down at another machine and picking up work in progress. Edits made here are saved as a version first so nothing is lost, and if the same part of a document changed in both places Zerkalo changes nothing and tells you. When Zerkalo starts it also checks quietly: a computer that is simply behind catches up by itself, and one with its own un-backed-up work is offered *Get it* instead of being changed. On a brand-new computer, pointing the setup wizard at your existing online copy now brings your writing down first |
| **Replace with GitHub's copy** | If the online copy and this computer disagree, or whenever you want this computer to match GitHub exactly: ☰ → Version history → *Replace this computer's copy with GitHub's…* (also offered from the disagreement message). It asks first, and before changing anything it keeps everything that was only on this computer in a saved copy (`before-replace-<date>-<time>`) so nothing is lost. Nothing is sent online |
| **Recover…** | ☰ → *Recover…* is the one place to get something back. It says in plain words how safe your work is, merges versions saved on this computer and backed up online into one timeline with the changes highlighted, and **searches every earlier version** for words you remember. *Bring back as a copy* saves the old text beside the original as a new file; *Replace what's here…* is a separate, confirmed step that keeps the current text first (Ctrl+Z undoes it). Also lists the saved copies made before *Replace with GitHub's copy*, and leads to the Trash and Get Latest |
| **One thing at a time** | At start-up, writing kept from a crash, newer writing waiting online and the welcome window take turns instead of appearing together |
| **Easier on the eyes** | Ctrl+= / Ctrl+- / Ctrl+0 resize the writing (remembered). Follows the system's high-contrast and reduced-animation settings. Every icon-only button has a screen-reader name (a test enforces it), and version comparisons use strikethrough and underline as well as colour |
| **A steady "is my work safe?" line** | The status bar always says where your writing stands: "Saving as you write", "Saved on this computer", "Saved · backed up 12 min ago". A backup that doesn't go through shows a calm strip above the editor ("Your work is saved on this computer…", with Details) that clears itself when a backup works. The preview shows progress only for updates that take over a second |
| **A calmer voice** | Every message follows [docs/VOICE.md](docs/VOICE.md): it says what is safe first, avoids blame and alarm words, labels buttons by what they do ("Save and close", "Close without saving", "Keep editing"), and keeps technical detail under a "Details" line. Closing a document without saving still keeps what you were writing as a saved version in Recover…. Writing stats say words "added" or "trimmed" and have no streak |
| **What's new** | After an update, the What's new dialog shows each release you missed (read straight from `CHANGELOG.md`, so it can't fall behind), and it's always in ☰ → Help & about → What's new |
| **Tell Kartoteka** | Off by default. With a Kartoteka vault as the source, adds one small file to the vault's `projects/` folder (named for this computer) listing the project's documents, so Kartoteka's *Used in* shows where each source is cited |
| **First-run bibliography** | The Citations panel can start a brand-new `.bib` file with one click — no need to already have one before adding your first source |
| **Inline diagnostics** | Things to look at, shown as underlines in the editor, a quiet count at the bottom and a dimmed "Preview paused" note over the last good preview; warnings are just "notes". The "Things to look at" panel translates Typst's message into plain language, quotes the line with the exact characters at fault underlined, and offers one main button (Fix, or Show me) plus a ⋯ menu (copy details, search the Typst forum); F8 / Shift+F8 step through them. A "Show technical details" switch adds the exact wording. If you stay stuck, a "Still stuck?" section shows what changed since it last worked, can go back to that version, and can copy a help request. A failed save (full disk, read-only folder…) stays as a bar above the editor with Try again / Save a copy elsewhere, and other failures give a plain-language reason |
| **Find & replace** | `Ctrl+F` opens the bar (with your selection, if any) and pressing it again moves to the next match; Enter / Shift+Enter step forward and back; `Ctrl+H` opens it with Replace. Searches as you type from three letters. Accents are ignored unless you ask (`zizek` finds Žižek), a capital letter makes the search case-sensitive, and a space also matches a line break, so a phrase the source wraps is still found. Every match is highlighted with marks beside the scrollbar, the current one in your accent colour, centred, with the preview following it; the count stays right while you edit. Replace one or all (one undo step, never touching text simple mode hides), with `$1` groups in regex mode. Screen readers hear "3 of 20" |
| **Find in files** | `Ctrl+Shift+F`, or "All files" in the find bar; searches every `.typ` file in the project the same way, including unsaved typing in open documents, and replaces across them |
| **Spell check** | Blue wavy underlines on misspelled prose words (amber with a faint wash on dark pages); right-click for suggestions, Ignore all; a "spelling" button in the status bar (or `Shift+F7`) walks through each flagged word one at a time (change, change all, skip, skip all, add to the dictionary or the project's); language selector in Settings; optional autocorrect on word boundary |
| **Breadcrumb bar** | Heading path shown above the editor (e.g. "Introduction › Methods") updated as the cursor moves |
| **Scratch notes** | Notes to yourself that show on the page: what a paragraph still needs, a source to find, a question to ask. `#scratch[…]` sets them small and bulleted on a soft sage wash with a sage line down the left, right beside the paragraph or section they're about, so you see them as you read the draft back but never mistake them for the text (a `//` comment never reaches the preview; a footnote is for the reader). Each bracket is a bullet (`#scratch[One][Two]`), or write a `- ` list inside one. Select text and press `Ctrl+Shift+N` (or the pencil button on the format bar) to turn it into a note, again to turn it back; `#scr` in the completion list inserts one too. New documents define `#scratch` in their setup; in an older document the first Ctrl+Shift+N adds the definition for you. To leave every note out of a final copy, add `#let scratch(..notes) = none` below the template block. Notes are left out of the word count. The eye button beside the pencil hides every note in the preview while you read the draft through; the document keeps them. The Help window's Cheatsheet tab has a section on it |
| **Rubrics** | On by default for new templates (**Rubrics** under Sections in the template dialog): `#rubric[The people stand]` sets instructions for whoever leads a liturgy in crimson italic after a hanging pilcrow, and a rubric over several lines gives each `- ` point or paragraph its own. **rubrics** in the status bar hides them in the preview; export and print keep them |
| **Citation needed** | `#rem[]` shows **CITATION NEEDED** in bold capitals on a soft ochre highlight, for a claim whose source you haven't found yet. Every new document defines it; the **?** on the format bar or `Ctrl+Shift+C` types it at the cursor (and adds the definition to an older document). Anything inside the brackets prints after it in brackets, still bold on ochre (`#rem[Livy?]` reads **CITATION NEEDED (Livy?)**), so you can note where you think the source is; it's left out of the word count. Setting `#let rem-hidden = true` in the document's setup hides every marker at once, for a clean copy |
| **Auto-pair brackets** | Typing `(`, `[`, `{`, or `"` inserts the closing character and positions the cursor between them |
| **Only one window** | Settings → General → Windows → *Only one window* (remembered, off by default): opening Zerkalo again, from a keyboard shortcut or the app menu, raises the window you already have instead of opening another. Files opened from your file manager still go to that window |
| **Typewriter scrolling** | Optional (Settings → Editor); cursor stays fixed at ~45 % from the top of the viewport |
| **Editor line spacing** | Settings → Editor → Compact / Normal / Spacious (the editor only, not the document) |
| **Document line spacing** | "spacing" on the format bar, beside font and size: Single, 1.5 Lines or Double. With nothing selected it sets the whole document (the same setting as the document style dialog); with text selected it sets just those paragraphs, wrapping them in `#[#set par(…) …]`, and choosing the document's own spacing there unwraps them again |
| **High contrast mode** | Settings → Editor → High contrast; forces white-on-black in the editor |
| **Comfort** | Settings → Comfort: messages that stay until closed, reduced movement, a steady cursor, a quiet colour for problems, status-bar numbers that change when you pause, spelling that leaves the word you are writing alone (F7 checks everything), a "where you left off" line, notes for next time, a mark on your place after a break, an optional session clock, and a choice of what happens after an update or when newer writing arrives from your backup. Nothing nags, and nothing is a mode |
| **Writing history** | The "writing history" button in the status bar opens a record of how a project was written, to show a teacher: every saved version with its date and what changed (from the project's backup history), the stretches of time you spent typing and any larger text pasted in (a private record of times and amounts, never the text), and how to check it all against the project's real history and GitHub's own record. Read it in words or line by line, for the whole project or one document, then save it as a text file or PDF with your name and course on top |
| **Theme** | System / Light / Dark, set from the hamburger menu — follows libadwaita's colour scheme by default |
| **Word count** | Live count and reading-time estimate in the status bar; selection shows "N words, M sentences selected". For author-date styles (APA, Chicago author-date, Harvard, MLA…) a "citations in count" toggle adds the words in-text citations print — "(Smith & Jones, 2019)" is four — to every count; off by default |
| **Word-count goal** | Set one in Settings, or add `// @zerkalo-goal: 3000` near the top of a file for that file alone; a progress ring tracks it in the status bar |
| **Body page count & page limit** | The preview's page counter reads e.g. `3 / 12 · 9 body`: the body leaves out the title page, table of contents, references and appendices (a page shared with the body still counts as body). Hover for the breakdown. Set a page limit in Settings, or add `// @zerkalo-page-limit: 10` near the top of a document, and it reads `9 of 10 body`, turning orange once over. Generated documents are understood as they are; in your own, put `<body-start>` on the first heading after a title page, and `<appendices>` on appendices whose headings don't begin with "Appendix" |
| **Session delta** | Status bar shows `↑ N` words added since the file was opened |
| **Cursor position** | Line and column in the editor status bar |
| **Template toggle** | Off by default — the "show template"/"hide template" status-bar button shows or hides the document's technical setup lines above the body, so you can focus on writing prose; change them from the Template button instead |
| **Focus Mode** | Hides the sidebar and secondary panels for distraction-free writing |
| **What things do (F1)** | Labels every panel and control on screen with a bubble explaining it, drawn over the running window so the program stays visible underneath; Escape or a click dismisses. Covers the main editor window, the Library window, and the New from template / Change document style dialog. Also reachable from ☰ → Help & about → What things do, not just the F1 shortcut |
| **Guided tour** | A short, step-by-step walkthrough of the essentials — editor, preview, template, library, sync, compile mode — shown automatically the first time Zerkalo runs, and replayable anytime from ☰ → Help & about → Take the tour |
| **Command palette** | `Ctrl+K`; fuzzy search over app commands and document headings; `Ctrl+G` for headings only |
| **Session restore** | Open files, active tab, and cursor positions are restored on next launch |
| **Save-before-close** | Closing with unsaved files shows a dialog listing modified files with Save All / Discard / Cancel |
| **Configurable keybindings** | Edit `~/.config/zerkalo/keybindings.toml` to remap any shortcut |

### Sidebar
| Feature | Detail |
|---|---|
| **Document outline** | Heading tree with cursor-tracking highlight; click to centre and select the heading in the editor; a folder toggle switches to a manuscript-wide view — headings and word counts rolled up across every file reachable from the project root via `#include`/`#import`, not just the open one |
| **Symbol insert** | One-click insertion of Cyrillic, Greek, Hebrew, Sanskrit, and common math symbols/operators (∑, ∫, ≤, ∈, →, ℝ, and more) — the math ones insert as plain Unicode, which Typst renders correctly inside `$...$` |
| **File tree** | Project `.typ` files; collapsible subdirectory headers; click to open; `+` / folder buttons to create files or folders; drag to reorder; the compilation root is marked in bold; right-click for Set as Root, Insert `#include`/`#import` (each with a tooltip explaining what it does), Delete |
| **Citation panel** | Searchable list of all bibliography entries; double-click or Enter inserts the `@key` at the cursor (type a page in the box above first and it is inserted as `@key[p. 12]`); a + button starts a new bibliography if none is set yet |
| **Comments** | Threaded, resolvable comments anchored to a line — not edited into the Typst source, so a comment can never break compilation or leak into an export. `+` leaves a note at the cursor's current line; click a comment to jump to it. Anchors survive edits elsewhere in the document (re-located by matching the commented line's text, not just its line number) |
| **Suggested edits from Word** | Importing a `.docx` with track changes turns its `<w:ins>`/`<w:del>` runs into pending suggestions in the Comments panel — both the proposed addition and the proposed removal are inlined into the document so you review them in context, with Accept/Reject buttons per suggestion. Accepting a deletion (or rejecting an insertion) removes that exact text from the document; the reverse choice just marks it resolved and leaves the text as-is |
| **Autosave** | On by default — saves the document a few seconds after you stop typing and whenever you switch away, compile, export or quit; toggle it with "autosave" in the status bar. Separate from Snapshots, which Ctrl+S still takes |
| **Snapshots** | Local, automatic version history on every save, with a clean diff view and a confirmed restore |
| **File history** | Git-backed history of a synced document's earlier versions and what changed, shown without leaving the app |
| **Dependency graph** | Visualises which files `#include`/`#import` which — an opt-in view for multi-file projects |
| **Package browser** | Lists Typst packages already downloaded to the local cache, with one-click `#import` insertion |

### Multi-file projects
| Feature | Detail |
|---|---|
| **New Project wizard** | ≡ → New Project… — names, slugifies, and creates a project folder with starter files; templates: Blank, Essay, Journal / Thesis, Theological Journal |
| **Compilation root** | One file is the Typst entry point; Zerkalo auto-detects it from the import graph or reads `.zerkalo/config.toml`; marked in bold in the file tree |
| **Root switcher** | Turn on "project" beside the document title → Set…; or right-click any file → Set as root file; writes `root_file` to `.zerkalo/config.toml` and recompiles |
| **#include / #import helper** | Right-click a file in the tree → Insert `#include` or Insert `#import`; path is automatically relative to the root's directory |
| **Project config** | `.zerkalo/config.toml` inside the project folder — overrides `root_file`, `bib_path`, `file_order` for that project |

### Document Library (`Ctrl+L`, or the Library button at the top left)
| Feature | Detail |
|---|---|
| **SQLite-backed library** | Every `.typ` document Zerkalo knows about, with search, sort, and filter |
| **Search** | Looks through every document by default — titles, the text inside them, notes, file names, labels and the authors they cite — as you type, with accents ignored (`zizek` finds Žižek) and half-typed words matched. Each result shows a line of the document around what was found, with the match in bold. Searching from inside a project or label says so and offers one button to hold the search to that view; Escape drops the search. `Ctrl+F` or `/` jumps to the search box |
| **Kept in your folder** | Labels, projects, pins and renamed titles (and notes, if you opt in) are also written, a few seconds after you change them, to small text files in `.zerkalo/library/<this machine>/` inside your Zerkalo folder, so they back up and travel with it (a document's `essay.typ.toml`, a project's file, `labels.toml`, and a README). **Each machine writes only its own folder**, so two machines never edit the same file and the data can never cause a git conflict that holds up the backup of your writing. **Notes are not included** unless you choose “…and include my notes” in the Library's View menu — they're private writing, and the folder is usually pushed somewhere. The same menu switches the whole thing off. It never touches a document and never deletes, writes atomically, waits while a sync is running, and updates a file only if it still holds exactly what it last wrote |
| **…and brought back from it** | On a new machine, after the Library has been lost, or when another machine's folder arrives (right after a sync, and at startup), Zerkalo merges every *other* machine's folder into the Library. It adds labels, and takes a label off a document only when the other machine took it off since the two last agreed — a label that's only here is never taken away, and one you removed here doesn't come back; project members are only added; a pin, archive flag or renamed title follows a change made elsewhere only if you haven't changed it here; notes are never lost (if both sides differ, both are kept); no document is ever touched, nothing is deleted, and no other machine's folder is ever changed. A copy of the whole library is saved first — and if that copy can't be saved, nothing is changed (the last five are kept) — and a notice says what was brought in. A file Zerkalo can't read, or whose document isn't on this machine yet, is left alone and tried again later. |
| **Missing files** | A document whose file has been moved or deleted is dimmed and marked "missing"; its ⋯ menu offers **Locate file…** to point the Library at the new place |
| **Organisation** | Two ideas: **Projects** (documents that belong together, in an order, with a root file) and **Labels** (your own words, any number per document, each with a colour — automatic unless you choose one). A nested name like `Liturgy › Advent` does the job of a sub-category. Sidebar views: All Documents, Recent, Needs a label, each project, each label, Authors, Archive and Trash. A label or project's ⋯ menu (or right-click) renames, recolours and deletes it |
| **Organize…** | One popover for a document or a whole selection, from the row's ⋯ menu or the bar that appears when you select: type to find or create a label, tick labels and projects (a dash means only some of the selected documents have it), and pin — each change applies at once. Drag a document onto a label or a project in the sidebar to do the same in one move (nothing you drag can reach the Trash — Delete is always a deliberate menu choice, with Undo) |
| **Authors** | A section of its own in the sidebar, separate from labels and made automatically: every author a document cites, as `Surname, I.` (first initial), read from the document's citations — including those in files it `#include`s — against the bibliography it names or the one in Settings. Click an author to see everything that cites them; search finds them too, and a document's tooltip lists who it cites. Kept up to date as documents are opened, saved and rescanned, so there is nothing to maintain |
| **Views** | One line per document with its prose word count; a compact list for dense libraries (View menu ⋯ at the top). Sort, compact and window size are remembered |
| **Selecting** | Hover a row for a checkbox at its left and a ⋯ menu at its right; Shift+click selects a range, Ctrl+click toggles, Ctrl+A selects all, Escape lets go. Once anything is selected a plain click toggles instead of opening |
| **Sidebar** | Library views, then Projects, Labels and Authors, each (bar Authors) with a + to make a new one; Archive and Trash sit at the bottom. Empty sections and empty views say what they're for and offer the next step |
| **Document management** | Pin, archive, delete (to the Trash, with restore), and remove from the list (delists without touching the file on disk). Archive and Delete show an Undo button for a few seconds; removing from the list asks first |
| **Bulk operations** | Multi-select for archive, Organize (labels, projects, pin) and remove |
| **Import** | New document and Import… are both reachable directly from the Library header |
| **Auto-registration** | Any `.typ` file opened in the editor is added automatically, and the Zerkalo folder is scanned at startup (its top-level `Templates` folder is skipped — those are starting points, not documents). Word counts and the search index are kept in the library, and only files that have changed are read again |
| **Move into Zerkalo folder…** | For a document saved outside your Zerkalo folder (dragged in from elsewhere, or from before name-only New document existed), moves the `.typ` file and its comment/template sidecars in, picking a free name on a collision. Only offered when the document isn't currently open |

### Document workflow
| Feature | Detail |
|---|---|
| **Live preview** | Auto or manual compile (status-bar toggle; manual is the default) — Auto recompiles on every edit, debounced with a configurable delay; all pages rendered; embedded Typst engine — no binary required; Ctrl+click or double-click anything in the preview to jump to its exact spot in the source, or Ctrl+click in the text to show that spot in the preview; drag across the pages to select text (triple-click a line, Ctrl+A all) and Ctrl+C or right-click → Copy to copy it |
| **Cheatsheet & Help panel** | Toggle (`?` button) in preview toolbar shows a reference panel (Overview, Cheatsheet, Projects, Shortcuts, FAQ, About) in place of the preview |
| **Style switcher** | Header-bar dropdown applies a citation style to the open document — its headings, paragraph indent and justification, language, and bibliography style and title; button label shows the detected style name ("GOST 7.32") |
| **Citation styles** | SBL, Chicago (notes-bibliography and author-date), MLA 9, APA 7, ASA, Turabian, Harvard (Cite Them Right), IEEE, GOST R 7.0.5 and Vancouver. Choosing one in the template dialog also sets its margins, line spacing, font size, page-number position and heading numbering (all still editable); MLA, APA, SBL, IEEE and GOST also get the title page, header and heading numbering their manual describes. `CITATION-STYLE-AUDIT.md` records how each was checked |
| **New documents** | New document, New from template, the Library's New document, and Save As only ask for a name — Zerkalo adds `.typ` and saves the file in your Zerkalo folder, where the Library lists it, so fonts and bibliographies always resolve. No save-anywhere file dialog |
| **New from template** | Dialog with tabs for Document, Layout, Sections, Languages, and Packages — generates a complete `.typ` preamble; package descriptions lead with plain language, with the underlying Typst syntax in a tooltip |
| **Saved templates** | The template dialog's gallery keeps your own templates under the built-in presets — set the form up, name it, and start future documents the same way. Stored one file per template in `~/.local/share/zerkalo/templates/` |
| **Change document style** | ☰ → Document tools → Change document style — re-applies preamble settings from a per-document `.zerkalo.toml` sidecar; splices at the `// ── Document body` marker so body content is never touched. Applying a template to a document that never had one adopts its existing text as the body instead of discarding it |
| **Poetry** | A Poetry document type in the template gallery (Classic or Elegant, optional line numbers every 1/2/5/10 lines), built on the [verseatile](https://typst.app/universe/package/verseatile) package and used only by poetry documents. Enter at the end of a verse line inside a `#poem` adds the trailing `\` for you; Ctrl+K → *Insert poem* / *Insert verse quotation* works in any document, essays included |
| **Clinical verbatim** | A Clinical Verbatim document type in the template gallery for pastoral and clinical practica: a conversation set as a numbered script with any number of speakers (`#P[...]`, `#R[...]`, or `#say("Nurse", [...])`), optional *Felt* and *Note* margin columns on each line, stage directions (`#stage[...]`), scene breaks (`#beat[...]`), a who-is-who box, and Context, Reflection and For-the-group sections. The title block and running header carry a confidentiality line; the Help window's *Verbatim documents* section has the full syntax |
| **Insert table** | ☰ → Document tools → Insert table — set row/column count, per-cell text, per-column alignment, an optional header row, and per-cell colspan/rowspan, then generate a `#table(...)` block at the cursor. A form-then-generate dialog, not a live in-place editor — re-run it to build another table rather than editing an inserted one in place |
| **Citations & Bibliography** | ☰ → Document tools → Citations & Bibliography — a fuller view of the loaded bibliography than the sidebar Citations panel, including project-wide citation key rename |
| **Project File Map** | ☰ → Document tools → Project File Map — visualises which files `#include`/`#import` which, opened as its own window |
| **Document import** | Ctrl+Shift+I, or Import… in the Library window — converts to Typst, with a preview before anything is written. Word (`.docx`), OpenDocument (`.odt`) and Markdown are read by Zerkalo itself, so they need nothing installed; LaTeX, HTML, EPUB and RTF use `pandoc`, and PDF uses `pdftotext` |
| **Export** | PDF, HTML and Word compile in-process (all via the embedded Typst compiler — no `pandoc`); LaTeX and EPUB go through `pandoc` — the export dialog checks upfront whether it's available and disables those two if not, instead of only failing after you've clicked Export. Word comes in two versions, both built to drop straight into a layout program: **Word for InDesign** gives every paragraph a named style (Heading 1–6, Body Text, First Paragraph, Block Quote, Bibliography, footnote text…) carrying your document's fonts and sizes, with citations, footnotes and margin notes as real footnotes numbered together; **Word for Canva** is the same, but since Canva has no footnotes, notes are numbered in the text and listed at the end. Choose the destination folder (remembered), and optionally open the result when done — PDFs and EPUBs in [Pereplyot](https://github.com/calstfrancis/pereplyot) when it's installed, anything else in your default app |
| **Cited references export** | The Export dialog (and the Citations & Bibliography window) can write a `.bib` or Hayagriva `.yaml` holding only the entries a document — including everything it `#include`s — actually cites. Reads from a `.bib`, a `.yaml`, or a Kartoteka vault |
| **Print** | `Ctrl+P` opens the Fond print window — a preview of every sheet, the printer, copies, two-sided and black and white, one/two/four pages a sheet or a fold-and-staple booklet, three quick setups, and the document's own paper. Print goes straight to the printer (the system print dialog is one click away beside it), or Save as PDF. Text prints as vectors where the job allows |
| **Font management** | Settings → Editor → Document Fonts → Manage available fonts… — searchable list of system fonts; enable/disable; set default sans/serif fonts used for new documents and template previews |
| **GOST Type B font** | Bundled and installed automatically on first launch |

### Setup & sync
| Feature | Detail |
|---|---|
| **Setup Wizard** | Three screens: sign in with GitHub, confirm a repository name, done. The git identity comes from the account (never typed), the repository is created and linked, and the first version is pushed, all behind one button. A folder or drive works instead of an account; git is bundled, so nothing needs installing |
| **Save & back up** | `Ctrl+Shift+B` — commits and pushes to all configured remotes in one click |
| **Backup stays in your work folder** | Automatic backup only touches your work folder's repository. Any other git folder asks "Back up … with Zerkalo?" once, then is remembered. Repositories whose own git settings would run a program (hooks, `core.fsmonitor`, ssh commands, filters) are refused |
| **Automatic backups** | Once a backup location is set up, Zerkalo saves and sends a version on its own while you write, and once more on the way out if anything's still unsent — quiet by design |
| **Plain language throughout** | Setup, sync, and history surfaces describe git in terms of what it does ("save a version," "online copy," "backup location"), not git's own vocabulary |

---

## Requirements

| Tool | Purpose | Install |
|---|---|---|
| `pandoc` | LaTeX and EPUB export; LaTeX, HTML, EPUB and RTF import (Word, OpenDocument and Markdown import need it no longer) | system package — the Export dialog detects whether it's available and tells you if it's missing |
| `hunspell-en` (dictionary files only — spell checking itself is built in, no `hunspell` command needed) | English dictionaries (example) | `apt install hunspell-en-us` · `dnf install hunspell-en` · `zypper install hunspell-en` |
| `git` | Version history and sync | **bundled in the flatpak** — the GNOME runtime ships none; system package otherwise |
| `tinymist` | LSP completions (optional) | `cargo install tinymist` for source builds |

> **Note:** `typst` and `pdftoppm` are not required. Compilation and preview rendering are handled in-process by the embedded Typst engine.

---

## Installation

Zerkalo is distributed as a Flatpak via a self-hosted repository.

### Add the repository

```bash
flatpak remote-add --user calstfrancis \
  https://calstfrancis.github.io/flatpak/calstfrancis.flatpakrepo
```

### Install

```bash
flatpak install calstfrancis io.github.calstfrancis.Zerkalo
```

### Update

```bash
flatpak update io.github.calstfrancis.Zerkalo
```

### Uninstall

```bash
flatpak uninstall io.github.calstfrancis.Zerkalo
```

---

## Building manually

Runtime dependencies: GTK4 ≥ 4.10, libadwaita ≥ 1.5, GtkSourceView 5, libgit2, OpenSSL, D-Bus.

```bash
# openSUSE
zypper install gtk4-devel libadwaita-devel gtksourceview5-devel libgit2-devel openssl-devel dbus-1-devel pkgconf-pkg-config gcc

# Debian / Ubuntu
apt install libgtk-4-dev libadwaita-1-dev libgtksourceview-5-dev libgit2-dev libssl-dev libdbus-1-dev pkg-config gcc
```

```bash
cargo build --release
```

`./install.sh` does this for you — building from source and installing to `~/.local/bin`, with icons
and a `.desktop` file — for anyone who'd rather not use the flatpak.

---

## Configuration

Global config at `~/.config/zerkalo/config.toml`:

```toml
work_dir               = "/path/to/your/work/folder"
bib_path               = "/path/to/references.bib"   # optional — a .bib/.yaml file, or a Kartoteka vault folder
debounce_ms            = 800
auto_compile           = false   # false = manual compile (default); true = auto
theme                  = "system"    # "system" | "light" | "dark"
editor_font_family     = "Monospace"
editor_font_size       = 13
editor_tab_width       = 2
editor_show_whitespace = false
preview_zoom           = 1.0
```

Keybindings at `~/.config/zerkalo/keybindings.toml` (created with defaults on first launch):

```toml
save        = "ctrl+s"
compile     = "ctrl+shift+p"
find        = "ctrl+f"
quit        = "ctrl+q"
next_tab    = "ctrl+tab"
prev_tab    = "ctrl+shift+tab"
add_reference = "ctrl+shift+r"
```

All settings are also editable via **☰ → Settings** inside the app.

If Zerkalo ever crashes, it appends what went wrong (the message, the line of code and a backtrace) to `crash.log` beside its log file: `~/.local/share/zerkalo/` for a source install, `~/.var/app/io.github.calstfrancis.Zerkalo/data/zerkalo/` for the flatpak. That file is what's needed to fix it.

---

## Keyboard shortcuts

| Key | Action |
|---|---|
| `Ctrl+S` | Save current file |
| `Ctrl+Shift+P` | Compile and refresh preview |
| `Ctrl+Shift+E` | Export PDF to the Export dialog's remembered folder (no dialog) |
| `Ctrl+P` | Print |
| `Ctrl+F` | Find & replace; again for the next match |
| `Ctrl+H` | Find & replace |
| `Ctrl+Shift+F` | Find in files (project-wide) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab |
| `Ctrl+Left/Right` | Word jump (Typst-aware: `#keyword` and `@cite` count as one unit) |
| `Ctrl+Shift+Up/Down` | Jump to previous / next heading |
| `Ctrl+click` (in the text) | Show that spot in the preview |
| `Ctrl+D` | Duplicate line or selection |
| `Ctrl+/` | Toggle line comment |
| `Ctrl+Shift+N` | Put the selection in a `#scratch[…]` note (again to take it out) |
| `Ctrl+Shift+C` | Mark a claim **CITATION NEEDED** (`#rem[]`) |
| `Alt+Up` / `Alt+Down` | Move the line (or selected lines) up / down |
| `Alt+Shift+Right` / `Alt+Shift+Left` | Select more (word → brackets → line → paragraph → section → document) / select less |
| `Enter` in a list | Starts the next item; on an empty item it ends the list |
| `Tab` / `Shift+Tab` in a list | Nest / un-nest the item |
| `Ctrl+V` over selected text | Pasting a copied web address makes the selection a link |
| `F1` | Label every panel and button on screen; Esc or a click closes |
| `Ctrl+K` | Command palette (commands + headings) |
| `Ctrl+G` | Command palette — headings only |
| `Ctrl+Shift+S` | Save as a new file |
| `Ctrl+Shift+B` | Save a version & back it up (git sync) |
| `Ctrl+Shift+I` | Open the Import picker |
| `Ctrl+Shift+V` | Paste as document (reads clipboard text as Markdown) |
| `Ctrl+L` | Open the Library |
| `Ctrl+Shift+H` | Keyboard shortcuts help (dynamic, reads `keybindings.toml`) |
| `Ctrl+?` | Open the Help window |
| `Ctrl+Q` | Quit |
| `@` | Citation popup (requires a bibliography); works right after a word too, so type `\@` for a literal at-sign |
| `!` | CV-entry popup (CV mode, requires a Skrizhal file) |
| `#` | LSP completion popup (tinymist, where available) |

Configurable keys are remapped in `~/.config/zerkalo/keybindings.toml`; the rest are fixed.

---

## Porog

`zerkalo --search-json WORDS` (flatpak command `zerkalo-search`) lists the `.typ` files in the work folder that match, and `zerkalo --new-document=TITLE` opens the document named TITLE there, making it blank first if it is not there yet. Both are for the Porog launcher.

`zerkalo --whats-new-json` (flatpak command `zerkalo-whats-new`) prints the newest release's name and changes as one line of JSON, for the What's New icon on this app's row in Porog.

## Porog status file

Zerkalo writes `~/.local/share/fond/status/zerkalo.json` (the `fond-status` format from `fond-core`) whenever a document is opened or its tab is switched to: the last three documents, newest first, each with its title, file name and the path that reopens it. Porog, the Fond suite launcher, reads it to offer *Resume* and hands the path back to `flatpak run`. The code is `src/porog_status.rs`; all of its disk access is on one worker thread.

## Related projects

Zerkalo is part of the **Fond** suite of plain-file, offline-first tools:
[Kartoteka](https://github.com/calstfrancis/kartoteka) (reference manager, usable as a live
bibliography source above) and [Skrizhal](https://github.com/calstfrancis/skrizhal) (CV/résumé
element database, used by Zerkalo's CV mode).

---

## License

MIT
