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
mod commands;
mod actions;
use commands::shortcut;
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
        self.apply_actions(cx, actions);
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
