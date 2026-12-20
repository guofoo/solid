//! Law U (h), N-618 and N-623. Use the field and the file as independent
//! witnesses. In particular never correct a failed Undo before the retry.
use super::*;
use crate::{edit_gate::Input, sketch_copies::CopyTool, sketch_ui::picking::PickCommand, SketchTool};
use crate::panel_text::{COPY_FIELDS, PICK_FORM_FIELDS, SIZE_FIELD};
use crate::dimensions::Pick;

fn replace(v: &mut Visit, value: &str) {
    v.send(key(KeyCode::KeyA, primary(false)));
    if value.is_empty() { v.send(key(KeyCode::Backspace, Default::default())); }
    else { v.send(text(value)); }
    assert_eq!(v.input.text(), value);
}

fn draft(v: &mut Visit, first: &str, second: &str) {
    back(v, Way::Click);
    replace(v, first);
    replace(v, second);
}

fn undo(v: &mut Visit) -> String {
    back(v, Way::Click);
    v.undo();
    v.input.text()
}

fn blur(v: &mut Visit) {
    v.cx.set_key_focus_from_user(Area::Empty);
    v.flush();
}

fn hit(v: &mut Visit, at: [f64; 2]) {
    blur(v);
    sketch_click(&mut v.app, &mut v.cx, at);
    v.flush();
}

#[derive(Default)]
struct Table {
    cells: usize,
    faults: Vec<String>,
}
impl Table {
    fn check(&mut self, name: impl std::fmt::Display, why: &str, got: &str, want: &str, file: String, hand: String) {
        self.cells += 1;
        let row = format!("{name}\t{why}\t{got:?}\t{want:?}\t{file}\t{hand}");
        println!("LAW-U-H\t{row}");
        if got != want || file != hand { self.faults.push(row); }
    }
    fn finish(self) {
        eprintln!("LAW-U-H {} cells, {} broken", self.cells, self.faults.len());
        assert!(self.faults.is_empty(), "{:#?}", self.faults);
    }
}

// Include each of the earlier table's routes. The form lists determine
// membership, including the disk's asynchronous refusal.
#[test]
fn law_u_h_forms() {
    let mut table = Table::default();
    let fields = [SIZE_FIELD, PICK_FORM_FIELDS, COPY_FIELDS, &[live_id!(conflict_name)]].concat();
    for field in fields {
        assert!(FORMS.iter().any(|f| f.key() == field));
        for (form, exit, bad, first) in refusals().into_iter().filter(|(f, ..)| f.key() == field) {
            let mut v = form.open();
            let entry = first.map(str::to_owned).unwrap_or_else(|| v.input.text());
            if bad == "taken.solid" { std::fs::write(v.place.join(bad), "taken").unwrap(); }
            draft(&mut v, &entry, bad);
            let revision = v.app.s.doc.revision();
            refuse(&mut v, form, exit);
            assert_eq!(v.app.s.doc.revision(), revision);
            let why = v.app.status_text();
            let got = undo(&mut v);
            form.exit(&mut v);
            let (bytes, file) = form.written(&mut v);
            if form == Form::ConflictName && !bytes.is_empty() {
                let doc = Document::from_json(&bytes).unwrap();
                assert_eq!(doc.items()[0].name, "Sphere 1");
            }
            table.check(format!("{form:?} {exit:?} {bad}"), &why, &got, &entry, file, form.wanted(first));
        }
    }
    table.finish();
}

fn tool(v: &mut Visit, command: SketchCommand) {
    assert!(v.app.command(&mut v.cx, Command::Sketch(command)));
    v.flush();
}

fn draw_cell(t: &mut Table, which: SketchTool, finding: &str, bad: &str, by_click: bool, wheel: bool) {
    use SketchTool::*;
    let mut v = Form::SketchSize.open();
    let (first, target) = match which {
        Line => ("7", [30., 15.]),
        Circle => ("7", [-30., 10.]),
        Rectangle | CentreRectangle => ("30 20", [40., -30.]),
        Slot => ("7", [40., -30.]),
        _ => unreachable!(),
    };
    if which != Line {
        tool(&mut v, SketchCommand::Tool(which));
        let start = match which {
            Circle => [-40., 10.], CentreRectangle => [10., -20.], _ => [10., -10.],
        };
        hit(&mut v, start);
        if which == Slot { hit(&mut v, [40., -10.]); }
    }
    draft(&mut v, first, bad);
    let revision = v.app.s.doc.revision();
    if by_click { hit(&mut v, target); } else { v.leave(Door::Return); }
    let why = v.app.status_text();
    assert_eq!(v.app.s.doc.revision(), revision);
    assert_eq!(v.input.text(), bad, "{why}");
    if wheel {
        let window_id = v.app.ui.window(&v.cx, ids!(main_window)).window_id().unwrap();
        v.send(Event::Scroll(makepad_widgets::makepad_platform::event::finger::ScrollEvent {
            window_id, scroll: dvec2(0., 120.), abs: dvec2(640., 400.), modifiers: Default::default(),
            handled_x: Default::default(), handled_y: Default::default(), is_mouse: true, time: 0., phase: Default::default(),
        }));
    }
    let got = undo(&mut v);
    hit(&mut v, target);
    if which == Line { v.app.sketch_key(&mut v.cx, KeyCode::Escape, false); }
    answered(&mut v, Form::SketchSize);
    let (bytes, points_read) = Form::SketchSize.written(&mut v);
    let doc = Document::from_json(&bytes).unwrap();
    let (file, hand) = match which {
        Line => (points_read, points(&[(0., 0.), (0., 0.), (6.261, 3.130)])),
        Circle => (radii(&doc), "arcs [] circles [3.500]".into()),
        Slot => (radii(&doc), "arcs [3.500 3.500] circles []".into()),
        Rectangle | CentreRectangle => {
            let g = doc.sketch_geometry(v.app.s.editor.as_ref().unwrap().id).unwrap();
            let span = |i: usize| {
                let numbers = g.points.iter().map(|(_, p)| p[i]);
                numbers.clone().fold(f64::NEG_INFINITY, f64::max) - numbers.fold(f64::INFINITY, f64::min)
            };
            (format!("{:.3} x {:.3}", span(0), span(1)), "30.000 x 20.000".into())
        }
        _ => unreachable!(),
    };
    let route = if by_click { "click" } else if wheel { "Return wheel" } else { "Return" };
    t.check(format!("{finding} {which:?} {route} {bad}"), &why, &got, first, file, hand);
}

#[test]
fn law_u_h_drawing() {
    use SketchTool::*;
    let mut t = Table::default();
    for which in SketchTool::ALL {
        let (finding, zero) = match which {
            Line => ("F1", "0"),
            Circle => ("F4", "0"),
            Rectangle | CentreRectangle => ("F5", "0 20"),
            Slot => ("F6", "0"),
            Path | Centreline | Point | Trim => { ignored_click(&mut t, which, false); continue; }
            Pick | Dimension => continue, // projected picks in ask_ends::undo
        };
        for bad in [zero, "abc"] {
            for by_click in [true, false] { draw_cell(&mut t, which, finding, bad, by_click, false); }
        }
    }
    draw_cell(&mut t, Line, "wheel", "0", false, true);
    ignored_click(&mut t, Path, true);
    t.finish();
}

// No second sized act to retry here. Finish and save the geometry
// actually made by the click that had Size in hand.
fn ignored_click(t: &mut Table, which: SketchTool, arc: bool) {
    use SketchTool::*;
    let mut v = Form::SketchSize.open();
    tool(&mut v, SketchCommand::Tool(which));
    if arc { tool(&mut v, SketchCommand::Arc); }
    let start = [10., 10.];
    let end = [40., 20.];
    let id = v.app.s.editor.as_ref().unwrap().id;
    if which == Trim {
        v.app.s.doc.sketch_add_path(id, start, &[solid_engine::Segment::Line { to: end }], &[]).unwrap();
        v.app.document_changed(&mut v.cx);
    } else if which != Point { hit(&mut v, start); }
    draft(&mut v, "7", match which { Centreline => "abc", Trim | Point => "9", _ => "0" });
    hit(&mut v, if which == Trim { [25., 15.] } else { end });
    let why = v.app.status_text();
    let got = undo(&mut v);
    blur(&mut v);
    if which != Path || arc { v.app.sketch_key(&mut v.cx, KeyCode::Escape, false); }
    answered(&mut v, Form::SketchSize);
    let (bytes, _) = Form::SketchSize.written(&mut v);
    let doc = Document::from_json(&bytes).unwrap();
    let g = doc.sketch_geometry(id).unwrap();
    let actual = points(&g.points.iter().map(|(_, [x, y])| (*x, *y)).collect::<Vec<_>>());
    let hand = if arc { points(&[]) } else if which == Point { points(&[(40., 20.)]) }
        else { points(&[(10., 10.), (40., 20.)]) };
    t.check(if arc { "Arc second".into() } else { format!("{which:?}") }, &why, &got, "7", actual, hand);
}

#[test]
fn law_u_h_picks() {
    let mut t = Table::default();
    for cmd in [PickCommand::Fillet, PickCommand::Copy(CopyTool::Offset)] {
        let (form, selected, wrong, button, bad, finding) = match cmd {
            PickCommand::Fillet => (Form::FilletPicked, Form::FilletSelected, [0., 35.], ids!(sketch_fillet), "80", "F7"),
            PickCommand::Copy(CopyTool::Offset) => (Form::OffsetPicked, Form::OffsetSelected, [20., 20.], ids!(sketch_offset), "0", "F9"),
            PickCommand::Copy(CopyTool::Mirror | CopyTool::Ring | CopyTool::Row)
            | PickCommand::Convert | PickCommand::Relation(_) => unreachable!("not immediate size commands"),
        };
        for (name, second) in [("F2 missing", "9"), ("F2 missing", "abc"), (finding, "9"),
            ("button", "9"), ("geometry", bad), ("miss", "9"), ("blank", "")] {
            if name == "blank" && form == Form::FilletPicked { continue; }
            let mut v = if name == "button" {
                let mut v = selected.open();
                v.app.s.editor.as_mut().unwrap().picked.clear();
                hit(&mut v, wrong);
                v
            } else { form.open() };
            draft(&mut v, "7", second);
            let revision = v.app.s.doc.revision();
            match name {
                "button" => press_with_focus(&mut v, button),
                "F2 missing" => v.leave(Door::Return),
                "geometry" | "blank" => hit(&mut v, form.pick_at()),
                "miss" => hit(&mut v, [90., 90.]),
                _ => hit(&mut v, wrong),
            }
            let why = v.app.status_text();
            if name == finding { assert!(why.contains("does not fit"), "{why}"); }
            assert_eq!(v.app.s.doc.revision(), revision, "{name} {cmd:?}: {why}");
            let got = undo(&mut v);
            blur(&mut v);
            if name == "button" && form == Form::OffsetPicked {
                // The button rejected a point, leaving a pending copy.
                v.app.s.editor.as_mut().unwrap().picked.clear();
                hit(&mut v, form.pick_at());
                press_with_focus(&mut v, button);
            } else if form == Form::OffsetPicked && matches!(name, "geometry" | "blank") {
                v.app.sketch_key(&mut v.cx, KeyCode::ReturnKey, false);
            } else { form.exit(&mut v); }
            answered(&mut v, form);
            let (_, file) = form.written(&mut v);
            let name = if name == "button" && cmd == PickCommand::Fillet { "F8" } else { name };
            t.check(format!("{name} {cmd:?} {second}"), &why, &got, "7", file, form.wanted(Some("7")));
        }
    }
    t.finish();
}

fn size(v: &mut Visit) {
    v.key = SIZE_FIELD[0];
    v.widget = v.app.ui.widget(&v.cx, &[v.key]);
    v.input = v.app.ui.text_input(&v.cx, &[v.key]);
}

fn gated(t: &mut Table, input: Input, after_undo: bool) {
    let (form, name) = match input {
        Input::Click(_) => (Form::GateSize, "Line click"),
        Input::TypedSize => (Form::GateSize, "Line Return"),
        Input::Command(SketchCommand::Copy(CopyTool::Offset)) => (Form::GateRow, "Offset button"),
        Input::Pick => (Form::GateRow, "Offset pick"),
        Input::Picks => (Form::GateRow, "Offset Return"),
        Input::Command(_) => unreachable!("ApplyPattern in forms"),
        Input::Delete | Input::Key(_) | Input::Drag | Input::Field(_) => unreachable!("no unheld field"),
    };
    let mut v = form.open();
    if form == Form::GateRow {
        press_with_focus(&mut v, ids!(copy_cancel));
        let g = v.app.s.doc.sketch_geometry(GUIDE_SKETCH).unwrap();
        let circle = g.curves.iter().find_map(|&(k, c)| match c {
            solid_engine::Curve::Circle { center, .. } if g.points.contains(&(center, [40., -35.])) => Some(k),
            _ => None,
        }).unwrap();
        let selected = matches!(input, Input::Command(_));
        v.app.s.editor.as_mut().unwrap().picked = if selected { vec![Pick::Curve(circle)] } else { vec![] };
        v.app.document_changed(&mut v.cx);
        if !selected { press_with_focus(&mut v, ids!(sketch_offset)); }
        size(&mut v);
    }
    draft(&mut v, "7", "9");
    if after_undo { press_with_focus(&mut v, ids!(undo)); }
    v.app.s.nested_builds.unchecked.insert(GUIDE_SKETCH);
    match input {
        Input::TypedSize | Input::Picks => if after_undo { v.app.sketch_key(&mut v.cx, KeyCode::ReturnKey, false); }
            else { v.send(key(KeyCode::ReturnKey, Default::default())); },
        Input::Command(_) => press_with_focus(&mut v, ids!(sketch_offset)),
        Input::Click(_) => hit(&mut v, form.line().1),
        Input::Pick => hit(&mut v, [44., -35.]),
        _ => unreachable!(),
    }
    let why = v.app.status_text();
    assert!(why.contains("Checking support edges"), "{name} {why}");
    v.app.s.nested_builds.unchecked.remove(&GUIDE_SKETCH);
    let got = undo(&mut v);
    let want = if after_undo { "9" } else { "7" };
    let (file, hand) = if form == Form::GateSize {
        form.exit(&mut v);
        (form.written(&mut v).1, form.wanted(Some(want)))
    } else {
        if matches!(input, Input::Command(_)) { press_with_focus(&mut v, ids!(sketch_offset)); }
        else { hit(&mut v, [44., -35.]); }
        answered(&mut v, form);
        let doc = Document::from_json(&form.written(&mut v).0).unwrap();
        let g = doc.sketch_geometry(GUIDE_SKETCH).unwrap();
        let mut radii = g.curves.iter().filter_map(|(_, c)| match c {
            solid_engine::Curve::Circle { center, radius } if g.points.contains(&(*center, [40., -35.])) => Some(*radius),
            _ => None,
        }).collect::<Vec<_>>();
        radii.sort_by(f64::total_cmp);
        (format!("{radii:?}"), if after_undo { "[4.0, 13.0]" } else { "[4.0, 11.0]" }.into())
    };
    t.check(format!("F3 {name} toolbar Undo={after_undo}"), &why, &got, want, file, hand);
}

#[test]
fn law_u_h_support() {
    let mut t = Table::default();
    for input in [Input::TypedSize, Input::Click(SketchTool::Line), Input::Command(SketchCommand::Copy(CopyTool::Offset)),
        Input::Pick, Input::Picks] {
        gated(&mut t, input, false);
        if !matches!(input, Input::Picks) { gated(&mut t, input, true); }
    }
    t.finish();
}

#[test]
fn law_u_h_departures() {
    let mut t = Table::default();
    for route in ["Tab", "Fit", "tree", "Escape"] {
        let mut v = Form::SketchSize.open();
        draft(&mut v, "7", "0");
        match route {
            "Tab" => v.leave(Door::Tab),
            "Fit" => press_with_focus(&mut v, ids!(view_fit)),
            "tree" => {
                blur(&mut v);
                let id = v.app.s.editor.as_ref().unwrap().id;
                click(&mut v.app, &mut v.cx, id, false, false, 1);
            }
            _ => v.leave(Door::Escape),
        }
        let why = v.app.status_text();
        let got = undo(&mut v);
        hit(&mut v, [30., 15.]);
        v.app.sketch_key(&mut v.cx, KeyCode::Escape, false);
        answered(&mut v, Form::SketchSize);
        let (bytes, _) = Form::SketchSize.written(&mut v);
        let doc = Document::from_json(&bytes).unwrap();
        let g = doc.sketch_geometry(v.app.s.editor.as_ref().unwrap().id).unwrap();
        let end = g.points.iter().any(|(_, p)| *p == [30., 15.]);
        let escaped = route == "Escape";
        t.check(route, &why, &got, if escaped { "" } else { "0" }, format!("{} {end}", g.curves.len()),
            if escaped { "1 true" } else { "0 false" }.into());
    }
    t.finish();
}

#[test]
fn law_u_h_open_forms() {
    let mut t = Table::default();
    for form in [Form::FilletRadius, Form::PatternCount, Form::RowCount] {
        for exit in form.exits() {
            let mut v = form.open();
            if form == Form::RowCount {
                press_with_focus(&mut v, ids!(copy_cancel));
                v.app.s.editor.as_mut().unwrap().picked.clear();
                press_with_focus(&mut v, ids!(sketch_row));
            } else { v.app.s.set_tool_rows(vec![]); }
            let first = if form == Form::FilletRadius { "3" } else { "4" };
            draft(&mut v, first, "5");
            let revision = v.app.s.doc.revision();
            refuse(&mut v, form, exit);
            assert_eq!(revision, v.app.s.doc.revision());
            let why = v.app.status_text();
            let got = undo(&mut v);
            if form == Form::RowCount {
                // At this zoom the 2 mm circle's centre takes precedence
                // within 8 / 3.288 mm. Pick just beyond it on the curve side.
                hit(&mut v, [18., 10.]);
                assert_eq!(v.app.s.editor.as_ref().unwrap().picked, [Pick::Curve(1)]);
            }
            else { click(&mut v.app, &mut v.cx, 1, false, false, 1); }
            form.exit(&mut v);
            let hand = if form == Form::RowCount { points(&[(15.,10.),(25.,10.),(35.,10.),(45.,10.)]) }
                else { form.wanted(Some(first)) };
            t.check(format!("{form:?} no pick {exit:?}"), &why, &got, first, form.written(&mut v).1, hand);
        }
    }
    let mut v = Form::FilletRadius.open();
    v.app.begin_feature_pick(&mut v.cx, crate::commands::picking::FeaturePicker::Cut);
    v.app.s.set_tool_rows(vec![1]);
    draft(&mut v, "12", "15");
    press_with_focus(&mut v, ids!(feature_pick_apply));
    let why = v.app.status_text();
    assert!(why.to_lowercase().contains("sketch"), "{why}");
    let got = undo(&mut v);
    press_with_focus(&mut v, ids!(feature_pick_apply));
    let doc = Document::from_json(&Form::FilletRadius.written(&mut v).0).unwrap();
    t.check("Extrude Cut body only", &why, &got, "12", format!("{} items", doc.items().len()), "1 items".into());
    t.finish();
}

#[test]
fn law_u_h_row() {
    let mut t = Table::default();
    for (form, first, bad, hand) in [
        (Form::RowSpacing, "14", "oops", points(&[(15.,10.), (29.,10.)])),
        (Form::RowCount, "4", "1", points(&[(15.,10.), (25.,10.), (35.,10.), (45.,10.)])),
        (Form::RowCount, "4", "x", points(&[(15.,10.), (25.,10.)])),
    ] {
        let mut v = form.open();
        draft(&mut v, first, if bad == "x" { "1" } else { bad });
        if bad == "x" { replace(&mut v, bad); }
        press_with_focus(&mut v, ids!(copy_apply));
        let why = v.app.status_text();
        let mut got = undo(&mut v);
        if bad == "x" {
            for _ in 0..2 { v.undo(); got.push_str(&v.input.text()); }
        }
        form.exit(&mut v);
        t.check(format!("Row {bad}"), &why, &got, if bad == "x" { "142" } else { first }, form.written(&mut v).1, hand);
    }
    t.finish();
}

#[test]
fn law_u_h_save() {
    let mut t = Table::default();
    for form in FORMS.into_iter().filter(|f| PICK_FORM_FIELDS.contains(&f.key()) || COPY_FIELDS.contains(&f.key()))
        .chain([Form::FilletPicked, Form::OffsetPicked]) {
        let (first, second) = match form {
            Form::RowDirection => ("Y", "X"),
            Form::PatternSpacing => ("90", "80"),
            Form::RowSpacing | Form::RowSecondSpacing => ("12", "13"),
            Form::RowCount | Form::RowSecondCount => ("3", "4"),
            Form::FilletPicked | Form::OffsetPicked => ("7", "9"),
            _ => ("2", "3"),
        };
        for door in [Door::Save, Door::CmdS] {
            let mut v = form.open();
            draft(&mut v, first, second);
            v.leave(door);
            let why = v.app.status_text();
            let path = v.app.s.path.as_ref().unwrap();
            let doc = Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
            assert_eq!(doc.items().len(), 1);
            assert_eq!(v.input.text(), second);
            let got = undo(&mut v);
            form.exit(&mut v);
            t.check(format!("{form:?} {door:?} unapplied"), &why, &got, first, form.written(&mut v).1, form.wanted(Some(first)));
        }
    }
    for door in [Door::Save, Door::CmdS] {
        let form = Form::FilletRadius;
        let mut v = form.open();
        draft(&mut v, "2", "3");
        v.leave(door);
        assert_eq!(v.input.text(), "3");
        back(&mut v, Way::Click);
        replace(&mut v, "-1");
        v.leave(door);
        let why = v.app.status_text();
        assert!(why.contains("Kept 3 mm"), "{why}");
        let got = undo(&mut v);
        form.exit(&mut v);
        t.check(format!("Invalid after {door:?}"), &why, &got, "3", form.written(&mut v).1, "radius 3".into());
    }
    t.finish();
}

// Hold the same draft and vary only the input presented to the gate.
// Unlike the end-to-end F3 rows, the retry is always the same ruler:
// a line on the guide, 7 or 9 mm according to the field the gate refused.
#[test]
fn law_u_h_input_kinds() {
    use crate::edit_gate::tests::{COPIES, RELATIONS};
    use SketchCommand as C;
    let mut t = Table::default();
    let mut inputs = vec![
        Input::Command(C::Fillet), Input::TypedSize, Input::Drag, Input::Delete,
        Input::Field(Field::Point(1, 0)), Input::Key(KeyCode::Delete),
    ];
    inputs.extend(SketchTool::ALL.into_iter().filter(|t| *t != SketchTool::Pick).map(Input::Click));
    inputs.extend(COPIES.map(|c| Input::Command(C::Copy(c))));
    inputs.extend(RELATIONS.into_iter().filter(|r| *r != crate::dimensions::Command::Dimension)
        .map(|r| Input::Command(C::Constrain(r))));
    for input in inputs {
        let mut v = Form::GateSize.open();
        draft(&mut v, "7", "9");
        blur(&mut v);
        v.app.s.nested_builds.unchecked.insert(GUIDE_SKETCH);
        assert!(v.app.refuse_unchecked_edit(&mut v.cx, input));
        let why = v.app.status_text();
        v.app.s.nested_builds.unchecked.remove(&GUIDE_SKETCH);
        let got = undo(&mut v);
        let want = match input {
            Input::Click(SketchTool::Dimension | SketchTool::Pick) => "9",
            Input::Command(C::Fillet | C::Copy(_)) | Input::Click(_) | Input::TypedSize => "7",
            Input::Command(_) | Input::Drag | Input::Delete | Input::Field(_) | Input::Key(_) => "9",
            Input::Pick | Input::Picks => unreachable!("needs an open form, covered by F3 and forms"),
        };
        let name = match input {
            Input::Command(c) => format!("{c:?}"),
            Input::Click(tool) => format!("{tool:?} click"),
            Input::Drag => "drag".into(), Input::Delete => "delete".into(),
            Input::Field(_) => "property".into(), Input::Key(_) => "key".into(),
            Input::TypedSize => "typed".into(),
            Input::Pick | Input::Picks => unreachable!(),
        };
        Form::GateSize.exit(&mut v);
        t.check(format!("gate {name}"), &why, &got, want, Form::GateSize.written(&mut v).1, Form::GateSize.wanted(Some(want)));
    }
    t.finish();
}

// Even an Apply which won't use Size reads it before dispatch. A
// missing pick must leave that text alone. No geometry was selected.
#[test]
fn law_u_h_other_pick_commands() {
    use crate::edit_gate::tests::RELATIONS;
    use crate::dimensions::Command as Relation;
    let mut t = Table::default();
    for command in RELATIONS.into_iter().filter(|r| *r != Relation::Dimension).map(PickCommand::Relation)
        .chain([PickCommand::Copy(CopyTool::Mirror), PickCommand::Convert]) {
        let (mut v, sketch_command) = match command {
            PickCommand::Relation(r) => (Form::SketchSize.open(), SketchCommand::Constrain(r)),
            PickCommand::Convert => (Form::GateSize.open(), SketchCommand::Part(crate::part_sketch::Action::Convert)),
            PickCommand::Copy(c) => (Form::SketchSize.open(), SketchCommand::Copy(c)),
            PickCommand::Fillet => unreachable!(),
        };
        tool(&mut v, sketch_command);
        let e = v.app.s.editor.as_ref().unwrap();
        assert_eq!(e.pick_session.as_ref().map(|p| p.command()), Some(command));
        let id = e.id;
        let revision = v.app.s.doc.revision();
        draft(&mut v, "7", "9");
        v.leave(Door::Return);
        let why = v.app.status_text();
        let got = undo(&mut v);
        v.leave(Door::Return);
        assert_eq!(revision, v.app.s.doc.revision());
        let form = if command == PickCommand::Convert { Form::GateSize } else { Form::SketchSize };
        let (bytes, figure) = form.written(&mut v);
        let (file, hand) = if form == Form::GateSize {
                // With no edit the solved display pose never replaces
                // the points stored on disk. Compare the whole geometry.
                let doc = Document::from_json(&bytes).unwrap();
                let geometry = |d: &Document| d.sketch_geometry(id).unwrap();
                assert_eq!(geometry(&doc), geometry(&guide()));
                (figure, "new points ".into())
            }
            else {
                let doc = Document::from_json(&bytes).unwrap();
                (doc.sketch_geometry(id).unwrap().curves.len().to_string(), "0".into())
            };
        t.check(format!("missing {command:?}"), &why, &got, "7", file, hand);
    }
    t.finish();
}

#[test]
fn law_u_h_first_point() {
    let mut t = Table::default();
    for which in SketchTool::ALL {
        let first = match which {
            SketchTool::Rectangle | SketchTool::CentreRectangle => "30 20",
            SketchTool::Line | SketchTool::Circle | SketchTool::Slot => "7",
            _ => continue,
        };
        for click in [false, true] {
            let mut v = Form::SketchSize.open();
            tool(&mut v, SketchCommand::Tool(which));
            draft(&mut v, first, "abc");
            if click { hit(&mut v, [10., 10.]); } else { v.leave(Door::Return); }
            let why = v.app.status_text();
            let got = undo(&mut v);
            if !click { hit(&mut v, [10., 10.]); }
            if which == SketchTool::Slot { hit(&mut v, [40., 10.]); }
            hit(&mut v, [40., 30.]);
            if which == SketchTool::Line { v.app.sketch_key(&mut v.cx, KeyCode::Escape, false); }
            answered(&mut v, Form::SketchSize);
            let doc = Document::from_json(&Form::SketchSize.written(&mut v).0).unwrap();
            let g = doc.sketch_geometry(v.app.s.editor.as_ref().unwrap().id).unwrap();
            let mut lengths: Vec<_> = g.curves.iter().filter_map(|(_, curve)| {
                let (a,b) = curve.ends()?;
                let at = |key| g.points.iter().find(|(i,_)| *i == key).unwrap().1;
                let (a,b) = (at(a), at(b));
                Some(format!("{:.3}", (a[0]-b[0]).hypot(a[1]-b[1])))
            }).collect();
            lengths.sort();
            let (file, hand) = match which {
                SketchTool::Line => (lengths.join(" "), "7.000"),
                SketchTool::Circle => (radii(&doc), "arcs [] circles [3.500]"),
                SketchTool::Slot => (radii(&doc), "arcs [3.500 3.500] circles []"),
                // Centre Rectangle also stores its construction diagonal, sqrt(1300).
                SketchTool::CentreRectangle => (lengths.join(" "), "20.000 20.000 30.000 30.000 36.056"),
                _ => (lengths.join(" "), "20.000 20.000 30.000 30.000"),
            };
            t.check(format!("{which:?} first point click={click}"), &why, &got, first, file, hand.into());
        }
    }
    t.finish();
}

// Widget replacement alone can hide a stale answer. As in the Line
// command control, also inspect the record before any new visit.
#[test]
fn ended_records() {
    for form in [Form::SketchSize, Form::FilletPicked, Form::FilletRadius] {
        let mut v = form.open();
        let first = if form == Form::FilletRadius { "2" } else { "7" };
        draft(&mut v, first, "-1");
        refuse(&mut v, form, Exit::Return);
        assert!(v.app.s.panel_text.field_refused(v.key), "{form:?} did not refuse");
        assert_eq!(undo(&mut v), first);
        form.exit(&mut v);
        assert!(!v.app.s.panel_text.field_refused(v.key), "{form:?} retained its refusal after taking the text");
        assert_eq!(form.written(&mut v).1, form.wanted(Some(first)));
    }
    let mut v = Form::FilletRadius.open();
    draft(&mut v, "3", "-1");
    refuse(&mut v, Form::FilletRadius, Exit::Return);
    assert!(v.app.s.panel_text.field_refused(v.key));
    v.leave(Door::CmdS);
    assert_eq!(v.input.text(), "2");
    assert!(!v.app.s.panel_text.field_refused(v.key), "Save restored 2 but retained the rejected Radius");

    let mut v = Form::FilletPicked.open();
    draft(&mut v, "7", "9");
    v.leave(Door::Return);
    assert!(v.app.s.panel_text.size_refused());
    let id = v.app.s.editor.as_ref().unwrap().id;
    v.app.s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [90., 40.], radius: 4. }).unwrap();
    back(&mut v, Way::Click);
    v.leave(Door::Return);
    assert!(v.app.status_text().contains("sketch changed"));
    assert!(!v.app.s.panel_text.size_refused(), "closing the stale pick session left Size refused");
}

#[test]
fn a_later_press_cannot_refuse_an_earlier_departure() {
    let mut v = Form::GateSize.open();
    draft(&mut v, "7", "9");
    blur(&mut v);
    v.app.s.nested_builds.unchecked.insert(GUIDE_SKETCH);
    v.send(key(KeyCode::ReturnKey, Default::default()));
    assert!(v.app.status_text().contains("Checking support edges"), "{}", v.app.status_text());
    v.app.s.nested_builds.unchecked.remove(&GUIDE_SKETCH);
    assert_eq!(undo(&mut v), "9", "a second press resurrected the departed field");
    Form::GateSize.exit(&mut v);
    assert_eq!(Form::GateSize.written(&mut v).1, Form::GateSize.wanted(Some("9")));
}
