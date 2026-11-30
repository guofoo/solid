//! Solid: the application window.
//!
//! One window: a toolbar, the object list on the left, the 3D view in the middle, the properties
//! panel on the right and a status bar. The document (`solid-model`) is the single source of
//! truth. Every command changes the document and then calls [`App::document_changed`], which
//! sends the shapes to the modeling worker (`solid-engine`), gives the view the bodies and
//! refreshes the panels. Modeling never runs on this thread.

pub use makepad_widgets;

mod object_list;
mod rotate;

use makepad_widgets::makepad_platform::thread::SignalToUI;
use makepad_widgets::*;
use object_list::{ObjectListWidgetRefExt, ObjectRow};
use solid_engine::{Job, Mesh, MeshEngine, Worker};
use solid_model::{Document, ItemId, Shape, ShapeKind};
use solid_viewport::{MeshData, SceneBody, SolidViewportWidgetRefExt, StandardView, Tool, ViewportAction};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    let Bar = SolidView{
        width: Fill height: Fit
        flow: Right spacing: 4
        align: Align{y: 0.5}
        padding: Inset{left: 8 right: 8 top: 6 bottom: 6}
        draw_bg.color: #xeef0f4
    }
    let Sep = SolidView{
        width: 1 height: 20
        margin: Inset{left: 6 right: 6 top: 0 bottom: 0}
        draw_bg.color: #xc9d0da
    }
    let Line = SolidView{width: Fill height: 1 draw_bg.color: #xd0d6de}
    let VLine = SolidView{width: 1 height: Fill draw_bg.color: #xd0d6de}
    let Heading = Label{
        margin: Inset{left: 0 right: 0 top: 8 bottom: 0}
        draw_text.color: #x1f2937
        draw_text.text_style: theme.font_bold{}
    }
    let Caption = Label{width: 62 draw_text.color: #x4b5563}
    let Field = TextInput{width: Fill height: Fit}
    let Row = View{
        width: Fill height: Fit
        flow: Right spacing: 6
        align: Align{y: 0.5}
    }
    let Swatch = Button{width: 22 height: 22 text: ""}

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.inner_size: vec2(1320, 820)
                window.title: "Solid"
                pass.clear_color: #xeef0f4
                body +: {
                    flow: Down
                    Bar{
                        new_doc := Button{text: "New"}
                        open_doc := Button{text: "Open"}
                        save_doc := Button{text: "Save"}
                        save_as := Button{text: "Save As"}
                        Sep{}
                        undo := Button{text: "Undo"}
                        redo := Button{text: "Redo"}
                        Sep{}
                        add_box := Button{text: "Box"}
                        add_cylinder := Button{text: "Cylinder"}
                        add_sphere := Button{text: "Sphere"}
                        add_cone := Button{text: "Cone"}
                        add_torus := Button{text: "Torus"}
                        Sep{}
                        tool_select := Button{text: "Select"}
                        tool_move := Button{text: "Move"}
                        tool_rotate := Button{text: "Rotate"}
                        Sep{}
                        duplicate := Button{text: "Duplicate"}
                        delete := Button{text: "Delete"}
                        Filler{}
                        view_fit := Button{text: "Fit"}
                        view_front := Button{text: "Front"}
                        view_top := Button{text: "Top"}
                        view_right := Button{text: "Right"}
                        view_iso := Button{text: "Iso"}
                    }
                    Line{}
                    View{
                        width: Fill height: Fill
                        flow: Right
                        SolidView{
                            width: 230 height: Fill
                            flow: Down
                            draw_bg.color: #xf8f9fb
                            View{
                                width: Fill height: Fit
                                padding: Inset{left: 10 right: 10 top: 0 bottom: 6}
                                Heading{text: "Objects"}
                            }
                            object_list := mod.widgets.ObjectList{}
                        }
                        VLine{}
                        viewport := mod.widgets.SolidViewport{}
                        VLine{}
                        SolidView{
                            width: 250 height: Fill
                            flow: Down spacing: 6
                            padding: Inset{left: 10 right: 10 top: 0 bottom: 10}
                            draw_bg.color: #xf8f9fb
                            Heading{text: "Properties"}
                            note_row := View{
                                width: Fill height: Fit
                                selection_note := Label{width: Fill text: "Nothing selected" draw_text.color: #x6b7280}
                            }
                            props := View{
                                width: Fill height: Fit
                                flow: Down spacing: 4
                                Row{Caption{text: "Name"} name := Field{}}
                                Heading{text: "Size (mm)"}
                                param0_row := Row{param0_label := Caption{text: ""} param0 := Field{}}
                                param1_row := Row{param1_label := Caption{text: ""} param1 := Field{}}
                                param2_row := Row{param2_label := Caption{text: ""} param2 := Field{}}
                                measure := Label{width: Fill text: "" draw_text.color: #x6b7280}
                                Heading{text: "Position (mm)"}
                                Row{Caption{text: "X"} pos_x := Field{}}
                                Row{Caption{text: "Y"} pos_y := Field{}}
                                Row{Caption{text: "Z"} pos_z := Field{}}
                                Heading{text: "Rotation (degrees)"}
                                Row{Caption{text: "X"} rot_x := Field{}}
                                Row{Caption{text: "Y"} rot_y := Field{}}
                                Row{Caption{text: "Z"} rot_z := Field{}}
                                Heading{text: "Colour"}
                                Row{
                                    spacing: 5
                                    color0 := Swatch{draw_bg +: {color: #xa8b2c0 color_hover: #xa8b2c0 color_down: #xa8b2c0 color_focus: #xa8b2c0}}
                                    color1 := Swatch{draw_bg +: {color: #xc4aa78 color_hover: #xc4aa78 color_down: #xc4aa78 color_focus: #xc4aa78}}
                                    color2 := Swatch{draw_bg +: {color: #x8cb496 color_hover: #x8cb496 color_down: #x8cb496 color_focus: #x8cb496}}
                                    color3 := Swatch{draw_bg +: {color: #xbe8c8c color_hover: #xbe8c8c color_down: #xbe8c8c color_focus: #xbe8c8c}}
                                    color4 := Swatch{draw_bg +: {color: #x96a0c8 color_hover: #x96a0c8 color_down: #x96a0c8 color_focus: #x96a0c8}}
                                    color5 := Swatch{draw_bg +: {color: #xd9c36a color_hover: #xd9c36a color_down: #xd9c36a color_focus: #xd9c36a}}
                                    color6 := Swatch{draw_bg +: {color: #x6fa8c9 color_hover: #x6fa8c9 color_down: #x6fa8c9 color_focus: #x6fa8c9}}
                                    color7 := Swatch{draw_bg +: {color: #xd98a5b color_hover: #xd98a5b color_down: #xd98a5b color_focus: #xd98a5b}}
                                }
                            }
                        }
                    }
                    Line{}
                    Bar{
                        status := Label{text: "Ready" draw_text.color: #x4b5563}
                        Filler{}
                        hint := Label{text: "Drag: orbit   Shift-drag or right button: pan   Wheel: zoom   mm" draw_text.color: #x6b7280}
                    }
                }
            }
        }
    }
}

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

/// A built body: the engine's mesh, and the same triangles in the view's form.
struct BuiltBody {
    mesh: Arc<Mesh>,
    view: Arc<MeshData>,
}

/// An item's placement when a handle drag began.
struct DragStart {
    id: ItemId,
    position: [f64; 3],
    rotation: [f64; 3],
}

/// A file dialog that is open, and what its answer is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    Open,
    Save,
}

struct State {
    doc: Document,
    path: Option<PathBuf>,
    selection: Vec<ItemId>,
    tool: Tool,
    worker: Option<Worker>,
    /// What the worker was last asked to build, so that a move alone asks for nothing.
    submitted: Vec<(ItemId, Shape)>,
    job_revision: u64,
    bodies: HashMap<ItemId, BuiltBody>,
    drag: Vec<DragStart>,
    /// The item whose values the properties panel shows.
    props_item: Option<ItemId>,
    asked: Option<Asked>,
    /// A command that would throw away unsaved changes was clicked once; again does it.
    confirm_discard: Option<Asked>,
    confirm_new: bool,
}

impl Default for State {
    fn default() -> Self {
        State {
            doc: Document::new(),
            path: None,
            selection: Vec::new(),
            tool: Tool::Move,
            worker: None,
            submitted: Vec::new(),
            job_revision: 0,
            bodies: HashMap::new(),
            drag: Vec::new(),
            props_item: None,
            asked: None,
            confirm_discard: None,
            confirm_new: false,
        }
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    s: State,
}

/// A number as the panels show it: up to three decimals, no trailing zeros.
fn show_number(v: f64) -> String {
    let mut text = format!("{v:.3}");
    while text.contains('.') && (text.ends_with('0') || text.ends_with('.')) {
        text.pop();
    }
    if text == "-0" {
        text = "0".into();
    }
    text
}

/// A number as typed into a field. A comma is taken as the decimal point.
fn read_number(text: &str) -> Option<f64> {
    let v: f64 = text.trim().replace(',', ".").parse().ok()?;
    v.is_finite().then_some(v)
}

/// The measure line of the properties panel: the shape's size in its own frame and its volume.
fn measure_text(shape: &Shape) -> String {
    let size = shape.size().map(show_number);
    format!("{} x {} x {} mm, volume {} mm3", size[0], size[1], size[2], show_number(shape.volume().round()))
}

fn view_mesh(mesh: &Mesh) -> MeshData {
    MeshData {
        positions: mesh.positions.clone(),
        normals: mesh.normals.clone(),
        indices: mesh.indices.clone(),
        edges: mesh.edges.clone(),
        min: mesh.min,
        max: mesh.max,
    }
}

/// The name a document shows in the title bar.
fn title_of(path: &Option<PathBuf>, modified: bool) -> String {
    let name = path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Untitled".into());
    format!("{name}{} - Solid", if modified { " *" } else { "" })
}

impl App {
    fn status(&mut self, cx: &mut Cx, text: &str) {
        self.ui.label(cx, ids!(status)).set_text(cx, text);
    }

    /// Called after every change of the document, the selection or the tool.
    fn document_changed(&mut self, cx: &mut Cx) {
        let s = &mut self.s;
        // Anything else done ends a pending "click again to discard".
        s.confirm_new = false;
        s.confirm_discard = None;
        s.selection.retain(|id| s.doc.item(*id).is_some());
        s.bodies.retain(|id, _| s.doc.item(*id).is_some());

        // Ask the worker only when a shape changed: placements are applied by the view.
        let shapes: Vec<(ItemId, Shape)> = s.doc.items().iter().map(|i| (i.id, i.shape.clone())).collect();
        if shapes != s.submitted {
            s.job_revision += 1;
            let bodies = shapes.iter().map(|(id, shape)| (*id, shape.to_solid())).collect();
            if let Some(worker) = &s.worker {
                worker.submit(Job { revision: s.job_revision, bodies });
            }
            s.submitted = shapes;
        }
        self.show_scene(cx);
        self.refresh_panels(cx);
    }

    /// Gives the view every visible item that has a built body.
    fn show_scene(&mut self, cx: &mut Cx) {
        let s = &self.s;
        let bodies: Vec<SceneBody> = s
            .doc
            .items()
            .iter()
            .filter(|item| item.visible)
            .filter_map(|item| {
                let built = s.bodies.get(&item.id)?;
                Some(SceneBody {
                    id: item.id,
                    mesh: built.view.clone(),
                    matrix: solid_engine::placement_matrix(item.position, item.rotation),
                    color: item.color,
                })
            })
            .collect();
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        viewport.set_scene(cx, bodies);
        viewport.set_selection(cx, &s.selection);
        viewport.set_tool(cx, s.tool);
    }

    /// Takes what the worker has finished.
    fn take_built(&mut self, cx: &mut Cx) {
        let Some(worker) = &self.s.worker else {
            return;
        };
        let mut failure = None;
        let mut changed = false;
        while let Some(built) = worker.poll() {
            for (id, result) in built.bodies {
                match result {
                    Ok(mesh) => {
                        if self.s.bodies.get(&id).is_some_and(|b| Arc::ptr_eq(&b.mesh, &mesh)) {
                            continue;
                        }
                        let view = Arc::new(view_mesh(&mesh));
                        self.s.bodies.insert(id, BuiltBody { mesh, view });
                        changed = true;
                    }
                    Err(e) => failure = Some(e.message),
                }
            }
        }
        if changed {
            let s = &mut self.s;
            s.bodies.retain(|id, _| s.doc.item(*id).is_some());
            self.show_scene(cx);
        }
        if let Some(message) = failure {
            self.status(cx, &format!("Could not build a body: {message}"));
        }
    }

    fn refresh_panels(&mut self, cx: &mut Cx) {
        let s = &self.s;
        // The object list.
        let rows: Vec<ObjectRow> = s
            .doc
            .items()
            .iter()
            .map(|item| ObjectRow {
                id: item.id,
                name: item.name.clone(),
                color: item.color,
                visible: item.visible,
                selected: s.selection.contains(&item.id),
            })
            .collect();
        self.ui.object_list(cx, ids!(object_list)).set_rows(cx, rows);

        // The properties of a single selected item.
        let single = if s.selection.len() == 1 { s.doc.item(s.selection[0]).cloned() } else { None };
        let note = match s.selection.len() {
            0 => "Nothing selected. Add a shape from the toolbar, or click one to select it.".to_string(),
            1 => String::new(),
            n => format!("{n} objects selected"),
        };
        self.ui.label(cx, ids!(selection_note)).set_text(cx, &note);
        self.ui.view(cx, ids!(note_row)).set_visible(cx, !note.is_empty());
        self.ui.view(cx, ids!(props)).set_visible(cx, single.is_some());
        self.s.props_item = single.as_ref().map(|item| item.id);
        if let Some(item) = &single {
            self.ui.text_input(cx, ids!(name)).set_text(cx, &item.name);
            let params = item.shape.params();
            let rows = [
                (ids!(param0_row), ids!(param0_label), ids!(param0)),
                (ids!(param1_row), ids!(param1_label), ids!(param1)),
                (ids!(param2_row), ids!(param2_label), ids!(param2)),
            ];
            for (i, (row, label, field)) in rows.into_iter().enumerate() {
                self.ui.view(cx, row).set_visible(cx, i < params.len());
                if let Some((caption, value)) = params.get(i) {
                    self.ui.label(cx, label).set_text(cx, caption);
                    self.ui.text_input(cx, field).set_text(cx, &show_number(*value));
                }
            }
            for (i, field) in [ids!(pos_x), ids!(pos_y), ids!(pos_z)].into_iter().enumerate() {
                self.ui.text_input(cx, field).set_text(cx, &show_number(item.position[i]));
            }
            for (i, field) in [ids!(rot_x), ids!(rot_y), ids!(rot_z)].into_iter().enumerate() {
                self.ui.text_input(cx, field).set_text(cx, &show_number(item.rotation[i]));
            }
        }
        self.refresh_measure(cx);

        let title = title_of(&self.s.path, self.s.doc.is_modified());
        self.ui.window(cx, ids!(main_window)).set_title(cx, &title);
        self.ui.redraw(cx);
    }

    /// The selected item's exact size and volume, from its shape: shown at once, before its body
    /// is built, and not the faceted display mesh's.
    fn refresh_measure(&mut self, cx: &mut Cx) {
        let text = match self.s.props_item.and_then(|id| self.s.doc.item(id)) {
            Some(item) => measure_text(&item.shape),
            None => String::new(),
        };
        self.ui.label(cx, ids!(measure)).set_text(cx, &text);
    }

    // Commands.

    fn add(&mut self, cx: &mut Cx, kind: ShapeKind) {
        let id = self.s.doc.add(kind);
        self.s.selection = vec![id];
        let name = self.s.doc.item(id).map(|i| i.name.clone()).unwrap_or_default();
        self.status(cx, &format!("Added {name}"));
        self.document_changed(cx);
    }

    fn delete_selected(&mut self, cx: &mut Cx) {
        if self.s.selection.is_empty() {
            self.status(cx, "Select something to delete");
            return;
        }
        let n = self.s.selection.len();
        let ids = std::mem::take(&mut self.s.selection);
        self.s.doc.remove(&ids);
        self.status(cx, &format!("Deleted {n} object{}", if n == 1 { "" } else { "s" }));
        self.document_changed(cx);
    }

    fn duplicate_selected(&mut self, cx: &mut Cx) {
        if self.s.selection.is_empty() {
            self.status(cx, "Select something to duplicate");
            return;
        }
        let ids = self.s.selection.clone();
        self.s.selection = self.s.doc.duplicate(&ids);
        self.status(cx, "Duplicated");
        self.document_changed(cx);
    }

    fn undo(&mut self, cx: &mut Cx) {
        let done = self.s.doc.undo();
        self.status(cx, if done { "Undo" } else { "Nothing to undo" });
        self.document_changed(cx);
    }

    fn redo(&mut self, cx: &mut Cx) {
        let done = self.s.doc.redo();
        self.status(cx, if done { "Redo" } else { "Nothing to redo" });
        self.document_changed(cx);
    }

    fn set_tool(&mut self, cx: &mut Cx, tool: Tool) {
        self.s.tool = tool;
        self.status(
            cx,
            match tool {
                Tool::Select => "Select: click a body to select it",
                Tool::Move => "Move: drag an arrow, or drag the body over the ground. Alt turns snapping off",
                Tool::Rotate => "Rotate: drag a ring. Alt turns snapping off",
            },
        );
        self.document_changed(cx);
    }

    fn pick(&mut self, cx: &mut Cx, id: Option<ItemId>, additive: bool) {
        let selection = &mut self.s.selection;
        match (id, additive) {
            (Some(id), true) => {
                if let Some(at) = selection.iter().position(|s| *s == id) {
                    selection.remove(at);
                } else {
                    selection.push(id);
                }
            }
            (Some(id), false) => *selection = vec![id],
            (None, true) => {}
            (None, false) => selection.clear(),
        }
        self.document_changed(cx);
    }

    // Handle drags.

    fn drag_begin(&mut self) {
        let s = &mut self.s;
        s.drag = s
            .selection
            .iter()
            .filter_map(|id| s.doc.item(*id))
            .map(|item| DragStart { id: item.id, position: item.position, rotation: item.rotation })
            .collect();
        s.doc.begin_group();
    }

    fn drag_move(&mut self, cx: &mut Cx, delta: [f64; 3]) {
        for start in &self.s.drag {
            let p = start.position;
            self.s.doc.set_position(start.id, [p[0] + delta[0], p[1] + delta[1], p[2] + delta[2]]);
        }
        self.status(cx, &format!("Move  {}, {}, {} mm", show_number(delta[0]), show_number(delta[1]), show_number(delta[2])));
        self.document_changed(cx);
    }

    fn drag_rotate(&mut self, cx: &mut Cx, axis: usize, degrees: f64) {
        let turn = rotate::about_axis(axis, degrees);
        // Several items turn together about their middle.
        let n = self.s.drag.len().max(1) as f64;
        let mut pivot = [0.0; 3];
        for start in &self.s.drag {
            for k in 0..3 {
                pivot[k] += start.position[k] / n;
            }
        }
        for start in &self.s.drag {
            let rotation = rotate::angles_of(&rotate::mul(&turn, &rotate::matrix_of(start.rotation)));
            let arm = [start.position[0] - pivot[0], start.position[1] - pivot[1], start.position[2] - pivot[2]];
            let arm = rotate::apply(&turn, arm);
            self.s.doc.set_rotation(start.id, rotation);
            self.s.doc.set_position(start.id, [pivot[0] + arm[0], pivot[1] + arm[1], pivot[2] + arm[2]]);
        }
        self.status(cx, &format!("Rotate  {} degrees about {}", show_number(degrees), ["X", "Y", "Z"][axis]));
        self.document_changed(cx);
    }

    fn drag_end(&mut self, cx: &mut Cx) {
        self.s.doc.end_group();
        self.s.drag.clear();
        self.document_changed(cx);
    }

    // Files.

    fn new_document(&mut self, cx: &mut Cx) {
        if self.s.doc.is_modified() && !self.s.confirm_new {
            self.s.confirm_new = true;
            self.status(cx, "This document has unsaved changes. Click New again to discard them");
            return;
        }
        self.s.confirm_new = false;
        self.s.doc = Document::new();
        self.s.path = None;
        self.s.selection.clear();
        self.status(cx, "New document");
        self.document_changed(cx);
    }

    fn ask_open(&mut self, cx: &mut Cx) {
        if self.s.doc.is_modified() && self.s.confirm_discard != Some(Asked::Open) {
            self.s.confirm_discard = Some(Asked::Open);
            self.status(cx, "This document has unsaved changes. Click Open again to discard them");
            return;
        }
        self.s.confirm_discard = None;
        self.s.asked = Some(Asked::Open);
        cx.open_select_file_dialog(
            FileDialog::new().set_title("Open a Solid document".into()).add_filter("Solid document".into(), vec!["solid".into()]),
        );
    }

    fn ask_save(&mut self, cx: &mut Cx) {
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

    fn save(&mut self, cx: &mut Cx) {
        match self.s.path.clone() {
            Some(path) => self.save_to(cx, path),
            None => self.ask_save(cx),
        }
    }

    fn save_to(&mut self, cx: &mut Cx, mut path: PathBuf) {
        if path.extension().is_none() {
            path.set_extension("solid");
        }
        match self.s.doc.save(&path) {
            Ok(()) => {
                self.status(cx, &format!("Saved {}", path.display()));
                self.s.path = Some(path);
            }
            Err(e) => self.status(cx, &format!("Could not save: {e}")),
        }
        self.refresh_panels(cx);
    }

    fn open_from(&mut self, cx: &mut Cx, path: PathBuf) {
        match Document::open(&path) {
            Ok(doc) => {
                self.s.doc = doc;
                self.s.selection.clear();
                self.status(cx, &format!("Opened {}", path.display()));
                self.s.path = Some(path);
                self.ui.solid_viewport(cx, ids!(viewport)).fit_when_filled();
                // The bodies of the document before are gone, so the view is empty until the
                // new ones are built, and frames them when they arrive.
                self.s.bodies.clear();
                self.s.submitted.clear();
            }
            Err(e) => self.status(cx, &format!("Could not open {}: {e}", path.display())),
        }
        self.document_changed(cx);
    }

    // The properties panel.

    /// A field of the panel lost the focus or took Return: applies what it holds.
    fn commit_fields(&mut self, cx: &mut Cx, actions: &Actions) {
        let Some(id) = self.s.props_item else {
            return;
        };
        let committed = |ui: &WidgetRef, cx: &mut Cx, field: &[LiveId]| -> Option<String> {
            let input = ui.text_input(cx, field);
            if input.returned(actions).is_some() || input.key_focus_lost(actions) {
                Some(input.text())
            } else {
                None
            }
        };
        let Some(item) = self.s.doc.item(id).cloned() else {
            return;
        };
        let mut changed = false;
        let mut refused = None;

        if let Some(text) = committed(&self.ui, cx, ids!(name)) {
            let text = text.trim();
            if !text.is_empty() && text != item.name {
                self.s.doc.rename(id, text);
                changed = true;
            }
        }
        for (i, field) in [ids!(param0), ids!(param1), ids!(param2)].into_iter().enumerate() {
            if let Some(text) = committed(&self.ui, cx, field) {
                let Some((caption, old)) = item.shape.params().get(i).copied() else {
                    continue;
                };
                match read_number(&text).and_then(|v| item.shape.with_param(i, v)) {
                    Some(shape) => {
                        if shape != item.shape {
                            self.s.doc.set_shape(id, shape);
                            changed = true;
                        }
                    }
                    None => refused = Some(format!("{caption} cannot be \"{}\"; it stays {}", text.trim(), show_number(old))),
                }
            }
        }
        let mut position = item.position;
        let mut rotation = item.rotation;
        for (i, field) in [ids!(pos_x), ids!(pos_y), ids!(pos_z)].into_iter().enumerate() {
            if let Some(text) = committed(&self.ui, cx, field) {
                match read_number(&text) {
                    Some(v) => position[i] = v,
                    None => refused = Some(format!("\"{}\" is not a number", text.trim())),
                }
            }
        }
        for (i, field) in [ids!(rot_x), ids!(rot_y), ids!(rot_z)].into_iter().enumerate() {
            if let Some(text) = committed(&self.ui, cx, field) {
                match read_number(&text) {
                    Some(v) => rotation[i] = v,
                    None => refused = Some(format!("\"{}\" is not a number", text.trim())),
                }
            }
        }
        if position != item.position {
            self.s.doc.set_position(id, position);
            changed = true;
        }
        if rotation != item.rotation {
            self.s.doc.set_rotation(id, rotation);
            changed = true;
        }
        if let Some(message) = &refused {
            self.status(cx, message);
        }
        if changed || refused.is_some() {
            // Also puts a refused field back to the value it had.
            self.document_changed(cx);
        }
    }

    fn key(&mut self, cx: &mut Cx, ke: &KeyEvent) {
        let command = ke.modifiers.logo || ke.modifiers.control;
        match ke.key_code {
            KeyCode::KeyZ if command && ke.modifiers.shift => self.redo(cx),
            KeyCode::KeyZ if command => self.undo(cx),
            KeyCode::KeyY if command => self.redo(cx),
            KeyCode::KeyS if command && ke.modifiers.shift => self.ask_save(cx),
            KeyCode::KeyS if command => self.save(cx),
            KeyCode::KeyO if command => self.ask_open(cx),
            KeyCode::KeyN if command => self.new_document(cx),
            KeyCode::KeyD if command => self.duplicate_selected(cx),
            KeyCode::KeyA if command => {
                self.s.selection = self.s.doc.items().iter().map(|i| i.id).collect();
                self.document_changed(cx);
            }
            KeyCode::Delete | KeyCode::Backspace => self.delete_selected(cx),
            KeyCode::Escape => self.pick(cx, None, false),
            KeyCode::KeyF => self.ui.solid_viewport(cx, ids!(viewport)).fit(cx),
            KeyCode::KeyQ => self.set_tool(cx, Tool::Select),
            KeyCode::KeyW => self.set_tool(cx, Tool::Move),
            KeyCode::KeyE => self.set_tool(cx, Tool::Rotate),
            _ => {}
        }
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.s.worker = Some(Worker::new(Box::new(MeshEngine::new()), Box::new(SignalToUI::set_ui_signal)));
        // A path on the command line: open it, or start a new document that saves there.
        let path = std::env::args().skip(1).find(|a| !a.starts_with("--")).map(PathBuf::from);
        match path {
            Some(path) if path.exists() => self.open_from(cx, path),
            Some(path) => {
                self.s.path = Some(path);
                self.document_changed(cx);
            }
            None => self.document_changed(cx),
        }
    }

    fn handle_signal(&mut self, cx: &mut Cx) {
        self.take_built(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        // Fields first: a click elsewhere takes the focus from a field in the same batch, and
        // its value belongs to the item that was selected before the click.
        self.commit_fields(cx, actions);

        let clicked = |ui: &WidgetRef, cx: &mut Cx, id: &[LiveId]| ui.button(cx, id).clicked(actions);

        if clicked(&self.ui, cx, ids!(new_doc)) {
            self.new_document(cx);
        } else if clicked(&self.ui, cx, ids!(open_doc)) {
            self.ask_open(cx);
        } else {
            if clicked(&self.ui, cx, ids!(save_doc)) {
                self.save(cx);
            }
            if clicked(&self.ui, cx, ids!(save_as)) {
                self.ask_save(cx);
            }
            if clicked(&self.ui, cx, ids!(undo)) {
                self.undo(cx);
            }
            if clicked(&self.ui, cx, ids!(redo)) {
                self.redo(cx);
            }
            for (id, kind) in [
                (ids!(add_box), ShapeKind::Box),
                (ids!(add_cylinder), ShapeKind::Cylinder),
                (ids!(add_sphere), ShapeKind::Sphere),
                (ids!(add_cone), ShapeKind::Cone),
                (ids!(add_torus), ShapeKind::Torus),
            ] {
                if clicked(&self.ui, cx, id) {
                    self.add(cx, kind);
                }
            }
            for (id, tool) in [(ids!(tool_select), Tool::Select), (ids!(tool_move), Tool::Move), (ids!(tool_rotate), Tool::Rotate)] {
                if clicked(&self.ui, cx, id) {
                    self.set_tool(cx, tool);
                }
            }
            if clicked(&self.ui, cx, ids!(duplicate)) {
                self.duplicate_selected(cx);
            }
            if clicked(&self.ui, cx, ids!(delete)) {
                self.delete_selected(cx);
            }
        }

        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        if clicked(&self.ui, cx, ids!(view_fit)) {
            viewport.fit(cx);
        }
        for (id, view) in [
            (ids!(view_front), StandardView::Front),
            (ids!(view_top), StandardView::Top),
            (ids!(view_right), StandardView::Right),
            (ids!(view_iso), StandardView::Isometric),
        ] {
            if clicked(&self.ui, cx, id) {
                viewport.standard_view(cx, view);
            }
        }

        for action in viewport.actions(actions) {
            match action {
                ViewportAction::Pick { id, additive } => self.pick(cx, id, additive),
                ViewportAction::DragBegin => self.drag_begin(),
                ViewportAction::MoveBy { delta } => self.drag_move(cx, delta),
                ViewportAction::RotateBy { axis, degrees } => self.drag_rotate(cx, axis, degrees),
                ViewportAction::DragEnd => self.drag_end(cx),
                ViewportAction::Key(ke) => self.key(cx, &ke),
                ViewportAction::None => {}
            }
        }

        // The object list: a click on a name selects, the box shows or hides.
        let object_list = self.ui.object_list(cx, ids!(object_list));
        let list = object_list.portal_list(cx, ids!(list));
        for (index, row) in list.items_with_actions(actions) {
            let Some(id) = object_list.row_id(index) else {
                continue;
            };
            if let Some(modifiers) = row.button(cx, ids!(name)).clicked_modifiers(actions) {
                self.pick(cx, Some(id), modifiers.shift);
            }
            if let Some(visible) = row.check_box(cx, ids!(shown)).changed(actions) {
                self.s.doc.set_visible(id, visible);
                self.document_changed(cx);
            }
        }

        // Colour swatches.
        if let Some(id) = self.s.props_item {
            let swatches = [ids!(color0), ids!(color1), ids!(color2), ids!(color3), ids!(color4), ids!(color5), ids!(color6), ids!(color7)];
            for (i, swatch) in swatches.into_iter().enumerate() {
                if clicked(&self.ui, cx, swatch) {
                    self.s.doc.set_color(id, SWATCHES[i]);
                    self.document_changed(cx);
                }
            }
        }

        // Answers of the file dialogs.
        for action in actions {
            let Some(answer) = action.downcast_ref::<FileDialogAction>() else {
                continue;
            };
            let asked = self.s.asked.take();
            match (answer, asked) {
                (FileDialogAction::FileSelected { paths, .. }, Some(Asked::Open)) => {
                    if let Some(path) = paths.first() {
                        self.open_from(cx, path.clone());
                    }
                }
                (FileDialogAction::SaveFileSelected { path, .. }, Some(Asked::Save)) => self.save_to(cx, path.clone()),
                _ => {}
            }
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        // Makepad's light desktop theme.
        crate::makepad_widgets::theme_mod(vm);
        script_eval!(vm, {
            mod.theme = mod.themes.light
        });
        crate::makepad_widgets::widgets_mod(vm);
        solid_viewport::script_mod(vm);
        object_list::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_show_without_trailing_zeros() {
        assert_eq!(show_number(40.0), "40");
        assert_eq!(show_number(12.5), "12.5");
        assert_eq!(show_number(0.125), "0.125");
        assert_eq!(show_number(-0.0001), "0");
        assert_eq!(show_number(1.0004), "1");
        assert_eq!(show_number(-3.25), "-3.25");
    }

    #[test]
    fn typed_numbers_take_a_comma_or_a_point_and_refuse_the_rest() {
        assert_eq!(read_number(" 12.5 "), Some(12.5));
        assert_eq!(read_number("12,5"), Some(12.5));
        assert_eq!(read_number("-3"), Some(-3.0));
        assert_eq!(read_number("abc"), None);
        assert_eq!(read_number(""), None);
        assert_eq!(read_number("inf"), None);
    }

    #[test]
    fn the_measure_line_is_exact() {
        let cylinder = Shape::Cylinder { radius: 22.5, height: 40.0 };
        assert_eq!(measure_text(&cylinder), "45 x 40 x 45 mm, volume 63617 mm3");
        let default_cylinder = Shape::default_of(ShapeKind::Cylinder);
        assert_eq!(measure_text(&default_cylinder), "30 x 40 x 30 mm, volume 28274 mm3");
    }

    #[test]
    fn the_title_names_the_file_and_marks_unsaved_changes() {
        assert_eq!(title_of(&None, false), "Untitled - Solid");
        assert_eq!(title_of(&Some(PathBuf::from("/tmp/bracket.solid")), true), "bracket.solid * - Solid");
    }
}
