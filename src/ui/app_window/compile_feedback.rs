//! What happens around a compile: the progress strip and pulsing button
//! while a slow preview is made, the "Preview paused" pill and the problems
//! list when it fails, and the error panel's ways out (jump to the line,
//! save the log for a helper, go back to the last version that worked, and
//! Try-Fix). Split out of `AppWindow::new`.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use gtk4::prelude::*;
use gtk4::{Button, Label};
use libadwaita as adw;

use super::super::dep_graph::DepGraph;
use super::super::diagnostics_model::DiagMark;
use super::super::editor_pane::{EditorPane, FixOutcome};
use super::super::error_panel::{parse_typst_errors, ErrorPanel, Severity};
use super::super::last_working::LastWorking;
use super::super::preview_pane::PreviewPane;
use super::super::problems::Problems;
use super::ERROR_GRACE;
use crate::ui::notify::Say;

pub(super) struct CompileFeedbackCtx {
    pub error_panel: ErrorPanel,
    pub editor_pane: EditorPane,
    pub preview_pane: PreviewPane,
    pub popout_pane: Rc<RefCell<Option<PreviewPane>>>,
    pub problems: Problems,
    pub dep_graph: DepGraph,
    pub project_root: PathBuf,
    pub has_compile_errors: Rc<RefCell<bool>>,
    /// The "Preview paused" pill over the dimmed last good preview.
    pub error_banner: Label,
    pub compile_rev: gtk4::Revealer,
    pub compile_progress: gtk4::ProgressBar,
    pub compile_btn: Button,
    pub toast_overlay: adw::ToastOverlay,
}

pub(super) fn wire_compile_feedback(ctx: &CompileFeedbackCtx) {
    let CompileFeedbackCtx {
        error_panel,
        editor_pane,
        preview_pane,
        popout_pane,
        problems,
        dep_graph,
        project_root,
        has_compile_errors,
        error_banner,
        compile_rev,
        compile_progress,
        compile_btn,
        toast_overlay,
    } = ctx;

    let error_panel_for_compile = error_panel.clone();
    let editor_for_diag = editor_pane.clone();
    let root_for_compile = project_root.clone();
    let popout_pane_for_compile = popout_pane.clone();
    let dep_graph_for_compile = dep_graph.clone();
    let problems_for_compile = problems.clone();
    let last_working = LastWorking::default();
    let last_working_for_compile = last_working.clone();
    let error_banner_lbl_for_compile = error_banner.clone();
    let preview_for_compile = preview_pane.clone();
    let problem_gen_for_compile: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let has_errors_for_compile = has_compile_errors.clone();

    let compile_rev_for_start = compile_rev.clone();
    let compile_bar_for_start = compile_progress.clone();
    let compile_btn_for_start = compile_btn.clone();
    // Holds the active pulse timer so we can cancel it before starting a new one.
    let pulse_timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));
    // A preview that updates in under a moment shows nothing at all; only a
    // slower one gets the progress bar and the gently pulsing button, so
    // typing never makes the screen flicker.
    let compile_epoch: Rc<std::cell::Cell<u32>> = Rc::new(std::cell::Cell::new(0));
    let epoch_for_start = compile_epoch.clone();
    preview_pane.set_on_compile_start(move || {
        let mine = epoch_for_start.get().wrapping_add(1);
        epoch_for_start.set(mine);
        let (epoch, btn, rev_c, bar_c, slot_c) = (
            epoch_for_start.clone(),
            compile_btn_for_start.clone(),
            compile_rev_for_start.clone(),
            compile_bar_for_start.clone(),
            pulse_timer.clone(),
        );
        glib::timeout_add_local_once(Duration::from_millis(900), move || {
            if epoch.get() != mine {
                return;
            }
            if !crate::ui::a11y::reduced_motion() {
                btn.add_css_class("compiling-pulse");
            }
            rev_c.set_reveal_child(true);
            if let Some(id) = slot_c.borrow_mut().take() {
                id.remove();
            }
            if crate::ui::a11y::reduced_motion() {
                // A still strip says "working" without moving.
                bar_c.set_fraction(0.5);
                return;
            }
            let (bar, rev, timer_slot) = (bar_c.clone(), rev_c.clone(), slot_c.clone());
            let id = glib::timeout_add_local(Duration::from_millis(80), move || {
                if rev.reveals_child() {
                    bar.pulse();
                    glib::ControlFlow::Continue
                } else {
                    *timer_slot.borrow_mut() = None;
                    glib::ControlFlow::Break
                }
            });
            *slot_c.borrow_mut() = Some(id);
        });
    });

    let compile_rev_for_cancel = compile_rev.clone();
    let compile_btn_for_cancel = compile_btn.clone();
    let epoch_for_cancel = compile_epoch.clone();
    preview_pane.set_on_compile_cancelled(move || {
        epoch_for_cancel.set(epoch_for_cancel.get().wrapping_add(1));
        compile_btn_for_cancel.remove_css_class("compiling-pulse");
        compile_rev_for_cancel.set_reveal_child(false);
    });

    let compile_rev_for_done = compile_rev.clone();
    let compile_btn_for_done = compile_btn.clone();
    let epoch_for_done = compile_epoch.clone();
    preview_pane.set_on_compile_done(move |result, warnings| {
        epoch_for_done.set(epoch_for_done.get().wrapping_add(1));
        compile_btn_for_done.remove_css_class("compiling-pulse");
        compile_rev_for_done.set_reveal_child(false);
        problem_gen_for_compile.set(problem_gen_for_compile.get() + 1);
        // Includes may have changed since the scope was last drawn.
        problems_for_compile.set_lsp_scope(
            preview_for_compile.root_file_path().as_deref(),
            editor_for_diag.get_active_path().as_deref(),
        );
        match &result {
            None => {
                *has_errors_for_compile.borrow_mut() = false;
                error_banner_lbl_for_compile.set_visible(false);
                preview_for_compile.set_stale(false);
                last_working_for_compile.record(preview_for_compile.compiled_texts());
                // A clean compile can still have warnings — deprecations,
                // unused imports. They are quiet notes: counted in the status
                // bar and listed in the panel on request, never opened by
                // themselves, and never a banner, toast or title change.
                let warns = if warnings.is_empty() {
                    Vec::new()
                } else {
                    parse_typst_errors(&warnings, &root_for_compile)
                };
                problems_for_compile.set_compile(warns);
                error_panel_for_compile.set_build_log(&warnings);
            }
            Some(stderr) => {
                let errors = parse_typst_errors(stderr, &root_for_compile);
                let stderr = stderr.clone();
                let show = {
                    let problems = problems_for_compile.clone();
                    let error_panel = error_panel_for_compile.clone();
                    let pill = error_banner_lbl_for_compile.clone();
                    let preview = preview_for_compile.clone();
                    let has_errors = has_errors_for_compile.clone();
                    move || {
                        *has_errors.borrow_mut() = true;
                        let err_count = errors
                            .iter()
                            .filter(|e| matches!(e.severity, Severity::Error))
                            .count();
                        let paused = err_count.max(1);
                        pill.set_text(&format!(
                            "Preview paused \u{2014} {paused} thing{} to look at",
                            if paused == 1 { "" } else { "s" }
                        ));
                        pill.set_visible(true);
                        preview.set_stale(true);
                        problems.set_compile(errors);
                        error_panel.set_build_log(&stderr);
                    }
                };
                let wait = editor_for_diag
                    .since_last_edit()
                    .map(|d| ERROR_GRACE.saturating_sub(d))
                    .unwrap_or_default();
                if wait.is_zero() {
                    show();
                } else {
                    let gen = problem_gen_for_compile.clone();
                    let my_gen = gen.get();
                    glib::timeout_add_local_once(wait, move || {
                        if gen.get() == my_gen {
                            show();
                        }
                    });
                }
            }
        }
        dep_graph_for_compile.refresh(None);
        if let Some(pane) = popout_pane_for_compile.borrow().as_ref() {
            pane.refresh_display();
        }
    });

    let editor_for_jump = editor_pane.clone();
    error_panel.set_on_jump(move |path, line| {
        if let Ok(content) = std::fs::read_to_string(&path) {
            editor_for_jump.open_file(path.clone(), &content);
        }
        editor_for_jump.jump_to_line(&path, line);
    });

    // Export log: toast with saved path
    {
        let toast_for_export = toast_overlay.clone();
        error_panel.set_on_export_done(move |path| {
            let t = adw::Toast::new(&format!("Saved for a helper at {path}"));
            t.set_timeout(4);
            toast_for_export.say(t);
        });
    }

    // "Still stuck?": what changed since the document last compiled cleanly,
    // and a way back to it that Ctrl+Z can undo.
    {
        let editor_now = editor_pane.clone();
        error_panel.set_stuck_source(last_working.clone(), move || editor_now.all_tab_texts());
        let editor = editor_pane.clone();
        let toasts = toast_overlay.clone();
        error_panel.set_on_go_back(move |texts, when| {
            let mut restored = Vec::new();
            for (path, text) in texts {
                if editor.state_has_file(&path) {
                    editor.set_content(&path, &text);
                    restored.push(path);
                }
            }
            if restored.is_empty() {
                return;
            }
            let toast = adw::Toast::new(&format!("Went back to the version from {when}."));
            toast.set_button_label(Some("Undo"));
            let editor = editor.clone();
            toast.connect_button_clicked(move |_| {
                for path in &restored {
                    editor.undo_in(path);
                }
            });
            toasts.say(toast);
        });
    }

    // Try-Fix: look up the matching pattern for this error's message and apply
    // its fix at the reported line, via an undoable buffer replace.
    {
        let editor_for_fix = editor_pane.clone();
        {
            let editor_for_src = editor_pane.clone();
            error_panel
                .set_source_line_provider(move |path, line| editor_for_src.line_text(path, line));
        }
        let fix_handler: Rc<dyn Fn(DiagMark)> = {
            let editor = editor_for_fix.clone();
            let toasts = toast_overlay.clone();
            Rc::new(move |mark: DiagMark| {
                // The problem may be in a file that isn't the active tab, or
                // isn't open at all: fix that file, not whatever is in front.
                if !editor.state_has_file(&mark.file) {
                    if let Ok(content) = std::fs::read_to_string(&mark.file) {
                        editor.open_file(mark.file.clone(), &content);
                    }
                }
                match editor.apply_fix(&mark) {
                    FixOutcome::Fixed => {}
                    FixOutcome::NotApplicable => {
                        toasts.say(adw::Toast::new(
                            "That part of the document has changed, so the fix no longer fits.",
                        ));
                    }
                    FixOutcome::DidNotHelp => {
                        let toast = adw::Toast::new("That didn't fix it.");
                        toast.set_button_label(Some("Undo"));
                        let editor = editor.clone();
                        let file = mark.file.clone();
                        toast.connect_button_clicked(move |_| editor.undo_in(&file));
                        toasts.say(toast);
                    }
                }
            })
        };
        {
            let handler = fix_handler.clone();
            error_panel.set_on_try_fix(move |mark| handler(mark));
        }
        {
            let handler = fix_handler.clone();
            editor_pane.set_on_fix_request(move |mark| handler(mark));
        }
    }
}
