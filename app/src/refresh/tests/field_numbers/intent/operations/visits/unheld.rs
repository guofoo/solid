//! Law U (g) (fieldundo1 stage 3, N-468): a field that the panel's texts do not hold is under the
//! same law. A visit begins when the focus comes to it, with an empty history, however the focus
//! came; a text only waiting in a form (typed, not applied) stays in the field and a new visit
//! begins. The cells are generated from the list of those fields (`panel_text::UNHELD`, each
//! with its form opened as a person opens it): fields by the ways the focus comes back by what
//! follows (Undo once, to the end, Undo then Redo, Redo alone), then the form's own exit, and
//! each asserts on what was written (the saved file, the copy Save as a copy wrote), against a
//! control that leaves out what follows, and against the typed figure (a Fillet's radius, a
//! pattern's count, a row's points, a segment's length, the copy's path).
use super::*;
use crate::patterns::PatternTool;
use solid_viewport::{Snap, SolidViewportWidgetRefExt, ViewportAction};

/// A form whose text field the panel's texts do not hold, opened as a person opens it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Form {
    /// Fillet's Radius, command first on Box 1 (60 x 10 x 40): Return takes every edge.
    FilletRadius,
    /// Linear Pattern's Count, command first on Box 1: Return applies.
    PatternCount,
    /// Linear Pattern's Spacing, the same form: Return goes on to Count; Apply applies.
    PatternSpacing,
    /// The sketch bar's size with the Line tool, a line begun at the origin: a click on the
    /// drawing is its Return.
    SketchSize,
    /// The name for a copy when the file changed on disk under Save: Return saves the copy.
    ConflictName,
    /// A Sketch Row being made from a circle: Apply Row.
    RowCount,
    RowSpacing,
    RowDirection,
    RowSecondCount,
    RowSecondSpacing,
}
const FORMS: [Form; 10] = [
    Form::FilletRadius, Form::PatternCount, Form::PatternSpacing, Form::SketchSize, Form::ConflictName,
    Form::RowCount, Form::RowSpacing, Form::RowDirection, Form::RowSecondCount, Form::RowSecondSpacing,
];

/// A sketch's points as `written` reads them out of a saved file.
fn points(at: &[(f64, f64)]) -> String {
    let mut points: Vec<String> = at.iter().map(|(x, y)| format!("({x:.3}, {y:.3})")).collect();
    points.sort();
    format!("points {}", points.join(" "))
}

/// A click on the drawing where the pointer rests, as a hand makes it: the hover first.
fn sketch_click(app: &mut App, cx: &mut Cx, at: solid_engine::P2) {
    let view = app.ui.solid_viewport(cx, ids!(viewport));
    let reach = 8. / 3.288;
    for action in [ViewportAction::SketchHover { point: at, snap: Snap::Grid, reach },
        ViewportAction::SketchClick { point: at, raw: at, reach, snap: Snap::Grid, additive: false, double: false }] {
        let actions = cx.capture_actions(|cx| cx.widget_action(view.widget_uid(), action));
        app.handle_actions(cx, &actions);
    }
}

fn press(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let uid = app.ui.button(cx, path).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

impl Form {
    fn key(self) -> LiveId {
        match self {
            Form::FilletRadius => live_id!(feature_pick_value),
            Form::PatternCount => live_id!(feature_pick_count),
            Form::PatternSpacing => live_id!(feature_pick_value),
            Form::SketchSize => live_id!(sketch_size),
            Form::ConflictName => live_id!(conflict_name),
            Form::RowCount => live_id!(copy_count),
            Form::RowSpacing => live_id!(copy_spacing),
            Form::RowDirection => live_id!(copy_direction),
            Form::RowSecondCount => live_id!(copy_second_count),
            Form::RowSecondSpacing => live_id!(copy_second_spacing),
        }
    }

    /// What one visit types and takes back with Backspace, and whether at the start of the field
    /// (the field then shows what it showed). What the earlier visit's Undo would bring back is
    /// kept cheap to build: a Fillet of 1.2 (21 is more than the 10 mm plate takes, and 0.2 or 2.5
    /// round every edge of the box slowly), a pattern of 13.
    fn erased(self) -> (&'static str, bool) {
        match self {
            Form::FilletRadius => ("1.", true),
            Form::PatternCount => ("1", true),
            // Spacing starts empty (70 mm, the box's length and a gap); 90 keeps the boxes apart.
            Form::PatternSpacing => ("90", false),
            Form::SketchSize => ("7", false),
            Form::RowDirection => ("Y", false),
            _ => ("1", false),
        }
    }

    /// The text a visit types over the whole field, for the in-visit control (d).
    fn typed(self, place: &TempPlace) -> String {
        match self {
            Form::FilletRadius => "1.5".into(),
            Form::PatternCount => "4".into(),
            Form::PatternSpacing => "12".into(),
            Form::SketchSize => "7".into(),
            Form::ConflictName => place.join("copy.solid").to_string_lossy().into_owned(),
            Form::RowCount | Form::RowSecondCount => "3".into(),
            Form::RowSpacing | Form::RowSecondSpacing => "12".into(),
            Form::RowDirection => "Y".into(),
        }
    }

    /// The form opened, its field drawn and given the focus by a press.
    fn open(self) -> Visit {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let place = TempPlace::new("law-u-g");
        let path = place.join("case.solid");
        let json = include_str!("../../../../../../finish/reach_parts/box.solid").to_string();
        match self {
            Form::FilletRadius | Form::PatternCount | Form::PatternSpacing => {
                app.s.doc = Document::from_json(&json).unwrap();
                app.s.path = Some(path);
                app.document_changed(&mut cx);
                crate::refresh::tests::round(&mut app, &mut cx);
                if self == Form::FilletRadius {
                    click(&mut app, &mut cx, 1, false, false, 1);
                    assert!(app.command(&mut cx, Command::Finish(crate::Finish::Fillet)));
                } else {
                    assert!(app.command(&mut cx, Command::Pattern(PatternTool::Linear)));
                    click(&mut app, &mut cx, 1, false, false, 1);
                }
            }
            Form::SketchSize | Form::RowCount | Form::RowSpacing | Form::RowDirection | Form::RowSecondCount | Form::RowSecondSpacing => {
                app.s.path = Some(path);
                app.s.new_sketch(solid_engine::Plane::Xy);
                if self == Form::SketchSize {
                    // A line begun at the origin: the next click ends it, at the typed length
                    // when the field holds one.
                    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(crate::SketchTool::Line))));
                    sketch_click(&mut app, &mut cx, [0., 0.]);
                } else {
                    let id = app.s.editor.as_ref().unwrap().id;
                    app.s.doc.sketch_add(id, solid_engine::Outline::Circle { center: [15., 10.], radius: 2. }).unwrap();
                    app.s.editor.as_mut().unwrap().picked = vec![crate::dimensions::Pick::Curve(1)];
                    app.document_changed(&mut cx);
                    press(&mut app, &mut cx, ids!(sketch_row));
                    if matches!(self, Form::RowSecondCount | Form::RowSecondSpacing) {
                        app.ui.check_box(&cx, ids!(copy_grid)).set_active(&mut cx, true, Animate::No);
                        app.document_changed(&mut cx);
                    }
                }
            }
            Form::ConflictName => {
                let mut other = Document::new();
                other.save(&path).unwrap();
                app.open_from(&mut cx, path.clone());
                crate::tests::wait_for_file(&mut cx, &mut app);
                app.s.doc.add(solid_model::ShapeKind::Sphere);
                other.add(solid_model::ShapeKind::Box);
                other.save(&path).unwrap();
                app.save(&mut cx);
                crate::tests::wait_for_file(&mut cx, &mut app);
                assert!(app.ui.view(&cx, ids!(save_conflict)).visible(), "the conflict's choices");
                press(&mut app, &mut cx, ids!(conflict_save_as));
            }
        }
        let key = self.key();
        let widget = app.ui.widget(&cx, &[key]);
        let input = app.ui.text_input(&cx, &[key]);
        let target = UiCheckTarget::new(&mut cx);
        let shown = input.text();
        let mut v = Visit { cx, app, place, json, key, shown, widget, input, target, select: Select::Pattern };
        v.draw();
        v.give_focus(&v.widget.clone(), Way::Click);
        assert!(v.cx.has_key_focus(v.input.area()), "{self:?}: the field takes the focus");
        if self == Form::ConflictName {
            // Its form gives it empty, by the app's own focus: a path is typed first.
            let typed = self.typed(&v.place);
            v.send(text(&typed));
        }
        v.shown = v.input.text();
        v
    }

    /// The form's own exit, then the workers' answers.
    fn exit(self, v: &mut Visit) {
        match self {
            Form::FilletRadius | Form::PatternCount | Form::ConflictName => {
                if !v.cx.has_key_focus(v.input.area()) { back(v, Way::Click); }
                v.send(key(KeyCode::ReturnKey, Default::default()));
            }
            Form::PatternSpacing => {
                press(&mut v.app, &mut v.cx, ids!(feature_pick_apply));
                v.flush();
            }
            Form::SketchSize => {
                sketch_click(&mut v.app, &mut v.cx, [30., 20.]);
                // Escape keeps the open path, so that the file has the segment.
                v.app.sketch_key(&mut v.cx, KeyCode::Escape, false);
                v.flush();
            }
            _ => {
                press(&mut v.app, &mut v.cx, ids!(copy_apply));
                v.flush();
            }
        }
        answered(v, self);
    }

    /// What was written: the file saved after the exit, with the figure the form took read out
    /// of it; for the copy, which files Save as a copy wrote.
    fn written(self, v: &mut Visit) -> (String, String) {
        if self == Form::ConflictName {
            let copy = v.place.join("copy.solid");
            let wrong = v.place.join("copy.solid1");
            let figure = format!("copy {} copy.solid1 {}", copy.exists(), wrong.exists());
            let bytes = std::fs::read_to_string(&copy).unwrap_or_default();
            return (bytes, figure);
        }
        let path = v.app.s.path.clone().unwrap();
        if path.exists() { std::fs::remove_file(&path).unwrap(); }
        v.app.s.disk_version = None;
        v.app.s.open_document = None;
        assert!(v.app.command(&mut v.cx, Command::Save));
        v.flush();
        v.settle();
        let bytes = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{self:?}: {e}: {}", v.app.status_text()));
        let doc = Document::from_json(&bytes).unwrap();
        let figure = match self {
            Form::FilletRadius => doc.items().iter().find_map(|i| match &i.kind {
                solid_model::Kind::Fillet { radius, .. } => Some(format!("radius {radius}")),
                _ => None,
            }).unwrap_or_else(|| "no fillet".into()),
            Form::PatternCount | Form::PatternSpacing => doc.items().iter().find_map(|i| match &i.kind {
                solid_model::Kind::Pattern { pattern: solid_model::PatternKind::Linear { count, spacing, .. }, .. } => Some(format!("count {count} spacing {spacing}")),
                _ => None,
            }).unwrap_or_else(|| "no pattern".into()),
            _ => {
                let sketch = doc.items().iter().find(|i| crate::features::sketch(&doc, i.id).is_some()).map(|i| i.id);
                let at: Vec<(f64, f64)> = sketch.and_then(|id| doc.sketch_geometry(id))
                    .map(|g| g.points.iter().map(|(_, p)| (p[0], p[1])).collect()).unwrap_or_default();
                points(&at)
            }
        };
        (bytes, figure)
    }

    /// The figure the form must have taken when nothing was typed in the visit before its exit
    /// (the cross-visit cells) and when `typed` was typed in it (the in-visit control).
    fn wanted(self, typed: Option<&str>) -> String {
        match (self, typed) {
            (Form::FilletRadius, None) => "radius 2".into(),
            (Form::FilletRadius, Some(t)) => format!("radius {t}"),
            (Form::PatternCount | Form::PatternSpacing, None) => "count 3 spacing 70".into(),
            (Form::PatternCount, Some(t)) => format!("count {t} spacing 70"),
            (Form::PatternSpacing, Some(t)) => format!("count 3 spacing {t}"),
            (Form::ConflictName, _) => "copy true copy.solid1 false".into(),
            // The line from the origin ends where the click was, or at the typed length toward
            // it: 7 mm toward (30, 20) is (5.824, 3.883).
            (Form::SketchSize, None) => points(&[(0., 0.), (0., 0.), (30., 20.)]),
            (Form::SketchSize, Some(t)) => {
                let l = t.parse::<f64>().unwrap() / (30f64.hypot(20.));
                points(&[(0., 0.), (0., 0.), (30. * l, 20. * l)])
            }
            // A row of the 2 mm circle at (15, 10): two, 10 mm apart along X; a grid adds a
            // second row of two, 10 mm along Y.
            (Form::RowCount | Form::RowSpacing | Form::RowDirection, None) => points(&[(15., 10.), (25., 10.)]),
            (Form::RowSecondCount | Form::RowSecondSpacing, None) => points(&[(15., 10.), (25., 10.), (15., 20.), (25., 20.)]),
            (Form::RowCount, Some(_)) => points(&[(15., 10.), (25., 10.), (35., 10.)]),
            (Form::RowSpacing, Some(_)) => points(&[(15., 10.), (27., 10.)]),
            (Form::RowDirection, Some(_)) => points(&[(15., 10.), (15., 20.)]),
            (Form::RowSecondCount, Some(_)) => points(&[(15., 10.), (25., 10.), (15., 20.), (25., 20.), (15., 30.), (25., 30.)]),
            (Form::RowSecondSpacing, Some(_)) => points(&[(15., 10.), (25., 10.), (15., 22.), (25., 22.)]),
        }
    }
}

/// The form's answer, then the workers': the file, the feature's build (a Fillet, a pattern),
/// the display.
fn answered(v: &mut Visit, form: Form) {
    v.settle();
    let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while v.app.s.pending_feature_name().is_some() || v.app.input_is_held() {
        assert!(std::time::Instant::now() < until, "{form:?}: waiting for the feature: {}", v.app.status_text());
        v.app.handle_signal(&mut v.cx);
        std::thread::yield_now();
    }
    crate::refresh::tests::round(&mut v.app, &mut v.cx);
}

/// The focus comes back by `way`. A press is the focus the field's own press gives
/// (`set_key_focus_from_user`) without the press's mouse events: in this harness the field is
/// drawn alone, so those events reach the window behind it, and a Fillet form sent them never
/// finished building (measured 2026-12-18, 23:00).
fn back(v: &mut Visit, way: Way) {
    v.draw();
    let widget = v.widget.clone();
    match way {
        Way::Click => v.give_focus(&widget, Way::Click),
        _ => v.come_back(way),
    }
    assert!(v.cx.has_key_focus(v.input.area()), "back in the field by {way:?}");
}

/// One cross-visit cell: the visit types `erased` and takes it back, the focus goes
/// away with no key, comes back by `way`, `then` follows, and the form's exit is taken.
fn cross(form: Form, way: Option<Way>, then: Option<Then>) -> (String, Vec<String>, (String, String)) {
    let mut v = form.open();
    let (typed, at_start) = form.erased();
    let n = if at_start { 0 } else { v.input.text().len() };
    v.select(n);
    v.send(text(typed));
    for _ in 0..typed.len() {
        v.send(key(KeyCode::Backspace, Default::default()));
    }
    assert_eq!(v.input.text(), v.shown, "{form:?}: typed and taken back");
    let seen = if let Some(way) = way {
        v.cx.set_key_focus_from_user(Area::Empty);
        v.flush();
        v.draw();
        back(&mut v, way);
        then.map(|t| v.then(t)).unwrap_or_default()
    } else { vec![] };
    let shown = v.input.text();
    form.exit(&mut v);
    (shown, seen, form.written(&mut v))
}

/// The cross-visit cells of every field of the list, by every way back and every follow-up,
/// each against its control (the same visit and way back with nothing after it).
#[test]
fn law_u_g_across_visits() {
    // Every field of the door's list has its form here, but the placement of an attached
    // sketch, which is shown read only (disabled, `refresh_selection_panels`): nothing is typed.
    let placement = [live_id!(pos_x), live_id!(pos_y), live_id!(pos_z), live_id!(rot_x), live_id!(rot_y), live_id!(rot_z)];
    for key in crate::panel_text::UNHELD {
        assert!(FORMS.iter().any(|f| f.key() == key) || placement.contains(&key), "{key:?} of the door's list has no form here");
    }
    let (mut cells, mut faults) = (0, vec![]);
    for form in FORMS {
        let (_, _, (control, figure)) = cross(form, None, None);
        eprintln!("LAW-U-G control {form:?}: {}", &figure[..figure.len().min(160)]);
        let want = form.wanted(None);
        if figure != want {
            faults.push(format!("{form:?}: the control took {figure:?} for {want:?}"));
        }
        for way in WAYS {
            for then in THENS {
                cells += 1;
                let (shown, seen, (bytes, got)) = cross(form, Some(way), Some(then));
                if bytes != control {
                    faults.push(format!("{form:?} back by {way:?}, {then:?}: seen {seen:?}, shown {shown:?}: wrote {got} for {figure}"));
                }
            }
        }
    }
    for f in &faults {
        eprintln!("LAW-U-G {}", &f[..f.len().min(300)]);
    }
    eprintln!("LAW-U-G across visits: {cells} cells, {} faults", faults.len());
    assert!(faults.is_empty());
}

/// Inside one visit nothing changes (d): the whole field typed over, Cmd+Z, Cmd+Shift+Z, then
/// the form's exit writes what the same typing written at once writes.
#[test]
fn law_u_g_inside_one_visit() {
    let mut faults = vec![];
    for form in FORMS {
        let mut written = vec![];
        for steps in [0, 1] {
            let mut v = form.open();
            let typed = form.typed(&v.place);
            v.send(key(KeyCode::KeyA, primary(false)));
            v.send(text(&typed));
            if steps == 1 {
                v.undo();
                v.redo();
            }
            assert_eq!(v.input.text(), typed, "{form:?}");
            form.exit(&mut v);
            written.push(form.written(&mut v));
        }
        let want = form.wanted(Some(&form.typed(&TempPlace::new("law-u-g-name"))));
        if written[0] != written[1] || written[1].1 != want {
            faults.push(format!("{form:?}: {} then {}", written[0].1, written[1].1));
        }
    }
    for f in &faults { eprintln!("LAW-U-G inside {f}"); }
    eprintln!("LAW-U-G inside one visit: {} forms, {} faults", FORMS.len(), faults.len());
    assert!(faults.is_empty());
}

/// Law U (e) for these fields, sent as a person sends it: a refused draft is the same visit
/// and keeps its history wherever the focus went (N-457). A refused Return lets the focus go as
/// every Return does (`TextInput` keeps it only with `keep_focus_on_submit`); a press on Apply
/// Row takes it to the button (`press_with_focus`). Back in the field by a press, Cmd+Z brings
/// back the entry before the refused text, and the form's exit writes that entry.
#[test]
fn law_u_g_a_refused_entry() {
    let mut faults = vec![];
    for (form, refused, exit) in [(Form::FilletRadius, "-1", Exit::Return), (Form::PatternCount, "1", Exit::Return),
        (Form::RowDirection, "Q", Exit::Button(ids!(copy_apply)))] {
        let mut v = form.open();
        let first = v.shown.clone();
        v.send(key(KeyCode::KeyA, primary(false)));
        v.send(text(refused));
        match exit {
            Exit::Return => v.send(key(KeyCode::ReturnKey, Default::default())),
            Exit::Button(button) => press_with_focus(&mut v, button),
        }
        answered(&mut v, form);
        let kept = v.cx.has_key_focus(v.input.area());
        let waiting = v.input.text();
        back(&mut v, Way::Click);
        v.undo();
        let undone = v.input.text();
        form.exit(&mut v);
        let (_, figure) = form.written(&mut v);
        eprintln!("LAW-U-G refused {form:?}: {refused:?} refused by {exit:?}, focus kept {kept}, the field reads {waiting:?}, back by a press Cmd+Z shows {undone:?}, wrote {figure}");
        if kept || waiting != refused || undone != first || figure != form.wanted(None) {
            faults.push(format!("{form:?}: kept {kept}, waiting {waiting:?}, undone {undone:?} for {first:?}, wrote {figure}"));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// Law U (b), ruled on 19 December: an Apply that finds nothing to change has taken the text,
/// and the visit ends there. A row of 23: Count 4, then 23 again, Apply Row ("The sketch
/// pattern already has these settings"), Spacing, back in Count, Cmd+Z, Apply Row: the file is
/// the file before, a row of 23, not of 4.
#[test]
fn law_u_b_an_apply_with_nothing_to_change() {
    let mut v = Visit::pattern(&sketch_row(), live_id!(copy_count));
    v.start();
    let before = v.saved();
    v.come_back(Way::Click);
    for typed in ["4", "23"] {
        v.send(key(KeyCode::KeyA, primary(false)));
        v.send(text(typed));
    }
    press_with_focus(&mut v, ids!(copy_apply));
    v.settle();
    let status = v.app.status_text();
    assert!(status.contains("already has these settings"), "{status}");
    let spacing = v.app.ui.widget(&v.cx, ids!(copy_spacing));
    v.give_focus(&spacing, Way::Click);
    back(&mut v, Way::Click);
    v.undo();
    let undone = v.input.text();
    press_with_focus(&mut v, ids!(copy_apply));
    v.settle();
    let after = v.saved();
    eprintln!("LAW-U-B nothing to change: Cmd+Z back in Count shows {undone:?}; the file {}", if after == before { "as before" } else { "changed" });
    assert_eq!(undone, "23", "the text the Apply took");
    assert!(after == before, "a row of 23 as before");
}

/// An exit of a form that can refuse its field's text (round 4, `round4_refusals.tsv`).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Exit {
    /// Return in the field: the field lets the focus go, as every Return does.
    Return,
    /// The form's own button, pressed as a hand presses it: the press takes the key focus
    /// (`Button::take_pointer_focus`, `set_key_focus_from_user` on the button's own drawn area),
    /// then the click.
    Button(&'static [LiveId]),
}

/// A press on a button as the window gives it: the button drawn where it can take the focus,
/// the focus taken from the field by the press, then the click on release.
fn press_with_focus(v: &mut Visit, button: &[LiveId]) {
    let widget = v.app.ui.widget(&v.cx, button);
    let mut target = UiCheckTarget::new(&mut v.cx);
    target.draw(&mut v.cx, &widget, dvec2(120., 32.));
    let area = widget.area();
    assert!(area.rect(&v.cx).size.x > 0., "{button:?} is drawn");
    v.cx.set_key_focus_from_user(area);
    v.flush();
    assert!(v.cx.has_key_focus(area), "{button:?} took the focus as a press does");
    press(&mut v.app, &mut v.cx, button);
    v.flush();
}

impl Form {
    /// The exits of the field's form that can refuse its text (round4_returns.tsv): Return in
    /// the field where Return applies the form (in Spacing it goes on to Count; in a row's
    /// fields but the last it goes on to the next), and the form's own button.
    fn exits(self) -> Vec<Exit> {
        const APPLY: &[LiveId] = ids!(feature_pick_apply);
        const ROW: &[LiveId] = ids!(copy_apply);
        const COPY: &[LiveId] = ids!(save_copy);
        match self {
            Form::FilletRadius | Form::PatternCount => vec![Exit::Return, Exit::Button(APPLY)],
            Form::PatternSpacing => vec![Exit::Button(APPLY)],
            Form::SketchSize => vec![Exit::Return],
            Form::ConflictName => vec![Exit::Return, Exit::Button(COPY)],
            Form::RowDirection | Form::RowSecondSpacing => vec![Exit::Button(ROW), Exit::Return],
            Form::RowCount | Form::RowSpacing | Form::RowSecondCount => vec![Exit::Button(ROW)],
        }
    }

    /// Each kind of refusal the field has: a text it cannot read, a number out of its range, a
    /// name the disk refuses.
    fn refused(self) -> &'static [&'static str] {
        match self {
            Form::FilletRadius => &["-1", "abc"],
            Form::PatternCount | Form::RowCount | Form::RowSecondCount => &["1", "x"],
            Form::PatternSpacing | Form::RowSpacing => &["abc", "0"],
            Form::SketchSize | Form::RowDirection => &["Q"],
            Form::ConflictName => &["", "taken.solid"],
            Form::RowSecondSpacing => &["oops"],
        }
    }

    /// The text the visit types first when the form gives the field none to undo back to.
    fn first(self) -> Option<&'static str> {
        match self {
            Form::PatternSpacing => Some("90"),
            Form::SketchSize => Some("7"),
            _ => None,
        }
    }
}

/// Every exit that can refuse the text of a field of the door's list, by each kind of refusal
/// the field has, generated from the two lists: the forms (`FORMS`, one for each field of
/// `UNHELD` but the read-only placement) by their refusing exits by the field's refusals.
fn refusals() -> Vec<(Form, Exit, &'static str, Option<&'static str>)> {
    FORMS.iter().flat_map(|&form| form.exits().into_iter()
        .flat_map(move |exit| form.refused().iter().map(move |&refused| (form, exit, refused, form.first()))))
        .collect()
}

/// One refusal cell: the visit's first text, the refused text typed over it, the exit; where
/// the focus is then, whether anything of the form was applied, what Cmd+Z shows back in the
/// field, and what the form writes when the first text is applied by its own exit.
fn refusal(form: Form, exit: Exit, refused: &str, first: Option<&str>) -> Vec<String> {
    let mut v = form.open();
    if let Some(first) = first {
        v.send(key(KeyCode::KeyA, primary(false)));
        v.send(text(first));
    }
    let entry = v.input.text();
    if refused == "taken.solid" { std::fs::write(v.place.join("taken.solid"), "taken").unwrap(); }
    let revision = v.app.s.doc.revision();
    v.send(key(KeyCode::KeyA, primary(false)));
    if refused.is_empty() { v.send(key(KeyCode::Backspace, Default::default())); } else { v.send(text(refused)); }
    match exit {
        Exit::Return => v.send(key(KeyCode::ReturnKey, Default::default())),
        Exit::Button(button) => press_with_focus(&mut v, button),
    }
    answered(&mut v, form);
    let status = v.app.status_text();
    let focus = if v.cx.has_key_focus(v.input.area()) { "the field" } else if v.cx.keyboard.key_focus() == Area::Empty { "nowhere" } else { "elsewhere" };
    let applied = v.app.s.doc.revision() != revision || v.place.join("copy.solid1").exists();
    let waiting = v.input.text();
    back(&mut v, Way::Click);
    v.undo();
    let undone = v.input.text();
    if undone != entry {
        v.send(key(KeyCode::KeyA, primary(false)));
        v.send(text(&entry));
    }
    form.exit(&mut v);
    let (_, written) = form.written(&mut v);
    let want = form.wanted(first);
    let law = if undone == entry { "holds" } else { "broken" };
    vec![format!("{form:?}"), format!("{exit:?}").replace("Button([", "Button(").replace("])", ")"), format!("{refused:?}"),
        format!("{entry:?}"), status, focus.into(), applied.to_string(), format!("{waiting:?}"), format!("{undone:?}"),
        written.clone(), (written == want).to_string(), law.into()]
}

/// Law U (e) in the fields of the door's list (N-457, round 4): a refused draft is the same
/// visit and keeps its history, wherever the focus went when the form refused. Generated from
/// the forms' refusing exits; each cell asserts on what was written after the entry before is
/// brought back by Cmd+Z and applied.
#[test]
fn law_u_e_refused_entries_keep_their_visit() {
    let mut broken = vec![];
    println!("R4\tform\texit\trefused\tentry before\tstatus\tfocus after the refusal\tform applied\tfield reads\tCmd+Z back in the field\twritten\twritten as by hand\tlaw (e)");
    for (form, exit, refused, first) in refusals() {
        let row = refusal(form, exit, refused, first);
        println!("R4\t{}", row.join("\t"));
        if row[11] != "holds" || row[10] != "true" || row[6] != "false" { broken.push(row.join(" | ")); }
    }
    eprintln!("LAW-U-E refusals: {} cells, {} broken", refusals().len(), broken.len());
    assert!(broken.is_empty(), "{broken:#?}");
}
