//! N-242, N-255, N-264. Cross commands, property controls and typed fields
//! with each suppression and rollback. Ask the model on either side of the
//! action. An unavailable entry has a reason in the inventory.
mod checking;
use super::*;
use crate::delete_question::DeleteAnswer;
use crate::patterns::PatternTool;
use solid_viewport::{Display, Part, StandardView};

/// Box 1 80 x 20 x 40, Hole 1 on its top, Linear Pattern 1 of the Hole, Mirror 1 of that.
fn chain() -> (Document, [ItemId; 3]) {
    let mut doc = Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0.; 3]);
    let rows = add_chain(&mut doc, block, 10.);
    (doc, rows)
}

fn add_chain(doc: &mut Document, block: ItemId, z: f64) -> [ItemId; 3] {
    let hole = doc.hole(block, 4., Some(6.), FacePick { point: [20., 10., z], normal: [0., 1., 0.] }).unwrap();
    let pattern = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }).unwrap();
    let mirror = doc.mirror_with_mode(pattern, Plane3::Yz, 0., true, false).unwrap();
    [hole, pattern, mirror]
}

struct Cell { cx: Cx, app: App, rows: [ItemId; 3] }

impl Cell {
    fn new() -> Self {
        let (file, rows) = chain();
        let (cx, app) = opened(&file.to_json());
        Self { cx, app, rows }
    }
    fn run(&mut self, command: Command) { self.app.command(&mut self.cx, command); }
    fn pick(&mut self, id: ItemId) { self.app.pick(&mut self.cx, Some(id), false); }
    fn settle(&mut self) { round(&mut self.app, &mut self.cx); }
    /// Switched off through the command, as the panel's box does it; the round settled.
    fn off(&mut self, id: ItemId) {
        self.pick(id);
        self.run(Command::Suppress(true));
        self.settle();
    }
    /// Take the tool's reply before observing the edit it commits.
    fn built(&mut self, what: &str) {
        let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while self.app.s.pending_pattern.is_some() || self.app.s.pending_modifier.is_some()
            || self.app.pending_hole_points.is_some() || self.app.pending_face_sketch.is_some() {
            assert!(std::time::Instant::now() < end, "{what}: waiting for the feature reply");
            self.app.take_built(&mut self.cx);
            std::thread::yield_now();
        }
    }
    fn press(&mut self, name: &str) {
        let uid = self.app.ui.button(&self.cx, &[LiveId::from_str(name)]).widget_uid();
        let actions = self.cx.capture_actions(|cx| cx.widget_action(uid, makepad_widgets::ButtonAction::Clicked(Default::default())));
        self.app.handle_actions(&mut self.cx, &actions);
    }
    /// A box of `row`'s panel set to `value`, as a click on it sets it.
    fn tick(&mut self, row: ItemId, name: &str, value: bool) {
        assert_eq!(self.app.s.properties_row(), Some((row, false)));
        let path = [LiveId::from_str(name)];
        assert!(self.app.ui.widget(&self.cx, &path).visible(), "no {name} box on {row}'s panel");
        let uid = self.app.ui.check_box(&self.cx, &path).widget_uid();
        let actions = self.cx.capture_actions(|cx| cx.widget_action(uid, CheckBoxAction::Change(value)));
        self.app.handle_actions(&mut self.cx, &actions);
    }
}

/// Compute the expectation from the model alone. In particular, checking a
/// failed input can cover an idle mark without changing this answer.
fn idle(doc: &Document, rollback: Option<ItemId>) -> Vec<(ItemId, ItemId)> {
    let excluded = rollback.map(|anchor| doc.rolled_back_rows(anchor)).unwrap_or_default();
    let mut repeats = Vec::new();
    for id in doc.tree_order() {
        if !doc.item(id).unwrap().suppressed && !excluded.contains(&id) {
            if let Some(seed) = doc.repeats_nothing_for(id) { repeats.push((id, seed)); }
        }
    }
    repeats
}

/// What the bar adds for the rows idle `after` and not `before`: grouped by the row they wait
/// on, in the order first met; "it" for `subject`, the row the act's own words name.
fn addition(app: &App, before: &[(ItemId, ItemId)], after: &[(ItemId, ItemId)], subject: Option<ItemId>) -> Option<String> {
    let name = |id: ItemId| app.s.doc.item(id).unwrap().name.clone();
    let new: Vec<(ItemId, ItemId)> = after.iter().copied().filter(|(row, _)| !before.iter().any(|(was, _)| was == row)).collect();
    let mut offs: Vec<ItemId> = Vec::new();
    for (_, off) in &new { if !offs.contains(off) { offs.push(*off); } }
    let said: Vec<String> = offs.into_iter().map(|off| {
        let rows: Vec<String> = new.iter().filter(|(_, o)| *o == off).map(|(row, _)| name(*row)).collect();
        let rows = match rows.as_slice() {
            [one] => format!("{one} repeats"),
            [one, two] => format!("{one} and {two} repeat"),
            [one, two, three] => format!("{one}, {two} and {three} repeat"),
            more => format!("{} rows repeat", more.len()),
        };
        let off = if subject == Some(off) { "it is".to_owned() } else { format!("{} is suppressed", name(off)) };
        format!("{rows} nothing while {off}")
    }).collect();
    (!said.is_empty()).then(|| said.join(". "))
}

/// Compare each bar with the document at that take, including the first view
/// before a worker can reply. A check can temporarily hide an idle mark.
fn checked(cell: &mut Cell, what: &str, subject: Option<ItemId>, act: impl FnOnce(&mut Cell)) -> Option<String> {
    // A gated cell already has a silent width edit. Leave that receipt
    // untouched until the second act.
    if cell.app.s.gate.is_none() { cell.app.status(&mut cell.cx, "Before the act"); }
    let before = idle(&cell.app.s.doc, cell.app.s.rollback);
    act(cell);
    let read = |c: &Cell| {
        let status = c.app.ui.label(&c.cx, ids!(status)).text();
        let after = idle(&c.app.s.doc, c.app.s.rollback);
        let words = addition(&c.app, &before, &after, subject);
        match &words {
            Some(words) => {
                assert!(format!(". {status}. ").contains(&format!(". {words}. ")),
                    "{what}: expected {words:?} in {status:?}, {before:?} -> {after:?}");
                assert_eq!(status.matches("nothing while").count(), words.matches("nothing while").count(), "{what}: {status}");
            }
            None => assert!(!status.contains("nothing while") && !status.contains("repeat nothing") && !status.contains("repeats nothing"),
                "{what}: nothing became idle and the bar says: {status}, {before:?} -> {after:?}"),
        }
        words
    };
    read(cell);
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        let takes = combine::TAKES.get();
        health_table::notices::take(&mut cell.app, &mut cell.cx);
        if quiet(&mut cell.app) { return read(cell); }
        if combine::TAKES.get() != takes { read(cell); }
        assert!(std::time::Instant::now() < end, "{what}: waiting for the tree to settle");
        std::thread::yield_now();
    }
}

/// Review AR's first two cells. The next selection must not inherit the sentence.
fn implicit_roll_forward(add: bool) {
    let mut c = Cell::new();
    let other = (!add).then(|| c.app.s.doc.add(ShapeKind::Box));
    c.app.document_changed(&mut c.cx);
    c.settle();
    c.off(c.rows[0]);
    c.pick(c.rows[0]);
    c.run(Command::RollBack);
    c.settle();
    assert!(idle(&c.app.s.doc, c.app.s.rollback).is_empty());
    let command = match other {
        Some(id) => Command::Pick(Some(id), false),
        None => Command::Add(ShapeKind::Sphere),
    };
    checked(&mut c, &format!("{command:?}"), None, |c| c.run(command)).unwrap();
    checked(&mut c, "next selection", None, |c| c.pick(c.rows[0]));
}

#[test]
fn adding_a_sphere_ends_rollback() { implicit_roll_forward(true); }

#[test]
fn selecting_another_part_ends_rollback() { implicit_roll_forward(false); }

/// The places an entry can be in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reach {
    Drive,
    /// A box or button that sends this command: driven as the command's entry.
    Sends(&'static str),
    /// Driven by a cell of its own elsewhere, named.
    Elsewhere(&'static str),
    /// Not driven, and why.
    Not(&'static str),
}

const FILE: &str = "needs a destination or a file dialog outside this document";

/// The command list, each variant once and each variant of a list it carries.
fn commands(root: ItemId, other: ItemId) -> Vec<Command> {
    let mut all = vec![Command::Save, Command::SaveAs, Command::ExportStl, Command::ExportStep, Command::Undo, Command::Redo];
    all.extend([Discard::New, Discard::Open, Discard::Import, Discard::Reload, Discard::Close, Discard::Quit,
        Discard::Recent(0), Discard::Recover, Discard::Backup].map(Command::Discard));
    all.extend([ShapeKind::Box, ShapeKind::Cylinder, ShapeKind::Cone, ShapeKind::Sphere, ShapeKind::Torus].map(Command::Add));
    all.extend([CombineMode::Union, CombineMode::Cut, CombineMode::Intersect].map(Command::Combine));
    all.extend([Finish::Fillet, Finish::Chamfer, Finish::Shell, Finish::Hole, Finish::SketchOnFace].map(Command::Finish));
    all.extend(PatternTool::ALL.map(Command::Pattern));
    all.extend([Command::Suppress(true), Command::Suppress(false), Command::RemoveFeature, Command::Rebuild(root),
        Command::RebuildSelected, Command::RollBack, Command::RollForward, Command::UsePick]);
    all.extend([Tool::Select, Tool::Move, Tool::Rotate, Tool::Measure].map(Command::Tool));
    all.extend([Command::Sketch(SketchCommand::New(solid_engine::Plane::Xy)), Command::Duplicate, Command::Delete, Command::DeletePart]);
    all.extend([DeleteAnswer::All, DeleteAnswer::Alone, DeleteAnswer::No].map(Command::AnswerDelete));
    all.extend([Command::EditEdges, Command::FinishEdges, Command::CancelEdges, Command::TakeAwayLostEdge, Command::SelectAll,
        Command::Visibility(root, false), Command::Visibility(root, true), Command::Colour(root, [200, 40, 40]),
        Command::Pick(Some(other), false), Command::Pick(None, false), Command::PickHeading(other, false),
        Command::Part(None, false), Command::Section, Command::Plane]);
    all.extend([Display::ShadedEdges, Display::Shaded, Display::Wireframe].map(Command::Display));
    all.push(Command::Fit);
    all.extend([StandardView::Front, StandardView::Back, StandardView::Left, StandardView::Right, StandardView::Top,
        StandardView::Bottom, StandardView::Isometric].map(Command::View));
    all.push(Command::Perspective);
    all
}

/// Each command's name in the enum and its place. No arm is a wildcard: a variant added to
/// `Command` does not compile until it has a place.
fn entry(command: Command) -> (&'static str, Reach) {
    use Reach::*;
    match command {
        Command::Discard(kind) => ("Discard", match kind {
            Discard::New => Drive,
            Discard::Open => Elsewhere("seed_off::opening_a_document_with_idle_repeats_says_nothing_of_them (the path the panel's answer takes)"),
            Discard::Recent(_) => Elsewhere("working_files::tests::a_recent_or_recovered_document_with_idle_repeats_says_nothing_of_them"),
            Discard::Recover => Elsewhere("working_files::tests::a_recent_or_recovered_document_with_idle_repeats_says_nothing_of_them"),
            Discard::Import => Not("a file panel; a STEP file comes in as a new document with no row switched off"),
            Discard::Reload => Not("only after a save conflict on disk; it swaps the document through replace_document, as Open does"),
            Discard::Close | Discard::Quit => Not("ends the window"),
            Discard::Backup => Not("deletes the recovery copy on disk; the document is not touched"),
        }),
        Command::Save => ("Save", Not(FILE)),
        Command::SaveAs => ("SaveAs", Not(FILE)),
        Command::ExportStl => ("ExportStl", Not(FILE)),
        Command::ExportStep => ("ExportStep", Not(FILE)),
        Command::Undo => ("Undo", Drive),
        Command::Redo => ("Redo", Drive),
        Command::Add(_) => ("Add", Drive),
        Command::Combine(_) => ("Combine", Drive),
        Command::Finish(_) => ("Finish", Drive),
        Command::Pattern(_) => ("Pattern", Drive),
        Command::Suppress(_) => ("Suppress", Drive),
        Command::RemoveFeature => ("RemoveFeature", Drive),
        Command::Rebuild(_) => ("Rebuild", Drive),
        Command::RebuildSelected => ("RebuildSelected", Drive),
        Command::RollBack => ("RollBack", Drive),
        Command::RollForward => ("RollForward", Drive),
        Command::UsePick => ("UsePick", Drive),
        Command::Tool(_) => ("Tool", Drive),
        Command::Sketch(_) => ("Sketch", Drive),
        Command::Duplicate => ("Duplicate", Drive),
        Command::Delete => ("Delete", Drive),
        Command::DeletePart => ("DeletePart", Drive),
        Command::AnswerDelete(_) => ("AnswerDelete", Drive),
        Command::EditEdges => ("EditEdges", Not("needs a Fillet or Chamfer with an edge set")),
        Command::FinishEdges => ("FinishEdges", Not("needs a Fillet or Chamfer with an edge set")),
        Command::CancelEdges => ("CancelEdges", Not("needs a Fillet or Chamfer with an edge set")),
        Command::TakeAwayLostEdge => ("TakeAwayLostEdge", Not("needs a Fillet or Chamfer with an edge set")),
        Command::SelectAll => ("SelectAll", Drive),
        Command::Visibility(..) => ("Visibility", Drive),
        Command::Colour(..) => ("Colour", Drive),
        Command::Pick(..) => ("Pick", Drive),
        Command::PickHeading(..) => ("PickHeading", Drive),
        Command::Part(..) => ("Part", Drive),
        Command::Section => ("Section", Drive),
        Command::Plane => ("Plane", Drive),
        Command::Display(_) => ("Display", Drive),
        Command::Fit => ("Fit", Drive),
        Command::View(_) => ("View", Drive),
        Command::Perspective => ("Perspective", Drive),
    }
}

/// The panel's boxes and buttons in `property_actions`, by widget name.
const BOXES: &[(&str, Reach)] = &[
    ("rebuild", Reach::Sends("Rebuild")),
    ("suppressed", Reach::Sends("Suppress")),
    ("color0", Reach::Sends("Colour")), ("color1", Reach::Sends("Colour")), ("color2", Reach::Sends("Colour")),
    ("color3", Reach::Sends("Colour")), ("color4", Reach::Sends("Colour")), ("color5", Reach::Sends("Colour")),
    ("color6", Reach::Sends("Colour")), ("color7", Reach::Sends("Colour")),
    ("whole_body", Reach::Drive),
    ("keep_original", Reach::Drive),
    ("pattern_second", Reach::Drive),
    ("reverse_direction", Reach::Not("shown only on an Extrude or a Hole drilled at a sketch's points; it turns the cut over")),
    ("viewport", Reach::Not("not a box: the view, given the key focus when the Hole's point pick opens")),
    ("sketch_marks", Reach::Not("shows a sketch's marks in an open sketch; a way of looking, no row changes")),
    ("separate_body", Reach::Not("shown only on an Extrude made on a face; no row's switch or repeat's input")),
    ("both_sides", Reach::Not("shown only on an Extrude; no row's switch or repeat's input")),
    ("rib_flip", Reach::Not("shown only on a Rib; no row's switch or repeat's input")),
    ("cylinder_other_end", Reach::Not("a button shown only on a Hole in a round face; it moves the Hole")),
    ("from_edges", Reach::Drive),
    ("hole_points", Reach::Drive),
    ("centre_hole", Reach::Drive),
];

/// The typed fields, by the `Field` variant's name.
const FIELDS: &[(&str, Reach)] = &[
    ("Name", Reach::Drive),
    ("Size", Reach::Drive),
    ("Position", Reach::Drive),
    ("PartName", Reach::Drive),
    ("Density", Reach::Drive),
    ("Driving", Reach::Not("a sketch dimension that drives a feature, shown on a feature made from a sketch; it changes a size")),
    ("Rotation", Reach::Drive),
    ("Outline", Reach::Not("a sketch outline's value, in an open sketch")),
    ("Point", Reach::Not("a sketch point's coordinate, in an open sketch")),
    ("Dimension", Reach::Not("a sketch dimension, in an open sketch")),
    ("AxisMeasure", Reach::Not("a sketch dimension's Radius or Diameter, in an open sketch")),
    ("RoundMeasure", Reach::Not("a sketch dimension's Centre or side, in an open sketch")),
    ("ExtrusionEnd", Reach::Not("shown only on an Extrude; its end")),
];

fn field_name(field: Field) -> &'static str {
    match field {
        Field::Name => "Name", Field::PartName => "PartName", Field::Driving(..) => "Driving", Field::Size(_) => "Size",
        Field::Position(_) => "Position", Field::Rotation(_) => "Rotation", Field::Outline(..) => "Outline",
        Field::Point(..) => "Point", Field::Dimension(_) => "Dimension", Field::AxisMeasure(_) => "AxisMeasure",
        Field::RoundMeasure(_) => "RoundMeasure", Field::Density => "Density", Field::ExtrusionEnd => "ExtrusionEnd",
    }
}

/// The variants of `enum <name>` in a source file.
fn variants(source: &str, opening: &str) -> Vec<String> {
    let body = &source[source.find(opening).unwrap_or_else(|| panic!("no {opening}")) + opening.len()..];
    let body = &body[..body.find("\n}").unwrap()];
    body.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//") && !l.starts_with('#'))
        .map(|l| l.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap().to_owned()).collect()
}

/// Read direct ids!(name) and &[id!(name)] in property_actions, with any
/// macro delimiter and whitespace or comments between tokens. Boxes reached
/// another way (for instance through a helper or variable) are not seen.
fn boxes_read(source: &str) -> Vec<String> {
    let code = crate::tests::code_alone(source);
    let mut tokens = Vec::new();
    let mut rest = code.trim_start();
    while let Some(c) = rest.chars().next() {
        // The reader keeps character literals. A quoted brace is not a delimiter.
        if rest.starts_with("'{'") || rest.starts_with("'}'") {
            rest = rest[3..].trim_start();
            continue;
        }
        let word = |ch: char| ch == '_' || ch.is_alphanumeric();
        let len = if word(c) { rest.find(|ch| !word(ch)).unwrap_or(rest.len()) }
            else { c.len_utf8() };
        tokens.push(&rest[..len]);
        rest = rest[len..].trim_start();
    }
    let start = tokens.windows(2).position(|pair| pair == ["fn", "property_actions"]).unwrap();
    let mut body = &tokens[start..];
    let mut depth = 0;
    let mut names = Vec::new();
    while !body.is_empty() {
        match body {
            ["{", ..] => depth += 1,
            ["}", ..] => {
                depth -= 1;
                if depth == 0 { return names; }
            }
            ["ids", "!", args @ ..] | ["&", "[", "id", "!", args @ ..] => {
                let [open, name, close, rest @ ..] = args else { panic!("missing widget name") };
                assert!(matches!((*open, *close), ("(", ")") | ("[", "]") | ("{", "}")),
                    "inventory expects one widget name per macro");
                names.push((*name).to_owned());
                body = rest;
                continue;
            }
            _ => {}
        }
        body = &body[1..];
    }
    panic!("no end of property_actions")
}

#[test]
fn box_inventory_uses_tokens() {
    let source = r#"
        fn property_actions() {
            let _ = '}';
            ids!(plain);
            ids! (review_probe);
            ids /* gap */ ! (
                spaced
            );
            if enabled { ids! [square]; ids! {brace}; }
            self.ui.check_box(cx, &[id!(review_probe_at)]);
            & [ /* gap */ id ! [ spaced_slice ], ];
            id!(not_a_slice);
            // ids!(comment) &[id!(comment)]
            let _ = "ids!(string)";
        }
        fn file_dialog_actions() { ids!(outside); }
    "#;
    assert_eq!(boxes_read(source), ["plain", "review_probe", "spaced", "square", "brace", "review_probe_at", "spaced_slice"]);
}

/// seed1, round 3, item 1: every entry of the three lists has a place, read from the sources;
/// every place it names is real.
#[test]
fn the_table_holds_every_entry() {
    let mut named: Vec<&str> = commands(1, 2).into_iter().map(|c| entry(c).0).collect();
    named.sort();
    named.dedup();
    let declared = variants(include_str!("../../../state.rs"), "pub(crate) enum Command {");
    let mut sorted: Vec<&str> = declared.iter().map(String::as_str).collect();
    sorted.sort();
    assert_eq!(named, sorted, "a command of the enum has no entry in the list the table is generated from");
    let mut read = boxes_read(include_str!("../../../actions.rs"));
    read.sort();
    read.dedup();
    let mut listed: Vec<&str> = BOXES.iter().map(|(name, _)| *name).collect();
    listed.sort();
    assert_eq!(read, listed, "a box of property_actions has no entry");
    for (name, reach) in BOXES {
        if let Reach::Sends(command) = reach { assert!(declared.iter().any(|d| d == command), "{name} sends {command}"); }
    }
    let declared = variants(include_str!("../../../fields.rs"), "pub(crate) enum Field {");
    let mut listed: Vec<&str> = FIELDS.iter().map(|(name, _)| *name).collect();
    let mut declared: Vec<&str> = declared.iter().map(String::as_str).collect();
    listed.sort();
    declared.sort();
    assert_eq!(listed, declared, "a typed field has no entry");
}

#[derive(Clone, Copy, Debug)]
struct Start {
    off: usize,
    before: Option<usize>,
    checking: bool,
}

const CHECKING: Start = Start { off: 1, before: None, checking: true };

impl Start {
    fn check(self, c: &Cell) {
        assert_eq!(c.app.s.rollback, self.before.map(|i| c.rows[i]), "{self:?}");
        assert!(c.app.s.doc.item(c.rows[self.off]).unwrap().suppressed, "{self:?}");
    }

    /// Do the setup picks first. Once Checking is on the tree, release the
    /// answers for the next take. Nothing takes one before the action.
    fn begin(self, c: &mut Cell, redo: bool) {
        self.check(c);
        if self.checking {
            checking::narrow(c, redo);
            checking::release(c);
        }
    }

    fn open(self, doc: Document, rows: [ItemId; 3]) -> Cell {
        let (cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.worker = Some(display_worker());
        app.s.doc = doc;
        let mut c = Cell { cx, app, rows };
        c.app.document_changed(&mut c.cx);
        c.settle();
        if let Some(i) = self.before {
            c.pick(rows[i]);
            c.run(Command::RollBack);
            c.settle();
        }
        self.check(&c);
        c
    }
}

fn starts() -> impl Iterator<Item = Start> {
    (0..3).flat_map(|off| [None, Some(0), Some(1)].map(|before| Start { off, before, checking: false }))
}

fn command_part() -> (Document, [ItemId; 3], ItemId) {
    let (mut doc, rows) = chain();
    let other = doc.add(ShapeKind::Box);
    doc.set_position(other, [40., 0., 0.]);
    (doc, rows, other)
}

impl Cell {
    fn face(&self, body: ItemId, point: [f64; 3]) -> Command {
        let normal = [0., 1., 0.];
        let mesh = &self.app.s.bodies[&body].mesh;
        let part = Part::Face(mesh.face_at(point, normal).unwrap());
        Command::Part(Some(PickedPart { body, point, normal, part }), false)
    }

    fn use_pick(&mut self, what: &str) {
        self.run(Command::UsePick);
        self.settle();
        let hole = self.rows[0];
        if self.app.s.rollback.is_none() && self.app.s.doc.item(hole).unwrap().suppressed {
            assert_eq!(self.app.s.sketch_pick_target, Some(hole));
            self.run(self.face(hole, [15., 10., 8.]));
            self.built(what);
            assert!(!self.app.s.doc.item(hole).unwrap().suppressed, "{what}: Use Pick did not repair the Hole");
        }
    }
}

fn drive_command(start: Start, command: Command) {
    let (mut doc, rows @ [hole, pattern, mirror], other) = command_part();
    let off = rows[start.off];
    let another = if off == hole { pattern } else { hole };
    assert!(doc.set_suppressed(off, true));
    if matches!(command, Command::Redo) {
        if start.checking {
            let stock = doc.inputs_of(hole)[0].id;
            for width in [7., 80.] { doc.set_shape(stock, Shape::Box { width, height: 20., depth: 40. }); }
        } else {
            assert!(doc.set_suppressed(another, true));
            assert!(doc.undo());
        }
    }
    let mut c = start.open(doc, rows);
    let what = format!("{start:?} {command:?}");
    let subject = match command {
        Command::Suppress(value) => Some(if value { another } else { off }),
        _ => None,
    };
    match command {
        Command::Suppress(_) => c.pick(subject.unwrap()),
        Command::Combine(_) => {
            c.pick(c.app.s.rollback_body().unwrap_or(mirror));
            c.run(Command::Pick(Some(other), true));
        }
        // The Mirror whose input is being checked cannot supply a body.
        Command::Pattern(_) if start.checking => c.pick(other),
        Command::Pattern(_) => c.pick(c.app.s.rollback_body().unwrap_or(mirror)),
        Command::Finish(_) => c.run(Command::Pick(None, false)),
        Command::RemoveFeature | Command::Duplicate | Command::Delete | Command::DeletePart => c.pick(mirror),
        Command::RollBack => c.pick(if start.before == Some(0) { pattern } else { hole }),
        Command::UsePick | Command::AnswerDelete(_) => c.pick(hole),
        _ => {}
    }
    if matches!(command, Command::AnswerDelete(_)) { c.run(Command::Delete); }
    c.settle();
    start.begin(&mut c, matches!(command, Command::Redo));
    if matches!(command, Command::Redo) { assert!(c.app.s.doc.can_redo(), "{what}"); }
    if matches!(command, Command::AnswerDelete(_)) { assert!(c.app.s.delete_question.is_some(), "{what}: Delete asked nothing"); }
    let count = c.app.s.doc.items().len();
    checked(&mut c, &what, subject, |c| {
        if matches!(command, Command::UsePick) {
            c.use_pick(&what);
            return;
        }
        c.run(command);
        match command {
            Command::Discard(Discard::New) => {
                if c.app.s.confirm_discard.is_some() { c.run(command); }
                assert!(c.app.s.doc.items().is_empty(), "{what}");
            }
            Command::Pattern(_) => {
                if c.app.s.circular_waiting() { c.press("axis_y"); }
                if c.app.s.mirror_waiting() { c.press("mirror_right"); }
                c.built(&what);
                if start.before.is_none() { assert_eq!(c.app.s.doc.items().len(), count + 1, "{what}"); }
            }
            Command::Add(_) => assert_eq!(c.app.s.doc.items().len(), count + 1, "{what}"),
            Command::Combine(_) if start.before.is_none() => assert_eq!(c.app.s.doc.items().len(), count + 1, "{what}"),
            _ => {}
        }
    });
    if matches!(command, Command::UsePick) && start.off == 0 && start.before.is_none() {
        assert!(idle(&c.app.s.doc, c.app.s.rollback).is_empty());
        checked(&mut c, "Undo Hole Use Pick", None, |c| c.run(Command::Undo)).unwrap();
    }
    // A command-first operand is a separate receipt. It can itself end rollback.
    if let Command::Finish(tool) = command {
        let pick = match tool {
            Finish::Fillet | Finish::Chamfer | Finish::Shell => Command::Pick(Some(other), false),
            Finish::Hole | Finish::SketchOnFace => c.face(other, [0., 10., 0.]),
        };
        checked(&mut c, &format!("{what} operand"), None, |c| {
            c.run(pick);
            c.built(&what);
        });
        if matches!(tool, Finish::Fillet | Finish::Chamfer | Finish::Shell) {
            checked(&mut c, &format!("{what} Apply"), None, |c| {
                c.press("feature_pick_apply");
                c.built(&what);
            });
        }
    }
}

fn command_receipts(starts: impl Iterator<Item = Start>) {
    let (_, rows, other) = command_part();
    let entries: Vec<_> = commands(rows[2], other).into_iter().filter(|c| entry(*c).1 == Reach::Drive).collect();
    let mut cells = 0;
    let mut count = 0;
    for start in starts {
        count += 1;
        for &command in &entries {
            drive_command(start, command);
            cells += 1;
        }
    }
    println!("{} commands x {count} starts = {cells}", entries.len());
}

#[test]
fn commands_with_hole_off() { command_receipts(starts().filter(|s| s.off == 0)); }
#[test]
fn commands_with_pattern_off() { command_receipts(starts().filter(|s| s.off == 1)); }
#[test]
fn commands_with_mirror_off() { command_receipts(starts().filter(|s| s.off == 2)); }

#[test]
fn commands_while_checking() { command_receipts(std::iter::once(CHECKING)); }

/// Include the original positive controls. The matrix starts with one row
/// already off, so it cannot on its own cover the first suppression or an
/// enable that leaves the enabled repeat idle.
#[test]
fn first_suppression_history_and_enabling_over_an_off_seed() {
    for i in 0..3 {
        let mut c = Cell::new();
        let row = c.rows[i];
        let mirror = c.rows[2];
        c.pick(row);
        checked(&mut c, "suppress", Some(row), |c| c.run(Command::Suppress(true)));
        checked(&mut c, "undo suppression", None, |c| c.run(Command::Undo));
        checked(&mut c, "redo suppression", None, |c| c.run(Command::Redo));
        c.pick(row);
        checked(&mut c, "enable", Some(row), |c| c.run(Command::Suppress(false)));
        checked(&mut c, "undo enable", None, |c| c.run(Command::Undo));
        if row != mirror { c.off(mirror); }
        c.pick(mirror);
        checked(&mut c, "enable mirror", Some(mirror), |c| c.run(Command::Suppress(false)));
    }
}

/// Rolled rows have locked panels. Put another chain in the same stock, below
/// the rollback, so the controls are really available without ending rollback.
fn panel_part(start: Start, whole: bool) -> (Cell, [ItemId; 3], ItemId) {
    let (mut doc, mut panel, other) = command_part();
    let rows = if start.before.is_some() {
        add_chain(&mut doc, panel[2], -10.)
    } else if start.checking {
        // Use the other part's editable controls. Whole body on the
        // checked Mirror itself would remove the required idle start.
        let checked = panel;
        doc.set_shape(other, Shape::Box { width: 80., height: 20., depth: 40. });
        doc.set_position(other, [0.; 3]);
        panel = add_chain(&mut doc, other, 10.);
        checked
    } else { panel };
    if whole { assert!(doc.set_whole_body(panel[2], true)); }
    assert!(doc.set_suppressed(rows[start.off], true));
    (start.open(doc, rows), panel, other)
}

impl Cell {
    fn panel(&mut self, id: ItemId) {
        self.app.pick_tree_row(&mut self.cx, id, false, false, false);
        self.settle();
        let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while self.app.hole_coordinate_pending(id, Field::Size(2)) {
            assert!(std::time::Instant::now() < end, "waiting for the face of Hole {id}");
            self.app.take_built(&mut self.cx);
            std::thread::yield_now();
        }
        assert!(self.app.ui.widget(&self.cx, ids!(props)).visible(), "locked panel {id}");
    }
}

#[test]
fn property_receipts_follow_the_document() { property_receipts(starts()); }

#[test]
fn controls_while_checking() { property_receipts(std::iter::once(CHECKING)); }

fn property_receipts(starts: impl Iterator<Item = Start>) {
    let controls: Vec<_> = BOXES.iter().filter(|(_, r)| *r == Reach::Drive).map(|(name, _)| *name).collect();
    let mut cells = 0;
    let mut count = 0;
    for start in starts {
        count += 1;
        for &name in &controls {
            let what = format!("{start:?} {name}");
            let (mut c, [hole, pattern, mirror], _) = panel_part(start, name == "whole_body");
            let row = match name {
                "whole_body" | "keep_original" => mirror,
                "pattern_second" => pattern,
                "centre_hole" | "from_edges" | "hole_points" => hole,
                _ => panic!("no driver for {name}"),
            };
            c.panel(row);
            start.begin(&mut c, false);
            assert!(c.app.ui.widget(&c.cx, &[LiveId::from_str(name)]).visible(), "{what}");
            checked(&mut c, &what, None, |c| {
                if row == hole { c.press(name); c.built(&what); }
                else { c.tick(row, name, name == "pattern_second"); }
            });
            cells += 1;
        }
    }
    println!("{} controls x {count} starts = {cells}", controls.len());
}

fn type_value(c: &mut Cell, key: LiveId, exit: FieldExit) {
    use makepad_widgets::TextInputAction;
    let input = c.app.ui.text_input(&c.cx, &[key]);
    let action = match exit {
        FieldExit::Return(text) => {
            c.app.type_into_field(&input, &mut c.cx, &text);
            TextInputAction::Returned(text, Default::default())
        }
        FieldExit::Blur(text) => {
            c.app.type_into_field(&input, &mut c.cx, &text);
            TextInputAction::KeyFocusLost
        }
        FieldExit::Escape => {
            c.app.type_into_field(&input, &mut c.cx, "discard me");
            TextInputAction::Escaped
        }
    };
    let actions = c.cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), action));
    c.app.handle_actions(&mut c.cx, &actions);
}

fn field_kinds() -> Vec<&'static str> {
    FIELDS.iter().filter(|(_, r)| *r == Reach::Drive).map(|(name, _)| *name).collect()
}

fn exits() -> [(&'static str, FieldExit); 3] {
    [("Return", FieldExit::Return("7".into())), ("Blur", FieldExit::Blur("8".into())), ("Escape", FieldExit::Escape)]
}

fn check_field(c: &mut Cell, name: &str, what: &str, exit: FieldExit) {
    let key = c.app.s.shown_fields.iter().find(|(_, f, _)| field_name(*f) == name)
        .unwrap_or_else(|| panic!("missing {what}")).0;
    checked(c, what, None, |c| type_value(c, key, exit));
}

#[test]
fn fields_while_checking() {
    let mut cells = 0;
    for name in field_kinds() {
        for (label, exit) in exits() {
            // Each exit needs its own check, including Escape. Use Box 2
            // so returning 7 changes the width even after narrowing Box 1.
            let (mut doc, rows, other) = command_part();
            assert!(doc.set_suppressed(rows[1], true));
            let mut c = CHECKING.open(doc, rows);
            if name == "PartName" { c.run(Command::PickHeading(other, false)); }
            else { c.panel(other); }
            CHECKING.begin(&mut c, false);
            check_field(&mut c, name, &format!("checking {name} {label}"), exit);
            cells += 1;
        }
    }
    println!("{} field kinds x {} exits while checking = {cells}", field_kinds().len(), exits().len());
}

#[test]
fn field_receipts_follow_the_document() {
    let mut fields = field_kinds();
    fields.sort_by_key(|name| *name == "PartName");
    let mut cells = 0;
    for start in starts() {
        for (label, exit) in exits() {
            let (mut doc, rows, other) = command_part();
            let stock = doc.inputs_of(rows[0])[0].id;
            assert!(doc.set_suppressed(rows[start.off], true));
            let mut c = start.open(doc, rows);
            // Box 1 is editable on either side of the bar. The rolled part's
            // heading is locked. Pick the second heading last and check its
            // own receipt before typing, since this pick ends rollback.
            c.panel(stock);
            for &name in &fields {
                let what = format!("{start:?} {name} {label}");
                start.check(&c);
                if name == "PartName" {
                    let heading = if start.before.is_some() { other } else { rows[2] };
                    checked(&mut c, &format!("{what} heading"), None, |c| c.run(Command::PickHeading(heading, false)));
                }
                check_field(&mut c, name, &what, exit.clone());
                cells += 1;
            }
        }
    }
    println!("{} field kinds x 3 exits x {} starts = {cells}", fields.len(), starts().count());
}

/// Exercise every slot on the four original panels as well, including choice
/// fields (the type of Hole, axis and mirror plane).
#[test]
fn every_shown_field_has_a_receipt_cell() {
    for start in starts() {
        let (mut c, rows, _) = panel_part(start, false);
        for (id, heading) in rows.into_iter().map(|id| (id, false)).chain([(rows[2], true)]) {
            if heading {
                if start.before.is_some() { continue; } // second heading exercised above
                c.run(Command::PickHeading(id, false));
            } else { c.panel(id); }
            for (key, field, shown) in c.app.s.shown_fields.clone() {
                start.check(&c);
                let kind = &c.app.s.doc.item(id).unwrap().kind;
                let choices = field_choices::Choices::for_field(kind, field);
                let text = if let Some(choices) = choices {
                    choices.labels(&c.app.s.doc, &shown).into_iter().find(|s| *s != shown).unwrap()
                } else if matches!(field, Field::Name | Field::PartName) { format!("{shown} b") }
                else { shown.parse::<f64>().map_or("1".into(), |value| format!("{}", value + 1.)) };
                let what = format!("{start:?} {id} {} {shown} to {text}", field_name(field));
                checked(&mut c, &what, None, |c| type_value(c, key, FieldExit::Return(text)));
            }
        }
    }
}

/// N-255. Rename before suppression and while off. Exercise the oracle even
/// when no worker answer was needed to change the caption.
#[test]
fn seed_names_are_not_marks() {
    let mut cells = 0;
    for name in ["waiting room", "failed attempt", "is suppressed)"] {
        for start in starts() {
            let (mut doc, rows) = chain();
            let id = rows[start.off];
            doc.rename_row(id, name).unwrap();
            assert!(doc.set_suppressed(id, true));
            let mut c = start.open(doc, rows);
            for text in [name.to_owned(), format!("{name} again")] {
                if c.app.s.doc.item(id).unwrap().name != text {
                    c.app.s.doc.rename_row(id, &text).unwrap();
                    c.app.document_changed(&mut c.cx);
                    c.settle();
                }
                start.check(&c);
                health_table::notices::check(&c.app, &c.app.ui.label(&c.cx, ids!(status)).text());
                for &repeat in &rows[start.off + 1..] {
                    let row = c.app.s.tree_rows().into_iter().find(|r| !r.heading && r.id == repeat).unwrap();
                    if start.before.is_some() { assert_eq!(row.mark, Mark::RolledBack); }
                    else {
                        assert_eq!(row.mark, Mark::Idle(id));
                        assert_eq!(row.name, format!("{} ({text} is suppressed)", c.app.s.doc.item(repeat).unwrap().name));
                    }
                }
                cells += 1;
            }
        }
    }
    println!("{cells} seed-name checks");
}
