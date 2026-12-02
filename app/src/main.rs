//! Solid: the application window.
//!
//! One window: a toolbar, the object list on the left, the 3D view in the middle, the properties
//! panel on the right and a status bar. The document (`solid-model`) is the single source of
//! truth. Every command changes the document and then calls [`App::document_changed`], which
//! sends the root solids to the modeling worker (`solid-engine`), gives the view the bodies and
//! refreshes the panels. Sketch solves run here. Body evaluation runs on the worker.

pub use makepad_widgets;

mod close_prompt;
mod combine;
mod field_choices;
mod history;
mod dimensions;
mod disk;
mod recent;
mod recovery;
mod working_files;
mod export;
mod import;
mod features;
mod part_sketch;
mod extrusion_ends;
mod field_number;
use field_number::{Quantity, read_value};
mod finish;
use finish::Finish;
mod inspect_view;
mod mass_properties;
mod measurement;
use measurement::Tool;
mod object_list;
mod tree_menu;
mod feature_dimensions;
mod parts;
mod patterns;
mod planes;
use parts::PickedPart;
mod replacement;
mod rotate;
mod sections;
mod sketch_tools;
mod sketch_ui;
mod sketch_timing;
mod sketch_copies;
mod sketch_trim;
mod worker_failures;
mod layout;
mod state;
mod fields;
mod replies;
mod refresh;
mod picks;
mod file_commands;
use file_commands::{launch_path, dialog_destination};
use replies::{display_worker, ensure_build_worker, view_mesh};
#[cfg(test)]
use replies::VIEW_MESH_BUILDS;
use fields::{show_number, Field, FieldExit, EditStatus};
#[cfg(test)]
use fields::apply_field;
use state::{BuiltBody, Asked, Discard, Closing, Interaction, Command, FileResult, Elsewhere, PendingFile, FileOperation, State};
use features::{Editor, Feature, SketchCommand};
use sketch_tools::{Drawing, Effect, SketchTool};

use makepad_widgets::makepad_platform::event::finger::TouchState;
use makepad_widgets::makepad_platform::thread::SignalToUI;
use makepad_widgets::*;
use object_list::ObjectListWidgetRefExt;
use solid_engine::{DisplayWorker, Mesh, MeshEngine, Plane, Worker};
#[cfg(test)]
use solid_model::Shape;
use solid_model::{CombineMode, Document, ItemId, ShapeKind, WriteMode};
use solid_viewport::{MeshData, SceneBody, SolidViewportWidgetRefExt, StandardView, ViewportAction};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

app_main!(App);

/// The colours of the properties panel's swatches, in order.
const SWATCHES: [[u8; 3]; 8] = [
    [0xa8, 0xb2, 0xc0],
    [0xc4, 0xaa, 0x78],
    [0x8c, 0xb4, 0x96],
    [0xbe, 0x8c, 0x8c],
    [0x96, 0xa0, 0xc8],
    [0xd9, 0xc3, 0x6a],
    [0x6f, 0xa8, 0xc9],
    [0xd9, 0x8a, 0x5b],
];

use disk::SaveRequest;

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[live]
    constraint_row: ScriptObjectRef,
    #[rust]
    s: State,
    #[rust] inspector: Option<feature_dimensions::Inspector>,
    #[rust]
    files: Option<working_files::Files>,
    #[rust] clean_close: bool,
    #[rust] closing: Closing,
    #[rust] close_prompt: Option<close_prompt::ClosePrompt>,
    #[rust]
    committed_sketches: Vec<solid_viewport::SceneSketch>,
    #[rust]
    sketch_fill: solid_engine::SketchFillCache,
    #[rust]
    sketch_frame: Option<(ItemId, solid_viewport::SketchPlane)>,
    #[rust]
    dimension_value_focus: bool,
    #[rust]
    replacements: Option<replacement::Mailbox>,
    #[rust]
    builds_waiting_for_release: bool,
    #[rust]
    pending_hole_fields: Option<replacement::PendingHoleFields>,
    #[rust] edge_reply:Option<finish::EdgeReply>,
    #[rust]
    pending_face_sketch: Option<finish::PendingFaceSketch>,
    #[rust]
    pending_plane: Option<planes::PendingPlane>,
    #[rust] pending_sketch_hint: Option<(u64, std::sync::mpsc::Receiver<Option<String>>)>,
    #[rust]
    displayed_revision: u64,
    #[rust]
    build_view: (Option<ItemId>, Vec<ItemId>),
    #[rust]
    sketch_selection: Vec<ItemId>,
    #[rust]
    edit_status: Option<EditStatus>,
    #[rust]
    hole_creation_notice: Option<(ItemId, u64)>,
    #[rust]
    #[rust]
    waiting_for_field: Option<(Command, u64, Vec<ItemId>)>,
}

fn shortcut(key_code: KeyCode, modifiers: KeyModifiers, field_focused: bool) -> Option<Command> {
    if field_focused { return None; }
    let modifier = modifiers.logo || modifiers.control;
    let command = match key_code {
        KeyCode::KeyZ if modifier && modifiers.shift => Command::Redo,
        KeyCode::KeyZ if modifier => Command::Undo,
        KeyCode::KeyY if modifier => Command::Redo,
        KeyCode::KeyS if modifier && modifiers.shift => Command::SaveAs,
        KeyCode::KeyS if modifier => Command::Save,
        KeyCode::KeyO if modifier => Command::Discard(Discard::Open),
        KeyCode::KeyN if modifier => Command::Discard(Discard::New),
        KeyCode::KeyD if modifier => Command::Duplicate,
        KeyCode::KeyA if modifier => Command::SelectAll,
        KeyCode::Delete if modifiers.shift => Command::DeletePart,
        KeyCode::Delete | KeyCode::Backspace => Command::Delete,
        KeyCode::Escape => Command::Pick(None, false),
        KeyCode::KeyF => Command::Fit,
        KeyCode::KeyQ if !modifiers.logo => Command::Tool(Tool::Select),
        KeyCode::KeyW => Command::Tool(Tool::Move),
        KeyCode::KeyE => Command::Tool(Tool::Rotate),
        _ => return None,
    };
    Some(command)
}

impl App {

    // The properties panel.

    /// A field of the panel lost the focus or took Return: applies what it holds.
    fn commit_fields(&mut self, cx: &mut Cx, actions: Option<&Actions>) -> bool {
        let Some(id) = self.s.props_item else {
            return false;
        };
        let mut message = None;
        let mut ended = false;
        let mut cancel_dimension = false;
        for (key, field, ref shown) in self.s.shown_fields.clone() {
            let input = self.ui.text_input(cx, &[key]);
            let exit = if let Some(actions) = actions {
                if input.escaped(actions) {
                    FieldExit::Escape
                } else if let Some((text, _)) = input.returned(actions) {
                    FieldExit::Return(text)
                } else if input.key_focus_lost(actions) {
                    FieldExit::Blur(input.text())
                } else {
                    continue;
                }
            } else if input.text() != *shown {
                // A worker reply or native close can precede focus loss. The panel
                // still names the original item and only rendered fields are here.
                FieldExit::Blur(input.text())
            } else {
                continue;
            };
            ended = true;
            cancel_dimension |= matches!(exit, FieldExit::Escape)
                && matches!(field, Field::Dimension(_));
            if exit.focuses_view() {
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            }
            if let Some(status) = exit.finish_displayed(&mut self.s, id, field, shown) {
                message = Some(status);
            }
        }
        if let Some(message) = message {
            self.status(cx, &message);
            self.document_changed(cx);
        }
        if cancel_dimension { self.cancel_dimension_tool(cx); }
        ended
    }

    fn input_interaction(&self, cx: &Cx, event: &Event) -> Option<Interaction> {
        use Interaction::*;
        let target = |activates, hit: &dyn Fn(WidgetRef) -> bool| {
            if activates {
                if let Some(kind) = self.recent_hit(cx, hit) { return Request(kind); }
            }
            [(ids!(recover_open), Request(Discard::Recover)), (ids!(recover_discard), Request(Discard::Backup)),
             (ids!(viewport), Canvas), (ids!(section_on_face), FaceButton),
             (ids!(new_doc), Request(Discard::New)), (ids!(open_doc), Request(Discard::Open)), (ids!(import_step), Request(Discard::Import)), (ids!(reload_file), Request(Discard::Reload))]
                .into_iter().find_map(|(id, input)| hit(self.ui.widget(cx, id)).then_some(input))
                .filter(|input| activates || !matches!(input, Request(_))).unwrap_or(Command)
        };
        let at = |p, primary| target(primary, &|w| w.area().rect(cx).contains(p));
        match event {
            Event::MouseDown(m) => Some(at(m.abs, m.button.is_primary())),
            Event::MouseUp(m) => Some(at(m.abs, m.button.is_primary())),
            Event::TouchUpdate(t) => t.touches.iter().find(|p| matches!(p.state, TouchState::Start | TouchState::Stop))
                .map(|p| at(p.abs, true)),
            Event::A11yAction(a) => Some(target(a.action == a11y_tree::Actions::PRESS,
                &|w| w.widget_uid().0 == cx.a11y.action_owner(a.node).uid())),
            Event::KeyDown(k) if k.key_code == KeyCode::Escape => Some(Escape),
            Event::KeyDown(k) if k.key_code == KeyCode::KeyQ && k.modifiers.logo => Some(Request(Discard::Quit)),
            Event::KeyDown(k) => Some(shortcut(k.key_code, k.modifiers, cx.key_focus_takes_text()).map_or(Key, Into::into)),
            Event::TextInput(_) => Some(Key),
            Event::Scroll(_) => Some(Command),
            Event::MacosMenuCommand(id) if *id == live_id!(quit) => Some(Request(Discard::Quit)),
            Event::MacosMenuCommand(_) => Some(Command),
            _ => None,
        }
    }

    fn command(&mut self, cx: &mut Cx, command: Command) -> bool {
        if !matches!(command, Command::Fit | Command::View(_) | Command::Display(_) | Command::Perspective) {
            self.cancel_mirror_pick(cx);
        }
        // A command may race the signal from a worker that just died.
        let failures = if self.s.file.is_none() && self.s.open_elsewhere.is_none() {
            self.s.take_command_worker_failures()
        } else {
            Vec::new()
        };
        if self.inspector.is_some() {
            self.inspector = None;
            self.refresh_measure_overlay(cx);
            self.ui.solid_viewport(cx, ids!(viewport)).set_label_picking(false);
            self.ui.widget(cx, ids!(driving_row)).set_visible(cx, false);
        }
        self.pending_face_sketch=None;
        self.pending_plane=None;
        if self.s.begin_interaction(command.into()) { self.sync_section(cx); }
        let handled = self.execute_command(cx, command);
        if !failures.is_empty() {
            self.build_status(cx, failures.join(" "));
        }
        handled
    }

    // A reply may resume the command that initiated it without starting a new interaction.
    fn execute_command(&mut self, cx: &mut Cx, command: Command) -> bool {
        let command = match command {
            Command::Tool(Tool::Select) if self.s.editor.is_some() => Command::Sketch(SketchCommand::Tool(SketchTool::Pick)),
            other => other,
        };
        if let Some(message) = self.s.file_refusal(command) {
            self.status(cx, message);
            return false;
        }
        self.waiting_for_field = None;
        if self.s.blocks_in_sketch(command) {
            self.status(cx, "Finish the sketch first");
            return false;
        }
        if !self.s.command_allowed(command) {
            if self.s.drag.is_some() && matches!(command, Command::Combine(_) | Command::ExportStl | Command::ExportStep) {
                self.status(cx, "Release the handle to use this command");
            }
            if let (None, Command::Discard(kind)) = (&self.s.drag, command) {
                let what = match kind {
                    Discard::Backup => { self.status(cx, "Click Discard again to delete the recovery copy"); return false; }
                    Discard::Recover => "Click Open Recovered",
                    Discard::Recent(_) => "Click the recent document",
                    Discard::New => "Click New",
                    Discard::Open => "Click Open",
                    Discard::Import => "Click Import STEP",
                    Discard::Reload => "Click Reload",
                    Discard::Close | Discard::Quit => "Close",
                };
                self.status(cx, &format!("This document has unsaved changes. {what} again to discard them"));
            }
            return false;
        }
        let allocations = match command {
            Command::Sketch(SketchCommand::Feature(Feature::Cut)) => 2,
            Command::Sketch(SketchCommand::Feature(Feature::Extrude)) if self.s.selection.len() == 2 => 2,
            Command::Add(_) | Command::Combine(_) | Command::Finish(_) | Command::Pattern(_) | Command::Plane
            | Command::Sketch(SketchCommand::New(_) | SketchCommand::Feature(_) | SketchCommand::Sections(_)) => 1,
            _ => 0,
        };
        if allocations > self.s.doc.remaining_item_ids() {
            self.status(cx, "There are not enough item ids for this edit");
            return false;
        }
        if matches!(command, Command::Finish(_) | Command::UsePick | Command::Pattern(_) | Command::Plane |
            Command::Sketch(SketchCommand::Sections(_) | SketchCommand::Feature(_))) {
            self.commit_fields(cx, None);
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        }
        match command {
            Command::Plane => self.start_plane(cx, None),
            Command::Finish(tool) => {
                let message = if tool == Finish::SketchOnFace {
                    if let Some(plane) = self.s.selected_plane() { self.start_plane_sketch(cx, plane); }
                    else { self.start_face_sketch(cx,None); }
                    return true;
                } else {
                    self.s.pending_pattern = None;
                    match self.s.modifier_job(tool) {
                        Ok(job) => {
                            match ensure_build_worker(&mut self.s.modifier_worker) {
                                Ok(()) => {
                                    self.s.modifier_worker.as_ref().unwrap().submit(job);
                                    format!("Building {tool:?}")
                                }
                                Err(reason) => { self.s.pending_modifier = None; reason }
                            }
                        }
                        Err(reason) => reason,
                    }
                };
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Pattern(tool) => {
                let message = self.s.start_pattern(tool);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Sketch(action) => self.sketch_command(cx, action),
            Command::Discard(Discard::Backup) => self.discard_offer(cx),
            Command::Discard(Discard::Recover) => self.open_recovered(cx, None),
            Command::Discard(Discard::Recent(index)) => self.open_recent(cx, index),
            Command::Discard(Discard::New) => self.new_document(cx),
            Command::Discard(Discard::Open) => match self.s.asked.take() {
                Some(Asked::OpenSelected(path)) => self.open_from(cx, path),
                _ => self.ask_open(cx),
            },
            Command::Discard(Discard::Import) => match self.s.asked.take() {
                Some(Asked::OpenSelected(path)) => self.import_from(cx, path),
                _=>self.ask_import(cx),
            },
            Command::Discard(Discard::Reload) => {
                if let Some((path, observed)) = &self.s.save_conflict {
                    let approved = observed.as_ref().ok().map(|file| file.target.clone());
                    self.read_document(cx, path.clone(), false, approved);
                }
            }
            Command::Discard(Discard::Close | Discard::Quit) => {}
            Command::Save => self.save(cx),
            Command::SaveAs => self.ask_save(cx),
            Command::ExportStl => self.ask_export(cx, export::Format::Stl),
            Command::ExportStep => self.ask_export(cx, export::Format::Step),
            Command::Undo => self.undo(cx),
            Command::Redo => self.redo(cx),
            Command::Add(kind) => self.add(cx, kind),
            Command::Tool(tool) => self.set_tool(cx, tool),
            Command::Combine(mode) => {
                let message = self.s.combine_selected(mode);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Suppress(value) => {
                let message = self.s.suppress_selected(value);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::UsePick => {
                if let Some(plane) = self.s.selected_plane() {
                    self.start_plane(cx, Some(plane)); return true;
                }
                if let [id]=self.s.selection[..] {
                    if features::sketch(&self.s.doc,id).is_some() {
                        self.s.sketch_pick_target=Some(id);
                        if self.s.picks.is_empty() { self.status(cx,"Pick a flat face, then press Use Pick"); }
                        else { self.start_face_sketch(cx,Some(id)); }
                        return true;
                    }
                }
                if let [id] = self.s.selection[..] {
                    if self.s.doc.parent_of(id).is_some() && self.s.repair_view != Some(id)
                        && self.s.doc.item(id).is_some_and(|i|i.suppressed) {
                        self.s.repair_view = Some(id);
                        self.s.tool = Tool::Select;
                        self.s.picks.clear();
                        self.document_changed(cx);
                        self.status(cx,"Pick the replacement on this input, then press Use Pick");
                        return true;
                    }
                }
                self.s.pending_pattern = None;
                let result = match self.s.repick_job() {
                    Ok(job) => {
                        match ensure_build_worker(&mut self.s.modifier_worker) {
                            Ok(()) => {
                                self.s.modifier_worker.as_ref().unwrap().submit(job);
                                "Checking replacement pick".into()
                            }
                            Err(reason) => { self.s.pending_modifier = None; reason }
                        }
                    }
                    Err(reason) => reason,
                };
                self.status(cx,&result);
                self.document_changed(cx);
            }
            Command::RollBack | Command::RollForward => {
                let text = if matches!(command, Command::RollBack) { self.s.roll_back() } else { self.s.roll_forward() };
                self.status(cx, &text);
                self.document_changed(cx);
            }
            Command::RemoveFeature => {
                let message = self.s.remove_feature();
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Duplicate => {
                let message = self.s.duplicate_selection();
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Delete | Command::DeletePart if self.s.editor.is_some() => self.drawing_effect(cx, Effect::Delete),
            Command::Delete | Command::DeletePart => {
                let message = if matches!(command, Command::DeletePart) { self.s.delete_whole_parts() } else { self.s.delete_selection() };
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::SelectAll => {
                self.s.select_all();
                self.status(cx, &self.s.selection_status());
                self.document_changed(cx);
            }
            Command::Visibility(id, visible) => {
                let message = self.s.set_visible(id, visible);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Colour(id, colour) => {
                let message = self.s.set_colour(id, colour);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::PickHeading(id, additive) => self.pick_item(cx,Some(id),additive,true),
            Command::Pick(id, additive) => {
                if id.is_none() {
                    self.s.picks.clear();
                }
                self.pick(cx, id, additive);
            }
            Command::Part(hit, additive) => {
                let message = self.s.pick_part(hit, additive);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Section => self.toggle_section(cx),
            Command::Display(mode) => self.set_display(cx, mode),
            Command::Perspective => {
                let on = self.ui.solid_viewport(cx, ids!(viewport)).toggle_perspective(cx);
                self.sync_perspective(cx);
                let message = match (self.s.editor.is_some(), on) {
                    (false, true) => "Perspective view",
                    (false, false) => "Parallel view",
                    (true, true) => "Model view will be perspective",
                    (true, false) => "Model view will be parallel",
                };
                self.view_status(cx, message);
            }
            Command::Fit => {
                self.ui.solid_viewport(cx, ids!(viewport)).fit(cx);
                self.view_status(cx, "Fit to view");
            }
            Command::View(view) => {
                self.ui.solid_viewport(cx, ids!(viewport)).standard_view(cx, view);
                self.view_status(cx, &format!("{view:?} view"));
            }
        }
        true
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.start_working_files(cx);
        self.s.worker = Some(display_worker());
        // A path on the command line: open it, or start a new document that saves there.
        let path = launch_path(std::env::args_os().skip(1));
        match path {
            Some(path) => self.read_document(cx, path, true, None),
            None => { self.scan_first_files(); self.document_changed(cx); }
        }
    }

    fn handle_signal(&mut self, cx: &mut Cx) {
        self.finish_file(cx);
        // Keep the original document stable until the pending open is answered.
        if self.s.file.is_none() && self.s.open_elsewhere.is_none() {
            self.take_built(cx);
            self.show_export_dialog_when_ready(cx);
        }
        self.file_notifications(cx);
    }

    fn handle_shutdown(&mut self, cx: &mut Cx) {
        self.finish_at_shutdown(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.close_prompt_actions(cx, actions) { return; }
        if self.take_menu_command(cx, actions) || self.choice_clicked(cx, actions) { return; }
        if self.s.open_elsewhere.is_some() {
            if self.ui.button(cx, ids!(open_anyway)).clicked(actions) {
                self.answer_open_elsewhere(cx, true);
            } else if self.ui.button(cx, ids!(cancel_open)).clicked(actions) {
                self.answer_open_elsewhere(cx, false);
            }
            return;
        }
        if self.handle_save_choices(cx, actions) { return; }
        // Fields first: a click elsewhere takes the focus from a field in the same batch, and
        // its value belongs to the item that was selected before the click.
        if self.s.file.is_none() && self.s.accepts_commands() {
            let revision = self.s.doc.revision();
            if self.commit_fields(cx, Some(actions)) {
                if let Some((command, original, selection)) = self.waiting_for_field.take() {
                    if original == revision && selection == self.s.selection { self.execute_command(cx, command); }
                }
            }
            self.size_action(cx, actions);
        }
        if self.mirror_choice_actions(cx, actions) { return; }
        if self.working_actions(cx, actions) { return; }
        self.section_actions(cx, actions);

        let clicked = |ui: &WidgetRef, cx: &mut Cx, id: &[LiveId]| ui.button(cx, id).clicked(actions);
        self.display_actions(cx, actions);

        use dimensions::Command as Relation;
        for (id, relation) in [
            (ids!(sketch_midpoint), Relation::Midpoint),
            (ids!(sketch_horizontal), Relation::Horizontal),
            (ids!(sketch_vertical), Relation::Vertical),
            (ids!(sketch_coincident), Relation::Coincident),
            (ids!(sketch_parallel), Relation::Parallel),
            (ids!(sketch_perpendicular), Relation::Perpendicular),
            (ids!(sketch_tangent), Relation::Tangent),
            (ids!(sketch_equal), Relation::Equal),
            (ids!(sketch_fix), Relation::Fix),
            (ids!(sketch_dimension), Relation::Dimension),
        ] {
            if clicked(&self.ui, cx, id) {
                self.command(cx, Command::Sketch(SketchCommand::Constrain(relation)));
            }
        }
        for (id, command) in [
            (ids!(convert), Command::Sketch(SketchCommand::Part(part_sketch::Action::Convert))),
            (ids!(replace_edge), Command::Sketch(SketchCommand::Part(part_sketch::Action::Replace))),
            (ids!(release_edge), Command::Sketch(SketchCommand::Part(part_sketch::Action::Release))),
            (ids!(sketch_front), Command::Sketch(SketchCommand::New(Plane::Xy))),
            (ids!(sketch_top), Command::Sketch(SketchCommand::New(Plane::Xz))),
            (ids!(sketch_right), Command::Sketch(SketchCommand::New(Plane::Yz))),
            (ids!(sketch_on_face), Command::Finish(Finish::SketchOnFace)),
            (ids!(fillet), Command::Finish(Finish::Fillet)),
            (ids!(chamfer), Command::Finish(Finish::Chamfer)),
            (ids!(shell), Command::Finish(Finish::Shell)),
            (ids!(hole), Command::Finish(Finish::Hole)),
            (ids!(linear_pattern), Command::Pattern(patterns::PatternTool::Linear)),
            (ids!(circular_pattern), Command::Pattern(patterns::PatternTool::Circular)),
            (ids!(mirror), Command::Pattern(patterns::PatternTool::Mirror)),
            (ids!(roll_back), Command::RollBack),
            (ids!(roll_forward), Command::RollForward),
            (ids!(add_plane), Command::Plane),
            (ids!(remove_feature), Command::RemoveFeature),
            (ids!(use_pick), Command::UsePick),
            (ids!(edit_sketch), Command::Sketch(SketchCommand::Edit)),
            (ids!(finish_sketch), Command::Sketch(SketchCommand::Finish)),
            (ids!(sketch_line), Command::Sketch(SketchCommand::Tool(SketchTool::Line))),
            (ids!(sketch_circle), Command::Sketch(SketchCommand::Tool(SketchTool::Circle))),
            (ids!(sketch_arc), Command::Sketch(SketchCommand::Arc)),
            (ids!(sketch_centreline), Command::Sketch(SketchCommand::Tool(SketchTool::Centreline))),
            (ids!(sketch_path), Command::Sketch(SketchCommand::Tool(SketchTool::Path))),
            (ids!(sketch_slot), Command::Sketch(SketchCommand::Tool(SketchTool::Slot))),
            (ids!(sketch_mirror), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Mirror))),
            (ids!(sketch_row), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Row))),
            (ids!(sketch_ring), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Ring))),
            (ids!(sketch_offset), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Offset))),
            (ids!(sketch_fillet), Command::Sketch(SketchCommand::Fillet)),
            (ids!(sketch_trim), Command::Sketch(SketchCommand::Tool(SketchTool::Trim))),
            (ids!(sketch_centre_rect), Command::Sketch(SketchCommand::Tool(SketchTool::CentreRectangle))),
            (ids!(sketch_rectangle), Command::Sketch(SketchCommand::Tool(SketchTool::Rectangle))),
            (ids!(sketch_pick), Command::Sketch(SketchCommand::Tool(SketchTool::Pick))),
            (ids!(extrude), Command::Sketch(SketchCommand::Feature(Feature::Extrude))),
            (ids!(extrude_cut), Command::Sketch(SketchCommand::Feature(Feature::Cut))),
            (ids!(sweep), Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep))),
            (ids!(rib), Command::Sketch(SketchCommand::Sections(sections::Sections::Rib))),
            (ids!(loft), Command::Sketch(SketchCommand::Sections(sections::Sections::Loft))),
            (ids!(revolve), Command::Sketch(SketchCommand::Feature(Feature::Revolve))),
            (ids!(new_doc), Command::Discard(Discard::New)),
            (ids!(open_doc), Command::Discard(Discard::Open)),
            (ids!(import_step), Command::Discard(Discard::Import)),
            (ids!(save_doc), Command::Save),
            (ids!(save_as), Command::SaveAs),
            (ids!(export_stl), Command::ExportStl),
            (ids!(export_step), Command::ExportStep),
            (ids!(undo), Command::Undo),
            (ids!(redo), Command::Redo),
            (ids!(duplicate), Command::Duplicate),

            (ids!(view_fit), Command::Fit),
            (ids!(add_box), Command::Add(ShapeKind::Box)),
            (ids!(add_cylinder), Command::Add(ShapeKind::Cylinder)),
            (ids!(add_sphere), Command::Add(ShapeKind::Sphere)),
            (ids!(add_cone), Command::Add(ShapeKind::Cone)),
            (ids!(add_torus), Command::Add(ShapeKind::Torus)),
            (ids!(combine_union), Command::Combine(CombineMode::Union)),
            (ids!(combine_cut), Command::Combine(CombineMode::Cut)),
            (ids!(combine_intersect), Command::Combine(CombineMode::Intersect)),
            (ids!(tool_select), Command::Tool(Tool::Select)),
            (ids!(tool_move), Command::Tool(Tool::Move)),
            (ids!(tool_rotate), Command::Tool(Tool::Rotate)),
            (ids!(tool_measure), Command::Tool(Tool::Measure)),
            (ids!(view_front), Command::View(StandardView::Front)),
            (ids!(view_back), Command::View(StandardView::Back)),
            (ids!(view_top), Command::View(StandardView::Top)),
            (ids!(view_bottom), Command::View(StandardView::Bottom)),
            (ids!(view_right), Command::View(StandardView::Right)),
            (ids!(view_left), Command::View(StandardView::Left)),
            (ids!(view_iso), Command::View(StandardView::Isometric)),
            (ids!(perspective), Command::Perspective),
            (ids!(section_toggle), Command::Section),
        ] {
            if clicked(&self.ui, cx, id) {
                self.command(cx, command);
            }
        }

        if let Some(keys) = self.ui.button(cx, ids!(delete)).clicked_modifiers(actions) {
            self.command(cx, if keys.shift { Command::DeletePart } else { Command::Delete });
        }

        if self.s.file.is_some() {
            if actions.iter().any(|a| a.downcast_ref::<FileDialogAction>().is_some()) { self.s.asked = None; }
            return;
        }
        if self.s.accepts_commands() {
            let mut clicked = None;
            self.ui.widget(cx, ids!(constraint_rows)).children(&mut |id, row| {
                if let Some(keys) = row.as_button().clicked_modifiers(actions) {
                    clicked = Some((id.0, keys.shift));
                }
            });
            if let Some((id, shift)) = clicked {
                self.pick_label(cx, id, shift, None);
            }
        }

        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let mut events = viewport.actions(actions).into_iter().peekable();
        while let Some(action) = events.next() {
            match action {
                ViewportAction::Pick { .. } | ViewportAction::PickSurface { .. }
                    if self.s.waiting_for_repair_input() => {
                        let reason = self.s.repair_inputs().into_iter().find_map(|id|self.s.missing_input_notice(id));
                        self.status(cx, reason.as_deref().unwrap_or("The repair input is still building. Pick it when it appears."));
                    }
                ViewportAction::PickPart {body,part,point,normal,additive} => {
                    self.accept_pointer_part(cx,PickedPart {body,part,point,normal},additive);
                }
                ViewportAction::Pick{..} if self.s.edge_hole.is_some()=>{}
                ViewportAction::Pick { id, .. } if self.s.section_face_pending() => {
                    if id.is_some_and(|id| self.s.doc.item(id).is_some_and(|i| i.reference_plane().is_some())) {
                        self.choose_section_reference(cx, id.unwrap());
                    } else if !matches!(events.peek(), Some(ViewportAction::PickPart { .. })) {
                        self.choose_section_face(cx, None);
                    }
                }
                // A part pick, from the view or from Select Other, goes through accept_pointer_part.
                ViewportAction::Pick { id, .. } if self.s.mirror_waiting() => {
                    if !id.is_some_and(|id| self.mirror_reference(cx, id)) &&
                        !matches!(events.peek(), Some(ViewportAction::PickPart { .. })) {
                        self.mirror_pick_prompt(cx);
                    }
                }
                ViewportAction::Inspect(hit) => {
                    let hit = PickedPart { body: hit.body, part: hit.part, point: hit.point, normal: hit.normal };
                    if let Some(owner) = self.s.picked_delete_row(&hit) {
                        if self.s.doc.item(owner).is_some_and(|i| matches!(i.kind, solid_model::Kind::Imported(_))) {
                            if let Some(root) = combine::root_of(&self.s.doc, owner) {
                                self.pick_tree_row(cx, root.id, true, false, false);
                            }
                            self.status(cx, "The imported stock's dimensions come from its STEP file");
                        } else {
                            self.pick_tree_row(cx, owner, false, false, true);
                        }
                    } else {
                        self.status(cx, "Select a feature in the tree to see its dimensions");
                    }
                }
                ViewportAction::Context { at, body, hit } => {
                    let target = match hit {
                        Some(p) => tree_menu::Target::Part(PickedPart { body:p.body, part:p.part, point:p.point, normal:p.normal }),
                        None => body.map_or(tree_menu::Target::Space, tree_menu::Target::ViewBody),
                    };
                    self.open_tree_menu(cx, at, target);
                }
                ViewportAction::SectionDragBegin => self.s.section.begin_drag(),
                ViewportAction::SectionMoved { by } => self.move_section(cx, by),
                ViewportAction::PickSurface { body, point, cap } if self.s.measuring() => {
                    self.measure_surface_click(cx, measurement::Hit { body, point, part: None }, cap);
                }
                ViewportAction::Pick { .. } if self.s.measuring() => {}
                // A part hit follows the legacy body hit from the same click, even on a silhouette.
                ViewportAction::Pick { .. } if matches!(events.peek(), Some(ViewportAction::PickPart { .. })) => {}
                ViewportAction::Pick { id: None, additive } if self.s.part_picking() => {
                    self.command(cx, Command::Part(None, additive));
                }
                ViewportAction::Pick { id, additive } => {
                    if self.command(cx, Command::Pick(id, additive)) && self.s.part_picking() {
                        if let Some(row) = id.filter(|id| self.s.selection.contains(id)) {
                            self.s.unmapped_view_rows.insert(row);
                        }
                    }
                }
                ViewportAction::DragBegin => { self.s.drag_begin(); self.s.sync_build_drag(); }
                ViewportAction::MoveBy { delta } => self.drag_move(cx, delta),
                ViewportAction::RotateBy { axis, degrees } => self.drag_rotate(cx, axis, degrees),
                ViewportAction::DragEnd => self.drag_end(cx),
                ViewportAction::Navigated(message) => {
                    self.view_status(cx, message);
                }
                ViewportAction::SketchPick { at, label, additive } => {
                    if self.s.editor.as_ref().is_some_and(|e| e.drawing.tool == SketchTool::Dimension) {
                        self.dimension_at(cx, at, additive);
                        continue;
                    }
                    let hit = |g: &solid_engine::SketchGeometry| dimensions::hit_projected(g, at, |p| viewport.project_sketch_point(p));
                    let replacement = self.s.editor.as_ref().is_some_and(|e| e.choosing_reference)
                        .then(|| viewport.sketch_plane_hit(at).and_then(|(p,r)| self.s.choose_reference_at(p,r))).flatten();
                    let message = if let Some(message) = replacement { message } else if let Some(label) = label {
                        self.s.pick_label_with(label as u32, additive, hit).unwrap_or_else(str::to_owned)
                    } else {
                        let pick = self.s.editor.as_ref().and_then(|e| self.s.pick_geometry(e.id)).and_then(|g| hit(&g));
                        let datum = self.s.editor.as_ref().and_then(|_| {
                            dimensions::hit_datum(at, 8., |p| viewport.project_sketch_point(p))
                        });
                        pick.is_none().then(|| viewport.sketch_plane_hit(at).and_then(|(p, r)| {
                            self.s.pick_source_at(p, r, additive, datum.is_none())
                        })).flatten().unwrap_or_else(|| self.s.select_sketch(pick.or(datum), additive))
                    };
                    self.status(cx, &message);
                    self.document_changed(cx);
                }
                ViewportAction::SketchClick {
                    point, reach, additive, snap,
                } => {
                    if let Some(e) = &mut self.s.editor {
                        if e.drawing.tool == SketchTool::Pick {
                            let click = viewport.unsnapped_sketch_pointer().unwrap_or(point);
                            let message = self.s.pick_sketch_at(click, reach, additive);
                            self.status(cx, &message);
                            self.document_changed(cx);
                            continue;
                        }
                        let free = snap == solid_viewport::Snap::Free;
                        let existing = match snap {
                            solid_viewport::Snap::Point(i) => features::sketch(&self.s.doc, e.id)
                                .and_then(|sk| sk.points.iter().filter(|(id, _)| !sk.is_datum_point(*id)).nth(i)).map(|(id, _)| *id),
                            _ => None,
                        };
                        let point = if e.drawing.tool == SketchTool::Trim { viewport.unsnapped_sketch_pointer().unwrap_or(point) } else { point };
                        let at_origin = matches!(snap, solid_viewport::Snap::Point(_)) && point == [0.; 2];
                        if e.drawing.tool != SketchTool::Trim && !free && !at_origin && existing.is_none() && self.s.doc.sketch_attachment(e.id).is_some()
                            && self.s.part_sketches.get(&e.id).is_none_or(|s|s.edges.is_empty())
                            && self.s.nested_builds.pending.contains(&e.id) {
                            self.status(cx, "Finding support edges. Click again when ready, or hold Alt to draw freely.");
                            continue;
                        }
                        let source=if e.drawing.tool == SketchTool::Trim || free || at_origin || existing.is_some() {None} else {
                            self.s.part_sketches.get(&e.id).and_then(|s|s.snap(viewport.unsnapped_sketch_pointer().unwrap_or(point),reach))
                        };
                        let placement=sketch_tools::Placement {point:existing,free};
                        let effect=if let Some(source)=source {e.drawing.place_on_part(source,reach,placement)} else {e.drawing.place(point,reach,placement)};
                        self.drawing_effect(cx, effect);
                    }
                }
                ViewportAction::SketchHover { point,snap,reach } => {
                    let target=self.s.editor.as_ref().and_then(|e|self.s.part_sketches.get(&e.id))
                        .filter(|_| snap != solid_viewport::Snap::Free && !(matches!(snap, solid_viewport::Snap::Point(_)) && point == [0.; 2]))
                        .and_then(|s|s.snap(viewport.unsnapped_sketch_pointer().unwrap_or(point),reach));
                    self.hover_sketch(cx,target.as_ref().map_or(point,|s|s.at));
                },
                ViewportAction::LabelClick { id, additive, plane_hit } => self.pick_label(cx, id, additive, plane_hit),
                ViewportAction::SketchDragBegin { index } => { self.s.begin_point_drag(index); self.s.sync_build_drag(); }
                ViewportAction::SketchDrag { point, .. } => {
                    if let Some(message) = self.s.preview_point_drag(point) {
                        self.status(cx, &message);
                        self.refresh_edited_sketch(cx);
                        self.update_snap_points(cx);
                    }
                }
                ViewportAction::SketchDragEnd => {
                    let message = self.s.end_point_drag();
                    self.s.sync_build_drag();
                    if let Some(message) = message {
                        self.status(cx, &message);
                        self.document_changed(cx);
                    }
                }
                ViewportAction::None | ViewportAction::PickSurface { .. } => {}
            }
        }

        if !self.s.accepts_commands() {
            return;
        }

        // A name button or a tap on the rest of a row selects it. The checkbox only toggles visibility.
        let object_list = self.ui.object_list(cx, ids!(object_list));
        let list = object_list.portal_list(cx, ids!(list));
        for action in list.item_actions(actions) {
            if let PortalListAction::ItemContextMenu { item_id, abs } = action {
                if let Some((id,heading)) = object_list.target(item_id) { self.open_tree_menu(cx,abs,tree_menu::Target::Row(id,heading)); }
            }
            if let PortalListAction::ItemClicked { item_id: Some(index), modifiers, taps, .. } = action {
                if let Some((id, heading)) = object_list.target(index) {
                    self.pick_tree_row(cx, id, heading, modifiers.shift, taps == 2);
                }
            }
        }
        for (index, row) in list.items_with_actions(actions) {
            let Some((id, heading)) = object_list.target(index) else {
                continue;
            };
            if let Some(modifiers) = row.button(cx, ids!(name)).clicked_modifiers(actions) {
                if !self.mirror_reference(cx, id) {
                    self.cancel_mirror_pick(cx);
                    self.pick_tree_row(cx, id, heading, modifiers.shift, object_list.name_double_clicked(id));
                }
            }
            if let Some(visible) = row.check_box(cx, ids!(shown)).changed(actions) {
                self.command(cx, Command::Visibility(id, visible));
            }
        }

        if let Some(show) = self.ui.check_box(cx, ids!(sketch_marks)).changed(actions) {
            self.s.show_marks = show;
            self.ui.check_box(cx, ids!(sketch_marks)).set_active(cx, show, Animate::No);
            self.refresh_edited_sketch(cx);
        }
        if let Some(value) = self.ui.check_box(cx, ids!(suppressed)).changed(actions) {
            self.command(cx, Command::Suppress(value));
        }
        if let (Some(id),Some(separate))=(self.s.props_item,self.ui.check_box(cx,ids!(separate_body)).changed(actions)) {
            self.s.doc.set_separate_body(id,separate);
            self.document_changed(cx);
        }
        if let Some(both) = self.ui.check_box(cx, ids!(both_sides)).changed(actions) {
            if let Some(item) = self.s.props_item.and_then(|id| self.s.doc.item(id)) {
                let tool = match item.kind {
                    solid_model::Kind::Extrude { height, .. } => Some((item.id, height)),
                    _ => self.s.doc.extrusion_settings(item.id).map(|s| (s.tool, s.height)),
                };
                if let Some((tool, height)) = tool {
                    let message = if self.s.doc.set_extrude(tool, height, both) {
                        if both { "Extrude on both sides" } else { "Extrude on one side" }
                    } else if both {
                        "Choose one side for Up to Face or Up to Next."
                    } else { "Extrude on one side" };
                    self.status(cx, message);
                    self.document_changed(cx);
                }
            }
        }
        if let Some(reverse) = self.ui.check_box(cx, ids!(reverse_direction)).changed(actions) {
            if self.s.props_item.is_some_and(|id| self.s.doc.set_extrusion_reversed(id, reverse)) {
                self.status(cx, if reverse { "Extrusion direction reversed" } else { "Extrusion direction restored" });
                self.document_changed(cx);
            }
        }
        if clicked(&self.ui,cx,ids!(from_edges)){self.toggle_edge_hole(cx);}
        if clicked(&self.ui, cx, ids!(centre_hole)) {
            if let Some(id) = self.s.props_item {
                self.s.hole_draft = None;
                let message = self.s.shown_hole_face.as_ref().map_or_else(
                    || "Pick a flat face on the input and press Use Pick to place the hole".into(), |f| f.place(&mut self.s.doc, id, None));
                self.status(cx, &message);
                self.document_changed(cx);
            }
        }
        if let (Some(id), Some(value)) = (self.s.props_item, self.ui.check_box(cx, ids!(rib_flip)).changed(actions)) {
            if let Some(solid_model::Kind::Rib {thickness,..}) = self.s.doc.item(id).map(|i| &i.kind) {
                self.s.doc.set_rib(id,*thickness,value);
                self.document_changed(cx);
            }
        }
        if let (Some(id), Some(value)) = (self.s.props_item, self.ui.check_box(cx, ids!(whole_body)).changed(actions)) {
            if self.s.doc.set_whole_body(id, value) {
                self.status(cx, if value { "Copying the whole body" } else { "Repeating the feature on its body" });
                self.document_changed(cx);
            }
        }
        if let (Some(id), Some(keep)) = (self.s.props_item, self.ui.check_box(cx, ids!(keep_original)).changed(actions)) {
            if let Some(message) = patterns::set_keep_original(&mut self.s.doc, id, keep) {
                self.status(cx, &message);
                self.document_changed(cx);
            }
        }
        // Colour swatches.
        if let Some(id) = self.s.props_item {
            let swatches = [ids!(color0), ids!(color1), ids!(color2), ids!(color3), ids!(color4), ids!(color5), ids!(color6), ids!(color7)];
            for (i, swatch) in swatches.into_iter().enumerate() {
                if clicked(&self.ui, cx, swatch) {
                    self.command(cx, Command::Colour(id, SWATCHES[i]));
                }
            }
        }

        // Answers of the file dialogs.
        for action in actions {
            let Some(answer) = action.downcast_ref::<FileDialogAction>() else {
                continue;
            };
            if !matches!((answer, &self.s.asked),
                (FileDialogAction::FileSelected { .. } | FileDialogAction::FileCancelled { .. }, Some(Asked::Open(_) | Asked::Import(_))) |
                (FileDialogAction::SaveFileSelected { .. } | FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Save | Asked::Export(..)))) {
                continue;
            }
            if self.s.begin_interaction(Interaction::Command) { self.sync_section(cx); }
            let asked = self.s.asked.take();
            let kind = if matches!(asked, Some(Asked::Import(_))) { Discard::Import } else { Discard::Open };
            match (answer, asked) {
                (FileDialogAction::FileSelected { paths, .. }, Some(Asked::Open(approved_revision) | Asked::Import(approved_revision))) => {
                    if let Some(path) = paths.first() {
                        let open = Command::Discard(kind);
                        if self.commit_reply_field(cx) == Some(false) {
                            self.waiting_for_field = Some((open, self.s.doc.revision(), self.s.selection.clone()));
                        } else {
                            // The chooser was opened for this revision. A newer edit needs
                            // its own confirmation, with the selected file kept for that click.
                            self.s.confirm_discard = (self.s.doc.revision() == approved_revision).then_some(kind);
                            self.s.asked = Some(Asked::OpenSelected(path.clone()));
                            self.execute_command(cx, open);
                        }
                    }
                }
                (FileDialogAction::FileCancelled { .. }, Some(Asked::Import(_))) => self.status(cx, "STEP import cancelled"),
                (FileDialogAction::FileCancelled { .. }, Some(Asked::Open(_))) => self.status(cx, "Open cancelled"),
                (FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Save)) => {
                    self.close_prompt = None;
                    self.status(cx, "Save cancelled");
                }
                (FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Export(_, file))) => self.status(cx, &format!("{} export cancelled",file.format.label())),
                (FileDialogAction::SaveFileSelected { path, .. }, Some(Asked::Export(revision, stl))) => {
                    if self.commit_reply_field(cx) == Some(false) { continue; }
                    if let Some(reason) = self.s.export_view_refusal() {
                        self.status(cx, reason);
                    } else if revision == self.s.doc.revision() {
                        self.export_to(cx, path.clone(), stl);
                    } else {
                        let document = self.s.path.clone();
                        let format = stl.format;
                        self.start_file(cx, path.clone(), FileOperation::Save, move |path| {
                            let checked = export::chosen_output(path.to_owned(), document.as_deref(), format)?;
                            Ok(FileResult::ExportDestination(checked, format))
                        });
                    }
                }
                (FileDialogAction::SaveFileSelected { path, .. }, Some(Asked::Save)) => {
                    if self.commit_reply_field(cx) != Some(false) {
                        let (destination, mode) = dialog_destination(path.clone(), "solid");
                        self.write_document(cx, destination, mode, SaveRequest::SaveAs);
                    } else {
                        self.waiting_for_field = Some((Command::SaveAs, self.s.doc.revision(), self.s.selection.clone()));
                    }
                    if self.s.file.is_none() { self.close_prompt = None; }
                }
                _ => {}
            }
        }
    }
}

impl AppMain for App {
    fn command_line() -> Option<i32> {
        export::command_line()
    }

    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        // Makepad's light desktop theme.
        crate::makepad_widgets::theme_mod(vm);
        script_eval!(vm, {
            mod.theme = mod.themes.light
        });
        crate::makepad_widgets::widgets_mod(vm);
        solid_viewport::script_mod(vm);
        object_list::script_mod(vm);
        tree_menu::script_mod(vm);
        layout::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.working_timer(cx, event);
        if matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::ReturnKey) { solid_engine::sketch_trace::mark("Return"); }
        let draw = matches!(event, Event::Draw(_)) && solid_engine::sketch_trace::enabled();
        let _frame = draw.then(|| solid_engine::sketch_trace::span("frame"));
        if self.dismiss_tree_menu(cx,event) || self.click_choice_field(cx,event) { return; }
        if let Event::MouseDown(m)=event {
            if self.inspector.is_some() && !self.ui.widget(cx,ids!(viewport)).area().rect(cx).contains(m.abs)
                && !self.ui.widget(cx,ids!(driving_row)).area().rect(cx).contains(m.abs) {
                self.commit_fields(cx,None);
                self.inspector=None;
                self.refresh_sketches(cx);
                self.refresh_panels(cx);
            }
        }
        if matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::Escape) && self.inspector.take().is_some() {
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            self.refresh_sketches(cx);
            self.refresh_panels(cx);
            return;
        }
        if self.s.confirm_discard.is_some() || self.s.section_face_pending() {
            if let Some(input) = self.input_interaction(cx, event) {
                if self.s.begin_interaction(input) {
                    self.sync_section(cx);
                    if input == Interaction::Escape && !cx.key_focus_takes_text() {
                        self.status(cx, "Section face pick cancelled");
                        return;
                    }
                }
            }
        }
        if let Event::KeyDown(key) = event {
            if self.close_prompt == Some(close_prompt::ClosePrompt::Asking) {
                if key.key_code == KeyCode::Escape {
                    self.cancel_close_prompt(cx);
                    self.status(cx, "Close cancelled");
                } else { self.ui.handle_event(cx, event, &mut Scope::empty()); }
                return;
            }
            if self.s.open_elsewhere.is_some() {
                if key.key_code == KeyCode::Escape { self.answer_open_elsewhere(cx, false); }
                else { self.ui.handle_event(cx, event, &mut Scope::empty()); }
                return;
            }
            if self.s.file.is_some() {
                if let Some(cmd) = shortcut(key.key_code, key.modifiers, cx.key_focus_takes_text()) {
                    self.command(cx, cmd);
                }
                return;
            }
            if key.key_code == KeyCode::Escape && self.s.mirror_waiting() {
                self.cancel_mirror_pick(cx);
                self.status(cx, "Mirror cancelled");
                return;
            }
            if key.key_code==KeyCode::Escape && self.s.edge_hole.take().is_some(){
                self.edge_reply=None;self.s.picks.clear();self.status(cx,"Edge picks cancelled");self.document_changed(cx);return
            }
            if key.key_code == KeyCode::Escape && self.s.hole_draft.take().is_some() {
                self.refresh_panels(cx);
                self.status(cx, "Hole position edit cancelled");
                return;
            }
            if key.key_code == KeyCode::Escape && self.ui.solid_viewport(cx, ids!(viewport)).cancel_section_drag(cx) {
                self.restore_section_drag(cx);
                return;
            }
            if key.key_code == KeyCode::Escape &&
                (self.ui.solid_viewport(cx, ids!(viewport)).cancel_transform_drag() || self.s.drag.is_some()) {
                if self.s.drag.is_some() {
                    self.s.restore_drag_placements();
                    self.drag_end(cx);
                }
                self.status(cx, if self.s.tool == Tool::Rotate { "Rotate cancelled" } else { "Move cancelled" });
                return;
            }
            if key.key_code == KeyCode::Escape && self.s.editor.as_ref().is_some_and(|e| e.drag.is_some()) {
                self.ui.handle_event(cx, event, &mut Scope::empty());
                return;
            }
            let chord = key.key_code == KeyCode::KeyA && (key.modifiers.logo || key.modifiers.control || key.modifiers.alt);
            if !chord && !cx.key_focus_takes_text() && self.sketch_key(cx, key.key_code, key.modifiers.alt) {
                return;
            }
            if key.key_code == KeyCode::Escape && !cx.key_focus_takes_text() {
                if let Some(name) = self.s.pending_feature_name() {
                    let s = &mut self.s;
                    for worker in [
                        s.modifier_worker.as_ref().filter(|_| s.pending_modifier.is_some() || s.pending_pattern.is_some()),
                        s.section_worker.as_ref().filter(|_| s.pending_sections.is_some()),
                        s.extrusion_worker.as_ref().filter(|_| s.pending_extrusion.is_some()),
                        s.revolve_worker.as_ref().filter(|_| s.pending_revolve.is_some()),
                    ].into_iter().flatten() { worker.cancel(); }
                    s.pending_modifier = None;
                    s.pending_pattern = None;
                    s.pending_sections = None;
                    s.pending_extrusion = None;
                    s.pending_revolve = None;
                    self.command(cx, Command::Pick(None, false));
                    self.status(cx, &format!("{name} cancelled"));
                    return;
                }
            }
            if key.key_code == KeyCode::Escape && !cx.key_focus_takes_text() && self.s.measuring() {
                self.clear_measurement(cx);
                return;
            }
            if let Some(cmd) = shortcut(key.key_code, key.modifiers, cx.key_focus_takes_text()) {
                self.command(cx, cmd);
                return;
            }
        }
        match event {
            // Remote quit and AppKit both use App. Only the remote command is dispatched
            // as injected input. Makepad exits on an unhandled request; Shutdown drains Save.
            Event::QuitRequested(request) if request.reason == QuitReason::App && cx.injected_by().is_some() => {
                self.clean_close = true; return;
            },
            Event::QuitRequested(request) if !self.allow_close(cx, Discard::Quit) => {
                request.handle();
                cx.cancel_quit();
                return;
            }
            Event::MacosMenuCommand(item) if *item == live_id!(quit) => {
                if self.allow_close(cx, Discard::Quit) { cx.quit(); }
                return;
            }
            Event::WindowCloseRequested(request)
                if self.ui.window(cx, ids!(main_window)).window_id() == Some(request.window_id)
                    && !self.request_window_close(cx) => request.accept_close.set(false),
            _ => {}
        }
        if let Event::TextInput(text) = event {
            if self.start_line_entry(cx, &text.input) { return; }
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        if matches!(event, Event::Draw(_)) && self.dimension_value_focus {
            self.focus_dimension_value(cx);
        }
        if draw { self.trace_sketch_frame(cx); }
        if self.builds_waiting_for_release && (matches!(event, Event::MouseUp(_) | Event::TouchUpdate(_) |
            Event::FingerCancel(_) | Event::WindowLostFocus(_))
            || matches!(event, Event::Actions(_)) && !cx.fingers.any_areas_captured() && self.s.accepts_commands()) {
            SignalToUI::set_ui_signal();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn wait_for_file(cx: &mut Cx, app: &mut App) {
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while app.s.file.is_some() {
            assert!(std::time::Instant::now() < limit);
            app.finish_file(cx);
            std::thread::yield_now();
        }
    }

    pub(crate) fn widget_tree_without_a_window() -> (Cx, App) {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        let app = cx.with_vm(|vm| {
            let value = App::script_mod(vm);
            App::script_from_value(vm, value)
        });
        (cx, app)
    }

    #[test]
    fn back_bottom_and_left_are_available_on_the_standard_view_toolbar() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        for (id, name) in [
            (ids!(view_back), "Back"),
            (ids!(view_bottom), "Bottom"),
            (ids!(view_left), "Left"),
        ] {
            let button = app.ui.button(&cx, id);
            assert_eq!(button.text(), name);
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()));
            });
            app.handle_actions(&mut cx, &actions);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("{name} view"));
        }
    }

    #[test]
    fn drawing_and_editing_through_widget_actions_updates_the_tree_fields_and_sketch_mode() {
        use solid_viewport::Snap;
        let (mut cx, mut app) = widget_tree_without_a_window();
        let press = |cx: &mut Cx, app: &mut App, path: &[LiveId]| {
            let button = app.ui.button(cx, path);
            let actions = cx
                .capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
            app.handle_actions(cx, &actions);
        };
        let click = |cx: &mut Cx, app: &mut App, point| {
            let view = app.ui.solid_viewport(cx, ids!(viewport));
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(
                    view.widget_uid(),
                    ViewportAction::SketchClick { point, reach: 0.5, snap: Snap::Free, additive: false },
                )
            });
            app.handle_actions(cx, &actions);
        };
        let field = |cx: &mut Cx, app: &mut App, path: &[LiveId], text: &str| {
            let input = app.ui.text_input(cx, path);
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(input.widget_uid(), TextInputAction::Returned(text.into(), Default::default()))
            });
            app.handle_actions(cx, &actions);
        };
        assert!(app.ui.widget(&cx, ids!(feature_bar)).visible());
        assert!(!app.ui.widget(&cx, ids!(sketch_bar)).visible());
        press(&mut cx, &mut app, ids!(sketch_front));
        assert!(app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
        assert!(!app.ui.widget(&cx, ids!(feature_bar)).visible());
        assert!(app.ui.widget(&cx, ids!(sketch_bar)).visible());
        let a = app.s.selection[0];
        assert!(!app.s.tree_rows()[0].visibility_box);
        press(&mut cx, &mut app, ids!(add_box));
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
        press(&mut cx, &mut app, ids!(sketch_rectangle));
        click(&mut cx, &mut app, [2., 2.]);
        field(&mut cx, &mut app, ids!(sketch_size), "8x6");
        let rect = || solid_engine::Outline::Rect { center: [6., 5.], size: [8., 6.] };
        assert_eq!(app.s.doc.profile_of(a).unwrap().outlines.len(), 1);
        assert_eq!(app.s.doc.sketch_outline(a, 1), Some(rect()));
        for path in [ids!(tool_move), ids!(tool_rotate), ids!(tool_measure)] {
            press(&mut cx, &mut app, path);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
        }
        press(&mut cx, &mut app, ids!(tool_select));
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Pick: click an outline to edit it");
        assert!(app.ui.button(&cx, ids!(sketch_pick)).open());
        click(&mut cx, &mut app, [2., 2.]);
        click(&mut cx, &mut app, [10., 8.]);
        assert_eq!(app.s.doc.profile_of(a).unwrap().outlines.len(), 1);
        press(&mut cx, &mut app, ids!(undo));
        assert!(app.s.doc.profile_of(a).unwrap().outlines.is_empty());
        press(&mut cx, &mut app, ids!(redo));
        press(&mut cx, &mut app, ids!(finish_sketch));
        assert!(!app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
        assert_eq!(app.ui.label(&cx, ids!(size_heading)).text(), "Front (XY)");
        assert_eq!(app.ui.label(&cx, ids!(measure)).text(), "1 closed outline, area 48 mm2");
        assert!(!app.ui.widget(&cx, ids!(colour_row)).visible());
        assert!(app.ui.widget(&cx, ids!(feature_bar)).visible());
        assert!(!app.ui.widget(&cx, ids!(sketch_bar)).visible());
        press(&mut cx, &mut app, ids!(extrude));
        let f = app.s.selection[0];
        assert!(app.ui.widget(&cx, ids!(colour_row)).visible());
        assert!(app.ui.widget(&cx, ids!(both_sides)).visible());
        app.s.accept_body(f, solid_engine::Engine::build(&mut MeshEngine::new(), &app.s.doc.solid_of(f).unwrap()));
        app.refresh_measure(&mut cx);
        assert!(app.ui.label(&cx, ids!(measure)).text().contains("480 mm3"));
        field(&mut cx, &mut app, ids!(param0), "-12");
        assert!(app.ui.label(&cx, ids!(status)).text().contains("Use Reverse Direction"));
        assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "10");
        let reverse = app.ui.check_box(&cx, ids!(reverse_direction));
        let actions = cx.capture_actions(|cx| cx.widget_action(reverse.widget_uid(), CheckBoxAction::Change(true)));
        app.handle_actions(&mut cx, &actions);
        field(&mut cx, &mut app, ids!(param0), "12");
        assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "12");
        let both = app.ui.check_box(&cx, ids!(both_sides));
        let actions = cx.capture_actions(|cx| cx.widget_action(both.widget_uid(), CheckBoxAction::Change(true)));
        app.handle_actions(&mut cx, &actions);
        assert_eq!(app.s.doc.item(f).unwrap().kind, solid_model::Kind::Extrude { sketch: a, height: -12., both: true, draft: 0. });
        app.pick(&mut cx, Some(a), false);
        press(&mut cx, &mut app, ids!(edit_sketch));
        click(&mut cx, &mut app, [2., 4.]);
        assert_eq!(app.ui.text_input(&cx, ids!(param3)).text(), "6");
        field(&mut cx, &mut app, ids!(param2), "10");
        assert_eq!(app.s.doc.volume_of(f), Some(720.));
        assert!(app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
        app.command(&mut cx, Command::Pick(Some(f), false));
        assert!(!app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
        assert_eq!(app.s.selection, [f]);
    }

    #[test]
    fn a_double_click_edits_an_owned_sketch_and_backspace_removes_only_its_picked_outline() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let a = app.s.doc.add_sketch(Plane::Xz);
        let outline = solid_engine::Outline::Circle { center: [6., 4.], radius: 3. };
        app.s.doc.sketch_add(a, outline.clone()).unwrap();
        let feature = app.s.doc.extrude(a, 10.).unwrap();
        app.pick_row(&mut cx, a, false, true);
        assert_eq!(app.s.editor.as_ref().unwrap().drawing.tool, SketchTool::Pick);
        app.drawing_effect(&mut cx, Effect::Pick([9., 4.], 0.5));
        assert!(app.sketch_key(&mut cx, KeyCode::Backspace, false));
        assert!(app.s.doc.profile_of(a).unwrap().outlines.is_empty());
        assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
        assert!(app.s.editor.is_some());
        app.sketch_command(&mut cx, SketchCommand::Finish);
        assert!(app.s.editor.is_none());
        assert!(app.ui.label(&cx, ids!(status)).text().contains("feature needs"));
        assert_eq!(app.s.doc.parent_of(a), Some(feature));
        app.undo(&mut cx);
        assert_eq!(app.s.doc.profile_of(a).unwrap().outlines, [outline]);
    }

    #[test]
    fn deep_history_opens_through_the_window_controller_and_worker() {
        const CHILD: &str = "SOLID_DEEP_WINDOW_CONTROLLER_TEST";
        let Ok(chain) = std::env::var(CHILD) else {
            for chain in ["shell", "mixed"] {
                let status = std::process::Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", "tests::deep_history_opens_through_the_window_controller_and_worker"])
                    .env(CHILD, chain).status().unwrap();
                assert!(status.success(), "{chain} window controller child exited with {status}");
            }
            return;
        };
        let mut doc = Document::new();
        doc.add(ShapeKind::Box);
        let mut json = doc.to_json();
        let end = json.rfind(']').unwrap();
        json.truncate(end);
        for id in 2..=2001 {
            use std::fmt::Write;
            let (tag, fields) = match (chain.as_str(), id % 4) {
                ("mixed", 0) => ("pattern", r#""type":"linear","axis":"x","count":2,"spacing":4"#),
                ("mixed", 1) => ("pattern", r#""type":"circular","axis":"z","count":3,"angle":360,"center":[0,0,0]"#),
                ("mixed", 2) => ("mirror", r#""plane":"yz","offset":4,"keep":true"#),
                _ => ("shell", r#""thickness":1,"open":null"#),
            };
            write!(json, r#",{{"id":{id},"name":"{tag} {id}","{tag}":{{"source":{},{fields}}},"suppressed":true,"position":[0.001,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}"#, id - 1).unwrap();
        }
        json.push_str("]}");
        let path = std::env::temp_dir().join(format!("solid-deep-controller-{}.solid", std::process::id()));
        std::fs::write(&path, json).unwrap();
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.s.worker = Some(display_worker());
        app.open_from(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        assert_eq!(app.s.tree_rows().len(), 2002);
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !app.s.bodies.contains_key(&2001) {
            assert!(std::time::Instant::now() < limit, "worker did not return the root");
            app.take_built(&mut cx);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let mesh = &app.s.bodies[&2001].mesh;
        let center_x = (mesh.min[0] + mesh.max[0]) * 0.5;
        assert!((center_x - 1.999).abs() < 0.001, "placed source center is {center_x}");
        app.save_to(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn the_window_checks_id_capacity_before_one_or_two_item_edits() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let a = app.s.doc.add(ShapeKind::Box);
        let b = app.s.doc.add_sketch(Plane::Xz);
        app.s.doc.try_sketch_add(b, solid_engine::Outline::Circle { center: [0.; 2], radius: 1. }).unwrap();
        let json = app.s.doc.to_json().replace(r#""next_id": 3"#, r#""next_id": 9223372036854775805"#);
        app.s.doc = Document::from_json(&json).unwrap();
        app.s.selection = vec![a, b];
        assert!(!app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Cut))));
        assert_eq!(app.s.doc.items().len(), 2);
        assert!(app.command(&mut cx, Command::Add(ShapeKind::Box)));
        assert!(!app.command(&mut cx, Command::Add(ShapeKind::Box)));
        use patterns::PatternTool::{Circular, Linear, Mirror};
        app.s.selection = vec![a];
        for tool in [Linear, Circular, Mirror] {
            assert!(!app.command(&mut cx, Command::Pattern(tool)));
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "There are not enough item ids for this edit");
            assert!(app.s.pending_pattern.is_none());
        }
        assert_eq!(Document::from_json(&app.s.doc.to_json()).unwrap().items().len(), 3);
    }

    #[test]
    fn a_viewport_click_reports_the_body_and_part_and_the_buttons_use_that_pick() {
        use solid_engine::Engine;
        use solid_viewport::Part;
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.set_tool(&mut cx, Tool::Select);
        let body = app.s.doc.add(ShapeKind::Box);
        app.document_changed(&mut cx);
        app.s.accept_body(body, MeshEngine::new().build(&app.s.doc.solid_of(body).unwrap()));
        app.document_changed(&mut cx);
        let id = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
        let hit = |cx: &mut Cx, app: &mut App, index, additive| {
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(id, ViewportAction::Pick { id: None, additive });
                cx.widget_action(
                    id,
                    ViewportAction::PickPart {
                        body,
                        part: Part::Edge(index),
                        point: [0.; 3],
                        normal: [0.; 3],
                        additive,
                    },
                );
            });
            app.handle_actions(cx, &actions);
        };
        hit(&mut cx, &mut app, 0, false);
        hit(&mut cx, &mut app, 1, true);
        assert_eq!(app.s.picks.len(), 2);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Selected edge of Box 1");
        assert!(app.ui.label(&cx, ids!(hint)).text().starts_with("Edge of Box 1"));
        assert!(app.ui.label(&cx, ids!(selection_note)).text().starts_with("Picked: 2 edges"));
        let press = |cx: &mut Cx, app: &mut App, path: &[LiveId]| {
            let id = app.ui.button(cx, path).widget_uid();
            let actions = cx.capture_actions(|cx| cx.widget_action(id, ButtonAction::Clicked(Default::default())));
            app.handle_actions(cx, &actions);
        };
        press(&mut cx, &mut app, ids!(fillet));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while app.s.pending_modifier.is_some() {
            assert!(std::time::Instant::now() < deadline);
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        let f = app.s.selection[0];
        assert_eq!(app.ui.label(&cx, ids!(param0_label)).text(), "Radius");
        assert!(app.ui.widget(&cx, ids!(suppressed)).visible());
        assert!(app.ui.label(&cx, ids!(measure)).text().contains("mm3"));
        let checkbox = app.ui.check_box(&cx, ids!(suppressed)).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(checkbox, CheckBoxAction::Change(true)));
        app.handle_actions(&mut cx, &actions);
        assert!(app.s.doc.item(f).unwrap().suppressed);
        press(&mut cx, &mut app, ids!(remove_feature));
        assert_eq!(app.s.selection, [body]);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Fillet 1 removed. Box 1 is back");
        assert!(!app.ui.widget(&cx, ids!(remove_feature)).visible());
        press(&mut cx, &mut app, ids!(sketch_top));
        assert!(!app.ui.widget(&cx, ids!(operation_bar)).visible());
        let rev = app.s.doc.revision();
        for id in [ids!(fillet), ids!(chamfer), ids!(shell), ids!(hole), ids!(sketch_on_face)] {
            press(&mut cx, &mut app, id);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
        }
        assert_eq!(app.s.doc.revision(), rev);
        press(&mut cx, &mut app, ids!(finish_sketch));
        assert!(app.ui.widget(&cx, ids!(operation_bar)).visible());
    }

    #[test]
    fn toolbar_buttons_dispatch_each_operation_and_report_why_a_command_cannot_run() {
        // Instantiate the widget tree and dispatch button actions without starting an OS event loop.
        let (mut cx, mut app) = widget_tree_without_a_window();
        let save_as = app.ui.button(&cx, ids!(save_as)).widget_uid();
        let tree = cx.widget_tree();
        let names = |row: WidgetRef| {
            let mut names = Vec::new();
            row.children(&mut |_, child| {
                if child.borrow::<Button>().is_some() { names.push(child.text()); }
            });
            names
        };
        assert_eq!(names(tree.widget(tree.parent_of(save_as).unwrap())), [
            "New", "Open", "Recent", "Import STEP", "Save", "Save As", "Export STL", "Export STEP", "Undo", "Redo",
            "Select", "Move", "Rotate", "Measure", "Duplicate", "Delete", "Fit", "Front", "Back", "Top", "Bottom", "Right", "Left", "Iso", "Perspective", "Section",
            "Shaded Edges", "Shaded", "Wireframe",
        ]);
        assert_eq!(names(app.ui.widget(&cx, ids!(feature_bar))), [
            "Box", "Cylinder", "Sphere", "Cone", "Torus", "Sketch Front", "Sketch Top", "Sketch Right",
            "Sketch on Face", "Edit Sketch", "Rib",
        ]);
        assert_eq!(names(app.ui.widget(&cx, ids!(operation_bar))), [
            "Extrude", "Extrude Cut", "Revolve", "Sweep", "Loft", "Fillet", "Chamfer", "Shell", "Hole",
            "Linear Pattern", "Circular Pattern", "Mirror", "Union", "Cut", "Intersect", "Plane",
        ]);
        assert_eq!(names(app.ui.widget(&cx, ids!(sketch_bar))), [
            "Line", "Rectangle", "Circle", "Arc", "Centreline", "Slot", "Path", "Pick", "Finish Sketch", "Trim", "Centre Rectangle",
        ]);
        assert_eq!(names(app.ui.widget(&cx, ids!(relation_bar))), [
            "Horizontal", "Vertical", "Coincident", "Parallel", "Perpendicular", "Tangent", "Equal", "Fix",
            "Dimension", "Sketch Fillet", "Midpoint", "Sketch Ring", "Sketch Row", "Offset", "Sketch Mirror",
        ]);
        for (path, label) in [
            (ids!(combine_union), "Union"), (ids!(combine_cut), "Cut"),
            (ids!(combine_intersect), "Intersect"), (ids!(export_stl), "Export STL"),
        ] {
            let button = app.ui.button(&cx, path);
            assert_eq!(button.text(), label);
            let press = |cx: &mut Cx| cx.capture_actions(|cx| {
                cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()));
            });
            if label == "Export STL" {
                app.s.doc.add(ShapeKind::Box);
            }
            let actions = press(&mut cx);
            app.handle_actions(&mut cx, &actions);
            let expected = if label == "Export STL" { "Box 1 is still building" } else {
                "Select two or more bodies: the first one selected is the base"
            };
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), expected);
            app.s.drag_begin();
            let actions = press(&mut cx);
            app.handle_actions(&mut cx, &actions);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Release the handle to use this command");
            app.drag_end(&mut cx);
            if label != "Export STL" {
                let a = app.s.doc.add(ShapeKind::Box);
                let b = app.s.doc.add(ShapeKind::Cylinder);
                app.pick(&mut cx, Some(b), false);
                app.pick(&mut cx, Some(a), true);
                let actions = press(&mut cx);
                app.handle_actions(&mut cx, &actions);
                let id = app.s.selection[0];
                assert!(app.s.doc.item(id).unwrap().name.starts_with(label));
                assert_eq!(app.s.doc.inputs_of(id)[0].id, b);
                assert_eq!(app.ui.label(&cx, ids!(size_heading)).text(), format!("{label} of 2 bodies"));
                assert_eq!(app.ui.label(&cx, ids!(measure)).text(), "building");
                app.pick(&mut cx, Some(b), false);
                assert_eq!(app.ui.label(&cx, ids!(position_heading)).text(), format!("{} position in Part 2 (mm)", app.s.doc.item(b).unwrap().name));
                assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "15");
            }
            app.new_document(&mut cx);
        }
    }

    #[test]
    fn shortcuts_belong_to_the_document_only_outside_a_text_field() {
        let mods = KeyModifiers { logo: true, ..Default::default() };
        assert!(matches!(shortcut(KeyCode::KeyZ, mods, false), Some(Command::Undo)));
        assert!(shortcut(KeyCode::KeyZ, mods, true).is_none());
        assert!(shortcut(KeyCode::Escape, mods, true).is_none());
    }
}

#[cfg(test)]
#[test]
fn alt_return_closes_the_outline_at_the_free_coordinates() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let s = app.s.selection[0];
    let points = [[0.,0.], [10.,4.], [0.2,10.]];
    for p in points {
        app.s.editor.as_mut().unwrap().drawing.place(p, 0.1, sketch_tools::Placement { point: None, free: true });
    }
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::ReturnKey, modifiers: KeyModifiers { alt: true, ..Default::default() },
        is_repeat: false, time: 0.,
    }));
    let geometry = app.s.doc.sketch_geometry(s).unwrap();
    assert!(geometry.constraints.is_empty());
    assert_eq!(geometry.points.into_iter().map(|(_, p)| p).collect::<Vec<_>>(), points);
}

#[cfg(test)]
#[test]
fn revolve_command_tries_the_next_centreline_after_a_crossing_axis() {
    use solid_model::{LooseCurve, SketchPoint::At};
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add_sketch(Plane::Xy);
    app.s.doc.try_sketch_add(id, solid_engine::Outline::Circle { center: [10., 0.], radius: 2. }).unwrap();
    let mut valid = 0;
    for x in [10., 0.] {
        valid = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([x,0.]), b: At([x,10.]) }).unwrap();
    }
    app.s.selection = vec![id];
    app.document_changed(&mut cx);
    app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Revolve)));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.ui.label(&cx, ids!(status)).text().contains("Building") {
        assert!(std::time::Instant::now() < until);
        app.take_built(&mut cx);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let name = app.s.doc.sketch_curve_name(id, valid).unwrap();
    assert!(matches!(app.s.doc.item(app.s.selection[0]).unwrap().kind,
        solid_model::Kind::Revolve { axis: Some(axis), .. } if axis == valid));
    assert!(app.ui.label(&cx, ids!(status)).text().contains(&name));
}
#[cfg(test)]
#[test]
fn cut_command_removes_material_from_a_translated_slanted_ledge() {
    use solid_engine::{placement_matrix, Engine, Outline, Plane3};
    use solid_viewport::math::{dot, sub};
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let a = &mut app.s;
    let floor = a.doc.add(ShapeKind::Box);
    a.doc.set_shape(
        floor,
        Shape::Box {
            width: 40.,
            height: 4.,
            depth: 20.,
        },
    );
    a.doc.set_position(floor, [0., 2., 0.]);
    let post = a.doc.add(ShapeKind::Box);
    a.doc.set_shape(
        post,
        Shape::Box {
            width: 8.,
            height: 20.,
            depth: 10.,
        },
    );
    a.doc.set_position(post, [14., 12., 0.]);
    let stepped = a.doc.combine(CombineMode::Union, &[floor, post]).unwrap();
    a.doc.set_rotation(stepped, [0., 0., 23.]);
    a.doc.set_position(stepped, [55., 0., 0.]);
    let base = a.doc.mirror(stepped, Plane3::Yz, 0., false).unwrap();
    a.doc.set_suppressed(base, true);
    let mut e = MeshEngine::new();
    let m = e.build(&a.doc.solid_of(base).unwrap()).unwrap();
    a.accept_body(base, Ok(m.clone()));
    let (s, c) = 23_f64.to_radians().sin_cos();
    let n = [-s, c, 0.];
    let (t, &f) = m
        .face_of
        .iter()
        .enumerate()
        .find(|(_, f)| {
            let face = &m.face_info[**f as usize];
            face.normal.is_some_and(|k| dot(k, n) > 0.99999)
                && (dot(face.middle, n) + 55. * s - 4.).abs() < 0.001
        })
        .unwrap();
    let p = std::array::from_fn(|k| {
        m.indices[3 * t..3 * t + 3]
            .iter()
            .map(|&i| f64::from(m.positions[i as usize][k]) / 3.)
            .sum()
    });
    a.selection = vec![base];
    a.picks = vec![PickedPart {
        body: base,
        part: solid_viewport::Part::Face(f),
        point: p,
        normal: n,
    }];
    a.sketch_on_face().unwrap();
    let id = a.selection[0];
    let it = a.doc.item(id).unwrap();
    let plane = features::sketch_plane(
        placement_matrix(it.position, it.rotation),
        features::sketch(&a.doc, id).unwrap().plane,
    );
    let d = sub(
        [55. - 10. * c - 4. * s, -10. * s + 4. * c, 0.],
        plane.origin,
    );
    a.doc
        .try_sketch_add(
            id,
            Outline::Circle {
                center: [dot(d, plane.u), dot(d, plane.v)],
                radius: 1.,
            },
        )
        .unwrap();
    a.finish_sketch();
    a.selection = vec![base, id];
    app.document_changed(&mut cx);
    app.command(
        &mut cx,
        Command::Sketch(SketchCommand::Feature(Feature::Cut)),
    );
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.s.selection.len() == 2 {
        assert!(std::time::Instant::now() < until);
        app.take_built(&mut cx);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let a = &app.s;
    let cut = a.selection[0];
    let after = e.build(&a.doc.solid_of(cut).unwrap()).unwrap();
    assert!(
        (m.volume - after.volume - 4. * std::f64::consts::PI).abs() < 0.05,
        "removed {}",
        m.volume - after.volume
    );
}

#[cfg(test)]
#[test]
fn alt_return_in_the_size_field_completes_a_free_rectangle() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.selection[0];
    let drawing = &mut app.s.editor.as_mut().unwrap().drawing;
    drawing.choose(SketchTool::Rectangle);
    drawing.place([0., 0.], 0.1, Default::default());
    let input = app.ui.text_input(&mut cx, ids!(sketch_size));
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(),
        TextInputAction::Returned("10x5".into(), KeyModifiers { alt: true, ..Default::default() })));
    app.size_action(&mut cx, &actions);
    let geometry = app.s.doc.sketch_geometry(id).unwrap();
    assert_eq!(geometry.curves.len(), 4);
    assert_eq!(geometry.constraints, [(1, solid_engine::Constraint::Fix(1))]);
}

#[cfg(test)]
#[test]
fn the_section_strip_follows_both_sets_of_toolbar_rows() {
    let (cx, app) = tests::widget_tree_without_a_window();
    let mut rows = Vec::new();
    let body = app.ui.widget(&cx, ids!(body));
    body.children(&mut |id, _| {
        if [id!(feature_bar), id!(operation_bar), id!(sketch_bar), id!(relation_bar), id!(section_bar)].contains(&id) {
            rows.push(id);
        }
    });
    assert_eq!(rows, [id!(feature_bar), id!(operation_bar), id!(sketch_bar), id!(relation_bar), id!(section_bar)]);
}

#[cfg(test)]
#[test]
fn an_intervening_key_disarms_every_unsaved_document_warning_even_during_a_face_pick() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    app.s.toggle_section();
    for kind in [Discard::New, Discard::Open, Discard::Quit, Discard::Close] {
        for command in [Command::Tool(Tool::Measure), Command::Section, Command::Sketch(SketchCommand::Tool(SketchTool::Pick))] {
            assert!(!app.command(&mut cx, Command::Discard(kind)));
            app.command(&mut cx, command);
            assert_eq!(app.s.confirm_discard, None);
        }
        assert!(!app.command(&mut cx, Command::Discard(kind)));
        let window_id = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
        app.handle_event(&mut cx, &Event::MouseDown(MouseDownEvent {
            abs: dvec2(1100., 200.), button: MouseButton::PRIMARY, window_id, modifiers: Default::default(),
            handled: Default::default(), time: 0.,
        }));
        assert_eq!(app.s.confirm_discard, None);
        for key_code in [KeyCode::Escape, KeyCode::KeyB] {
            assert!(!app.command(&mut cx, Command::Discard(kind)));
            app.s.section.picking_face = true;
            app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
                key_code, modifiers: Default::default(), is_repeat: false, time: 0.,
            }));
            assert_eq!(app.s.confirm_discard, None, "{kind:?} after {key_code:?}");
        }
    }
}

#[cfg(test)]
#[test]
fn the_quit_accelerator_leaves_its_own_warning_armed_for_the_native_quit_request() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    assert!(!app.command(&mut cx, Command::Discard(Discard::Quit)));
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::KeyQ, modifiers: KeyModifiers { logo: true, ..Default::default() }, is_repeat: false, time: 0.,
    }));
    assert_eq!(app.s.confirm_discard, Some(Discard::Quit));
}

#[cfg(test)]
#[test]
fn wheel_navigation_interrupts_a_discard_warning_before_the_next_new() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    assert!(!app.command(&mut cx, Command::Discard(Discard::New)));
    let window_id = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
    app.handle_event(&mut cx, &Event::Scroll(makepad_widgets::makepad_platform::event::finger::ScrollEvent {
        window_id, scroll: dvec2(0., 120.), abs: dvec2(640., 400.), modifiers: Default::default(),
        handled_x: Default::default(), handled_y: Default::default(), is_mouse: true, time: 0., phase: Default::default(),
    }));
    assert!(!app.command(&mut cx, Command::Discard(Discard::New)));
}

#[cfg(test)]
#[test]
fn an_unapplied_cut_reports_its_reason_while_a_pattern_is_pending() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.selection = vec![id];
    app.s.start_pattern(patterns::PatternTool::Linear);
    assert!(app.s.pending_pattern.is_some());
    let reply = solid_engine::Built { revision: app.s.doc.revision(), bodies: Vec::new() };
    app.apply_feature_reply(&mut cx, reply, State::finish_extrusion);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Command result could not be applied to the requested inputs");
}

#[cfg(test)]
#[test]
fn a_view_click_without_topology_requires_the_tree_for_a_feature_but_can_delete_a_plain_body() {
    let (mut cx,mut app) = tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let finish = app.s.doc.fillet(stock, 1., vec![]).unwrap();
    let simple = app.s.doc.add(ShapeKind::Cylinder);
    app.document_changed(&mut cx);
    let viewport = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
    for (body, expected) in [(finish, "select the feature in the tree"), (simple, "Deleted Cylinder 1")] {
        let actions = cx.capture_actions(|cx| cx.widget_action(viewport, ViewportAction::Pick {id: Some(body), additive: false}));
        app.handle_actions(&mut cx,&actions);
        app.command(&mut cx,Command::Delete);
        assert!(app.ui.label(&cx,ids!(status)).text().contains(expected));
    }
    app.pick_row(&mut cx,finish,false,false);
    app.command(&mut cx,Command::Delete);
    assert!(app.ui.label(&cx,ids!(status)).text().starts_with("Removed Fillet 1"));
}
