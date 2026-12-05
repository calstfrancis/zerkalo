use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{self, TryRecvError};
use std::time::Duration;

use gtk4::glib;
use typst_layout::PagedDocument;

use crate::print_layout::PaperSpec;

pub struct PrintRequest {
    pub root: PathBuf,
    pub overrides: HashMap<PathBuf, String>,
    pub sys_inputs: HashMap<String, String>,
    /// The configured bibliography path, if any — needed so the compile can
    /// widen its sandbox root when it points outside the project (see
    /// `compiler::ZerkaloWorld::new`'s `extra_root`).
    pub bib_path: Option<PathBuf>,
    /// Shown as the job name in the printer queue.
    pub job_name: String,
}

impl PrintRequest {
    /// Identity of the *content* this request would compile, used to decide
    /// whether an earlier preparation still applies. Deliberately excludes the
    /// job name, which does not affect what gets compiled.
    fn cache_key(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.root.hash(&mut hasher);
        // HashMap iteration order varies between runs, so hash the entries in
        // a fixed order or the key is useless as a cache key.
        let mut overrides: Vec<_> = self.overrides.iter().collect();
        overrides.sort_by_key(|(path, _)| *path);
        for (path, text) in overrides {
            path.hash(&mut hasher);
            text.hash(&mut hasher);
        }
        let mut inputs: Vec<_> = self.sys_inputs.iter().collect();
        inputs.sort_by_key(|(key, _)| *key);
        for (key, value) in inputs {
            key.hash(&mut hasher);
            value.hash(&mut hasher);
        }
        hasher.finish()
    }
}

/// What the print sheet needs to know once the document is compiled.
pub struct Prepared {
    pub pdf: Vec<u8>,
    /// Kept for the raster fallback, and for rendering the sheet's thumbnail.
    pub doc: PagedDocument,
    pub paper: PaperSpec,
}

impl Prepared {
    fn from_document(doc: PagedDocument, pdf: Vec<u8>) -> Result<Self, String> {
        let sizes: Vec<(f64, f64)> = doc
            .pages()
            .iter()
            .map(|p| {
                let size = p.frame.size();
                (size.x.to_pt(), size.y.to_pt())
            })
            .collect();
        let paper = PaperSpec::from_page_sizes(&sizes)
            .ok_or_else(|| "The document has no pages to print.".to_string())?;
        Ok(Prepared { pdf, doc, paper })
    }
}

// The most recent successful preparation, kept so that reopening the print
// sheet — or changing an option in it and printing again — doesn't recompile a
// document that hasn't changed. Compiling a long document takes seconds, and
// adjusting the copy count shouldn't cost that.
//
// Only one entry: printing the same document repeatedly is the case worth
// serving, and holding several laid-out documents alive is real memory.
thread_local! {
    static LAST_PREPARED: RefCell<Option<(u64, Rc<Prepared>)>> = const { RefCell::new(None) };
}

/// Discard any cached preparation. Called when a document is closed or the
/// project changes, so a stale layout can't outlive the file it came from.
pub fn invalidate_cache() {
    LAST_PREPARED.with(|c| *c.borrow_mut() = None);
}

/// Compile the document, or hand back the cached result immediately.
///
/// `on_ready` is called exactly once unless the preparation is cancelled first.
/// It is called synchronously on a cache hit, so callers must be ready to be
/// re-entered before this function returns.
pub fn prepare(request: &PrintRequest, on_ready: impl Fn(Result<Rc<Prepared>, String>) + 'static) {
    let key = request.cache_key();
    let cancelled = Rc::new(std::cell::Cell::new(false));

    if let Some(hit) = LAST_PREPARED.with(|c| {
        c.borrow()
            .as_ref()
            .filter(|(cached, _)| *cached == key)
            .map(|(_, p)| p.clone())
    }) {
        on_ready(Ok(hit));
        return;
    }

    let (tx, rx) = mpsc::sync_channel::<Result<(PagedDocument, Vec<u8>), String>>(1);
    let root = request.root.clone();
    let overrides = request.overrides.clone();
    let sys_inputs = request.sys_inputs.clone();
    let bib_path = request.bib_path.clone();
    std::thread::spawn(move || {
        let prepared =
            crate::compiler::compile_document(&root, &overrides, &sys_inputs, bib_path.as_deref())
                .and_then(|doc| {
                    crate::compiler::pdf_bytes_from_document(&doc).map(|pdf| (doc, pdf))
                });
        tx.send(prepared).ok();
    });

    let flag = cancelled.clone();
    glib::timeout_add_local(Duration::from_millis(80), move || {
        match rx.try_recv() {
            Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(TryRecvError::Disconnected) => {
                if !flag.get() {
                    on_ready(Err(
                        "Zerkalo stopped unexpectedly while preparing to print.".into(),
                    ));
                }
                glib::ControlFlow::Break
            }
            Ok(result) => {
                let prepared = result.and_then(|(doc, pdf)| Prepared::from_document(doc, pdf));
                match prepared {
                    Ok(prepared) => {
                        let prepared = Rc::new(prepared);
                        // Cache even when cancelled: the work is already paid
                        // for, and the next print gets it instantly.
                        LAST_PREPARED.with(|c| *c.borrow_mut() = Some((key, prepared.clone())));
                        if !flag.get() {
                            on_ready(Ok(prepared));
                        }
                    }
                    Err(msg) => {
                        if !flag.get() {
                            on_ready(Err(msg));
                        }
                    }
                }
                glib::ControlFlow::Break
            }
        }
    });
}
