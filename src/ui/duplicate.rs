//! Duplicate…: a copy of a document under a name the person chooses, made
//! beside the original so its relative `#include` and image paths keep
//! working. Shared by the Library's document menu, the ☰ menu and the file
//! list's right-click menu, so all three make the same copy.

use std::cell::RefCell;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk4::prelude::*;

use crate::library::Library;

/// The files that belong to a document and travel with it: its comments and
/// its style settings.
fn sidecars() -> [fn(&Path) -> PathBuf; 2] {
    [
        crate::comments::sidecar_path,
        crate::ui::template_dialog::sidecar_path,
    ]
}

/// What the document is called: its title in the Library when it has one
/// there ("Advent Sermon", even when the file is `main.typ`), otherwise its
/// file name. Characters a file name can't hold become " - ", so the name
/// box never opens on a name it would refuse.
fn shown_name(library: &RefCell<Library>, original: &Path) -> String {
    let title = library
        .borrow()
        .doc_by_path(original)
        .ok()
        .flatten()
        .map(|d| d.title)
        .filter(|t| !t.trim().is_empty());
    let name = title.unwrap_or_else(|| {
        original
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".to_string())
    });
    let name: String = name
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() {
                " - ".to_string()
            } else {
                c.to_string()
            }
        })
        .collect();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    name.trim_start_matches(['.', '-', ' ']).to_string()
}

/// What the name box opens with: "Sermon (copy)", or "Sermon (copy) 2" when
/// that is taken beside the original.
pub fn suggested_copy_name(original: &Path, name: &str) -> String {
    let dir = original.parent().unwrap_or_else(|| Path::new("."));
    crate::ui::name_prompt::suggest_free_name(dir, &format!("{name} (copy)"))
}

/// Makes `dest` a copy of `original`, with its comments and style settings.
/// `text`, when given, is written in place of the file's own contents — an
/// open tab's edits that haven't been saved yet, so the copy is what the
/// person sees. Never replaces a file that already exists; when the copy
/// can't be made, nothing is left behind and the original is untouched.
pub fn copy_document(original: &Path, dest: &Path, text: Option<&str>) -> std::io::Result<()> {
    let bytes = match text {
        Some(t) => t.as_bytes().to_vec(),
        None => std::fs::read(original)?,
    };
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dest)?;
    if let Err(e) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(dest);
        return Err(e);
    }
    for sidecar_of in sidecars() {
        let from = sidecar_of(original);
        let to = sidecar_of(dest);
        // A leftover sidecar under the new name belongs to some earlier
        // document; leave it rather than overwrite it.
        if from.is_file() && !to.exists() {
            let _ = std::fs::copy(&from, &to);
        }
    }
    Ok(())
}

/// Lists the copy in the Library under the name it was given, filed with the
/// same labels and projects as the original. Returns the copy's id.
fn register_copy(library: &RefCell<Library>, original: &Path, copy: &Path) -> Option<i64> {
    let mut lib = library.borrow_mut();
    let id = lib.upsert_document(copy).ok()?;
    // The copy starts with the original's heading, so without its own title
    // the Library would list two documents under one name.
    if let Some(name) = copy.file_stem() {
        lib.set_title(id, &name.to_string_lossy()).ok();
    }
    if let Ok(Some(orig)) = lib.doc_by_path(original) {
        lib.copy_filing(orig.id, id).ok();
    }
    Some(id)
}

/// Asks for the copy's name, then makes it. `on_made` gets the copy's path
/// (to open it); `on_trouble` gets a sentence to show when it couldn't be
/// made.
pub fn ask_and_duplicate(
    parent: &impl IsA<gtk4::Window>,
    library: Rc<RefCell<Library>>,
    original: &Path,
    text: Option<String>,
    on_made: impl Fn(PathBuf) + 'static,
    on_trouble: impl Fn(String) + 'static,
) {
    let dir = original
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let shown = shown_name(&library, original);
    let suggested = suggested_copy_name(original, &shown);
    let original = original.to_path_buf();
    crate::ui::name_prompt::ask_document_name_with_hint(
        parent,
        &dir,
        &format!("Duplicate \u{201c}{shown}\u{201d}"),
        "Duplicate",
        &suggested,
        "The copy goes beside the original, with its comments, style, labels and projects.",
        move |dest| match copy_document(&original, &dest, text.as_deref()) {
            Ok(()) => {
                register_copy(&library, &original, &dest);
                on_made(dest);
            }
            Err(e) => on_trouble(format!(
                "The original is untouched. The copy couldn't be made \u{2014} {}.",
                crate::error::io_reason(&e)
            )),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zerkalo_dup_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_suggested_name_is_free() {
        let dir = scratch("name");
        let original = dir.join("Sermon.typ");
        std::fs::write(&original, "= Sermon\n").unwrap();
        assert_eq!(suggested_copy_name(&original, "Sermon"), "Sermon (copy)");
        std::fs::write(dir.join("Sermon (copy).typ"), "").unwrap();
        assert_eq!(suggested_copy_name(&original, "Sermon"), "Sermon (copy) 2");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_copy_is_named_after_the_library_title_when_there_is_one() {
        let dir = scratch("shown");
        let original = dir.join("main.typ");
        let library = RefCell::new(Library::open_in_memory());
        assert_eq!(shown_name(&library, &original), "main");
        std::fs::write(&original, "#let doc-title = \"Advent: Waiting\"\n").unwrap();
        library.borrow_mut().upsert_document(&original).unwrap();
        let name = shown_name(&library, &original);
        assert_eq!(name, "Advent - Waiting");
        assert!(crate::ui::name_prompt::document_path_for_name(
            &dir,
            &suggested_copy_name(&original, &name)
        )
        .is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_copy_brings_its_comments_and_style_along() {
        let dir = scratch("sidecars");
        let original = dir.join("Sermon.typ");
        std::fs::write(&original, "= Sermon\n").unwrap();
        std::fs::write(dir.join("Sermon.comments.toml"), "# comments").unwrap();
        std::fs::write(dir.join("Sermon.zerkalo.toml"), "style = \"x\"").unwrap();
        let dest = dir.join("Advent.typ");

        copy_document(&original, &dest, None).unwrap();

        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "= Sermon\n");
        assert_eq!(
            std::fs::read_to_string(dir.join("Advent.comments.toml")).unwrap(),
            "# comments"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("Advent.zerkalo.toml")).unwrap(),
            "style = \"x\""
        );
        // The original and its own sidecars are where they were.
        assert_eq!(std::fs::read_to_string(&original).unwrap(), "= Sermon\n");
        assert!(dir.join("Sermon.comments.toml").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unsaved_text_goes_into_the_copy_and_the_original_stays_as_saved() {
        let dir = scratch("text");
        let original = dir.join("Letter.typ");
        std::fs::write(&original, "saved").unwrap();
        let dest = dir.join("Letter (copy).typ");

        copy_document(&original, &dest, Some("saved and edited")).unwrap();

        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "saved and edited");
        assert_eq!(std::fs::read_to_string(&original).unwrap(), "saved");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_copy_never_replaces_an_existing_file() {
        let dir = scratch("exists");
        let original = dir.join("a.typ");
        std::fs::write(&original, "new").unwrap();
        let dest = dir.join("b.typ");
        std::fs::write(&dest, "keep me").unwrap();
        std::fs::write(dir.join("b.comments.toml"), "b's comments").unwrap();

        assert!(copy_document(&original, &dest, None).is_err());
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "keep me");
        assert_eq!(
            std::fs::read_to_string(dir.join("b.comments.toml")).unwrap(),
            "b's comments"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_original_leaves_nothing_behind() {
        let dir = scratch("missing");
        let dest = dir.join("copy.typ");
        assert!(copy_document(&dir.join("gone.typ"), &dest, None).is_err());
        assert!(!dest.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_copy_is_listed_under_its_own_name_and_filed_like_the_original() {
        let dir = scratch("library");
        let original = dir.join("Sermon.typ");
        std::fs::write(&original, "= Sermon\n").unwrap();
        let library = RefCell::new(Library::open_in_memory());
        let orig_id = library.borrow_mut().upsert_document(&original).unwrap();
        let label = library.borrow_mut().create_label("Advent").unwrap();
        library
            .borrow_mut()
            .add_labels(&[orig_id], &[label])
            .unwrap();
        let dest = dir.join("Sermon, second service.typ");
        copy_document(&original, &dest, None).unwrap();

        let id = register_copy(&library, &original, &dest).unwrap();

        let lib = library.borrow();
        let copy = lib.doc_by_id(id).unwrap().unwrap();
        assert_eq!(copy.title, "Sermon, second service");
        assert_eq!(lib.label_memberships(&[id]).unwrap()[&label], 1);
        assert_eq!(lib.doc_by_id(orig_id).unwrap().unwrap().title, "Sermon");
        drop(lib);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
