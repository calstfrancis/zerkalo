# Changelog

All notable changes to Zerkalo are recorded here.  
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.82.2] "Steady Line" — 2026-12-31 — A safer link to the keyring

### Security
- **A safer link to the keyring.** The GitHub sign-in that every Fond app shares now reaches your system keyring through zbus 6.12, so a single message on the session bus can no longer cut Zerkalo off from your saved sign-in or make it use up memory (RUSTSEC-2026-0740). Your sign-in carries over as it is.

## [0.82.1] "Same Roof" — 2026-12-31 — Moving into the Fond folder again

### Fixed
- **Moving into the Fond folder again.** After switching back to the old work folder, moving in again stopped because the Fond folder already had a copy. It now picks that copy up: files changed in the old work folder since come in, files changed only in the Fond copy stay as they are, and if a file changed in both places nothing is copied and the file is named. A file in the Fond copy is replaced only when its version is already in the Fond folder's backup, and the old work folder is never changed. The same goes for a computer whose Fond folder already has the work folder from another computer.
- **Skrizhal's CV elements file stays out of the move.** Zerkalo reads it where it is, and Skrizhal writes it there, so the copy the move used to make in the Fond folder was a stale duplicate nothing read. A copy left by an earlier move isn't touched.
- **Other backup locations are named before the move.** Remotes other than origin keep everything up to the move but can't take the Fond folder's one backup, so the move dialog now names them and says they start again if you switch back.

## [0.82.0] "One Roof" — 2026-12-28 — Your work folder in the Fond folder

### Added

- **Move into your Fond folder.** Once you have chosen a Fond name in Porog (menu, Your Fond), Settings, Backup locations has a Fond folder row that moves your work folder into `Documents/fond-<name>/Zerkalo`, backed up with your other Fond work to one private repository, `fond-<name>`, made at the first backup. Zerkalo saves your documents and closes; when you open it again it copies the work folder, checks every file byte for byte, and only then switches, taking your recent files, open documents and Library with it. The old folder and its backup are not changed or deleted, and Use old folder again switches back the same way without deleting anything either.
- In the Fond folder, a backup commits only Zerkalo's own folder, never another app's files, and brings in another computer's changes only where nothing changed here, with no rebase and no forced push. Replace with GitHub's copy and extra backup locations stay with folders outside the Fond folder, since the Fond folder's backup is shared by every Fond app.
- A CV elements file that Skrizhal has moved into the Fond folder is read from there, even though Settings still names the old file.

## [0.81.0] "Side by Side" — 2026-12-27 — Two columns, your own template lines and caption styles

### Added

- **Two columns from the format bar.** The new columns button beside line spacing sets the whole document in one or two columns, and says which it is. The same menu places figures and tables: where you put them, at the top or bottom of the column, or across both columns. With the cursor inside a figure it places just that figure, so a wide table can span the page while the rest stay in their column. Change document style… has the same choices under Layout, along with the gap between columns. Title pages stay whole, and in two columns the abstract and keywords run across the page above the text.
- **Your own template lines are kept.** Every template now has a "Your template" section just after Zerkalo's own setup. Put your own `#set`, `#show` and `#let` lines there and they stay exactly as you wrote them when you change the document style, switch columns or update the template. They come after the template's rules, so they win. Documents you already have get the empty section the next time you press Apply. Anything you added elsewhere above the document body is still rebuilt, as before, so move it into the new section.
- **Caption styles.** Under Layout in Change document style…, Captions sets the text size of every figure, table and image caption, how the "Figure 1:" label looks (plain, bold, italic, bold italic or small capitals) and how the caption's own words look (plain, italic or bold).

## [0.80.2] "Clean Line" — 2026-12-27 — A safer link to the keyring

### Security

- **The GitHub sign-in's keyring connection is up to date.** The shared Fond GitHub sign-in now talks to the system keyring through zbus 6.9, clear of RUSTSEC-2026-0724, where one malformed D-Bus message could cut the app off from the keyring for the rest of the session. Your saved sign-in carries over as it is.

## [0.80.1] "Taking Turns" — 2026-12-27 — A library that opens from two places at once

### Fixed

- **Opening a new library from two places at once.** When two connections opened a brand-new library at the same moment, one of them could be refused with "database is locked" instead of waiting its turn, and if that was the Library's background worker it stopped for the rest of the session. Both now wait for each other. This was also why one of the Library's tests failed now and then.

## [0.80.0] "Eight Hands" — 2026-12-24 — Eight new CV designs

### Added

- **Eight new CV designs.** Ledger, Timeline, Folio, Compact, Margin, Broadsheet, Chancel and Typescript join Modern, Academic, Classic and Two-Column in New from Template and the CV Style button. They show everything Skrizhal keeps that the first four leave out: where each role was, degree and field of study, the venue of a publication, the event and your role at a talk, each language's level, and DOIs. Chancel is a ministry profile with a statement of call that follows a Skrizhal profile when your CV file has one; Folio gives languages level dots in a tinted sidebar; Compact fits one page and lists your Skrizhal tags as keywords. CVs you already have can switch to any of them from the CV Style button.

## [0.79.0] "Whole Folio" — 2026-12-19 — The whole document in the preview, and rubrics over several lines

### Changed

- **The preview draws the whole document again.** Every page is drawn after each update, so you can scroll anywhere without pages filling in as they come into view. Pages that haven't changed are still reused rather than drawn again. A long document holds every page as a picture once more, so it uses more memory than in 0.74–0.78.
- **Rubrics on new templates.** New templates come with Rubrics switched on, like scratch notes, so `#rubric[…]` works in a new document straight away. You can still switch it off under Sections in the template dialog, and documents you already have keep their own setting.
- **Rubrics over several lines.** A rubric can run over several lines, the way a scratch note does: put the brackets on lines of their own and start each instruction with `- `, or leave a blank line between instructions, and each one gets its own pilcrow. One-line rubrics and `#rubric[First][Second]` look as they did. Documents you already have do this too, with nothing to change, unless you've edited their rubric definition yourself.

## [0.78.0] "Sage Note" — 2026-12-19 — Calmer, clearer notes and citation markers

### Changed

- **Scratch notes and CITATION NEEDED stand out, calmly.** Scratch notes in the preview are no longer grey between two thin rules: they sit on a soft sage wash with a sage line down the left, in dark text that's easy to read. CITATION NEEDED moves from bright yellow to a soft ochre highlight with rounded ends. Both colours come from the Fond suite's own highlight palette, and the page itself stays white in light and dark mode. Documents you already have show the new look too, with nothing to change: Zerkalo recognises the definitions it wrote earlier and draws them in the new colours, leaving your file as it is. A definition you've edited yourself keeps your version.

## [0.77.0] "Same Key" — 2026-12-16 — One GitHub sign-in for the Fond apps

### Changed

- **One GitHub sign-in for the Fond apps.** Signing in to GitHub in Zerkalo now signs Kartoteka and Sputnik in too, and the other way round, so you only do it once. If you were already signed in, nothing changes: Zerkalo picks up your existing sign-in. Disconnect in Settings signs out of all of them.

## [0.76.0] "Fair Copy" — 2026-12-16 — Duplicate under a name you choose

### Added

- **Duplicate…** makes a copy of a document under a name you choose. It's in the file list's right-click menu, the tab menu and the main menu, and the Library's document menu. The name box suggests "Title (copy)" and won't take an empty name, a name with a slash or other characters a file name can't hold, or a name that's already in use. The copy goes beside the original, keeps its comments and style, and is listed in the Library under its own name with the original's labels and projects. It opens as soon as it's made.

### Changed

- **Duplicate from a tab asks for a name.** It used to make "name copy.typ" without asking. If the document has unsaved changes, the copy gets them and the original stays as it was last saved.

## [0.75.0] "Clear Desk" — 2026-12-16 — Calmer, clearer screens

### Changed

- **One bar above the text.** Undo, redo and the formatting buttons now share a single row. The heading path you're in and that section's word count moved to the left end of the status bar, and everything else in the status bar stays where it was.
- **Style and Document template sit in the header.** Style is beside Library at the top left, and **Document template…** is at the end of its menu. In a CV, which has no citation style, the header shows Template instead.
- **A quieter preview bar.** Recompile is a ⟳ button on the preview bar. The ⋯ menu there holds when the preview updates ("by itself" or "when I ask") and the cheatsheet and help panel. Compile time shows only when a compile is slow or fails.
- **A tidier sidebar.** The outline's Whole project switch and heading levels moved into an options menu beside the view buttons. The citation page box appears once you start searching or typing a page. The Whole project button shows only when the folder has more than one Typst file.
- **Tabs only when there are tabs.** The tab bar hides while one document is open.
- **Softer selected buttons.** Selected view buttons are a light shade rather than the accent colour, and the switches in the status bar's menus line up with the other rows and aren't bold.

### Fixed

- **The preview page is centred.** After a resize or a split change the page could sit off to one side or be cut off; it's now refitted once the new size is known.
- **The editor and preview keep their share.** Resizing the window keeps the split between them in proportion, and a narrow window never squeezes the editor under its smallest width or leaves the preview a sliver.
- **Help is in a normal font.** The Help window's text was set in the editor's monospace font.
- **The close button in the file tree has its icon.** A typo left it blank.

## [0.74.0] "Open Door" — 2026-12-15 — Ready to hand in, open to every reader

### Added

- **Build a note.** In the Citations panel, **Build a note** gathers several sources into one footnote, each with its own words before it, and **Insert note** writes it, for example `#footnote[See @a[12]; cf. @b[30–31].]`, which prints "See Ann Alpha, *First Book* (Boston: P, 2001), 12; cf. …". In Chicago, Turabian and SBL documents the note mark goes after a full stop, comma or closing quote right after the cursor, as those manuals ask, and so does a citation clicked in the panel.
- **SBL abbreviations.** SBL documents now print journals and series the SBL way: "*JBL* 138 (2019): 305" and "WBC 24", with no issue number when there is a volume and no "no." before a series number. About eighty journals and sixty series are known; a `shortjournal` or `shortseries` field in your library wins. Your library file isn't changed.
- **Hebrew and Greek.** The Hebrew option adds `#he-block[…]` for a verse or more, set right to left on its own lines, and both helpers use a font made for pointed Hebrew (SBL Hebrew, Ezra SIL, Taamey Frank or Noto Serif Hebrew) when one is installed. Greek uses your body font when it has Greek (EB Garamond, Cardo and Libertinus do) and tags it as Ancient Greek. The Hebrew inserter gains holam, qamats qatan, meteg, rafe, maqaf and the commonest accents.
- **Word to hand in.** Export has a new **Word to hand in** format for a paper you submit or send to a professor. It keeps your margins and line spacing (double stays double), real footnotes, single-spaced block quotations and notes, page breaks, and your page numbers, at the foot or in an MLA-style header with your surname. A title page stays off the page count, so the first page of text is page 1.
- **Zotero keeps working in the Word file.** In a **Word to hand in** file, every citation is a Zotero citation and the reference list a Zotero bibliography, with each source's details inside the file. A professor or editor with Zotero's Word plugin can change the style, edit a citation or add one, even if their Zotero doesn't have your library. The file shows exactly what Zerkalo printed until someone refreshes it in Zotero.
- **Zotero citations come back as citations.** Importing a Word file whose citations Zotero or Mendeley made, such as a professor's marked-up copy or a chapter from a co-author, now brings each one in as a citation (`@key`, with its page) instead of as plain text, and leaves out Word's copy of the bibliography, since Zerkalo writes it. Sources already in your bibliography keep your keys; the rest go in a `-sources.bib` file beside the document. The document gets the style the file used in Zotero when Zerkalo has it. Words like "see" before a citation can't come along, and the import preview says how many had them.
- **Quote what you highlighted in Kartoteka.** When your sources come from a Kartoteka vault, a source you've highlighted shows **3 quotations** (or however many) in the Citations panel. It lists each passage with its page and your note; choosing one puts it in as a block quote with the citation and page already filled in, and **Insert all** brings in every one. The page is the number printed on the page, from the PDF's own page numbers or the numbering you set in Kartoteka, so a highlight on the PDF's 23rd page of a book with 16 pages of front matter cites page 7. A margin note without highlighted text comes in as your note with its citation.
- **The main menu is a real menu.** ☰ now opens a proper menu: the arrow keys move through it, a screen reader hears a menu and its items, and each item shows its keyboard shortcut. Document tools, Version history, Export & print and Help & about open beside it as submenus.
- **What things do and the tour work from the keyboard.** With the labels shown (F1), Tab moves from label to label, Enter goes to that control, and Esc closes and puts you back where you were typing; a screen reader reads each label. The first-run tour starts on its Next button, Esc leaves it, and a screen reader hears each step.
- **Simple layout.** ☰ → **Simple layout** quiets the status bar to what you check while writing: whether the work is saved, what Zerkalo found, the word count and your goal. Everything else is still in the menu and on its shortcut, and turning it off brings the rest back.
- **Messages are spoken.** Short messages at the foot of the window, such as "Saved" or "Copied", are now read out by a screen reader on systems whose GNOME is older than 48, which said nothing before.
- **PDFs for archiving and for screen readers.** Export has a **PDF for** choice: for reading and printing as before, for archiving (PDF/A-2b, which many thesis offices and repositories ask for), accessible (PDF/UA-1) or both. An accessible PDF needs a document title, and Zerkalo tells you how to add one if it's missing.
- **New documents carry their title and author.** Documents made from the template dialog now set `#set document(title: …, author: …)`, so a PDF reader shows the paper's title instead of the file name and an accessible PDF can be made straight away.
- **The Citations panel says what citations leave out.** An entry with an original date or publisher (a reprint of Barth or Calvin), an article kind, a related work, or an editor who revised or redacted rather than edited now says, under its title, which of these its citations won't print, so you can put what matters in a note.
- **The preview can be read with a screen reader.** The pages are named "Preview, page 2 of 7", and when Tab or F6 lands on them a screen reader reads that page's text.
- **Problems, failed saves and backups are spoken.** A screen reader now hears when the document first has something to look at and when it's clear again, when a file can't be saved and when it's saved after all, and when a backup fails. Before, these were shown but never said.
- **F6 moves between the main areas.** F6 goes from the editor to the preview, the problems list and the sidebar in turn, and Shift+F6 goes back, skipping any that's hidden.
- **Tidy Bible references.** Document tools → **Tidy Bible references** writes every reference the usual short way: "Rom. 8.28-30" becomes "Rom 8:28–30", "II Cor" becomes "2 Cor", "Psalms 1-2" becomes "Pss 1–2", and a book that starts a sentence is spelled out ("First Corinthians 13:4 says…"). Names that are also ordinary words or names (Mark, Job, Acts) count only with a verse, and code, comments, labels and citation keys are left alone. One Ctrl+Z puts everything back.
- **Index of ancient sources.** Document tools → **Add index of ancient sources** tidies the references, then lists them at the end of the paper in canonical order under Hebrew Bible/Old Testament, Deuterocanonical Works and New Testament, each with the pages it is on. References in the bibliography and the table of contents aren't counted.
- **Josephus, Philo, rabbinic texts and the Fathers.** Document tools → **Add ancient sources helper** adds `#src`, which cites them the SBL way: `#src("Ant.", "18.116–119")` prints "Josephus, *Ant.* 18.116–119", `#src("b. Shabb.", "31a")` prints "b. Šabb. 31a", and `#src("Did.", "9.1")` prints "Did. 9.1". It knows Josephus, Philo's treatises, the Apostolic Fathers, the main works of Justin, Irenaeus, Clement, Tertullian, Origen, Cyprian, Eusebius, Athanasius, Gregory of Nyssa, Chrysostom and Augustine, and every tractate of the Mishnah, Tosefta and both Talmuds, and takes plain spellings such as "Shabb" and "Hist eccl". Where two writers share an abbreviation it asks for the author ("Philo Conf." or "Augustine Conf."). An abbreviations list of just the works you cite goes before the bibliography, and the index of ancient sources now lists these works after the Bible, under Josephus, Philo, Rabbinic Works and Early Christian Writings. To print a semicolon straight after `#src(…)`, write `\;`.
- **Check before handing in.** Document tools → **Check before handing in…** looks for what a marker would notice: citation-needed markers, scratch notes and TODOs left in, pages without numbers, margins under an inch, no PDF title, cited sources without a year or a place of publication, keys missing from the bibliography, Bible references not yet tidied, scripture quoted without naming the translation, letters that print as empty boxes, and Hebrew set in a font not made for pointing. Click a finding with a line to go there.

### Changed

- **Questions and Settings open inside the window.** Every "are you sure?" and every message box, and Settings itself, now opens over the window it belongs to instead of as a separate window, and becomes a sheet from the bottom when the window is narrow. Escape still cancels Settings and undoes any appearance you were trying out. Zerkalo now needs libadwaita 1.5 or newer when built by hand; the Flatpak already has it.
- **More of Zerkalo can be translated.** The main menu, the buttons along the top, the status bar's tips and screen-reader names, and the buttons in message boxes now come from translation files, as Settings and the problem messages already did. A check makes sure every message the program asks for is in the English file.
- **A smaller build.** Two libraries left over from the old printing code are gone, taking 23 others with them, so Zerkalo builds faster and has less to keep up to date. A new check in CI makes sure every library's licence is one Zerkalo can ship and that libraries come only from crates.io and Zerkalo's own sister projects.
- **Ctrl+Shift+S is Save as.** It used to save and back up online, which surprised anyone pressing it by habit to save a copy. Backing up is now Ctrl+Shift+B. If you changed your keys in keybindings.toml, your choices stay as they are.
- **Several sources cited together share one note.** `@a @b @c` in a Chicago, Turabian or SBL document is now one footnote with the sources separated by semicolons, as those manuals ask. To give each source its own note again, choose "One note each" under the style button; documents that chose "One note, as the style specifies" before keep one note.
- **Citations inside your own footnotes stay in that note.** `#footnote[See @a, 12.]` used to put a second footnote inside the first; the citation is now written into the note itself, in the style's full or short form.
- **Footnotes are indented and spaced.** Chicago, Turabian and SBL notes now indent their first line half an inch and have a little space between them; the indent never showed before. Choose the style again to update an existing document.
- **Block quotations are styled.** Chicago, Turabian and SBL set them single-spaced and indented half an inch with a line above and below; MLA and APA indent them half an inch. Choose the style again to update an existing document.
- **Freeze for submission keeps everything.** A library from Kartoteka or a YAML file now freezes to a YAML copy, so short titles, translators, series, "von" and "Jr." parts of names, and language all survive and short notes don't change after freezing. Exporting a YAML library as `.bib` also keeps organisations as authors, name particles, translators and short titles, and escapes `&` and `%`.
- **Quick style changes keep your font.** Picking a style from the style button no longer switches the document to Times New Roman.
- **The preview redraws faster.** Pages that haven't changed since the last draw are reused instead of being drawn again.
- **The preview draws only the pages you can see.** A long document used to be drawn in full after every pause in typing and held in memory as pictures: a 150-page test document took Zerkalo to almost 4 GB. Now only the pages on screen and a couple beside them are drawn, the rest as you scroll to them, and pages far from view are let go of; the same document stays near 600 MB. Cancel now stops the drawing at once, and an edit made while a cancelled update is still finishing waits for it rather than starting a second one alongside.
- **The Library's housekeeping runs in the background.** Bringing in labels and projects from your Zerkalo folder, writing them out, and indexing a document after Ctrl+S now happen away from the window, so a slow disk, a USB stick or a network home folder no longer makes typing stutter every few seconds.
- **Tablex is no longer offered for new documents.** It isn't maintained any more, and Typst's own `#table()` now merges cells, repeats headers across pages and styles lines. A document that already imports it keeps the import, and the switch for it still shows there.
- **Typst errors have a double underline.** Spelling keeps the wavy line, as in a word processor; an error in the Typst is now underlined twice, so the two differ by shape and not only by colour (with calm underlines on a dark page both were the same amber).
- **A failed backup looks different from one that's waiting.** The mark on the backup button is a dot while changes wait to go online and an exclamation mark in red when a backup failed; both used to be the same amber dot.

### Fixed

- **No crash when a message is spoken without a screen reader running.** On GTK 4.14, Zerkalo could close when it tried to speak a message in a session with no accessibility service running.
- **Edits made outside Zerkalo are noticed.** If another program, or a sync from another computer, changes a file you have open, Zerkalo now sees it within a second instead of only after its own sync. A file you haven't touched picks up the new text (or offers to, if you've asked to be asked first). If you have unsaved typing in it, your typing stays on screen and the other version is kept in ☰ → Recover…, so neither is lost. Saving over a file that changed on disk also keeps a copy of the version it replaces.
- **Get latest works with a GitHub token.** It used to fetch with your token and then pull without it, which could fail on a private backup. It now uses the copy it just fetched.
- **Backups can't overlap or hang.** Two syncs started close together now take turns instead of running over each other, git never stops to ask for a password nobody can see, a stalled connection gives up after a minute, and a sync that was cut off part way is tidied up before the next one starts.
- **File names in other alphabets are backed up.** Names in Cyrillic, Greek or Hebrew, or with spaces, were sometimes misread when listing what changed.
- **Saved copies are written safely everywhere.** Template sidecars, bibliography files, library exports and files brought back from Recover now all go through the same write-then-rename step as documents, so a crash mid-write can't leave half a file. Bringing back a saved copy keeps its exact bytes.
- **The Library file records its version.** It now carries a version number, so a later Zerkalo can update it in clear steps, an update that only half took is tried again at the next start, and a file from a newer Zerkalo is opened without being changed.
- **A library that can't be opened says so.** If the library database can't be opened and Zerkalo is working from a temporary stand-in, a message tells you that changes won't be kept. Upgrades to the library's layout that fail for a real reason are now logged instead of ignored.
- **Quotation marks inside quoted titles.** A title such as *The "Servant" in Isaiah* inside an article title now prints with single inner quotes: “The ‘Servant’ in Isaiah.”
- **Subtitles show in citations.** A `.bib` entry's `subtitle` and `titleaddon` were left out of every citation and bibliography entry. They're now printed after the title, as "Church Dogmatics: The Doctrine of the Word of God", for the book, collection, series and journal titles alike. Your library file isn't changed.
- **Footnotes come in with imported documents.** Opening a Word or LibreOffice file used to drop its footnotes and endnotes (Word) or run them into the sentence (LibreOffice). They now come in as `#footnote[…]` where they were. A file whose citations came from Zotero, Mendeley or EndNote, in the text or in its notes, says that those came in as plain text.
- **Shortcuts work on a Russian keyboard layout.** Ctrl+S, Ctrl+F, Ctrl+K and the other window shortcuts did nothing while the Cyrillic layout was on; they now go by the key's Latin letter, as the editor's own shortcuts already did. Shortcuts with Shift held work whatever Caps Lock is doing.
- **Keyboard focus shows in lists.** In the outline, problems and citations lists, the row you've reached with the keyboard has a clear outline again; it had only a faint shade.
- **Every icon button has a name.** The main menu (☰), the preview's ⋯ menu, the sidebar's Outline, Symbols and Files buttons, the whole-project outline switch, and the search panel's Replace and Recent buttons were read out as just "button" or "toggle button".

## [0.73.1] "Mended Seam" — 2026-12-12 — A safer JSON reader

### Fixed

- **Updated the library that reads JSON** (`serde_json` 1.0.150 to 1.0.157), which closes three security advisories: a crash on deeply nested untrusted input, one on a boolean used as a map key, and a validation skip when reading raw values. Nothing you see changes.

## [0.73.0] "Red Letter" — 2026-12-10 — Rubrics for liturgies

### Added

- **Rubrics for liturgies.** A **Rubrics** switch under Sections in the template dialog adds `#rubric[…]`, which sets instructions for whoever leads in crimson italic after a hanging pilcrow. A **rubrics** toggle appears in the status bar for documents that have it, to show or hide them in the preview; export and print keep them. Switching the option off keeps the definition if the document still uses one. Word and web export mark each rubric with ¶ in italics, without the hanging indent or the colour.

### Changed

- **Print starts on the whole document.** The print window opens with "Whole document" chosen instead of the page in view.

## [0.72.0] "Folded Flag" — 2026-12-10 — Hide every citation-needed marker at once

### Added

- **Hide every citation-needed marker at once.** New documents' setup has a `#let rem-hidden = false` line next to the `#rem` definition; change it to `true` and every marker disappears from the preview, the PDF and print, with the sentence closing up around it, so `founded #rem[].` reads "founded." rather than "founded .". Change it back to see them again. Documents made before this don't have the switch.

## [0.71.1] "Pencilled Note" — 2026-12-09 — The citation-needed note shows

### Changed

- **`#rem` prints its note.** What you put inside the brackets now shows after the marker in brackets, still bold on the yellow highlight: `#rem[Livy, book 1?]` reads **CITATION NEEDED (Livy, book 1?)**. An empty `#rem[]` still reads just **CITATION NEEDED**. A document made with 0.71.0 gets the new definition in place of the old one the next time you press the question mark or `Ctrl+Shift+C`, in the same undo step. The note is still left out of the word count.

## [0.71.0] "Yellow Flag" — 2026-12-05 — Citation needed

### Added

- **Citation needed.** Every new document defines `#rem[]`, which shows **CITATION NEEDED** in bold capitals on a yellow highlight, for a claim whose source you haven't found yet. A question-mark button on the format bar, after the scratch-note eye, and `Ctrl+Shift+C` type it at the cursor (after the selection, if there is one), with a space before it when it would otherwise run on from the word. A document made before it existed gets the definition added to its setup in the same undo step. Anything inside the brackets is a note to yourself that never prints, and it's left out of the word count. `#rem` is also in the completion list, the Help window and the Typst cheatsheet.

## [0.70.0] "Clean Leading" — 2026-12-05 — Line spacing and a clean read

### Added

- **Line spacing on the format bar.** A "spacing" button beside font and size offers Single, 1.5 Lines and Double. With nothing selected it sets the whole document, editing the same `#set par` line as the document style dialog, so each shows the other's choice. With text selected it sets just those paragraphs, wrapping them in `#[#set par(…) …]`; choosing the document's own spacing for a wrapped passage unwraps it. One undo takes either back.
- **Hide scratch notes in the preview.** An eye button beside the scratch-note pencil hides every `#scratch` note in the preview, so you can read the draft through without them, and shows them again on the next click. The document keeps its notes, and export and print still include them.

### Fixed

- **The format bar's size reads "11pt", not "11pt)",** for a document whose `#set text(…)` sets the size alone.

## [0.69.0] "Fair Copy" — 2026-12-05 — One print window for the Fond suite

### Changed

- **Printing uses the Fond suite's print window,** the same one Pereplyot has, from the shared `fond-print` crate. It keeps what Zerkalo's own sheet did (printer, copies, two-sided, black and white, one/two/four pages a sheet and booklets, the three quick setups, the document's own paper, text kept as vectors) and adds a preview of every sheet that you can step through, Save as PDF from the same window, a narrow layout, black and white that keeps its texture, and the system's print dialog one click away beside Print. The print window's settings are kept in `~/.config/zerkalo/print.json`, so the earlier print settings start afresh once.
- The document's own page numbers are shown as the pages' names in the preview.

## [0.68.1] "Quiet Margin" — 2026-12-05 — Spell check and word count that know what is writing

### Changed

- **Citations right after a word.** Typing `@` now brings up citation suggestions even with no space before it, as in `claim@smith2020`, which Typst already reads as a citation. Before, the suggestions only appeared after a space, so citing meant typing a space and deleting it afterwards. To write a plain at-sign, such as in an email address, type `\@`.
- **Scratch notes don't count as words.** Text inside `#scratch[…]` is left out of the status-bar word count, section counts, the word-count goal, the outline's per-section counts and the Library's counts.

### Fixed

- **Spell check no longer checks code or the template.** It starts at the document body, so the template's setup, title metadata and helpers are skipped. It also skips `#let`, `#set`, `#show`, `#import` and `#include` lines, and the conditions of `#if`, `#for` and `#while` (their `[…]` text is still checked).

## [0.68.0] "Grey Pencil" — 2026-12-04 — Notes to yourself, on the page

### Added

- **Scratch notes.** Every new document defines `#scratch[…]`: notes to yourself about a paragraph or section, set small, grey and bulleted between two thin rules so they never read as part of the text. `#scratch[One thought][Another]` gives one bullet per bracket, or write a `- ` list inside a single one. Select text and press **Ctrl+Shift+N**, or click the new pencil button on the format bar, to turn it into a note; do it again to turn it back. With nothing selected it opens an empty note at the cursor. In a document made before this release, the first use adds the `#scratch` definition to the document's setup for you (one undo takes it all back). `#scr` in the completion list inserts a note too, and the Cheatsheet has a new "Scratch Notes" section on when and how to use them. To leave every note out of a final copy, add `#let scratch(..notes) = none` below the template block.

### Fixed

- **Changing the style of a Verbatim document no longer breaks it.** Switching citation style rewrote the heading rules and took the verbatim helpers (`#say`, `#stage`, `#beat`, the numbered script layout) out with them, so the document stopped compiling. They now stay put, and so does the new `#scratch` definition.

## [0.67.0] "Fine Marks" — 2026-12-02 — Accents at your fingertips

### Added

- **A "Latin" tab in the symbol panel**, alongside Cyr, Greek and Heb. Accented vowels and consonants (grave, acute, circumflex, tilde, macron, breve, diaeresis, caron, cedilla, ogonek, ring, dot above and below), ligatures and special letters (æ œ ø ł ð þ ß), transliteration marks (ʾ ʿ), and common symbols (§ ¶ † ‡ © ° « » ¿ ¡ and more).
- **"Accents & Special Characters" in the Typst cheatsheet.** How to type accented letters directly, by code point (`\u{e9}`), with combining marks, and in math (`accent(e, acute)`, `hat`, `tilde`, `caron`, …), plus dashes, non-breaking space and escapes.

## [0.66.0] "Plain Proof" — 2026-11-28 — Spelling, one click away

### Added

- **A "spelling" button in the status bar**, right after "search". One click opens the step-through spell check (the same one as Shift+F7), one word at a time.

## [0.65.0] "Steady Pane" — 2026-11-25 — One window, if you like

### Added

- **An "Only one window" setting.** Settings → General → Windows. With it on, opening Zerkalo again — from a keyboard shortcut or the app menu — brings up the window you already have instead of opening another. It is remembered, and off by default so nothing changes unless you turn it on.

### Security

- Updated the `url` library to 2.5.9, which fixes a stack overflow (RUSTSEC-2026-0592) when it handles deeply nested `blob:` addresses.

## [0.64.0] "Faithful Echo" — 2026-11-23 — A template for clinical verbatims

### Added

- **Clinical Verbatim, in New from template.** A document type for pastoral and clinical practica: a conversation written up as a numbered script, followed by Context, Reflection and For-the-group sections. Any number of speakers: give each a short label (`#let P = say.with("P")`) and write their lines with it. Each line can carry a *Felt* note (what you noticed then) and a *Note* (analysis added afterwards), shown in margin columns or as footnotes. `#stage[...]` sets a pause or nonverbal moment, `#beat[...]` a scene break, and `#speakers(...)` a who-is-who box. The title block and running header carry a confidentiality line.
- **Help → Verbatim documents** explains the syntax with an example.

## [0.63.2] "Sealed Glass" — 2026-11-21 — A security and stability pass

### Security

- **A document can no longer read files outside its project.** An absolute path or a symlink in a document no longer reaches other files on your computer. An external bibliography still works, as that one file, if it ends in `.bib`, `.bibtex`, `.yml` or `.yaml`.
- **Zerkalo no longer runs a repository's own scripts.** Backups turn off git hooks and `core.fsmonitor`, and refuse a repository whose own git settings would run a program, with a message naming the setting.
- **Backup is opt-in outside your work folder.** Your work folder backs up as before. For any other git folder, Sync asks "Back up … with Zerkalo?" once and remembers your answer.
- **Imported Word and OpenDocument files are safer.** Links, images and text containing `//`, `~` or a leading `- ` no longer break or inject Typst markup; each part is capped at 64 MB, with at most 500 images and 256 MB of images; and image names can no longer escape or overwrite each other. Pandoc imports can no longer mistake a file name for an option.
- Remote addresses with embedded credentials are hidden when shown, and the log is rotated once it passes 5 MB.

### Fixed

- **The window no longer freezes on a slow keyring or git.** Keyring and git status checks now run in the background at startup, on the 30-second timer, on closing the window, in settings, in the setup wizard and during GitHub sign-in.
- **Saving through a symlinked document updates the real file** instead of replacing the link.
- **`--new-document` titles are escaped** so a title with special characters can't break the new file.

## [0.63.1] "Warm Ember" — 2026-11-21 — A spelling mark you can see in the dark

### Changed

- **The spelling mark is much easier to see in dark mode.** Dark pages now get a warm amber wavy line with a faint amber wash behind the word, instead of a blue line that all but disappeared. Light pages keep the blue.

## [0.63.0] "Careful Quill" — 2026-11-20 — A spell check you can walk through

### Added

- **Spell check, one word at a time.** Shift+F7 (or "Spell check…" in the command palette) opens a small window that goes through every misspelled word in the document: it shows the word in its sentence, selects it in the editor, and offers suggestions plus **Change**, **Change all**, **Skip**, **Skip all**, **Add to dictionary**, **Add to project dictionary** and **Back**. It works even with spell check switched off.

### Changed

- **The spelling underline is easier to see in dark mode.** It is a brighter blue on dark pages (and a slightly deeper one on light pages), and follows the theme when you switch.

## [0.62.0] "Keen Glass" — 2026-11-20 — A better find bar

### Added

- **Ctrl+H opens find and replace.** The replace box now stays folded away under the search until you want it (Ctrl+H or the replace button), on its own line so the bar never crowds the editor. Enter in the replace box replaces the match and moves on.
- **Accents are ignored.** "zizek" finds "Žižek" and "gutierrez" finds "Gutiérrez"; the new **á** button matches accents exactly when you need it.
- **A capital letter makes the search case-sensitive.** "Kant" finds only "Kant"; "kant" still finds both. The **Aa** button still forces it.
- **Phrases across line breaks.** A space in the search also matches a line break, so a phrase the source wraps onto the next line is still found.
- **Marks beside the scrollbar** show where every match is in the document, the current one stronger.
- **The preview follows the current match**, scrolling to it and briefly highlighting the line.
- **The count keeps up while you edit.** With the bar open, typing in the document updates the highlights and "3 of 20" without moving your cursor; switching tabs shows the other document's matches.
- **Your selection becomes the search.** Select a word or phrase and press Ctrl+F to search for it. Escape keeps your last search for next time.
- **"All files"** in the find bar hands the search to Find in files (Ctrl+Shift+F).
- **Screen readers hear the result** ("3 of 20", "No results") after each step, on GTK 4.14 and later.

### Changed

- **Ctrl+F opens search, then moves to the next match.** It used to close the bar on the second press; Escape or the status-bar toggle closes it now. Shift+Enter in the find box goes back a match.
- **Search waits for three letters before searching as you type.** One or two letters match nearly everywhere, and searching a long document for each made the view jump and typing lag; typing now refines the match from where you started rather than hopping onward with each letter. Enter still searches for anything shorter.
- **The current match stands out.** Every match is highlighted, and the one you're on is in your accent colour, centred in the editor. Moving to the next match moves the colour and the view with it.
- **The search toggle sits on the left of the status bar**, right after "writing history".
- **Find in files searches what's on screen.** It reads open documents as you've typed them, not as last saved, matches the same way as the find bar (accents, capitals, line breaks), and lists each line once.

### Fixed

- **Replace All no longer changes text you can't see.** In simple mode it used to rewrite matches in the hidden template too.
- **Long documents scroll to the match.** Jumping to a match far down a long document could leave the view where it was, because the scroll was cancelled before GTK had laid out the lines in between.
- **Search no longer stops on text simple mode hides**, and regular-expression and whole-word searches no longer slow down sharply in documents with many matches. Replace in regular-expression mode fills in `$1`-style groups, and the highlights and the search itself now always agree on what a pattern matches.

## [0.61.4] "Quick Silver" — 2026-11-20 — Bibliographies that keep up

### Fixed

- **A change in Kartoteka now reaches the preview and PDF.** Adding a date or fixing a title in Kartoteka showed up in the Citations panel but not in the document, even after compiling again. The panel reads the vault's entries live, but the compile read the vault's `library.yml`, which Kartoteka didn't rewrite after a field edit. Zerkalo now compiles from the entries themselves, the same as the panel, so the two always agree. (Kartoteka 0.26.1 also now keeps `library.yml` current.)
- **The project's copy of a bibliography follows its original, whichever document uses it.** A copy kept in the project (`references.bib`, `references.yaml`) was refreshed only for the bibliography named in Settings, so a document using a Zotero copy while Settings named the Kartoteka vault, or the other way round, never got updates. Each copy now follows its own original, and while the original is on this computer the preview reads it directly.
- **The preview updates by itself when a bibliography changes.** A Zotero auto-export or a Kartoteka edit used to wait for your next keystroke before the preview recompiled. It now recompiles within about a second (when Auto compile is on).
- The same live reading applies to Word export's citation text, frozen copies for submission and exported cited-only reference files.

## [0.61.3] "Curled Margin" — 2026-11-19 — Curly quotes everywhere

### Fixed

- **Curly quotes in references and citations.** Titles, names and publishers from a `.bib` file or a Kartoteka library printed exactly as typed — `O'Brien`, `Tom's Book: The "Real" Story` — with straight marks, in the reference list and in footnotes. They now print `O’Brien` and `Tom’s Book: The “Real” Story`. As in TeX, a `'` in a `.bib` reads as ’; paired `"`s become “…”. A footnote holding code keeps its straight quotes.
- **Curly quotes on the title page.** The title, subtitle, author, affiliation, course, instructor and date fields are stored as Typst strings, which never get smart quotes, so an apostrophe or quotation mark there printed straight on the title page and in running headers. Apostrophes in these fields are now curled when the document is compiled, and the template dialog writes curly quotes into them from the start.
- **Leading apostrophes.** `'tis`, `'twas`, `'em`, `rock 'n' roll` and two-digit years like `the '90s` or `class of '22` came out with a backwards opening quote (‘tis); they now get a proper ’.
- **An apostrophe inside single quotation marks no longer ends the quotation.** In German-style quoting, `'Kant's Werk'` came out as ‚Kant‘s Werk’; it now reads ‚Kant’s Werk‘.
- **A possessive after punctuation.** `the U.S.' policy` printed an opening quote; it now prints an apostrophe.

## [0.61.2] "Raised Comma" — 2026-11-19 — Apostrophes after brackets

### Fixed

- **Apostrophes after a bracket, full stop, digit or citation.** Typst picks a quote's shape from the character before it, so in `(USA)'s`, `[sic]'s`, `U.S.'s`, `"Hamlet"'s` or `@doe2020's` the apostrophe came out as an opening quote (‘, like a backwards comma), and in `1990's` as a prime (′). A wrong opening quote could also flip the quotes after it in the same paragraph. These are now set as a proper ’ in the preview, PDF, Word, HTML and EPUB. Quotation marks, code, strings and math are left as they were, and a document that sets `smartquote` itself is left alone entirely.

## [0.61.1] "Mended Seam" — 2026-11-17 — Security fix in the bundled zlib

### Security

- **Updated `libz-sys` to 1.1.33**, fixing a heap buffer overflow (RUSTSEC-2026-0544) in the zlib compression library that libgit2 — which Zerkalo uses to set up projects and read Kartoteka vaults — is built with. Nothing else changes.

## [0.61.0] "Counted Folio" — 2026-11-17 — Body pages and a page limit

### Added

- **Body page count.** The preview's page counter now also says how many pages are body text — `3 / 12 · 9 body` — leaving out the title page, table of contents, references and appendices. A page the body shares with the references counts as body, the way page limits are read. Hover for the breakdown ("12 pages: 1 title page, 9 body, 2 reference pages"). Documents Zerkalo generated are understood as they are, title page and all; in your own, `<body-start>` marks where the body begins after a title page and `<appendices>` marks appendices whose headings don't start with "Appendix". The extra number only appears when it differs from the total.
- **Page limit.** Settings → Page limit, or a `// @zerkalo-page-limit: 10` line near the top of a document for that document alone. The counter reads `9 of 10 body`, the tooltip says how many pages are to spare, and it turns orange once the body runs over.

### Fixed

- The README told you to write `// @goal: 3000` for a word-count goal; the line Zerkalo reads is `// @zerkalo-goal: 3000`.

## [0.60.0] "Held Thread" — 2026-11-17 — Where you were, for Porog

### Added

- **What's new, for Porog.** `zerkalo --whats-new-json` (flatpak command `zerkalo-whats-new`) prints the newest release's name and what changed as one line of JSON; Porog shows it from the icon on this app's row.
- **Where you were, for Porog.** When Zerkalo loses focus or closes, the Porog status file also records one line
  from the document: the heading above the cursor and the start of the sentence it is in, e.g.
  `Method · "…the second argument fails because"`. Porog shows it under the document's row. 

### Changed

- **`--new-document=TITLE` opens the document if it is already there.** It used to take the next free name ("Essay 2.typ") every time it was asked, so Porog's button made a new file on every click. Now an existing document of that name is opened untouched, and a blank one is made only when there is none.

## [0.59.0] "Clean Slate" — 2026-11-15 — New document from Porog

### Added

- **New document from Porog.** `zerkalo --new-document=TITLE` creates a blank `.typ` named for TITLE in the work folder (the next free name if one exists), with the title as its first heading, and opens it. Porog's "New essay" button uses it for a paper assignment. It reads only the work folder setting, never the keyring.

## [0.58.0] "Bright Glint" — 2026-11-14 — Search from Porog

### Added

- **Search from Porog.** `zerkalo --search-json WORDS` (flatpak command `zerkalo-search`) prints the `.typ` files in the work folder that match by name or text as one line of JSON for the Porog launcher. It reads only the work folder setting, never the keyring.

## [0.57.2] "Quiet Glass" — 2026-11-11 — Porog support

### Added

- **Porog can reopen your last document.** Zerkalo now keeps a small status file, `~/.local/share/fond/status/zerkalo.json`, listing the last three documents you had in front of you (opened or switched to), by title and file name. Porog, the Fond suite launcher, reads it to offer *Resume*. Nothing else reads the file, and deleting it is harmless.

## [0.57.1] "Sound Footing" — 2026-11-09 — Security updates

### Fixed

- **Security updates to bundled libraries.** SQLite (used for the reference library) is updated to a version that no longer returns stale memory for a crafted database, and the networking, DOCX/ODT (zip), Markdown and compression libraries are updated to their patched releases. Nothing changes in how Zerkalo looks or works.

## [0.57.0] "Steady Tally" — 2026-11-09 — A better writing chart

### Added

- **Hover any bar in the writing history chart** to see that day's words and lines written and taken out.
- **Words or Lines.** A toggle switches the chart between words written (the default) and lines written.
- **What you took out.** Text removed each day hangs below the baseline in a muted red, on the same scale as what you added.
- **Click a bar** to jump to the first version saved in that period.
- **30 days, 90 days or All.** Spans longer than about four months show one bar per week.
- **Keyboard use.** Tab to the chart, then Left, Right, Home and End move between bars and Enter shows that period's versions; each bar is read out to screen readers.

## [0.56.1] "Single Page" — 2026-10-31 — Writing history is about one document

### Fixed

- **The writing history covers only the document you have open.** It used to list the versions of every file in the project, and the typing sessions and pastes of all of them. Typing sessions are now kept per document, the backup notes (which named other files) are left out, and the "latest changes haven't been backed up" notice counts only this document. Typing records from 0.56.0 were project-wide and are not carried over; saved versions are unaffected.

## [0.56.0] "Open Ledger" — 2026-10-31 — Show how you wrote it

A record of how your writing grew, to give a teacher who asks for proof you wrote it yourself.

### Added

- **Writing history.** A "writing history" button in the status bar (also ☰ → Export & print, and Ctrl+K) opens a window with the story of the document you have open: every saved version with its date and exactly what changed, the stretches of time you spent typing, and any larger text you pasted in. Read it "In words" (what each version added, as plain text) or as "Exact changes" (every line, added in green and taken out in red).
- **Save it as a text file or a PDF,** or copy it. Put your name and course at the top; Zerkalo remembers them.
- **A list of versions and a chart** of lines written each day beside the record; click a version to jump to it.
- **"How to check it".** The record carries each version's id, the command that lists the same ids from the project folder, and — for a GitHub backup — the page where GitHub shows when each version reached it.
- **Back up now** from the window, when your latest changes are not yet in the record.
- **A private record of typing.** Zerkalo now keeps the times of your writing sessions and the size of anything pasted in — only times and amounts, never the text — on your computer, and adds them to the history.

### Fixed

- **The library now fills in after a sync.** Documents and projects that arrived from another device appeared only after restarting Zerkalo. They now show up within seconds of the sync, with their labels and projects.
- **Settings → Comfort choices read in full.** Drop-down choices and the page tabs were cut off with "…"; they are shorter and the window is wider.
- **The word count window and Recent messages no longer squeeze words into a few letters per line.** Word count is a roomier window with the number first; Recent messages ("Things Zerkalo has told you") shows each message with its time.

### Changed

- **Zerkalo backs up every 5 minutes** while there are changes (was 12), so a history has finer steps. Still silent unless a backup fails.

## [0.55.0] "Level Ground" — 2026-10-28 — A calmer, more predictable Zerkalo

Zerkalo now does only what you ask, says only what you need, and says it the same way every time. New Settings → Comfort page gathers the individual controls; nothing is an "autism mode" and nothing nags.

### Fixed

- **Ctrl+Shift+P updates the preview; it no longer hides it.** In Manual mode the key most places call "refresh" used to make the preview disappear. It now brings a hidden preview back and updates it.
- **Ctrl+S and ☰ → Save do the same thing.** Ctrl+S used to write with no safety net and say nothing if the save failed; it now saves the same careful way as the menu, shows the failed-save bar when it can't, and updates the preview in both modes.
- **Help points at the real backup button** (the two arrows at the top right) instead of ⟳, which updates the preview.
- **The setup wizard stops coming back.** Closing it with × or Escape now counts as an answer, and its way out says what it does: "Don't ask again — the backup button sets this up any time".
- **Shortcuts shown on screen follow your keybindings.** About 35 labels, tooltips and Help paragraphs had keys typed in by hand; a test now keeps them honest.
- **Replace in all files keeps your typing and your undo.** Open documents are changed in the editor as one undo step each instead of being reloaded from disk.

### Changed

- **Quiet while you write.** No toast for an autosave or an automatic backup that worked, and none for "Compiled successfully". A backup that can't get through says so once, not every 12 minutes.
- **After an update, What's New is a note in the status bar** that waits until you click or close it (Settings → Comfort can open the window instead, or say nothing). Dev builds say nothing.
- **Newer writing from your online backup asks first.** An open document is no longer replaced under your eyes: what arrived is kept as a saved version, and "Show it" brings it in as one undo step. Settings → Comfort can make this automatic.
- **Messages stay long enough to read.** Each message's time on screen follows its length (6–20 seconds, longer with a button), and the last 30 can be read again by clicking the "Saved" line at the bottom or Ctrl+K → Recent Messages.
- **Start-up messages wait their turn** until nothing else is open over the window.
- **One name for one thing.** Backing up, saved versions and updating the preview are called the same everywhere (see the glossary in `docs/VOICE.md`); labels are in sentence case; switch tooltips say whether the switch is on and what a click does; confirmations offer "Keep it as it is" instead of a bare Cancel.
- **Problems are underlined in amber, not red,** unless you choose red. Red is for when something is about to be lost.
- **The status bar's numbers settle.** Line and column and word counts update a moment after you stop typing rather than on every keystroke (or live, or hidden, by choice).
- **Spelling never marks the word you are still writing.** F7 checks everything now; you can also underline only when you leave a paragraph, or only when asked.
- **Under reduced movement the preview progress strip is still,** and Zerkalo has its own "Reduce movement" switch. The F1 help bubbles are dark in dark mode, the text cursor can stop blinking, and the error bell is off.

### Added

- **Settings → Comfort** for all of the above, with a "Use the calm defaults" button.
- **Where you left off:** a quiet line when a document opens — when you last wrote in it and how many words you added — that goes at your first keystroke.
- **Notes for next time** (opt-in): a short note to yourself kept with each document and shown in that line (Ctrl+K → Note for next time).
- **Marks your place after a break** (on by default): the cursor's line is briefly tinted when you return after a couple of minutes away.
- **A plain session clock** (opt-in) in the status bar. It never reminds or interrupts.
- **Start with a blank page** on the first-run welcome window, skipping the template choices.

## [0.54.0] "True Margin" — 2026-10-28 — Citation styles that match their manuals

A full audit of every citation style, checked against the style manuals by compiling a real document in each one. Details in `CITATION-STYLE-AUDIT.md`.

### Fixed

- **Headings are the size and weight their style asks for.** Typst's own bold, enlarged headings showed through every style: SBL's plain headings, APA's 12-point headings and ASA's roman and italic levels all came out bold, and the first two levels were oversized. Every heading now starts from body-size regular text and adds only what its style specifies, and headings sit on the line grid instead of crowding the text under them.
- **Vancouver bibliographies list their authors.** The built-in Vancouver style left every author out of the reference list; it now uses a style that prints them, with issue numbers.
- **ASA and Harvard use their own citation styles.** ASA was quietly formatted as APA and Harvard as Chicago author-date. ASA now uses the ASA style (`Smith and Lee 2020:14`) and Harvard uses Cite Them Right (`Smith and Lee, 2020, p. 14`, "Reference list").
- **SBL and Turabian notes and bibliography include the place of publication**, as both manuals still require.
- **New documents get the reference-list title their style uses** — "References", "Works Cited", "Reference list", or GOST's "Список использованных источников" — instead of "Bibliography" until the settings were applied a second time. Unnumbered headings such as the reference list no longer pick up the previous section's number (IEEE printed "I.A.1.1. BIBLIOGRAPHY").
- **Page locators follow the style.** The citation panel's page box inserts `@key[12]` for Chicago, MLA, ASA, SBL, Turabian and Vancouver, which print a bare number, and `@key[p. 12]` for APA, Harvard and IEEE, which print "p.".
- **Line spacing matches its label.** "1.5 Lines" was really double spacing and "Double" about 2.3 times single. They now match Word's 1.5 and double spacing, and paragraphs are set apart by the indent alone, as APA, MLA and Chicago specify. Documents saved with the old values reopen on the same option.
- **MLA:** the title is centred, the date is written day-month-year, the page number sits top right with the author's surname ("Smith 2"), and "Works Cited" is centred.
- **IEEE:** the title spans both columns instead of wrapping in the left one, sub-headings are numbered `A.` and `1)` rather than `I.A.` and `I.A.1.`, and a new IEEE document is 10-point, single-spaced and justified on 0.75-inch margins.
- **GOST:** section numbers drop the trailing dot (`1.1`, as GOST 7.32 writes them), numbered sections are left-aligned with the paragraph indent and only unnumbered structural headings are centred capitals, and the document language is Russian so the reference list takes its terms from the GOST locale.
- **Vancouver** no longer forces numbered headings on, which ICMJE does not ask for.

### Changed

- **Choosing a citation style sets up its layout.** Picking a style in the template dialog now also sets margins, line spacing, font size, page-number position and heading numbering to what the style asks for — APA, MLA, Chicago, SBL, Turabian and ASA: 1-inch margins, double-spaced, 12 point, ragged right, half-inch indents, number top right; IEEE and GOST as above. Every row stays editable. Opening a saved document does not change its settings.
- **APA** gets the student title page (no running head, bold title, author, affiliation, course, instructor, date), an abstract on its own page, and the title repeated above the first page of text; levels 4 and 5 run into the paragraph with a period.
- **SBL** gets its all-capitals title page, footnotes in the supplement's style (a full-size number and a period, a half-inch indent, 10 point) and a single-spaced bibliography with a blank line between entries; Turabian and Chicago notes share the notes and bibliography layout.
- **Changing a style on an existing document** rewrites its paragraph rule and language along with the headings, so the document follows the new style's indent and justification.

### Known upstream limits

- GOST's reference list prints page ranges as "Сс." in Russian and "Pp." in English instead of "С."; MLA in-text citations print a comma before the page (`Smith and Lee, 14`); ASA prints a doubled full stop after page ranges. These come from the citation engine's built-in styles and are noted for upstream.

---

## [0.53.0] "Steady Meter" — 2026-10-26 — Set poetry

### Added

- **A Poetry document type, built on the verseatile package.** The template gallery has two new presets, *Poetry — Classic* (small-caps titles) and *Poetry — Elegant* (italic swash titles, old-style figures). Choosing one adds a Poetry group to the Sections tab with the verse style and line numbering (off, every line, or every 2nd, 5th or 10th). The page is set for verse: no first-line indent, ragged right. Poetry settings are saved with the document and in your own saved templates. Other document types are untouched — nothing from verseatile appears in an essay, book or letter.
- **Enter inside a `#poem` body keeps the line breaks.** Verseatile reads each line's trailing `\`, so pressing Enter at the end of a verse line adds it for you, and pressing Enter again on the empty line takes it off so the stanza break stays clean.
- **Insert Poem** and **Insert Verse Quotation** in the command palette (Ctrl+K). Both add the verseatile import when the document doesn't have it, so a quoted poem works in an academic paper without changing anything else in it.

---

## [0.52.0] "Clean Copy" — 2026-10-15 — Select and copy text in the preview

### Added

- **The text in the preview can be selected and copied.** Drag across the pages to select (the selection is shaded in the accent colour), triple-click to take a whole line, Ctrl+A to take everything, and Ctrl+C — or right-click → Copy — to copy. Line breaks and spaces come out as the page shows them. The I-beam appears only over text; a double-click or Ctrl+click still jumps the editor to that spot in the source. The selection clears when the preview recompiles.

---

## [0.51.0] "Plain Tally" — 2026-10-15 — Count in-text citations

### Added

- **A "citations in count" toggle for author-date documents.** When a document's citation style prints parenthetical citations (APA, Chicago author-date, Harvard, MLA, or a custom author-date `.csl`), the status bar offers a "citations in count" switch beside the word count. Off (the default, as before), citations are left out of every count. On, each one counts as the words it prints — "(Smith, 2020)" is two, "(Smith & Jones, 2019)" is four, "(Smith et al., 2019)" is four, and a page locator like `@smith2020[p. 5]` adds its own words. The text is produced by the same citation engine and style the finished document uses, so the figure matches the printed result, including the name changes a style makes to tell two same-surname authors apart.
- The choice is stored in the document (a `// zerkalo-count-citations: on` line at the top) and applies everywhere at once: the status-bar count, the goal ring, the "+N this session" figure (switching the toggle doesn't register as writing), Document Statistics, the outline's section and total counts, the section count beside the breadcrumb and the project total. Numeric and footnote styles have nothing to count, so the switch doesn't appear for them.

### Fixed

- **A page locator after a citation was counted as prose.** `@smith2020[p. 5]` dropped the citation but counted "[p." and "5]" as two words. They now go with the citation.
- **Punctuation after a citation counted as a word.** "shown @smith2020." left a lone "." that counted. It now stays attached to the word before it.
- **The section count beside the breadcrumb counted comments and markup.** It split raw source on spaces; it now counts the same way as the outline and the status bar.

---

## [0.50.6] "Clear Record" — 2026-10-13 — Crashes leave a record

### Fixed

- **A crash now leaves a note saying what went wrong.** Zerkalo writes the error, the line of code it happened on and a backtrace to `crash.log` next to its log file (for the flatpak, `~/.var/app/io.github.calstfrancis.Zerkalo/data/zerkalo/crash.log`). Before, that detail only went to a terminal, which isn't there when Zerkalo is started from the app menu, so a crash left nothing to go on.
- **The log file is readable again.** Background libraries were logging every network check and git lock file, thousands of lines an hour that buried anything useful. They now log only what matters.

---

## [0.50.5] "Shut Gate" — 2026-10-13 — Security update

### Security

- **A networking library Zerkalo uses is updated to fix five security problems.** `quinn-proto`, which some of Zerkalo's network connections go through, goes to 0.11.19. The problems, published today, let a remote server use up memory or crash the connection. Nothing else changes.

---

## [0.50.4] "Kept Pattern" — 2026-10-13 — Templates that hold, and a quieter problem list

### Fixed

- **Applying a template now shows up straight away.** With manual compile on, Apply to Current left the preview blank until you pressed Compile, so a template's line spacing, fonts and title page looked as if they hadn't been applied at all. The preview, the style name in the toolbar and the outline now refresh as soon as you apply.
- **Your saved templates are where you'd look for them.** New from Template and Change Document Style now open on the Template tab, where Your Templates live, instead of the Document tab.
- **Enter saves a template.** Typing a name in Save as template and pressing Enter now saves it and closes the box; before, Enter did nothing.
- **Names and descriptions with "&" show up.** A template called "Notes & Drafts" appeared with a blank name, and a few built-in descriptions (Research Article, CV — Two-Column) were missing for the same reason.
- **A saved template says its line spacing.** Its summary now reads "double-spaced", "1.5-line spacing" or "single-spaced" alongside the font and margins.
- **The problem list only shows the document you're working on.** Problems from other files you'd opened earlier in the session no longer appear alongside this one's; switch back to one and its problems come back.
- **No more "file not found" for a Kartoteka `library.yml` that is plainly there.** A bibliography outside the project folder always compiled fine, but the suggestions engine looked for it inside the folder and reported it missing.
- **No more warnings that variable fonts aren't supported.** The suggestions engine (tinymist) is updated to 0.15.8, which uses the same Typst version as the preview, so the two no longer disagree about fonts.

---

## [0.50.3] "Ordered Drawers" — 2026-10-08 — The editor, reorganised

### Changed

- **The editor's code is reorganised, with nothing to see.** The 9,500-line file behind the writing area is now 17 smaller ones (keys, find, spelling, saving, the status bar and so on), and the order the keyboard shortcuts take priority in is written down. Behaviour is unchanged; this makes the next fix to the editor quicker and safer.

---

## [0.50.2] "Calm Glass" — 2026-10-08 — Fewer surprises while you write

### Fixed

- **The unsaved mark clears when you undo back to what's saved.** Type something, undo it, and the document reads "Saved" again instead of staying "Modified" until the next save.
- **The error pop-up waits for the pointer to rest** on an underlined mistake, so it no longer flashes up over text as you pass, and it closes when the pointer moves onto empty space, which it used to miss.

---

## [0.50.1] "Resting Glass" — 2026-10-08 — The preview stops pulling the editor around

### Fixed

- **Clicking the preview no longer throws the editor to another place.** A plain click on the preview page only focuses it; Ctrl+click or a double-click jumps to that spot in your writing, the same Ctrl+click rule that already works from the writing to the preview.

---

## [0.50.0] "Still Glass" — 2026-10-07 — The text holds still

### Fixed

- **A click no longer highlights a block of text.** After typing, the next click near the top or bottom of the window could scroll the page while the mouse button was still down, which stretched a selection over several lines. Clicks now only place the cursor.
- **Jumping to a heading no longer selects it.** Choosing a heading in the outline, a search result, an error or a comment now puts the cursor there and briefly tints the line, so the next thing you type can't replace it.
- **Simple Mode can no longer swallow your first paragraph.** Pressing Backspace at the very start of your writing used to join it onto the hidden template and drop it from the PDF. The hidden template is now locked, the cursor stays out of it, and Select All selects only your writing.
- **The line and column, section word count, breadcrumb and outline now follow you while you type**, not only after the next click. Typewriter scrolling recentres as you type instead of on your next click.
- **Line spacing now applies inside a paragraph**, between the wrapped lines, not only between paragraphs.
- **Switching Light and Dark no longer changes the editor's colours** from what a newly opened tab uses.
- **Shortcuts like Ctrl+B, Ctrl+I, Ctrl+D and Ctrl+Z work with Caps Lock on and on other keyboard layouts.**
- **Ctrl+Shift+Left/Right select by the same word boundaries Ctrl+Left/Right move by**, and Ctrl+Left no longer steps over a one-letter word.
- **Typing stays quick in long documents.** Word counts, the outline of a multi-file manuscript and the project word count no longer read your whole document or your files on every keystroke or on the window's main thread.

### Added

- **Lists carry on.** Enter starts the next item of a `-`, `+`, numbered or `/` list, Enter on an empty item ends the list, Tab and Shift+Tab nest and un-nest an item, and a wrapped item lines up under its own text.
- **Paste a link over selected text.** Select words, paste a copied web address, and the words become a link.
- **Move lines with Alt+Up and Alt+Down.**
- **Select more with Alt+Shift+Right** — word, brackets, line, paragraph, section, document — and **less with Alt+Shift+Left**.
- **The partner of a `*`, `_`, `$` or quote is highlighted** when the cursor sits next to one.
- **Find highlights every match**, not only the current one.
- **The current-line band is a quiet grey** instead of the accent colour, and is off in Simple Mode where a "line" is a whole paragraph.
- **Zen width follows the font size**, staying about 70 characters wide.
- **The error pop-up opens below the line** instead of on top of the text you were about to click.

---

## [0.49.0] "Patient Glass" — 2026-10-05 — One thing at a time

### Changed

- **Start-up says one thing at a time.** Writing kept from a crash, newer writing waiting on GitHub and the catch-up itself now wait for each other — and for the welcome window — instead of appearing all at once.
- **More messages say what is safe and what to do next.** Making a document from a template, bringing a file in, renaming a citation key, a history that can't be shown and a few settings messages now say nothing was lost, give the plain reason, and keep the technical text for last.
- **"Error log saved" is now "Saved for a helper".**
- **Help explains font choice** (Atkinson Hyperlegible and OpenDyslexic are well liked) and how to change the size.

---

## [0.48.0] "Open Glass" — 2026-10-05 — Easier to see and to hear

### Added

- **Bigger and smaller text from the keyboard.** Ctrl+= and Ctrl+- change the size of the writing, Ctrl+0 puts it back, and Zerkalo remembers. They're also in the command palette.
- **Follows your system's accessibility settings.** If your desktop asks for high contrast or reduced animation, Zerkalo does that without anything to switch on; the preview's pulsing stops when animation is reduced.

### Changed

- **Every icon-only button now has a name a screen reader can read** (27 that only had a tooltip, including Close search, the package buttons and the file-list buttons), and a test fails the build if a new one is added without one.
- **Changes in comparisons no longer rely on colour alone.** Removed text is struck through and added text is underlined in the version and history views, as well as being coloured and marked with − and +.

---

## [0.47.0] "Settled Glass" — 2026-10-05 — A steady sense that your writing is safe

### Added

- **A steady "is my work safe?" line in the status bar.** It reads "Saving as you write", "Saved on this computer", or "Saved · backed up 12 min ago", and changes to "Saved · last backed up…" or "Not saved yet" when that's the honest answer. It updates by itself, so you never have to wonder.

### Changed

- **A backup that doesn't go through no longer stops you with a pop-up.** A calm strip above the editor says "Your work is saved on this computer. The online backup didn't go through", with a Details button, and goes away on its own the next time a backup works. A disagreement between this computer and GitHub still asks, because it needs a decision.
- **Get Latest and Replace now say nothing here was changed** when they stop, with the plain cause before any technical text.
- **The preview no longer flickers while you type.** The progress bar and the pulsing button appear only when an update takes longer than about a second; quick ones show nothing at all.

---

## [0.46.0] "Gentle Glass" — 2026-10-05 — A calmer way of talking

### Changed

- **Trouble now starts with reassurance.** When a backup doesn't go through, the message begins "Your work is saved on this computer", gives the plain cause when Zerkalo knows it (no internet, sign-in expired, disk full), and keeps the technical text for a "Details for a helper" line. The backup badge is amber, not red.
- **Closing and deleting use words that say what they do.** Closing asks "Save your changes before closing?" with *Save and close*, *Close without saving* and *Keep editing*. Close without saving now still keeps what you were writing as a saved version in Recover…. Deleting says "Delete for good?" instead of "cannot be undone".
- **"Problems" is now "Things to look at".** The panel, the count at the bottom and the "Preview paused" note use the new name, and the amber colour replaces red for the markers in the list.
- **Plainer settings.** "Compile delay" and "Compile trigger" are now "Pause before the preview updates" and "When the preview updates"; High contrast, Word count goal and the import setting explain themselves.
- **No more jargon on screen.** "LSP" is "Suggestions" and disappears while it's working; "root file" is "main document"; "Invalid regex" is "That pattern isn't quite right"; "Commit & push" is "Save a version and back up".
- **Import and export messages say your original is untouched** and what to do next, instead of "Import Failed".
- **Your Writing** replaces Writing Stats: it says words "added" or "trimmed" rather than showing a negative number, and the streak counter is gone.
- **Help starts with the person**, not the technology, and the shortcut list now calls Ctrl+Shift+S "Save a version and back up".

### Added

- **A written voice for the program** (`docs/VOICE.md`) and a test that fails the build if retired alarm words come back.

---

## [0.45.0] "Recovering Glass" — 2026-10-04 — One place to get anything back

### Added

- **Recover… — one place to get something back.** ☰ → *Recover…* (or Ctrl+K → Recover) opens a single window that asks "What do you want back?" and shows, in plain words, how safe your work is: whether it's backed up online, whether anything here isn't yet, and when the last backup was. It replaces hunting through Saved Versions, Git history, the Trash and saved copies.
- **Earlier versions of a document, all in one timeline.** Versions saved on this computer and versions backed up online are merged into one list, newest first, labelled "Saved on this computer", "Kept on this computer" or "Backed up online". Each shows what it would bring back ("Brings back 120 words and takes out 12…") with the changes highlighted, so you can see before you decide.
- **Search across every earlier version.** Type a few words you remember and the timeline narrows to the versions that contain them — for finding where a paragraph went.
- **Bringing something back never overwrites.** The main button, *Bring back as a copy*, saves the earlier text as a new file beside the original (for example `Essay (earlier 3 Oct 1610).typ`) and opens it. *Replace what's here…* is a separate, confirmed choice; it keeps the current text as a saved version first and Ctrl+Z undoes it.
- **Saved copies from "Replace with GitHub's copy", without the command line.** The copies Zerkalo keeps before replacing this computer's files now appear in Recover…, listed by date with the files they hold; any file can be brought back beside its current one.
- **Deleted documents and the latest from another computer are one click away** from the same window (the Library's Trash, and Get Latest from GitHub).

### Changed

- **The crash-recovery question says what it would change.** When Zerkalo finds writing you hadn't saved, it now tells you how many words restoring it would bring back or take out, and keeps the saved text as a version first either way.
- **Plainer names.** "Git Change History…" is now "Online Change History…".

---

## [0.44.1] "Quiet Glass" — 2026-10-03 — Comment out the bibliography

### Fixed

- **Commenting out `#bibliography` no longer breaks the document.** Typst can't print a citation unless the document has a bibliography, so commenting the line out to drop the reference list failed the whole compile ("label does not exist"). Zerkalo now supplies a hidden bibliography for preview, PDF, print and Word export: citations and footnotes still appear, and the reference list doesn't. It uses the file the commented-out line names, with that line's style, or your vault if that file is gone.

## [0.44.0] "Anchored Glass" — 2026-10-03 — Your vault stays put

### Changed

- **Printing uses only Zerkalo's own Print window.** The sheet now has a Printer row (remembering your last choice), and Print sends the PDF straight to that printer — no second system dialog that forgot your options. The desktop dialog is only used if no printers can be found.

### Fixed

- **Your Kartoteka vault stays set.** Settings refused to save while the bibliography field held a vault folder ("Bib file not found", because a vault is a folder, not a file), so the only way to save any other setting was to clear the field, and that quietly forgot the vault. Settings now accepts a vault folder. Documents whose `#bibliography` line is missing or commented out go back to using the vault.
- **Exporting cited references no longer changes which bibliography is used.** Export's "cited references" file (`<document>-references.bib`/`.yaml`) and the frozen copies made by "Freeze for submission…" are no longer picked up as the project's bibliography when no other source is set.

## [0.43.0] "Ruled Glass" — 2026-10-03 — Cite a page

### Added

- **Cite a page.** The Citations panel has a "Page for the next citation" box: type `12`, then click a source, and `@key[p. 12]` is inserted instead of a bare `@key` (`12-14` gives `@key[pp. 12–14]`, roman numerals work, and anything else such as `ch. 3` is used as typed). It empties itself after each citation so a page never carries over to the next one. The text is made by the same code as Kartoteka's Cite box, so both produce the same thing

### Changed

- **Works with Kartoteka 0.19.** Zerkalo now reads a Kartoteka library with the same code as Kartoteka 0.19 (it was pinned to a much older version), including notes that use relation types newer than Zerkalo knows about

## [0.42.1] "Fresh Glass" — 2026-10-02 — What's New tells the truth

### Fixed

- **Get Latest from GitHub now actually updates your open documents.** Files arrived on disk, but a document that was already open kept showing its old text — so it looked as if nothing had happened, and the next save could have written the old text over what arrived. After any sync (the sync button, Get Latest, replacing with GitHub's copy, the quiet auto-backup) every open document without unsaved typing is brought up to date, with a note saying which; a document you were typing in is left alone and you're told.
- **A computer that is simply behind now really catches up by itself at start-up.** Zerkalo's own small files in the folder (comments, library data) used to make it look as if you had work of your own, so it only ever offered *Get it*; now only edits to files already being backed up count.
- **"What's New" now shows what's actually new.** It had kept announcing the old tab-bar colours because its text was typed into the program and never updated. It now reads the changelog itself, so it can't fall behind — and if you skipped some releases it shows each one you missed, not just the newest.
- **Catching up on 0.40–0.42:** the Library's labels and *Organize…*, a *Sources* menu for citations (with Zotero, an in-project copy and *Freeze for submission*), *Get Latest from GitHub* with a safe force option, and always-on word wrap. This is the first release whose What's New says so.
- **Help now matches the app.** The in-app Help covers syncing between computers, the Library and citing from Zotero; the Back Up shortcut is shown correctly as Ctrl+Shift+S (some screens said Ctrl+Shift+G); and the saved-versions count is right (100 per file).

### Added

- **Get Latest from GitHub** is in the command palette (Ctrl+K).

---

## [0.42.0] "Joined Glass" — 2026-10-02 — Your writing follows you between computers

### Added

- **Get Latest from GitHub** (☰ menu). Sit down at another computer and bring everything backed up online down to it — work in progress included — without sending anything back. Edits made on this computer are saved as a version first, so nothing is lost; if the same part of a document was changed in both places, Zerkalo changes nothing and tells you. Open documents are saved first so incoming files never land on unsaved words.
- **A force option, with a safety net.** If online and this computer disagree, the message now offers *Use GitHub's Version…*; it is also in ☰ → Version History → *Replace This Computer's Copy with GitHub's…*. It asks first, then keeps everything that was only on this computer — unsaved edits, versions never backed up, files that exist only here — in a saved copy (a branch named `before-replace-<date>-<time>`) before making the folder match GitHub exactly. Nothing is sent online, and an already-identical folder isn't touched.
- **Computers stay up to date as you move between them.** When Zerkalo starts it quietly checks GitHub. If this computer is simply behind — nothing here waiting to be backed up — it catches up on its own; if you have work here that isn't backed up yet, it shows *Newer writing is waiting on GitHub* with a *Get it* button instead and never forces anything. It stays silent offline, signed out, or when you're up to date.
- **A new computer pointed at your existing online copy now gets your writing straight away** (the setup wizard pulls it down before the first backup).

---

## [0.41.1] "Plain Glass" — 2026-10-02 — A steadier editor

### Changed

- **Word wrap is always on, and the setting is gone.** The editor always wraps lines at word boundaries and never scrolls sideways; there is no unwrapped mode and no switch in Settings. An old `editor_word_wrap` setting in your config file is simply ignored.

### Fixed

- **Brackets and quotes pair only when it helps.** `(`, `[`, `{`, `"` and `$` no longer add their partner when you type them in front of existing text, after a backslash, or when the character closes something already open. A closing `)`, `]`, `}`, `"` or `$` steps over its partner only if it really closes something open, so no stray doubles. `$` now closes cleanly instead of producing `$$$`, and Backspace between an empty pair removes both halves.
- **The editor can no longer scroll sideways.** There is no horizontal scrollbar and the horizontal position is pinned to zero.
- **The cursor and view no longer jump to the end or start of the document** after Replace All, restoring a snapshot, applying a style, renaming a citation key or reloading a changed file. These used to delete and retype the whole text; they now change only what differs. A scroll position recorded as "the top" while a tab was hidden or reflowing is no longer used to restore the view.
- **Resizing the window keeps the preview where it was.** The spot at the top of the preview stays at the top while the pages refit to the new width.

---

## [0.41.0] "Steady Glass" — 2026-10-02 — One place to cite from

### Fixed

- **Renaming a citation key now changes only the key.** In the bibliography it edits just the key in the entry's header, so your comments, `@string` macros, spacing and order stay byte-for-byte as you wrote them (before, the whole file was rewritten). The rename lands in every file or none; if anything fails, nothing changes.
- **Rename now finds every citation:** `#cite(<k>, form: "prose")`, keys with dots or accents (`@smith.2020`, `@žižek2008`), and it no longer rewrites e-mail addresses.
- **A bibliography that can't be read says so** and says why, instead of looking empty and inviting you to start a new one.
- **"Broken citations" no longer lists cross-references** like `@fig-1`, and follows `#include`d chapters.
- **Adding an entry checks first:** nickname unused and valid, braces paired, year four digits; the file is saved safely.
- **`#bibliography(...)` is read properly:** `style:` before the path, calls split over several lines, and a list of files no longer confuse it; choosing a source never touches a call it can't safely edit.
- **Switching bibliography now takes effect everywhere and keeps watching the right file.**

### Added

- **A Sources menu in the Citations panel** replaces the row of small icons: choose a file or Kartoteka vault, start a new bibliography, connect Zotero, pick from Zotero, keep a copy in the project, freeze for submission.
- **Zotero with Better BibTeX:** *Connect Zotero…* walks through keeping an export up to date in your folder (and recommends Better BibTeX); *Pick from Zotero…* opens Zotero's own picker and inserts the `@key`s you choose. It talks only to Zotero on your own computer.
- **Documents that work on any computer.** A bibliography stored outside the project is now mirrored into it (`references.bib`, marked as Zerkalo's) and kept up to date; the document points at the copy by a relative path, so it compiles wherever the folder is synced. Zerkalo only ever rewrites files it made itself — never one of yours. *Keep a copy in the project* can be turned off to keep linking instead.
- **Freeze for submission:** writes a small `.bib` with only the sources a document cites and points the document at it (undoable).
- **Tell Kartoteka which documents cite its sources** (off by default): with a vault as the source, writes one small, marked file to the vault's `projects/` folder, named for this computer, so Kartoteka's *Used in* works.

### Changed

- **One citation search everywhere.** The `@` popup, the Citations panel and the References window now find the same things: type words in any order ("butler gender 90"), ignoring case and accents ("zizek" finds Žižek), across author, title, year, key and journal/publisher. Works your document already cites come first, marked ●. The popup shows the best 60 and narrows as you type.
- **Citation labels read properly:** "Smith & Doe", "Smith et al.", "Cone (ed.)" for an edited volume, and an institution by its whole name ("World Council of Churches") instead of "Churches".
- **Typing `@fig-1` (a label your document defines) no longer pops up bibliography suggestions.**
- **One place decides the citation source.** The document's own `#bibliography` line wins, then the project setting, then Settings, then a bibliography in the project folder. Settings, the Citations panel and the document all go through it, and the editor follows the open document. Your files are only read, except the path in the open document's `#bibliography` line when you choose a source (written relative when the file is inside the project).

---

## [0.40.0] "Tidy Glass" — 2026-10-01 — A Library that organises itself

### Added

- **Labels replace tags and categories.** One simple idea instead of two: give a document any number of labels, with an optional colour. A label named "Course › Ethics" nests under "Course" in the sidebar. Your existing tags and categories are converted automatically the first time you open 0.40 (see *Upgrading* below).
- **Organize… (right-click a document, or the ⋯ button on its row).** One small popover with tri-state checkboxes for labels and projects, a pin toggle, and create-by-typing for new labels. It works on a whole selection at once.
- **Author tags, made for you.** Everyone a document cites appears in the sidebar as "Lastname, I." — read from the document's `@keys` and `#cite(...)`s (following `#include`s) against its bibliography. Click one to see everything you have cited that author in. These are derived, never hand-edited, and always match the text.
- **Search that reads your writing.** The Library search looks through the full text of every document (titles, body, labels and authors), shows a snippet of the match, and handles partial words. "Everywhere" searches Archive and Trash too.
- **New views:** Recent, "Needs a label" and a clearer empty state that tells you what to do next. Word counts on every row, a compact-row option, and drag-and-drop of documents onto projects and labels.
- **Missing files are visible.** A document whose file has moved shows a "missing" badge, and **Locate File…** reconnects it without losing its labels, projects or notes.
- **Your organisation is kept in your folder.** Labels, projects, pins, archived state and custom titles are written as small readable TOML files under `.zerkalo/library/<this-computer>/`, so they ride along with your git backup and can rebuild the Library on a new machine. Notes are included only if you turn on **View ▸ Include notes in folder backup**.
- **…and brought back from it.** On start-up, after a sync, and when the folder changes, Zerkalo merges what other computers have recorded. Each computer writes only to its own subfolder, so two machines can never produce a git conflict over library data.

### Changed

- The Library sidebar is regrouped into Library views, Projects, Labels and Authors, with row menus and "+" buttons where you would expect them.

### Upgrading — nothing you wrote is touched

- Your `.typ` files and git history are never rewritten by the library migration; it only adds files under `.zerkalo/library/`.
- Before the labels migration, Zerkalo copies the library database to `library.before-labels.sqlite`; before the first restore-merge it keeps `library.before-restore-*.sqlite` (the newest five). If a backup cannot be made, the change is not made.
- The old tag and category tables are left in place, so going back to 0.39 still shows your old tags. Labels created in 0.40 will not appear there.
- Documents that another computer has archived are archived here the first time the two merge; the notice after a restore says how many.
- A document that is moved or renamed outside Zerkalo shows as "missing" until you use Locate File…; its old export file is left behind rather than deleted.
- Renaming a computer starts a new subfolder under `.zerkalo/library/`; the old one is harmless and still merged.

---

## [0.39.2] "Amber Glass" — 2026-09-30 — Colour for the tabs

### Changed

- **The tab bar takes the Fond palette.** The selected tab is a warm ochre wash with an ochre rule beneath it, and a hovered tab takes dusty blue — the same muted hues Pereplyot uses for highlights, now shared suite-wide through `fond.css`.

---

## [0.39.1] "Clear Glass" — 2026-09-30 — A quieter header

### Changed

- **The recent-documents dropdown in the header is gone.** The title is now just a label; open documents live in the tab bar, and everything else is in the Library (Ctrl+L) or the sidebar's Project files.

---

## [0.39.0] "Framed Glass" — 2026-09-30 — A real tab bar

### Changed

- **Open documents are a proper tab bar** above the editor: equal-width tabs that share the space, drag to reorder, a close button on each, and a dot on a tab with unsaved changes. Closing a tab with unsaved changes asks to Save, Discard or Cancel.
- **Right-click a tab** for Duplicate, Close, Close Others, Close to the Right and Delete File…. Duplicate copies what the tab currently shows, unsaved edits included, beside the original and opens it.
- **Project files live in the sidebar.** The Outline | Symbols switch gains a folder segment, "Project files", showing the file tree that was previously built but never on screen. F6 jumps to it. The outline's count, project and depth controls hide on the other two pages.
- **Fixed a crash** when switching to another document from the header's recent-documents dropdown.
- **Fixed "can't find library.yml" for a bibliography in an included file.** A `#bibliography("/full/path/…")` line in a chapter that the main file `#include`s was never seen, so the path was treated as inside the project folder and the file "wasn't found". Zerkalo now looks through included files too.
- **A variable-font warning now explains itself.** "variable fonts are not currently supported and may render incorrectly" is shown in plain language with what to do (install a static version of the font, or pick another in Template → Body Font), instead of as an unexplained message.

## [0.38.0] "Kind Glass" — 2026-09-29 — Getting unstuck, and saves you can trust

### Changed

- **A failed save stays on screen.** If a document can't be saved — the disk is full, the folder is read-only or gone, a network drive dropped out — a bar above the editor says which file and why, in plain words, and that your changes are still in the window. It stays until the save goes through, with "Try again" and "Save a copy elsewhere…" buttons. Autosave, Save, Export, Print and Sync all feed the same bar, replacing the once-a-minute pop-up.
- **Other failures say what happened, not what the computer said.** Save As, exporting a PDF or web page, adding an image, importing a Word document's images, changing a document's font, moving to the trash, deleting, and an unreadable settings file now give a short plain reason ("the disk is full", "Zerkalo isn't allowed to write there") instead of the raw error text. The technical detail still goes to the log.
- **Save As no longer fails silently.** If the copy couldn't be written, you're told.
- **Plain wording for ten more kinds of mistake.** A closing bracket with nothing to close, an unclosed quotation mark, a stray comma or colon, a missing separator, adding text to a number, asking for something a value doesn't have, going past the end of a list, looping over something that isn't a list, and a script that gave up now each get a short headline and a sentence of advice, instead of the engine's own phrasing. A test runs 34 typical mistakes through the real compiler to check each one is recognised.

### Added

- **"Still stuck?" in the Problems panel.** If the same problems come back on three compiles in a row, or a problem is still there after about two minutes, the panel adds a section that shows what changed since the document last compiled without problems, as a short before/after with the removed and added lines coloured. If nothing you can see has changed, it says so and points at the usual outside causes: a missing file, a font, or a package that needs the internet. The old "Stuck?" badge and its tooltip are gone; this replaces them.
- **Go back to the last working version.** One button puts the changed files back the way they were at the last clean compile, as a single undoable edit per file, with an Undo button on the confirmation. It only touches files that are still open.
- **Copy a help request.** One button copies a short summary to paste into an email or the Typst forum: the Zerkalo version, the problems (up to five) with their files and lines, the text of each line, the engine's own wording, and what changed since it last worked. It never includes the rest of your document.

## [0.37.0] "Clear Glass" — 2026-09-29 — Calmer problems, fixes you can trust

### Changed

- **A problem no longer takes over the screen.** When the document has a problem, the preview keeps showing your last good version, dimmed, with a small "Preview paused — 1 problem" note above it, instead of turning into a red wall of text. The "Compile error — see panel" pop-up, the shaking banner, the red line background and the error count in the window title are gone. What's left is the underline in the text, the count at the bottom, and the note over the preview.
- **Zerkalo waits for you to finish the thought.** A new problem is only shown about a second and a half after you stop typing, so half-typed code isn't flagged while you're still writing it.
- **Warnings are quiet "notes".** They're counted at the bottom ("2 notes") and never open the panel, pop up a message or change the window title. Click the count to see them.
- **The panel is called "Problems" everywhere**, and says "problems" and "notes" instead of "errors" and "warnings". The filter box only appears when there are more than eight items. The Build Log no longer opens by itself.

- **Underlines cover exactly what's wrong**, not the whole line. Columns are counted in characters, so lines with accents or non-Latin text are underlined in the right place.
- **A problem inside a template or package points at your own line.** If the trouble is in code that came from a package, Zerkalo shows the line where you used it, with a note saying the problem is inside that package, and doesn't offer an automatic fix.
- **One list of problems.** Zerkalo's own checks and the language server's are merged into a single list, so they no longer overwrite each other, a note can't hide a real problem, and the same mistake isn't listed twice. The panel only re-opens when the set of problems actually changes.

- **Each problem is a simpler card.** A plain headline, the line it happened on with the exact spot underlined, any advice, and one main button — "Fix" when Zerkalo can fix it, otherwise "Show me". Copy, "Search the Typst forum" and (when there's a fix) "Show me" moved into a ⋯ menu. With more than one problem, the panel suggests starting with the first. Icons are now the system's symbolic icons instead of ✗ ⚠ 💡.

- **Common slips are explained as what they are.** A price like "$5" (a lone $ opens a formula), a "*" or "_" with no partner, an email address like name@example.com (an @ starts a reference), a "#" with nothing after it, and an unclosed "<label" each get their own plain explanation, including how to write the character literally with a backslash. An unclosed bracket now names the one it's waiting for.
- **Better wording when Zerkalo has nothing specific to say.** Instead of echoing the raw message as the headline, it says it can't make sense of that part, and quotes the exact words in the advice. Headlines say "Zerkalo", never "the compiler" or "Typst", and all problem wording now lives in one file, `locales/en/diagnostics.ftl`, ready for translation.

- **Fixes are small, exact edits you can trust.** A fix now changes only the characters it needs, at the spot Zerkalo reported, and undoes in one step. New fixes: a stray `$`, `*`, `_`, `<`, `@` or `#` can be shown as ordinary text (Zerkalo puts the backslash in for you), and a "#name" Zerkalo doesn't know can be shown as ordinary text instead of being replaced with an invented `#let name = ""`. Closing a bracket goes at the end of the line where it was opened, and "the document ends in the middle of something" asks Typst's own parser which brackets are still open, so brackets inside quotes and comments aren't miscounted. If a fix doesn't help, a "That didn't fix it" message offers Undo.

### Added

- **F8 / Shift+F8** go to the next / previous problem (wrapping round), with or without the panel open.
- **"Show technical details"** in the Problems panel header. Off by default; turn it on to see the exact wording Typst used (handy when searching the Typst forum) and the full build log. Your choice is remembered.

### Fixed

- **"Fix" in the Problems panel patched the wrong file** when the problem was in a file other than the one you had open. It now opens the right file and fixes it there.
- **"Fix It" on hover never appeared**, because it looked for the fix using the plain-language wording. It also no longer rewrites the whole document (which lost your cursor position and scroll); it changes only the characters it needs to, and undoes in one step.
- **Hovering a problem in a multi-file project could show another file's problem** when both were on the same line number.
- **Underline colours follow the theme** instead of being fixed red and amber.
- The location now reads "Line 12 of chapter-two.typ" — the column number used to follow the file name and look like a second line number.

---

## [0.36.0] "Tempered Glass" — 2026-09-29 — Autosave, PDF import that works

### Added

- **Autosave for the document itself.** Zerkalo now saves your document about three seconds after you stop typing, and whenever you move away from it — switching to another window or tab, compiling, opening Export, or quitting — so what's on disk is never more than a few seconds behind. It's on by default; the "autosave" word in the bottom status bar turns it off and on (bold means on). Autosave only writes the file: it doesn't add an entry to Version History, which still happens when you press Ctrl+S. With autosave on, quitting simply saves instead of asking; you're only asked if a file couldn't be written. With it off, nothing changes from before: the file is written only when you save, and recovery copies still protect unsaved work. If a save ever fails, a message says which file, and your changes stay in the editor.

### Fixed

- **Saving from the backup button now updates the window straight away.** The unsaved-changes marker and the backup badge used to lag behind a save made by the sync button.

- **Importing a PDF no longer gives a blank document.** The text taken from a PDF was dropped into the document as-is, but ordinary text is full of characters that mean something to Typst — the `@` in an email address, a `$` price, `*` and `_`, `<` and `>`, the `//` in a web address — and a single one of them could stop the whole document from compiling, leaving the preview empty. They are now all kept as plain text.
- **Text from two-column PDFs comes out in reading order**, one column after the other, instead of the two columns interleaved line by line, and without the long runs of spaces that padded lines out to their position on the page.
- **Section headings are guessed more carefully.** A heading now has to start with a capital letter or a number, so stray fragments (a lone "or", a web address) are no longer turned into headings, and a heading directly followed by its first paragraph is recognised. Bulleted lines become a real list.
- **A scanned PDF gets an explanation instead of an empty document.** A PDF that is only pictures of pages has no text to import; Zerkalo now says so and suggests running it through text recognition (OCR) first.

## [0.35.0] "Leaded Glass" — 2026-09-29 — Word export for InDesign and Canva, notes numbered together, undo stays available

### Added

- **Word export built for designers, in two versions.** The Export dialog's DOCX and ODT are replaced by **Word for InDesign** and **Word for Canva**, both built into Zerkalo, so pandoc is no longer needed for them. Every paragraph uses a named style (Heading 1–6, Body Text, First Paragraph, Block Quote, Bibliography, footnote text, and character styles like Emphasis and Strong) with no one-off formatting, so InDesign can keep the styles or remap them to its own in one step. The styles carry your document's own look: its font, size, line spacing, first-line indent and justification, and each heading level's alignment, bold, italics and capitals from your template. Citations come out formatted exactly as in the PDF.
  - **Word for InDesign:** citations, footnotes and margin notes all become real Word footnotes, numbered as one sequence, which InDesign places as live, reflowing footnotes.
  - **Word for Canva:** Canva has no footnotes, so notes are numbered in the text and listed as endnotes under "Notes" at the end.
  - Page layout that belongs to the design tool (columns, margins, drop caps, running headers) is left out. Centred and right-aligned text, bold and italic set with `#text(...)`, images, lists and tables are kept. Math and drawings come through as high-resolution pictures.
  - The two files are saved as `<name>-indesign.docx` and `<name>-canva.docx`. ODT export is gone; LibreOffice opens the Word files fine.

### Changed

- **Packages and Comments start collapsed every time you open Zerkalo**, leaving the room to the outline and citations. Open either one when you need it; it collapses again on the next launch.
- **Margin notes from the Marginalia template option are numbered along with footnotes and citations.** They used to have their own separate counter (and small blue markers), so a document mixing them read ¹ ● ² ○. New documents get this automatically. For an existing document, reopen Template… and apply it once to refresh the Marginalia setup; margin notes will then share the footnote numbering too. In a Word export, margin notes become ordinary footnotes.

### Fixed

- **Undo and Redo no longer grey out after every change.** The buttons only ever updated when you switched tabs, so after typing, a compile, or an error they showed "nothing to undo" even though Ctrl+Z still worked. They now track every edit.
- **Commas between note marks now appear for every kind of mark.** Two footnotes side by side, a footnote beside a citation, and margin notes all get the small superscript comma (¹,²), not only runs of citations. A note mark also can no longer be separated from the word before it by a line break.
- **Opening one sidebar section while the other stays collapsed no longer leaves an empty gap.** Collapsing Packages and Comments together also closes the gap under their headers.

## [0.34.0] "Gathered Glass" — 2026-09-28 — Clearer citation marks, a choice of how they combine, images kept with the document

### Added

- **Choose how several citations in a row are footnoted.** The Style menu has a new "Several citations in a row" choice. "One note each (¹,²,³)" is Zerkalo's default, and gives every source its own footnote. "As the style specifies" follows your citation style's own rule instead; for Chicago notes, that's a single footnote listing every source, separated by semicolons. The choice is saved in the document itself (a `// zerkalo-citations: combined` line beside `#bibliography`), so it applies to the preview, exports and printing alike.
- **A horizontal-rule button (―) on the format bar**, next to the page break (¶). It inserts `#line(length: 100%)`, a line across the full width of the page. Also available from the `#` suggestions as "Horizontal rule".

### Changed

- **Inserted images are copied into an `assets/` folder beside your document.** The image button used to write only the picture's file name, which only worked if the picture already sat next to the document. Now the picture is copied in first (drag-and-drop too), so the document keeps working if the original is moved or deleted, and the image is included in your backups. Adding the same picture twice reuses the copy; a different picture with the same name gets a numbered name instead of overwriting. A picture that's already inside the document's folder is used where it is.

### Fixed

- **Several citations in a row no longer run together into one long number.** In footnote styles, back-to-back citation marks now get a small superscript comma between them (¹,²,³ instead of ¹²³), which matters most once the numbers reach two digits.
- **Footnote marks are readable in every font.** Some fonts carry broken superscript measurements that made footnote marks (and the new commas between them) print as tiny specks — GOST type B is one. Zerkalo now checks each font's superscripts against ordinary digits and sizes them itself when the font gets it wrong. It also stops mixing a font's own superscript digits with synthesized ones, which could make marks in the same document come out in two sizes.
- **A citation in a heading gets the same size of footnote mark as everywhere else.** It used to take on the heading's larger size and bold weight; it now matches the marks in body text, raised to the top of the heading's letters.

## [0.33.2] "Marked Glass" — 2026-09-28 — F1 overlay bubbles are back

### Fixed

- **The F1 overlay labels every control again.** In 0.33.1, the big panels (editor, preview, outline, citations) took up all the free window space for their own bubbles, so none of the header buttons fit and the overlay showed almost nothing. Panels now label themselves with a caption in their own top-left corner (no connector line needed), and the rest of each panel's area is free for the header buttons' bubbles, which now sit right next to their buttons instead of piling up in the sidebar with long lines across the editor. The status bar is too short to hold its own caption, so its bubble sits just above it instead of running off the bottom of the window.

## [0.33.1] "Warm Glass" — 2026-09-25 — The F1 overlay is legible in dark mode and doesn't overlap; visual polish pass

### Fixed

- **The F1 "what things do" overlay's bubbles no longer overlap each other**, in a real busy window (a long title, a multi-file project, several header buttons). Two real bugs, found by instrumenting the layout code against a live window: its last-resort fallback returned a position with no overlap check at all once the layer got too crowded, landing one bubble squarely on the last one; and bubbles avoided other bubbles but never another target's own highlighted control, so a bubble could land on a neighbouring button's highlight. A target with genuinely no free space is now left unlabelled that time rather than forced into a collision — in a very crowded window that can mean a few header buttons go unbubbled at once, an honest tradeoff over a garbled overlapping cluster.
- **The overlay's bubbles are legible in dark mode.** They used the app's own card background, which goes dark in dark mode — but a bubble sits over arbitrary window content (the editor, dark panels), not just the app's own background, so it lost contrast there. Now a fixed near-white card with fixed dark text always, the same reasoning a paper sticky-note uses.
- **The "Re-draw the page" bubble now points at the actual recompile button.** It was pointing at the Toggle Preview button instead (a leftover mismatch between two annotations added at different times) — that button already had its own correctly-worded bubble, so the real "compile now" icon button had never been labelled at all.

### Changed

- **The F1 overlay's bubbles now lead with a small icon** matching the control's own (the sidebar toggle, Library, the outline's list icon, …), and size themselves to their text — a short one like "Menu" no longer sits in the same width as a full paragraph. The connector line to each bubble's target is now a gentle curve instead of a ruled straight line, and bubbles fade in with a brief stagger when the overlay opens rather than all snapping into view at once.
- **The preview page background has a very faint paper-like gradient** instead of flat white — subtle enough not to compete with the page content.
- **Zerkalo's own teal/amber identity colors** (the sidebar section dots, and the Manual/Auto compile-mode indicator, which borrowed GTK's warning/success colors despite not really being a warning or a success) are brighter in dark mode, where the original fixed dark hex read at very low contrast against a dark background — the same class of bug the overlay's bubble background had.
- **Status-bar toggles (focus mode, format bar, …) get a soft rounded highlight on hover and keyboard focus**, not just a change in text weight.

---

## [0.33.0] "Polished Glass" — 2026-09-25 — Move stray documents in; Ctrl+Shift+E follows your export settings

### Added

- **"Move into Zerkalo Folder…"** in the Library's document menu, shown only for documents saved outside it — the leftover case from before 0.32.0's name-only New Document, or a document dragged in from elsewhere. Moves the `.typ` file and its comment/template sidecars in one step, picking a free name on a collision; refuses (with an explanation) on a document that's currently open, rather than leaving its editor tab pointing at a file that no longer exists.
- **Export cited references now indents its BibTeX output** two spaces per field, matching every hand-written `.bib` file and the Reference Manager's own Hayagriva-to-BibTeX writer, instead of writing every field flush-left.

### Changed

- **Ctrl+Shift+E now follows the Export dialog's remembered folder and "Open when finished" setting** (including Pereplyot), instead of always writing a PDF next to the source file with no further action.
- **The Reference Manager's "Export Cited-Only Bibliography" now supports `.yaml`, not just `.bib`**, and reads from a Kartoteka vault too — it's the same code introduced for the Export dialog's cited-references option in 0.32.0, rather than a separate, `.bib`-only implementation.
- **The Library button is more prominent, and so is the Template button beside it** — both got a matching icon, closing the gap between them and the icon+label buttons everywhere else in the header.
- **New Document, from any of the four places that offer it, now suggests a name that's actually free** ("Untitled 2" when "Untitled" is taken) instead of opening pre-filled with a name that's immediately rejected.
- The Compile Errors panel now defaults to collapsed — just the "N warnings" header — the first time it appears showing only warnings, rather than opening full height for messages that don't block compiling. Real errors, and a warning list you've deliberately expanded, are unaffected.
- Shortened the "plain text with light markup" first-open banner to fit on one line at typical window widths.
- The status bar's "show template"/"hide template" toggle is now lowercase, matching the other words in that row (format bar, focus, search) — it was the one all-caps label there.
- The Citations panel's "Open Kartoteka" button had no accessible label and a bare "K" for its whole visible content; it now reads the same way its circular siblings do.

---

## [0.32.0] "Homeward Glass" — 2026-09-25 — Documents live in the Library; export where you choose

### Added

- **Export asks where to save.** The Export dialog has a *Save to* row with a Choose… button; Zerkalo remembers the folder you picked for next time. Previously every export was written next to the source file, with no way to change it.
- **Open when finished.** A switch in the Export dialog opens the exported file as soon as it's written. PDFs and EPUBs open in Pereplyot when it's installed (flatpak or native — pick *Default app* instead if you prefer); everything else opens in your desktop's default app. A *Show in Folder* button appears after every export. Replaces the old behaviour of always opening the output folder.
- **Export only the references a document cites.** The Export dialog's *Cited references* choice writes `name-references.bib` (BibTeX) or `name-references.yaml` (Hayagriva) alongside the export, holding just the entries the document — and every file it `#include`s — actually cites. Works from a `.bib`, a `.yaml`, or a Kartoteka vault; a `.bib` → `.bib` export keeps each entry exactly as written.

### Changed

- **New documents just ask for a name.** New Document, New from Template, the Library's New Document, and Save As no longer open a file-save dialog: you type a name, Zerkalo adds `.typ` itself, and the file is saved in your Zerkalo folder, where the Library lists it. Documents saved to arbitrary folders lost access to the project's fonts and bibliography, which made citations and fonts break in ways that were hard to diagnose. The name box checks as you type (no duplicates, no `/` or other characters a filename can't hold), and Save As keeps a copy next to the original when it's already inside a project folder so relative `#include`s keep working.
- **The Library button is back in the header**, with an icon, right of the sidebar toggle — it had been a small dim word in the status bar. The document title's dropdown also gained a *Show All in Library* row (Ctrl+L).

---

## [0.31.0] "Linked Glass" — 2026-09-25 — Exact preview ↔ editor sync, steadier scrolling

### Added

- **Exact preview ↔ editor sync.** Click anything in the preview and the editor jumps to that exact spot in the source — the right character, not just the nearby paragraph. Ctrl+click in the text (or run "Show Cursor in Preview" from the Ctrl+K palette) to go the other way: the preview scrolls there and briefly highlights the line. Works on code too — Ctrl+clicking a `#lorem(50)` or a function call finds the text it produced. Both directions use the positions Typst itself records while compiling, replacing the old approach of matching text pulled back out of the PDF, which often landed somewhere nearby rather than on the spot. It also fixes a coordinate bug in the old click handler that shifted every preview click further down the page the further you had scrolled.

### Fixed

- **The editor no longer jumps to the top (or some earlier spot) when you right-click or come back to it.** The editor remembered its scroll position only while it had keyboard focus, so scrolling it with the mouse wheel while focus was elsewhere — the sidebar, a search box, another window — went unrecorded, and the next right-click or return of focus "restored" the stale position. Scrolling is now tracked wherever focus is, except while one of the editor's own menus is open.
- **Jump to error (and jumps from the outline and comments) now reliably scroll the editor.** The jump moved the cursor but the editor's focus-return handling could immediately scroll the view back to where it was, so the error line was selected but off screen — hit or miss depending on timing, which is why it seemed to work only for some errors. A jump to an error inside the hidden template setup (a `#set` rule, for example) now shows the template first instead of landing on invisible text.
- **Typewriter scrolling works again.** It re-used a text position captured before the next keystrokes, which stopped being valid as soon as you typed, so the recentre did nothing and text ran off the bottom of the editor. It also couldn't centre the last lines of a document at all — which is where new text usually goes — because there was no room below them to scroll into; the editor now adds blank space after the last line while typewriter scrolling is on.
- Updated `rustls` to 0.23.45 for RUSTSEC-2026-0285, a low-severity TLS 1.3 handshake validation advisory flagged by the security audit.

---

## [0.30.1] "Split Light" — 2026-09-24 — One footnote per citation

### Changed

- **Back-to-back citations in a footnote style now get one footnote each.** Writing `text @key1 @key2 @key3` with Chicago Notes, SBL, Turabian (or a custom `.csl` footnote style) used to produce a single footnote listing all three sources. It now renders as `text¹²³`, with three separate numbered notes at the bottom of the page — much easier to read. Author-date and numeric styles (APA, MLA, IEEE, …) are unchanged: `(Smith 2020; Jones 2021)` still groups as before. Applied automatically at compile time for preview, PDF, and every export; nothing is written into your document.

---

## [0.30.0] "Clear Reflection" — 2026-09-17 — A guided tour, and a legible F1 overlay

### Added

- **A guided first-run tour** — shown automatically the first time Zerkalo runs (right alongside the first document's New from Template dialog), and replayable anytime from ☰ → Help & About → Take the Tour. Walks through the editor, preview, template setup, library, compile mode, and backup in seven short steps, using the same bubble-and-connector visual language as the F1 overlay, one step at a time with Next/Back/Skip.
- **"What Things Do" (the F1 overlay) is now reachable from the menu**, not just the F1 shortcut — ☰ → Help & About → What Things Do. It previously had no menu entry at all, so a new user had no way to discover it existed.
- **The F1 overlay now also works inside New from Template / Change Document Style**, labelling the dialog's own controls (its tabs, CV toggle, Preview Code, Cancel, and Create/Apply) the same way it already covered the main window.
- **New from Template / Change Document Style now opens with a short explanation banner** stating what the dialog is about to do — and, in Change Document Style specifically, that applying only replaces the setup above the cursor and never touches text already written.

### Fixed

- **Change Document Style no longer shows both "Create Document" and "Apply to Current" at once.** The dialog is shared between "New from Template" and "Change Document Style," and the Create button was never hidden in the latter case — a live-looking button that silently did nothing if clicked, since nothing was listening for it in that mode.
- **F1 overlay bubbles no longer overlap or crowd each other in busy areas, like the header.** Two bugs caused it: collision avoidance only rejected exact rectangle overlap, so two bubbles could land edge-to-edge with no visible gap between them; and the placement search's last-resort fallback skipped its own overlap check entirely, which a crowded header reliably hit, pinning two bubbles to the identical spot. Bubbles now always keep a minimum gap from each other, and the fallback is checked like everywhere else. Also closed a re-entrancy gap where moving a bubble could synchronously trigger another layout pass mid-loop and interleave two inconsistent placements.

---

## [0.29.4] "Steady Hand" — 2026-09-15 — Simpler compile mode, no more lost drafts on first template

### Changed

- **Removed the "On Save" compile mode** — the compile trigger is now a simple Auto / Manual choice, in Settings and in the status-bar toggle (now labeled "auto compile" / "manual compile"). "On Save" behaved identically to Manual in practice (Save already recompiled in every mode), so the third option was a distinction without a difference. **Manual is now the default** for new configs, rather than Auto.

### Fixed

- **Applying a template to a document that was never templated no longer discards what you wrote.** Previously, starting a document without a template and then using "Change Document Style…" would replace the whole file with the fresh template's placeholder body, keeping your original text only in a `.typ.bak` backup. Your existing text is now adopted as the new document's body under the applied template's preamble, the same way an already-templated document's body is preserved when its settings change.

---

## [0.29.3] "Clear Glass" — 2026-09-09 — Clearer template toggle, better first-run explanation

### Changed

- **The template-visibility toggle in the status bar now reads "SHOW TEMPLATE" / "HIDE TEMPLATE"** instead of a bold/plain "SIMPLE" label — the button text states the action the next click performs, rather than naming an internal mode new users had to learn the meaning of.
- **The first-run Welcome window now opens with a "Why Zerkalo" section** explaining what Typst is, how it compares to Word and LaTeX, and what Zerkalo adds on top — before the existing "How Zerkalo Works" mechanics walkthrough.

---

## [0.29.2] "Quiet Guard" — 2026-09-08 — Auth hardening, silent-save-failure fixes, dependency audit

### Security

- **The GitHub sync token is no longer recoverable from the process list.** It was passed to `git` as a base64-encoded `-c http.extraHeader=...` argument — base64 is trivially reversible, and command-line arguments are visible to any local user on this system for the life of the process (`/proc/<pid>/cmdline` is world-readable here, and that's not guaranteed to be blocked elsewhere either). It's now passed via `GIT_CONFIG_COUNT`/`GIT_CONFIG_KEY_0`/`GIT_CONFIG_VALUE_0` environment variables instead, which land in `/proc/<pid>/environ` — owner-only regardless of `hidepid`.

### Fixed

- **Sync, PDF export (Ctrl+Shift+E), and Print now refuse to run on a save failure instead of silently proceeding with stale content.** All three flush unsaved tabs to disk first, but previously discarded the result — if a tab failed to save (full disk, permissions, a killed flatpak), sync would commit/push the old file, export would produce a PDF from stale content, and print would print stale content, none of it visibly different from success. They now show a toast naming the files that failed to save and stop.
- Fixed two mutex-poisoning panic cascades: a panic anywhere while holding the compile-stats or spellcheck-dictionary lock used to turn every subsequent call into a second panic for the life of the process. Both now recover from a poisoned lock instead.

### Changed

- Bumped `git2` 0.20 → 0.21, resolving two RUSTSEC unsound-code advisories (`Remote::list()` and buffer-created `BlameHunk` signatures). Zerkalo's own dependency is fixed; a transitive copy at 0.20.4 still comes in via Kartoteka's `fond-vault` pending an upstream bump there.
- The active UI locale is now read from `LC_ALL`/`LC_MESSAGES`/`LANG`/`LANGUAGE` (POSIX precedence order) instead of a hardcoded `en` constant. No user-visible effect yet — only `settings_dialog.rs` has been migrated to the lookup table so far, and no non-English locale exists yet — but the infrastructure now does what its own documentation already claimed.
- Full audit of every `#[allow(dead_code)]` suppression in the codebase (45 sites): 12 stale ones removed (the code was actually in use), 9 genuinely-unused functions deleted, and 24 kept with a specific documented reason. Several of those turned out to be complete, working features with no caller anywhere rather than ordinary leftovers — worth a look before the next round of UI work: `FileTree`'s sidebar widget is built and fully wired but never attached to any container, so it's invisible; `PreviewPane`'s external-file-change watch mode has no caller; `OutlinePanel`'s outline/symbols mode toggle has no caller; and the Settings "recent projects" list is displayed but never populated.

---

## [0.29.1] "True Course" — 2026-09-04 — Kartoteka vault dependency refresh

### Changed

- **Bumped the pinned `fond-bib`/`fond-vault` dependency** (Kartoteka's shared bibliography model and vault file-watcher, used for the "point the bibliography at a Kartoteka vault folder" live-source feature) from `v0.7.0` to `v0.9.0`, matching Kartoteka's current release. Checked the diff between the two tags directly: the only change touching those two crates is Bookshelf-view cover-image caching (`fetch_isbn_cover`/`store_cover`), which Zerkalo's citation autocomplete doesn't use — so this is dependency hygiene, not a functional change. No user-visible behavior differs from 0.29.0.

---

## [0.29.0] "Open Ledger" — 2026-09-03 — Documents can belong to multiple categories

### Added

- **A document can now belong to more than one category**, including two sibling categories under the same parent — previously `documents.category` was a single flat field, so a document could only ever hold exactly one category at all. Categories now work the same many-to-many way tags already did. The single-document category dialog is now **Edit Categories…**, a checkbox list (grouped under each category's parent) with inline "New category…" creation, replacing the old single free-text field.
- **New bulk "Categorize…" action** in the selection action bar, alongside the existing "Tag…" action — assign one or more categories to several selected documents at once.
- Dragging a document onto a category in the sidebar now **adds** that category to the document instead of replacing its existing ones.
- Document rows in the Library now show one colored chip per category (click to filter), the same way tags already render.
- Added a **Recolor…** item to a category's right-click menu — previously the only way to change an existing category's color was the free-text dialog this release removes.

### Fixed

- The bulk **"Tag Documents…"** dialog (multi-select action bar) had no way to create a new tag inline — only the single-document "Edit Tags…" dialog did. Both now support creating a tag on the spot.

---

## [0.28.5] "Steady Current" — 2026-08-29 — Code editor scrolling restored

### Fixed

- **The code editor stopped scrolling entirely** — mouse wheel, keyboard, and the scrollbar all had no effect. Regression from 0.28.4's scroll-to-position fix: that fix bound the editor view directly to the `ScrolledWindow`'s adjustments so `scroll_to_mark`/`scroll_to_iter` calls (search jump, click-to-jump, heading navigation) would actually move the view — but the view's parent was still a plain `Overlay` (kept for the "start writing" ghost-text placeholder), which doesn't implement `GtkScrollable`. GTK responded by auto-wrapping that `Overlay` in its own `Viewport`, and with the view's adjustment now also pointed at the same object the `Viewport` was using to physically pan it, the two fought each other instead of cooperating — the net effect was that nothing visibly moved at all, a much worse regression than the bug 0.28.4 set out to fix.
- Fixed at the actual root this time: the view is now the `ScrolledWindow`'s direct child (no `Overlay` in between, no auto-`Viewport`), which is the normal, correct way to embed a scrollable `TextView`/`SourceView`. The placeholder now overlays the `ScrolledWindow` itself instead of the view, so it keeps wrapping to the full editor width without interfering with real scrolling. Verified live under a headless X11 harness: mouse-wheel scrolling through a long document, heading-navigation jumps, and the empty-buffer placeholder's layout all confirmed working before release.

---

## [0.28.4] "True Anchor" — 2026-08-28 — Spell check now understands contractions; editor scroll-to-position fixed at the root

### Fixed

- **Spell check flagged every contraction and possessive as misspelled** — "doesn't" was tokenized as "doesn" (the apostrophe split the word), so "doesn"/"don"/"isn" and the like were checked on their own and never matched, even though the dictionary has "doesn't"/"don't" as real entries. An apostrophe with a letter on both sides (a contraction or possessive) now stays attached to the word instead of splitting it; a genuine quote mark (nothing but whitespace/punctuation on one side) still doesn't get absorbed.
- **Search/find results, click-to-jump from the preview, heading navigation, and a few other editor scroll targets could update the cursor and selection correctly but never actually scroll the view to show them** — root cause found, not worked around: the editor view's real vertical/horizontal scroll adjustments were never bound to it. Its direct parent is an `Overlay` (needed for the "start writing" ghost-text placeholder), and `Overlay` doesn't implement `GtkScrollable`, so nothing ever connected the view's own scroll position to the `ScrolledWindow`'s real, visible one — every `scroll_to_mark`/`scroll_to_iter` call was quietly succeeding against a disconnected adjustment nobody was listening to. Explicitly binding the view to the `ScrolledWindow`'s actual adjustments fixes every scroll-to-position call site at once, not just search.

---

## [0.28.3] "Clear Reflection" — 2026-08-28 — Preview click-to-jump fixed; removed the cursor-follow auto-scroll

### Fixed

- **Clicking the preview to jump to the matching source line silently did nothing.** It required holding Ctrl while clicking, with no visible hint anywhere in the app that this was needed — a plain click (the obvious, expected gesture) had no effect. Ctrl is no longer needed; a single click jumps to the nearby paragraph, a double-click still jumps to the exact word. The preview has no other use for a plain click (it's rendered pixbufs, not selectable text), so nothing is lost by dropping the modifier requirement.
- **The same click-to-jump (and word-jump) could fail on a genuinely fresh install** — the directory the feature caches a lookup PDF in was never created before being written into, so the very first attempt failed outright unless that directory happened to already exist from some earlier, unrelated run.

### Removed

- **The preview no longer auto-scrolls to follow the cursor as you type or move around.** Added in 0.27.0 as a coarse source-line-fraction approximation (cursor line ÷ total lines, mapped linearly onto the rendered PDF's scroll range), it had no way to account for how unevenly source lines translate into rendered space — a heading, an image, or a dense paragraph all occupy wildly different amounts of page height per line — so it routinely landed the preview somewhere visually unrelated to what was actually being edited. Getting this right would need real source-position-to-rendered-page mapping, not a fraction estimate; until/unless that exists, following the reverse direction (click the preview, jump the code) is the reliable one.

---

## [0.28.2] "Sound Footing" — 2026-08-28 — Windows path-resolution hardening

### Changed

- **No visible change on Linux.** This release is groundwork ahead of a planned Windows build: config, session, and live-preview paths now resolve through one consistent, platform-aware helper instead of a mix of hardcoded `~/.config`/`~/Documents`/`/tmp` strings that only worked by assuming a Unix-style `$HOME`. Absolute-path detection (used for external bibliography files and git remote targets) now recognizes Windows-style absolute paths too, and the document library no longer risks creating duplicate entries for the same file reached via two differently-cased paths on a case-insensitive filesystem. The one concretely observable change on this platform: the live-preview temp directory moves from a hardcoded `/tmp/zerkalo_preview` to the standard XDG cache directory.

---

## [0.28.1] "Steady Preamble" — 2026-08-27 — Update Template Settings no longer resurrects a stale title page

### Fixed

- **"Update Template Settings" silently regenerated an unwanted title page on a document that had it off, whenever any other setting was changed and applied — with no sidecar file present.** Margin, header, spacing, and every other setting are re-derived from the document itself when there's no sidecar to read, but the Title Page switch was the one exception with no reader at all: it silently stayed at the dialog's built-in default (on) regardless of what the document actually had. Applying any change — even just picking a running header — regenerated a full cover page using placeholder "Untitled"/blank text, since the real title/author were also unrecoverable (see next). This was a gap left by 0.27.0's own header/title-page fix, which added round-trip readers for the header and its metadata but not for the title-page toggle itself.
- **Document metadata (title, author, subtitle, affiliation, course, professor) was silently discarded whenever no running header was chosen** — even when a title page was also off and the fields had real content. These are only ever written to the file inside the header/title-page code, so a document with both off had nowhere for its own metadata to live once there was no sidecar; turning a header on later rendered it with blank/"Untitled" text instead of the real values. Now preserved whenever there's actually something to keep.

---

## [0.28.0] "Home Ground" — 2026-08-26 — Spell check and HTML export now run in-process, wrap-selection

### Added

- **Selecting text and typing an opening `(`, `[`, `{`, `"`, or `$` now wraps the selection instead of replacing it** — the same behavior as VS Code, Sublime, and other editors with "smart" auto-pairing. Select a word and type `"` and it becomes `"word"` with the original text still selected, rather than being deleted down to a lone `"`. Works uniformly across all five pair characters the editor already auto-pairs while typing.

### Changed

- **Spell checking no longer shells out to a `hunspell` subprocess.** It now reads the same system Hunspell-format `.aff`/`.dic` dictionary files directly, in-process, via `spellbook` (the same crate the Helix editor uses for its own spell checking). No fork/exec per lookup, no dependency on a `hunspell` binary being on the host's PATH — which, inside a flatpak sandbox, it usually isn't, since nothing spawns it via `flatpak-spawn --host`. This is also what was actually behind the "hangs on Checking…" bug fixed last release: that fix's own polling logic no longer matters the same way once there's no subprocess round-trip to wait on. The Tools window and startup check now correctly report on dictionary *files* being present rather than a command being on PATH, since that's what actually determines whether spell check works now.
- **HTML export no longer needs pandoc.** It now compiles through Typst's own HTML exporter (`typst-html`), in-process, the same way PDF export already does — reusing the exact same bibliography-sanitizing, root-widening compile path. Output is genuinely standalone: images embed as base64 data URIs instead of pandoc's loose `--extract-media` files, math renders as real MathML instead of an image or raw LaTeX fallback, and footnotes/citations carry proper ARIA roles. Typst's own compiler still flags HTML export as under active development upstream — noted here for anyone who wants to know, but hands-on testing against citations, footnotes, images, math, and tables all came back solid. DOCX, ODT, LaTeX, and EPUB export are unchanged and still use pandoc; so does the separate "Export for Web" fragment output, which has its own pandoc-shaped post-processing that wasn't part of this pass.

---

## [0.27.0] "Honest Glass" — 2026-08-26 — Running header off the title page, spell-popover fixed for real, UX audit fixes

### Fixed

- **The running header setting was silently dropped whenever the title page was off**, and reset to "None" every time the dialog reopened. `header_block` (the running-header codegen) was only ever called from inside the title-page/letterhead generator — with the title page off and no letterhead, that whole section was an empty string, so the header was never written, and the round-trip parser found nothing to read back. The same bug hit every other metadata field too (Subtitle, Affiliation, Course, Professor, Date): all five are also only written inside those same two blocks, so with the title page off they silently reset on every reopen as well. Fixed by generating the header (and the metadata it needs) independent of the title page.
- **The spell-check suggestions popover opening and closing instantly on right-click, again.** The 0.26.3 fix deferred `popup()` to the next idle cycle, reasoning that the paired button-release would finish dispatching first — true on X11, not reliably true on Wayland, where a fast right-click's press and release can land in the same main-loop iteration before any idle source runs at all, so the fix won zero time against the race it targeted. Replaced with a real 40ms delay, which can't lose that race regardless of how the backend batches input events — but that then exposed a second, previously-invisible bug: the poll loop that fills in hunspell's suggestions decided "the user already dismissed this" by checking `popover.is_visible()`, which is also false during the gap between this handler returning and the now-delayed popup() actually showing it. A poll tick landing in that gap read "not visible yet" as "already dismissed" and canceled itself permanently, before the popover had even appeared — so hunspell's answer arrived to an empty room and "Checking…" never updated. Dismissal is now tracked with an explicit flag set only in the popover's real close handler, not inferred from visibility timing.
- **The same instant-open-close bug was also sitting in the tab context menu and all four Library window right-click menus** (document, project, category, category-child rows) — none of them had even the partial idle-based mitigation the spell popover did. Fixed the same way.
- **The Tools window always showed pandoc as installed**, even when it wasn't. It was listed as `Bundled` (like git and tinymist, which genuinely are) and that status unconditionally reports "OK" regardless of whether the command is actually found — but nothing in the flatpak manifest builds or installs pandoc. Now checked for real, with normal per-distro install instructions when it's missing.
- **A stale "Update Template Settings" label survived in five places** — an error alert, a toast, the dialog's own window title, and two code comments — after the menu row itself was renamed to "Change Document Style…". The window title in particular meant the dialog opened by that row was titled by its old name.
- **The Help window's "Shortcuts" tab went stale after rebinding a key**, unlike the hamburger's own "Keyboard Shortcuts" dialog, which reads `keybindings.toml` live. Both now read live bindings for the ~11 actions that are actually rebindable. Also fixed the *other* dynamic shortcuts dialog showing raw lowercase binding strings (`ctrl+s`) instead of the formatted `Ctrl+S`.
- **Import History's "Retry" failed silently** if a stored record's format label didn't match a current `IMPORT_FORMATS` entry — now shows a toast explaining why instead of doing nothing.

### Added

- **The preview now scrolls to follow the cursor as you type**, instead of only jumping when you click into it. A coarse line-fraction approximation (not true source-span mapping), debounced and independent of auto-compile settings.
- **Library's empty states now offer a way out.** "Nothing here yet" shows a New Document button; a search with no matches shows a Clear Search button. Both used to be dead ends.

### Changed

- **Removed the redundant "Browse Documents" window.** It was a thinner, unfiltered duplicate of the Library window (Ctrl+L) — a plain filesystem scan with only a search box, versus Library's database-backed search, project/category/tag filters, sort, pin, and bulk actions, kept in sync with the filesystem on every launch. Nothing distinguished the two to a user.
- **Removed the header's hidden Save button**, unreachable since it was never packed into any container. The comment justifying its existence ("kept because the command palette and other call sites still address it by emitting its click") was false — the palette's Save entry dispatches through the hamburger's row, and nothing else referenced this button at all. Its click handler was identical to the hamburger row's, so nothing is lost; Ctrl+S and the hamburger's Save row still cover the same action.
- **Disambiguated the header's Style button from the Template dialog's own Style setting** — both apply the same citation/heading presets, but landed in either place expecting the other's scope. Tooltips on both now explain the difference (instant switch vs. bundled with the rest of the document's settings) and that the header switch is instant but undoable (Ctrl+Z).
- **Standardized backup/sync wording** — toasts, alert titles, and the button tooltip used three different phrasings ("Synced" / "Save a Version & Back It Up" / "Backup Locations") for the same operation. Now consistently "back up." Also fixed one toast that told users to "try Sync from the menu" — there is no such menu row; the only entry point is the header button.
- Renamed the command palette's "New File" to "New Blank Document…", matching the hamburger row and distinguishing it from the neighboring "New from Template…". Fixed the palette's Export subtitle, which was missing EPUB from the format list.
- The "Repair Document Template…" row now has a tooltip explaining it's post-corruption recovery, not a routine setting.

---

## [0.26.5] "Tidy Ledger" — 2026-08-25 — Library window fixes, dependency and packaging cleanup

### Fixed

- **Enter didn't confirm 4 of the 7 name-prompt dialogs in the Library window** (Rename Project, Rename Document, New Project, New Project from an existing document) — a missing `activates_default` left them needing a mouse click, unlike their siblings (Rename Category, Add Subcategory, New Category).
- **Exporting a CV or citation document from the Library window (rather than the header's Export button) could produce a broken PDF** — that export path didn't resolve the CV data source or bibliography path a compile needs, so `#cv-entry`/`#cv-section` came back empty and citations didn't resolve. It now resolves both the same way the header's own export already did.
- **Insert Table, Saved Versions, and GitHub sign-in were missing the header's divider line** that separates it from the content below, unlike every other secondary window in the app — their headers were appended into a plain box instead of the shared toolbar chrome.

### Changed

- Removed leftover `.deb`/RPM packaging configuration (`Cargo.toml` metadata blocks, an RPM spec file, and an openSUSE Build Service config, all stale and unreferenced by any build step) — distribution has been flatpak-only for a while; this just catches the packaging files up to that.
- Refreshed several dependencies: `biblatex` and `roxmltree` bumped to match what the rest of the dependency tree already needs, an unused `tiny-skia` dependency removed, `tokio`'s feature set trimmed to just what's used, and the pinned `skrizhal-core` (v0.3.0→v0.4.0) and Kartoteka `fond-bib`/`fond-vault` (v0.5.1→v0.7.0) git dependencies brought up to each project's latest release.
- Internal cleanup: consolidated several duplicated background-thread-and-poll patterns and data-directory-path lookups behind shared helpers. No user-visible behavior change.

---

## [0.26.4] "Clear Glyph" — 2026-08-24 — System fonts restored

### Fixed

- **System-installed fonts (e.g. Atkinson Hyperlegible, Goudy Initialen) stopped resolving in compiled documents as of 0.26.2**, failing with "unknown font family," even though they compiled fine before. The 0.26.2 upgrade of the embedded Typst compiler to 0.15.1 migrated font loading from `typst-kit`'s old `FontSearcher` (which scanned system fonts by default) to the new `FontStore` API, but the migration only carried over the bundled embedded fonts and silently dropped the system-font scan. The compiler now also scans installed system fonts again, matching `typst-cli`'s own default behavior.

---

## [0.26.3] "Steady Margin" — 2026-08-24 — Typewriter scroll and spell popover fixes

### Fixed

- **Typewriter scroll did nothing while typing inside a wrapped paragraph.** It re-centered the viewport based on the buffer's *logical* line number, but with word wrap on (the default), a single long paragraph spans many wrapped display rows while staying one logical line — so the re-center never fired until the next paragraph break, letting text run off screen the whole time. Now tracked by the cursor's actual vertical position instead, so it re-centers on every wrapped display line, not just at paragraph boundaries.
- **Right-clicking a misspelled word opened the suggestions popover and closed it again almost instantly**, too fast to read or click anything. The popover opened on the button-*press* (button-release for a right-click is eaten by GtkSourceView's own handling before it reaches Zerkalo, so press is the only reliable signal), but that starts the popover's autohide grab while the mouse button is still down — the paired release, landing back on the editor outside the popover's surface, then read as an outside click and closed it right away. The popover now opens on the next idle cycle instead, after that release has finished being dispatched.

---

## [0.26.2] "Clean Break" — 2026-08-24 — Paragraph spacing, Style/Template Settings desync fix, Typst 0.15

### Changed

- **Upgraded the embedded Typst compiler from 0.14.2 to 0.15.1** (and `hayagriva`'s citation engine stays matched at 0.10.1). Mostly internal — `typst-kit`'s font/package-download subsystem was ported to its new composable API (`FontStore`, `SystemPackages`/`UniversePackages`/`SystemDownloader`), and a handful of `typst`/`typst-syntax` API relocations were followed. No user-visible formatting or citation-output change: the full test suite (including the tests that actually compile real documents in every citation style and CV layout) passes unchanged. Does *not* close the `quick-xml` DoS advisories `cargo-audit` flags — those come from `hayagriva`'s `citationberg` dependency and, separately, from `typst-library`'s own `syntect` dependency, neither of which has a fixed release to move to yet; both were already present before this bump, not introduced by it.

### Fixed

- **Paragraph spacing rendered identically to an ordinary wrapped line.** `#set par`'s `spacing` (the gap between paragraphs) was set equal to `leading` (the gap between lines within one), so a paragraph break was marked only by the first-line indent — no visible gap at all. `spacing` is now double `leading` in every generated template and in the legacy header "Style" dropdown's built-in styles (SBL, Chicago, MLA, APA, ASA, Turabian, Harvard), giving paragraphs a break a reader actually sees while staying an exact multiple of the line pitch, so it doesn't disturb the even baseline grid academic citation styles rely on. CVs are unaffected — their tighter `spacing < leading` is a deliberate, separate choice for a dense one-page layout.
- **The header bar's "Style" dropdown could silently desync from Update Template Settings.** Picking a style there rewrites the document's headings, title page, and `@zerkalo-style` annotation directly, but never touched the `.zerkalo.toml` sidecar Update Template Settings reads from — so reopening that dialog after using the dropdown showed the *previous* style, and pressing Apply would regenerate the document back onto it, silently discarding the dropdown's choice. Fixed at the source (the dropdown now keeps the sidecar's `style` in step) and defensively (the dialog now also re-derives the citation style from the document itself when it opens, the same way it already does for font, size, paper, and margin).
- **Template Settings let you pick a Body Font or Line Spacing that "LaTeX Look" would then silently ignore.** That style has always hardcoded New Computer Modern and its own tight leading, but the two rows stayed fully editable with no indication a choice there wouldn't take effect. They're now greyed out with an explanatory tooltip while LaTeX Look is selected.

---

## [0.26.1] "Even Keel" — 2026-08-22 — Right-click scroll jump still possible on dismiss; release re-cut

### Fixed

- **The editor could still jump to the top of the document when a right-click menu or the spell-suggestion popover was dismissed by clicking elsewhere in the editor**, even after 0.25.1's fix for the same jump on opening one. That fix made the scroll-position tracker stop *recording* bad positions while a menu held focus, but the click that dismisses a menu by landing back in the editor was handled by a separate, older mechanism — capture the pre-click position once, then restore it a single time after GTK's own idle queue drains. That single restore assumed GTK's focus-snap would always still be pending when it ran; dismissing a menu this way could let the snap complete synchronously first, so the "restore" just reapplied the already-wrong position. It now uses the same continuous-hold mechanism already used for paste and accepting a spell suggestion — reasserting the correct position on every change for a short window — which is correct regardless of exactly when GTK's snap lands.

### Release notes

- The `v0.26.0` tag was force-moved twice after its initial push to fix a `cargo fmt` violation and a clippy lint that failed CI, so it never reached a clean, stable state before publishing. Re-cut as a fresh `v0.26.1`, which also carries the same Title Page/Bibliography toggles originally intended for 0.26.0 (see below).

---

## [0.26.0] "Open Folio" — 2026-08-22 — Title page and bibliography toggles

### Added

- **Title Page and Bibliography toggles**, in Template Settings' Sections tab, both on by default. Title Page off skips generating the cover page entirely (letters still get their letterhead regardless — that's a separate section). Bibliography off suppresses the `#bibliography(...)` call even when a `.bib` file is attached via the Citations panel, leaving a commented-out example line so it's easy to turn back on. Both round-trip through a document's sidecar the same way the existing Table of Contents/Abstract/Keywords toggles do; documents saved before this existed keep both on, matching the behavior they always had.

---

## [0.25.1] "Quiet Anchor" — 2026-08-22 — Right-click scroll jump, live search, print duplex fix

### Fixed

- **Right-clicking in the editor — especially on a highlighted spelling error — could throw the viewport to the top of the document.** The scroll-position tracker recorded the current position on a timer-based pause, but a context menu (native, or the spell-suggestion popover) could take longer to open/close than that timer allowed, and any GTK auto-scroll-to-cursor snap that happened after the timer expired got baked in as "the" position and restored later. It now only records position while the editor actually holds keyboard focus, covering the entire time a menu or popover has taken it — this also fixed the same jump when dismissing a right-click menu by clicking away from it.
- **The Find bar didn't search as you typed.** It only searched (and jumped/scrolled to the match) on Enter or the prev/next buttons; typing into it did nothing until you triggered one of those explicitly. It now searches live on every keystroke.
- **The print dialog's Long Edge / Short Edge duplex options were swapped.** Choosing "long edge" sent the system print portal a short-edge flip, and vice versa — `ashpd::Duplex::Horizontal` means a short-edge flip and `Duplex::Vertical` means long-edge, the opposite of what the names suggest, and Zerkalo had them backwards.

---

## [0.25.0] "Steady Panes" — 2026-08-21 — Sidebar collapse rework, sync status badge, decluttered header

### Changed

- **Citations, Packages, and Comments now all collapse to just their header
  row, and doing so actually finishes the job in one click.** Previously,
  collapsing a section only reclaimed space from its immediate neighbor —
  collapsing both Packages and Comments left a dead gap that only a manual
  drag could close, and the order you collapsed vs. dragged in made the
  sizes visibly fight each other. Every section above a newly-collapsed one
  now grows to absorb the freed space, all the way up to Outline if
  everything below it is collapsed. Citations gained a minimize button for
  this (previously only Packages and Comments had one), and Packages'
  button moved to the far right of its header bar to match the other two.
- **Hamburger menu simplified.** Rarely-touched or technical items — template
  repair, the project file map, git history, Writing Stats/Help/Shortcuts/
  What's New/About — are now grouped into a handful of flyout submenus
  (Document Tools, Version History, Export & Print, Help & About) instead of
  sitting as 22 top-level rows. Several labels were also renamed to plain
  language: "Reference Manager" → "Citations & Bibliography", "Dependency
  Graph" → "Project File Map", "Update Template Settings" → "Change Document
  Style", "Browse Snapshots" → "Saved Versions", "File History" → "Git
  Change History".
- **The Sync (Save a Version & Back It Up) button now shows whether there's
  anything waiting to be backed up.** It stays in the header rather than
  folding into the status bar's row of minor view toggles — whether your
  work is backed up is a data-safety question, not a preference. A colour
  badge over its icon lights up amber the moment there are unsynced
  changes, and turns red if the last backup attempt failed, so you don't
  have to click it (or wonder) to find out. It now also updates immediately
  after every save, rather than up to 30 seconds later.
- **The plain Save icon is gone from the header.** With Sync — which saves
  everything and then backs it up — right beside it, a separate button that
  only did part of that job was redundant, and made it unclear which one to
  reach for. Ctrl+S and the hamburger menu's Save row still do a fast,
  local-only save exactly as before; only the header icon is gone.
- **Dragging one sidebar section's divider no longer resizes unrelated
  sections.** Citations, Packages, and Comments each used to redistribute
  space to their neighbors proportionally whenever an ancestor pane changed
  size — including from dragging a *different* divider, or just resizing
  the window — so a carefully-set Packages/Comments split could shift on
  its own. Only Outline now flexes with the window; every section below it
  holds the exact height you gave it.

### Fixed

- **A long error message in the sidebar's Packages panel could force the
  whole sidebar wide and lock it there.** A network-fetch error with no
  wrap or width cap made that label request a wide natural size, and the
  sidebar's divider can't be dragged narrower than its content's natural
  width — so the sidebar stayed stuck wide until the error cleared. The
  Packages status message and the Comments panel's suggestion/comment/reply
  text now all wrap within a fixed width instead.
- **Save could silently recompile stale content in "Compile on Save" mode.**
  The compile-mode toggle cycles auto → on-save → manual; in on-save mode
  the debounced auto-compile is deliberately suppressed, but Save wasn't
  refreshing the preview's content override first, so it kept recompiling
  whatever the tab looked like at its last switch-to, ignoring every
  subsequent save.
- **Moving a document to Trash could mark it deleted in the Library even
  when the file never actually moved** — a filesystem failure (read-only
  disk, full drive, permissions) left the database and the filesystem
  disagreeing about where the document was. The filesystem move is now
  authoritative: the database is only updated once the file has genuinely
  landed in the trash directory. If the fallback copy-then-remove path lost
  the race (copy succeeded, removing the original failed), the orphaned copy
  in Trash is now cleaned up rather than left behind alongside the original.
- **Permanently deleting a document from Trash could lose track of a file
  that failed to delete.** The database row was removed regardless of
  whether the on-disk file actually went away; now a failed delete keeps the
  row (and surfaces the error) instead of silently orphaning the file.
- **A rare DB write failure occurring right after a successful Trash/restore/
  permanent-delete filesystem operation could still leave the database and
  Trash directory disagreeing**, since the two can't be updated in one atomic
  step. Startup now runs a reconciliation pass that detects and self-heals
  the three possible cases: a file that moved to Trash but whose row still
  looked active, a file that was restored but whose row still looked
  trashed, and a trashed file that was already permanently removed but whose
  row survived.
- Added a 15-second timeout to the GitHub sign-in HTTP client, which
  previously could hang indefinitely on a stalled (not just down) response.
- A crash now makes a best-effort attempt to flush a recovery autosave of
  any modified documents before the process exits.

---

## [0.24.6] "Steady Glance" — 2026-08-19 — Crash fix: hovering a compile-error popup

### Fixed

- **Fixed a crash that hit reliably whenever a Typst compile error's inline
  popup closed** — moving the mouse off an error-underlined line, clicking
  anywhere in the editor, or the editor losing focus while the popup was
  open all triggered it, every time. The popup's dismiss handler and its
  own "closed" signal both tried to update the same tracked state at once,
  which Rust correctly refuses — as a panic inside a GTK callback, which
  the process can't recover from and just exits with no warning.

## [0.24.5] "Clear Glass" — 2026-08-19 — rusqlite/hayagriva updated

### Internal

- Updated `rusqlite` (0.32→0.40) and `hayagriva` (0.9→0.10) — no user-visible
  change. Both were blocked on Kartoteka's own dependency pins; Kartoteka
  released v0.5.1 with matching versions, which also fixed an intermittent
  search-index rebuild race and closed two dependency security advisories
  on its own side. `fond-bib`/`fond-vault` now point at that release.

---

## [0.24.4] "Sound Footing" — 2026-08-18 — Save reliability, a print freeze fix, and dependency/security updates

### Fixed

- **Save, Autosave, and closing the window could all silently fail on a
  write error** (full disk, permissions) instead of telling you. Worst
  case: choosing "Save All" from the "Save before closing?" dialog closed
  the window even if the save itself failed, discarding the unsaved
  document with no recovery path. Save and Autosave now show a toast on
  failure; the window-close dialog now stays open and names the files that
  failed to save, instead of closing regardless.
- **Printing with an imposition layout (booklet, two-up) could briefly
  freeze the app** on a large document — the page-rearrangement work ran on
  the main thread before the print job even started sending. It now runs on
  the same background thread the print job already used.

### Internal

- Updated `gtk4`/`libadwaita`/`sourceview5`/`glib` to current releases
  (0.7→0.11 / 0.5→0.9 / 0.7→0.11 / 0.18→0.22) — no user-visible change, but
  closes several years of upstream bug and soundness fixes in the toolkit
  bindings, including a real advisory (`glib`'s `VariantStrIter`
  unsoundness, RUSTSEC-2024-0429).
- Fixed a `crossbeam-epoch` advisory (RUSTSEC-2026-0204, an invalid-pointer
  dereference in a debug-formatting impl).
- Added a `cargo audit` check to CI, so dependency vulnerabilities get
  caught automatically going forward.
- Ran the codebase through `cargo fmt` for the first time and added a CI
  check to keep it that way — no behavior change.

---

## [0.24.3] "Steady Hand" — 2026-08-18 — Crash fix: bibliography re-parsed on every edit

### Fixed

- **Zerkalo could crash outright (window closes/disappears entirely) after
  editing the bibliography source**, when a large `.bib` file (Zotero
  exports commonly run to hundreds of KB) was configured. The date-leniency
  fix in 0.24.1 was re-reading, re-parsing, and re-serializing the *entire*
  bibliography file on every single compile, and a compile fires on every
  debounced keystroke — sustained typing could pile up that work faster
  than it was freed, matching an out-of-memory crash signature exactly.
  Fixed with a process-global cache keyed by the file's path and
  modification time, so a stable bibliography is now read and sanitized
  once, not on every compile — confirmed empirically: a cold compile of a
  623KB bibliography took ~340ms, every warm compile afterward ~1ms.

---

## [0.24.2] "True Source" — 2026-08-18 — Citation source dialog and sidebar collapse fixes

### Fixed

- **Choosing a bibliography file, vault, or creating a new one from the
  citation panel's dialogs didn't update the document** — only
  `Config::bib_path`, which drives the citation panel's own autocomplete
  but nothing in the document itself. The `#bibliography(...)` line was
  left pointing at the old (or no) source, breaking compilation until
  fixed by hand. All three dialogs now rewrite the active document's
  bibliography call directly, preserving style/title, and uncommenting
  a placeholder line if the document had none active yet.
- **Collapsing the Packages/Comments sidebar sections hid their content
  but left the space they used behind as a blank gap**, instead of
  giving it to whichever section is actually open. Both sides of that
  divider already refuse to shrink past their natural size, so driving
  it to its extreme on collapse — and restoring the saved position on
  expand — reclaims the space correctly.

---

## [0.24.1] "Clean Copy" — 2026-08-18 — Citation reliability and editor interaction fixes

### Added

- **The Packages and Comments sidebar sections can be collapsed** to just
  their header row, via a chevron button next to each — useful once a
  project's manuscript is stable and neither is needed for a while. The
  split position underneath is remembered for when they reopen.
- **A malformed date in one bibliography entry no longer breaks every
  citation in the document.** Zotero/BetterBibTeX exports occasionally
  produce a non-numeric date (`year = {Winter/Spring 2001}`) that Typst's
  bibliography loader rejects — and rejects the *whole file* over, not
  just that one entry, so every citation in the document failed as
  "label does not exist" with no indication the bibliography was the
  actual problem. Zerkalo now reads the file the same lenient way its own
  citation panel already does, corrects just the unparseable date field to
  a plain year (or clears it, if no year can be found in the text at
  all), and compiles against that corrected copy — leaving every other
  byte of the file, and every other entry, untouched.
- **When a bibliography genuinely can't be read, the error now says so
  plainly** — "Your bibliography file has an entry Zerkalo's compiler
  can't read," naming the likely cause and pointing at the exact file and
  line — instead of a wall of misleading "label does not exist" errors,
  one per citation, that never mentioned the bibliography at all.

### Fixed

- **A bibliography path outside the project (a Kartoteka vault, or any
  external `.bib`/`.yaml` file) only worked if it was also reflected in
  Settings.** A `#bibliography(...)` line typed or pasted directly into a
  document — nothing keeps that in sync with `Config::bib_path` — never
  got the sandbox-widening fix from the previous release, since that fix
  only looked at the configured Settings value. The compiler now also
  scans the document's own bibliography call directly, so this works
  regardless of how the path got there.
- **Clicking a format bar button (Bold, a heading, Insert Table…) moved
  the keyboard focus off the document.** The next keystroke went nowhere
  until you clicked back into the text. Every format bar control is now
  marked non-focusable, matching how the bar is actually used — apply a
  quick action and keep typing, the same as Ctrl+B never left the
  document either.
- **Clicking on error-underlined text placed the cursor... nowhere.**
  Hovering an error shows an inline popup explaining it; clicking the
  underlined text itself — the natural way to go fix it — was consumed
  by dismissing that popup instead of also placing the cursor, needing a
  second click. Now behaves like the app's other inline popups (the
  citation and completion suggestions): the same click dismisses the
  popup and reaches the text underneath.

---

## [0.24.0] "Second Reading" — 2026-08-18 — Comments, suggested edits, and a Word-migrant usability pass

A 4-way UX audit found 32 issues that trip up someone coming from Word who's
never used Typst, git, or a markup language. All 32 are fixed — see
`UX-AUDIT-PLAN.md` for the full list, and a future "merge History and
Snapshots into one Versions system" project noted at the bottom of it.

### Added

- **Search and install packages from Typst Universe, right from the
  Packages panel.** Previously it only listed packages already downloaded
  to the local cache; it now shows the full public package index too, with
  a description for each and a one-click Install.
- **The Outline panel has a manuscript-wide view.** A folder toggle rolls
  up headings and word counts across every file reachable from the
  project's root, not just the one open in the current tab — useful for
  theses and other multi-file projects where the total matters, not just
  one chapter's.
- **Reference Manager and Dependency Graph are reachable now.** Both
  existed and worked internally but had no way to be opened; they're now
  in the hamburger menu ("Reference Manager…", "Dependency Graph…").
- **A Zotero (or Mendeley, or any other reference manager) library now
  says explicitly that it's supported.** Exporting as BibTeX and using
  "Choose Bibliography File" already worked, but nothing said so —
  Settings, the Citations panel, and the README now mention it by name.
- **A Math tab in the Symbol Insert panel.** Common operators, relations,
  calculus notation, set theory, logic, arrows, and number sets (∑, ∫, ≤,
  ∈, →, ℝ, and more) — one click inserts the symbol, which Typst renders
  correctly inside `$...$` without any special syntax.
- **Insert Table (☰ → Insert Table).** Set row/column count, per-cell text,
  per-column alignment, an optional header row, and per-cell colspan/
  rowspan, then generate a complete `#table(...)` block at the cursor —
  no more hand-writing table markup for anything beyond the simplest case.
- **A Comments panel in the sidebar.** Threaded, resolvable comments
  anchored to a line — not written into the Typst source, so a comment can
  never break compilation or leak into an export. Anchors survive edits
  elsewhere in the document by re-locating against the commented line's
  actual text, not just its line number, so inserting a paragraph above a
  comment doesn't leave it pointing at the wrong place.
- **Importing a `.docx` with Word's track changes turns them into
  reviewable suggestions**, not silently-accepted or silently-dropped
  text. Each `<w:ins>`/`<w:del>` run becomes a pending entry in the
  Comments panel with Accept/Reject buttons — both the proposed addition
  and the proposed removal are inlined into the imported document so
  you're reviewing them in context, the way Word's own track changes read.
  Accepting a deletion (or rejecting an insertion) removes that exact text
  from the document; the opposite choice just marks it resolved. DOCX only
  for now — ODT's equivalent (`<text:change>`) and re-exporting unresolved
  suggestions as track changes are follow-ups, not this pass.

### Changed

- **Import is no longer hidden behind "Experimental mode."** It's a normal,
  always-available feature now (Ctrl+Shift+I, or the Library window's
  Import button, as before) — not a developer-only toggle.
- **Restoring a snapshot now asks first.** Previously it replaced the
  editor's contents immediately; it now confirms, since unsaved changes
  since your last save would otherwise be lost with no way back.
- **Sync, when no backup location is set up yet, opens the full Setup
  Wizard** (GitHub sign-in or a folder backup) instead of a bare "paste a
  git address" dialog with no sign-in path.
- **History panel and command palette no longer say "git" or "commit."**
  Wording now matches the rest of the app ("earlier versions," "save a
  version"), and the History panel's diff view is now the same clean
  `+`/`-` view Snapshots already used, instead of raw unified-diff hunk
  markers.
- **The citation panel can create a new bibliography.** Previously, adding
  a citation source required a `.bib` file to already exist, with nothing
  in the app able to create one — a dead end for a first bibliography.
  A new + button in the Citations panel (and a matching option in the
  reference manager) starts one.
- **The file tree explains itself.** "Set as Root File," "Insert
  #include," and "Insert #import" now have tooltips, and the file that
  actually gets compiled is marked in bold with a small "root" badge, so
  a misclick doesn't silently redirect the whole project.
- **The package browser's empty state no longer points at a terminal.**
  It used to tell you to use "the typst CLI" or copy files into a hidden
  folder by hand; packages actually just download automatically.
- **The welcome window doesn't open with raw Typst syntax.** The
  first-run list is split into "get writing now" and "when you're ready,"
  and "Get Started" now leads straight into creating your first document
  instead of just closing the window.
- **Help (Ctrl+?) opens on Overview, not the raw-syntax Cheatsheet.** The
  F1 "what does this do" overlay now also covers the Library window's
  Project/Category/Tag/Archive/Trash sidebar, which had none before.
- **A one-time banner explains the source/preview split** the first time
  you open a document — what you type is plain text with light markup;
  the preview pane shows the real formatting.
- **Exporting to DOCX, HTML, ODT, LaTeX, or EPUB checks upfront whether
  pandoc is available**, instead of only failing (with a terminal-style
  log) after you've already chosen a format and clicked Export.
- **Turning Simple Mode off explains itself inline**, not just in a
  tooltip, the first time it shows you the document's technical setup.
- **The bibliography entry-type dropdown uses plain labels** ("Conference
  Paper," "PhD Thesis") instead of raw BibTeX vocabulary
  ("inproceedings," "phdthesis").
- **GitHub sign-in failures are translated to plain language**, matching
  the rest of the setup flow, instead of showing a raw network error.
- **Template package descriptions lead with plain English**; the
  underlying Typst syntax for each one is now a tooltip instead of
  always-visible text.
- **"Remove from Library" now confirms first**, and says plainly that it
  doesn't touch the file on disk — only "Move to Trash" does.
- **The "What's New" dialog reads like release notes**, not a changelog
  dump of every fix and internal change.

### Fixed

- Print dialog's sheet-count summary no longer says "1 page on 1 sheets."
- The outline panel's empty state points at the H1/H2/H3 toolbar buttons
  instead of Typst's `=` heading syntax.
- A few remaining error-panel advice lines, and the package browser's
  import-insert tooltip, gloss the Typst terms they use on first mention.
- The font manager's warnings pointed at "Setup & Onboarding → Default
  Fonts," a menu path that no longer exists — now says Settings → Editor
  → Document Fonts.
- The dependency graph's empty state no longer says "imports."
- The Skrizhal CV Elements field explains that Skrizhal is a separate app.
- **The Packages panel wasn't actually visible anywhere in the app** —
  built and wired, but never attached to the sidebar. It now appears
  alongside Outline and Citations.
- **A package the compiler had already downloaded was never shown as
  installed**, because the panel was checking a different folder than the
  one packages actually download into.
- **Opening a document from outside Zerkalo — a terminal (`zerkalo file.typ`)
  or a file manager — on a first launch opened no window at all.** Only
  already-running instances handled being handed a file; a fresh launch
  with one now works the same way.
- **The outline panel's per-section word counts were badly inflated** for
  any section with no heading after it — `#pagebreak()`, comments, and
  other Typst code between the last heading and the end of the file were
  counted as prose words. A fresh document's Introduction (3 real words)
  read as 24.
- **Pointing the bibliography at a Kartoteka vault never actually worked
  at compile time**, even though the Citations panel and `@`-autocomplete
  worked fine — citing anything produced "label does not exist," not a
  clear bibliography error. Two compounding bugs: the document's
  `#bibliography(...)` call named the bare vault folder instead of its
  `library.yml` (Typst reads a bibliography file, not a directory), and —
  more fundamentally — any `bib_path` outside the project directory was
  unreachable at all, since Typst treats an absolute path as rooted at the
  project, not the real filesystem. Compiling, printing, and exporting now
  widen the sandbox to reach a configured bibliography wherever it lives,
  and a vault path resolves to its `library.yml` automatically. A document
  created before this fix needs Update Template Settings → Apply once to
  pick up the corrected bibliography line.
- **Update Template Settings → Apply didn't pick up a project-level
  bibliography path** (`.zerkalo/config.toml`'s `bib_path`, how a vault
  set up per-project is normally configured) — only the app-wide Settings
  one, so opening the dialog on such a document showed no bibliography
  configured at all, and Apply would have written the line as commented
  out. It now resolves the same project-then-global fallback used
  everywhere else.

### Changed

- **The sidebar's Outline, Citations, Packages, and Comments sections can
  be resized against each other**, not just against the editor — drag the
  divider between any two to give one more room. Positions persist between
  launches, like the rest of the app's paned layout.

---

## [0.23.0] "Open Shelf" — 2026-08-14 — Kartoteka vault as a live bibliography source

### Added

- **Point the bibliography at a Kartoteka vault folder, not just a `.bib`/`.yaml` file.**
  Settings → Bibliography now has a second browse button for choosing a vault directory
  directly. Entries load through `fond-bib` (the same crate Kartoteka itself is built on)
  and refresh live via `fond-vault`'s filesystem watch the moment something changes in the
  vault — add or edit an entry in Kartoteka and it shows up in the `@`-autocomplete popup,
  the citation sidebar, and the reference manager within about a second, no restart needed.
  Plain `.bib`/`.yaml` files keep working exactly as before, unaffected.
- **The citation sidebar's own quick-access button can now pick a Kartoteka vault folder
  too**, not just Settings — a new folder icon sits beside the existing file-picker button.
  A new **"K" button** next to it launches Kartoteka directly (or focuses it, if already
  running).
- **File History…**, in the hamburger menu (next to Browse Snapshots) and the Ctrl+K
  palette, shows a document's git commit history and diffs without leaving the app.

### Changed

- **The hamburger menu is down to 20 rows in five clusters** — New & Open,
  Current Document, Save & Versions, Export & Print, App, Help — from 26 rows
  in seven. Four rows that were one-off or rarely-touched configuration
  moved into Settings instead, which is where people already look for that
  kind of thing: **Document Fonts…** is now a "Manage…" button beside
  Settings' existing font pickers; **Set Up Zerkalo…** is a "Run…" button in
  a new Setup group; **Backup Locations…** is a "Manage…" button in Backup &
  Sync; **Tools…** is embedded directly as its own group, still live-checking
  installed tools when the window regains focus. (Separately: a first pass at
  labelling each remaining hamburger cluster made the menu button stop
  opening the popover at all in real use — reverted to plain separators for
  now, worth revisiting once the cause is found.)
- **Settings dialog cleaned up for plain language.** "Debounce" is now
  "Compile delay"; "GitHub Sync" is now "Backup & Sync"; the Keyboard
  Shortcuts row no longer shows a raw file path as its description (the path
  moved to a tooltip); the "Extras" tab — which actually held Bibliography,
  CV Elements, and Spell Check — is now "References & Spelling". The
  Autocorrect toggle used to appear twice (hamburger menu and Settings,
  wired to the same setting); Settings' copy is gone, the hamburger's quick
  toggle is the one control now, matching how the GOST font toggle already
  worked.

### Fixed

- **Screen readers couldn't tell many icon-only buttons apart.** Folder/file browse
  buttons, the CV-mode switch, per-tag edit and delete buttons, and a few others had no
  accessible name, so a screen reader announced all of them as just "button". They're
  labelled now, across the Settings, Template, and Document Library dialogs.

### Internal

- **Clicking to jump from the preview to a line or word no longer blocks the interface**
  while `pdftotext` runs (which can mean a full document recompile if the cached PDF is
  missing). It now runs on a background thread, the same pattern already used elsewhere
  in the app.
- **`template_dialog.rs`, the largest file in the codebase at 7,585 lines, is now a
  five-file module** — `generate.rs` (the Typst document generators), `parsing.rs`
  (reading settings back out of a document), `sidecar.rs` (settings persistence),
  `util.rs`, and a much smaller `mod.rs`. No behaviour changed; full account in
  `HEALTH-PLAN.md`.

---

## [0.22.0] "Steady Hand" — Backups that happen without being asked

### Added

- **Error and notice dialogs now have a Copy button** next to OK, so a raw error message —
  a git failure, an export failure, anything shown in one of these boxes — can be pasted
  into a bug report or a chat instead of retyped by hand from a screenshot. `AdwMessageDialog`'s
  body text isn't selectable, so without this there was no way to get the text out at all.
- **Backups now happen on their own.** Once a backup location is set up, Zerkalo saves and
  sends a version automatically every so often while you write, and once more on the way
  out if anything's still unsent — so backing up no longer depends on remembering the sync
  button. It's quiet by design: failures show as a small toast rather than a popup, so an
  offline moment doesn't interrupt you, and it never blocks quitting for more than a few
  seconds.

### Changed

- **Plain language throughout setup, sync, and backup screens.** "Repository," "remote,"
  "commit," and "clone" — terms that meant nothing to a non-technical user — are now
  described in terms of what they do ("online copy," "backup location," "save a version").
  Covers the setup wizard's existing-copy path, the fallback sync dialog, the backup
  locations manager, header tooltips, the command palette, and sync failure/conflict
  messages.
- **The Help window's tabs are now a proper libadwaita view switcher** (matching Settings)
  instead of old-style GTK notebook tabs, with an icon per tab and more breathing room
  around headings and code blocks.
- **Help/FAQ/Cheatsheet formatting redone for clarity.** A first pass added a colored band
  behind section headings and a grey box around code — it read as clunky and more technical,
  not less, so it's gone: hierarchy now comes from weight, scale, and whitespace alone, with
  no color anywhere in the panel. (A follow-up attempt to also render the Cheatsheet's markup
  examples with real bold/italic/heading formatting didn't work reliably — reverted; the
  syntax reference stays as plain code for now.)

### Fixed

- **Sync could fail outright if the system's git was configured to sign commits.** Zerkalo's
  auto-backup and manual Sync both run `git commit` in the background, with no terminal
  attached — if `commit.gpgsign` is on, git tries to launch an interactive prompt to unlock
  the signing key, which can't work with no terminal to prompt on, and the whole sync failed
  with a raw gpg/pinentry error ("Inappropriate ioctl for device"). Zerkalo's own commits now
  explicitly skip signing; this doesn't touch the signing setting for anything else on the
  system, including commits made by hand.
- **The in-app changelog window only ever showed the first line of every bullet.** Every
  entry in `CHANGELOG.md` is hand-wrapped across several lines, but the window's parser only
  recognised a line starting with `## [`, `### `, or `- ` — every wrapped continuation line
  matched none of those and was silently dropped, so each bullet read as a bold fragment
  cut off mid-sentence. Continuation lines are now folded back into the bullet they belong
  to before it's rendered.
- **Section headers in the changelog window sat almost flush against the text below them.**
  10px above, 2px below — now 8px below, closer to matching.
- **Typst keywords lit up red inside ordinary prose.** The syntax highlighter matched bare
  words like `in`, `else`, `for`, `if`, `set` and `while` anywhere in the document, including
  plain writing with no code in sight. It turned out to not even help real code: `#if`,
  `#for`, `#let` and the rest were already being caught by the function-call rule, which
  starts matching one character earlier at the `#` and always wins — so the keyword rule
  never highlighted actual Typst code, only English words that happened to match. Removed.
- **The flatpak build only ever shipped a scalable SVG icon.** `install.sh`, the non-flatpak
  path, has long rasterised the same icon to PNG at 16–256px with `rsvg-convert`, because a
  launcher that doesn't invoke an SVG loader shows a blank or generic icon for an SVG-only
  app. The flatpak manifest never did the same, so the app icon showed inconsistently for
  flatpak installs depending on the launcher. It now rasterises the same sizes at build time.
- **The "Document body" and "Chapters" markers read as a bare warning with no explanation.**
  "DO NOT DELETE or Zerkalo template system will break" didn't say what shouldn't be
  deleted — the marker line itself, not the writing below it. Reworded to say so plainly.

---

## [0.21.0] "New Ground" — Nothing to install, nothing to type, and a window that explains itself

### Added

- **Save your own templates.** Set the template dialog up how you want it, press the save
  button beside "Your Templates", and give it a name — it joins the gallery under the
  built-in presets, previews like them, and starts a document exactly the same way next
  time. The title, date, abstract and keywords are deliberately left out, so a saved
  template can't stamp one document's front matter onto the next; your name, affiliation
  and the CV contact rows are kept, since a personal template is precisely where those
  belong. One file per template in `~/.local/share/zerkalo/templates/`, and a corrupt or
  hand-edited one is skipped rather than taking the gallery down with it.

- **Setting up is three screens with one decision each.** It was one long page of five
  sections, each with its own Apply button — seven separate actions in an order nothing
  announced, the first of which asked for a git name and email. Now: what this is for, sign in,
  confirm a name, done. Everything behind that last button — making the folder a repository,
  creating the repository on GitHub, linking it, the first save and upload — runs on its own
  with each step ticked off as it finishes, and any failure says which step and what to do.
- **Signing in supplies your name and email, so you're never asked for them.** They come from
  the GitHub account, using the address GitHub guarantees will attribute your work to you —
  not the public email field, which is empty for anyone with email privacy on and silently
  attributes every version to nobody. A typo here used to be permanent and invisible.
- **git is bundled.** The GNOME runtime it's built on has none, so the flatpak — the main way
  Zerkalo is installed — used to reach the host's git, meaning "install git in a terminal" was
  a prerequisite for saving your work. Nothing needs installing now.
- **No account needed.** The same screen offers backing up to a folder or drive — a synced
  Nextcloud or pCloud folder, a USB stick — or pasting the address of a repository you already
  have. Declining entirely is a plain option, and once declined you aren't asked again.
- **The repository is named after your work, not the program** — the work folder's name with
  `-docs` after it, so the default folder gives `zerkalo-docs`. Folder names that GitHub would
  reject (spaces, brackets) are converted rather than sent and refused.
- **A Tools window** (☰ → Tools) lists what's bundled and what's optional, replacing the last
  step of setup.

- **F1 labels everything on screen.** Press it and each panel and control gets a bubble saying
  what it's for, drawn over the running window rather than replacing it — the program stays
  visible underneath, because the point is to explain the thing you are looking at while you
  look at it. Bubbles are tied to real widgets, so hiding a panel or resizing the window moves
  them with it, and anything not on screen simply isn't labelled. Escape, another F1, or a
  click anywhere puts them away. Rebindable as `help_overlay` in `keybindings.toml`.

### Changed

- **Zerkalo no longer opens with a modal alert listing `sudo` commands.** That was the first
  thing a new user saw, about tools that are now bundled anyway. Missing optional tools are
  logged and shown in Tools; only a missing git — which in the flatpak cannot happen —
  still says anything, as a dismissible message.
- **Document fonts moved to Settings → Editor.** They were a step in setup, putting a font
  choice between a first-time user and getting started, for a setting whose defaults are
  already right nearly always.

### Fixed

- **The first upload to a brand-new repository goes through.** Sync pulls before it pushes,
  and on a repository that has no commits yet that pull fails — there is no branch there to
  pull from. Zerkalo treated any failed pull as an interrupted rebase, tried to abort a rebase
  that had never started, and reported the resulting "no rebase in progress" as a warning that
  the repository might be mid-rebase — then skipped the push, so the setup that had just
  finished successfully ended with nothing uploaded. A rebase is now only aborted when one is
  genuinely in progress, and a pull that fails purely because the remote branch doesn't exist
  yet carries on to the push that creates it.
- **"Double" line spacing is now actually double.** Typst's `leading` is the gap between
  lines, not a multiplier, so the old values had to be measured rather than assumed: Double
  was rendering at about 1.4× single spacing and "1.5 Lines" at about 1.2×. Every style
  Zerkalo offers — APA, MLA, Chicago, Turabian — requires true double spacing for
  submission, so documents set to it were out of spec. Documents written with the old
  values still open on the right setting instead of silently reverting to single.
- **Paragraphs are marked once, not twice.** Generated documents set a first-line indent
  *and* a fixed 1.2 em gap between paragraphs; academic manuscript style uses the indent
  alone, and on a double-spaced document the extra gap also broke the even line grid.
- **MLA documents keep their paragraph indents.** The MLA heading block turned off
  first-line indentation for the whole document rather than for itself — leaving the one
  style that most insists on indented paragraphs as the only one generated without them.
- **APA 7th no longer prints "Running head:"**, a label the 7th edition removed.
- **Executive paper size produced a document that wouldn't compile at all** — Typst calls
  it `us-executive`, and the template wrote `executive`.
- **An abstract fits on small paper.** It was inset a fixed inch on each side regardless of
  page size, which on A5 with wide margins left a column a few characters wide.
- **Changing the document font or size no longer rewrites the whole document.** The two
  pickers in the format bar used to regenerate the entire preamble from the settings file
  saved beside the document — so on a document without one (copied without its
  `.zerkalo.toml`, written before those existed, or corrupt) picking a font silently reset
  paper size, margins, citation style, title page and metadata to defaults. On a `.typ` file
  Zerkalo didn't create, it replaced the whole file with a starter template, with no
  confirmation and no backup. Both now edit only the one line that holds the value, and say
  so plainly when a document has no Zerkalo template block to edit.
- **Update Template Settings reads the document, not just its settings file.** Font, size,
  paper, margins, line spacing, page numbers, running header, packages, languages and heading
  numbering are all read back from the document itself, so settings you changed by hand, or
  that were never recorded, survive pressing Apply. Font size in particular had no reader at
  all: re-opening the dialog on a 14 pt document and applying reset it to 12 pt.
- **Every Apply takes a snapshot first**, so a template change that regenerates a title page
  you'd customised can be recovered from Browse Snapshots…. Applying to a document with no
  body marker — the case that replaces the whole file — also saves a `.typ.bak` next to it,
  and the confirmation says so instead of telling you to make your own backup.
- **Settings that can't be applied say so.** Applying a non-CV template to a CV was refused
  silently, which read as a dead Apply button.
- **Documents are written atomically.** Template writes went through a truncate-then-fill
  that could leave a `.typ` empty or half-written if Zerkalo died mid-save; they now write a
  temporary file and rename it into place. A document that can't be created — read-only
  folder, full disk — reports the error instead of closing the dialog as if it had worked.
- **The format bar shows the current document's font and size.** It kept the previous tab's
  values after switching tabs, and updated itself even when the change hadn't been applied.
- **A new repository starts on `main`.** Setup used to leave the branch to git's own default,
  which on many systems is `master` — so the first push created a second, unrelated branch
  next to the `main` GitHub had made.

### Import

- **Word, OpenDocument and Markdown files are converted by Zerkalo itself, with nothing to
  install.** These three formats are a ZIP of XML, a ZIP of XML, and text — so they no longer
  go through pandoc, which in the flatpak means a tool that has to be installed outside the
  sandbox and which most people won't have. LaTeX, EPUB, RTF and HTML still hand off to pandoc.
  Headings, bold and italic, lists (including nested ones), tables, links, block quotes, code
  blocks and embedded images all convert; images travel with the document.
  "Paste as Document" reads its clipboard text the same way, so it too needs no pandoc.
- **Anything a conversion couldn't carry across is said out loud** in the preview rather than
  quietly dropped — raw HTML in Markdown, and Word citations that come from a reference manager
  and can't be read at all.
- **Importing no longer writes into the folder your source file lives in.** The conversion ran
  with its output aimed straight at that folder, so the `.typ` and an extracted-images folder
  appeared beside your original *before* the preview asked whether you wanted them. Conversion
  now happens in a private working folder and nothing lands anywhere else until you press
  Import. Three consequences: importing from a read-only or shared location works instead of
  failing outright; cancelling an import no longer leaves a half-converted file behind; and
  closing the preview window with its close button cleans up, where before only the Discard
  button did.
- **Extracted images resolve.** With conversion moved out of the source folder, pandoc writes
  absolute image paths — and Typst reads a `/`-rooted path as relative to the project, not the
  filesystem, so those never load. They're rewritten to sit beside the document.
- **A large or noisy import can no longer hang.** Both output streams were captured and left
  unread until the conversion finished, so a document producing more warnings than a pipe holds
  would block forever with an "Importing…" toast and no way out. Streams are now drained as
  they're written. "Paste as Document" had a worse form of this — it fed the text in on the
  interface thread, so a large paste could freeze the whole window; it no longer runs a
  process at all.
- **Missing pandoc is detected before the conversion starts, and says how to fix it.** The only
  check was whether the process could be launched, which inside the flatpak tests
  `flatpak-spawn` rather than pandoc — so for the app's main distribution a missing pandoc
  produced a raw shell error. The instructions now also say that pandoc goes on your computer,
  not into Zerkalo, which is what running it outside the sandbox requires.
- **Too old a pandoc is reported up front**, by version, rather than surfacing mid-conversion
  as "unknown writer".
- **A destination that can't be written to is reported.** Both the single-file and folder
  imports discarded the result of writing the file, so an unwritable destination looked exactly
  like a successful import — in a batch it was even counted as one.
- **Import failures are explained in plain language** — the wrong format for the file,
  permission problems, and pandoc's own words when there's nothing better to say.
- **Working folders left behind by a crash are cleared out at startup.**

---

## [0.20.0] "Plain Sight" — A printer that prints, a window that reads as one thing, and errors that say what and where

### Added
- **A print system worth the name.** Ctrl+P opens a sheet showing what will actually be printed — the document, its page count, its real paper size — then hands off to the system dialog with everything already set. Page ranges are in the document's *own* numbering, so typing `12` gets you the page with 12 printed on it however the document numbers itself. Two or four pages a sheet and fold-and-staple booklets are imposed on the PDF itself, so ordering works on every printer and the output stays vector. Copies, two-sided, colour and layout are remembered between runs, with a proof, a finished copy and a booklet offered as starting points. "Print PDF" used to compile a file into a cache folder and open it in another application; it now goes to the printer.
- **Typst packages download on first use.** `#import "@preview/…"` previously only worked if the package happened to already be cached, and failed naming an internal path if not.
- **Typst warnings reach the error panel.** The compiler had been returning them all along and Zerkalo discarded every one.
- **A shared stylesheet across the whole suite**, so Zerkalo, Rubric and the rest describe a section, a row and a surface the same way from one file.
- **A save button in the header**, and Print reachable from the header and the command palette.

### Changed
- **Error messages are written in plain language.** The compiler's wording used to come first, with an explanation bolted underneath, so you had to get past "unknown variable: my-helper" before reaching anything you could act on. Now the plain sentence *is* the message — *Zerkalo doesn't know what "my-helper" means* — followed by what to do about it, and Typst's own suggestion where it has one. The exact compiler text stays under "Technical detail", and is what the copy button puts on the clipboard.
- **The window reads as one thing.** The header is down from twelve controls to four and the preview bar from ten to five; what reports a mode moved to the status bar, compile controls moved beside the editor they compile. Every window and dialog — Library, Settings, Help, Export, Font Management, the wizards — now sits on the same surface as the main window instead of taking whatever the toolkit gave it. Sidebar panels announce themselves with a dot and small capitals, their rows grouped into cards, and the header bar, status bar, sidebar and preview each sit on their own surface rather than one undifferentiated sheet.
- **The Library joins that design**, with single-line document cards, per-category colour cues, and tags set quietly after the title.
- **Icons are drawn from Adwaita whatever the desktop uses.** Under KDE they had been coming from Breeze — the right names, a different family from the interface around them. Colour scheme, accent and font still follow the system.
- **The menu is regrouped and says what it means.** Import sits with New and Open; Writing Stats leaves the settings block; menu shortcut labels come from your keybindings rather than being hardcoded; Keyboard Shortcuts and What's New are reachable from it at all; About is a proper about window; Ctrl+, opens Settings.
- **The preview canvas follows the colour scheme** instead of being a fixed light grey slab under a dark window.

### Removed
- **The notes panel and the Plan panel**, and the right-hand sidebar they were the last occupants of.

### Fixed
- **Compile errors point at the line they're actually on.** Every error and warning reported line 1, whatever had gone wrong and wherever it was — so the source line quoted beside each one was always the first line of the document. Typst attaches two kinds of source position to a diagnostic and Zerkalo decoded only the kind that almost never occurs, so no error ever carried a location at all. Errors inside an included file now name that file, clicking one jumps to the right place when the root file lives in a subfolder, and the line quoted is the one that was compiled rather than the one last saved to disk.
- **Memory grew for the whole time Zerkalo was open** — roughly 24 MB per thousand compiles of a three-line document, and far more for a real one.
- **Zerkalo wrote your document to disk every 30 seconds whether you asked or not**, which also meant crash recovery could never trigger. Saving is now crash-safe, going through the same write-then-rename path settings always used.
- **Settings changed in one dialog were silently reverted by another**, and a single bad line in `config.toml` discarded every setting and then overwrote the original.
- **Typing stalled on every word boundary with autocorrect on**, and lagged badly on long documents — four separate pieces of work were running far more often than they needed to.
- **Settings that did nothing now do something:** the Output folder was never read, and the Word count goal was saved and never applied.
- **Nine of the seventeen command-palette entries had no handler at all** and silently did nothing.
- **Update Template Settings behaved differently from the menu and the header**, the header route losing your locked author, affiliation and bibliography.
- **Closing Settings with Escape or the close button** left a previewed theme and font applied over settings that were never saved, and mistyped paths were accepted without a word.
- **Printing a CV produced nothing at all**, printing used the last saved version rather than what was on screen, failures were discarded silently, and the dialog opened on the desktop's default paper whatever size the document was.
- **The preview redrew every page on every frame**, and every compile PNG-encoded each page only to decode it straight back.
- **Every category in the library sidebar was the same blue.**
- **Choosing a spelling suggestion threw the editor to the top of the document.**

### Internal
- **The screenshot script can see your installed fonts.** It redirects `XDG_DATA_HOME` for isolation, which is also where fontconfig looks for user fonts — so the demo document was captured with substitutes for EB Garamond and Goudy Initialen. Harmless while warnings were being discarded; the moment they reached the panel it put three spurious font warnings across the release screenshot.
- **The suite goes from 269 tests to 385**, and the two largest files were broken up: the main window's constructor from 4,299 lines to roughly 2,000 across twelve files, and the template dialog's from 1,247 to 229.

---

## [0.20.0-dev13] — Errors that tell you where, and what to do

### Fixed

- **Compile errors point at the line they're actually on.** Every error and warning in
  Zerkalo reported line 1, whatever had gone wrong and wherever it was. Typst attaches two
  different kinds of source position to a diagnostic, and Zerkalo only decoded the kind that
  almost never occurs — so no error ever carried a location at all, and the panel's fallback
  put them all at the top of the file. This also means the source line quoted beside each
  error was, until now, always the first line of the document.
- **Errors in an included or imported file name that file**, instead of being attributed to
  the document you happen to have open.
- **Clicking an error jumps to the right file** when the root file lives in a subfolder. The
  location was resolved against the project folder while the compiler had reported it relative
  to the root file's own folder, so the two disagreed and the jump went nowhere.
- **Typst's own suggestions are shown.** Diagnostics often carry a hint — frequently the most
  useful sentence available, e.g. that `my-helper` was read as `my - helper` — and the parser
  recognised no such line, so every one was silently discarded.
- **The source line shown beside an error is the one that was compiled.** It was read from the
  file on disk while compiling runs against the unsaved buffer, so with unsaved edits the panel
  quoted a line the compiler never saw.
- **A folder name containing a colon no longer truncates the path** in a reported location.

### Changed

- **Error messages are written in plain language.** The compiler's wording used to come first,
  with an explanation bolted underneath, so you had to get past "unknown variable: my-helper"
  before reaching anything you could act on. Now the plain sentence *is* the message —
  "Zerkalo doesn't know what "my-helper" means" — followed by what to do about it. The exact
  compiler text stays available under "Technical detail", and is what the copy button puts on
  the clipboard, so it can still be searched for or pasted into a forum.
- **Messages name the thing that's wrong** where Typst tells us what it is: the missing file,
  the unrecognised option, the label nothing matches.
- **Warnings from the language server read the same as warnings from the compiler**, rather
  than being phrased differently depending on which one noticed the problem.

---

## [0.20.0-dev12] — The menu means what it says

### Fixed — menu and settings audit

- **The Output folder setting works.** Setting it saved to config and nothing ever read it;
  PDFs went on landing in the temporary folder. A per-project output folder still wins.
- **The Word count goal setting works.** It was saved but never applied — the only way to get
  the status-bar progress ring was a `// @zerkalo-goal:` comment in the document. The setting
  now applies immediately and acts as the fallback for documents without their own goal.
- **Every command in the palette does something.** Nine of the seventeen — New File, Open File,
  Export, Git Sync, Settings, Toggle Preview, Toggle Sidebar, New from Template and Focus Mode —
  had no handler and silently did nothing; Project Outline was a deliberate no-op. Each now runs
  the same code its menu row runs, so the two can't drift apart again.
- **The GOST Type B font toggle is remembered** between launches like every other toggle in the
  menu, and says so when the font isn't installed rather than appearing to do nothing.
- **Update Template Settings behaves the same from the menu and the header.** They were two
  copies of the same 110 lines and had drifted: the header button ignored the saved advanced-panel
  state, never passed the bibliography, and dropped the locked author and affiliation.
- **Menu rows that need an open document are greyed out** instead of being clickable and doing
  nothing — Update Template Settings, Repair Template Markers, Save, Save As, Browse Snapshots
  and Export for Web.
- **Abandoning Settings no longer leaves its live preview applied.** Closing the window with
  Escape, Alt+F4 or the close button kept the previewed theme, font and contrast on screen over
  an unchanged config; only the Cancel button reverted.
- **Paths in Settings are checked when you save.** A mistyped folder or a missing bib, CSL or
  Skrizhal file was accepted silently and only surfaced later as work going nowhere. Missing
  folders are offered for creation; missing files are reported.
- **Experimental mode actually gates the experiment.** Ctrl+Shift+I opened the hidden Import
  dialog and Ctrl+Shift+V ran Paste as Document regardless of the setting.
- **Changing the CV elements file takes effect immediately** instead of at the next launch, and
  the restart notice now also covers the output folder, not just the work folder.

### Changed

- **The hamburger is regrouped.** Import moves up beside New and Open — bringing a document in
  belongs with creating and opening one, not with exporting. Writing Stats leaves the settings
  block, being a report rather than a setting. The GOST and Autocorrect toggles are fenced with
  separators and set in Title Case so they stop reading as stray rows.
- **Menu shortcut labels come from your keybindings**, so rebinding in `keybindings.toml`
  relabels the menu instead of leaving it advertising the old key.
- **Keyboard Shortcuts is in the menu.** The window that lists your actual bindings was only
  reachable by pressing Ctrl+Shift+H, which you had to already know.
- **What's New is in the menu**, so the release notes are reachable after the upgrade that
  showed them.
- **About is a proper about window** — clickable repository and issue links, the licence, and
  the release name.
- **Settings uses the platform's page switcher** rather than plain notebook tabs, gains a
  Keyboard Shortcuts row pointing at `keybindings.toml`, has Ctrl+, as its shortcut, and greys
  out Simultaneous imports until experimental mode is on.
- **"Font Management…" is now "Document Fonts…"**, with tooltips distinguishing it from the
  editor font in Settings.
- **Every confirmation and notice in the app is drawn the same way.** Delete, Move to Trash,
  Restore Snapshot, unsaved-changes and the rest came from two different toolkits, so dialogs
  that ought to look like siblings didn't — most visibly on the destructive ones, where looking
  trustworthy matters most. Destructive buttons are now marked as such throughout, and the two
  separate copies of "Move to trash?" are one.

---

## [0.20.0-dev11] — The Library joins the design; the outline takes you there

### Changed

- **The Library is drawn in the suite's shared design.** Documents are single-line cards
  grouped under dotted small-caps headings — Pinned first, then Documents — each carrying one
  coloured cue for its category, its tags set quietly after the title, and the date and word
  count aligned right. The sidebar, list, and status bar sit on the same surfaces as every
  other window, and the header keeps one bordered control.
- **A tag's dot in the sidebar is its own colour**, not a red-to-blue ramp by how often it was
  used. The colour a tag was given is the only thing it should signal.
- **All Documents and Untagged have their own icons.** All Documents shared the recent-files
  icon with Recently Opened, and Untagged wore a close button's ×.

### Fixed

- **Clicking a heading in the outline moves the editor to it.** The jump was only wired to row
  activation, which a single click does not always raise, and it scrolled through a call that
  silently does nothing before the view has measured its lines.

---

## [0.20.0-dev10] — Help back where you can reach it; notes removed

### Changed

- **Help is a button under the preview again**, beside the page and zoom readouts, rather than
  tucked into the overflow with fit-width and open-in-a-window. Reaching a cheatsheet should
  not itself need looking up.
- **Autocorrect moved to the menu**, beside the interface-font switch. It is something you set
  once rather than a state worth a permanent word in the status bar.

### Removed

- **The notes panel is gone**, and with it the right-hand sidebar it was the last occupant of
  and the toggle that opened it — a button that opens an empty column is worse than no button.

---

## [0.20.0-dev9] — Every window and dialog joins the same design

### Changed

- **The header bar of every window and dialog now sits on the same surface as the main
  window's, with a line under it** — the Library, Settings, Help, Export, Font Management, the
  setup wizard, the template dialog and the rest. They were each taking whatever the toolkit
  gave them, so a window opened from Zerkalo did not look like Zerkalo.
- **The changelog window announces Added, Changed and Fixed the way sections are announced
  everywhere else** — a dot, then the name in letterspaced small capitals.
- **The compile-errors list is set like the rest of the suite:** each run of errors is one
  rounded card with hairlines between the rows, and a file name grouping errors beneath it is
  a section header rather than a dim caption.

---

## [0.20.0-dev8] — Two rows off the sidebar; Template joins the header

### Changed

- **Update Template is now simply "Template", in the header bar.** It was a full-width row
  above the sidebar panels — the only thing in that column that was not a panel — and it
  belongs with the other document-level actions.
- **The heading-depth filter is a button in the Outline header** showing the level in force,
  rather than a row of four chips above the outline. The Outline/Symbols switch moved into that
  header too, so the sidebar is now its two panels and nothing else.

---

## [0.20.0-dev7] — A quieter preview bar

### Changed

- **The bar under the preview is down from ten controls to five.** It now reads as where you
  are, how large the page is, and how the last compile went; fit-width, fit-page, the
  cheatsheet and open-in-a-window are behind a single button at its end. It also sits on the
  same surface as the rest of the window's chrome, with a line above it.

### Fixed

- **Refreshing the screenshots failed whenever Zerkalo was already open.** The throwaway copy
  used for capturing handed over to the running one and quietly exited, so nothing was ever
  drawn on the isolated display and the run gave up claiming the app never rendered — while
  opening a stray window in the real instance. It is given its own private session now.

---

## [0.20.0-dev6] — The sidebar gets the suite's cards; the preview canvas follows the theme

### Changed

- **The Outline and Citations lists are set the way the service order is in Rubric:** rows
  grouped into one rounded card with hairlines between them, and a quiet wash marking the
  current row rather than a filled accent bar. Both were loose rows with no grouping and no
  separators.
- **The preview canvas follows the colour scheme.** The ground the pages sit on was a fixed
  light grey, so in a dark window the preview sat on a pale slab. It is resolved as the pane is
  drawn, so switching light and dark is picked up straight away.

---

## [0.20.0-dev5] — A far quieter window: four controls in the header, one line of words below

### Changed

- **The header bar is down from twelve controls to four.** It had six text buttons and six
  icons in no particular grouping. What reports a mode — Simple, focus, Library, notes — now
  sits in the status bar with the other mode words; Git is a word there too, rather than an
  icon; compile mode and compile-now moved next to the editor they compile; and Print is
  reached from the menu, which already had it. The header keeps the sidebar toggle, the
  document title, Save, Preview and the menu.
- **The Outline and Citations panels announce themselves the way the rest of the suite does** —
  a coloured dot, the name in small capitals, and a count beside it.
- **The sidebar and the status bar sit on their own surface**, so the window reads as panels
  rather than as one sheet with lines ruled across it. This did not work in the previous build:
  a surface applied to a container is painted over by the lists and scrollers inside it, which
  is now handled once in the shared stylesheet for every app.

### Removed

- **The Plan panel is gone.** Its toggle is not: it was the only way to open the right-hand
  sidebar, which still holds Notes, so the button became the Notes toggle.

---

## [0.20.0-dev4] — A shared look across the suite, distinct surfaces, and icons that match the interface

### Added

- **Zerkalo now draws on a stylesheet shared across the whole suite.** Rubric, Zerkalo and the
  rest describe a section, a row and a surface the same way, from one file, so a change to the
  look lands everywhere at once instead of drifting app by app.

### Changed

- **The header bar, status bar, sidebar panels and preview each sit on their own surface.**
  Every part of the window used to be the same near-white, so it read as one sheet with lines
  ruled across it.

### Fixed

- **Icons were coming from the desktop's icon theme.** Under KDE that meant Breeze — the right
  names, but drawings from a different family than the interface around them, so "save" was a
  floppy disk rather than a download arrow. They are drawn from Adwaita now whatever the desktop
  uses. Colour scheme, accent colour and font still follow the system.

---

## [0.20.0-dev3] — A print system worth the name, a leak closed, saving you control, and category colours restored

### Fixed
- **Every category in the library sidebar was the same blue.** Categories are meant to take a colour derived from their name until you pick one deliberately, so they stay distinguishable at a glance — but the database gave each one that blue the moment it was created, so the code choosing a per-name colour never ran. Categories you have not coloured yourself now get their own colour again, in the sidebar and on document rows, and existing libraries pick it up on first open. Setting a category on a document no longer quietly locks in whatever colour the dialog happened to be showing; the colour is saved only when you choose one.

### Internal
- **The two largest untested modules now have tests, and the two largest files have been broken up.** The document library, the spell checker's text scanner and the editor's own helpers had no coverage at all between them; the suite goes from 269 tests to 371. The library's trash, restore and permanent-delete paths move real files around and were the most exposed — the case that matters most is restoring a document when something new has since taken its original path, which must land beside the newer file rather than overwrite it.
- **`app_window.rs` and `template_dialog.rs` are no longer single enormous files.** The main window's constructor was 4,299 lines and is now 2,000, split across twelve files by what each part actually does — menus, panels, citations, the file tree, startup. The template dialog's constructor went from 1,247 lines to 229, and its three "read the form" paths, which each cloned 35 widgets and repeated the same 70-line block, now share one. No behaviour was changed; every step was checked against a running build. Full account in `REFACTOR-PLAN.md`.

### Added
- **Typst packages are downloaded when a document first imports one.** `#import "@preview/…"` previously only worked if the package already happened to be in `~/.cache/typst/packages`; otherwise it failed with `file not found` naming an internal cache path. Packages — and their own dependencies — are now fetched on first use, the same way `typst-cli` does it, into the same shared cache. `@local` packages resolve too.
- **Typst warnings now reach the error panel.** The compiler returned them all along and Zerkalo discarded every one, so deprecations and unused imports were invisible even though the panel already knew how to display warnings. A document that compiles cleanly but warns now says so, without the banner or toast reserved for real errors.
- **Ctrl+P opens a print sheet before the printer's own dialog.** It shows what will actually be printed — the document, its page count, its real paper size — and offers the things only Zerkalo can know, then hands off to the system dialog with everything already set. It opens immediately with a spinner rather than making you wait on a toast, and can be abandoned mid-compile.
- **Page ranges in the document's own numbering.** Typst documents routinely disagree with their own page order — roman front matter, `counter(page)` resets, appendices restarting at 1 — and every print dialog counts physical sheets instead. Type `12` and you get the page with 12 printed on it. Where the two differ, the sheet says so; where they agree, it doesn't clutter the dialog saying it.
- **Two and four pages a sheet, and fold-and-staple booklets.** Imposition is done on the PDF itself rather than left to the printer driver, so booklet ordering works on every printer, output stays vector, and the preview shows the real first sheet — for a booklet, the last page sitting next to the first, with the fold marked.
- **Print settings are remembered.** Copies, two-sided, colour and layout persist between runs; the portal keeps nothing of its own, so every print used to start from the desktop defaults. Three starting points are offered above the individual controls — a proof, a finished copy, and a booklet.
- **Print is reachable from the header and the command palette**, not just the hamburger menu and the pop-out preview.
- **A save button in the header**, to the right of the git sync button. Same action as ≡ → Save, snapshot included.

### Changed
- **"Print PDF" is now "Print…", and actually prints.** It used to compile a PDF into `~/.cache/zerkalo/`, open it in whatever application owns PDFs, and leave you to print from there. It now goes to the printer. The compiled PDF is sent as-is, so text prints as vector at the printer's own resolution rather than being flattened to an image. On a desktop with no print portal, Zerkalo falls back to GTK's print dialog with pages rendered one at a time as the printer asks for them.
- **Printing the same document twice no longer compiles it twice.** The compiled document is kept until it's edited, so reopening the print sheet, adjusting a setting, or printing a second copy is immediate instead of costing another full compile. Cancelling mid-compile keeps the result too — the work is already paid for, so the next print gets it for free.

### Fixed
- **Memory grew for the whole time Zerkalo was open.** Typst caches compiled work in a process-wide store that nothing was clearing, so every recompile — and there is one behind every pause in typing — added to it permanently. Measured at roughly 24 MB per thousand compiles of a *three-line* document, and much more for a real one; a long writing session leaked steadily. The cache is now retired on the same cadence `typst-cli` uses, and a test fails if that is ever removed.
- **Zerkalo wrote your document to disk every 30 seconds whether you asked or not.** A timer saved every modified file, cleared its modified marker, and deleted the crash-recovery copy that had just been written — which meant the idle autosave never had anything left to save, and the recovery offer on reopening could never trigger, because the file on disk was always current. The timer is gone. Files change on disk when you save them, and crash recovery works.
- **Saving a document was not crash-safe.** Settings were written atomically but documents were not, so an interruption mid-write could truncate the file being saved. Every document write now goes through the same write-then-rename path, with the data flushed to disk before the rename and the file's permissions preserved.
- **Settings changed in one dialog were silently reverted by another.** The main window kept its own copy of the config while the export dialog, template dialog and setup wizard each re-read, edited and rewrote the file independently — so changing the default fonts through the wizard and then toggling anything in the main window put the fonts back. There is now one live config that every part of the app shares.
- **A single bad line in `config.toml` silently discarded every setting.** An unparseable file fell back to defaults everywhere without a word, and the next save wrote those defaults over the original. The file is now copied to a timestamped backup and the parse error reported, before defaults are used.
- **Typing stalled on every word boundary with autocorrect on.** Each space, full stop, comma, semicolon, colon, `!` and `?` started a `hunspell` process and waited for it to exit on the UI thread. Spell suggestions — autocorrect and both right-click menus — now run on a worker thread; the menu opens straight away and fills itself in.
- **A word added to one project's dictionary stayed accepted in every project opened afterwards.** Project dictionaries accumulated across switches instead of replacing one another.
- **Crash-recovery copies were kept forever**, including for files deleted long ago, and lived in `~/.config` beside the settings rather than with other regenerable state. They now live under `~/.local/state/zerkalo/` — existing ones are moved there on next launch — and are retired after 30 days.
- **Printing a CV produced nothing at all.** It compiled with no sys inputs, but CV entries reach the document through `skrizhal-cv-data`, so a CV document couldn't compile — and the error was discarded, leaving the button apparently dead. Printing and PDF export now both compile with exactly the inputs the preview uses. Export was silently affected by the same bug.
- **Printing used the last saved version of the document**, not what was on screen. Unsaved changes are now written first, as the PDF export already did.
- **Printing failed silently.** Compile errors and write failures were both discarded. Failures now appear in the error panel, rather than a button that appears to do nothing for several seconds.
- **Repeatedly pressing Ctrl+P started a compile per press**, each racing the others and writing the same file. Only one runs at a time now.
- **The print dialog opened on the desktop's default paper whatever the document was.** Neither print path told the system the document's actual page size, so anything that wasn't A4 or Letter — an A5 booklet, a custom-size card — was silently scaled or clipped. Both paths now send the document's real size and orientation. A document that mixes page sizes says so, instead of quietly printing them all at the first page's size.
- **The fallback print path rasterised at a fixed 300 dpi**, downsampling every 600 dpi printer and making a large-format page an enormous bitmap. It now uses the resolution the printer actually reports, within sane bounds.
- **Inside the Flatpak, the fallback print path could find no printers at all** — it needs a CUPS socket the sandbox wasn't granting. Granted now, so the fallback works where it's reached.
- **Printed documents accumulated in `~/.cache/zerkalo/`** under a name derived only from the file stem, so any two projects with a `main.typ` overwrote each other's. Nothing is written to disk to print any more.
- **The preview redrew every page of the document on every frame.** Scrolling, zooming or resizing repainted all pages — five fills and a scaled blit each — however little of the document was actually on screen, so a long document scrolled progressively worse. Only the pages touching the visible area are painted now.
- **Every compile PNG-encoded each page only to decode it straight back.** The compile thread compressed each rendered page to PNG and the main thread immediately decompressed all of them again; the bytes never left the app. Pages now go straight from the renderer to the screen as raw pixels, which drops the compression work from each compile and — because the decode ran on the main thread — removes a freeze after every recompile that got longer the more pages the document had.
- **Editing during a slow compile started a second compile on top of it.** Typst can't be interrupted mid-compile, and each edit spawned another one regardless, so on a document slow enough to compile that several could stack up and compete with the interface for processor time. A request arriving mid-compile now waits and runs once, when the current one finishes.
- **Typing lagged badly on long documents, and got worse the longer the document and the more tabs were open.** Four separate pieces of work were running far more often than they needed to. Whenever the document had any compile error or warning — which, mid-edit, is nearly always — every keystroke re-applied the error squiggles across *every open tab*, sweeping each buffer end to end to clear the old marks first. That now runs once 250 ms after you stop typing, and only on the tab you actually edited. The status bar's section word count re-read the document three times over — once per line, through the text widget — every time the cursor changed line, so holding an arrow key meant one full scan per line; it now reads the buffer once and waits for the cursor to settle. The comment highlighting re-tagged the whole document every time typing paused, even when no comment had moved; it now compares the comment spans first and does nothing when they're unchanged.
- **Choosing a spelling suggestion threw the editor to the top of the document**, the same GTK scroll-to-mark animation behind the paste jump fixed in 0.19.0 — dismissing the suggestion popover hands focus back to the editor and GTK animates the viewport away. Your place is now held through it, for both the right-click menu and Alt+Enter.

---

## [0.19.0] "Quiet Silver" — Inline autocomplete, a status bar that stays out of the way, and a viewport that stays put

### Changed
- **Autocomplete suggests inline instead of covering your text.** Typing `#` used to throw a large list over the document. Now the best match appears as dim ghost text right after the cursor, previewing what will actually be inserted — `#fig` shows `ure(image(""), caption: [Caption text])` — and Tab accepts it. A compact ranked list joins in only once you've typed two characters: a third of the old width, single-line rows, matched letters in bold, and a count when it's showing a slice of the matches. The ghost is drawn over the view, never inserted into the document, so it can't be saved, counted or sent to the language server by accident.
- **Suggestions say what they are and which key takes them.** The status bar names the current suggestion and leads with its signature — `figure(image(""), caption: […])` — falling back to prose where there isn't one, with the live keys after it. Arrowing through the list re-describes each entry there, so the explanation never covers what you're writing. A bare `#` says what to do next, and says when only built-in snippets are available because no language server is running.
- **Completions are found by the name you'd actually type, and learn from you.** They were matched on their display title, so `#pagebreak` found nothing. Matching is now on the Typst name, ranked prefix-first, and `#break` still finds `pagebreak`. The name you choose for a prefix is remembered per project and offered first next time, and names already used in the document outrank ones that aren't.
- **Citations and CV entries behave the same way.** `@` and `!` got the inline suggestion, the status-line description and the same two-character gate. A bare `@` used to drop the whole bibliography over the text.
- **Escape means "not for this word".** It dismissed a suggestion and the next keystroke brought it straight back; now it stays quiet until you move on. It also no longer deletes what you typed — Escape with the list open used to erase back to the `#`.
- **Controls moved to where they belong.** The status bar runs the full width of the window now, under the sidebar as well as the editor, and gives its left half to the suggestion hint with every standing control packed to the far right. Simple Mode and Focus moved up to the header beside Library; the compile-mode toggle (auto / on save / manual) beside the compile buttons it describes; the root-file controls beside the document title; and the GOST Type B font switch — a once-in-a-while setting, not a status — into the ≡ menu.
- **Project controls can be put away.** A single-file document has no root to choose, so the root controls and the "main.typ detected" banner were taking up space with no way to close them. They now carry a dismiss button that shuts them for that project and keeps the banner from returning, remembered in the project's own config. The "project" toggle stays in the header, so one click brings them back.

### Added
- **`#cv-profile("name")` renders a whole CV profile** — every section, in the profile's own order, each with its heading — replacing a hand-assembled run of `#cv-section` calls. Profiles are built in Skrizhal's "CV Profiles" dialog and stored in the same CV elements file; unlike a plain category/tag filter they also carry section order and explicit keep/drop lists, so a one-off exception ("drop that job from *this* CV") doesn't need a single-use tag invented for it.

### Fixed
- **Zerkalo crashed outright when resizing the editor/preview split, dragging the sidebar edge, or toggling the sidebar.** As the formatting toolbar narrowed, controls were moved into its overflow menu, but the bookkeeping that remembers where each control belongs was only ever seeded with one entry per zone instead of one per collapsible group. The first collapse exhausted it, and the moment the bar widened again the app aborted. Controls also return in their original order rather than a shuffled one.
- **Copying or pasting threw the editor to the top of the document.** Two separate causes. Copying — most reliably from the right-click menu — left the editor's idea of "where you were" pointing at the cursor rather than the viewport; the saved position now follows every scroll, and copy and cut pin the viewport outright since neither should move it. Pasting was GTK itself: it animates the viewport to the top after a paste, over a dozen eased frames, with focus never leaving the editor and the cursor still mid-document. Your place is now held through that animation, so nothing moves. A paste landing off-screen still scrolls to where the text went.
- **The right-click menu covered the spelling suggestions.** The spell popover opened on right-click and GtkTextView's own context menu opened on top of it, hiding the suggestions the right-click was for. Zerkalo now claims that click when it has suggestions to show.
- **GitHub sync could send your sign-in token to non-GitHub remotes** — a backup remote pointing at any HTTPS host had the token injected into its URL during sync. Token use is now scoped to github.com only, and passed via a scoped git config header instead of the URL, so it no longer appears in process listings either.
- **Cancelling "Sign in with GitHub" didn't actually cancel it** — closing the dialog left the background approval check running; if you approved the code afterward, the account still got silently connected.
- **Renaming a citation key could silently overwrite a different, already-existing key**, deleting it with no warning. Renaming now refuses and shows an error instead.
- **Hyphenated citation keys** (e.g. `smith-2020`, a normal BibTeX convention) **weren't renamed in the document text**, only in the bibliography file, leaving dangling citations behind.
- **Snapshot/version history could mix together unrelated files** that happened to share a name in different folders, or unrelated projects whose folders happened to share a name — each now gets its own history.
- **A CV elements file containing profiles left the `!` autocomplete and the CV Elements panel completely empty**, with no error shown: one unrecognized block failed the whole parse. Reserved blocks are now filtered out first, so an unrecognized block costs you that block rather than every entry in the file.
- **`#cv-section` would have rendered Skrizhal's profile block as if it were a CV entry** — reserved (`_`-prefixed) keys are now skipped.
- **A CV's style selector could show the wrong style** when reopening "Update Template Settings," depending on unrelated internal list ordering.
- **Dragging to reorder files in the sidebar could show a "rejected" bounce-back** even though the reorder actually succeeded.
- **Exporting to Word/HTML/EPUB/etc. could silently produce broken output** for documents missing certain internal template markers, with no warning that something went wrong.
- **Autocomplete could get misaligned** on lines containing emoji or certain rare symbols before the cursor.
- **Quick-fixes for compile errors** added an extra blank line above the inserted text, and could silently convert Windows-style (CRLF) line endings to Unix-style (LF) for the whole file.
- **"Add to Project" and "New Document" dialogs treated Cancel/Escape as confirming**, creating the thing you'd just declined.
- **Clicking Cancel mid-compile could clear real compile errors and show a false "Compiled successfully" toast.**
- **A malicious or corrupted project's `.zerkalo/config.toml` could point the compiler at arbitrary files outside the project** — root paths are now confined to the project directory.
- **Replace All could silently corrupt file contents when the replacement text contained a `$`.**
- **Restoring a document from Trash could mark it "restored" in the library even though the file was never actually moved back.**

## [0.18.0] "True Type" — Default fonts, CV template fixes, onboarding polish

### Added
- **Default Fonts step in onboarding** — pick a default sans and serif font in Setup & Onboarding; new documents and template previews use them until you choose something else per-document.
- **Soft-locked default fonts in Font Management** — disabling a font that's set as your default sans or serif is blocked with a warning explaining you need to choose a replacement first; "Disable All" now skips them too.
- **Descriptions in the CV style switcher** — the in-document format-bar CV style dropdown (Modern/Academic/Classic/Two-Column) now shows a one-line description for each style, matching the New from Template gallery.

### Changed
- The formatting toolbar above the editor now collapses lower-priority controls (size, font, CV style, figure, table, line numbers, pagebreak, headings) into a trailing "more" menu as the pane narrows, instead of forcing the editor to overflow underneath the sidebar.
- In CV mode, the New from Template Metadata group now shows CV-relevant fields (Email, Location, Phone, Links/Website) instead of academic-paper fields (Subtitle, Course, Professor) that were silently ignored for CVs.
- **Polished Setup & Onboarding**: an at-a-glance "X of 5 sections set up" progress summary, section icons and "Optional" badges, auto-scroll to the first unfinished section on reopen, a copy button on install-hint commands, live re-checking of missing tools when the window regains focus (no more manual re-clicking "Verify" after installing something), required tools (git) now read more urgently than optional ones (hunspell, Skrizhal), the Default Fonts step previews each option in its own font and defaults to a common font instead of whatever sorts alphabetically first, and "Account & Sync" / "Editor Preferences" subheadings separate the five sections into two groups.

### Fixed
- **Switching CV style away from Two-Column kept the old two-column layout** — the in-document style switcher only changed the `CV_STYLE` label, never regenerating the document body, so a résumé switched from Two-Column to Modern/Academic/Classic (or back) kept rendering with the wrong column structure.
- **CV — Two-Column's Award entries ran title and organization together on one line** ("Organization — **Title**") while Education entries already stacked title / organization / date on separate lines. Award now uses the same three-line, left-aligned layout as Education, in both current documents and documents created before the Skrizhal rewrite.
- **A single-line description on any CV entry (Employment, Education, Award, etc.) failed to compile in every CV style**, not just Two-Column — Skrizhal's schema deliberately allows a one-line `description` to be written as a bare scalar instead of a list, but the shared `cv-desc-block` Typst helper assumed it was always an array and called `.map()` on it, crashing with "type string has no method `map`". Now normalizes a scalar description to a single-item list before rendering.
- **Editing metadata (Email/Location/Website/etc.) via "Update Template Settings" on an existing CV crashed with "unknown variable: section"** — the dialog tracked which template kind (Academic/Book/CV/Letter) to regenerate in a separate piece of state from the CV Mode toggle, and only the toggle got restored when reopening the dialog on an existing document; the template-kind state silently stayed at its Academic default, so Apply regenerated an Academic preamble (which never defines `#section`) onto a preserved CV body that still called it. Now correctly restores the template kind too, from the document's sidecar or its `@zerkalo-kind` marker.
- **Setup & Onboarding could open 2-3x wider than its intended 640px** — long unwrapped content (status labels showing a full repository URL, the "Unknown distro" install hint joining three package-manager commands) forced GTK to size the window to fit the widest child's natural width. Now clamped and wrapped the same way `WelcomeWindow` already was.
- **"Update Template Settings" could still regenerate a CV as Academic, crashing with "unknown variable: section"**, on a document whose sidecar had drifted to the wrong kind on an older Zerkalo version — the dev3 fix above only covered the common case, not an already-corrupted sidecar that kept perpetuating itself. The dialog now cross-checks the document's actual body content (does it call `#cv-section(...)`?) and trusts that over a stale sidecar/marker, and `apply_body_splice` itself now refuses to combine a CV body with a non-CV preamble instead of silently writing a document that won't compile.
- **Re-picking a CV style in "Update Template Settings" didn't actually change the layout** — Apply regenerates a fresh preamble and splices it onto the existing body to avoid clobbering hand edits, but the splice always preserved the old body verbatim, so switching e.g. Two-Column back to Modern kept the old two-column grid. `apply_body_splice` now regenerates the body when the CV style crosses the Two-Column ↔ single-column boundary, in either direction.
- **CV — Two-Column had no visible description in "Update Template Settings"** — its style picker there is the same "Style" dropdown used for citation styles (SBL/APA/MLA/…) elsewhere in the dialog, so in CV mode it was still showing citation names and a citation-related subtitle instead of CV style names. It now shows Modern/Academic/Classic/Two-Column with a live description matching the current selection, and correctly restores which CV style a reopened document is actually using (it was previously reading the wrong marker and silently defaulting to Modern).

---

## [0.17.0] "Clear Glass" — Sign in with GitHub, CV Mode, reliable font rendering

### Added
- **Sign in with GitHub (device flow)** — the setup wizard and Settings → GitHub Sync now offer a "Sign in with GitHub" button instead of requiring a hand-generated Personal Access Token. Approve the sign-in with a short code at github.com/login/device; the resulting token is stored in the system keyring instead of plaintext config.
- **Create & Link a repository from within Zerkalo** — the setup wizard can create a new GitHub repository (name + public/private) via the GitHub API and link it as `origin` in one step, instead of requiring you to create the repo manually on github.com first and paste its URL back in. Pasting an existing repo's URL remains available as a fallback.
- Settings → GitHub Sync shows connection status ("Connected as `<username>`") with Sign in / Disconnect actions.
- **CV Mode toggle** in the New from Template / Update Template Settings dialog — switch it on to show only the CV templates, hide Sections/Packages (irrelevant to a résumé), and reveal a prominent, explained Skrizhal CV Elements file picker. Auto-enables itself when reopening template settings on a document that's already a CV.
- **Skrizhal now appears in onboarding** — added to the setup wizard's Tools checklist alongside git/pandoc/hunspell, with an explanation of what it does and install instructions, instead of being mentioned nowhere until you stumbled into Settings → Extras.
- **Academic Letter preset now generates an actual letter** — date, recipient block, salutation, and a signed closing — instead of reusing the generic essay title-page-and-Introduction body it shared with every other academic preset.
- **CV — Two-Column now has a Profile section** — a full-width professional-summary paragraph above the sidebar/main-column split, editable via the `cv-summary` variable.

### Changed
- GitHub tokens are now stored in the system keyring (via the `keyring` crate) rather than in plaintext in `config.toml`. Existing plaintext tokens are migrated into the keyring automatically on first load after upgrading.
- Reworked the Help/Cheatsheet/FAQ reference panel's visual hierarchy — larger, accent-colored headings, tighter section spacing, and inline `code` highlighting for key names, shortcuts, and function calls (including the `!` CV autocomplete trigger, which was previously easy to miss in the CV/Résumé Helper Reference).
- **CV Mode toggle** in New from Template is now a compact "CV" label + switch in the header bar instead of a full-width bar with the label and switch pinned to opposite ends of the window. The Skrizhal CV Elements file picker moved out of its own cramped bar and into the Template tab's left column, alongside the preset list.
- **New from Template presets now set a running header**, giving each preset a more distinct look instead of all defaulting to none: Research Article (APA) shows the title (its running head), GOST Technical Report and Book / Long-form show the current section/chapter, and LaTeX Look shows Author · Title.
- Removed the old static Blank/Essay/Journal-Thesis/Theological-Journal template system (`src/templates.rs`'s `BuiltinTemplate`/`UserTemplate`/`AnyTemplate`, and their `templates/` files) — it was never wired into the UI and had been fully superseded by the New from Template preset gallery.

### Fixed
- **CV preset previews in New from Template never actually rendered** — CV — Modern/Academic/Classic/Two-Column all `#import "cv-helpers.typ"`, but the gallery's preview renderer didn't provide it (it relied on a file at `/tmp/cv-helpers.typ` that nothing ever wrote), so every CV preset silently failed to compile and showed a blank preview pane.
- **Template previews (and CV documents defaulting to "Linux Libertine") rendered in the wrong font** — Zerkalo never enabled the embedded-Typst-compiler's `embed-fonts` feature, so none of Typst's bundled fonts (Libertinus Serif, New Computer Modern, DejaVu Sans Mono) were actually available, and the requested font — "Times New Roman" or "Linux Libertine", neither an exact match to anything on disk — silently fell back to whatever font Typst's FontBook picked for an unknown family, usually a mono font. Now ships with `embed-fonts` enabled and points previews/CV defaults at "Libertinus Serif", which is guaranteed to render correctly regardless of what fonts the host system has installed.

---

## [0.16.1] "Even Column" — CV — Two-Column template, Skrizhal integration

### Added
- **CV — Two-Column template** — a new résumé preset with an Education/Skills/Interests/Awards sidebar beside an Experience/Presentations/Extracurricular main column, selectable from New from Template alongside CV — Modern/Academic/Classic.
- **New CV helper functions**, available in every CV style: `#mylink(url, label)` for underlined clickable links, `#taglist(items)` for a plain list without a category label (Interests, etc.), and `#presentation(role, venue, title, years)` for talks/publications entries.
- The status-bar CV style switcher gained a fourth "Two-Column" option.
- **Skrizhal CV element integration** — when a document is in CV mode, the citation panel connects to a [Skrizhal](https://github.com/calstfrancis/skrizhal) CV-element YAML database instead of a bibliography: the panel header and search placeholder swap to CV Elements, and clicking or double-clicking an entry inserts `#cv-entry("key")` at the cursor.
- **"Skrizhal" launch button** — in CV mode, the citation panel's file-name label is replaced with a button that launches the installed Skrizhal flatpak directly to edit the CV-element database, with a toast if it isn't installed.
- **`!` autocomplete for CV entries** — mirrors the existing `@` citation autocomplete: type `!` followed by a key, title, organization, or tag fragment to get a filtered popup, with Tab/Enter to insert and arrow keys to navigate.
- New `cv_elements_path` setting (global and per-project override, like `bib_path`) points Zerkalo at a Skrizhal YAML file; the file is watched and reloaded automatically on change, and is editable directly from Settings → Extras.

### Changed
- **CV — Two-Column template now matches a plain hand-written CV's formatting exactly**: no rule under section headings (native heading style instead), dates stack below the title/company line (beside it only for modern/academic/classic), Skills/Software/Interests render as real bullet lists, and awards omit the dash entirely when there's no separate awarding body to name (`#award(title, none, years)`). The header layout, spacing, and link colour (plain blue) now mirror a plain reference document precisely, so importing an existing hand-written CV into this template is a seamless, near-lossless conversion.
- Find bar: the current search match is now highlighted with a bright background tag (in addition to the selection), and scrolls to center reliably via a buffer mark instead of occasionally no-op'ing on unvalidated line heights.
- Changelog window: entries now show the version and title on separate rows (so long titles wrap instead of eliding) and tag the currently-running version with a "Current" badge.
- Settings dialog is now resizable, with a larger default size to fit the new CV Elements row.
- Release screenshots moved from tracked root-level `zerkalo.png` / `packaging/zerkalo-screenshot.png` to a `screenshots/` directory, attached to GitHub Releases automatically via CI.

### Fixed
- **CV — Two-Column (and other sidebar-style CVs): Education entries with a differently-cased
  category** (e.g. Skrizhal's free-text category field saved as `education` instead of
  `Education`) **rendered degree and school crammed onto one line** instead of the intended
  degree / school / dates stacked layout — the category dispatch in `cv-helpers.typ` matched
  case-sensitively, so anything not spelled exactly `Education` silently fell back to the generic
  job-shape renderer. Category matching (both which shape an entry renders as, and which
  `#cv-section` it's included in) is now case-insensitive throughout, matching skrizhal-core's own
  case-insensitive category lookup.
- **CV — Two-Column header spacing** — the gap between the name and the contact line was noticeably tighter than a plain hand-written CV's, because the blank line that produces that gap in a hand-written document falls back to Typst's default paragraph spacing, which this template overrides to stay compact everywhere else. Calibrated the header's own spacing instead of touching the shared paragraph spacing (which would have loosened the gap between dates and bullet points throughout the rest of the CV).
- Backward compatibility: CV documents created before the Skrizhal `#cv-section` rewrite (which called `#job`/`#edu`/`#skill`/`#award`/`#presentation` directly) keep compiling after a template settings change — the legacy helper functions are re-injected into the regenerated preamble when detected.
- `cv-helpers.typ` is now injected into every CV document's preview compile unconditionally, not just when a Skrizhal file is configured, since CV templates unconditionally `#import` it — previously this failed to compile for any CV document that hadn't been pointed at a Skrizhal file yet.

---

## [0.16.0] "Open Harbor" — universal document import, readable errors, visual polish

### Added
- **Universal document import** — LaTeX, Word, Markdown, OpenDocument Text, HTML, EPUB, RTF, and PDF, all via ☰ → Import, drag-and-drop, or Paste as Document (Ctrl+Shift+V and Ctrl+Shift+I). Batch/folder import runs several conversions at once (concurrency configurable in Settings), with a preview-before-commit dialog (destination choice, conversion-quality summary, surfaced pandoc warnings) and an Import History with retry, single/batch undo, search, duplicate-import warnings, and Zotero/Mendeley/EndNote citation-field detection for DOCX.
- **Dropcap color picker** and the **Marginalia package** (margin notes, wide-blocks, captioned margin figures), plus substantial in-app descriptions for every optional package in the Packages tab.
- **"LaTeX Look" template preset**, new "LaTeX" and "Ross" margin presets, and custom page size/margin/font-size fields in New from Template / Update Template Settings.
- **Double-click a word in the preview** to jump to it in the source, complementing the existing Ctrl+Click paragraph jump.

### Fixed
- **Error messages are now genuinely readable** — the hover Fix It suggestion was silently broken (matching a fabricated string instead of the real diagnostic), the panel's Fix button only ever worked for one error type, and error-line highlighting could land on the wrong file or never appear on background tabs. All three are fixed, plus plain-language explanations for common Typst mistakes (missing/unexpected arguments, type mismatches) and a poisoned compiler-cache lock that could break compilation for the rest of a session.
- **Visual inconsistencies** — mismatched status-bar separators, an off-center SIMPLE toggle, a hardcoded goal-ring color, and a plain-label library empty state are all fixed or polished; diff colors and uncolored tag/category chips that were unreadable or indistinguishable are fixed.
- **The in-app "What's New" dialog had gone stale for several builds** and never mentioned any of the above — now current, and will be kept current going forward.

### Changed
- Consolidated all app-wide CSS into a single file; LSP status and compile-mode colors now resolve live from the active theme instead of hardcoded values.

---

## [0.15.1-dev7] — Import system: batch, drag-drop, history, and more

### Added
- **HTML and EPUB import** — join LaTeX/Word/Markdown/ODT in the ☰ → Import picker, via the same shared pandoc pipeline.
- **Drag-and-drop document import** — drop a `.tex`/`.docx`/`.md`/`.odt`/`.html`/`.epub`/`.pdf` file onto the editor to import it directly, no picker dialog needed.
- **Import Folder…** — convert every matching file in a folder in one go (format + destination chosen once, applied to all; each file still gets its own entry in Import History).
- **Import progress and cancellation** — importing now shows an "Importing…" toast with a Cancel button that actually kills the pandoc process, instead of leaving the UI with no feedback until the file opens.
- **Import preview dialog** — after conversion, a read-only preview of the generated Typst appears before anything is written, with a choice of destination ("This project" or next to the source file) and Import/Discard buttons — previously the file was written and opened immediately with no way to review or redirect it.
- **Bibliography auto-detect after import** — if no bibliography is configured yet and a `.bib`/`.yaml`/`.yml` file sits next to the just-imported document, a toast offers to set it.
- **Import History** — a small persisted log (`src/import_log.rs`) of past import attempts, reached via a clock icon in the Import dialog; shows source, format, timestamp, success/failure, and a "reveal in file manager" action for successful imports whose output still exists.
- **Smarter PDF import** — short, isolated lines in `pdftotext` output are now promoted to `== Heading`s instead of the whole document coming through as an undifferentiated wall of text.
- **RTF import** — one more format in the same pandoc pipeline.
- **Paste as Document** — paste plain text (e.g. copied prose) directly into a new Typst document via the same markdown pandoc path, without saving a file first.
- **Multi-select in the single-file import picker** — pick several files at once from a format row; more than one routes through the same sequential batch pipeline "Import Folder…" uses.
- **"Include subfolders" for folder import** — an optional recursive scan, skipping hidden directories and any `_media` folder pandoc itself generated.
- **Bounded-parallel batch import** — folder/multi-file import now runs up to 2 pandoc conversions at once (previously strictly one at a time), with a single progress toast updated as each file finishes.
- **Retry, delete, and clear actions in Import History** — a failed import can be retried without re-picking the file/format; individual entries or the whole history can be removed.
- **Conversion-quality summary in the preview dialog** — a line above the preview text reporting word/heading/image/citation count, plus an equation count flagging math that may need manual review.
- **Undo action on successful import** — the post-import toast includes an "Undo" button that closes the tab and deletes the just-written file.
- **Citation-without-bibliography nudge** — if a converted document cites sources but no `.bib` was found nearby, a toast suggests exporting a Zotero/Mendeley/EndNote library to `.bib` (this is a nudge, not extraction — proprietary citation-manager field codes in DOCX/ODT aren't something pandoc's CLI can export on its own).

---

## [0.15.1-dev6] — Robust document import (LaTeX, Word, Markdown, ODT)

### Added
- **Markdown (.md) and OpenDocument Text (.odt) import** — ☰ → Import now covers LaTeX, Word, Markdown, and ODT via pandoc, all sharing one code path instead of duplicated per-format handlers.

### Fixed
- **Document import (LaTeX/DOCX/Markdown/ODT) froze the UI** — the pandoc subprocess ran synchronously on the GTK main thread; it now runs on a background thread with the app remaining responsive during conversion.
- **Embedded images in DOCX/ODT were silently dropped on import** — pandoc is now run with `--extract-media`, and invoked with the input file's directory as its working directory using bare relative filenames so the generated `#image(...)` paths are relative (verified: passing absolute paths made pandoc emit OS-absolute image paths, which Typst's root-relative path resolution can't follow — a real bug caught by manually running the exact pandoc invocation before shipping it).
- **Re-importing a file could silently overwrite an existing same-named document** — the output path now gets a `(1)`, `(2)`, ... suffix on collision, matching the existing "Untitled 2.typ" convention used elsewhere.
- **An old pandoc without Typst-writer support produced a raw, confusing error** — common failure signatures (e.g. "unknown writer: typst") are now translated into a plain-language message.

---

## [0.15.1-dev5] — Visual polish pass (status bar, goal ring, library empty state)

### Fixed
- **Status bar had two inconsistent separator styles** (a real `Separator` next to plain "│" labels) and one toggle's label sat a few pixels off from its siblings — unified to one style, aligned margins.
- **The "SIMPLE" status-bar toggle wasn't actually centered** despite the code intending it to be — a spacer was missing on one side; it now centers correctly in the free space.
- **The word-count goal ring used hardcoded colors** that never matched the user's accent color — now pulled from the active theme.
- **Library's empty state was two plain labels with no icon** — replaced with a proper `AdwStatusPage`, matching libadwaita convention used everywhere else in the app.

### Improved
- Welcome window's ASCII layout diagram is slightly smaller, reducing overflow risk on narrower windows.

---

## [0.15.1-dev4] — Marginalia package, error-handling reliability pass

### Added
- **Marginalia package** — new "Marginalia" toggle in the Packages tab adds configurable margin notes (`#note[...]`), wide-blocks that spill into the margin (`#wideblock[...]`), and captioned margin figures (`#notefigure(...)`)
- **Substantial package descriptions** — every entry in the Packages tab (Droplet, Codly, Showybox, Gentle Clues, Tablex, Marginalia) now explains what the package does and the basic syntax to use it, instead of a one-line label; descriptions can now wrap to multiple lines

### Fixed
- **Hover-over-error tooltip never showed real fix suggestions** — it was matching a fabricated placeholder string ("Error on line N in file.typ") against the fix-pattern list instead of the actual compiler/LSP message, so the "Fix It" suggestion almost never appeared. It now reads the real diagnostic message.
- **Error panel's "Fix" button only ever appeared for one error type, and always applied a blind whole-document fix** — it's now available for every error pattern that has a real targeted fix (missing closing brace/bracket/paren, unknown variable, unclosed delimiters) and applies the fix at the correct line instead of guessing across the whole file.
- **LSP-reported errors skipped the plain-language explanations** that compiler errors already got (e.g. "the bibliography key was not found — check that…"); both sources are now enriched consistently.
- **Error-line highlight could apply to the wrong file, or never appear on background tabs** — the subtle red paragraph highlight behind an error line was applied only to whichever tab happened to be active at compile time, using line numbers pooled across every open file. A multi-file project could highlight the wrong line in the wrong tab, and switching to a background tab with an error never showed the highlight at all. It's now applied per-file across every open tab, matching how the gutter dot already worked, and LSP-only diagnostics now get the same highlight compiler errors did.
- **A poisoned compiler cache lock could break compilation for the rest of the session** — `ZerkaloWorld`'s source/file caches used `Mutex::lock().unwrap()`, so any unrelated panic while a lock was held would turn every future compile into an immediate crash instead of a normal error. The locks now recover from poisoning (the cached data can't be left in a half-written state, so this is safe).

### Improved
- **More error messages now get plain-language explanations** — "missing argument", "unexpected argument", and "expected X, found Y" type-mismatch errors (some of the most common mistakes for newer Typst users) now explain what went wrong and how to fix it, matching the treatment already given to bibliography, font, and package errors.

---

## [0.15.1-dev3] — dropcap color picker

### Added
- **Dropcap color picker** — the Droplet package settings now include a Color dropdown (Ink Black, Vermilion Red, Lapis Blue, Illuminated Gold, Verdigris Green) so the decorative first letter can match an illuminated-manuscript palette; the choice round-trips through the sidecar and is parsed back from the document's `#let dropcap = dropcap.with(...)` line

---

## [0.15.1-dev2] — LaTeX Look template, custom page settings

### Added
- **"LaTeX Look" template preset** — Computer Modern typography (body + code), tight leading and paragraph spacing, wide margins, and increased heading spacing, matching the classic LaTeX document look
- **Two new margin presets** — "LaTeX (1.75\" all)" and "Ross (1.25\" / 33% right)"; Ross's right margin is a true 1/3-page-width relative length, so it stays correct at any paper size
- **Custom page size, margins, and font size** — the Paper Size, Margins, and Font Size dropdowns in "New from Template" / "Update Template Settings" now each have a "Custom…" option revealing precise width/height (mm), margin (in), and font size (pt) fields; custom values round-trip correctly through the per-document sidecar

---

## [0.15.1-dev1] — preview word-jump, theming and UI-consistency pass

### Added
- **Double-click a word in the preview to jump to it in the source** — reads PDF word bounding boxes to find the clicked word and selects it in the editor, complementing the existing Ctrl+Click paragraph jump

### Fixed
- **Diff colors in commit history and file snapshots were unreadable in light mode** — they were hardcoded for dark backgrounds only
- **Categories/tags with no assigned color all rendered as the same hardcoded blue** — they now get a distinct, stable palette color instead
- **The preview area showed two redundant, stacked zoom/page toolbars** — removed the pane's internal duplicate controls; the floating zoom indicator now flashes for toolbar-button clicks too, not just keyboard shortcuts
- Non-resizable "New Bibliography Entry" and "Link to GitHub" dialogs had no default height and could size themselves awkwardly
- Library selection highlight was visually identical to the keyboard focus ring

### Changed
- Consolidated all static app-wide CSS, previously scattered across four files, into a single `ui/styles.rs`
- LSP status indicator and compile-mode colors now resolve live from the active theme instead of hardcoded/branched hex values
- Minor consistency polish across panels: matching page-transition animations, dialog tooltips, separators, margins, and swatch sizes

---

## [0.15.0] "Steady Hand" — citation management, data-loss fixes, correctness pass

### Added
- **Hayagriva YAML bibliography support** — `.yaml`/`.yml` bibliography files are now recognized alongside `.bib`, in the bib-file picker, project auto-detect, and citation completion/browsing (read-only for now — adding new entries still requires a `.bib` file)
- **Custom CSL style support** — a new "Custom (CSL file)" entry in the style switcher lets you point at any `.csl` file (configured in Settings) instead of being limited to the 8 built-in styles
- **Export cited-only bibliography** — new button in the reference manager exports only the `.bib` entries actually cited in the current document
- **Citation key rename** — rename a key from the reference manager and it updates the `.bib` file plus every `@key`/`#cite(<key>)` occurrence across the whole project
- **Click-to-insert in completion popups** — clicking a row in the citation (`@`) or LSP (`#`) completion popup now inserts it immediately, matching Tab/Enter

### Changed
- Replaced the hand-rolled BibTeX parser with the `biblatex` crate, fixing edge cases with `@string` macros and nested braces

### Fixed
- **Replace All in Simple Mode wiped document preamble**, permanently destroying `#set`/`#show`/bibliography declarations
- **Close-tab Save dialog saved the wrong tab**, silently losing a background tab's unsaved changes
- **Update Template Settings dialog overwrote edits made while it was open**
- **Compiler panicked on non-ASCII documents with errors** when a diagnostic span landed inside a multibyte codepoint
- **Bold/italic toggle corrupted selection on non-ASCII text** (accented letters, Cyrillic, CJK)
- **Autocorrect could corrupt text on fast typing**
- **Preview scroll signal accumulated O(N) closures across compiles**, degrading scroll performance and growing memory over long sessions
- **Upgrading users got wrong word-wrap and compile-on-save defaults**
- **Failed `git rebase --abort` was silently discarded**, leaving the repo in mid-rebase state with no indication
- **LSP reader broke on servers sending multiple headers**, silently losing diagnostics and completions
- **Preview pane jumped around while typing** — scroll-by-fraction drifted as document height changed, and cursor-to-preview sync could jump to the wrong page; sync removed, scroll-by-fraction fixed
- **Library "created" dates were always the import timestamp** — the filesystem-creation-time correction pass existed but was never invoked
- **Snapshot writes could leave a corrupt file on crash or power loss** — now staged to a temp file and renamed into place atomically
- **Switching heading style didn't apply mandated numbering** for styles that require it (IEEE, GOST 7.32, Vancouver) unless numbering was already explicitly configured

### Removed
- **Citation hover preview** — removed; it was more distracting than useful

---

## [0.14.4-dev3] — completion click-to-insert, preview jump fixes

### Added
- **Click-to-insert in completion popups** — clicking a row in the citation (`@`) or LSP (`#`) completion popup now inserts it immediately, matching Tab/Enter (previously only double-click or keyboard confirmed a selection)

### Removed
- **Citation hover preview** — removed; it was more distracting than useful

### Fixed
- **Preview pane jumped around while typing** — two causes, both fixed: (1) after every auto-recompile, scroll position was restored by *fraction*, but the document's total height changes as you type, so the viewport visibly drifted even though nothing was scrolled; (2) a cursor-to-preview sync feature scrolled the preview to match the editor cursor's heading on every keystroke, which could jump to the wrong page (e.g. the bibliography) — this sync has been removed. The preview now only moves via its own scrollbar or the page-navigation buttons.
- **Library "created" dates were always the import timestamp** — a filesystem-creation-time correction pass existed but was never invoked, so every document in the library showed its import date as "created" regardless of when the file actually existed on disk; now runs on startup after the initial library scan
- **Snapshot writes could leave a corrupt file on crash or power loss** — snapshots were written directly to their final path; a write is now staged to a temp file and renamed into place atomically
- **Switching heading style didn't apply mandated numbering** — styles that require specific heading numbering (IEEE, GOST 7.32, Vancouver) only got it if the document already had numbering explicitly configured; switching from a style with no numbering now correctly applies the mandated format

## [0.14.4-dev2] — citation management improvements

### Added
- **Hayagriva YAML bibliography support** — `.yaml`/`.yml` bibliography files are now recognized alongside `.bib`, in the bib-file picker, project auto-detect, and citation completion/browsing (read-only for now — adding new entries still requires a `.bib` file)
- **Custom CSL style support** — a new "Custom (CSL file)" entry in the style switcher lets you point at any `.csl` file (configured in Settings) instead of being limited to the 8 built-in styles; Typst's own bibliography engine renders it
- **Citation hover preview** — hovering `@key` or `<key>` inside `#cite(...)` shows the formatted citation and title in a popover
- **Export cited-only bibliography** — new button in the reference manager exports only the `.bib` entries actually cited in the current document
- **Citation key rename** — rename a key from the reference manager and it updates the `.bib` file plus every `@key`/`#cite(<key>)` occurrence across the whole project, not just open tabs

### Changed
- Replaced the hand-rolled BibTeX parser with the `biblatex` crate, fixing edge cases with `@string` macros and nested braces that the old regex-based parser could mishandle

## [0.14.4-rc1] — correctness fixes

### Fixed
- **Replace All in Simple Mode wiped document preamble** — regex/whole-word Replace All read the buffer with `include_hidden_chars=false`, which silently dropped the preamble; after the replacement the full buffer was deleted and reinserted without it, permanently destroying all `#set`, `#show`, and bibliography declarations
- **Close-tab Save dialog saved the wrong tab** — when closing a background tab via right-click → Close → Save, the Save action called `save_current()` which saved whatever tab was focused in the foreground; the background tab's unsaved changes were silently lost
- **Template dialog overwrote edits made while dialog was open** — the "Update Template Settings" dialog is non-modal; body edits typed after opening it were discarded on Apply because the apply callback used a content snapshot taken at dialog-open time rather than reading the buffer fresh
- **Compiler panicked on non-ASCII documents with errors** — diagnostic span byte offsets from Typst could land inside a multibyte UTF-8 codepoint; `&text[..offset]` then panicked with "byte index N is not a char boundary"; the offset is now clamped to the nearest char boundary before slicing
- **Bold/italic toggle corrupted selection on non-ASCII text** — Ctrl+B/I used the byte length of the selected text as a GTK character offset; any selection containing multibyte characters (accented letters, Cyrillic, CJK) landed the post-toggle selection one or more positions too far
- **Autocorrect could corrupt text on fast typing** — the idle callback for autocorrect captured `TextIter` objects which are invalidated by any subsequent buffer edit; now captures char offsets and validates the word still matches before applying
- **Preview scroll signal accumulated O(N) closures across compiles** — `connect_value_changed` was reconnected on every successful compile without disconnecting the previous handler; after a long session with auto-preview, scrolling degraded and memory grew proportionally
- **Upgrading users got wrong word-wrap and compile-on-save defaults** — `editor_word_wrap` had `#[serde(default)]` (→ false) but `Config::default()` set it to true; `compile_on_save` had the opposite mismatch; upgrading users silently got word wrap disabled and compile-on-save enabled
- **Failed git rebase --abort was silently discarded** — if `git pull --rebase` hit a conflict and `rebase --abort` also failed, the error was dropped with `let _ = ...`; the repository would remain in mid-rebase state with no indication; the failure is now surfaced in the sync error log with a manual recovery hint
- **LSP reader broke on servers sending multiple headers** — the reader consumed exactly one line after Content-Length as the blank separator; a Content-Type header between Content-Length and the blank line offset every subsequent message body, silently losing all diagnostics and completions for the session

---

## [0.14.3] "Firm Ground" — undo button reliability

### Fixed
- **Undo button greys out incorrectly with multiple tabs** — the undo/redo buttons were connected to every open buffer's `notify::can-undo` signal, so a background tab's transient state (e.g. during autocorrect or any internal GtkSourceView operation) could disable the buttons even when the active tab had a full undo history. The handlers now guard against this: notifications from background tabs are ignored, and only the currently active tab's buffer drives button sensitivity.

---

## [0.14.2] "Burnished Folio" — CV/Résumé support, library PDF export, UI polish

### Added
- **CV/Résumé templates** — three new presets in the "New from Template" dialog: Modern, Academic, and Classic, each with a fully distinct visual identity throughout
- **CV helper functions** — `#section`, `#job`, `#edu`, `#skill`, `#award` helpers embedded in every CV document; all adapt automatically to the active style
- **CV snippets** — the `#` completion popup shows CV-specific completions (`#job`, `#edu`, `#skill`, `#section`, `#award`) when editing a CV file
- **CV-aware format bar** — the academic Style button is replaced by a CV Style button when a CV file is open; one-click switching between Modern, Academic, and Classic rewrites the document's style variable in place
- **CV awards section** — `#award(title, org, years, desc: none)` helper for awards and honours entries
- **CV-aware cheatsheet** — the embedded `?` reference panel and Help popup switch to a CV helper reference when editing a CV file
- **Library PDF export** — the Export button in the library compiles the document to PDF using the embedded Typst compiler

### Fixed
- **CV style switching wiped preamble** — switching CV style via the format bar button would erase the entire document preamble; caused by reading the buffer with `include_hidden_chars=false`, which silently dropped the preamble hidden by simple mode's invisible tag
- **Cheatsheet horizontal drift** — code blocks in the help/cheatsheet panel could drift left unpredictably; disabled horizontal scrolling entirely and switched to `WordChar` wrap mode

### Changed
- **CV templates redesigned** — all three styles differ in every visual element:
  - *Modern*: 26pt letter-tracked name, accent-blue contact row and company names, colored section bars with spaced uppercase labels, two-column skills grid, 1.5pt accent rule below header
  - *Academic*: smallcaps name, two-line centered contact, smallcaps+uppercase section headers with 1pt rule, italic company names
  - *Classic*: bold-italic section headings, em dash separators in job/edu entries, italic skill categories, thin rule below header
- **Hamburger menu reorganized** — cleaner groups: New/Open (with Browse Documents), Current Document (Update Template Settings + Repair Markers), Save/Version, Export/Share, App Settings, Help; "Update Template Settings…" restored (was wired but never visible)

---

## [0.14.2-dev6] — Cheatsheet horizontal scroll fix; CV awards; hamburger menu cleanup

### Added
- **CV awards section** — `#award(title, org, years, desc: none)` helper added to generated CV templates; Awards & Honours placeholder section included; `#award` appears in the `#` completion popup when editing a CV file
- **CV-aware cheatsheet** — the embedded `?` reference panel and the Help popup both switch to a CV-specific cheatsheet (helper reference, style switching, personal details variables) when the active document is a CV
- **Hamburger menu reorganized** — cleaner groupings: New/Open together (including Browse Documents), a dedicated "Current document" group (Update Template Settings + Repair Markers), Save/Version, Export/Share, App settings, Help; "Update Template Settings…" restored to the menu (was wired but never shown)

### Fixed
- **Cheatsheet horizontal scroll** — code blocks in the cheatsheet/help panel could drift left unpredictably; disabled horizontal scrolling entirely on the panel (`PolicyType::Never`) and switched wrap mode to `WordChar` so no horizontal scroll range can exist

---

## [0.14.2-dev5] — CV/Résumé template and CV-aware editor

### Added
- **CV/Résumé templates** — three new presets in the "New from Template" dialog: CV — Modern (clean two-column layout), CV — Academic (page numbers, conservative margins), and CV — Classic (traditional single-column)
- **CV helper functions** — generated CV files include `#section`, `#job`, `#edu`, and `#skill` Typst helpers; style-conditional rendering adapts to the chosen CV_STYLE variable
- **CV snippets** — when editing a CV file, the `#` completion popup offers `#job`, `#edu`, `#skill`, and `#section` instead of the usual academic snippets
- **CV-aware format bar** — a "CV Style" button appears in the format bar when a CV file is open, replacing the academic citation options; one-click switching between Modern, Academic, and Classic rewrites the `CV_STYLE` variable in the document in-place
- **CV style persistence** — CV style is detected from the `// @zerkalo-cv-style:` comment marker embedded in generated files; label in the format bar reflects the active style

---

## [0.14.2-dev4] — Dropcap height setting

### Added
- **Dropcap height** — a "Height" selector in the template settings Droplet section lets you choose how many lines tall the drop capital should be (2–6 lines; default 3); emits `height: N` in the generated `dropcap.with(…)` call
- **Dropcap sub-panel** — the Droplet entry in template settings is now an expandable row; the Font and Height options slide open underneath it when Droplet is enabled, and collapse when disabled

### Changed
- **Dropcap font** — now a dropdown of the document's enabled fonts (plus "(use body font)") instead of a free-text entry row

---

## [0.14.2-dev3] — Dropcap font setting

### Added
- **Dropcap font** — when the Droplet package is enabled in template settings, a "Dropcap Font" entry row appears underneath it; setting a font name emits `#let dropcap = dropcap.with(font: "…")` in the template, so all `#dropcap[…]` calls in the document use that font automatically

---

## [0.14.2-dev2] — Bug fixes and format bar improvements

### Added
- **Line number toggle** — `#` button in the format bar lets users show line numbers even in Simple Mode
- **Font and size labels** — the Font and Size buttons in the format bar now display the current font name and size from the open document
- **LSP completion kinds** — completion popup now shows readable kind labels (Function, Method, Variable, Keyword, Snippet…) in caption style instead of cryptic abbreviations
- **Compile on template apply** — "Update Template Settings → Apply" now triggers a compile immediately

### Fixed
- **Snapshot restore** — the Restore button in Browse Snapshots now actually replaces the buffer content; previously it silently did nothing because the file was already open
- **Horizontal editor movement** — removed the per-frame tick callback that was fighting with GTK layout and causing the view to jitter horizontally
- **Status bar compile toggle** — the On Save / Auto / Manual toggle now uses the correct font size and weight (was previously created with `Button::with_label`, causing it to appear larger and always bold)
- **Welcome window** — release name updated to "Quiet Brass" and "What's New" bullets reflect current features

---

## [0.14.2-dev1] — More visual polish

### Added
- **Session delta color** — the session word-count counter turns green when positive
- **LSP status dot** — a single colored dot replaces the text glyph: green = ready, amber = loading/indexing, red = error, grey = unknown
- **Find bar match size** — the "N of M" counter in the find bar now renders at caption size
- **Format bar fade** — the format bar fades in on text selection (120ms opacity transition)
- **Error banner shake** — when a new compile error fires with the banner already visible, it shakes briefly to signal updated content
- **Preview page indicator** — "Page X / Y" label in the preview bottom bar, hidden when single-page
- **Breadcrumb bar class** — breadcrumb bar receives CSS class for future styling
- **Tag chip click-filter** — clicking a tag chip in the doc list sets the sidebar filter to that tag and selects the matching sidebar row; brief accent flash confirms the action
- **Command palette match highlighting** — matched query characters are bolded in palette results and subtitles
- **Tab drag CSS** — the dragged tab gets `opacity: 0.7` + accent background during reorder

---

## [0.14.1] "Quiet Brass" — Library status bar, compile mode toggle, visual polish

### Added
- **Library status bar** — doc/project count and last-opened info moved from sidebar to a bottom status bar on the right panel; "Compact" text button (bold when active) also lives there
- **Compile mode status bar toggle** — click "on save / auto / manual" in the editor status bar to cycle compile modes; label turns amber in manual, green in auto; syncs with Settings
- **Sidebar count badges** — each filter row in the library sidebar shows a pill badge with the matching document count; hidden when zero
- **Doc list empty state** — an empty filter or search now shows a "No documents / Nothing here yet" centred placeholder instead of a blank list; subtitle updates to "Try a different search" when searching
- **Pinned docs divider** — a separator row appears between pinned and unpinned documents in the library list
- **Compile pulse animation** — the compile button pulses its opacity during compilation to indicate active work
- **Preview zoom step buttons** — `−` and `+` flank the zoom percentage label in the preview bottom bar for mouse-free zoom
- **Goal ring celebration** — when the word count crosses the goal threshold, the ring flashes bright green with a thicker stroke for 900 ms
- **Tab overflow fade** — a right-edge gradient on the tab header hints at scrollable overflow
- **CSS: compile mode colour** — "manual" label is amber, "auto" is success-green

### Changed
- **Tab transitions** — extended to `all 150 ms ease` on the notebook stack child

---

## [0.14.1-dev3] — Visual polish and save behaviour fixes

### Added
- **Preview zoom OSD** — a percentage chip fades in near the preview bottom-right on zoom in/out/reset, disappearing after 1.5 s
- **Word count goal ring** — the flat progress bar is replaced by a small circular Cairo arc; teal while in progress, green at 100 %
- **Typewriter scroll crosshair** — a faint 1 px horizontal line sits at the 45 % typewriter anchor while typing, fading 800 ms after keystrokes stop
- **Compile error line gutter** — lines containing compile errors receive a faint red paragraph background; cleared on next successful compile
- **Status bar micro-separators** — thin `│` glyphs divide the word-count, session-delta, and version segments in the status bar

### Changed
- **Tab transitions** — switching notebook pages now fades at 120 ms ease instead of snapping
- **Tab hover** — inactive tabs show a subtle background tint on hover
- **Sidebar pane handle** — hover accent is more visible (0.45 alpha) with a slightly wider handle
- **Find bar reveal** — transition extended to 250 ms for a smoother slide
- **Library card selection** — selected cards show a 2 px accent `outline` ring in addition to the background tint
- **Default spell language** — new installs default to `en_CA` instead of `en_US`

### Fixed
- **Unsaved dot clears after git push and auto-save** — `save_all_modified` now fires the title-bar modified callback so the `·` disappears correctly
- **Compile saves first** — the Preview toggle and Recompile button now call `save_current()` before triggering compilation

---

## [0.14.1-dev2] — Editor polish and library improvements

### Added
- **Paragraph focus mode** — new menu item (Ctrl+Shift+D) dims all paragraphs except the one containing the cursor, reducing visual noise during writing
- **User-defined snippets** — Settings → Editor → Snippets tab; add trigger/body pairs that expand on Tab keypress in the editor
- **Compile status shows timing and page count** — status bar now reads "Compiled in X.Xs · N pages" on success, or "Error · X.Xs" on failure; shows "Compiling…" while in progress
- **Title dirty indicator** — window title gains a bullet (·) when the active file has unsaved changes; cleared on save
- **Word count goal** — Settings → Editor → Word Count Goal; non-zero value shows a progress bar in the editor status bar
- **Recent project word count** — library project view header shows total document count and word count for the project
- **Library empty state** — library shows a proper empty-state page when no documents exist or a search returns no results

### Fixed
- **Style/font/size changes now trigger recompile** — clicking a style button, changing the font family, or adjusting font size from the toolbar now correctly recompiles the preview; previously the snapshot could be stale causing the old version to compile
- **High-contrast mode respects light/dark theme** — high-contrast now applies the correct CSS class for the current color scheme; previously switching themes while high-contrast was enabled could show white-on-white text in light mode
- **Library file creation dates** — documents newly added to the library now record the filesystem creation time rather than the import time; a one-time migration corrects existing records
- **Citation tag format** — "Tag from citation" now generates `Lastname, Firstname` format for all BibTeX author name styles

---

## [0.14.1-dev1] — Reliability and startup polish

### Fixed
- **Undo stack no longer wiped by style changes** — applying a citation style, updating template settings when no body marker exists, or accepting autosave recovery no longer silently destroys the undo history; each operation is now one undoable step (Ctrl+Z takes you back to before it)
- **"File reloaded" toast** — when an external change triggers a file reload (file watcher or git sync), a toast notifies that undo history was cleared rather than leaving Ctrl+Z silently broken
- **Ctrl+Y as redo alias** — Ctrl+Y now redoes alongside the existing Ctrl+Shift+Z
- **Atomic autosave writes** — autosave now writes to a `.tmp` file then renames atomically; a crash mid-write can no longer corrupt the previous good autosave
- **Stale autosaves cleared after manual save** — manually saving (Ctrl+S or Save All) now deletes the corresponding autosave entry, preventing false recovery offers on next launch
- **Recovery dialogs serialized** — if multiple tabs have pending recovery on session restore, dialogs now appear one at a time rather than all at once

### Performance
- **Library DB loaded off the main thread** — opening and scanning the library database no longer blocks the GTK main thread on startup; the window now appears immediately and the library is available in the background within a few hundred milliseconds
- **Typewriter scroll debounced** — rapid line crossings (holding Enter, pasting) no longer trigger multiple recenters; the view settles once after 80 ms of no new line changes
- **Heading-based preview sync debounced** — the preview no longer jumps the instant the cursor crosses a section boundary mid-edit; it waits 200 ms for the cursor to settle before scrolling

### UX
- **Tab switching lands focus in the editor** — switching tabs with the keyboard shortcut now moves focus to the new tab's text view; previously required a mouse click to start typing
- **Tab exits the file sidebar** — pressing Tab while the file tree has focus now jumps directly to the editor instead of cycling through toolbar buttons
- **Command palette returns focus on close** — closing the palette (Escape or selecting a command) now returns keyboard focus to the editor
- **Find bar Escape returns focus** — pressing Escape to close the find bar now returns focus to the editor text view

### Fixed
- **Tab close prompts to save unsaved changes** — closing a modified tab now shows a Save / Discard / Cancel dialog instead of silently discarding changes; applies to the X button, middle-click, and right-click "Close tab"
- **File watcher deduplication** — rapid back-to-back external writes to the same file no longer trigger multiple recompiles within the same 250 ms window
- **Background tabs no longer trigger spurious recompile** — the file watcher's "is this file open?" guard now checks all open tabs, not just the active one
- **Git sync conflict shows a clear message** — a merge conflict during pull now shows "Merge conflict — sync aborted" with guidance, instead of raw git error output
- **Work folder change now shows restart notice** — changing the work directory in Settings now tells the user a restart is needed for the change to take effect

---

## [0.14.0] "Lucid Archive" — Library search, hierarchy, and polish

### Added
- **Search across tags and categories** — the search bar in the library now matches tag names and category names in addition to document titles, across every filter
- **New Category button** — sidebar now has a direct "New Category" button (with colour picker) alongside "New Project" and "Manage Tags"; no longer requires opening a document first
- **Two-rank category hierarchy** — categories can now have a parent, enabling groupings like Semester → Class; create subcategories via right-click "Add Subcategory…"; parent categories show a combined doc count across children
- **Set Parent** — move a leaf/standalone category under a parent via right-click "Set Parent…"
- **Category group filter** — clicking a parent category in the sidebar filters to all documents in that category and its children
- **Notes visible in library** — card view shows the first line of a document's notes below the tags; compact view shows the full notes text as a tooltip on hover

### Changed
- **Bulk tagging is now additive** — "Tag…" in the bulk action bar adds the selected tags to each document without erasing tags they already have
- **Delete blocked on parent categories** — deleting a category with subcategories is blocked (button dimmed with tooltip); remove subcategories first
- **Drag-to-parent blocked** — dragging a document onto a parent category shows a toast; drop onto a specific subcategory instead

### Fixed
- **Saving a file not yet in the library now registers it** — auto-save previously did nothing for files that hadn't been added to the library; it now upserts the document first
- **Recently Opened badge matches the list** — the count badge now uses the same LIMIT 30 as the list, so the number is never larger than what's shown
- **Old categories visible in sidebar** — categories assigned before the categories table was introduced now appear correctly in the sidebar after migration
- **Title extraction could abort early** — a `?` in the `#let doc-title` parsing path caused the whole function to return `None` if the `=` was formatted unexpectedly; both title paths now use identical logic
- **App now quits cleanly when library is open** — the library window was an `adw::ApplicationWindow`, keeping the process alive after the main window closed; changed to `adw::Window`

### Performance
- **Database indexes** — added indexes on category, archived/deleted, last_opened_at, modified_at, and both sides of the tag join table; filter switches are faster on large libraries

## [0.13.12] "Amber Index" — Document Library

### Added

- **Document Library** (`Ctrl+L` or Library button in toolbar) — a floating window that serves as the primary document navigator, backed by SQLite at `~/.local/share/zerkalo/library.sqlite`
- **Filter sidebar** — All Documents, Recently Opened, Untagged, Projects, Categories, Tags; Trash and Archive pinned below the scrollable list and always visible
- **Card view and compact view** — toggle between pleasant card layout (title, chips, word count, date) and a single-line compact layout; word count excludes Typst commands, code blocks, and citation tokens
- **Tags** — create tags with 8 preset colours; tag chips on every card use heat colouring (red = most used, yellow = middle, blue = least used); manage and rename tags in Manage Tags
- **BibTeX author import** — import author last names as tags from a `.bib` file; filtered to entries actually cited in the current document
- **Projects** — group documents into named projects; drag to reorder within a project; right-click to rename or delete
- **Categories** — assign a category and colour to any document; drag a document onto a category in the sidebar to assign it; right-click to rename or delete a category
- **Document templates** — "New Document" picks from `.typ` files in `Templates/` in your work dir; falls back to a blank file if none exist
- **Pinned documents** — "Pin to Top" in the context menu; pinned docs sort to the top with a left accent border
- **Trash / soft delete** — "Move to Trash" sends a file to `~/.local/share/zerkalo/trash/`; Trash filter shows trashed docs with "Restore" and "Permanently Delete…" options
- **Archive** — flag-only archiving; archived docs hidden from All and shown under Archive
- **Bulk operations** — Ctrl+click multi-select; action bar slides up with Archive / Tag / Add to Project / Remove
- **Document titles from source** — library titles default to `#let doc-title = "…"` in the file; fall back to filename
- **Sort control** — Modified / Created / Opened / A→Z dropdown
- **Statistics bar** — total doc count, project count, and last-opened document
- **Export** — "Export…" in the doc context menu copies the file anywhere via a save dialog
- **Auto-registration** — files opened in the editor and `.typ` files added externally are registered automatically
- **Notes field** — "Edit Notes…" in the doc context menu stores a multiline note per document

### Fixed

- **Crash when creating a tag** — borrow conflict in `populate_filter_list()` after `borrow_mut()` in the same expression; fixed by dropping the mutable borrow before re-borrowing
- **BibTeX author parser** — fixed trim order (comma before brace), BibLaTeX extended name format (`family=…`), and double-braced organisation names; no longer matches `authorrunning` as the author field

---

## [0.13.12-dev3] — Fix scroll jump after right-click context menu

### Fixed

- **Editor scrolled back to the selected paragraph after dismissing a right-click context menu** — two root causes: (1) `saved_scroll` was not updated when the mouse left the text view after scrolling, so right-clicking elsewhere after a mouse-wheel scroll restored the stale pre-scroll position; (2) GTK's focus-in `scroll_to_mark` snapped to the old cursor position (the selected paragraph) because the cursor wasn't moved on right-click. Fixed by adding `ptr_ctrl.connect_leave` so `saved_scroll` tracks mouse-wheel scrolling, and by placing the cursor at the right-click position (if not inside the active selection) before the context menu opens, making the focus-in snap a no-op.

---

## [0.13.12-dev2] — Fix context menu scroll jump

### Fixed

- **Right-clicking in the editor and clicking away to dismiss the context menu caused the view to jump** — `focus_ctrl.connect_enter` was reading the current scroll position at the moment focus returned, which could already be GTK's snapped (cursor-aligned) value. Fixed by reading from `saved_scroll`/`saved_hscroll` (set by `connect_leave` and the right-click gesture's idle callback) so the pre-right-click position is always what gets restored.

---

## [0.13.12-dev1] — Fix spell check freeze

### Fixed

- **Clicking "Ignore All", "Add to Dictionary", or "Add to Project Dictionary" in the spell check popover froze the UI** — the tag-removal loop scanned every character in the buffer one at a time. Replaced with `forward_to_tag_toggle` iteration, which skips directly between tagged ranges and is O(k) in the number of misspelled-word markers rather than O(N) in buffer length.

---

## [0.13.11] "Steady Gaze" — Fix horizontal view snap on click

### Fixed

- **Clicking in the editor snaps text against the left edge** (simple mode) or **hides text under line numbers** (regular mode) — GtkSourceView5 maintains its own internal hadjustment (separate from the `ScrolledWindow`'s hadjustment) and sets it to exactly `left_margin` on every cursor movement, scrolling the left margin off screen. Diagnosed via a per-frame `add_tick_callback` that reads `view.visible_rect()` directly (bypassing GTK signal timing). Fixed by detecting `visible_rect.x == left_margin` in the tick and resetting the view's hadjustment to 0 before the frame's layout+draw pass, so the user never sees the snapped position.
- **Typewriter scroll snapping text to the left edge** — `scroll_to_iter` with `xalign=0.0` was placing the cursor at the left edge of the viewport on every line change while typing. Fixed by saving and restoring the horizontal adjustment around the call, so typewriter scroll only moves vertically.

---

## [0.13.11-dev6] — Fix crash when changing style twice (spell poll timer SourceId)

### Fixed

- **Crash (panic "Failed to remove source") when changing style a second time** — the spell-check poll timer uses `glib::timeout_add_local`, which auto-removes the GLib source when the callback returns `ControlFlow::Break`. The `spell_poll_timer` RefCell still held the now-dead `SourceId`. The next `connect_changed` (triggered by the second style change) called `id.remove()` on it, which panicked because the source no longer existed. Fixed by clearing `*pt2.borrow_mut() = None` inside the poll callback before returning `Break`, mirroring the pattern used by all the debounce timers.

---

## [0.13.11-dev5] — Fix borrow held across spell-tag removal in set_spell_enabled

### Fixed

- **Borrow violation in `set_spell_enabled`** — when disabling spell check, `self.state.borrow()` was held while calling `clear_spell_tags()` on each tab's buffer. `clear_spell_tags` calls `remove_tag_by_name`, which fires the `tag-removed` signal and can cascade through GtkSourceView's internal signal handlers back into Zerkalo code that needs a conflicting borrow. Fixed by collecting the buffer list in a scoped block and releasing the `state` borrow before any GTK tag operations.

---

## [0.13.11-dev4] — Fix crash when changing style (borrow held across GTK tag ops)

### Fixed

- **Crash (SIGABRT) when changing the editor style** — three separate borrows were held across GTK operations that cascade through GtkSourceView signals:
  - `apply_simple_mode_tag(&buffer, *self.simple_mode.borrow())` — the `Ref<bool>` temporary lives until the end of the statement (after `apply_simple_mode_tag` returns), spanning `buffer.remove_tag()` / `buffer.apply_tag()` calls that emit signals. Fixed at 8 call sites by extracting the bool before the call: `{ let sm = *self.simple_mode.borrow(); apply_simple_mode_tag(&buffer, sm); }`.
  - `spell_checker` borrow held in `connect_changed` closure while calling `clear_spell_tags()` → `buffer.remove_tag_by_name()`. Fixed by scoping the borrow to extract `enabled: bool`, releasing it before the tag removal call.
  - `self.entries.borrow()` in `BibPopup::show_filtered` held across `append_row`, `select_row`, and `popover.popup()`. Fixed by collecting matched entries into an owned `Vec<BibEntry>` inside a scoped block, releasing the borrow before all GTK widget operations.

---

## [0.13.11-dev3] — Fix crash in LSP poll timer (borrow held across GTK ops)

### Fixed

- **Crash (SIGABRT) when typing while tinymist is running** — the 400ms LSP poll timer held `lsp_client.borrow()` across calls to `mark_diagnostics()` and `show_lsp_completions()`. Both functions call GTK buffer operations (`create_source_mark`, `popover.popup`) that cascade through GtkSourceView signals and re-enter Zerkalo callbacks that try to borrow `lsp_client` again → `BorrowError` panic. Fixed by extracting all LSP data (`poll()`, `poll_completion()`) in a scoped borrow block, releasing the borrow, then performing all GTK operations.

---

## [0.13.11-dev2] — Fix crash when LSP completion popup appears during typing

### Fixed

- **Crash (SIGABRT) when typing in the code editor** — `show_lsp_completions` held `state.borrow()` while calling `lsp_popup.show_items(...)`, which calls `popover.popup()`. That popup show triggers GTK layout, which cascades through GtkSourceView signals and re-enters a Zerkalo handler that tries a conflicting borrow → `BorrowError` panic. The crash manifested when tinymist responded with completions during or shortly after typing. Fixed by collecting all tab data in a scoped borrow block, releasing the borrow, then performing all GTK popup operations.

---

## [0.13.11-dev1] — Professor/course fields, more crash fixes

### Added

- **Professor / Instructor field on the title page** — new field in the template dialog (under Course Code). Persisted in the `.zerkalo.toml` sidecar. Rendered on title pages for all academic styles (MLA, APA, ASA, Harvard, Chicago, Turabian, SBL, Default).

### Fixed

- **Crash (SIGABRT) when editing a freshly created template file** — the undo/redo toolbar buttons held `state.borrow()` while calling `tab.buffer.undo()` / `tab.buffer.redo()`. Those calls fire `changed`, which cascades through GtkSourceView (`source-mark-updated`) and re-enters Zerkalo handlers that try a conflicting borrow → `BorrowError` panic. Fixed by cloning the buffer handle out of the state borrow scope, then calling `undo()`/`redo()` after the borrow is released.
- **Same pattern eliminated** from `apply_simple_mode_to_buffer`, `apply_word_wrap`, `apply_show_whitespace`, `apply_tab_width`, `apply_line_spacing`, and `apply_style_scheme` — all previously held `state.borrow()` while calling GTK buffer/view ops that can emit signals.

---

## [0.13.10] "Steady Quill" — Crash fixes and faster dev builds

### Fixed

- **Crash (SIGABRT) when typing** — two separate RefCell double-borrow crashes eliminated. The `connect_changed` handler, `mark_saved`, and `save_all_modified` called `set_visible` / `update_property` while holding `state.borrow_mut()`; `mark_diagnostics` and `clear_diagnostic_marks` called GTK buffer ops while holding `state.borrow()`. In both cases, GTK fires synchronous signals that cascade through GtkSourceView and re-enter Zerkalo callbacks that try a conflicting borrow, causing a `BorrowError` panic. All fixed by releasing the borrow before any GTK calls.
- **Clicking to dismiss the spell popover no longer jumps the document** — fixed a race between GTK's focus-leave handler and the idle-based scroll restore that was saving and restoring the wrong scroll position.

### Internal

- Flatpak manifest split into `zerkalo-deps` (all cargo deps, cached) and `zerkalo` (app crate only). Dev builds now recompile only the `zerkalo` crate (~30 s vs ~3 min) when `Cargo.lock` is unchanged.

## [0.13.10-dev8] — Fix scroll jump when dismissing spell popover (root cause)

### Fixed

- **Clicking to dismiss the spell popover no longer jumps the document** — the root cause was a race between GTK's focus-leave handler and our idle-based scroll restore. When right-clicking, GTK's button-3 handler snaps the scroll to the cursor before our idle can restore it. `focus_ctrl.connect_leave` fired during that window and saved the snapped (wrong) position into `saved_scroll`. When the popover was dismissed and the view regained focus, `focus_ctrl.connect_enter` restored from that wrong position, causing the jump. The fix: the right-click idle that restores scroll now also writes the correct position back into `saved_scroll`, so `focus_ctrl.connect_enter` always has the right value regardless of when `focus_leave` fired.

## [0.13.10-dev7] — Fix typing delays: move spell check off main thread, cancel stale timers

### Fixed

- **Typing no longer stalls or feels choppy** — the debounced spell check was calling `wait_with_output()` (synchronous hunspell subprocess) directly on the GTK main thread, blocking the event loop for 50–200 ms every 700 ms. The spell check now runs in a background thread (same pattern as `recheck_all_buffers`); the main thread only does a non-blocking `try_recv()` poll every 50 ms.
- **Timer accumulation eliminated** — the word count (300 ms), project word count (5 s), comment highlight (500 ms), and spell check (700 ms) debounce timers each now cancel the previous pending timer before adding a new one (`SourceId.remove()`). Previously, every keystroke added a new timer to the GLib event loop without removing the old ones, so after rapid typing thousands of pending timers had to be iterated on every event loop tick.

## [0.13.10-dev6] — Fix spell menu not appearing (move to connect_pressed)

### Fixed

- **Spell correction popover now reliably appears on right-click** — GtkSourceView processes button-3 internally and may grab the pointer before the release event reaches our gesture, so `connect_released` was silently never firing. The entire spell menu handler is now in `connect_pressed`, which always fires before any widget-level event handling.

## [0.13.10-dev5] — Fix scroll jump when dismissing spell popover

### Fixed

- **Clicking outside the spell popover no longer jumps the editor** — the `connect_closed` handler was forcing the scroll back to the right-click position after dismissal, which conflicted with wherever the user clicked. Popover close now only unparents; scroll position is not touched.
- **Left-click navigation no longer suppressed** — the idle scroll restore is now only queued when the editor is actually gaining focus (no-focus → focused). When the view already has focus, left-click is intentional navigation and the view scrolls to the cursor normally.

## [0.13.10-dev4] — Fix spell correction popover blocked by gesture conflict

### Fixed

- **Spell correction popover now appears on right-click** — the `GestureClick(button=0)` gesture added for scroll-snap suppression was stealing the button-3 sequence (GTK4 processes last-added controllers first), preventing the spell menu gesture's `connect_released` from ever firing. Changed to `button=1` (left-click only) so the right-click spell gesture retains ownership of button-3 sequences.
- **Right-click scroll snap suppression** — the idle scroll restore is now queued directly in the right-click gesture's `connect_pressed`, so right-clicks also suppress the viewport snap even when the editor already has focus.

## [0.13.10-dev3] — Fix right-click scroll jump (already-focused case) and popover position

### Fixed

- **Right-click no longer jumps to the top of the document** — the previous fix only suppressed the snap when the view gained focus; if the view already had focus, GTK's right-click handling could still call `scroll_mark_onscreen` without firing a focus-in event. Every button press now queues an idle scroll restoration unconditionally.
- **Spell correction popover appears at the click position** — the popover rect now uses the viewport-relative coordinates captured at press time rather than `buffer_to_window_coords`, which was computed after the scroll had already snapped and therefore gave the wrong position.

## [0.13.10-dev2] — Fix preview flicker, right-click scroll jump, and spell menu

### Fixed

- **Preview pane shadow no longer flickers** — the auto-fit path now computes the correct zoom before the single redraw instead of doing an intermediate render at the old zoom level followed by a second render with the corrected zoom.
- **Right-clicking in the code area no longer jumps to the top of the document** — the spell-correction popover handler now captures the buffer position and scroll offset at button-press time (before GTK's focus-in handler can snap the viewport to the cursor), so right-clicking anywhere in the document no longer causes the viewport to snap.
- **Spell correction popover now appears at the correct word** — previously, the popover's position and word lookup used the widget coordinates from `connect_released`, which were wrong after the focus-snap; both now use coordinates captured at `connect_pressed`.
- **Mouse text selection jumps reduced further** — `saved_scroll` is now updated on every button press (via a `GestureClick` with button=0), not just on pointer-enter. This ensures the scroll position used for the focus-snap restoration is always current, even when the user scrolls within the editor between enters.

## [0.13.10-dev1] — Fix export log output (capture stdout alongside stderr)

### Fixed

- **Export log now shows the actual error** — `run_command_logged` previously only captured stderr; pandoc (and its Typst subprocess) may write error messages to stdout. Both streams are now captured concurrently so the log pane always reveals what went wrong.

---

## [0.13.9] "True Shore" — Mouse selection, word count, export, and paragraph spacing

### Added

- **Running header** — new "Running Header" row in the template dialog Layout tab. Options: None, Title, Author, Current section (auto-matched to the nearest H1), Title · Author, Title · Section, Author · Section, Author · Title. Saved in the sidecar and restored when reopening template settings.

### Fixed

- **Mouse text selection no longer causes wild viewport jumps** — GTK's built-in focus-in behaviour calls `scroll_mark_onscreen(insert)` when the text view gains keyboard focus, snapping the viewport to the cursor's old position even when the user had scrolled elsewhere. The scroll position is now saved when the pointer enters the editor and restored (via idle) after the focus-in snap fires, so the view stays where the user was reading. Covers both the first-click case and re-entry after clicking away.
- **Scroll margin idle no longer disrupts drag selection** — the cursor-follow idle (keyboard typing only) is skipped when a selection is active or when the cursor is more than one viewport height outside the visible area.
- **Status bar no longer shows "N words selected" when nothing is selected** — when clicking to deselect, GTK moves the `insert` mark before `selection_bound`, creating a momentary ghost selection; a second `connect_mark_set` handler now fires when `selection_bound` catches up and clears the label.
- **Word count (status bar and document statistics) no longer inflates with Typst code, citations, or bibliography** — ZERKALO-STYLE and ZERKALO-TEMPLATE blocks are stripped before counting; structural directives (`#set`, `#show`, `#let`, `#import`, `#include`) are skipped to end-of-line. Document statistics window now uses the same clean count for words, characters, paragraphs, sentences, and reading time.
- **HTML, DOCX, ODT, LaTeX, and EPUB export no longer fail** — heading show rules injected by the template dialog used `it.numbering`, which Typst's non-PDF export pipeline does not support. Counter display is now injected only when heading numbering is enabled, using the format string directly. Existing documents are migrated automatically on open and patched transparently when exported via pandoc.
- **Uniform paragraph spacing in all double-spaced styles** — Chicago, SBL, Turabian, Harvard, MLA, APA, ASA now set `spacing: 1em` to match `leading: 1em`, giving true uniform double-spacing between paragraphs.

---

## [0.13.8] "Still Water" — Template dialog redesign, preview startup fix, release notes

### Fixed

- **Preview always matches the editor on startup** — removed the conflicting second restore path in `build()`; `open_initial_file()` now owns the full session restore, and a deferred `idle_add_local_once` pins the preview to the active editor file after the event loop starts.
- **Release notes window too wide** — title/heading labels use `set_ellipsize(End)` (their minimum width was propagating through `adw::Clamp` and forcing the window wider); bullet labels use `WrapMode::WordChar` and `Align::Fill`; scroll has `hscrollbar_policy(Never)`.
- **Drafting package compile errors** — `@preview/drafting:0.2.2` removed from Packages tab; conflicts with Typst 0.14 `*` imports.
- **Project root used at startup when toggle was off** — `on_page_switch` now gates `configured_root` behind `proj_mode_active`; root from a previous session can no longer hijack the preview.

### Changed

- **Template dialog redesigned** — tab sidebar runs the full window height with no content above it; "Template" is the first tab and contains the starting-template gallery; Quick Settings removed; dialog default width doubled to 1240 px.

---

## [0.13.8-rc4] — Release notes width (partial fix)

### Fixed

- **Release notes window too wide** — wrapped the body in `adw::Clamp` with `maximum_size = 460`. GTK4 labels with `set_wrap(true)` still request their full natural (unwrapped) width, which forces the window to expand; Clamp caps the natural-width request so labels wrap within the window rather than pushing it wider.

---

## [0.13.8-rc3] — Preview startup fix (definitive); release notes wrapping

### Fixed

- **Preview startup mismatch** — removed the conflicting `build()` restore path that was opening `recent_files[0]` separately from the session restore. `open_initial_file()` now handles the sole restore; after the event loop starts, an `idle_add_local_once` explicitly sets the preview root to whatever file the editor is showing and triggers compile. This fires last, after all `on_page_switch` compiles, guaranteeing the preview always matches the editor.
- **Release notes text too wide** — shortcut key column reduced from 22 to 16 chars; description column now wraps with `WrapMode::WordChar` and fills the row width.

---

## [0.13.8-rc2] — Template dialog redesign; preview startup fix; release notes width

### Fixed

- **Preview shows wrong file on startup** — project mode is now off by default; `on_page_switch` only uses the configured root file when the project toggle is actively ON. Previously the root from a prior session would cause the preview to show a stale file even though the editor opened a fresh one.
- **Release notes text too wide** — welcome window reduced to 460 px; all body labels now wrap with `WrapMode::WordChar`; `hscrollbar_policy` is `Never`.

### Changed

- **Template dialog fully redesigned** — the tab sidebar now runs the full window height with no content above it. "Template" is the first tab and contains the starting-template gallery (preset list + live preview). Quick Settings panel removed. All five settings tabs (Document, Layout, Sections, Languages, Packages) remain.
- **Drafting package removed from Packages tab** — `@preview/drafting:0.2.2` exports conflicting names in Typst 0.14. Removed until a compatible version is available.

---

## [0.13.7] — Project controls, cursor sync, build log, Simple Mode polish

### Added

- **Project toggle in status bar** — a "project" toggle (default OFF, left of the SIMPLE button) reveals inline root-file controls: current root filename, "Set…" picker, and "✕" clear. Root controls no longer require the file-tree right-click menu.
- **Bib file picker** — folder-open button in the Citations sidebar header to select a `.bib` file directly; active filename shown in the header.
- **Reverse sync** — moving the cursor in the editor scrolls the preview proportionally to the cursor position (debounced 300 ms).
- **Compile elapsed timer** — the spinner shows "Compiling… Ns" updating every 500 ms while the compiler runs.
- **Build Log panel** — a collapsible section below the error panel shows raw Typst stderr on compile failure.
- **Compile status label** — shows "✓ N pages · X.Xs" on success and "✗ X.Xs" on error.
- **Help toggle** — the preview toolbar now has a labelled "Help" toggle instead of an icon-only `?` button.

### Changed

- **Simple Mode** — the line-number gutter is hidden; text gains a 40 px left margin; the `// ── Document body` marker comments are now hidden alongside the preamble; the format bar auto-enables when Simple Mode is activated.
- **Root-file suggestion banner** — the "main.typ detected — set it as root?" banner above the preview only appears when the project toggle is ON, never on startup.
- **Draft/Final toggle hidden** — removed from the status bar for now (compile-profile functionality preserved internally).
- **Word wrap button** — removed from the breadcrumb toolbar; still configurable in Settings.

### Fixed

- **Crash on cursor move** — `SourceId::remove()` panics in glib 0.18 when the debounce timer has already auto-fired; replaced with generation counter pattern.
- **Right-click no longer jumps to top** — spell-check context menu no longer resets scroll position.
- **What's New text wrapping** — release notes window no longer scrolls horizontally.

---

## [0.13.6] — Search toggle, font dropdown, preview stability

### Added

- **Compile button in header** — new refresh icon button beside the Preview toggle triggers an immediate compile without toggling preview visibility.

### Changed

- **Auto compile is now the default** — new installs start in Auto mode (reverted from manual-only introduced in rc9).
- **Search toggle now bold when active** — the "search" button in the status bar uses bold text when the find bar is open, matching the other toggle buttons; no longer invisible when off.
- **Font dropdown wider** — minimum width increased to 260 px with natural-width propagation so font names are never truncated.

### Fixed

- **Preview scroll jumping** — eliminated a double-scroll-restore race in auto-fit mode that caused the preview to jump to a different position after each recompile.
- **31 compiler warnings resolved** — `#[allow(dead_code)]` / `#[allow(deprecated)]` attributes placed on scaffolded APIs and the GTK 4.10 colour lookup call.

---

## [0.13.6-rc9] — Performance, format bar, and colour polish

### Added

- **Font dropdown uses Font Management list** — the format bar font popover now shows only the fonts enabled in the Font Management dialog, wrapped in a scrollable list.
- **More font sizes** — 18pt, 20pt, and 24pt added to the size dropdown.
- **Table grid cells now visible** — cells in the insert-table picker have a border and background; hovering highlights the full selected range in accent colour.
- **Custom table size input** — a rows × cols entry with Insert button below the grid allows inserting tables of any size.

### Changed

- **Manual compile default** — `manual_compile_only` now defaults to `true`; auto-compile is disabled out of the box for a snappier editing experience.
- **Word count debounced** — word count label updates at 300 ms after the last keystroke instead of on every change; project word count tooltip updates at 5 s (it was reading all project files from disk on every keystroke).
- **Comment highlights debounced** — full-buffer comment scan runs 500 ms after the last change instead of every idle frame.
- **LSP status dot colours theme-aware** — green/red dots adapt to light vs. dark mode instead of using fixed dark-mode hex codes.
- **Comment highlight colour follows accent** — comment paragraph background uses the user's chosen accent colour instead of a hardcoded blue.
- **Current-line highlight** — alpha raised from 0.06 → 0.10 for better visibility.
- **Syntax highlighting scheme** — `kate` (light) and `monokai-extended` (dark) are tried first before Tango/Adwaita, giving better keyword contrast in most themes.
- **Typst citation/label markup colour** — `@citations` and `<labels>` now map to `def:preprocessor` for a more distinctive colour in GtkSourceView themes.

---

## [0.13.6-rc8] — Warning cleanup

### Fixed

- Removed unused `bracket_depth` closure left over from an earlier version of the template body-splice function.
- Removed dead grouping loop (`groups`, `last_file`) from the error panel that was superseded by the single-pass file-header approach.
- Dropped redundant `search_entry` and `search_text` struct fields from `ErrorPanel`; the values are kept alive by the GTK widget hierarchy and closure captures respectively.

---

## [0.13.6-rc7] — Error panel improvements 2

### Added

- **Error panel search filter** — a filter entry above the error list narrows rows in real time by matching against the error message text.
- **Error deduplication** — identical errors (same file, line, and first message line) are collapsed to a single row, eliminating noise from repeated includes.
- **Source context snippet** — each error row shows the offending source line in a monospace dim label so the problem is visible without switching to the editor.
- **File group headers** — when errors span multiple files, a dim filename label separates each file's group, making multi-file projects easier to navigate.
- **Last clean compile timestamp** — when errors clear, a dim "Last clean compile: HH:MM" note appears at the bottom of the panel so the user knows how long they were broken.
- **Save error log button** — a save icon in the panel header writes the current error log to `~/.local/share/zerkalo/error_log.txt` and confirms with a toast.
- **Ctrl+E shortcut** — focuses the first visible error row in the panel and selects it; makes keyboard-only navigation to errors practical.
- **Export-done callback** — app_window shows a toast with the exact saved path after the error log is exported.

### Changed

- **Search bar above the list** — replaces the previous header-only layout; the filter applies immediately as you type.

---

## [0.13.6-rc6] — Error panel improvements

### Added

- **Error breakdown in header** — the error panel header now reads "Compile Errors — 2 errors, 1 warning" instead of a bare count, separating compile from LSP diagnostic sections.
- **Collapsible error list** — a chevron button in the error panel header collapses the list while keeping the header and count visible; expands automatically when new errors arrive.
- **Copy button per error row** — each error row has a clipboard icon that copies the full message and location text to the clipboard.
- **Jump-to-error button per row** — a go-to icon button makes the jump action explicit and discoverable alongside the existing row-activation shortcut (Enter key).
- **Keyboard navigation in error list** — selection mode changed to Browse so rows receive keyboard focus and can be activated with the Enter key.
- **Try-Fix button for syntax errors** — "unexpected end of file" errors show a "Fix" button that counts unmatched brackets/braces and appends the missing closers as a single undoable edit.
- **"Stuck?" trend indicator** — after three consecutive compiles with the same error, the header shows "Stuck?" with a tooltip of common remediation steps.
- **Error count in window title** — the application window title shows "(N errors, M warnings)" while compile errors are present; clears on successful compile.
- **Compile vs LSP section labels** — compile errors use the header "Compile Errors"; LSP diagnostics use "Diagnostics", so the two are never conflated.

### Changed

- **Success toast on error recovery only** — the "Compiled successfully" toast is now suppressed for routine clean compiles; it appears only when recovering from a previous error state, reducing notification noise.
- **Enrichment hints shown inline** — the first line of an enriched error is the title; additional hint lines appear below it in a smaller dim style, replacing the previous single-label approach.

---

## [0.13.6-rc5] — Accessibility pass 2

### Added

- **Focus trap in format bar popovers** — table, font, and size popovers now call `grab_focus()` on open so keyboard users land inside the popup immediately. All three also set `autohide(true)` so Escape dismisses them without a mouse click.
- **Restore focus on popover close** — when any format bar popover closes, focus returns to the editor text view automatically.
- **`aria-pressed` on status bar toggles** — focus, format bar, autocorrect, and simple mode toggles now update `AccessibleState::Pressed` (true/false) so screen readers announce the button's on/off state.
- **Editor `aria-label` and `multiline` role** — each editor view now declares itself as "Document editor" with `Property::MultiLine(true)`, giving AT enough context to describe it as a multi-line editing area.
- **Error row severity labels** — the ✗ and ⚠ severity icons in each error row now carry `Property::Label("Compile error")` / `"Compile warning"` so screen readers pronounce the severity in plain language.
- **Alt+Enter spell suggestions** — pressing Alt+Enter while the cursor is on a misspelled word opens the spell-suggestion popover with focus already inside it, providing a keyboard equivalent to right-click for spell correction.
- **Reduced-motion support** — on startup, Zerkalo checks `gtk_enable_animations()`. When GNOME "Reduce Animations" is enabled, all CSS transitions and animations are suppressed via an application-priority override.
- **Tab accessible label tracks unsaved state** — when a tab becomes modified, its accessible label changes to "filename — unsaved"; on save, it reverts to the bare filename, so screen reader users know about unsaved files without relying on the coloured dot.

---

## [0.13.6-rc4] — Accessibility pass 1

### Added

- **Screen reader labels** — all icon-only buttons (Bold, Italic, table, figure, undo, redo, format bar toggle, focus toggle, autocorrect, simple mode) now have `aria-label` equivalents via `update_property(Property::Label(...))`.
- **Table grid cell labels** — each cell in the 8×8 table picker announces its size (e.g. "3×4 table"); label updates as the user hovers so AT tracks the selection.
- **Preview keyboard navigation** — the preview pane now accepts keyboard focus. `+`/`=` zoom in, `-` zoom out, `0` fit-to-width, `Space`/`Shift+Space` scroll a page down/up.
- **Error live region** — the error panel includes a visually-hidden `AccessibleRole::Status` label. When compile errors appear, it announces the count and first error message to screen readers without requiring focus to move.

### Changed

- **Status bar toggle contrast** — inactive status bar toggles now render at 70 % opacity (up from `dim-label`'s ~40 %) and reach full opacity on hover or focus, improving readability and meeting WCAG AA contrast for interactive controls.

### Fixed

- **Duplicate table grid handler** — removed the redundant pre-ep stub `connect_clicked` on each grid cell that closed the popover but discarded its row/col values. Only the real insertion handler (which uses `ep.active_view_buffer()`) now fires.

---

## [0.13.6-rc3] — Format bar power features and header cleanup

### Added

- **Format bar: font and size dropdowns** — right-aligned dropdowns change the document body font and font size via the sidecar, regenerating the template immediately.
- **Format bar: Insert Table** — hover an 8×8 grid to pick dimensions, click to insert a Typst `#figure(table(...))` block.
- **Format bar: Insert Image** — opens a file dialog; inserts `#figure(image(...))` with width and caption placeholder.
- **Focus toggle** — moved from the header bar to the status bar (same bold/regular toggle formatting as other status bar controls).

### Changed

- **Preview button** — replaced the "suggested-action pill" compile button with a flat "Preview" label that is bold when the preview pane is visible and regular when hidden. Clicking it toggles the pane and triggers compile on show.
- **Sidebar: Structure label removed** — the "Structure" heading above the outline panel has been removed.

### Fixed

- `set_filters` API: wrapped `&filters` in `Some(...)` for gtk4 0.7 compatibility.
- Deprecated `style_context()` call in table grid replaced with `queue_draw()`.

---

## [0.13.6-rc2] — Popup and format bar fixes

### Fixed

- **Citation and LSP completion popups** — double-click and Enter now correctly insert the selected item. Single-click now selects without inserting (natural autocomplete UX). Previously, single-click activated and double-click had no distinct handler.
- **Format bar toggle** — state is now read from the widget, so toggling works correctly when `format_bar_visible = false` is loaded from config.
- **Bold/Italic toolbar buttons** — rewritten to match Ctrl+B/I exactly: restores selection on inner text after unwrapping, places cursor between paired markers when inserting with no selection.
- **Heading buttons** — clicking the same heading level a second time removes the heading (toggle off).
- **Ghost text placeholder** — empty buffers now show a dim hint label (via GTK Overlay) that disappears on the first keystroke.

---

## [0.13.6-rc1] — New-user UX pass

### Added

- **Formatting toolbar** — Bold, Italic, H1, H2, H3, and page-break buttons appear above the editor. The toolbar can be hidden with the new "format bar" toggle in the status bar (default on); the setting persists across sessions.
- **First-run welcome screen** — new installs see a layout diagram and getting-started guide instead of the "What's New" list; returning users see What's New as before.
- **Auto-detect bibliography** — when no `.bib` file is configured, Zerkalo scans the project folder and loads the first `.bib` it finds automatically, showing a toast notification.
- **Template gallery auto-preview** — the first preset is previewed immediately when the gallery opens, so users see what the dialog does without having to click.

### Changed

- **Citation popup** — rows now lead with a bold "Smith et al., 2019" label so authors can scan by name, with title and `@key` below as secondary context.
- **Citation search** — the `@` popup now matches against author name and title in addition to the BibTeX key.

---

## [0.13.5] — 2026-06-09

### Fixed

- **Percent-decode URI**: non-ASCII paths (Cyrillic, spaces, etc.) were silently corrupted when opening files from the file manager — bytes were now collected correctly as `Vec<u8>` before UTF-8 conversion.
- **Autosave key stability**: `path_key` in `auto_save.rs` now uses FNV-1a 64-bit hash instead of `DefaultHasher`, so recovery files survive Rust version upgrades.
- **Compile-stats cache**: stats are now kept in an in-memory `OnceLock<Mutex<>>` and flushed to disk only every 10 compiles, eliminating per-compile file I/O.
- **Writing streak**: streak no longer resets to 0 before the first write of the day — if today has no entries yet the count starts from yesterday, surviving until midnight.
- **Git pull --rebase failure**: if `pull --rebase` fails, `git rebase --abort` is now called to restore a clean state and the remote is skipped instead of pushing a diverged commit.
- **Preview drop shadow**: shadow rectangles were expanding past the page edge on wide viewports — shadow drawing now uses the rendered page width, not `max(page, canvas)`.
- **Progress bar timer leak**: rapid recompiles no longer stack up multiple pulse timers; the previous `SourceId` is cancelled before spawning a new one.
- **Tab switch spurious recompile**: switching back to an already-compiled tab no longer re-triggers compilation when the content hasn't changed (per-file content hash).
- **Idle autosave blocked by errors**: autosave was silently skipped when the last compile produced errors; that guard is removed — autosave always runs on idle.
- **LSP diagnostic flicker**: clearing diagnostics on `did_change` was causing a one-frame flicker; panel now waits for 3 consecutive empty polls (~1.2 s) before hiding the indicator.
- **Multiple startup tool alerts**: missing `tinymist`/`pandoc`/`git` alerts were stacked as separate dialogs — they now appear as one combined alert.
- **Open-dropdown delete**: files are now moved to system trash via `gio::File::trash()` instead of permanently deleted with `std::fs::remove_file`.
- **New document default**: new file placeholder is now `= Title\n\n` (valid Typst heading) instead of `// New document\n\n`.
- **Save As**: dialog now pre-fills `untitled.typ`, restricts the file filter to `.typ`, and auto-appends the extension if the user omits it.
- **Update Template Settings no-op**: menu item now shows an alert when no file is open instead of silently doing nothing.
- **File tree delete**: now asks for confirmation before trashing a file (matching the open-dropdown behaviour).

### Changed

- **Simple Mode first-run dialog removed**: the modal alert explaining Simple Mode is gone; the same information is now in the Welcome window under a "Simple Mode" section, so it's readable at any time without interrupting the writing flow.
- **Welcome → Setup Wizard chaining**: the two startup dialogs no longer run on independent timeouts (which could race). The Setup Wizard now opens only after the Welcome window is dismissed via its "Get Started" button.
- **Welcome window Quick Start text**: corrected "the preview updates as you type" to "Press Ctrl+S to save and compile — the preview updates immediately" (accurate for the default `compile_on_save = true` behaviour).

## [0.13.5-rc3] — 2026-06-09

### Fixed

- **Completion popup arrow-key navigation** now skips hidden (filtered-out) rows correctly.
- **Escape in completion popup** now deletes the typed `#word` back to before the `#`, matching standard editor behaviour.
- **Completion popup appears immediately** when `#` is typed using built-in snippets; LSP results are merged in when they arrive (~150 ms later).
- **Completion popup no longer steals focus or blocks typing** (`autohide: false`; focus stays in the editor).
- **Completion popup no longer covers the cursor** (above/below logic, same as citation popup).

## [0.13.5-rc2] — 2026-06-09

### Added

- **Completion popup client-side filter**: popup now shows all completions when `#` is typed; as you type further letters the list filters and refocuses to the first match — no more replacing the whole list on each keystroke.
- **Numbering format selector**: Sections tab gains a "Numbering Format" ComboRow (Decimal 1.1.1., IEEE Roman I.A.1., Alpha a.a.a.) that appears when "Numbered Headings" is on.
- **Preview Code button**: header bar of the template dialog now has "Preview Code…" — shows the generated Typst preamble in a read-only window before applying.

### Changed

- **IEEE/GOST/Vancouver numbering now user-controlled**: the `#set heading(numbering:)` directive is no longer hardcoded inside the heading style strings; the "Numbered Headings" toggle (which defaults to ON for IEEE, GOST, Vancouver) drives it, so users can now disable IEEE's Roman-numeral numbering via the toggle.
- **Heading numbers now actually render**: custom `#show heading` rules now include `#if it.numbering != none [#context counter(heading).display(it.numbering)#h(0.3em)]` before the body, so turning on numbering actually shows numbers. Fixes GOST and Vancouver too.
- **Outline panel icons**: "Outline" and "Symbols" segmented buttons now use 20 px symbolic icons (`view-list-symbolic` / `input-keyboard-symbolic`) instead of text labels.

## [0.13.5-rc1] — 2026-06-09

### Added

- **Vancouver citation style**: new style option with numbered headings and Vancouver bib output.
- **Font size selector**: template dialog now has a 10/11/12/14 pt selector in the Typography section.
- **Numbered headings toggle**: Sections tab now has a "Numbered Headings" switch (1. 1.1 …).
- **#lorem() word count**: `#lorem(N)` is now counted as N words in section WC (breadcrumb) and outline panel word counts.
- **App screenshot**: added screenshot for GNOME Software / Discover.

### Changed

- **GOST style renamed**: "GOST 7.32" → "GOST R 7.0-5 (numeric)" throughout; bib style correctly uses `gost-r-705-2008-numeric` (was incorrectly falling back to APA).
- **Abstract preservation**: Update Template dialog now reads the abstract the user has typed directly in the `.typ` file; that text wins over the sidecar.
- **Codly package version**: bumped to 1.3.0; showybox to 2.0.4; gentle-clues to 1.2.0; drafting to 0.2.2.
- **Window title priority**: `#let doc-title = "..."` template variable is now checked before the first `= Heading` when setting the window title.

### Fixed

- **Preview no longer scrolls on mouse click**: clicking in the editor no longer jumps the preview; only keyboard navigation (typing) triggers the scroll-to-section.
- **LSP completion popup closes on click-away**: clicking outside the popup now dismisses it (autohide re-enabled).

---

## [0.13.4] — 2026-06-09

### Added

- **Ctrl+B / Ctrl+I**: wrap selection in `*bold*` / `_italic_` Typst markup; pressing again strips the markers.
- **Ctrl+Shift+E**: export PDF directly to the document folder with no dialog. Shows a toast on completion.
- **Section word count**: breadcrumb bar shows `§ N` word count for the heading section under the cursor.
- **Compile progress stripe**: thin pulsing bar at the bottom of the header bar while a compile runs.
- **Citation panel single-click**: clicking a reference in the sidebar inserts `@key` immediately (was double-click).
- **Window title from document**: header shows the Typst `title:` metadata, falling back to first `= Heading`, then filename.

### Improved

- Preview scroll position preserved across recompiles — no more jumping to the top on every compile.
- Preview page shadows: soft drop shadow behind each page on the gray canvas.
- Status bar separators: thin vertical dividers between control groups.
- Modified-dot indicator on tabs now renders in the accent color.
- Citation popup: no longer steals focus while typing a key; positions above/below cursor correctly; suppresses compile errors while the popup is open; shows full bibliography list.
- GOST bibliography style corrected to `gost-r-705-2008-numeric` (the actual bundled identifier).
- Breadcrumb separator changed from `›` to `/`.
- Style button no longer shows a dropdown arrow.
- "Developer mode" renamed to "Experimental mode" in settings.
- Auto-compile no longer halts after typing `@` when no bib matches are found.

---

## [0.13.4-rc8] — 2026-06-09

### Improved

- Section word count (`§ N`) moved from status bar to breadcrumb bar, appearing between the heading path and the word-wrap button.

---

## [0.13.4-rc7] — 2026-06-09

### Added

- **Ctrl+B / Ctrl+I**: wrap selection in `*bold*` / `_italic_` Typst markup; pressing again on an already-wrapped selection strips the markers.
- **Section word count**: status bar shows `§ N` word count for the heading section under the cursor; updates only when the cursor crosses a line boundary.
- **Compile progress stripe**: thin pulsing bar appears at the bottom of the header bar when a compile is running; disappears on completion.

### Improved

- **Preview page shadows**: each page now has a soft three-layer drop shadow against the gray canvas background.
- **Status bar separators**: thin vertical separators group the left controls from the right word-count block.
- **Modified-dot color**: the tab modified indicator (`●`) now renders in the accent color instead of the default foreground.

---

## [0.13.4-rc6] — 2026-06-09

### Added

- **Ctrl+Shift+E**: exports PDF directly to the document's own directory, no dialog. Shows "Exporting PDF…" toast while compiling, then success/error toast.
- **Window title from document**: header title now shows the Typst `title:` metadata field, falling back to the first `= Heading`, then the filename.
- **Citation panel single-click insert**: clicking once in the Citations sidebar now inserts `@key` at the cursor (was double-click).

---

## [0.13.4-rc5] — 2026-06-09

### Fixed

- Auto-compile no longer dies after typing `@`: `bib_active` flag is now cleared unconditionally on dismiss, and set only if the popup actually shows (previously stayed `true` when no bib matches were found, permanently suppressing compile).
- GOST 7.32: corrected bibliography style name to `gost-r-705-2008-numeric` (Typst's actual bundled identifier).

---

## [0.13.4-rc4] — 2026-06-09

### Fixed

- Citation popup: when appearing above the cursor, the bottom of the popup now lands at the cursor line's top edge — the cursor line is fully visible.

---

## [0.13.4-rc3] — 2026-06-09

### Fixed

- Citation popup: no longer steals keyboard focus — keystrokes always register in the editor.
- Citation popup: smart above/below placement — anchors below cursor when in the upper half of the view, above when in the lower half, so it never lands on the line being typed.
- Citation popup: compile and LSP diagnostics are suppressed while the popup is open, preventing error spam from partial `@keys`.
- GOST 7.32: bibliography style changed to `gost-r-7-0-5` — numeric citations with GOST-format entries using `//` article separators.

---

## [0.13.4-rc2] — 2026-06-09

### Changed

- Citation popup: positioned to the right of the cursor so it never overlaps the text being typed.
- Citation popup: shows the full bibliography list instead of capping at 15 entries.
- GOST 7.32 citation style: switched from author-date (APA) to footnote-based (Chicago Notes).
- Breadcrumb heading path: separator changed from `›` to `/`.
- Style button: plain button with no dropdown arrow (popover still works on click).

---

## [0.13.4-rc1] — 2026-06-09

### Changed

- Style dropdown: the dropdown triangle arrow is hidden (button still opens the menu).
- Settings: "Developer mode" renamed to "Experimental mode".
- Preview pane: scroll position is no longer reset after each compile — position is fully user-controlled (scroll, page buttons, arrow keys). Only the first compile auto-fits to width.

---

## [0.13.3] — 2026-06-09

### Changed

- LSP status indicator: running dot (●) is now green, error (✗) is red.
- LSP completion popup: items are now sorted alphabetically.
- LSP completion popup: double-click on a row inserts the completion (Tab and Enter already worked).

---

## [0.13.2] — 2026-06-09

### Fixed

- Simple Mode: preamble stays hidden after Update Template or Style dropdown — `buffer.set_text` was clearing all text tags; simple mode tag is now reapplied after every content replacement.
- Simple Mode: hidden preamble text is no longer silently dropped during compilation, saving, style changes, or spell-check — all content-retrieval calls now use `include_hidden_chars = true` so the invisible front-matter is always preserved.

---

## [0.13.1] — 2026-06-08

### Added

- **Simple Mode** toggle in the status bar (SIMPLE — bold when on, plain when off): hides the Typst front-matter above `// ── Document body` so you see only your document content. Line numbers are unchanged. Edit front-matter via the Update Template button. Defaults to on for new installs with a first-run explainer popup.
- Style dropdown moved from the status bar to the toolbar (breadcrumb bar, right side), next to word-wrap and undo/redo.
- Removed the open-tabs pan-down button from the toolbar (the file dropdown in the title bar handles this).

---

## [0.13.0] — 2026-06-08

### Fixed

- Preview pane: scroll now works immediately after the first compile, without needing to resize the pane first (root cause: content dimensions were set asynchronously, leaving the vadjustment with no scrollable range until the next resize)

---

## [0.12.34] — 2026-06-08

### Fixed

- DOCX/LaTeX import: strip ALL pandoc-generated `#set`, `#show`, and `#let` preamble blocks (previously only a subset was stripped, leaving `#let conf(...)` and `#show terms:` in the body and causing compile errors)
- Multi-line `#let` blocks now tracked with full delimiter depth (parens, brackets, braces) so large template functions are consumed correctly

---

## [0.12.34-rc2] — 2026-06-08

### Fixed

- Import LaTeX and Import DOCX now route pandoc through `flatpak-spawn --host` so they work inside the flatpak sandbox
- Error panel rows now show "Line N · filename:col" instead of "filename:line:col" for quicker scanning

---

## [0.12.34-rc1] — 2026-06-08

### Added

- Export for Web — converts the active Typst file to an HTML fragment via pandoc; footnotes become hover tooltips that respond to light/dark mode toggles (`data-theme`, `.dark`/`.light` classes, and `prefers-color-scheme`)

---

## [0.12.33] — 2026-06-08

### Added

- Delete button (trash icon) beside every file in the open dropdown — asks for confirmation, removes from disk, closes the tab if open, and removes the row from the list

---

## [0.12.33-rc1] — 2026-06-08

### Added / Changed

- Changelog window now renders release notes with proper GTK formatting — version headers, category sub-heads, and formatted bullets instead of raw monospace text
- Template dialog: lock (padlock) buttons on Author and Affiliation fields to save them as defaults for new documents
- Template dialog: date field now shows a tooltip noting it defaults to today if left blank
- Flatpak manifest: sourced from local directory instead of GitHub — test builds no longer require a push
- RC versioning scheme introduced: builds are numbered `X.Y.Z-rcN`; the suffix is removed on release

### Fixed

- Setup wizard widened to 640×620 for better readability
- What's New window updated to reflect 0.12.32 features

---

## [0.12.32] — 2026-06-08

### Added / Fixed

- Right-click on any editor tab shows a context menu with "Close tab" and "Delete file…" (with confirmation dialog)
- Fix: app was re-creating old project folder on every launch (removed unconditional `create_dir_all` of work_dir at startup)
- Author/affiliation lock: fixed compile error (missing fields in settings dialog Config initializer)

---

## [0.12.31] — 2026-06-08

### Fixed / Changed
- **Start maximized** — main window now opens maximized
- **Setup wizard: resizable** — removed non-resizable constraint; window is scrollable and resizable again
- **Setup wizard: bundled tools** — tinymist and pandoc shown as bundled (always ✓); only git and hunspell show install instructions

---

## [0.12.30] — 2026-06-08

### Changed
- **Welcome window: What's New** — updated to reflect 0.12.29 features (single-file workspace, status bar layout, page gaps, session restore, LCS diff, popout maximize)

---

## [0.12.29] — 2026-06-08

### Changed / Fixed
- **Status bar layout** — autocorrect and GOST Type B toggles moved to left side of status bar; Style dropdown and Draft/Final toggle moved from header bar to right side of status bar (Draft shown bold)
- **Preview: page gaps** — pages now separated by a visible 20px gray gap so page boundaries are clear
- **Session restore** — app now opens the last-edited file on startup
- **Snapshot diff** — replaced positional line diff with LCS-based diff; only truly changed lines shown as red/green, context lines shown around each change
- **Setup wizard sizing** — capped at 500×560, non-resizable to prevent oversized dialog
- **Setup wizard tool check** — `git`, `pandoc`, `tinymist` now correctly verified inside flatpak sandbox via `flatpak-spawn --host`; bundled tinymist at `/app/lib/zerkalo/tinymist` detected directly
- **Popout preview: maximize button** — added maximize button to the popout window header
- CLAUDE.md: added rule that GitHub pushes and flatpak publishes only happen on explicit release instruction

---

## [0.12.28] — 2026-06-08

### Fixed / Improved
- **Snapshot diff: color coding** — removed lines shown with red background/text, added lines green; hunk headers blue in git history
- **Snapshot diff: history panel click** — `connect_activate` → `connect_row_selected` (same fix as snapshot list; Single-mode ListBox rows weren't firing activate on single click)
- **Document Statistics popup** — replaced monospace text layout with `adw::PreferencesGroup` / `adw::ActionRow`; removed stale "Project total" row
- **Audit** — no other `connect_activate`-on-Single-mode bugs found in remaining panels

---

## [0.12.27] — 2026-06-08

### Fixed
- **Browse Snapshots: clicking a snapshot did nothing** — row handler was `connect_activate` (fires only on Enter/double-click); replaced with `list_box.connect_row_selected` so single clicks update the diff view and enable Restore

---

## [0.12.26] — 2026-06-08

### Fixed
- **Preview pane size resets on open**: pane position-notify now ignores changes during initial GTK layout (flag set on idle after realize), so the saved split is always restored correctly
- **Git sync uses wrong directory**: sync now derives the git repo root from the active file's path (`git rev-parse --show-toplevel`) instead of `config.work_dir`
- **Remove Open Project Folder / Recent Projects menu items**: these were holdovers from project mode and no longer serve any purpose

---

## [0.12.25] — 2026-06-08

### Changed
- **Single-file workspace**: removed project mode entirely. The active tab is always the compilation root — no root chip, no "Set as Compilation Root", no project config `root_file`. Removes `ProjectModel`, `is_project_mode` flag, New Project wizard, Project Settings dialog, and all related UI

---

## [0.12.24] — 2026-06-08

### Fixed
- **Crash on outline click in project**: `jump_to_line` was called synchronously inside `open_file`'s callback chain, causing reentrancy. Now deferred to idle so all page-switch callbacks complete before scrolling
- **Compile ignores changes in project mode**: `is_project_mode` was checking `EditorPane.project_root` (always set to `work_dir`, never None) instead of whether the user created an explicit project. Now uses a proper `is_project_mode` flag (true when `.zerkalo/config.toml` has `root_file`). In single-file mode, tab switch/save/keystroke all update the compilation root correctly
- **Ctrl+S reset project root**: saving any file was unconditionally calling `preview.set_root_file(path)`, clobbering the project root
- **Root chip "Project Settings…" did nothing**: `list_box.parent()` is GTK's internal `PopoverContent` wrapper, not a `Popover`, so the popdown before presenting the dialog never fired. Now stores `root_popover` directly in `EditorPane` and calls `popdown()` on it
- **Weird grey area in root chip popover**: removed separator `ListBoxRow` and replaced with top margin on the settings row
- **No way to leave project mode**: added "Clear root file" row to the root chip popover; clears the compilation root and returns to single-file mode (root follows active tab)

---

## [0.12.23] — 2026-06-08

### Fixed
- **Root chip now shows "Project Settings…"**: clicking the compilation root chip in the status bar opens a popover that lists candidate root files and includes a "Project Settings…" row at the bottom, so users can change or clear the root file without going through the hamburger menu
- **Outline filenames as tooltip**: in multi-file projects the file name is now shown on hover instead of inline, making the section title fully readable

---

## [0.12.22] — 2026-06-08

### Fixed
- **Preview not updating while typing in project mode**: the debounced on_change handler was calling `set_root_file(active_tab)` on every keystroke, so edits to a non-root file were compiled as if that file were the root. Now skips `set_root_file` when a project root is already set (same fix as the Compile button and tab-switch handler)
- Flatpak runtime bumped to GNOME Platform 50

---

## [0.12.21] — 2026-06-08

### Fixed
- **Crash on file switch in project**: `connect_switch_page` held `state.borrow()` while the page-switch callback called `all_tab_texts()` which tried to borrow state again → double-borrow panic. Fixed by extracting page data and releasing the borrow before firing the callback
- **Compile button resets project root**: clicking Compile (or switching tabs) was overwriting the project's compilation root with whatever file was active. Both now skip `set_root_file` when a project root is already set
- **tinymist not found in flatpak**: binary is at `/app/lib/zerkalo/tinymist` in the flatpak, not `/usr/lib/`; both `lsp.rs` and the startup check now probe both paths
- **history panel git calls broken in flatpak**: now uses `flatpak-spawn --host git` via the shared `host_command()` helper
- **pandoc/pdftotext broken in flatpak**: export dialog and PDF text extraction now use `host_command()` so they reach the host binaries

---

## [0.12.20] — 2026-06-08

### Fixed
- Startup git warning: use `flatpak-spawn --host git` inside the flatpak sandbox so the check passes correctly
- Welcome window "What's New" now lists the 0.12 features (multi-file projects, template build system, New Chapter, Project Settings, cross-file outline) instead of 0.11 era items
- GOST Type B font ships in all three flatpaks (Kopilka, Rubric, Zerkalo) at `/app/share/fonts/gosttypeb.ttf` so fontconfig inside the sandbox finds it

---

## [0.12.19] — 2026-06-08

### Added
- **Template build system**: built-in templates are now real `.typ` files in `templates/` (embedded via `include_str!` at compile time); user templates can be added to `~/.config/zerkalo/templates/<name>/manifest.toml` and appear in the New Project dialog automatically
- **New Chapter**: file tree header has a "New Chapter" button — enter a chapter name, creates `<slug>.typ` with a heading stub and appends `#include "<slug>.typ"` to `main.typ` before `#bibliography` (or at end); opens the new file immediately
- **Project Settings dialog**: "Project Settings…" in the menu opens a per-project settings sheet — change compilation root and bibliography path, saved to `.zerkalo/config.toml`
- **Cross-file outline**: document outline now shows headings from all project `.typ` files, not just the active tab; each heading shows which file it belongs to; clicking jumps to the correct file and line

---

## [0.12.18] — 2026-06-08

### Fixed
- New Project: after creation, the spawned process now receives `main.typ` as a CLI argument so session restore is skipped and the new project opens directly instead of restoring the previous project's documents
- Session restore: only files inside the current work_dir are restored; files from a previous project no longer leak in when the work_dir has changed

### Added
- Flatpak: `--socket=ssh-auth` added to finish-args so SSH git remotes work inside the sandbox

---

## [0.12.17] — 2026-06-08

### Added
- Help window: new "Projects" tab covering the full multi-file workflow (wizard, root, file tree, #include helper, project config, worked example)
- Help window: Overview tab now mentions multi-file projects with a pointer to the Projects tab
- Help window: five new FAQ entries (create a project, root concept, ★ indicator, add a chapter, missing root chip)
- README: Multi-file projects feature table; updated file tree row description

---

## [0.12.16] — 2026-06-08

### Added
- File tree: right-click menu now has "Insert #include" and "Insert #import"; inserts at the cursor with a path relative to the compilation root's directory
- `#import` snippet also adds the file stem as the imported identifier (`#import "ch01.typ": ch01`)

---

## [0.12.15] — 2026-06-08

### Added
- File tree: subdirectory rows are now collapsible — click the folder header to toggle; arrow icon shows expand/collapse state
- File tree: "New Folder" button (folder-new-symbolic) in the panel header creates a subfolder in the project root
- DnD idle-rebuild simplified to use `FileTree::clone()` instead of manual field reconstruction

---

## [0.12.14] — 2026-06-08

### Added
- Status bar: "Root: filename.typ" chip button; clicking it opens a popover listing all candidate root files so you can switch the compilation root without touching the file tree
- `ProjectModel::candidate_roots()` — returns files not imported by any other

---

## [0.12.13] — 2026-06-08

### Added
- File tree: ★ indicator on the current compilation root row
- File tree: right-click context menu now has "Set as Compilation Root" above "Delete"; selecting it writes `root_file` to `.zerkalo/config.toml`, updates the preview, and triggers a recompile
- New Project wizard: four templates (Blank, Essay, Journal/Thesis, Theological Journal); creates project folder, generates starter .typ files, opens the new project directly

---

## [0.12.12] — 2026-06-08

### Fixed
- **Flatpak: git sync now works** — all `git` calls delegate to the host system via `flatpak-spawn --host git`; added `--talk-name=org.freedesktop.Flatpak` to finish-args
- **Flatpak: Typst package cache accessible** — added `--filesystem=~/.cache/typst` so packages installed on the host are found inside the sandbox

---

## [0.12.11] — 2026-06-08

### Changed
- Flatpak: strip debug symbols from zerkalo and tinymist binaries — reduces flatpak size by ~50 MB

---

## [0.12.10] — 2026-06-07

### Changed
- "Backup Remotes" menu item renamed to "Git Remotes"
- Git Remotes dialog now includes a "Primary Remote" section at the top for viewing and editing the origin (GitHub) URL — no longer need the Setup Wizard to change which repo the project syncs with

---

## [0.12.9] — 2026-06-07

### Changed
- Syntax scheme preference order: `solarized-dark` / `tango` first, Adwaita as fallback
- Comment block highlight changed from neutral grey wash to a faint blue tint for visual distinction
- Current-line highlight now uses accent colour (`alpha(@accent_color, 0.06)`) for consistency with the cursor
- Style dropdown shows only the style name, not the document filename

---

## [0.12.8] — 2026-06-07

### Fixed
- Plan panel toggle button now uses `view-list-symbolic` instead of the missing `text-editor-symbolic` icon

---

## [0.12.7] — 2026-06-06

### Added

- **Section Notes panel**: the right sidebar now has two tabs — "Plan" (existing scratchpad) and "Notes" (new). The Notes tab mirrors the document outline; clicking a heading loads that section's planning note in a text area below. Notes are saved as `<filename>.notes.json` alongside the `.typ` file. Keys are preserved by heading text across edits; headings that disappear are garbage-collected from the sidecar. The list and notes update live as you type.

---

## [0.12.6] — 2026-06-06

### Changed

- **Preview toolbar**: removed Copy Text, Jump to Editor, and Watch Mode buttons. Ctrl+Click on the preview for jump-to-source still works.
- **Find bar**: hidden by default; the "search" button in the status bar now turns blue when the bar is open (Ctrl+F or Esc to toggle).

### Fixed

- **Settings hang**: spell recheck after changing languages/enabling spell check now runs hunspell off the GTK main thread, so the UI stays responsive.

---

## [0.12.5] — 2026-06-06

### Fixed

- **tinymist bundled in deb/rpm now detected correctly**: startup availability check now probes `/usr/lib/zerkalo/tinymist` first (matching the LSP launcher logic), so deb/rpm installs no longer show a spurious "Optional: tinymist" alert.
- **RPM spec `%files` section**: removed the broken `%if 0%{?with_tinymist}` conditional — tinymist is always bundled in release packages and must be listed unconditionally to avoid an "installed but unpackaged files" build error.

---

## [0.12.4] — 2026-06-06

### Fixed

- **GitHub token dialog now actually works**: previously the token was saved to disk but the in-memory config was not updated, so the next sync attempt still used no token. Fixed — the dialog now updates the live config immediately.
- **Auto-retry after login**: the dialog button now reads "Save & Sync" and automatically retries the push after saving the token, so the user doesn't need to click the sync button a second time.
- `do_sync` and `show_sync_result` now share the live `current_config` so future auth-failure retries read the correct token.

---

## [0.12.3] — 2026-06-06

### Fixed

- Settings dialog now preserves `active_profile`, `word_count_goal`, `last_export_format`, `recent_searches`, and `auto_save_idle_ms` when saving — previously these were reset to defaults on every Settings save.
- Removed stale `cos_for_watch` variable in file-watcher callback (unused since compile-on-save logic was refactored into the pill).
- Removed dead `default_auto_save_idle_ms_pub` export from `config.rs`.

---

## [0.12.2] — 2026-06-06

### Added

- **GitHub login dialog**: if a push fails with an authentication error, Zerkalo shows a "GitHub Login" dialog prompting for a Personal Access Token (PAT). The token is stored in the local config and injected into HTTPS remote URLs on future syncs — no terminal needed.
- **GitHub token in Settings**: the "General" settings page now has a "GitHub Sync" section where the PAT can be set or updated at any time.
- **Pull before push**: `sync()` now runs `git pull --rebase` before each push so that multi-machine workflows don't produce non-fast-forward rejections.

### Fixed

- `Config::default()` missing `github_token` field (would have caused a compile error on new installs).

---

## [0.12.1] — 2026-06-06

### Changed

- **Native packaging**: release workflow now produces `.deb` (Ubuntu/Debian/Mint) and `.rpm` (Fedora/openSUSE) packages instead of an AppImage. `pandoc` and `hunspell` are declared as package dependencies so they are installed automatically.
- **Bundled tinymist**: the LSP binary is bundled at `/usr/lib/zerkalo/tinymist` inside the deb/rpm packages — no separate download step needed after install. The source-build path still prompts to install tinymist separately.
- **install.sh**: now detects dpkg/rpm and downloads the appropriate native package; falls back to cargo build only as a last resort.

---

## [0.12.0] — 2026-06-05

### Added

- **Keyboard Shortcut Remap**: Command Palette moved to **Ctrl+K** (was Ctrl+P); Git Sync moved to **Ctrl+Shift+S** (was Ctrl+Shift+G). Both are configurable via `~/.config/zerkalo/keybindings.toml` using the new `command_palette` and `shortcuts_help` keys.
- **Ctrl+Shift+H — Dynamic Keyboard Shortcuts Help**: opens a dialog showing the *current* effective keybindings read from `keybindings.toml` at runtime rather than a static list.
- **Compilation Time Display**: status bar now shows "Compiled in Xs". Times over 3 s turn **yellow** and show a tooltip with three optimization tips (Draft profile, image placement, file splitting). Stats are appended to `~/.cache/zerkalo/compile_stats.json` on every compile.
- **Auto-backup on Idle**: the autosave backup ticker is now idle-triggered — it fires `auto_save_idle_ms` milliseconds (default 30 000) after the last keystroke, not on a fixed wall-clock interval. Backups are skipped when the document has active compile errors. `auto_save_idle_ms` is a new field in `config.toml`.
- **Command Palette Enhancements**: four new commands — **Find in Files…** (opens the project search panel), **Toggle Profile** (switches Final ↔ Draft compile profile), **Browse Snapshots…** (opens the snapshot timeline for the current file), and **Project Outline** placeholder (use Ctrl+G for full heading navigation).

---

## [0.11.0] — 2026-06-05

### Added

- **Configurable Compilation Profiles**: header-bar dropdown switches between **Final** (full 144 dpi render) and **Draft** (72 dpi, fast preview) profiles. Draft mode passes `sys.inputs.at("draft", default: "false") == "true"` so documents can detect the mode and skip slow elements. Profile persists to `config.toml`.
- **Session Snapshots & Version Recovery**: every Ctrl+S (and ☰ → Save) writes a timestamped `.typ` snapshot to `~/.local/share/zerkalo/snapshots/<project>/<file>/`. The last 50 snapshots per file are retained automatically. ☰ → **Browse Snapshots…** opens a timeline dialog showing each snapshot with a simple diff against the current text; **Restore** replaces the editor content.
- **Enhanced Spell Check**: project-specific dictionary at `<work_dir>/.zerkalo/dictionary.dic` (hunspell `.dic` format). Global user dictionary moved to `~/.config/zerkalo/user.dic`. Right-click on a misspelled word now shows **Add to Project Dictionary** when a project dictionary is available, in addition to the existing **Add to Dictionary** (global).
- **Inline Typst Error Assistant** (`src/error_patterns.rs`): hovering over a red-underlined error line shows a popover with the error description. For known patterns (missing brace/bracket/paren, unknown variable) a **Fix It** button applies the automated correction inline. The fix table lives in `src/error_patterns.rs` and is easy to extend.

---

## [0.10.0] — 2026-06-05

### Added

- **Find in Files enhancements** (Ctrl+Shift+F): search results now highlight the matched text in bold (Pango markup); `.gitignore` patterns are respected so build artifacts and output directories are excluded; replace-in-files mode (toggle button in search bar) with a replace entry and "Replace All" button that writes files and reloads any open tabs; last 10 searches stored in `config.toml` and shown in a dropdown next to the search entry.
- **Interactive Preview Click-to-Jump**: Ctrl+Click on the preview jumps to the matching source line by extracting text from the current PDF page via `pdftotext`; if no PDF exists it is compiled on demand. New "Copy Text from Preview" button (clipboard icon) and "Jump to Editor" button (jump icon) in the preview toolbar. Graceful error message if `pdftotext` (poppler-utils) is not installed.
- **Export Progress Dialog**: redesigned with a scrollable log view showing real-time stderr output line-by-line for all export operations; batch export mode with per-format checkboxes so multiple formats can be exported in one click; "Install Dependencies…" button opens the System Check Wizard; full error detail is always visible instead of only the first line.

---

## [0.9.0] — 2026-06-05

### Added

- **System Check Wizard**: dependency rows now detect the Linux distro from `/etc/os-release` and show the exact `apt`/`dnf`/`pacman`/`zypper` install command for each missing tool (pandoc, hunspell, git, tinymist). A "Verify" button re-checks presence after installation.
- **Template Marker Recovery**: ☰ → "Repair Template Markers…" scans the active file for the `// ── Document body` marker; if missing, re-inserts it at the preamble boundary and saves a `.typ.bak` backup. Generated templates now include a "DO NOT DELETE" warning comment above the marker.
- **Compile-on-save mode** (`compile_on_save = true` by default): on-keystroke debounce no longer triggers compilation; compilation fires on Ctrl+S instead. New `manual_compile_only` setting (default `false`) disables all automatic compilation — use Ctrl+Shift+P to compile manually. Both settings exposed in Settings → Compilation.
- **Filesystem watcher** (`notify` crate): watches the project directory for external `.typ` file changes (e.g., sync agents, other editors) and triggers re-compilation automatically.

### Fixed

- Config test: `spell_language` → `spell_languages` (field name mismatch)
- Template dialog test: added missing `sidecar_to_settings` function used by the round-trip test

---

## [0.8.19] — 2026-06-05

### Fixed

- Update Template dialog now reads metadata (title, author, etc.) from the document rather than the sidecar, so in-document edits to `#let doc-*` variables are reflected when the dialog opens
- Chicago Author-Date bibliography section heading corrected from "Reference List" to "References" (CMOS §15.2)

---

## [0.8.18] — 2026-06-05

### Fixed

- Preview auto-reflows when the window is resized: the viewport-width is now watched and `fit_width` re-runs whenever `auto_fit` is active. Zooming in/out disables auto_fit; clicking the fit-width button re-enables it

---

## [0.8.17] — 2026-06-05

### Added

- Multi-language spell checking: Settings → Extras → Spell Check now shows a list of active dictionaries with remove buttons, and an "Add language" dropdown to add more. A word is considered correctly spelled if it passes in any of the active dictionaries (so bilingual documents don't flag words from either language)

---

## [0.8.16] — 2026-06-05

### Fixed

- Word wrap now correctly reflowing on window resize: when wrap is on the horizontal scroll policy is `Never` (GTK wraps at the window edge); when wrap is off it switches to `Automatic` so long lines can be scrolled rather than silently clipped

---

## [0.8.15] — 2026-06-05

### Added

- Clicking the word count in the status bar opens a Document Statistics window: words (with session delta), characters, paragraphs, sentences, reading time, and project total if a project root is set

---

## [0.8.14] — 2026-06-05

### Fixed

- "search" status bar button now correctly shows/hides the Find & Replace bar (same as Ctrl+F), not a code-search toggle

---

## [0.8.13] — 2026-06-05

### Added

- Clicking the version number in the status bar opens the changelog in a scrollable window

---

## [0.8.12] — 2026-06-05

### Changed

- **GOST type B** toggle moved from the sidebar to the status bar — same clickable-text format as autocorrect (bold = on, dim = off)
- **search** toggle added at the left end of the status bar — controls whether Find/Replace searches inside `#commands` and `//comments` (bold = searching code too, dim = prose only)
- Removed the old sidebar Switch widget for GOST type B

---

## [0.8.11] — 2026-06-05

### Fixed

- Droplet package import updated from 0.2.0 to 0.3.1

---

## [0.8.10] — 2026-06-05

### Improved

- Completion popup snippets now show a plain-English description of what each snippet does, instead of just the raw key name
- Snippet labels no longer carry the redundant "· snippet" suffix — the kind badge already shows that
- Added a `dropcap` snippet: typing `#dropcap` now offers a ready-to-use example with a note that the Droplet package must be enabled in template settings → Packages

---

## [0.8.9] — 2026-06-05

### Added

- Autocorrect toggle in the status bar: click the word "autocorrect" to turn it on (bold) or off (dim). State is saved to config immediately, so it persists across sessions.

---

## [0.8.8] — 2026-06-05

### Fixed

- LSP/snippet completion popup no longer overlaps the text being typed — it now anchors at the left margin of the editor, below the current line
- Popup is wider (480 px) and taller (380 px max), so function signatures and documentation are readable without truncation
- Detail text now wraps instead of being cut off with an ellipsis
- Added a footer hint showing the keyboard controls (↑↓ navigate · Tab/↵ insert · Esc dismiss)

---

## [0.8.7] — 2026-06-05

### Internal

- Removed 6 dead functions from `template_dialog.rs` (`extract_preamble`, `sidecar_to_settings`, `replace_in_set_blocks`, `reapply_preamble`, `update_body_front_matter`, `update_body_front_matter_headingless`) along with their tests

---

## [0.8.6] — 2026-06-05

### Fixed
- **Citation panel — missing titles** — replaced regex `[^{}]*` field parser with a brace-depth-aware manual parser; titles containing nested braces (e.g. `{On {Church} and {State}}`, `{{All Caps Title}}`) now parse correctly instead of returning empty
- **Citation panel — double-click** — switched from per-row `connect_activate` to a single `list.connect_row_activated` handler (the canonical GTK4 activation path); double-click and Enter now both insert the citation key; `activate_on_single_click` explicitly set to `false` to match expected UX

---

## [0.8.5] — 2026-06-05

### Fixed
- **No-marker confirmation** — "Update Template Settings" now shows a destructive-action confirmation dialog when the document has no `// ── Document body` marker, warning the user that their content will be replaced
- **Corrupt sidecar logging** — `load_sidecar` now emits a `WARN` log entry when the `.zerkalo.toml` exists but fails to parse (previously swallowed the error silently)

---

## [0.8.4] — 2026-06-05

### Changed
- **Template settings sidecar** — each `.typ` document now gets a `<stem>.zerkalo.toml` sidecar file that stores all template settings (style, font, paper, margins, sections, languages, packages, metadata). "Update Template Settings" reads from the sidecar instead of text-parsing the `.typ` file, so pre-fill is always reliable.
- **Apply redesign** — "Apply to Current" now regenerates the preamble/title/front-matter completely from the new settings and splices at the `// ── Document body` marker, preserving user body content. Replaces the fragile four-pass text-surgery approach.
- **`TemplateDialog` extended** — dialog now stores and preselects page-numbers, language switches, and package switches from sidecar (previously could not round-trip these fields).

---

## [0.8.3] — 2026-06-05

### Changed
- **app_window.rs split** — CSS loading extracted to `load_app_css()`; hamburger menu items extracted to `build_hamburger_menu_items()` + `HamburgerItems` struct
- **Plan panel project fallback** — panel accepts `work_dir`; when no file is open it loads `project.plan` from the project root instead of disabling
- **Export dialog** — remembers last-used format across sessions via `last_export_format` in config
- **Style button loop** — replaced `unwrap()` on downcast with safe `if let`

### Added
- **Session delta label** — status bar shows `↑ N` words added since file was opened
- **Tab error indicator** — red ⬤ dot on tab label when the file has compile/LSP errors
- **Ctrl+G** — opens command palette pre-filtered to document headings only

### Fixed
- `Cargo.lock` removed from `.gitignore` (correct for binary applications)

---

## [0.8.2] — 2026-06-05

### Changed
- **TODO panel → Plan panel** — replaced the per-file checklist with a freeform text scratchpad; notes are saved as a `.plan` sidecar file alongside the `.typ` document

---

## [0.8.1] — 2026-06-05

### Fixed
- **Style switch** — switching styles no longer wipes out the abstract, outline, extra pagebreaks, bib file pointer, or bibliography; the title-block replacement now stops at the first front-matter/body marker instead of scanning the whole document for `#pagebreak()`
- **Default font** — template dialog now defaults to Times New Roman instead of GOST type B
- **Sidebar** — sidebar can now be compressed to a much smaller width; search entry, buttons, and labels have `min-width: 0` so the paned divider is no longer blocked; citation key labels ellipsize rather than forcing a minimum width

---

## [0.7.1] — 2026-06-01

### Fixed
- **Simple mode** — cheatsheet/help toggle and pop-out preview button are now visible in simple mode; only watch mode, page navigation, compile-time label, and advanced menu items are hidden

---

## [0.7.0] — 2026-06-01

### Added
- **Import wrapping** — LaTeX, DOCX, and PDF files imported via ☰ → Import… now receive a Zerkalo-managed template section (`ZERKALO-TEMPLATE-BEGIN/END`) automatically; imported documents are immediately responsive to "Update Template Settings" without any manual preamble setup
- **Startup checks for `hunspell` and `tinymist`** — if either is missing, a dialog at startup shows per-distro install instructions (`zypper`, `apt`, `brew`, `dnf`); pandoc and pdftotext error dialogs also now include platform-specific install commands
- **22 new unit tests** — covering `parse_font`, `parse_paper`, `parse_spacing`, `replace_in_set_blocks`, `strip_style_block`, `reapply_preamble` (font and spacing propagation), and `strip_pandoc_preamble`

### Changed
- **Line spacing recalibrated** — spacing options now use Typst `leading:` (inter-line gap) rather than `spacing:` (paragraph gap): Single = 0.65 em, 1.5 Lines = 0.9 em, Double = 1.2 em; templates generate both `leading:` and a fixed `spacing: 1.2em` in `#set par`
- **Font replacement scoped** — "Update Template Settings" font substitution now only touches `#set text(…)` blocks; comments and string literals containing the old font name are left unchanged
- **Spacing propagation** — "Update Template Settings" now propagates `leading:` changes to every `#set par(…)` block in the document (including hand-written config sections after the template marker), matching the existing font-propagation behaviour

### Fixed
- **RefCell re-entrancy crashes (3 classes)** — `set_content`, `set_active_content`, and `close_file` each held an active borrow guard when calling `buffer.set_text()` or `notebook.remove_page()`, which synchronously fired GTK signals that re-entered the same `RefCell` and panicked; all three patched with the borrow-then-clone-then-drop pattern
- **Startup crash: stale `glib::SourceId`** — `SourceId::remove()` was called on a timer ID that had already auto-removed itself on first fire, causing a panic on startup; timer callbacks now clear their own slot immediately so stale IDs are never removed
- **Template style-block override** — a `ZERKALO-STYLE-BEGIN/END` block from the legacy Style button appearing after the template marker would silently override font and spacing; it is now stripped whenever "Update Template Settings" is applied
- **Tab dropdown borrow safety** — the tab-list popover held `state.borrow()` across GTK widget construction and `vbox.append()` calls; the borrow is now released before any GTK calls

---

## [0.4.0] — 2026-05-28

### Added
- **Preview ↔ Reference toggle** — `?` button in the preview toolbar switches the right column between live preview and a built-in reference panel with three tabs: Cheatsheet (full academic Typst syntax), Help (overview + getting started), and FAQ
- **Typst Cheatsheet** — comprehensive in-app reference covering headings, text formatting, citations, figures, tables, math, footnotes, footnote entry settings, special elements (outline, pagebreak, spacers, horizontal rules), links, blocks, multi-column layout, set rules (text, paragraph, page, heading), includes/imports, and git sync shortcut
- **Git sync keyboard shortcut** (`Ctrl+Shift+G`) — triggers commit & push; configurable in `~/.config/zerkalo/keybindings.toml` as `git_sync`
- **DOCX import** — ☰ → Import… → Word (.docx); converts via `pandoc -f docx -t typst --standalone`; applies same post-processing as LaTeX import (pagebreaks, bibliography stub)
- **PDF import** — ☰ → Import… → PDF (.pdf); extracts text via `pdftotext -layout`; wraps in a minimal Typst preamble
- **Unified Import… dialog** — single picker in ☰ → Import… presents LaTeX, DOCX, and PDF options
- **Preview page navigation** — prev/next buttons and "N / M" counter in the preview toolbar; scroll-to-page with midpoint detection
- **Minimap toggle** — `⊞` button in header bar shows/hides a thin GtkSourceView source map alongside the editor
- **Template gallery** — five built-in presets in New from Template: Generic Academic, Research Article APA, GOST 7.32, IEEE, Academic Letter; gallery tab with preview rendering
- **Per-file compile state** — file tree shows `dialog-error-symbolic` icon on files with compile errors; clears on success
- **Inline compile-error banner** — first error line shown in a scrollable banner below the preview; clears on successful compile
- **Drag-and-drop image insertion** — drag an image onto the editor to copy it to the work folder and insert `#figure(image("…"), caption: [])` markup
- **Autosave indicator** — title bar subtitle shows "Modified" while unsaved; "Saved" (auto-clears after 2 s) on save
- **Recent documents grouped by date** — open dropdown groups files as Today / This week / Older
- **Comment highlighting** — `//` and `/* */` comment blocks receive a theme-aware paragraph background fill; adjacent `//` lines merge into one span
- **Style dropdown label** — header style dropdown label updates to the name of the currently applied style
- **Ctrl+? shortcut** — opens the Help & Shortcuts window

### Changed
- **Title bar** — active filename shown without `.typ` extension
- **Header bar layout** — Style dropdown beside the title; Todo button right of Preview; hamburger menu rightmost; preview toolbar moved to bottom of preview area
- **Minimap width** — reduced to 72 px (thin, non-intrusive)
- **Git icon** — changed to `vcs-commit-symbolic`
- **About dialog** — updated to 0.4.0; lists embedded Typst compiler
- **Startup tool check** — removed `typst` from the check; only `git` is needed (compiler is now embedded)

### Fixed
- **GOST template language** — GOST 7.32 template now generates `lang: "en"` (was `"ru"`) to avoid font and hyphenation issues

---

## [0.5.0] — 2026-05-28

### Added
- **Spell check** — prose words in `.typ` documents are checked against the system Hunspell dictionary; misspelled words receive a blue wavy underline; right-click on any underlined word shows up to 6 suggestions (click to replace) and an "Ignore All" option; Typst markup (`#`, `@`, `$`, `//`, `/* */`, raw blocks) is excluded from checking
- **Spell language selection** — Settings → Spell Check → Dictionary language; lists all `.dic` files found under `/usr/share/hunspell` and `/usr/share/myspell`
- **Autocorrect** — optional (off by default); Settings → Spell Check → Autocorrect; replaces a word on word-boundary input when the top Hunspell suggestion has Levenshtein distance ≤ 1; proper nouns are never autocorrected; undo-able as a separate action
- **Breadcrumb bar** — a bar above the editor shows the full heading path at the cursor position (e.g. "Chapter One › The Problem Stated"); updated on every cursor move
- **Update Template Settings** — ☰ → Update Template Settings / sidebar "Update Template…" button re-applies preamble settings (citation style, paper size, margins, fonts, spacing, ToC/Abstract/Keywords) to an existing document without touching the body; the current style is pre-selected by reading the `// @zerkalo-style:` metadata line
- **Embedded Typst compiler** — preview compilation and rendering are fully in-process via the `typst`, `typst-render`, and `typst-kit` crates; no `typst` binary or `pdftoppm` required; render resolution fixed at 2.0 px/pt (≈ 144 dpi)
- **Multi-remote Git push** — `sync()` pushes to every configured remote; per-remote failures reported individually without blocking other remotes
- **Backup remote setup** — Setup wizard and ☰ → Backup Remotes… dialog let users add a second remote (e.g. Codeberg) alongside the primary origin
- **Broken-citation jump** — clicking a broken `@key` citation in the Refs panel jumps to and selects that citation in the editor
- **Animated find bar** — `Ctrl+F` slides the find/replace bar in with a 200 ms `gtk4::Revealer` `SlideDown` animation instead of appearing instantly
- **Dark-mode syntax fallback** — `apply_style_scheme` tries `Adwaita-dark → oblivion → solarized-dark → classic-dark` in order; light mode tries `Adwaita → classic`
- **Sidebar section headers** — dim "Structure" label above the outline panel and "Project" label above the Refs/History/Files notebook
- **Simple-mode explanation** — `?` button beside the Simple mode switch opens a tooltip-style dialog explaining what the mode hides
- **Paned divider hover** — CSS transition highlights the editor↔preview drag handle in the accent colour on hover
- **Style button shows filename** — the Style dropdown label now reads "GOST 7.32 · main" (detected style + active filename); updates on tab switch and file open
- **Minimap in hamburger menu** — minimap toggle moved from the header to ☰ → Toggle Minimap; Browse Documents also moved to the hamburger View section, decluttering the header
- **Abbreviated cursor position** — status bar shows "L12:C5" (was "Ln 12, Col 5") with a "Line 12, Column 5" tooltip

### Changed
- **Settings dialog** — reorganised into three tabs: General (folders + compilation), Editor (color scheme + font/whitespace), Extras (bibliography + spell check); was a single long scrollable page
- **Header bar** — only `sidebar toggle | focus | Style ▾` on the start; end unchanged; docs browser and minimap toggle moved to hamburger
- **Heading styles corrected and unified** — all styles use `block(width: 100%)` + `#set par(first-line-indent: 0pt)`; SBL gets five heading levels; Turabian H2 centred plain; ASA H1 flush-left ALL CAPS; Chicago Notes-Bib separated from Turabian

### Fixed
- **GTK "Unknown tag" warnings** — `ensure_diag_tags()` now called before `remove_tag_by_name` in both `mark_diagnostics()` and `clear_diagnostic_marks()`
- **Preview pixbuf race condition** — generation counter discards stale results; PNG bytes read into memory in the worker thread
- **Launcher not launching** — removed `DBusActivatable=true` from the desktop file
- **Find bar layout** — removed `set_width_chars(12)` reservation on the result label that caused a large empty gap
- **Minimap position** — minimap was added outside the editor pane and covered text; now placed inline beside the `ScrolledWindow` inside the editor pane

---

## [0.6.0] — 2026-05-28

### Added
- **Line spacing control** — Settings → Editor → Line spacing: Compact (0 px), Normal (2 px, default), Spacious (6 px); persisted in config
- **Zen writing mode** — Focus button now dims the sidebar to 30 % opacity via a CSS transition instead of hiding it entirely; editor text gains 40 px left/right padding so the writing area feels centred
- **Typewriter scrolling** — Settings → Editor → Typewriter scrolling; on every cursor move the view scrolls to keep the cursor at ~45 % from the top of the viewport; automatically disabled during mouse-selection drags
- **Per-document word-count goal** — add `// @goal: 3000` anywhere in a `.typ` file to set a word target; a progress bar appears in the status bar showing progress toward the goal; bar is hidden when no goal is set
- **Command palette** — `Ctrl+P` opens a fuzzy command palette listing all standard app commands and every heading in the current document; `↑`/`↓` navigates; `Enter` activates; `Esc` closes
- **Selection word/sentence stats** — while text is selected the status bar replaces the word count with "N words, M sentences selected"; reverts to the document word count when selection is cleared
- **High contrast mode** — Settings → Editor → High contrast mode; adds a `high-contrast` CSS class to the window that forces white-on-black in the editor text view; persisted in config
- **Auto-pair brackets and quotes** — typing `(`, `[`, `{`, or `"` inserts the matching closing character and places the cursor between them; implemented as a single undo-able buffer action
- **Save-before-close dialog** — closing the window with unsaved files now shows a modal listing each modified filename with **Save All**, **Discard**, and **Cancel** responses; "Save All" writes all modified buffers to disk before closing

### Changed
- **Horizontal scroll locked in word-wrap mode** — editor `ScrolledWindow` horizontal policy is set to `Never` when word wrap is active, eliminating the rightward cursor-follow drift; policy is updated when word wrap is toggled and when existing tabs are affected
- **Sidebar scroll fixed** — all sidebar panels (reference manager, file tree, outline, search, todo) now enforce horizontal scroll policy `Never`, preventing unexpected rightward scroll when clicking items

### Removed
- **Git history panel** — the git-history sidebar panel has been removed; it was unreliable and of unclear value. Use `git log` in a terminal or a dedicated Git client for history browsing.

### Fixed
- **Update Template Settings** — the "Update Template Settings" flow no longer opens a file-save dialog; preamble is applied in-memory and written directly to the current file

---

## [0.2.0] — 2026-05-26

### Added
- **Style switcher** — header-bar dropdown applies a full citation style to the active document; styles: SBL, Chicago (Notes-Bib), Chicago (Author-Date), MLA, APA 7th, ASA, Turabian, Harvard; updates or appends `#bibliography(...)` at the end of the document with the correct style key and section title ("Works Cited" for MLA, "Reference List" for Chicago Author-Date)
- **New from Template dialog** — five-tab dialog (Document, Layout, Sections, Languages, Packages) generates a complete Typst preamble; citation styles, paper sizes, margin presets, font selection, line spacing, page numbers, ToC/Abstract/Keywords toggles, language support (Russian, Hebrew, Greek, Japanese, Sanskrit, Tibetan, Chinese), extra packages (Droplet, Codly, Showybox, Gentle Clues, Tablex, Drafting)
- **Todo panel** — split pane with Global and per-file todo lists; checkbox rows; Enter adds item; checked items move to a Completed section with strikethrough; persisted as `- [ ] / - [x]` markdown files
- **Session restore** — open files, active tab, and cursor positions saved to `~/.local/share/zerkalo/session.json` and restored on next launch
- **Configurable keybindings** — `~/.config/zerkalo/keybindings.toml` written on first launch with defaults; parsed at runtime so edits take effect on next start
- **LaTeX import** — ☰ → Import LaTeX File; converts `.tex` to Typst via `pandoc -f latex -t typst` and opens the result in a new tab
- **Export ODT and LaTeX** — two new formats added to the Export dialog (pandoc)
- **Inline LSP diagnostics** — compile errors and LSP warnings rendered as red/amber underlines in the editor using GtkSourceView TextTags
- **Built-in academic snippets** — figure, table, footnote, bibliography, pagebreak, outline, lorem, set rule, show rule, block; prepended to the LSP completion popup with `#`-prefix matching
- **Font management** — ☰ → Font Management; searchable checkbox list of all fc-list fonts; Enable All / Disable All; persisted to `~/.config/zerkalo/font-preferences.toml`
- **GOST Type B font** — bundled in `assets/fonts/` and installed to the user font directory on first launch
- **Welcome window** — version-keyed "What's New" dialog shown on first launch of each new version; scrollable; includes Quick Start and keyboard shortcuts
- **Cursor-tracking outline** — outline panel highlights the heading the cursor is currently under as you type
- **Whole-word find** — "W" toggle button in the Find bar; checks word boundaries before and after each match
- **LSP diagnostic deduplication** — when tinymist sends diagnostics, compile-stderr errors are suppressed to avoid duplicates
- **Outline click navigation** — single click on an outline row centres and selects the heading line in the editor
- **Auto-compile on file open** — switching to a tab immediately triggers a compile (no manual Preview click needed)
- **Simple mode sidebar toggle** — switch at the bottom of the sidebar
- **System accent colours** — outline hover and selected rows use `@accent_color` / `@accent_bg_color` from the Adwaita theme

### Changed
- Debounce reduced from 500 ms to 300 ms
- Preview button labelled "Preview" (was an icon-only button)
- Segmented Outline|Symbols control moved inside the outline panel
- Version bumped to 0.2.0

### Removed
- DOI/ISBN import (Zotero does not sync `.bib` additions made by external tools)

### Fixed
- Style switcher crash: `apply_style()` held a `state.borrow()` across `buffer.set_text()`, which fired `connect_changed` → `borrow_mut()` → RefCell panic; fixed by cloning the buffer before releasing the borrow
- Outline click did nothing: `row.connect_activate` only fires on Enter/double-click; replaced with `list_box.connect_row_activated` which fires on single click
- `scroll_to_iter` centering: `use_align` was `false`, causing the `yalign: 0.5` argument to be ignored; corrected to `true`

---

## [0.1.0] — 2026-05-24

### Added
- GTK4 + libadwaita window, GtkSourceView editor, live preview via `typst compile` + `pdftoppm`
- Multi-file tabbed editor with modified-indicator dot and close button
- Project file tree (create, delete, click to open)
- Document outline sidebar (heading tree, click to jump)
- Symbol insert panel (Cyrillic, Greek, Hebrew, Sanskrit)
- Citation autocomplete: `@` trigger with BibTeX popup; Tab/Return to accept
- LSP completions: `#` trigger via tinymist; kind badge, Tab/Return to accept
- Find & Replace (`Ctrl+F`): forward/backward search, replace one/all, wrap-around
- Live word count and reading-time estimate in status bar
- Cursor line/column indicator in status bar
- Export: PDF (typst), HTML (typst), DOCX (pandoc)
- Git sync: one-click commit + push; remote setup dialog on first sync
- Help window (Overview, Shortcuts, FAQ, About tabs)
- Settings dialog (appearance, editor, compilation, bibliography)
- Hamburger menu (☰) consolidating settings, help, file operations
- Recent files list in the open dropdown
- Setzer-style open dropdown: search box + work-folder scan (2 levels deep)
- Save / Save As / New Document via native file dialogs
- Desktop integration: `install.sh` / `uninstall.sh`; SVG icon + PNG sizes 16–256 px generated at install time
- tracing-based logging to `~/.local/share/zerkalo/zerkalo.log`
- Global config at `~/.config/zerkalo/config.toml`
