# CV template candidates

Nine new CV designs to choose from. None is wired into Zerkalo yet: once
the ones to keep are picked, they move into `templates/cv-helpers.typ` and
the New from Template dialog as extra CV styles.

All of them read Skrizhal's CV file through `cv-kit.typ`, which shows every
field Skrizhal stores (location, degree and field of study, venue, event
name, role, language level, authors, DOI, URL, tags) and follows Skrizhal
profiles (`#let PROFILE = "ministry"`) with the same include/exclude rules
as `cv-profile`.

| File | Look |
|---|---|
| 01-ledger | Traditional academic CV, dates in a left column, serif |
| 02-rubric | Black and rubric red, pilcrow headings, made for church settings |
| 03-timeline | Sans serif, sections run down a rail, current roles highlighted |
| 04-folio | Two columns with a tinted full-height sidebar |
| 05-compact | Dense one-page résumé, side-by-side short sections, tag keywords |
| 06-margin | Headings hang in a wide left margin, New Computer Modern |
| 07-broadsheet | Bold editorial name, numbered sections, one orange accent |
| 08-chancel | Centred ministry profile with a statement of call, uses the ministry profile |
| 09-typescript | Monospaced, plain-text feel, shows Skrizhal tags |

Preview with `./render.sh` (needs the `typst` CLI). Set `SKRIZHAL_CV` to
your own `cv-elements.yaml` to see your data instead of the invented sample.
Sans designs use Adwaita Sans and Adwaita Mono (in the GNOME 50 runtime)
and fall back to Inter or DejaVu.
