//! Printing through the Fond suite's print window: Zerkalo compiles the document, then hands
//! over its PDF (kept as vectors where the job allows) and its pages (for the preview and for
//! anything that needs pixels).

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use fond_print::{Layout, Look, PageSource, Pages, Preset, Rendered, Sides};
use gtk4::glib;
use libadwaita as adw;
use typst_layout::PagedDocument;

use crate::ui::notify::Say;
use crate::ui::print::{self, PrintRequest};

struct TypstPages(PagedDocument);

impl PageSource for TypstPages {
    fn render(&self, page: u32, px_per_pt: f64) -> Option<Rendered> {
        let p = self.0.pages().get(page.checked_sub(1)? as usize)?;
        let r = crate::compiler::render_page_rgba(p, px_per_pt as f32);
        let size = p.frame.size();
        Some(Rendered {
            rgba: r.rgba.to_vec(),
            width: r.width,
            height: r.height,
            pt: (size.x.to_pt(), size.y.to_pt()),
        })
    }
}

fn presets() -> Vec<Preset> {
    let preset = |label: &str, layout, sides, mono| Preset {
        label: label.into(),
        layout,
        sides,
        mono,
    };
    vec![
        preset(
            "Proof — two pages a sheet, grayscale",
            Layout::Two,
            Sides::Long,
            true,
        ),
        preset(
            "Final — one page a sheet, two-sided",
            Layout::One,
            Sides::Long,
            false,
        ),
        preset(
            "Booklet — fold and staple",
            Layout::Booklet,
            Sides::Short,
            false,
        ),
    ]
}

fn job_file() -> PathBuf {
    let dir = glib::user_cache_dir().join("zerkalo");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!("print-{}.pdf", std::process::id()))
}

/// Compile `request`, then open the print window on the result. `on_error` gets compile errors.
pub fn open(
    parent: &adw::ApplicationWindow,
    request: PrintRequest,
    toasts: &adw::ToastOverlay,
    on_error: impl Fn(String) + 'static,
) {
    let waiting = adw::Toast::new("Preparing to print…");
    waiting.set_timeout(0);
    toasts.say(waiting.clone());
    let (parent, toasts) = (parent.clone(), toasts.clone());
    let title = request.job_name.clone();
    let on_error = Rc::new(on_error);
    print::prepare(&request, move |result| {
        waiting.dismiss();
        let prepared = match result {
            Ok(p) => p,
            Err(msg) => return on_error(msg),
        };
        let file = job_file();
        if let Err(e) = std::fs::write(&file, &prepared.pdf) {
            toasts.say(adw::Toast::new(&format!(
                "Couldn't prepare the print job: {e}"
            )));
            return;
        }
        let doc = &prepared.doc;
        let sizes: Vec<_> = doc.pages().iter().map(|p| p.frame.size()).collect();
        let mut pages = Pages {
            path: file,
            source: Arc::new(TypstPages(doc.clone())),
            current: 1,
            count: sizes.len() as u32,
            labels: doc
                .pages()
                .iter()
                .map(|p| Some(p.number.to_string()))
                .collect(),
            sections: Vec::new(),
            marks: Vec::new(),
            paper: prepared
                .paper
                .uniform
                .then_some((prepared.paper.width_pt, prepared.paper.height_pt)),
        };
        if pages
            .labels
            .iter()
            .enumerate()
            .all(|(i, l)| l.as_deref() == Some(&(i + 1).to_string()))
        {
            pages.labels.clear();
        }
        let mut request =
            fond_print::Request::new(title.clone(), crate::config::zerkalo_config_dir());
        request.pages = Some(pages);
        request.presets = presets();
        request.whole_document_first = true;
        request.first_look = Some(Look::default().on_paper(fond_print::DOCUMENT_PAPER, 0.0));
        let sent = toasts.clone();
        request.on_sent = Some(Rc::new(move |message: &str| {
            let t = adw::Toast::new(message);
            t.set_timeout(3);
            sent.say(t);
        }));
        fond_print::show(&parent, request);
    });
}
