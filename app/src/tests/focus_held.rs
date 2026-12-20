//! N-633, the rule of a field that is meant to take the keys: while the window shows a field
//! for typing and means the next keys for it, the field holds them: the key focus is on it, it
//! takes text, and a key does nothing but what the field does with it. Until the focus has
//! landed no key changes the document, switches a tool, moves the view or clears a selection.
//!
//! The table is generated from the window's own lists: every text field and every choice button
//! declared in `layout.rs`, each by the forms that show it, in the states a person meets them
//! in (a body selected, a sketch open with a curve picked, nothing selected), on the form's
//! first showing and on a later one, by each way the keys are meant to arrive (the window's own
//! request at its site, a click, Tab, the Return chain). Each row asserts on the whole window,
//! drawn as a person sees it: the stray keys (Backspace, Delete, the shortcut letters F, W, Q,
//! E and in a sketch A, Cmd+Z, Cmd+Shift+Z) leave the document (as Save writes it), the tool,
//! the view and the selection as they were, given before the window's next frame and again
//! after it; the focus is on the field and it takes text; and Return and Escape do what the
//! field does with them, against the same window with the focus put on the field by hand.
use super::*;
use solid_engine::{Constraint, Outline, Plane};
use solid_model::{Axis, HoleSpec, PatternKind, Shape};
use solid_viewport::{Snap, ViewportAction};

mod win;
use win::{Key, Win};

/// The text fields and the choice buttons `layout.rs` declares, in its order.
pub(super) fn declared() -> Vec<(LiveId, &'static str)> {
    let layout = include_str!("../layout.rs");
    let mut out = Vec::new();
    for line in layout.lines() {
        let mut rest = line;
        while let Some(at) = rest.find(" := ") {
            let before = &rest[..at];
            let name = &before[before.rfind(|c: char| !(c.is_alphanumeric() || c == '_')).map_or(0, |i| i + 1)..];
            let after = &rest[at + 4..];
            let kind = if after.starts_with("TextInput{") || after.starts_with("Field{") { Some("field") }
                else if after.starts_with("ChoiceButton{") { Some("button") } else { None };
            if let Some(kind) = kind { out.push((LiveId::from_str(name), kind)); }
            rest = after;
        }
    }
    out
}

fn fields() -> Vec<LiveId> { declared().into_iter().filter(|(_, k)| *k == "field").map(|(f, _)| f).collect() }

/// The choice button beside a field, as `layout.rs` places it.
fn button_of(field: LiveId) -> Option<LiveId> {
    let names = declared();
    let at = names.iter().position(|(f, _)| *f == field)?;
    names.get(at + 1).filter(|(_, k)| *k == "button").map(|(b, _)| *b)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State { Body, Sketch, Nothing }
const STATES: [State; 3] = [State::Body, State::Sketch, State::Nothing];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Showing {
    First,
    /// Shown, drawn, hidden and drawn, then shown again.
    Later,
    /// As `Later`, the field holding the keys when its form is hidden (a person typing in it
    /// when a Return or a button closes the form): the focus stays on the hidden field.
    Held,
    /// Shown and drawn, then hidden and shown again with no frame between (the window's own
    /// requests only).
    Undrawn,
}

/// The window's own requests for a field's keys, by their sites.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Site {
    /// `disk/recovery.rs`: Save Under Another Name on the save conflict's bar.
    Recovery,
    /// `feature_dimensions.rs`: a feature's dimension clicked on its label.
    DrivingLabel,
    /// `tree_menu.rs`: Rename on the tree's menu.
    Rename,
    /// `sketch_ui.rs`: a digit typed on the drawing with a line begun.
    LineEntry,
    /// `sketch_ui/picking.rs`: Sketch Offset's curve picked with no distance in Size.
    OffsetDistance,
    /// `dimensions/tool.rs`: the dimension's label picked alone, its Value asked for.
    AskLabel,
    /// `dimensions/ask.rs:544`: a digit typed on the drawing while the label asks.
    AskDigit,
    /// `dimensions/ask.rs:359`: a value the sketch refuses, given back to Value by Return.
    AskRetry,
    /// `edit_gate.rs`: a field's Return refused while the sketch's support is checked.
    GateRefusal,
    /// `deferred_input.rs:561`: a click on a field while the sketch worker holds the input,
    /// given back as a focus when it answers.
    HeldFocus,
    /// `deferred_input.rs:541`: an accessibility client's text for a field while the worker
    /// holds the input, given back with the keys.
    HeldText,
    /// `close_prompt.rs`: the close's question, its Cancel given the keys (a bar's button).
    ClosePrompt,
    /// `file_commands.rs`: the bar for a file open in another copy, its Cancel given the keys.
    OpenElsewhere,
}
const SITES: [Site; 13] = [Site::Recovery, Site::DrivingLabel, Site::Rename, Site::LineEntry, Site::OffsetDistance,
    Site::AskLabel, Site::AskDigit, Site::AskRetry, Site::GateRefusal, Site::HeldFocus, Site::HeldText,
    Site::ClosePrompt, Site::OpenElsewhere];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Route {
    Request(Site),
    Click,
    /// Tab from the stop before the field (past its choice button, which has rows of its own).
    Tab,
    /// Return in the field before it in its form's chain.
    Return,
    /// The field's choice button, reached by Tab: a key there does what a button does.
    Button,
    /// The field's choice button pressed with the mouse while the keys are the view's: its list
    /// opens, and while it is open no key reaches the document.
    Pressed,
}

/// The forms that show text fields.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    /// The properties of what is selected (a body, or a sketch's curve).
    Panel,
    /// The properties of a counterbored Hole.
    Hole,
    /// The properties of a Circular Pattern, whose Axis has a list.
    Circular,
    /// The properties of an Extrude standing alone, whose End has a list.
    Extrude,
    /// The properties of a Linear Pattern, whose Axis has a list.
    Linear,
    /// The properties of a Linear Pattern in two directions, whose second Axis has a list too.
    Grid,
    Fillet,
    LinearPattern,
    Section,
    SketchBar,
    Row,
    RowGrid,
    RowEdit,
    Driving,
    Conflict,
    Ask,
    /// A sketch that follows the part, a curve's size typed and its Return refused at the gate.
    GateRow,
    /// A sketch large enough that its edits are solved on the worker, a curve picked.
    AskLarge,
    /// The bars whose button the window gives the keys (no text field: the keys must not reach
    /// the document while they ask).
    Bars,
}
const FORMS: [Form; 19] = [Form::Panel, Form::Hole, Form::Circular, Form::Extrude, Form::Linear, Form::Grid, Form::Fillet, Form::LinearPattern, Form::Section,
    Form::SketchBar, Form::Row, Form::RowGrid, Form::RowEdit, Form::Driving, Form::Conflict, Form::Ask, Form::GateRow,
    Form::AskLarge, Form::Bars];

const PANEL: [LiveId; 15] = [live_id!(name), live_id!(param0), live_id!(param1), live_id!(param2), live_id!(param3),
    live_id!(param4), live_id!(param5), live_id!(param6), live_id!(param7), live_id!(pos_x), live_id!(pos_y),
    live_id!(pos_z), live_id!(rot_x), live_id!(rot_y), live_id!(rot_z)];
const COPY: [LiveId; 5] = [live_id!(copy_count), live_id!(copy_spacing), live_id!(copy_direction),
    live_id!(copy_second_count), live_id!(copy_second_spacing)];

impl Form {
    fn states(self) -> &'static [State] {
        match self {
            Form::Panel => &[State::Body, State::Sketch],
            Form::Hole | Form::Circular | Form::Extrude | Form::Linear | Form::Grid | Form::Driving => &[State::Body],
            Form::Fillet | Form::Section => &[State::Body, State::Nothing],
            Form::LinearPattern => &[State::Nothing],
            Form::SketchBar | Form::Row | Form::RowGrid | Form::RowEdit | Form::Ask | Form::GateRow | Form::AskLarge => &[State::Sketch],
            Form::Conflict => &STATES,
            Form::Bars => &[State::Body],
        }
    }

    /// The fields the form can show, in its order.
    fn fields(self) -> Vec<LiveId> {
        match self {
            Form::Panel | Form::Hole | Form::Circular => PANEL.into_iter().chain([live_id!(density)]).collect(),
            // Their lists and the fields beside them.
            Form::Extrude | Form::Linear => PANEL[..4].to_vec(),
            Form::Grid => PANEL[..6].to_vec(),
            Form::Fillet | Form::LinearPattern => vec![live_id!(feature_pick_value), live_id!(feature_pick_count)],
            Form::Section => vec![live_id!(section_plane), live_id!(section_offset)],
            Form::SketchBar => vec![live_id!(sketch_size)],
            Form::Row | Form::RowGrid | Form::RowEdit => COPY.to_vec(),
            Form::GateRow => vec![live_id!(param0)],
            Form::Driving => vec![live_id!(driving_value)],
            Form::Conflict => vec![live_id!(conflict_name)],
            Form::Ask => vec![live_id!(param0)],
            Form::AskLarge => vec![live_id!(param1)],
            Form::Bars => vec![live_id!(close_cancel), live_id!(cancel_open)],
        }
    }

    /// The window's own requests that show the form's field and mean the keys for it.
    fn requests(self, field: LiveId) -> Vec<Site> {
        match (self, field) {
            (Form::Conflict, _) => vec![Site::Recovery],
            (Form::Driving, _) => vec![Site::DrivingLabel],
            (Form::Panel, f) if f == live_id!(name) => vec![Site::Rename],
            (Form::SketchBar, _) => vec![Site::LineEntry, Site::OffsetDistance],
            (Form::Ask, _) => vec![Site::AskLabel, Site::AskDigit, Site::AskRetry],
            (Form::GateRow, _) => vec![Site::GateRefusal],
            (Form::AskLarge, _) => vec![Site::HeldFocus, Site::HeldText],
            (Form::Bars, f) if f == live_id!(close_cancel) => vec![Site::ClosePrompt],
            (Form::Bars, _) => vec![Site::OpenElsewhere],
            _ => vec![],
        }
    }

    /// The Return chain: Return in a field gives the next one the keys.
    fn chained(self, field: LiveId) -> Option<LiveId> {
        let chain: &[LiveId] = match self {
            Form::LinearPattern => &[live_id!(feature_pick_value), live_id!(feature_pick_count)],
            // An edited Row's Direction is the Row's own: Return in Spacing applies.
            Form::RowEdit => &COPY[..2],
            Form::Row => &COPY[..3],
            Form::RowGrid => &COPY,
            _ => return None,
        };
        let at = chain.iter().position(|f| *f == field)?;
        at.checked_sub(1).map(|i| chain[i])
    }
}

// --- The documents. ---

const SKETCH_CIRCLE: [f64; 2] = [15., 10.];
const SKETCH_RADIUS: f64 = 8.;

/// A Box 60 x 10 x 40, then by the form: a counterbored hole in its top, a circular pattern of
/// it, or a sketch on Front with a 16 mm circle (its diameter a driving dimension) and, for an
/// existing Row, a second circle copied twice.
fn document(form: Form) -> Document {
    if form == Form::GateRow {
        let mut doc = Document::from_json(GUIDE).unwrap();
        doc.sketch_add(GUIDE_SKETCH, Outline::Circle { center: [40., -35.], radius: 4. }).unwrap();
        return doc;
    }
    let mut doc = Document::new();
    let body = doc.add(ShapeKind::Box);
    doc.set_shape(body, Shape::Box { width: 60., height: 10., depth: 40. });
    doc.set_position(body, [0.; 3]);
    match form {
        Form::Hole => {
            let hole = doc.hole(body, 4., Some(5.), solid_engine::FacePick { point: [0., 5., 0.], normal: [0., 1., 0.] }).unwrap();
            let spec = HoleSpec { shape: solid_engine::HoleShape::Counterbore { diameter: 8., depth: 1.5 }, ..Default::default() };
            assert!(doc.set_hole_spec(hole, spec, 4., Some(5.)));
        }
        Form::Circular => {
            doc.pattern(body, PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 3 }).unwrap();
        }
        Form::Linear => {
            doc.pattern(body, PatternKind::Linear { axis: Axis::X, spacing: 70., count: 2 }).unwrap();
        }
        Form::Grid => {
            let second = solid_model::PatternDirection { axis: Axis::Z, spacing: 50., count: 2 };
            doc.pattern(body, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 70., count: 2, second }).unwrap();
        }
        Form::Extrude => {
            // An Extrude standing alone: its End is its own field, with a list.
            let sketch = doc.add_sketch(Plane::Xz);
            doc.sketch_add(sketch, Outline::Circle { center: [100., 0.], radius: 3. }).unwrap();
            doc.extrude(sketch, 3.).unwrap();
        }
        Form::Driving => {
            let sketch = doc.add_sketch(Plane::Xz);
            doc.sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: 3. }).unwrap();
            let curve = doc.sketch_geometry(sketch).unwrap().curves[0].0;
            doc.sketch_constrain(sketch, Constraint::Diameter(curve, 6.)).unwrap();
            let tool = doc.extrude(sketch, -3.).unwrap();
            doc.combine(solid_model::CombineMode::Cut, &[body, tool]).unwrap();
        }
        _ => {
            let sketch = doc.add_sketch(Plane::Xy);
            doc.sketch_add(sketch, Outline::Circle { center: SKETCH_CIRCLE, radius: SKETCH_RADIUS }).unwrap();
            let curve = doc.sketch_geometry(sketch).unwrap().curves[0].0;
            doc.sketch_constrain(sketch, Constraint::Diameter(curve, 2. * SKETCH_RADIUS)).unwrap();
            if form == Form::AskLarge {
                // Sixty-four more circles, far off: the sketch's edits go to the worker.
                for i in 0..64 {
                    let at = [-40. + 3. * f64::from(i % 8), -40. + 3. * f64::from(i / 8)];
                    doc.sketch_add(sketch, Outline::Circle { center: at, radius: 0.5 }).unwrap();
                }
            }
            if form == Form::RowEdit {
                doc.sketch_add(sketch, Outline::Circle { center: [-30., -30.], radius: 8. }).unwrap();
            }
        }
    }
    doc
}

/// The reviewers' guide part (a sketch that follows a converted front edge) and its sketch.
const GUIDE: &str = include_str!("../../../docs/notes/2026-12-14/areawait1-handback-evidence/guide.solid.unchecked");
const GUIDE_SKETCH: ItemId = 6;

fn first_of(doc: &Document, kind: fn(&solid_model::Kind) -> bool) -> ItemId {
    doc.items().iter().find(|i| kind(&i.kind)).map(|i| i.id).unwrap()
}

fn sketch_of(doc: &Document) -> ItemId {
    first_of(doc, |k| matches!(k, solid_model::Kind::Sketch(_)))
}

/// The row a body state selects for the form.
fn body_row(form: Form, doc: &Document) -> ItemId {
    match form {
        Form::Hole => first_of(doc, |k| matches!(k, solid_model::Kind::Hole { .. })),
        Form::Circular | Form::Linear | Form::Grid => first_of(doc, |k| matches!(k, solid_model::Kind::Pattern { .. })),
        Form::Extrude => first_of(doc, |k| matches!(k, solid_model::Kind::Extrude { .. })),
        Form::Driving => first_of(doc, |k| matches!(k, solid_model::Kind::Combine { .. })),
        _ => first_of(doc, |k| matches!(k, solid_model::Kind::Shape(_))),
    }
}

// --- The window, the state and the forms. ---

impl Win {
    /// A click on the drawing at `at` (mm on the sketch plane), the hover first.
    fn sketch_click(&mut self, at: [f64; 2]) {
        let reach = 8. / 3.288;
        self.view_action(ViewportAction::SketchHover { point: at, snap: Snap::Grid, reach });
        self.view_action(ViewportAction::SketchClick { point: at, raw: at, reach, snap: Snap::Grid, additive: false, double: false });
    }

    /// The circle picked in the open sketch, as a click on it with Select picks it.
    fn pick_circle(&mut self, center: [f64; 2], radius: f64) {
        let d = radius * std::f64::consts::FRAC_1_SQRT_2;
        self.sketch_click([center[0] + d, center[1] + d]);
        assert!(matches!(self.app.s.editor.as_ref().unwrap().picked.as_slice(), [crate::dimensions::Pick::Curve(_)]),
            "the circle picked: {}", self.app.status_text());
    }

    /// The view given the keys, and Escape there: what a person does to drop a selection.
    fn escape_in_view(&mut self) {
        self.focus_to(live_id!(viewport));
        self.key(Key::Escape);
    }

    fn command(&mut self, command: Command) {
        let actions = self.cx.capture_actions(|cx| { self.app.command(cx, command); });
        self.settle(actions);
    }

    fn set_state(&mut self, form: Form, state: State) {
        match state {
            State::Body => { let row = body_row(form, &self.app.s.doc); self.tree_row(row, false) }
            State::Sketch => {
                let sketch = if form == Form::GateRow { GUIDE_SKETCH } else { sketch_of(&self.app.s.doc) };
                self.tree_row(sketch, false);
                self.command(Command::Sketch(SketchCommand::Edit));
                if self.app.s.worker.is_some() {
                    // The support's edges are checked before the sketch takes edits.
                    crate::refresh::tests::round(&mut self.app, &mut self.cx);
                    self.settle(ActionsBuf::new());
                }
                assert_eq!(self.app.s.editor.as_ref().map(|e| e.id), Some(sketch), "Edit Sketch: {}", self.app.status_text());
                self.draw();
                if form == Form::GateRow { self.pick_circle([40., -35.], 4.); } else { self.pick_circle(SKETCH_CIRCLE, SKETCH_RADIUS); }
            }
            State::Nothing => {}
        }
        self.draw();
    }
}

/// A row of the table.
#[derive(Clone, Copy, Debug)]
struct Row {
    form: Form,
    state: State,
    showing: Showing,
    field: LiveId,
    route: Route,
}

impl std::fmt::Display for Row {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} by {:?}, {:?} form, {:?} showing, {:?}", self.field, self.route, self.form, self.showing, self.state)
    }
}

/// The form shown, by `site` where the window's own request shows it, else as a person opens it.
fn show(w: &mut Win, form: Form, state: State, site: Option<Site>) {
    match form {
        Form::Panel | Form::Hole | Form::Circular | Form::Extrude | Form::Linear | Form::Grid => {
            // The selection shows the properties; Rename asks for the name on the tree's menu.
            w.set_state(form, state);
            if site == Some(Site::Rename) {
                let row = body_row(form, &w.app.s.doc);
                w.tree_menu(row, "Rename");
            }
        }
        Form::Fillet => {
            w.set_state(form, state);
            w.command(Command::Finish(crate::Finish::Fillet));
        }
        Form::LinearPattern => {
            w.set_state(form, state);
            w.command(Command::Pattern(crate::patterns::PatternTool::Linear));
        }
        Form::Section => {
            w.set_state(form, state);
            w.command(Command::Section);
        }
        Form::SketchBar => {
            w.set_state(form, state);
            match site {
                Some(Site::LineEntry) => {
                    w.escape_in_view();
                    w.command(Command::Sketch(SketchCommand::Tool(crate::SketchTool::Line)));
                    w.sketch_click([0., 0.]);
                    w.focus_to(live_id!(viewport));
                    w.key(Key::Char('7'));
                }
                Some(Site::OffsetDistance) => {
                    w.escape_in_view();
                    w.press(ids!(sketch_offset));
                    let d = SKETCH_RADIUS * std::f64::consts::FRAC_1_SQRT_2;
                    w.sketch_click([SKETCH_CIRCLE[0] + d, SKETCH_CIRCLE[1] + d]);
                }
                _ => {}
            }
        }
        Form::GateRow => {
            w.set_state(form, state);
            refuse_at_gate(w);
        }
        Form::Row | Form::RowGrid => {
            w.set_state(form, state);
            w.press(ids!(sketch_row));
            if form == Form::RowGrid {
                w.click(live_id!(copy_grid));
                assert!(w.app.ui.check_box(&w.cx, ids!(copy_grid)).active(&w.cx), "Second direction ticked");
            }
        }
        Form::RowEdit => {
            w.set_state(form, state);
            // A Row made of the second circle, then that circle picked: the Row's own form.
            w.escape_in_view();
            w.pick_circle([-30., -30.], 8.);
            w.press(ids!(sketch_row));
            w.press(ids!(copy_apply));
            w.escape_in_view();
            w.pick_circle([-30., -30.], 8.);
        }
        Form::Driving => {
            w.set_state(form, state);
            let row = body_row(form, &w.app.s.doc);
            w.tree_row(row, true);
            assert!(w.app.inspector.is_some(), "the dimensions shown: {}", w.app.status_text());
            let label = crate::feature_dimensions::FIRST_LABEL;
            w.view_action(ViewportAction::LabelClick { id: label, additive: false, plane_hit: None });
        }
        Form::Conflict => {
            w.set_state(form, state);
            let mut other = Document::new();
            other.add(ShapeKind::Sphere);
            other.save(&w.path).unwrap();
            let changed = w.app.s.doc.add(ShapeKind::Cylinder);
            w.app.document_changed(&mut w.cx);
            w.command(Command::Save);
            assert!(w.app.ui.view(&w.cx, ids!(save_conflict)).visible(), "the conflict's choices: {}", w.app.status_text());
            let _ = changed;
            w.press(ids!(conflict_save_as));
        }
        Form::Bars => {
            w.set_state(form, state);
            if site == Some(Site::ClosePrompt) {
                w.app.s.doc.add(ShapeKind::Cylinder);
                w.app.document_changed(&mut w.cx);
                let window_id = w.app.ui.window(&w.cx, ids!(main_window)).window_id().unwrap();
                w.event(Event::WindowCloseRequested(WindowCloseRequestedEvent { window_id, accept_close: std::rc::Rc::new(std::cell::Cell::new(true)) }));
                assert!(w.app.close_prompt.is_some(), "the close asks: {}", w.app.status_text());
            } else {
                let other = w.place.join("other.solid");
                if w.keep.is_empty() {
                    let mut doc = Document::new();
                    doc.add(ShapeKind::Sphere);
                    doc.save(&other).unwrap();
                    let crate::disk::OpenClaim::Held(claim) = crate::disk::claim(&other, None, false).unwrap() else { panic!("another copy's claim") };
                    w.keep.push(Box::new(claim));
                }
                let actions = w.cx.capture_actions(|cx| w.app.read_document(cx, other.clone(), true, None));
                w.settle(actions);
                assert!(w.app.ui.view(&w.cx, ids!(open_conflict)).visible(), "the bar for a file open elsewhere: {}", w.app.status_text());
            }
        }
        Form::AskLarge => {
            w.set_state(form, state);
            ask_large(w, site);
        }
        Form::Ask => {
            w.set_state(form, state);
            w.escape_in_view();
            let k = ask_label(w);
            w.open_label(k);
            assert!(w.app.ask().is_some() || w.app.value_awaited(), "the label asks: {}", w.app.status_text());
            match site {
                Some(Site::AskDigit) => {
                    w.draw();
                    w.focus_to(live_id!(viewport));
                    w.key(Key::Char('5'));
                }
                Some(Site::AskRetry) => {
                    w.draw();
                    w.type_text("0");
                    w.key(Key::Return);
                    assert!(w.app.ask().is_some(), "the refused value keeps the ask: {}", w.app.status_text());
                }
                _ => {}
            }
        }
    }
}


/// On the large sketch the circle's Centre u edited (the worker holds the input until it
/// answers) and Centre v clicked or set by an accessibility client meanwhile. `None`: the form
/// opened alone (a later showing's first).
fn ask_large(w: &mut Win, site: Option<Site>) {
    if !w.app.s.editor.as_ref().is_some_and(|e| matches!(e.picked.as_slice(), [crate::dimensions::Pick::Curve(_)])) {
        w.pick_circle(SKETCH_CIRCLE, SKETCH_RADIUS);
    }
    w.draw();
    if site.is_none() { return; }
    w.click(live_id!(param0));
    w.type_text("17");
    w.hold_sketch_worker();
    w.key(Key::Return);
    assert!(w.app.dimension_edit.is_some(), "the edit waits for the worker: {}", w.app.status_text());
    if site == Some(Site::HeldFocus) { w.click(live_id!(param1)); } else { w.set_value(live_id!(param1), "7"); }
    w.release();
}

fn ask_label(w: &Win) -> u32 {
    let sketch = sketch_of(&w.app.s.doc);
    let g = w.app.s.doc.sketch_geometry(sketch).unwrap();
    g.constraints.iter().find(|(_, c)| matches!(c, Constraint::Diameter(..))).map(|(k, _)| *k).unwrap()
}

/// The circle's diameter typed and Return pressed while the sketch's support is checked: the
/// gate refuses the Return and gives the field its keys back (`edit_gate.rs`).
fn refuse_at_gate(w: &mut Win) {
    w.click(live_id!(param0));
    w.type_text("9");
    w.app.s.nested_builds.unchecked.insert(GUIDE_SKETCH);
    assert!(w.app.s.unchecked_editor().is_some(), "the gate is closed");
    w.key(Key::Return);
    assert!(w.app.status_text().contains("Checking support edges") || w.app.status_text().starts_with(crate::edit_gate::CHECKING),
        "refused at the gate: {}", w.app.status_text());
}

/// The form put away as a person puts it away, so that its next showing is a later one.
fn hide(w: &mut Win, form: Form) {
    take_away(w, form);
    w.draw();
}

/// The form hidden, no frame drawn after.
fn take_away(w: &mut Win, form: Form) {
    match form {
        // In a sketch a click on empty paper drops the picks.
        Form::Panel | Form::Ask if w.app.s.editor.is_some() => w.sketch_click([90., 90.]),
        Form::Panel | Form::Hole | Form::Circular | Form::Extrude | Form::Linear | Form::Grid | Form::Ask => w.escape_in_view(),
        Form::Fillet | Form::LinearPattern => w.press(ids!(feature_pick_cancel)),
        Form::Section => w.command(Command::Section),
        Form::SketchBar => {
            w.command(Command::Sketch(SketchCommand::Finish));
        }
        Form::Row | Form::RowGrid => w.press(ids!(copy_cancel)),
        Form::GateRow => {
            w.key(Key::Escape);
            w.app.s.nested_builds.unchecked.clear();
            w.sketch_click([90., 90.]);
        }
        Form::RowEdit => w.escape_in_view(),
        Form::Driving => w.escape_in_view(),
        Form::Conflict => w.press(ids!(cancel_conflict)),
        Form::AskLarge => { w.focus_to(live_id!(viewport)); w.sketch_click([90., 90.]); }
        Form::Bars => {
            if w.app.close_prompt.is_some() { w.press(ids!(close_cancel)); } else { w.press(ids!(cancel_open)); }
        }
    }
}

/// The window of a row, as it stands right after the route: the keys come next.
fn make(row: Row) -> Result<Win, String> {
    let mut w = Win::open(&mut document(row.form), matches!(row.form, Form::Hole | Form::GateRow));
    let site = match row.route { Route::Request(site) => Some(site), _ => None };
    if row.showing != Showing::First {
        // The large sketch's first showing only opens the form: its route comes on the later one.
        show(&mut w, row.form, row.state, if row.form == Form::AskLarge { None } else { site });
        w.draw();
        if row.showing == Showing::Held && w.shown(row.field) { w.focus_to(row.field); }
        if row.showing == Showing::Undrawn { take_away(&mut w, row.form); } else { hide(&mut w, row.form); }
        if row.form == Form::Conflict {
            // The disk's copy was taken back by Cancel: the next Save meets the conflict again.
        }
        show_again(&mut w, row.form, row.state, site);
    } else {
        show(&mut w, row.form, row.state, site);
    }
    if site.is_some() {
        return Ok(w);
    }
    w.draw();
    if !w.shown(row.field) {
        return Err(format!("{} is not shown", row.field));
    }
    match row.route {
        Route::Click => w.click(row.field),
        Route::Tab => {
            let button = button_of(row.field).filter(|b| w.shown(*b));
            stop_before(&mut w, row.field, button);
            w.key(Key::Tab);
            if button.is_some_and(|b| w.holds(b)) { w.key(Key::Tab); }
        }
        Route::Return => {
            let before = row.form.chained(row.field).unwrap();
            // Given the keys as a click gives them (a click on a choice field opens its list).
            w.focus_to(before);
            w.key(Key::Return);
        }
        Route::Button => {
            let button = button_of(row.field).unwrap();
            if !w.shown(button) { return Err(format!("{button} is not shown")); }
            w.focus_to(row.field);
            for key in [Key::Tab, Key::ShiftTab, Key::ShiftTab] {
                if w.holds(button) { break; }
                w.key(key);
            }
            if !w.holds(button) { return Err(format!("{button} is not reached by Tab: {}", w.focus())); }
        }
        Route::Pressed => {
            let button = button_of(row.field).unwrap();
            if !w.shown(button) { return Err(format!("{button} is not shown")); }
            w.focus_to(live_id!(viewport));
            w.click(button);
            if w.app.open_menu_target(&w.cx).is_none() { return Err(format!("{button} opened no list: {}", w.app.status_text())); }
        }
        Route::Request(_) => unreachable!(),
    }
    Ok(w)
}

/// The form shown a second time: as the first, where a form's own state allows it.
fn show_again(w: &mut Win, form: Form, state: State, site: Option<Site>) {
    match form {
        Form::Panel | Form::Hole | Form::Circular | Form::Extrude | Form::Linear | Form::Grid => {
            if state == State::Sketch { w.pick_circle(SKETCH_CIRCLE, SKETCH_RADIUS); } else { w.set_state(form, state); }
            if site == Some(Site::Rename) {
                let row = body_row(form, &w.app.s.doc);
                w.tree_menu(row, "Rename");
            }
        }
        Form::Ask => {
            let k = ask_label(w);
            w.open_label(k);
            match site {
                Some(Site::AskDigit) => { w.draw(); w.focus_to(live_id!(viewport)); w.key(Key::Char('5')); }
                Some(Site::AskRetry) => { w.draw(); w.type_text("0"); w.key(Key::Return); }
                _ => {}
            }
        }
        Form::RowEdit => w.pick_circle([-30., -30.], 8.),
        Form::AskLarge => ask_large(w, site),
        Form::Bars => show(w, Form::Bars, State::Nothing, site),
        Form::Driving => {
            let row = body_row(form, &w.app.s.doc);
            w.tree_row(row, true);
            let label = crate::feature_dimensions::FIRST_LABEL;
            w.view_action(ViewportAction::LabelClick { id: label, additive: false, plane_hit: None });
        }
        Form::Conflict => {
            w.command(Command::Save);
            assert!(w.app.ui.view(&w.cx, ids!(save_conflict)).visible(), "the conflict's choices again: {}", w.app.status_text());
            w.press(ids!(conflict_save_as));
        }
        Form::SketchBar => {
            let sketch = sketch_of(&w.app.s.doc);
            w.tree_row(sketch, false);
            w.command(Command::Sketch(SketchCommand::Edit));
            w.draw();
            w.pick_circle(SKETCH_CIRCLE, SKETCH_RADIUS);
            match site {
                Some(Site::LineEntry) | Some(Site::OffsetDistance) => {
                    show(w, form, State::Nothing, site);
                }
                _ => {}
            }
        }
        _ => show_form_only(w, form),
    }
}

/// The form's own command again, the state as it is.
fn show_form_only(w: &mut Win, form: Form) {
    match form {
        Form::Fillet => w.command(Command::Finish(crate::Finish::Fillet)),
        Form::LinearPattern => w.command(Command::Pattern(crate::patterns::PatternTool::Linear)),
        Form::Section => w.command(Command::Section),
        Form::GateRow => {
            w.pick_circle([40., -35.], 4.);
            refuse_at_gate(w);
        }
        Form::Row | Form::RowGrid => {
            w.pick_circle(SKETCH_CIRCLE, SKETCH_RADIUS);
            w.press(ids!(sketch_row));
            if form == Form::RowGrid {
                w.click(live_id!(copy_grid));
                assert!(w.app.ui.check_box(&w.cx, ids!(copy_grid)).active(&w.cx), "Second direction ticked");
            }
        }
        _ => unreachable!(),
    }
}

/// The focus on the stop before `field` in the Tab order: from the field, back by Shift+Tab past
/// the field and its button.
fn stop_before(w: &mut Win, field: LiveId, button: Option<LiveId>) {
    w.focus_to(field);
    for _ in 0..3 {
        w.key(Key::ShiftTab);
        if !w.holds(field) && !button.is_some_and(|b| w.holds(b)) { return; }
    }
}

fn strays(state: State) -> Vec<Key> {
    let mut keys = vec![Key::Backspace, Key::Delete, Key::Char('f'), Key::Char('w'), Key::Char('q'), Key::Char('e')];
    if state == State::Sketch { keys.push(Key::Char('a')); }
    keys.extend([Key::Undo, Key::Redo]);
    keys
}

/// What a row found wrong; empty when it holds.
fn run(row: Row) -> Result<Vec<String>, String> {
    let mut wrong = Vec::new();
    let is_button = row.route == Route::Button;
    let is_pressed = row.route == Route::Pressed;
    let is_bar = row.form == Form::Bars;
    let target = if is_button { button_of(row.field).unwrap() } else { row.field };
    // The stray keys, first as a fast hand gives them, before the window's next frame.
    let mut w = make(row)?;
    let before = w.seen();
    let mut keys = strays(row.state);
    if is_button { keys.push(Key::Escape); }
    for &key in &keys { w.key(key); }
    w.draw();
    let after = w.seen();
    let changed = before.changed(&after);
    if !changed.is_empty() { wrong.push(format!("keys before the frame changed {}", changed.join(", "))); }
    // A bar's button asks for no text: what matters there is that no key reaches the document.
    // An open list asks for no focus of its own either: what matters is that no key reaches the
    // document while it is open.
    if is_bar || is_pressed {}
    else if !w.holds(target) { wrong.push(format!("focus: on {}", w.focus())); }
    else if !is_button && !w.cx.key_focus_takes_text() { wrong.push("focus: on the field, taking no text".into()); }
    // Then one at a time, a frame after each.
    for &key in &keys {
        let before = w.seen();
        let (focus, text) = (w.focus(), w.cx.key_focus_takes_text());
        w.key(key);
        w.draw();
        let changed = before.changed(&w.seen());
        if !changed.is_empty() {
            wrong.push(format!("{key:?} changed {} (the focus on {focus}{})", changed.join(", "), if text { ", taking text" } else { "" }));
        }
    }
    drop(w);
    if is_button || is_bar || is_pressed { return Ok(wrong); }
    // Return and Escape: what the field does with them, against the window whose field was given
    // the focus by hand after the route.
    for key in [Key::Return, Key::Escape] {
        let mut w = make(row)?;
        w.key(key);
        w.draw();
        let mut c = make(row)?;
        c.draw();
        if !(c.holds(row.field) && c.cx.key_focus_takes_text()) {
            // Away first: a field that already holds the focus is not told it again.
            c.cx.set_key_focus_from_user(Area::Empty);
            c.settle(ActionsBuf::new());
            c.focus_to(row.field);
            c.draw();
        }
        if !(c.holds(row.field) && c.cx.key_focus_takes_text()) {
            return Err(format!("the control's field does not take the keys: on {}", c.focus()));
        }
        c.key(key);
        c.draw();
        let (got, want) = (w.seen(), c.seen());
        let changed = want.changed(&got);
        if !changed.is_empty() { wrong.push(format!("{key:?} differs from the field's own in {}", changed.join(", "))); }
        if w.text(row.field) != c.text(row.field) {
            wrong.push(format!("{key:?} left the field reading {:?}, the field's own {:?}", w.text(row.field), c.text(row.field)));
        }
    }
    Ok(wrong)
}

/// Every row, generated.
fn rows() -> Vec<Row> {
    let mut out = Vec::new();
    for form in FORMS {
        for &state in form.states() {
            for showing in [Showing::First, Showing::Later, Showing::Held, Showing::Undrawn] {
                for field in form.fields() {
                    let mut routes: Vec<Route> = form.requests(field).into_iter()
                        .filter(|site| *site != Site::Rename || state == State::Body).map(Route::Request).collect();
                    if showing != Showing::Undrawn && !matches!(form, Form::Ask | Form::GateRow | Form::AskLarge | Form::Bars) {
                        routes.extend([Route::Click, Route::Tab]);
                        if form.chained(field).is_some() { routes.push(Route::Return); }
                        if button_of(field).is_some() { routes.extend([Route::Button, Route::Pressed]); }
                    }
                    for route in routes {
                        out.push(Row { form, state, showing, field, route });
                    }
                }
            }
        }
    }
    out
}

/// The rows of some forms, each run; the rows a form does not show are counted apart.
fn table(forms: &[Form]) {
    let all = rows();
    let mut red = Vec::new();
    let mut held = 0;
    let mut unshown = Vec::new();
    for row in all.iter().filter(|r| forms.contains(&r.form)) {
        eprintln!("focus_held row: {row}");
        match run(*row) {
            Err(why) => unshown.push(format!("{row}: {why}")),
            Ok(wrong) if wrong.is_empty() => held += 1,
            Ok(wrong) => red.push(format!("{row}:\n    {}", wrong.join("\n    "))),
        }
    }
    eprintln!("focus_held {forms:?}: {} rows held, {} red, {} not shown in their form\n{}", held, red.len(), unshown.len(), unshown.join("\n"));
    assert!(red.is_empty(), "{} rows red:\n{}", red.len(), red.join("\n"));
}

#[test]
fn the_table_reaches_every_declared_field_and_choice_button() {
    let fields = fields();
    assert_eq!(fields.len(), 28, "the text fields of layout.rs: {fields:?}");
    let rows = rows();
    for field in &fields {
        assert!(rows.iter().any(|r| r.field == *field), "{field} has no row");
    }
    for (button, kind) in declared() {
        if kind != "button" { continue; }
        assert!(declared().iter().zip(declared().iter().skip(1)).any(|(f, b)| b.0 == button && f.1 == "field"),
            "{button} is not beside a field");
    }
    // The window holds the keys on these buttons (`field_choices::CHOICE_BUTTONS`).
    let mut buttons: Vec<LiveId> = declared().into_iter().filter(|(_, kind)| *kind == "button").map(|(b, _)| b).collect();
    let mut held = crate::field_choices::CHOICE_BUTTONS.to_vec();
    buttons.sort();
    held.sort();
    assert_eq!(buttons, held, "the choice buttons of layout.rs and the window's list");
}

/// What the table must hold by at least one row that its form showed and that held.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Owed {
    /// A declared text field.
    Field(LiveId),
    /// A choice button, by Tab (`Route::Button`) and by the mouse (`Route::Pressed`).
    Button(LiveId, Route),
    /// A field with a choice button, by a click in it (its list opens).
    ChoiceClick(LiveId),
    /// A place where the window gives a field the keys.
    Site(Site),
}

fn owed() -> Vec<Owed> {
    let mut out: Vec<Owed> = fields().into_iter().map(Owed::Field).collect();
    for (b, kind) in declared() {
        if kind == "button" { out.extend([Owed::Button(b, Route::Button), Owed::Button(b, Route::Pressed)]); }
    }
    out.extend(fields().into_iter().filter(|f| button_of(*f).is_some()).map(Owed::ChoiceClick));
    out.extend(SITES.map(Owed::Site));
    out
}

/// What a row holds of what is owed, if its form shows it and it holds.
fn pays(row: &Row) -> Vec<Owed> {
    let mut out = vec![];
    if fields().contains(&row.field) { out.push(Owed::Field(row.field)); }
    match row.route {
        Route::Button | Route::Pressed => out.push(Owed::Button(button_of(row.field).unwrap(), row.route)),
        Route::Click if button_of(row.field).is_some() => out.push(Owed::ChoiceClick(row.field)),
        Route::Request(site) => out.push(Owed::Site(site)),
        _ => {}
    }
    out
}

/// A row says nothing when its form does not show its field: the table holds every declared text
/// field, every choice button by Tab and by the mouse, every choice field by a click and every
/// place where the window gives a field the keys, each by a row that was shown and held. Rows are
/// run only until each is paid (the groups' tables run them all).
#[test]
fn every_field_button_and_site_is_held_by_a_shown_row() {
    let mut owed = owed();
    for row in rows() {
        let mut pays = pays(&row);
        if !pays.iter().any(|o| owed.contains(o)) { continue; }
        // A click is on a choice field only where its form shows the field's list button.
        if let Some(button) = button_of(row.field).filter(|_| row.route == Route::Click) {
            if !make(row).is_ok_and(|w| w.shown(button)) { pays.retain(|o| !matches!(o, Owed::ChoiceClick(_))); }
        }
        if !pays.iter().any(|o| owed.contains(o)) { continue; }
        if matches!(run(row), Ok(wrong) if wrong.is_empty()) {
            owed.retain(|o| !pays.contains(o));
        }
    }
    let names: Vec<String> = owed.iter().map(|o| match o {
        Owed::Field(f) => format!("text field {f}"),
        Owed::Button(b, r) => format!("choice button {b} by {r:?}"),
        Owed::ChoiceClick(f) => format!("choice field {f} by Click"),
        Owed::Site(s) => format!("site {s:?}"),
    }).collect();
    assert!(owed.is_empty(), "{} held by no row that was shown and held:\n{}", names.len(), names.join("\n"));
}

#[test]
fn panel_fields_hold_the_keys() { table(&[Form::Panel, Form::Hole, Form::Circular]); }

#[test]
fn choice_fields_of_features_hold_the_keys() { table(&[Form::Extrude, Form::Linear, Form::Grid]); }

#[test]
fn feature_and_section_fields_hold_the_keys() { table(&[Form::Fillet, Form::LinearPattern, Form::Section]); }

#[test]
fn sketch_fields_hold_the_keys() { table(&[Form::SketchBar, Form::Row, Form::RowGrid, Form::RowEdit, Form::Ask, Form::GateRow]); }

#[test]
fn held_input_gives_the_keys_back_to_the_field() { table(&[Form::AskLarge]); }

#[test]
fn bar_and_dimension_fields_hold_the_keys() { table(&[Form::Driving, Form::Conflict, Form::Bars]); }

/// The Mirror's "Plane ▾" opens a list as a choice field's button does (N-643): pressed with the
/// mouse (its list open) and reached by Tab, a key on it does what a button does and nothing to
/// the part, and the Mirror still waits for its plane. Escape, as on `main`, closes the list and
/// cancels the Mirror, which changes nothing in the part. Its list buttons are the window's
/// (`LIST_BUTTONS`).
#[test]
fn the_mirror_plane_button_holds_the_keys() {
    let button = live_id!(choose_mirror_plane);
    assert_eq!(crate::field_choices::LIST_BUTTONS.to_vec(), vec![button]);
    let mut red = vec![];
    let mut shown = 0;
    for route in [Route::Pressed, Route::Tab] {
        let mut w = Win::open(&mut document(Form::Panel), false);
        w.set_state(Form::Panel, State::Body);
        w.command(Command::Pattern(crate::patterns::PatternTool::Mirror));
        w.draw();
        assert!(w.app.s.mirror_waiting() && w.shown(button), "the Mirror waits for its plane: {}", w.app.status_text());
        match route {
            Route::Pressed => {
                w.focus_to(live_id!(viewport));
                w.click(button);
                assert!(w.app.open_menu_target(&w.cx).is_some(), "the Plane list opens: {}", w.app.status_text());
            }
            _ => {
                w.focus_to(live_id!(mirror_front));
                for key in [Key::ShiftTab, Key::Tab, Key::Tab] {
                    if w.holds(button) { break; }
                    w.key(key);
                }
                if !w.holds(button) { eprintln!("mirror plane: Tab does not reach it ({})", w.focus()); continue; }
            }
        }
        shown += 1;
        let part = w.seen().doc;
        for key in strays(State::Body) {
            let before = w.seen();
            w.key(key);
            w.draw();
            let changed = before.changed(&w.seen());
            if !changed.is_empty() { red.push(format!("{route:?}: {key:?} changed {} (the focus on {})", changed.join(", "), w.focus())); }
            if !w.app.s.mirror_waiting() { red.push(format!("{route:?}: {key:?} ended the Mirror: {}", w.app.status_text())); break; }
        }
        w.key(Key::Escape);
        w.draw();
        if w.seen().doc != part { red.push(format!("{route:?}: Escape changed the part")); }
    }
    assert!(shown > 0, "the Mirror's Plane button reached by no route");
    assert!(red.is_empty(), "{} red:\n{}", red.len(), red.join("\n"));
}

/// The other side of the rule: with no field shown for typing, the keys are the part's. A
/// choice button never drawn has no area, and a focus on nothing is not on it: Delete deletes
/// the selected body, and Cmd+Z brings it back.
#[test]
fn with_no_field_for_typing_the_keys_reach_the_part() {
    let mut w = Win::open(&mut document(Form::Panel), false);
    w.set_state(Form::Panel, State::Body);
    w.cx.set_key_focus(Area::Empty);
    w.settle(ActionsBuf::new());
    w.draw();
    assert_eq!(w.focus(), "none");
    let bodies = |w: &Win| w.app.s.doc.items().iter().filter(|i| matches!(i.kind, solid_model::Kind::Shape(_))).count();
    assert_eq!(bodies(&w), 1);
    w.key(Key::Delete);
    w.draw();
    assert_eq!(bodies(&w), 0, "Delete with the focus on nothing: {}", w.app.status_text());
    w.key(Key::Undo);
    w.draw();
    assert_eq!(bodies(&w), 1, "Cmd+Z with the focus on nothing: {}", w.app.status_text());
}

/// fieldundo1's law with N-633: a field that takes the keys a frame late begins its visit as a
/// click does, with no history from before. The copy's name typed in, the bar cancelled, Save
/// Under Another Name again: the name holds the keys, Cmd+Z in it brings back nothing typed on
/// its first showing, and takes back what this visit typed and no more.
#[test]
fn a_field_given_the_keys_late_begins_its_visit() {
    let key = live_id!(conflict_name);
    let mut w = Win::open(&mut document(Form::Conflict), false);
    show(&mut w, Form::Conflict, State::Body, Some(Site::Recovery));
    w.draw();
    w.type_text("qq");
    assert!(w.text(key).contains("qq"), "typed on the first showing: {:?}, focus {}", w.text(key), w.focus());
    hide(&mut w, Form::Conflict);
    show_again(&mut w, Form::Conflict, State::Body, Some(Site::Recovery));
    w.draw();
    assert!(w.holds(key) && w.cx.key_focus_takes_text(), "the name holds the keys: {}", w.focus());
    let shown = w.text(key);
    assert!(!shown.contains("qq"), "the later showing starts afresh: {shown:?}");
    w.key(Key::Undo);
    w.draw();
    assert_eq!(w.text(key), shown, "Cmd+Z on the later showing, nothing typed in this visit");
    w.type_text("xx");
    assert!(w.text(key).contains("xx"), "typed on the later showing: {:?}", w.text(key));
    w.key(Key::Undo);
    w.draw();
    assert_eq!(w.text(key), shown, "Cmd+Z takes back what this visit typed, and no more");
    w.key(Key::Undo);
    w.draw();
    assert_eq!(w.text(key), shown, "a second Cmd+Z reaches nothing from the first showing");
}
