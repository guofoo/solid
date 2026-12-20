//! Files: New, Open, Save, Save As and Export, the file worker's results, and closing.

use super::*;
use crate::working_files::HeldCopy;
use std::path::Path;

pub(crate) fn launch_path(mut args: impl Iterator<Item = std::ffi::OsString>) -> Option<PathBuf> {
    args.find(|arg| !arg.as_encoded_bytes().starts_with(b"--")).map(PathBuf::from)
}

pub(crate) fn dialog_destination(mut path: PathBuf, extension: &str) -> (PathBuf, WriteMode) {
    if path.extension().is_none() && path.set_extension(extension) {
        (path, WriteMode::CreateNew)
    } else {
        (path, WriteMode::Replace)
    }
}

impl App {
    // Files.

    pub(crate) fn allow_close(&mut self, cx: &mut Cx, kind: Discard) -> bool {
        if self.hold_input(deferred_input::After::Close(kind)) { return false; }
        // Solid does not end while a file is being written: it says so and closes when
        // the write is confirmed (N-078). The first request also asks for a recovery copy
        // of the document as it is, and the status says what became of it. Asking again
        // ends at once once that copy is written, or once the person has been told it
        // could not be; while the copy is still being written, the second request waits
        // for that one small write and then acts on it (review F, finding 1). A request
        // after that ends at once.
        if self.s.file.as_ref().is_some_and(|f| f.operation == FileOperation::Save) {
            self.clean_close = false;
            match self.closing {
                Closing::No => {
                    self.closing = Closing::AfterSave(kind);
                    self.request_held_copy();
                }
                Closing::AfterSave(_) if matches!(self.held_copy(), HeldCopy::Pending(_)) => {
                    self.closing = Closing::AfterCopy(kind);
                }
                Closing::AfterSave(_) | Closing::AfterCopy(_) | Closing::Now => {
                    self.closing = Closing::Now;
                    return true;
                }
            }
            self.show_status(cx, ""); // the status names the held close while the file is written
            return false;
        }
        // N-360: a refused field stops the close or the quit, as at the window's Close.
        if self.s.file.is_none() && self.s.accepts_commands() && (cx.key_focus_takes_text() || self.field_in_hand(cx).is_some())
            && self.commit_fields(cx, None) == crate::commands::FieldCommit::Refused {
            return false;
        }
        if self.hold_input(deferred_input::After::Close(kind)) { return false; }
        self.clean_close = self.command(cx, Command::Discard(kind));
        self.clean_close
    }

    pub(crate) fn new_document(&mut self, cx: &mut Cx) {
        self.close_save_choices(cx);
        self.switched_working_file(cx, None, false);
        self.s.added.clear();
        self.s.clear_builds();
        self.sketch_presentation = Default::default();
        self.replace_document(cx, Document::new());
        self.s.path = None;
        self.s.initial_link_target = None;
        self.s.disk_version = None;
        self.s.open_document = None;
        self.ui.solid_viewport(cx, ids!(viewport)).reset_camera(cx, false, false);
        self.status(cx, "New document");
        self.document_changed(cx);
    }

    pub(crate) fn ask_open(&mut self, cx: &mut Cx) {
        self.status(cx, "Choose a document to open");
        self.s.preparing_stl = None;
        self.s.export_destination = None;
        self.s.asked = Some(Asked::Open(self.s.doc.revision()));
        cx.open_select_file_dialog(
            FileDialog::new().set_title("Open a Solid document".into()).add_filter("Solid document".into(), vec!["solid".into()]),
        );
    }

    pub(crate) fn ask_save(&mut self, cx: &mut Cx) {
        self.status(cx, "Choose where to save the document");
        self.s.preparing_stl = None;
        self.s.export_destination = None;
        self.s.asked = Some(Asked::Save);
        let name = self
            .s
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled.solid".into());
        cx.open_save_file_dialog(
            FileDialog::new()
                .set_title("Save the document".into())
                .set_filename(name)
                .add_filter("Solid document".into(), vec!["solid".into()]),
        );
    }

    pub(crate) fn ask_export(&mut self, cx: &mut Cx, format: export::Format) {
        if self.s.export_destination.is_some() { return; }
        match self.s.prepare_export(format) {
            Ok(()) => self.status(cx, &format!("Preparing {}",format.label())),
            Err(error) => self.status(cx, &error),
        }
    }

    pub(crate) fn show_export_dialog_when_ready(&mut self, cx: &mut Cx) {
        if let Some((_, format)) = self.s.export_destination.as_ref() {
            if let Err(error) = self.s.prepare_export(*format) {
                self.s.export_destination = None;
                self.status(cx, &error);
                return;
            }
        }
        let Some(result) = self.s.prepared_stl() else { return };
        let destination = self.s.export_destination.take();
        match result {
            Ok(stl) => {
                if let Some((checked, _)) = destination {
                    self.start_file(cx, checked.path().to_owned(), FileOperation::Save, move |output| {
                        stl.publish(&checked)?;
                        Ok(FileResult::Exported(stl.success(output)))
                    });
                    return;
                }
                let format = stl.format;
                let label = format.label();
                self.s.asked = Some(Asked::Export(self.s.doc.revision(), stl));
                self.status(cx, &format!("Choose where to export the {label}"));
                cx.open_save_file_dialog(FileDialog::new()
                    .set_title(format!("Export {label}"))
                    .set_filename(export::suggested_name(self.s.path.as_deref(),format))
                    .add_filter(if format==export::Format::Step {"STEP solid"} else {"Binary STL"}.into(), vec![format.extension().into()]));
            }
            Err(error) => self.status(cx, &error),
        }
    }

    pub(crate) fn export_to(&mut self, cx: &mut Cx, path: PathBuf, stl: export::EncodedExport) {
        let document = self.s.path.clone();
        self.start_file(cx, path, FileOperation::Save, move |path| {
            let checked = export::chosen_output(path.to_owned(), document.as_deref(), stl.format)?;
            stl.publish(&checked)?;
            Ok(FileResult::Exported(stl.success(checked.path())))
        });
    }

    pub(crate) fn save(&mut self, cx: &mut Cx) {
        match self.s.path.clone() {
            Some(path) => self.save_to(cx, path),
            None => self.ask_save(cx),
        }
    }

    fn save_mode(&self, path: &PathBuf) -> WriteMode {
        if self.s.path.as_ref() == Some(path) && (self.s.disk_version.is_some() || self.s.initial_link_target.is_some()) {
            WriteMode::Replace
        } else { WriteMode::CreateNew }
    }

    pub(crate) fn save_in_hand(&mut self, cx: &mut Cx) {
        let path = self.s.path.clone().unwrap();
        let entry = self.enter_save_field(cx);
        self.write_document(cx, path.clone(), self.save_mode(&path), SaveRequest::InHand(entry));
    }

    pub(crate) fn save_to(&mut self, cx: &mut Cx, path: PathBuf) {
        self.write_document(cx, path.clone(), self.save_mode(&path), SaveRequest::Ordinary);
    }

    pub(crate) fn open_from(&mut self, cx: &mut Cx, path: PathBuf) {
        self.read_document(cx, path, false, None);
    }

    pub(crate) fn read_document(&mut self, cx: &mut Cx, path: PathBuf, allow_new: bool, approved: Option<PathBuf>) {
        let step_hint = import::step_suffix(&path);
        let registry = disk::Registry::current();
        let current = self.s.open_document.clone();
        let operation = if step_hint { FileOperation::Import } else { FileOperation::Open };
        self.start_file(cx, path, operation, move |path| {
            if allow_new && !step_hint && path.metadata().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
                let target = path.is_symlink().then(|| WriteMode::Replace.destination(path)).transpose()
                    .map_err(|error| format!("Could not open \"{}\". {error}", path.display()))?;
                return Ok(FileResult::NewPath(target));
            }
            let resolved = WriteMode::Replace.destination(path).ok();
            let read_path = resolved.as_deref().unwrap_or(path);
            let (version, input) = import::recorded(read_path, path)?;
            let text = version.text()?;
            if import::step_content(path, text) {
                let (doc, omitted) = import::read(path, text)?;
                return Ok(FileResult::Imported(doc, omitted));
            }
            let lease = if let Some(target) = resolved {
                let anyway = approved.as_ref() == Some(&target);
                match disk::claim_opened(&registry, target.clone(), input, current, anyway) {
                    Ok(disk::OpenClaim::Held(lease)) => Some(lease),
                    Ok(disk::OpenClaim::Elsewhere) => return Ok(FileResult::Elsewhere(Elsewhere::Open(target))),
                    Err(_) => None,
                }
            } else { None };
            let doc = Document::from_json(text).map_err(|e| format!("Could not open {}. {e}", path.display()))?;
            Ok(FileResult::Opened(doc, version, lease))
        });
    }

    pub(crate) fn answer_open_elsewhere(&mut self, cx: &mut Cx, open: bool) {
        let Some((path, choice)) = self.s.open_elsewhere.take() else { return };
        self.ui.view(cx, ids!(open_conflict)).set_visible(cx, false);
        self.ui.label(cx, ids!(status)).set_visible(cx, true);
        self.ui.label(cx, ids!(hint)).set_visible(cx, true);
        match (open, choice) {
            (true, Elsewhere::Open(target)) if self.files.as_ref().is_some_and(|f| f.pending_recovery.is_some()) => self.open_recovered(cx, Some(target)),
            (true, Elsewhere::Open(target)) => self.read_document(cx, path, false, Some(target)),
            (true, Elsewhere::SaveAs(mode, version)) =>
                self.write_document(cx, path, mode, SaveRequest::Approved(version)),
            (false, Elsewhere::Open(_)) => {
                if let Some(f) = &mut self.files { f.pending_recovery = None; }
                self.scan_first_files();
                self.status(cx, "Open cancelled");
            }
            (false, Elsewhere::SaveAs(..)) => {
                self.close_prompt = None;
                self.status(cx, "Save cancelled");
            }
        }
        SignalToUI::set_ui_signal();
    }

    pub(crate) fn start_file(&mut self, cx: &mut Cx, path: PathBuf, operation: FileOperation,
        work: impl FnOnce(&std::path::Path) -> Result<FileResult, String> + Send + 'static) {
        if let Some(file) = &self.s.file { self.status(cx, file.operation.message()); return; }
        let target = path.clone();
        let started = solid_worker::spawn_reply(
            std::thread::Builder::new().name("solid-file".into()),
            move || work(&target),
            #[cfg(test)]
            crate::tests::worker_notice::wake_ui(),
            #[cfg(not(test))]
            SignalToUI::set_ui_signal,
        );
        match started {
            Ok(receive) => {
                self.s.file = Some(PendingFile { operation, path, receive });
                if operation == FileOperation::Save {
                    self.receipt(cx, operation.message());
                } else {
                    self.status(cx, operation.message());
                }
            }
            Err(e) => {
                if operation == FileOperation::Save { self.close_prompt = None; }
                self.status(cx, &format!("Could not start file operation for {}: {e}", path.display()));
            }
        }
    }

    pub(crate) fn note_missing_lease(&mut self, message: &mut String) {
        if self.s.open_document.is_none() && !self.s.lease_warning_shown {
            message.push_str(". Cannot tell whether the file is open in another copy of Solid");
            self.s.lease_warning_shown = true;
        }
    }

    pub(crate) fn acknowledge_file_save(&mut self, path: &std::path::Path, revision: u64,
        version: solid_model::FileVersion, lease: Option<Arc<disk::OpenDocument>>) {
        self.s.doc.acknowledge_save(revision);
        self.s.open_document = lease;
        self.s.disk_version = Some(version);
        self.s.initial_link_target = None;
        self.s.path = Some(path.to_owned());
        self.saved_working_file(path);
    }

    pub(crate) fn finish_file(&mut self, cx: &mut Cx) {
        use std::sync::mpsc::TryRecvError;
        let Some(file) = &self.s.file else { return };
        let result = match file.receive.try_recv() {
            Ok(Ok(result)) => result,
            Ok(Err(exit)) => Err(format!("The file {exit} while working on {}", file.path.display())),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(format!("File operation stopped for {}", file.path.display())),
        };
        let operation = file.operation;
        let path = self.s.file.take().unwrap().path;
        let written = matches!(result, Ok(FileResult::Saved(..) | FileResult::Exported(_)));
        self.apply_file_result(cx, operation, path, result);
        self.collect_answer(cx);
        // A quit held for this write: close now that it is confirmed. Anything else
        // (a failure, a decision to make) keeps the window open to say so.
        if let Closing::AfterSave(kind) | Closing::AfterCopy(kind) = std::mem::take(&mut self.closing) {
            if !written {
                let message = self.status_said.0.clone();
                self.status(cx, &format!("{message}. Solid did not close"));
            } else if if kind == Discard::Close { self.request_window_close(cx) } else { self.allow_close(cx, kind) } {
                cx.quit();
            }
        }
    }

    pub(crate) fn apply_file_result(&mut self, cx: &mut Cx, operation: FileOperation, path: PathBuf,
        result: Result<FileResult, String>) {
        match result {
            Ok(FileResult::Saved(revision, note, version, lease)) => {
                self.close_save_choices(cx);
                self.acknowledge_file_save(&path, revision, version, lease);
                let mut message = format!("Saved {}", path.display());
                let pending = note.as_ref().is_some_and(|n| n.pending);
                if let Some(note) = note {
                    message = note.words(self, message);
                }
                self.note_missing_lease(&mut message);
                self.receipt(cx, &message);
                if pending { self.keep_until_built(); }
                self.refresh_panels(cx);
                self.finish_close_save(cx);
                return;
            }
            Ok(FileResult::ExportDestination(checked, format)) => {
                self.s.export_destination = Some((checked, format));
                self.status(cx, &format!("Preparing {}", format.label()));
                SignalToUI::set_ui_signal();
                return;
            }
            Ok(FileResult::Exported(count)) => {
                self.status(cx, &count);
                return;
            }
            Ok(FileResult::SaveConflict(reason, observed)) => {
                self.close_prompt = None;
                self.s.save_conflict = Some((path, observed));
                self.ui.view(cx, ids!(save_conflict)).set_visible(cx, true);
                self.ui.view(cx, ids!(copy_destination)).set_visible(cx, false);
                self.status(cx, &reason);
                return;
            }
            Ok(FileResult::NewPath(target)) => {
                self.s.initial_link_target = target;
                self.switched_working_file(cx, Some(&path), false);
                self.s.disk_version = None;
                self.s.path = Some(path);
                self.status(cx, "Ready");
            }
            Ok(FileResult::Imported(doc, omitted)) => {
                self.switched_working_file(cx, Some(&path), true);
                self.finish_import(cx, doc, path, omitted);
            }
            Ok(FileResult::Recovered(doc, version, lease, record, original)) => {
                self.close_save_choices(cx);
                self.sketch_presentation = Default::default();
                self.replace_document(cx, doc);
                self.s.disk_version = version;
                self.s.open_document = lease;
                self.accept_recovery(cx, record, original);
            }
            Ok(FileResult::Elsewhere(choice)) => {
                if self.s.doc.items().is_empty() { self.refresh_panels(cx); }
                let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
                let shown = name.chars().take(48).collect::<String>();
                let abbreviation = if shown.len() < name.len() { "…" } else { "" };
                let name = format!("{shown}{abbreviation}");
                self.ui.label(cx, ids!(open_conflict_text))
                    .set_text(cx, &format!("{name} is already open in another copy of Solid"));
                let action = match choice { Elsewhere::Open(_) => "Open Anyway", Elsewhere::SaveAs(..) => "Save Anyway" };
                self.ui.button(cx, ids!(open_anyway)).set_text(cx, action);
                self.s.open_elsewhere = Some((path, choice));
                self.ui.label(cx, ids!(status)).set_visible(cx, false);
                self.ui.label(cx, ids!(hint)).set_visible(cx, false);
                self.ui.view(cx, ids!(open_conflict)).set_visible(cx, true);
                self.ui.button(cx, ids!(cancel_open)).set_key_focus(cx);
                return;
            }
            Ok(FileResult::Opened(doc, version, lease)) => {
                self.close_save_choices(cx);
                self.s.open_document = lease;
                self.s.initial_link_target = None;
                self.switched_working_file(cx, Some(&path), true);
                self.s.disk_version = Some(version);
                self.sketch_presentation = Default::default();
                self.replace_document(cx, doc);
                let mut message = format!("Opened {}", path.file_name().unwrap_or(path.as_os_str()).to_string_lossy());
                for note in self.s.doc.unknown_fields().into_iter().chain(self.s.doc.open_notes().iter().map(String::as_str)) {
                    message.push_str(". ");
                    message.push_str(note);
                }
                if let Some(note) = repeated_names_note(&self.s.doc) {
                    message.push_str(". ");
                    message.push_str(&note);
                }
                self.note_missing_lease(&mut message);
                self.status(cx, &message);
                self.s.path = Some(path);
                let roots = self.s.doc.roots();
                let bodies: Vec<_> = roots.iter().filter(|i| i.visible && i.is_body()).map(|i| i.id).collect();
                let frame_sketches = bodies.is_empty() && roots.iter().any(|item| !item.is_body());
                let viewport = self.ui.solid_viewport(cx, ids!(viewport));
                viewport.reset_camera(cx, !bodies.is_empty(), frame_sketches);
                // Open can publish the roots separately. Include each in the fit once it is drawn.
                viewport.frame_additions(bodies);
                self.s.added.clear();
                self.s.clear_builds();
            }
            // The model's message already names the file: "Could not open \"...\". Why."
            Err(e) => {
                if operation == FileOperation::Save { self.close_prompt = None; }
                // The name for a copy the disk refused keeps its visit (law U (e)).
                if operation == FileOperation::Save && self.ui.view(cx, ids!(copy_destination)).visible() {
                    self.answer_fields(cx, &[live_id!(conflict_name)], crate::panel_text::Answer::Refused);
                }
                match operation {
                    FileOperation::Open | FileOperation::Import => self.failed_working_open(cx, &path),
                    FileOperation::Save => self.scan_first_files(),
                }
                self.status(cx, &e);
            }
        }
        self.document_changed(cx);
    }

    /// What the log says when the person ended Solid without waiting for a Save: a recovery
    /// copy is called kept only when its write was confirmed.
    pub(crate) fn closed_without_waiting(&self, path: &Path) -> String {
        let path = path.display();
        let lost = self.lost_without_copy();
        match self.held_copy() {
            HeldCopy::Written => format!("Closed without waiting for {path}; the recovery copy is kept"),
            HeldCopy::NotNeeded => format!("Closed without waiting for {path}; there were no unsaved changes"),
            HeldCopy::Failed(e) => format!(
                "Closed without waiting for {path}; the recovery copy could not be written ({e}), and quitting lost {lost}"
            ),
            HeldCopy::Pending(_) => format!(
                "Closed without waiting for {path}; the recovery copy was not confirmed, and quitting may have lost {lost}"
            ),
        }
    }

    /// The status while a Quit or a close waits for a Save (N-078; review F, finding 1).
    pub(crate) fn held_close_notice(&self, kind: Discard) -> String {
        let (again, ending) = if kind == Discard::Quit { ("Quit", "Quitting") } else { ("Close", "Closing") };
        let saving = "Saving ... Solid will close when the file is written.";
        let lost = self.lost_without_copy();
        match (self.closing, self.held_copy()) {
            (Closing::AfterCopy(_), HeldCopy::Pending(_)) => format!(
                "Saving ... Writing the recovery copy; Solid will close when it is written. \
                 {again} again to close now: {ending} now loses {lost}"
            ),
            (_, HeldCopy::Pending(_)) => format!("{saving} Writing the recovery copy ..."),
            (_, HeldCopy::Written) => {
                format!("{saving} Your changes are in the recovery copy. {again} again to close without waiting")
            }
            (_, HeldCopy::NotNeeded) => {
                format!("{saving} There are no unsaved changes. {again} again to close without waiting")
            }
            (_, HeldCopy::Failed(e)) => format!(
                "{saving} Could not write the recovery copy: {e}. {ending} now loses {lost}. \
                 {again} again to close without waiting"
            ),
        }
    }

    /// What `handle_shutdown` does: finish or keep the file work in flight, then the working files.
    pub(crate) fn finish_at_shutdown(&mut self, _cx: &mut Cx) {
        // Shutdown is the final notification, after the event loop has decided to exit.
        // A writer needs no UI callbacks to finish the sync and rename.
        let mut discard = self.clean_close || !self.s.is_modified();
        if let Some(file) = self.s.file.take() {
            // A pending picker, conflicting destination or lost worker reply has
            // not replaced this document. Preserve its checkpoint at shutdown.
            discard = false;
            if file.operation == FileOperation::Save && self.closing == Closing::Now {
                eprintln!("{}", self.closed_without_waiting(&file.path));
            } else if file.operation == FileOperation::Save {
                // The wait ends on a fact, not on a clock (N-078): the write is confirmed,
                // or the writer has ended (a panic or a disconnection is a reply too).
                match file.receive.recv() {
                    Ok(Ok(Ok(FileResult::Saved(revision, _, version, lease)))) => {
                        self.acknowledge_file_save(&file.path, revision, version, lease);
                        discard = !self.s.is_modified();
                    }
                    Ok(Ok(Ok(_))) => {}
                    Ok(Ok(Err(reason))) => eprintln!("{reason}"),
                    Ok(Err(exit)) => eprintln!("The file {exit} while working on {}", file.path.display()),
                    Err(_) => eprintln!("The file worker ended without a result for {}", file.path.display()),
                }
            }
        }
        self.finish_working_files(discard, self.closing != Closing::Now);
    }
}

#[cfg(test)]
mod tests;

/// An older file can hold two rows of one name; it opens, and says so once (N-090).
pub(crate) fn repeated_names_note(doc: &Document) -> Option<String> {
    match doc.repeated_names().as_slice() {
        [] => None,
        [one] => Some(format!("More than one row is named {one}: rename one so each name says which row it is")),
        [first @ .., last] => Some(format!(
            "More than one row is named {} or {last}: rename them so each name says which row it is",
            first.join(", "),
        )),
    }
}
