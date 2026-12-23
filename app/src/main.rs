//! Solid: the application window.
//!
//! One window: a toolbar, the object list on the left, the 3D view in the middle, the properties
//! panel on the right and a status bar. The document (`solid-model`) is the single source of
//! truth. Every command changes the document and then calls [`App::document_changed`], which
//! sends the root solids to the modeling worker (`solid-engine`), gives the view the bodies and
//! refreshes the panels. Sketch solves run here. Body evaluation runs on the worker.

#![cfg_attr(all(test, feature = "testtime", target_os = "macos"), feature(thread_spawn_hook))]

// Opt in with RUSTC_BOOTSTRAP=solid SOLID_TESTTIME=<private directory>
// cargo test --release --offline -p solid --features testtime. The spawn hook
// must be installed on the harness thread before libtest starts its first test.
#[cfg(all(test, feature = "testtime", target_os = "macos"))]
#[used]
#[link_section = "__DATA,__mod_init_func"]
static TESTTIME: extern "C" fn() = {
    extern "C" fn install() {
        if let Some(dir) = std::env::var_os("SOLID_TESTTIME") {
            solid_engine::testtime::open(dir.into(), tests::thread_times);
            std::thread::add_spawn_hook(solid_engine::testtime::child);
        }
    }
    install
};

pub use makepad_widgets;

mod close_prompt;
mod delete_question;
mod edge_edit;
mod combine;
mod field_choices;
mod field_keys;
mod history;
mod dimensions;
mod sketch_presentation;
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
mod readouts;
mod status_ground;
mod tree_menu;
mod feature_dimensions;
mod parts;
mod patterns;
mod planes;
use parts::PickedPart;
mod replacement;
mod revolve_axis;
#[cfg(test)]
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
mod panel_text;
mod dimension_edit;
mod edit_gate;
mod ask_input;
mod editor_entry;
mod deferred_input;
mod refresh;
mod health;
mod replies;
#[cfg(test)]
mod answer_gate;
mod picks;
use state::selection;
mod visit;
mod file_commands;
mod save_hand;
mod commands;
mod actions;
#[cfg(test)]
mod tests;
use state::{BuiltBody, Asked, Discard, Closing, Interaction, Command, FileResult, Elsewhere, PendingFile, FileOperation, State};
use fields::{show_number, Field, FieldExit, EditStatus};
#[cfg(test)]
use fields::apply_field;
use replies::{display_worker, ensure_build_worker, view_mesh};
#[cfg(test)]
use replies::VIEW_MESH_BUILDS;
use file_commands::{launch_path, dialog_destination};
use commands::shortcut;
use disk::SaveRequest;
use features::{Editor, Feature, SketchCommand};
use sketch_tools::{Drawing, Effect, SketchTool};
use makepad_widgets::makepad_platform::event::finger::TouchState;
use makepad_widgets::makepad_platform::thread::SignalToUI;
use makepad_widgets::*;
use object_list::ObjectListWidgetRefExt;
use solid_engine::TaskWorker;
use solid_engine::{DisplayWorker, Mesh, MeshEngine, Plane, Worker};
#[cfg(test)]
use solid_model::Shape;
use solid_model::{CombineMode, Document, ItemId, ShapeKind, WriteMode};
use solid_viewport::{MeshData, SceneBody, SolidViewportWidgetRefExt, StandardView, ViewportAction};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

app_main!(App);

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
    /// The mouse buttons down, as the window saw their presses and releases: while any is,
    /// the toolbars keep their rows (`App::hold_toolbar_rows`).
    #[rust] buttons_down: MouseButton,
    #[rust] presses: ask_input::Presses,
    #[cfg(test)]
    #[rust] window_releases: usize,
    /// The whole message and its pieces. Writing it invalidates the last width and hint.
    #[rust] status_said: (String, Option<refresh::StatusPieces>),
    /// Finish's whole readout survives a shorter display and a face query's answer.
    #[rust] sketch_readout: Option<(u64, ItemId, String)>,
    #[rust] status_fitted: Option<(f64, Option<String>)>,
    #[rust] closing: Closing,
    #[rust] close_prompt: Option<close_prompt::ClosePrompt>,
    #[rust]
    committed_sketches: Vec<solid_viewport::SceneSketch>,
    #[rust]
    sketch_fill: solid_engine::SketchFillCache,
    #[rust]
    sketch_frame: Option<(ItemId, solid_viewport::SketchPlane)>,
    /// N-633: a text field that takes the keys at the frame that draws it (`field_keys.rs`).
    #[rust]
    field_keys: Option<field_keys::FieldKeys>,
    /// N-357: the dimension asking for its value, and what a click elsewhere took from it.
    #[rust]
    ask: Option<dimensions::ask::Ask>,
    #[rust]
    ask_said: Option<dimensions::ask::Said>,
    /// What the first click of a gesture took from an ask, for the ask its double click opens.
    #[rust]
    ask_receipt: Option<String>,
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
    pending_hole_points: Option<finish::PendingHolePoints>,
    #[rust]
    pending_other_end: Option<(ItemId, u64)>,
    #[rust]
    dimension_edit: Option<dimension_edit::Pending>,
    #[rust]
    deferred_input: deferred_input::DeferredInput,
    #[rust]
    sketch_presentation: sketch_presentation::Presentation,
    #[cfg(test)]
    #[rust]
    dimension_gate: Option<std::sync::mpsc::Receiver<()>>,
    #[rust]
    prepared_dimension_display: Option<dimension_edit::PreparedDisplay>,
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
    #[rust] visit_notice: Option<String>,
    #[rust] in_input: bool,
    #[rust] entry_end: Option<editor_entry::End>,
    #[rust] entry_press: editor_entry::Press,
    #[rust]
    hole_creation_notice: Option<(ItemId, u64)>,
    #[rust]
    waiting_for_field: Option<(Command, u64, Vec<ItemId>)>,
    #[rust]
    pick_hover: parts::PickHover,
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
        let held = self.input_is_held();
        self.finish_dimension_edit(cx);
        if !self.service_waited_edit(cx) {
            if held && self.input_is_held() {
                self.hold_reply_signal(cx);
            } else {
                self.service_model_replies(cx);
            }
        }
        self.replay_deferred_input(cx);
    }

    fn handle_shutdown(&mut self, cx: &mut Cx) {
        self.finish_at_shutdown(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        self.input_scope(cx, |app, cx| app.actions_or_resume_input(cx, actions));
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
        readouts::script_mod(vm);
        status_ground::script_mod(vm);
        tree_menu::script_mod(vm);
        layout::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.entry_press.observe(event);
        let filtered = match self.filter_ask_input(cx, event) {
            Ok(filtered) => filtered,
            Err(()) => return,
        };
        let event = filtered.as_ref().unwrap_or(event);
        // Replies, focus changes and the release of the cancelling press
        // all belong to the same answer. Only new input retires it.
        if self.entry_end.is_some() && match event {
            Event::MouseUp(_) => false,
            Event::KeyDown(k) => !k.is_repeat,
            Event::TouchUpdate(t) => t.touches.iter().any(|p| matches!(p.state, TouchState::Start)),
            _ => self.input_interaction(cx, event).is_some(),
        } {
            self.clear_entry_end(cx);
        }
        // N-393, law A: an ask whose dimension is gone, unselected or out of the edited sketch
        // ends before anything typed can reach it, and again once the event has done its work.
        self.ask_check(cx, dimensions::ask::AskEnd::Deleted);
        self.hold_toolbar_rows(cx, event);
        if self.hold_window_event(cx, event) { return; }
        self.input_scope(cx, |app, cx| {
            let escape = app.s.entry.is_some() && matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::Escape);
            if !escape || !app.escape_entry(cx, event) {
                app.dispatch_window_event(cx, event);
            }
        });
        // Escape, Cancel, a refusal, a worker's reply: whichever ended the tool, the visit
        // ends here when nothing of it is left (`visit.rs`).
        self.settle_visit(cx);
        self.ask_check(cx, dimensions::ask::AskEnd::Deleted);
        // N-656, law B: the end of the command a list chooses for closes the list.
        self.close_list_of_ended_command(cx);
    }
}

impl App {
    fn dispatch_window_event(&mut self, cx: &mut Cx, event: &Event) {
        #[cfg(test)]
        if matches!(event, Event::MouseUp(_)) { self.window_releases += 1; }
        if matches!(event, Event::MouseDown(_) | Event::KeyDown(_) | Event::A11yAction(_))
            || matches!(event, Event::TouchUpdate(t) if t.touches.iter().any(|p| matches!(p.state, TouchState::Start))) {
            self.end_field_departure(cx);
        }
        // A release can belong to the click that just finished the sketch.
        // A new press, including one that writes no status, ends its answer.
        if self.sketch_readout.is_some() || self.pending_sketch_hint.is_some() {
            let pressed = match event {
                Event::MouseUp(_) => false,
                Event::TouchUpdate(t) => t.touches.iter().any(|p| matches!(p.state, TouchState::Start)),
                _ => self.input_interaction(cx, event).is_some(),
            };
            if pressed { self.end_sketch_answer(cx); }
        }
        self.working_timer(cx, event);
        if matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::ReturnKey) { solid_engine::sketch_trace::mark("Return"); }
        // The window is told of Alt going down and up: the drawing's cue follows it (N-144).
        match event {
            Event::KeyDown(k) if k.key_code == KeyCode::Alt => self.sketch_alt(cx, true),
            Event::KeyUp(k) if k.key_code == KeyCode::Alt => self.sketch_alt(cx, false),
            _ => {}
        }
        let draw = matches!(event, Event::Draw(_)) && solid_engine::sketch_trace::enabled();
        let _frame = draw.then(|| solid_engine::sketch_trace::span("frame"));
        if matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::Escape) && self.cancel_question(cx, event) { return; }
        if self.dismiss_tree_menu(cx,event) || self.click_choice_field(cx,event) { return; }
        // N-656, law B: a list does not outlive its field's turn (Tab or Return away).
        if let Event::KeyDown(key) = event { self.end_list_turn(cx, key); }
        // N-633: on a choice field's button a key does what the button does with it and nothing
        // else.
        if let Event::KeyDown(key) = event {
            if self.keys_held_by_choice_button(cx) {
                self.dispatch_panel_event(cx, event);
                // As in a field: Cmd+S still saves.
                if let Some(cmd) = shortcut(key.key_code, key.modifiers, true) { self.command(cx, cmd); }
                return;
            }
            // N-656, law A: while a list is open no key reaches the part. In a field the key is
            // the field's (below); anywhere else (the view, the tree, nothing) it does nothing
            // but what it does in a field: Cmd+S saves. Escape has closed the list already
            // (`dismiss_tree_menu`).
            if self.tree_menu_open(cx) && !cx.key_focus_takes_text() {
                if let Some(cmd) = shortcut(key.key_code, key.modifiers, true) { self.command(cx, cmd); }
                return;
            }
        }
        // A Save click belongs to the active editor, including the inspector.
        let save_press = (self.inspector.is_some() || self.s.confirm_discard.is_some() || self.s.section_face_pending())
            && self.is_save_event(cx, event);
        if let Event::MouseDown(m)=event {
            if !save_press && self.inspector.is_some() && !self.ui.widget(cx,ids!(viewport)).area().rect(cx).contains(m.abs)
                && !self.ui.widget(cx,ids!(driving_row)).area().rect(cx).contains(m.abs) {
                self.dismiss_dimension_inspector(cx);
            }
        }
        if matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::Escape) && self.inspector.take().is_some() {
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            self.refresh_sketches(cx);
            self.refresh_panels(cx);
            return;
        }
        if !save_press && (self.s.confirm_discard.is_some() || self.s.section_face_pending()) {
            if let Some(input) = self.input_interaction(cx, event) {
                if !self.hold_input(deferred_input::After::Interaction(input)) && self.s.begin_interaction(input) {
                    self.sync_section(cx);
                    if input == Interaction::Escape && !cx.key_focus_takes_text() {
                        self.view_answer(cx, "Section face pick cancelled");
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
                } else { self.dispatch_panel_event(cx, event); }
                return;
            }
            if self.s.open_elsewhere.is_some() {
                if key.key_code == KeyCode::Escape { self.answer_open_elsewhere(cx, false); }
                else { self.dispatch_panel_event(cx, event); }
                return;
            }
            if self.s.file.is_some() {
                if let Some(cmd) = shortcut(key.key_code, key.modifiers, cx.key_focus_takes_text()) {
                    self.command(cx, cmd);
                }
                return;
            }
            if matches!(key.key_code, KeyCode::ReturnKey | KeyCode::NumpadEnter) && !cx.key_focus_takes_text() && self.repair_return(cx) { return; }
            if matches!(key.key_code, KeyCode::Escape | KeyCode::ReturnKey | KeyCode::NumpadEnter) && self.plane_pick_key(cx, key.key_code) {
                return;
            }
            // After Finish the edit is over: a key before its answer is an ordinary key (N-097).
            if self.s.edge_edit.as_ref().is_some_and(|e| !e.submitted) && !cx.key_focus_takes_text() {
                match key.key_code {
                    KeyCode::Escape => { self.command(cx, Command::CancelEdges); return; }
                    KeyCode::ReturnKey | KeyCode::NumpadEnter => { self.command(cx, Command::FinishEdges); return; }
                    _ => {}
                }
            }
            if key.key_code == KeyCode::Escape && self.cancel_delete_question(cx) {
                self.status(cx, "Delete cancelled. Nothing was deleted");
                return;
            }
            if key.key_code == KeyCode::Escape && self.s.pattern_waiting() {
                self.end_visit(cx);
                return;
            }
            if key.key_code == KeyCode::Escape && self.s.edge_hole.is_some() && self.end_visit(cx) { return; }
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
                self.dispatch_panel_event(cx, event);
                return;
            }
            // N-357: the keys of a dimension's ask, before the drawing's.
            if self.ask_window_event(cx, event) { return; }
            let chord = key.key_code == KeyCode::KeyA && (key.modifiers.logo || key.modifiers.control || key.modifiers.alt);
            if !chord && !cx.key_focus_takes_text() && self.sketch_key(cx, key.key_code, key.modifiers.alt) {
                return;
            }
            if key.key_code == KeyCode::Escape && !cx.key_focus_takes_text() {
                if let Some(name) = self.s.pending_feature_name() {
                    let s = &mut self.s;
                    s.cancel_feature_builds();
                    s.pending_modifier = None;
                    s.pending_pattern = None;
                    s.pending_sections = None;
                    s.pending_extrusion = None;
                    s.pending_revolve = None;
                    if !self.end_visit(cx) { self.document_changed(cx); }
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
        if !matches!(event, Event::KeyDown(_)) && self.ask_window_event(cx, event) { return; }
        if let Event::TextInput(text) = event {
            if self.start_line_entry(cx, &text.input) { return; }
        }
        self.match_event(cx, event);
        if self.panel_replacement(cx, event) { return; }
        self.dispatch_panel_event(cx, event);
        // The bar's width is known once it is drawn, and changes with the window's.
        if matches!(event, Event::Draw(_)) { self.refit_bar(cx); }
        // N-633: a field waiting for its frame takes the keys.
        if matches!(event, Event::Draw(_)) { self.field_keys_frame(cx); }
        if draw { self.trace_sketch_frame(cx); }
        if self.builds_waiting_for_release && (matches!(event, Event::MouseUp(_) | Event::TouchUpdate(_) |
            Event::FingerCancel(_) | Event::WindowLostFocus(_))
            || matches!(event, Event::Actions(_)) && !cx.fingers.any_areas_captured() && self.s.accepts_commands()) {
            SignalToUI::set_ui_signal();
        }
    }

    fn dismiss_dimension_inspector(&mut self, cx: &mut Cx) {
        if self.inspector.is_none() { return; }
        if self.commit_fields(cx, None) == commands::FieldCommit::Refused { return; }
        if self.hold_input(deferred_input::After::DismissInspector) { return; }
        self.inspector = None;
        self.refresh_sketches(cx);
        self.refresh_panels(cx);
    }
}
