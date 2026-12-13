//! seed1, round 3 (N-242, N-244): the one rule held by a table generated from the three lists
//! of what a person can do to a document: the commands (`Command`, `state.rs`), the panel's
//! boxes and buttons that are not commands (`property_actions`, `actions.rs`) and the typed
//! fields (`Field`, `fields.rs`, left by Return, Blur or Escape). Every entry is in one of four
//! places: it can leave a feature repeat idle that was not, and is driven on a Hole, a Linear
//! Pattern of it and a Mirror of that with each of the three off in turn; it cannot, and its
//! group's cell drives it and asserts nothing is added; it sends a command and is that
//! command's entry; or it is not driven here, with the reason. The same oracle reads every
//! cell: the rows the model says repeat nothing before and after the act (switched-off rows and
//! the rows the tree shows rolled back aside), and the bar must name exactly the new ones, after
//! what the act itself said, or say nothing of idle rows. The lists are read from the sources,
//! so an entry added to any of them that is in no place here fails `the_table_holds_every_entry`;
//! a new command also fails to compile in `entry`.
use super::*;
use crate::delete_question::DeleteAnswer;
use crate::patterns::PatternTool;
use solid_viewport::{Display, StandardView};

/// Box 1 80 x 20 x 40, Hole 1 on its top, Linear Pattern 1 of the Hole, Mirror 1 of that.
fn chain() -> (String, [ItemId; 3]) {
    let mut doc = Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0.; 3]);
    let hole = doc.hole(block, 4., Some(6.), FacePick { point: [20., 10., 10.], normal: [0., 1., 0.] }).unwrap();
    let pattern = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }).unwrap();
    let mirror = doc.mirror_with_mode(pattern, Plane3::Yz, 0., true, false).unwrap();
    (doc.to_json(), [hole, pattern, mirror])
}

struct Cell { cx: Cx, app: App, rows: [ItemId; 3] }

impl Cell {
    fn new() -> Self {
        let (file, rows) = chain();
        let (cx, app) = opened(&file);
        Self { cx, app, rows }
    }
    fn root(&self) -> ItemId { self.app.s.doc.roots().into_iter().find(|r| r.is_body()).unwrap().id }
    fn run(&mut self, command: Command) { self.app.command(&mut self.cx, command); }
    fn pick(&mut self, id: ItemId) { self.app.pick(&mut self.cx, Some(id), false); }
    fn settle(&mut self) { round(&mut self.app, &mut self.cx); }
    /// Switched off through the command, as the panel's box does it; the round settled.
    fn off(&mut self, id: ItemId) {
        self.pick(id);
        self.run(Command::Suppress(true));
        self.settle();
    }
    /// A new repeat's build taken.
    fn built(&mut self, what: &str) {
        let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while self.app.s.pending_pattern.is_some() {
            assert!(std::time::Instant::now() < end, "{what}: the repeat was not made");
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
        self.app.pick_tree_row(&mut self.cx, row, false, false, false);
        let path = [LiveId::from_str(name)];
        assert!(self.app.ui.widget(&self.cx, &path).visible(), "no {name} box on {row}'s panel");
        let uid = self.app.ui.check_box(&self.cx, &path).widget_uid();
        let actions = self.cx.capture_actions(|cx| cx.widget_action(uid, CheckBoxAction::Change(value)));
        self.app.handle_actions(&mut self.cx, &actions);
    }
}

/// The rows the model says repeat nothing, each with the row it waits on, in the document's
/// order: neither switched off nor shown rolled back on the tree.
fn idle(app: &App) -> Vec<(ItemId, ItemId)> {
    let rolled: Vec<ItemId> = app.s.tree_rows().into_iter().filter(|r| !r.heading && r.rolled_back).map(|r| r.id).collect();
    app.s.doc.items().iter().filter(|i| !i.suppressed && !rolled.contains(&i.id))
        .filter_map(|i| Some((i.id, app.s.doc.repeats_nothing_for(i.id)?))).collect()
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

/// The oracle: `act` on the cell, the round taken, and every take of the bar names exactly
/// the rows newly idle, once, or says nothing of idle rows. The words it named, if any.
fn checked(cell: &mut Cell, what: &str, subject: Option<ItemId>, act: impl FnOnce(&mut Cell)) -> Option<String> {
    // What the bar said before is not the act's: an act that says nothing leaves this.
    cell.app.status(&mut cell.cx, "Before the act");
    let before = idle(&cell.app);
    act(cell);
    let seen = round(&mut cell.app, &mut cell.cx);
    let words = addition(&cell.app, &before, &idle(&cell.app), subject);
    for (status, _) in &seen {
        match &words {
            Some(words) => {
                assert!(status == words || status.contains(&format!(". {words}")), "{what}: the bar does not say \"{words}\": {status}\n{seen:#?}");
                assert_eq!(status.matches("nothing while").count(), words.matches("nothing while").count(), "{what}: {status}");
            }
            None => assert!(!status.contains("nothing while") && !status.contains("repeat nothing") && !status.contains("repeats nothing"),
                "{what}: nothing became idle and the bar says: {status}\n{seen:#?}"),
        }
    }
    words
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
    assert!(idle(&c.app).is_empty());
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
    /// Can leave a repeat idle that was not: a cell with each row of the chain off in turn.
    Idles,
    /// Cannot: driven in its group's cell, which asserts nothing is added.
    Never(Group),
    /// A box or button that sends this command: driven as the command's entry.
    Sends(&'static str),
    /// Driven by a cell of its own elsewhere, named.
    Elsewhere(&'static str),
    /// Not driven, and why.
    Not(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Group { Adds, Removes, Builds, RollsBack, Selects, Looks, Replaces, Boxes, Typed }

const FORBIDDEN: &str = "a file panel or a write to disk, which the rules forbid here; it changes no row";
const PICKS: &str = "waits for an edge, face or point picked in the view, or a modifier's build; it adds or changes a finish, never a row's switch or a repeat's input";

/// The command list, each variant once and each variant of a list it carries.
fn commands(root: ItemId) -> Vec<Command> {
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
    all.extend([Command::Sketch(SketchCommand::Edit), Command::Duplicate, Command::Delete, Command::DeletePart]);
    all.extend([DeleteAnswer::All, DeleteAnswer::Alone, DeleteAnswer::No].map(Command::AnswerDelete));
    all.extend([Command::EditEdges, Command::FinishEdges, Command::CancelEdges, Command::TakeAwayLostEdge, Command::SelectAll,
        Command::Visibility(root, false), Command::Visibility(root, true), Command::Colour(root, [200, 40, 40]),
        Command::Pick(Some(root), false), Command::Pick(None, false), Command::PickHeading(root, false),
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
            Discard::New => Never(Group::Replaces),
            Discard::Open => Elsewhere("seed_off::opening_a_document_with_idle_repeats_says_nothing_of_them (the path the panel's answer takes)"),
            Discard::Recent(_) => Elsewhere("working_files::tests::a_recent_or_recovered_document_with_idle_repeats_says_nothing_of_them"),
            Discard::Recover => Elsewhere("working_files::tests::a_recent_or_recovered_document_with_idle_repeats_says_nothing_of_them"),
            Discard::Import => Not("a file panel; a STEP file comes in as a new document with no row switched off"),
            Discard::Reload => Not("only after a save conflict on disk; it swaps the document through replace_document, as Open does"),
            Discard::Close | Discard::Quit => Not("ends the window"),
            Discard::Backup => Not("deletes the recovery copy on disk; the document is not touched"),
        }),
        Command::Save => ("Save", Not(FORBIDDEN)),
        Command::SaveAs => ("SaveAs", Not(FORBIDDEN)),
        Command::ExportStl => ("ExportStl", Not(FORBIDDEN)),
        Command::ExportStep => ("ExportStep", Not(FORBIDDEN)),
        Command::Undo => ("Undo", Idles),
        Command::Redo => ("Redo", Idles),
        Command::Add(_) => ("Add", Never(Group::Adds)),
        Command::Combine(_) => ("Combine", Never(Group::Adds)),
        Command::Finish(_) => ("Finish", Not(PICKS)),
        Command::Pattern(_) => ("Pattern", Idles),
        Command::Suppress(_) => ("Suppress", Idles),
        Command::RemoveFeature => ("RemoveFeature", Never(Group::Removes)),
        Command::Rebuild(_) => ("Rebuild", Never(Group::Builds)),
        Command::RebuildSelected => ("RebuildSelected", Never(Group::Builds)),
        Command::RollBack => ("RollBack", Never(Group::RollsBack)),
        Command::RollForward => ("RollForward", Idles),
        Command::UsePick => ("UsePick", Not("places a Hole or a pattern's direction on a face picked in the view; no row's switch or repeat's input")),
        Command::Tool(_) => ("Tool", Never(Group::Looks)),
        Command::Sketch(_) => ("Sketch", Not("acts inside an open sketch (its tools, constraints, copies, features from it); none of its sub-commands switches a row off or changes a repeat's input")),
        Command::Duplicate => ("Duplicate", Idles),
        Command::Delete => ("Delete", Never(Group::Removes)),
        Command::DeletePart => ("DeletePart", Never(Group::Removes)),
        Command::AnswerDelete(_) => ("AnswerDelete", Never(Group::Removes)),
        Command::EditEdges => ("EditEdges", Not(PICKS)),
        Command::FinishEdges => ("FinishEdges", Not(PICKS)),
        Command::CancelEdges => ("CancelEdges", Not(PICKS)),
        Command::TakeAwayLostEdge => ("TakeAwayLostEdge", Not(PICKS)),
        Command::SelectAll => ("SelectAll", Never(Group::Selects)),
        Command::Visibility(..) => ("Visibility", Never(Group::Looks)),
        Command::Colour(..) => ("Colour", Never(Group::Looks)),
        Command::Pick(..) => ("Pick", Never(Group::Selects)),
        Command::PickHeading(..) => ("PickHeading", Never(Group::Selects)),
        Command::Part(..) => ("Part", Never(Group::Selects)),
        Command::Section => ("Section", Never(Group::Looks)),
        Command::Plane => ("Plane", Never(Group::Looks)),
        Command::Display(_) => ("Display", Never(Group::Looks)),
        Command::Fit => ("Fit", Never(Group::Looks)),
        Command::View(_) => ("View", Never(Group::Looks)),
        Command::Perspective => ("Perspective", Never(Group::Looks)),
    }
}

/// The panel's boxes and buttons in `property_actions`, by widget name.
const BOXES: &[(&str, Reach)] = &[
    ("rebuild", Reach::Sends("Rebuild")),
    ("suppressed", Reach::Sends("Suppress")),
    ("color0", Reach::Sends("Colour")), ("color1", Reach::Sends("Colour")), ("color2", Reach::Sends("Colour")),
    ("color3", Reach::Sends("Colour")), ("color4", Reach::Sends("Colour")), ("color5", Reach::Sends("Colour")),
    ("color6", Reach::Sends("Colour")), ("color7", Reach::Sends("Colour")),
    ("whole_body", Reach::Idles),
    ("keep_original", Reach::Never(Group::Boxes)),
    ("pattern_second", Reach::Never(Group::Boxes)),
    ("reverse_direction", Reach::Not("shown only on an Extrude or a Hole drilled at a sketch's points; it turns the cut over")),
    ("viewport", Reach::Not("not a box: the view, given the key focus when the Hole's point pick opens")),
    ("sketch_marks", Reach::Not("shows a sketch's marks in an open sketch; a way of looking, no row changes")),
    ("separate_body", Reach::Not("shown only on an Extrude made on a face; no row's switch or repeat's input")),
    ("both_sides", Reach::Not("shown only on an Extrude; no row's switch or repeat's input")),
    ("rib_flip", Reach::Not("shown only on a Rib; no row's switch or repeat's input")),
    ("cylinder_other_end", Reach::Not("a button shown only on a Hole in a round face; it moves the Hole")),
    ("from_edges", Reach::Not("a button that opens the Hole's edge pick, which waits for edges picked in the view")),
    ("hole_points", Reach::Not("a button that opens the Hole's point pick, which waits for points picked in the view")),
    ("centre_hole", Reach::Not("a button that needs the Hole's face shown by Use Pick; it moves the Hole")),
];

/// The typed fields, by the `Field` variant's name.
const FIELDS: &[(&str, Reach)] = &[
    ("Name", Reach::Never(Group::Typed)),
    ("Size", Reach::Never(Group::Typed)),
    ("Position", Reach::Never(Group::Typed)),
    ("PartName", Reach::Never(Group::Typed)),
    ("Density", Reach::Never(Group::Typed)),
    ("Driving", Reach::Not("a sketch dimension that drives a feature, shown on a feature made from a sketch; it changes a size")),
    ("Rotation", Reach::Never(Group::Typed)),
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

/// The widget names `property_actions` reads.
fn boxes_read(source: &str) -> Vec<String> {
    let start = source.find("fn property_actions").unwrap();
    let body = &source[start..start + source[start..].find("fn file_dialog_actions").unwrap()];
    body.split("ids!(").skip(1).map(|s| s[..s.find(')').unwrap()].to_owned()).collect()
}

/// seed1, round 3, item 1: every entry of the three lists has a place, read from the sources;
/// every place it names is real.
#[test]
fn the_table_holds_every_entry() {
    let mut named: Vec<&str> = commands(1).into_iter().map(|c| entry(c).0).collect();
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
    for exit in [FieldExit::Return(String::new()), FieldExit::Blur(String::new()), FieldExit::Escape] {
        // The exits a typed field is left by; each is driven in the typed cell.
        match exit { FieldExit::Return(_) | FieldExit::Blur(_) | FieldExit::Escape => {} }
    }
}

/// An act that can leave a repeat idle, with the chain's row `off` switched off first: the
/// setting up (not checked), then the act (checked). The row "it" names, if any.
fn drive_idles(cell: &mut Cell, what: &str, off: usize, act: Idle) -> Option<String> {
    let [_, _, mirror] = cell.rows;
    let row = cell.rows[off];
    match act {
        Idle::Command(Command::Suppress(true)) => checked(cell, what, Some(row), |c| { c.pick(row); c.run(Command::Suppress(true)); }),
        Idle::Command(Command::Suppress(false)) => {
            cell.off(row);
            if off < 2 { cell.off(mirror); }
            checked(cell, what, Some(mirror), |c| { c.pick(mirror); c.run(Command::Suppress(false)); })
        }
        Idle::Command(Command::Undo) => {
            cell.off(row);
            cell.pick(row);
            cell.run(Command::Suppress(false));
            cell.settle();
            checked(cell, what, None, |c| c.run(Command::Undo))
        }
        Idle::Command(Command::Redo) => {
            cell.off(row);
            cell.run(Command::Undo);
            cell.settle();
            checked(cell, what, None, |c| c.run(Command::Redo))
        }
        Idle::Command(Command::RollForward) => {
            cell.off(row);
            cell.pick(cell.rows[(off + 1).min(2)]);
            cell.run(Command::RollBack);
            cell.settle();
            checked(cell, what, None, |c| c.run(Command::RollForward))
        }
        Idle::Command(Command::Duplicate) => {
            cell.off(row);
            checked(cell, what, None, |c| { c.pick(mirror); c.run(Command::Duplicate); })
        }
        Idle::Command(Command::Pattern(tool)) => {
            // On the top of the chain: a row already repeated takes no repeat between it and its
            // repeat ("Insert before its seed or after Linear Pattern 1").
            cell.off(row);
            checked(cell, what, None, |c| {
                c.pick(mirror);
                c.run(Command::Pattern(tool));
                match tool {
                    PatternTool::Linear => {}
                    PatternTool::Circular => { assert!(c.app.s.circular_waiting(), "{what}"); c.press("axis_y"); }
                    PatternTool::Mirror => { assert!(c.app.s.mirror_waiting(), "{what}"); c.press("mirror_right"); }
                }
                c.built(what);
            })
        }
        Idle::Box("whole_body") => {
            cell.off(row);
            assert!(cell.app.s.doc.set_whole_body(mirror, true));
            cell.app.document_changed(&mut cell.cx);
            cell.settle();
            checked(cell, what, None, |c| c.tick(mirror, "whole_body", false))
        }
        other => panic!("{what}: {other:?} has no driver; give it one"),
    }
}

#[derive(Clone, Copy, Debug)]
enum Idle { Command(Command), Box(&'static str) }

/// seed1, round 3, item 1: each entry that can leave a repeat idle, with each row of the chain
/// off in turn. The bar names exactly the rows newly idle; each entry names some in at least
/// one of its cells (a cell that names none for every row off would hold nothing).
#[test]
fn every_act_that_can_leave_a_repeat_idle_names_exactly_the_rows_it_leaves() {
    let mut acts: Vec<(String, Idle)> = commands(1).into_iter().filter(|c| entry(*c).1 == Reach::Idles)
        .map(|c| (format!("{c:?}"), Idle::Command(c))).collect();
    acts.extend(BOXES.iter().filter(|(_, r)| *r == Reach::Idles).map(|(name, _)| (format!("the {name} box"), Idle::Box(name))));
    for (label, act) in acts {
        let mut named = Vec::new();
        for off in 0..3 {
            let mut cell = Cell::new();
            let what = format!("{label}, {} off", cell.app.s.doc.item(cell.rows[off]).unwrap().name);
            if let Some(words) = drive_idles(&mut cell, &what, off, act) { named.push(format!("{what}: {words}")); }
        }
        assert!(!named.is_empty(), "{label} left no repeat idle with any row of the chain off: its cells hold nothing");
        println!("{label}: {named:?}");
    }
}

/// A command that cannot leave a repeat idle, with Hole 1 off (so Linear Pattern 1 and Mirror 1
/// are idle) and what it needs set up.
fn drive_never(cell: &mut Cell, command: Command) {
    let [hole, pattern, mirror] = cell.rows;
    let what = format!("{command:?}");
    cell.off(hole);
    match command {
        Command::Combine(_) => {
            let other = cell.app.s.doc.add(ShapeKind::Box);
            cell.app.s.doc.set_position(other, [0., 0., 200.]);
            cell.app.document_changed(&mut cell.cx);
            cell.settle();
            let root = cell.root();
            cell.pick(root);
            cell.app.pick(&mut cell.cx, Some(other), true);
        }
        Command::RemoveFeature | Command::RollBack => cell.pick(pattern),
        Command::Delete | Command::DeletePart => cell.pick(mirror),
        Command::AnswerDelete(_) => {
            cell.pick(hole);
            cell.run(Command::Delete);
            assert!(cell.app.s.delete_question.is_some(), "{what}: Delete of Hole 1 asked nothing");
            cell.settle();
        }
        Command::Discard(Discard::New) => {
            checked(cell, &what, None, |c| {
                c.run(command);
                if c.app.s.confirm_discard.is_some() { c.run(command); }
            });
            assert!(cell.app.s.doc.items().is_empty(), "{what}: no new document");
            return;
        }
        _ => {}
    }
    checked(cell, &what, None, |c| c.run(command));
}

fn never_group(group: Group) {
    let root = Cell::new().root();
    let members: Vec<Command> = commands(root).into_iter().filter(|c| entry(*c).1 == Reach::Never(group)).collect();
    assert!(!members.is_empty(), "{group:?} has no command");
    for command in members {
        let mut cell = Cell::new();
        assert_eq!(cell.root(), root);
        drive_never(&mut cell, command);
    }
}

/// seed1, round 3, item 1: the groups of commands that cannot leave a repeat idle, each command
/// driven with Hole 1 off; nothing is added.
#[test]
fn commands_that_add_remove_or_build_add_nothing() {
    for group in [Group::Adds, Group::Removes, Group::Builds, Group::RollsBack, Group::Replaces] { never_group(group); }
}

#[test]
fn commands_that_select_or_look_add_nothing() {
    for group in [Group::Selects, Group::Looks] { never_group(group); }
}

/// The panel's boxes that cannot leave a repeat idle, each ticked or unticked on the row that
/// shows it, with Hole 1 off; nothing is added.
#[test]
fn boxes_that_cannot_leave_a_repeat_idle_add_nothing() {
    for (name, reach) in BOXES {
        if *reach != Reach::Never(Group::Boxes) { continue; }
        let mut cell = Cell::new();
        let [hole, pattern, mirror] = cell.rows;
        cell.off(hole);
        let (row, value) = match *name {
            "keep_original" => (mirror, false),
            "pattern_second" => (pattern, true),
            other => panic!("the {other} box has no row here; give it one"),
        };
        checked(&mut cell, &format!("the {name} box"), None, |c| c.tick(row, name, value));
    }
}

/// The typed fields of Hole 1 (off), Linear Pattern 1 and Mirror 1 (idle) and of the part's
/// heading: every field each panel shows, typed a new value and left by Return; Mirror 1's name
/// left by Blur and by Escape as well. Nothing is added; every field marked typed here is met.
#[test]
fn typed_fields_add_nothing() {
    let mut met: Vec<&str> = Vec::new();
    let mut cell = Cell::new();
    let [hole, pattern, mirror] = cell.rows;
    cell.off(hole);
    let root = cell.root();
    for (id, heading) in [(hole, false), (pattern, false), (mirror, false), (root, true)] {
        cell.app.pick_tree_row(&mut cell.cx, id, heading, false, false);
        for (key, field, shown) in cell.app.s.shown_fields.clone() {
            let text = match field {
                Field::Name | Field::PartName => format!("{shown} b"),
                _ => match shown.split_whitespace().next().and_then(|n| n.parse::<f64>().ok()) {
                    Some(value) => format!("{}", value + 1.),
                    None => continue,
                },
            };
            met.push(field_name(field));
            let what = format!("{} typed {text:?} on {id}", field_name(field));
            checked(&mut cell, &what, None, |c| {
                c.app.pick_tree_row(&mut c.cx, id, heading, false, false);
                let input = c.app.ui.text_input(&c.cx, &[key]);
                let actions = c.cx.capture_actions(|cx| cx.widget_action(input.widget_uid(),
                    makepad_widgets::TextInputAction::Returned(text.clone(), Default::default())));
                c.app.handle_actions(&mut c.cx, &actions);
            });
        }
    }
    for (exit, label) in [(makepad_widgets::TextInputAction::KeyFocusLost, "Blur"), (makepad_widgets::TextInputAction::Escaped, "Escape")] {
        checked(&mut cell, &format!("Mirror 1's name left by {label}"), None, |c| {
            c.app.pick_tree_row(&mut c.cx, mirror, false, false, false);
            let (key, ..) = c.app.s.shown_fields.iter().find(|(_, f, _)| *f == Field::Name).cloned().unwrap();
            let input = c.app.ui.text_input(&c.cx, &[key]);
            input.set_text(&mut c.cx, &format!("Mirror {label}"));
            let actions = c.cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), exit));
            c.app.handle_actions(&mut c.cx, &actions);
        });
    }
    met.sort();
    met.dedup();
    let marked: Vec<&str> = FIELDS.iter().filter(|(_, r)| *r == Reach::Never(Group::Typed)).map(|(n, _)| *n).collect();
    for name in &marked { assert!(met.contains(name), "{name} is marked typed here and no panel of the chain showed it: {met:?}"); }
    for name in &met { assert!(marked.contains(name), "{name} was typed and is not marked so"); }
}

