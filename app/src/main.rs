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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Discard { New, Open, Close }

fn may_discard(pending: &mut Option<Discard>, command: Option<Discard>, modified: bool) -> bool {
    let previous = pending.take();
    if command.is_none() || previous == command || !modified {
        return true;
    }
    *pending = command;
    false
}

#[derive(Clone, Copy, Debug)]
enum Command {
    Discard(Discard),
    Save,
    SaveAs,
    Undo,
    Redo,
    Add(ShapeKind),
    Tool(Tool),
    Duplicate,
    Delete,
    SelectAll,
    Visibility(ItemId, bool),
    Colour(ItemId, [u8; 3]),
    Pick(Option<ItemId>, bool),
    Fit,
    View(StandardView),
}

struct State {
    doc: Document,
    path: Option<PathBuf>,
    selection: Vec<ItemId>,
    tool: Tool,
    worker: Option<Worker>,
    /// What the worker was last asked to build, so that a move alone asks for nothing.
    submitted: Option<Vec<(ItemId, Shape)>>,
    job_revision: u64,
    bodies: HashMap<ItemId, BuiltBody>,
    /// Added or duplicated items awaiting their first build and visibility check.
    added: Vec<ItemId>,
    drag: Option<Vec<DragStart>>,
    /// The last text written to each field of the displayed item.
    shown_fields: HashMap<LiveId, String>,
    props_item: Option<ItemId>,
    asked: Option<Asked>,
    /// A command that would throw away unsaved changes was clicked once; again does it.
    confirm_discard: Option<Discard>,
}

impl State {
    fn drag_begin(&mut self) {
        self.confirm_discard = None;
        self.drag = Some(self.doc.items().iter()
            .filter(|item| item.visible && self.selection.contains(&item.id) && self.bodies.contains_key(&item.id))
            .map(|item| DragStart { id: item.id, position: item.position, rotation: item.rotation })
            .collect());
        self.doc.begin_group();
    }

    fn rotate_drag(&mut self, axis: usize, degrees: f64) {
        let Some(starts) = &self.drag else { return };
        if degrees % 360.0 == 0.0 {
            for start in starts {
                self.doc.set_position(start.id, start.position);
                self.doc.set_rotation(start.id, start.rotation);
            }
            return;
        }
        let turn = rotate::about_axis(axis, degrees);
        // Several items turn together about their middle.
        let n = starts.len().max(1) as f64;
        let mut pivot = [0.0; 3];
        for start in starts {
            for k in 0..3 {
                pivot[k] += start.position[k];
            }
        }
        let pivot = pivot.map(|v| v * (1.0 / n));
        for start in starts {
            let rotation = rotate::angles_of(&rotate::mul(&turn, &rotate::matrix_of(start.rotation)));
            let arm = [start.position[0] - pivot[0], start.position[1] - pivot[1], start.position[2] - pivot[2]];
            let arm = rotate::apply(&turn, arm);
            self.doc.set_rotation(start.id, rotation);
            self.doc.set_position(start.id, [pivot[0] + arm[0], pivot[1] + arm[1], pivot[2] + arm[2]]);
        }
    }

    fn retain_visible_selection(&mut self) {
        self.selection.retain(|id| self.doc.item(*id).is_some_and(|item| item.visible));
    }

    fn set_visible(&mut self, id: ItemId, visible: bool) -> String {
        self.doc.set_visible(id, visible);
        self.retain_visible_selection();
        let Some(item) = self.doc.item(id) else { return "Object no longer exists".into() };
        format!("{} {}", if visible { "Shown" } else { "Hidden" }, item.name)
    }

    fn set_colour(&mut self, id: ItemId, colour: [u8; 3]) -> String {
        self.doc.set_color(id, colour);
        let Some(item) = self.doc.item(id) else { return "Object no longer exists".into() };
        let [r, g, b] = colour;
        format!("Recoloured {} to #{r:02X}{g:02X}{b:02X}", item.name)
    }

    fn selection_status(&self) -> String {
        match self.selection.as_slice() {
            [] => "Nothing selected".into(),
            [id] => format!("Selected {}", self.doc.item(*id).unwrap().name),
            ids => format!("Selected {} objects", ids.len()),
        }
    }

    fn select_all(&mut self) {
        self.selection = self.doc.items().iter().filter(|i| i.visible).map(|i| i.id).collect();
    }

    fn command_allowed(&mut self, command: Command) -> bool {
        if !self.accepts_commands() {
            return false;
        }
        let discard = match command {
            Command::Discard(kind) => Some(kind),
            _ => None,
        };
        may_discard(&mut self.confirm_discard, discard, self.doc.is_modified())
    }

    fn current_result(&self, built: solid_engine::Built) -> Option<solid_engine::Built> {
        (built.revision == self.job_revision).then_some(built)
    }

    fn accepts_commands(&self) -> bool {
        self.drag.is_none()
    }
}

impl Default for State {
    fn default() -> Self {
        State {
            doc: Document::new(),
            path: None,
            selection: Vec::new(),
            tool: Tool::Move,
            worker: None,
            submitted: None,
            job_revision: 0,
            bodies: HashMap::new(),
            added: Vec::new(),
            drag: None,
            shown_fields: HashMap::new(),
            props_item: None,
            asked: None,
            confirm_discard: None,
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

fn launch_path(mut args: impl Iterator<Item = std::ffi::OsString>) -> Option<PathBuf> {
    args.find(|arg| !arg.as_encoded_bytes().starts_with(b"--")).map(PathBuf::from)
}

fn save_path(mut path: PathBuf, from_dialog: bool) -> PathBuf {
    if from_dialog && path.extension().is_none() {
        path.set_extension("solid");
    }
    path
}

#[derive(Clone, Copy)]
enum Field {
    Name,
    Size(usize),
    Position(usize),
    Rotation(usize),
}

fn apply_field(doc: &mut Document, id: ItemId, field: Field, text: &str) -> String {
    let Some(item) = doc.item(id) else { return "Object no longer exists".into() };
    let text = text.trim();
    if matches!(field, Field::Name) {
        if text.is_empty() {
            return format!("Name cannot be empty. Kept {}", item.name);
        }
        doc.rename(id, text);
        return format!("Renamed to {text}");
    }
    let Some(value) = read_number(text) else {
        return format!("\"{text}\" is not a number");
    };
    match field {
        Field::Size(i) => {
            let (caption, old) = item.shape.params()[i];
            let Some(shape) = item.shape.with_param(i, value) else {
                return format!("{caption} cannot be \"{text}\"; it stays {}", show_number(old));
            };
            doc.set_shape(id, shape);
            format!("{caption} {value} mm")
        }
        Field::Position(i) => {
            let mut p = item.position;
            p[i] = value;
            doc.set_position(id, p);
            format!("Position {} {value} mm", ["X", "Y", "Z"][i])
        }
        Field::Rotation(i) => {
            let mut r = item.rotation;
            r[i] = value;
            doc.set_rotation(id, r);
            format!("Rotation {} {value} degrees", ["X", "Y", "Z"][i])
        }
        Field::Name => unreachable!(),
    }
}

enum FieldExit {
    Return(String),
    Blur(String),
    Escape,
}

impl FieldExit {
    fn focuses_view(&self) -> bool {
        !matches!(self, Self::Blur(_))
    }

    fn finish(self, doc: &mut Document, id: ItemId, field: Field, shown: &str) -> Option<String> {
        match self {
            Self::Escape => Some("Edit cancelled".into()),
            Self::Return(text) | Self::Blur(text) => commit_field(doc, id, field, shown, &text),
        }
    }
}

fn commit_field(doc: &mut Document, id: ItemId, field: Field, shown: &str, text: &str) -> Option<String> {
    (text != shown).then(|| apply_field(doc, id, field, text))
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
        KeyCode::Delete | KeyCode::Backspace => Command::Delete,
        KeyCode::Escape => Command::Pick(None, false),
        KeyCode::KeyF => Command::Fit,
        KeyCode::KeyQ => Command::Tool(Tool::Select),
        KeyCode::KeyW => Command::Tool(Tool::Move),
        KeyCode::KeyE => Command::Tool(Tool::Rotate),
        _ => return None,
    };
    Some(command)
}

impl App {
    fn status(&mut self, cx: &mut Cx, text: &str) {
        self.ui.label(cx, ids!(status)).set_text(cx, text);
    }

    /// Called after every change of the document, the selection or the tool.
    fn document_changed(&mut self, cx: &mut Cx) {
        let s = &mut self.s;
        s.added.retain(|id| s.doc.item(*id).is_some_and(|i| i.visible));
        s.retain_visible_selection();
        s.bodies.retain(|id, _| s.doc.item(*id).is_some());

        // Ask the worker only when a shape changed: placements are applied by the view.
        let shapes: Vec<(ItemId, Shape)> = s.doc.items().iter().map(|i| (i.id, i.shape.clone())).collect();
        if s.submitted.as_ref() != Some(&shapes) {
            s.job_revision += 1;
            let bodies = shapes.iter().map(|(id, shape)| (*id, shape.to_solid())).collect();
            if let Some(worker) = &s.worker {
                worker.submit(Job { revision: s.job_revision, bodies });
            }
            s.submitted = Some(shapes);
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
            let Some(built) = self.s.current_result(built) else { continue };
            self.ui.solid_viewport(cx, ids!(viewport)).frame_additions(std::mem::take(&mut self.s.added));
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
            self.s.confirm_discard = None;
            self.status(cx, &format!("Could not build a body: {message}"));
        }
    }

    fn show_field(&mut self, cx: &mut Cx, field: &[LiveId], text: String) {
        self.ui.text_input(cx, field).set_text(cx, &text);
        self.s.shown_fields.insert(field[0], text);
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
        self.s.shown_fields.clear();
        self.s.props_item = single.as_ref().map(|item| item.id);
        if let Some(item) = &single {
            self.show_field(cx, ids!(name), item.name.clone());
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
                    self.show_field(cx, field, show_number(*value));
                }
            }
            for (i, field) in [ids!(pos_x), ids!(pos_y), ids!(pos_z)].into_iter().enumerate() {
                self.show_field(cx, field, show_number(item.position[i]));
            }
            for (i, field) in [ids!(rot_x), ids!(rot_y), ids!(rot_z)].into_iter().enumerate() {
                self.show_field(cx, field, show_number(item.rotation[i]));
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
        self.s.added.push(id);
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
        self.s.added.extend_from_slice(&self.s.selection);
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
        if id.is_some_and(|id| !self.s.doc.item(id).is_some_and(|item| item.visible)) {
            self.status(cx, "Hidden objects cannot be selected");
            return;
        }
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
        self.status(cx, &self.s.selection_status());
        self.document_changed(cx);
    }

    // Handle drags.

    fn drag_move(&mut self, cx: &mut Cx, delta: [f64; 3]) {
        for start in self.s.drag.iter().flatten() {
            let p = start.position;
            self.s.doc.set_position(start.id, [p[0] + delta[0], p[1] + delta[1], p[2] + delta[2]]);
        }
        self.status(cx, &format!("Move  {}, {}, {} mm", show_number(delta[0]), show_number(delta[1]), show_number(delta[2])));
        self.document_changed(cx);
    }

    fn drag_rotate(&mut self, cx: &mut Cx, axis: usize, degrees: f64) {
        self.s.rotate_drag(axis, degrees);
        self.status(cx, &format!("Rotate  {} degrees about {}", show_number(degrees), ["X", "Y", "Z"][axis]));
        self.document_changed(cx);
    }

    fn drag_end(&mut self, cx: &mut Cx) {
        self.s.doc.end_group();
        self.s.drag = None;
        self.document_changed(cx);
    }

    // Files.

    fn new_document(&mut self, cx: &mut Cx) {
        self.s.added.clear();
        self.s.submitted = None;
        self.s.bodies.clear();
        self.s.doc = Document::new();
        self.s.path = None;
        self.s.selection.clear();
        self.ui.solid_viewport(cx, ids!(viewport)).reset_camera(cx, false);
        self.status(cx, "New document");
        self.document_changed(cx);
    }

    fn ask_open(&mut self, cx: &mut Cx) {
        self.status(cx, "Choose a document to open");
        self.s.asked = Some(Asked::Open);
        cx.open_select_file_dialog(
            FileDialog::new().set_title("Open a Solid document".into()).add_filter("Solid document".into(), vec!["solid".into()]),
        );
    }

    fn ask_save(&mut self, cx: &mut Cx) {
        self.status(cx, "Choose where to save the document");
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
            Some(path) => self.save_to(cx, save_path(path, false)),
            None => self.ask_save(cx),
        }
    }

    fn save_to(&mut self, cx: &mut Cx, path: PathBuf) {
        match self.s.doc.save(&path) {
            Ok(()) => {
                self.status(cx, &format!("Saved {}", path.display()));
                self.s.path = Some(path);
            }
            // The model's message already names the file: "Could not save \"...\". Why."
            Err(e) => self.status(cx, &e),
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
                let frame_bodies = self.s.doc.items().iter().any(|item| item.visible);
                self.ui.solid_viewport(cx, ids!(viewport)).reset_camera(cx, frame_bodies);
                // The bodies of the document before are gone, so the view is empty until the
                // new ones are built, and frames them when they arrive.
                self.s.bodies.clear();
                self.s.added.clear();
                self.s.submitted = None;
            }
            // The model's message already names the file: "Could not open \"...\". Why."
            Err(e) => self.status(cx, &e),
        }
        self.document_changed(cx);
    }

    // The properties panel.

    /// A field of the panel lost the focus or took Return: applies what it holds.
    fn commit_fields(&mut self, cx: &mut Cx, actions: Option<&Actions>) {
        let Some(id) = self.s.props_item else {
            return;
        };
        let mut message = None;
        for (path, field) in [
            (ids!(name), Field::Name),
            (ids!(param0), Field::Size(0)), (ids!(param1), Field::Size(1)), (ids!(param2), Field::Size(2)),
            (ids!(pos_x), Field::Position(0)), (ids!(pos_y), Field::Position(1)), (ids!(pos_z), Field::Position(2)),
            (ids!(rot_x), Field::Rotation(0)), (ids!(rot_y), Field::Rotation(1)), (ids!(rot_z), Field::Rotation(2)),
        ] {
            let Some(shown) = self.s.shown_fields.get(&path[0]) else { continue };
            let input = self.ui.text_input(cx, path);
            let exit = if let Some(actions) = actions {
                if input.changed(actions).is_some() {
                    self.s.confirm_discard = None;
                }
                if input.escaped(actions) {
                    FieldExit::Escape
                } else if let Some((text, _)) = input.returned(actions) {
                    FieldExit::Return(text)
                } else if input.key_focus_lost(actions) {
                    FieldExit::Blur(input.text())
                } else {
                    continue;
                }
            } else if input.key_focus(cx) {
                // A native close request can precede the field's focus-loss event.
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
                FieldExit::Blur(input.text())
            } else {
                continue;
            };
            if exit.focuses_view() {
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
                self.s.confirm_discard = None;
            }
            if let Some(status) = exit.finish(&mut self.s.doc, id, field, shown) {
                message = Some(status);
            }
        }
        if let Some(message) = message {
            self.s.confirm_discard = None;
            self.status(cx, &message);
            self.document_changed(cx);
        }
    }

    fn command(&mut self, cx: &mut Cx, command: Command) -> bool {
        if !self.s.command_allowed(command) {
            if let (None, Command::Discard(kind)) = (&self.s.drag, command) {
                let what = match kind {
                    Discard::New => "Click New",
                    Discard::Open => "Click Open",
                    Discard::Close => "Close",
                };
                self.status(cx, &format!("This document has unsaved changes. {what} again to discard them"));
            }
            return false;
        }
        match command {
            Command::Discard(Discard::New) => self.new_document(cx),
            Command::Discard(Discard::Open) => self.ask_open(cx),
            Command::Discard(Discard::Close) => {}
            Command::Save => self.save(cx),
            Command::SaveAs => self.ask_save(cx),
            Command::Undo => self.undo(cx),
            Command::Redo => self.redo(cx),
            Command::Add(kind) => self.add(cx, kind),
            Command::Tool(tool) => self.set_tool(cx, tool),
            Command::Duplicate => self.duplicate_selected(cx),
            Command::Delete => self.delete_selected(cx),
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
            Command::Pick(id, additive) => self.pick(cx, id, additive),
            Command::Fit => {
                self.ui.solid_viewport(cx, ids!(viewport)).fit(cx);
                self.status(cx, "Fit to view");
            }
            Command::View(view) => {
                self.ui.solid_viewport(cx, ids!(viewport)).standard_view(cx, view);
                self.status(cx, &format!("{view:?} view"));
            }
        }
        true
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.s.worker = Some(Worker::new(Box::new(MeshEngine::new()), Box::new(SignalToUI::set_ui_signal)));
        // A path on the command line: open it, or start a new document that saves there.
        let path = launch_path(std::env::args_os().skip(1));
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
        if self.s.accepts_commands() {
            self.commit_fields(cx, Some(actions));
        }

        let clicked = |ui: &WidgetRef, cx: &mut Cx, id: &[LiveId]| ui.button(cx, id).clicked(actions);

        for (id, command) in [
            (ids!(new_doc), Command::Discard(Discard::New)),
            (ids!(open_doc), Command::Discard(Discard::Open)),
            (ids!(save_doc), Command::Save),
            (ids!(save_as), Command::SaveAs),
            (ids!(undo), Command::Undo),
            (ids!(redo), Command::Redo),
            (ids!(duplicate), Command::Duplicate),
            (ids!(delete), Command::Delete),
            (ids!(view_fit), Command::Fit),
            (ids!(add_box), Command::Add(ShapeKind::Box)),
            (ids!(add_cylinder), Command::Add(ShapeKind::Cylinder)),
            (ids!(add_sphere), Command::Add(ShapeKind::Sphere)),
            (ids!(add_cone), Command::Add(ShapeKind::Cone)),
            (ids!(add_torus), Command::Add(ShapeKind::Torus)),
            (ids!(tool_select), Command::Tool(Tool::Select)),
            (ids!(tool_move), Command::Tool(Tool::Move)),
            (ids!(tool_rotate), Command::Tool(Tool::Rotate)),
            (ids!(view_front), Command::View(StandardView::Front)),
            (ids!(view_top), Command::View(StandardView::Top)),
            (ids!(view_right), Command::View(StandardView::Right)),
            (ids!(view_iso), Command::View(StandardView::Isometric)),
        ] {
            if clicked(&self.ui, cx, id) {
                self.command(cx, command);
            }
        }

        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        for action in viewport.actions(actions) {
            match action {
                ViewportAction::Pick { id, additive } => { self.command(cx, Command::Pick(id, additive)); }
                ViewportAction::DragBegin => self.s.drag_begin(),
                ViewportAction::MoveBy { delta } => self.drag_move(cx, delta),
                ViewportAction::RotateBy { axis, degrees } => self.drag_rotate(cx, axis, degrees),
                ViewportAction::DragEnd => self.drag_end(cx),
                ViewportAction::Navigated(message) => {
                    self.s.confirm_discard = None;
                    self.status(cx, message);
                }
                ViewportAction::None => {}
            }
        }

        if !self.s.accepts_commands() {
            return;
        }

        // The object list: a click on a name selects, the box shows or hides.
        let object_list = self.ui.object_list(cx, ids!(object_list));
        let list = object_list.portal_list(cx, ids!(list));
        for (index, row) in list.items_with_actions(actions) {
            let Some(id) = object_list.row_id(index) else {
                continue;
            };
            if let Some(modifiers) = row.button(cx, ids!(name)).clicked_modifiers(actions) {
                self.command(cx, Command::Pick(Some(id), modifiers.shift));
            }
            if let Some(visible) = row.check_box(cx, ids!(shown)).changed(actions) {
                self.command(cx, Command::Visibility(id, visible));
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
            self.s.confirm_discard = None;
            let asked = self.s.asked.take();
            match (answer, asked) {
                (FileDialogAction::FileSelected { paths, .. }, Some(Asked::Open)) => {
                    if let Some(path) = paths.first() {
                        self.open_from(cx, path.clone());
                    }
                }
                (FileDialogAction::FileCancelled { .. }, Some(Asked::Open)) => self.status(cx, "Open cancelled"),
                (FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Save)) => self.status(cx, "Save cancelled"),
                (FileDialogAction::SaveFileSelected { path, .. }, Some(Asked::Save)) => self.save_to(cx, save_path(path.clone(), true)),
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
        if let Event::KeyDown(key) = event {
            if let Some(cmd) = shortcut(key.key_code, key.modifiers, cx.key_focus_takes_text()) {
                self.command(cx, cmd);
                return;
            }
        }
        if let Event::WindowCloseRequested(request) = event {
            if self.ui.window(cx, ids!(main_window)).window_id() == Some(request.window_id) {
                if self.s.accepts_commands() && cx.key_focus_takes_text() {
                    self.commit_fields(cx, None);
                }
                if !self.command(cx, Command::Discard(Discard::Close)) {
                    request.accept_close.set(false);
                }
            }
        }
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

    #[test]
    fn a_dirty_close_requires_two_requests() {
        let mut pending = None;
        assert!(!may_discard(&mut pending, Some(Discard::Close), true));
        assert!(may_discard(&mut pending, Some(Discard::Close), true));
        assert!(pending.is_none());
        assert!(may_discard(&mut pending, Some(Discard::Close), false));
    }

    #[test]
    fn only_a_dialog_name_without_an_extension_gets_a_suffix() {
        let path = PathBuf::from("bracket");
        assert_eq!(save_path(path.clone(), false), path);
        assert_eq!(save_path(path.clone(), true), PathBuf::from("bracket.solid"));
        let path = PathBuf::from("bracket.part");
        assert_eq!(save_path(path.clone(), true), path);
    }

    #[test]
    fn only_the_immediately_repeated_discard_is_confirmed() {
        let mut pending = None;
        for cmd in [Discard::New, Discard::Open, Discard::Close] {
            assert!(!may_discard(&mut pending, Some(cmd), true));
        }
        assert!(may_discard(&mut pending, None, true)); // Another command, even if it fails.
        assert!(!may_discard(&mut pending, Some(Discard::Close), true));
        assert!(may_discard(&mut pending, Some(Discard::Close), true));
    }

    #[test]
    fn leaving_a_rounded_field_alone_preserves_the_typed_precision_and_history() {
        let mut doc = Document::new();
        let id = doc.add(ShapeKind::Cylinder);
        commit_field(&mut doc, id, Field::Size(0), "15", "12.34567").unwrap();
        let stored = doc.item(id).unwrap().shape.params()[0].1;
        let revision = doc.revision();
        assert_eq!(stored, 12.34567);
        let shown = show_number(stored);
        assert!(commit_field(&mut doc, id, Field::Size(0), &shown, &shown).is_none());
        let mut reopened = Document::from_json(&doc.to_json()).unwrap();
        assert!(commit_field(&mut reopened, id, Field::Size(0), &shown, &shown).is_none());
        assert!(!reopened.is_modified());
        assert!(!reopened.can_undo());
        assert_eq!(doc.revision(), revision);
        assert!(doc.undo());
        assert_eq!(doc.item(id).unwrap().shape.params()[0].1, 15.0);
    }

    #[test]
    fn document_commands_wait_until_the_drag_group_is_released() {
        let mut s = State::default();
        s.doc.add(ShapeKind::Box);
        assert!(s.command_allowed(Command::Undo));
        s.drag_begin();
        for cmd in [
            Command::Undo, Command::Redo, Command::Delete, Command::Duplicate, Command::SelectAll,
            Command::Pick(None, false), Command::Tool(Tool::Rotate), Command::Discard(Discard::New),
            Command::Discard(Discard::Open), Command::Discard(Discard::Close), Command::Save, Command::SaveAs,
        ] {
            assert!(!s.command_allowed(cmd), "{cmd:?} during drag");
        }
        assert!(s.confirm_discard.is_none());
        s.doc.end_group();
        s.drag = None;
        assert!(s.command_allowed(Command::Undo));
    }

    #[test]
    fn a_reused_body_id_cannot_accept_an_older_jobs_result() {
        let s = State { job_revision: 7, ..State::default() };
        let finished = |revision| solid_engine::Built { revision, bodies: vec![(1, Err(solid_engine::BuildError { message: "bad body".into() }))] };
        assert!(s.current_result(finished(6)).is_none());
        assert_eq!(s.current_result(finished(7)).unwrap().bodies[0].0, 1);
    }

    #[test]
    fn hiding_a_selected_body_excludes_it_from_the_selection_and_select_all() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Sphere);
        s.select_all();
        assert_eq!(s.selection, [a, b]);
        s.doc.set_visible(a, false);
        s.retain_visible_selection();
        assert_eq!(s.selection, [b]);
        s.select_all();
        assert_eq!(s.selection, [b]);
    }

    #[test]
    fn shortcuts_belong_to_the_document_only_outside_a_text_field() {
        let mods = KeyModifiers { logo: true, ..Default::default() };
        assert!(matches!(shortcut(KeyCode::KeyZ, mods, false), Some(Command::Undo)));
        assert!(shortcut(KeyCode::KeyZ, mods, true).is_none());
        assert!(shortcut(KeyCode::Escape, mods, true).is_none());
    }

    #[test]
    fn returning_a_turn_to_its_start_preserves_the_exact_placement_and_redo() {
        let mut s = State::default();
        let id = s.doc.add(ShapeKind::Box);
        s.doc.set_rotation(id, [0.0, 0.0, 360.0]);
        s.doc.rename(id, "Next");
        s.doc.undo();
        let item = s.doc.item(id).unwrap().clone();
        s.drag = Some(vec![DragStart { id, position: item.position, rotation: item.rotation }]);
        s.doc.begin_group();
        s.rotate_drag(0, 35.0);
        s.rotate_drag(0, 0.0);
        s.doc.end_group();
        assert_eq!(s.doc.item(id), Some(&item));
        assert!(s.doc.redo());
        assert_eq!(s.doc.item(id).unwrap().name, "Next");
    }

    #[test]
    fn a_non_unicode_launch_path_keeps_its_original_bytes() {
        #[cfg(unix)]
        {
            use std::{ffi::OsString, os::unix::ffi::OsStringExt};
            let path = OsString::from_vec(b"bracket-\xff".to_vec());
            assert_eq!(launch_path([OsString::from("--remote"), path.clone()].into_iter()), Some(PathBuf::from(path)));
        }
    }

    #[test]
    fn property_edits_report_the_name_or_value_and_its_units() {
        let mut doc = Document::new();
        let id = doc.add(ShapeKind::Cylinder);
        for (field, text, message) in [
            (Field::Name, "Pin", "Renamed to Pin"),
            (Field::Size(0), "22,5", "Radius 22.5 mm"),
            (Field::Position(1), "-3", "Position Y -3 mm"),
            (Field::Rotation(2), "90", "Rotation Z 90 degrees"),
        ] {
            assert_eq!(apply_field(&mut doc, id, field, text), message);
        }
    }

    #[test]
    fn a_failed_save_disarms_new_and_preserves_the_active_document() {
        let mut s = State::default();
        let id = s.doc.add(ShapeKind::Box);
        let new = Command::Discard(Discard::New);
        assert!(!s.command_allowed(new));
        assert!(s.command_allowed(Command::Save));
        // An empty path has no file name, so this failure is independent of filesystem permissions.
        s.path = Some(PathBuf::new());
        assert!(s.doc.save(s.path.as_ref().unwrap()).is_err());
        assert!(s.doc.is_modified());
        assert!(s.doc.item(id).is_some());
        assert!(!s.command_allowed(new));
    }

    #[test]
    fn only_drawn_selected_bodies_turn_about_the_drawn_pivot() {
        use solid_engine::Engine;
        let mut s = State::default();
        let visible = s.doc.add(ShapeKind::Box);
        let hidden = s.doc.add(ShapeKind::Box);
        let unbuilt = s.doc.add(ShapeKind::Sphere);
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&s.doc.item(visible).unwrap().shape.to_solid()).unwrap();
        for id in [visible, hidden] {
            s.bodies.insert(id, BuiltBody { view: Arc::new(view_mesh(&mesh)), mesh: mesh.clone() });
        }
        s.selection = vec![visible, hidden, unbuilt];
        s.doc.set_visible(hidden, false);
        let originals = s.doc.items().to_vec();
        s.drag_begin();
        s.rotate_drag(1, 180.0);
        s.doc.end_group();
        assert_eq!(s.doc.item(visible).unwrap().position, originals[0].position);
        assert_ne!(s.doc.item(visible).unwrap().rotation, originals[0].rotation);
        assert_eq!(s.doc.items()[1..], originals[1..]);
    }

    #[test]
    fn return_commits_and_escape_restores_the_field_before_focus_goes_to_the_view() {
        let mut doc = Document::new();
        let id = doc.add(ShapeKind::Cylinder);
        let submit = FieldExit::Return("22.54321".into());
        assert!(submit.focuses_view());
        submit.finish(&mut doc, id, Field::Size(0), "15");
        assert_eq!(doc.item(id).unwrap().shape.params()[0].1, 22.54321);
        let revision = doc.revision();
        let shown = show_number(22.54321);
        assert!(FieldExit::Escape.focuses_view());
        assert_eq!(FieldExit::Escape.finish(&mut doc, id, Field::Size(0), &shown).as_deref(), Some("Edit cancelled"));
        let blur = FieldExit::Blur(shown.clone());
        assert!(!blur.focuses_view());
        assert!(blur.finish(&mut doc, id, Field::Size(0), &shown).is_none());
        assert_eq!(doc.revision(), revision);
    }

    #[test]
    fn selection_colour_and_visibility_report_the_object_affected() {
        let mut s = State::default();
        let id = s.doc.add(ShapeKind::Sphere);
        s.select_all();
        assert_eq!(s.selection_status(), "Selected Sphere 1");
        assert_eq!(s.set_colour(id, [0, 16, 255]), "Recoloured Sphere 1 to #0010FF");
        assert_eq!(s.doc.item(id).unwrap().color, [0, 16, 255]);
        assert_eq!(s.set_visible(id, false), "Hidden Sphere 1");
        assert_eq!(s.selection_status(), "Nothing selected");
        assert_eq!(s.set_visible(id, true), "Shown Sphere 1");
    }
}
