//! Publication decisions belong to the file worker. Only the response to a conflict touches the UI.
use super::{claim_version, publish, OpenClaim};
use crate::{deferred_input, dialog_destination, App, Command, Discard, Elsewhere, FileOperation, FileResult};
use makepad_widgets::*;
use solid_model::{FileVersion, WriteMode};
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(crate) struct Observed {
    pub(crate) target: PathBuf,
    version: Option<FileVersion>,
}

impl Observed {
    fn read(path: PathBuf) -> Result<Self, String> {
        let version = FileVersion::read_existing(&path)
            .map_err(|error| format!("Could not check {}: {error}", path.display()))?;
        Ok(Self { target: path, version })
    }
}

#[derive(Clone)]
pub(crate) enum SaveRequest {
    Ordinary,
    InHand(crate::save_hand::Entry),
    SaveAs,
    Approved(Observed),
    Overwrite(Observed),
}

pub(super) enum SaveFailure { Conflict(String), Other(String) }
impl From<String> for SaveFailure {
    fn from(message: String) -> Self { Self::Other(message) }
}
impl SaveFailure {
    pub(super) fn message(self) -> String {
        match self { Self::Conflict(reason) | Self::Other(reason) => reason }
    }
}

impl App {
    pub(crate) fn write_document(&mut self, cx: &mut Cx, path: PathBuf, mode: WriteMode, request: SaveRequest) {
        if self.input_is_held() {
            self.hold_input(deferred_input::After::Save(path, mode, request));
            return;
        }
        if !matches!(request, SaveRequest::InHand(_)) && self.commit_reply_field(cx) == Some(false) {
            self.hold_input(deferred_input::After::Save(path, mode, request));
            return;
        }
        if self.s.editor.as_ref().is_some_and(|e| e.drawing.tool == crate::SketchTool::Path) {
            let save = (path.clone(), request.clone());
            if self.defer_chain(cx, move |app, cx| {
                let (path, request) = save;
                app.write_document(cx, path, mode, request);
            }) { return; }
        }
        let before = self.s.doc.revision();
        let note = self.s.editor.as_mut().and_then(|e| e.drawing.save_chain(&mut self.s.doc, e.id));
        if self.s.doc.revision() != before { self.document_changed(cx); }
        let note = match &request {
            SaveRequest::InHand(entry) => Some(self.save_receipt(cx, entry, note)),
            _ => note.map(crate::save_hand::Receipt::ordinary),
        };
        let snapshot = self.s.doc.save_snapshot();
        let revision = self.s.doc.revision();
        let previous = if mode == WriteMode::Replace { self.s.disk_version.clone() } else { None };
        let registry = super::Registry::current();
        let current = self.s.open_document.clone();
        let initial_link_target = self.s.initial_link_target.clone();
        self.start_file(cx, path, FileOperation::Save, move |path| {
            let snapshot = prepare_document(snapshot, path)?;
            let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
            let target = mode.destination(path).map_err(|error| format!("Could not save \"{name}\". {error}"))?;
            let recover = matches!(request, SaveRequest::Ordinary | SaveRequest::InHand(_) | SaveRequest::Overwrite(_));
            let probe = matches!(request, SaveRequest::SaveAs) && mode == WriteMode::Replace;
            let changed_destination = || format!("{name} changed on disk during Save As. Choose the destination again");
            let conflict = |reason| {
                let observed = WriteMode::Replace.destination(path).map_err(|e| e.to_string()).and_then(Observed::read);
                Ok(FileResult::SaveConflict(reason, observed))
            };
            let previous = match request {
                SaveRequest::Ordinary | SaveRequest::InHand(_) => {
                    if initial_link_target.is_some_and(|original| original != target) {
                        return conflict(super::changed(&name));
                    }
                    if let Err(reason) = super::check(&target, &name, previous.as_ref()) { return conflict(reason); }
                    previous
                }
                SaveRequest::Approved(observed) | SaveRequest::Overwrite(observed) => {
                    if observed.target != target {
                        if recover { return conflict(super::changed(&name)); }
                        return Err(changed_destination());
                    }
                    observed.version
                }
                SaveRequest::SaveAs if probe => Observed::read(target.clone())?.version,
                SaveRequest::SaveAs => None,
            };
            let lease = match claim_version(&registry, target.clone(), &target, previous.as_ref(), current, !probe) {
                Ok(OpenClaim::Held(lease)) => Some(lease),
                Ok(OpenClaim::Elsewhere) => return Ok(FileResult::Elsewhere(Elsewhere::SaveAs(mode, Observed { target, version: previous }))),
                Err(_) => None,
            };
            let mut published_lease = None;
            let result = snapshot.write_recorded_at(mode, &target, |stage, dest, new| {
                // Reserve the staged inode before it becomes visible under the chosen name.
                if let Some(held) = &lease {
                    if let Ok(OpenClaim::Held(next)) = claim_version(
                        &registry, target.clone(), stage, Some(new), Some(held.clone()), true) {
                        published_lease = Some(next);
                    }
                }
                if recover || mode == WriteMode::Replace {
                    publish(stage, dest, &name, previous.as_ref(), new, super::exchange)
                } else {
                    solid_model::publish_checked(stage, dest, None, |path| new.matches(path), super::exchange)
                        .map_err(|error| SaveFailure::Other(error.to_string()))
                }
            });
            match result {
                Ok(version) => Ok(FileResult::Saved(revision, note, version, published_lease)),
                Err(SaveFailure::Conflict(reason)) if recover => conflict(reason),
                Err(SaveFailure::Conflict(_)) => Err(changed_destination()),
                Err(error) => Err(error.message()),
            }
        });
    }

    pub(crate) fn close_save_choices(&mut self, cx: &mut Cx) {
        self.s.save_conflict = None;
        if self.s.confirm_discard == Some(Discard::Reload) { self.s.confirm_discard = None; }
        self.ui.view(cx, ids!(save_conflict)).set_visible(cx, false);
        self.ui.view(cx, ids!(copy_destination)).set_visible(cx, false);
        // The name keeps its text for the next form, which is another visit (law U (e)).
        self.answer_fields(cx, &[live_id!(conflict_name)], crate::panel_text::Answer::Closed);
    }

    pub(crate) fn handle_save_choices(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        let Some((path, observed)) = self.s.save_conflict.as_ref() else { return false };
        if self.s.file.is_some() { return false; }
        if self.ui.button(cx, ids!(reload_file)).clicked(actions) {
            self.command(cx, Command::Discard(Discard::Reload));
        } else if self.ui.button(cx, ids!(overwrite_file)).clicked(actions) {
            match observed.clone() {
                Ok(version) => self.write_document(cx, path.clone(), WriteMode::Replace, SaveRequest::Overwrite(version)),
                Err(reason) => self.status(cx, &reason),
            }
        } else if self.ui.button(cx, ids!(conflict_save_as)).clicked(actions) {
            self.s.confirm_discard = None;
            self.ui.view(cx, ids!(copy_destination)).set_visible(cx, true);
            let field = self.ui.text_input(cx, ids!(conflict_name));
            field.set_text(cx, "");
            self.give_field_keys(cx, live_id!(conflict_name), crate::field_keys::Caret::Keep);
            self.status(cx, "Enter a new filename or a full path");
        } else if self.ui.view(cx, ids!(copy_destination)).visible()
            && (self.ui.button(cx, ids!(save_copy)).clicked(actions)
                || self.ui.text_input(cx, ids!(conflict_name)).returned(actions).is_some()) {
            let name = self.ui.text_input(cx, ids!(conflict_name)).text();
            if name.trim().is_empty() {
                // Law U (e): the refused name keeps its visit (a refusal by the disk answers in
                // `file_commands`).
                self.answer_fields(cx, &[live_id!(conflict_name)], crate::panel_text::Answer::Refused);
                self.status(cx, "Enter a new filename or a full path");
            } else {
                let copy = path.with_file_name(name);
                self.write_document(cx, dialog_destination(copy, "solid").0, WriteMode::CreateNew, SaveRequest::SaveAs);
            }
        } else if self.ui.button(cx, ids!(cancel_conflict)).clicked(actions) {
            self.close_save_choices(cx);
            self.status(cx, "Save cancelled");
        } else { return false; }
        true
    }
}

fn prepare_document(snapshot: solid_model::FileSnapshot, path: &Path) -> Result<solid_model::PreparedSave, String> {
    #[cfg(test)]
    assert_eq!(std::thread::current().name(), Some("solid-file"));
    snapshot.into_document().prepare_save(path)
}
