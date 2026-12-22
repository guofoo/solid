//! Save with an unfinished edit (N-296, N-297). Compare bytes read from disk.
//! Each line records the state, file equality, Save/Return+Save/Escape+Save
//! files, then three flags (window represented / omission named / finish
//! named before Saved), hands before -> after, and the full Save status.
//! "built" is the starting document, "edit" fingerprints changed bytes
//! for review only. No write cannot be equal to either control file.
//! The recorded line must agree with both routes. In addition, law.rs
//! checks the hands and words independently of the recorded file and
//! compares a typed value with the file after a click away.
//!
//! Each branch gets its own window controller, its own path and the actual file worker.
use super::*;
use crate::dimensions::{Command as Relation, Pick};
use crate::measurement::Tool as Mode;
use crate::sketch_copies::CopyTool;
use crate::tests::{temp_place::TempPlace, widget_tree_without_a_window};
use solid_engine::{Outline, Segment};
use solid_viewport::{Snap, ViewportAction as Action};

mod inventory;
mod law;
mod part;
mod sketch;

#[derive(Clone, Copy, Debug)]
enum Case {
    Visit(Tool, Stage),
    Face(Stage),
    Form(Tool, &'static str),
    Panel(&'static str),
    Field(&'static str),
    Draw(SketchTool, &'static str),
    Pick(SketchCommand, &'static str),
    Drag(Mode),
    PointDrag,
    Toolbar(&'static str),
    Submitted(&'static str),
}

fn status(_cx: &Cx, app: &App) -> String {
    app.status_text()
}

fn viewport(cx: &mut Cx, app: &mut App, action: Action) {
    let id = app.ui.solid_viewport(cx, ids!(viewport)).widget_uid();
    let batch = cx.capture_actions(|cx| cx.widget_action(id, action));
    app.handle_actions(cx, &batch);
}

fn field_action(cx: &mut Cx, app: &mut App, id: LiveId, action: TextInputAction) {
    let uid = app.ui.text_input(cx, &[id]).widget_uid();
    let batch = cx.capture_actions(|cx| cx.widget_action(uid, action));
    app.handle_actions(cx, &batch);
}

fn type_text(cx: &mut Cx, app: &mut App, id: LiveId, value: &str) -> LiveId {
    let input = app.ui.text_input(cx, &[id]);
    input.set_key_focus(cx);
    app.type_into_field(&input, cx, value);
    field_action(cx, app, id, TextInputAction::Changed(value.into()));
    assert_eq!(input.text(), value);
    id
}

fn settle(cx: &mut Cx, app: &mut App) {
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while app.s.worker.is_some() && app.s.doc.items().iter().any(|i| app.s.part_round_running(i.id))
        || app.input_is_held()
        || app.s.file.is_some()
        || app.s.pending_feature_name().is_some()
        || app.pending_hole_points.is_some()
        || app.hole_creation_notice.is_some()
            && app
                .s
                .props_item
                .is_some_and(|id| app.hole_coordinate_pending(id, Field::Size(2)))
        || app.edge_reply.is_some()
        || app.pending_plane.is_some()
        || app.pending_face_sketch.is_some()
    {
        assert!(
            std::time::Instant::now() < end,
            "waiting for edit and file answers: {}",
            status(cx, app)
        );
        crate::tests::frame_for_asked_field(cx, app);
        app.handle_event(cx, &Event::Signal);
        std::thread::yield_now();
    }
}

type Start = (Cx, App, Option<LiveId>);

impl Case {
    /// The case's window as a person finds it: after its setup the window has drawn the frame it
    /// asked for, a field given the keys among it (N-633), before anything is pressed.
    fn start(self) -> Start {
        let (mut cx, mut app, focus) = self.set_up();
        crate::tests::frame_for_asked_field(&mut cx, &mut app);
        (cx, app, focus)
    }

    fn set_up(self) -> Start {
        match self {
            Self::Visit(tool, stage) => part::visit(tool, stage),
            Self::Face(stage) => part::face(stage),
            Self::Form(tool, step) => part::form(tool, step),
            Self::Panel(step) => part::panel(step),
            Self::Field(step) => part::field(step),
            Self::Draw(tool, step) => sketch::draw(tool, step),
            Self::Pick(cmd, step) => sketch::pick(cmd, step),
            Self::Drag(mode) => part::drag(mode),
            Self::PointDrag => sketch::point_drag(),
            Self::Toolbar(step) => part::field(step),
            Self::Submitted(step) => part::submitted(step),
        }
    }
}

// Read the state the window draws. A hidden field with stale text isn't a form.
// Keep the text of the specific widget edited as well, even if it went away.
fn hand(cx: &Cx, app: &App, focus: Option<LiveId>) -> String {
    let s = &app.s;
    let mut parts = vec![format!("{:?}", s.tool)];
    let text = |id| app.ui.text_input(cx, &[id]).text();
    if let Some(id) = s.props_item {
        parts.push(format!("props={id}"));
    }
    if s.drag.is_some() {
        for id in s.inputs().rows() {
            let item = s.doc.item(*id).unwrap();
            parts.push(format!("at={:?} rotation={:?}", item.position, item.rotation));
        }
    }
    if let Some(key) = focus {
        parts.push(format!("text={:?}", text(key)));
    }
    let lit = shown_selection(cx, app);
    if !lit.is_empty() {
        parts.push(format!("blue={lit:?}"));
    }
    let input = s.inputs();
    if !input.rows().is_empty() {
        parts.push(format!("rows={:?}", input.rows()));
    }
    for p in input.parts() {
        parts.push(format!("{}:{:?}", p.body, p.part));
    }
    if let Some(p) = s.feature_pick {
        if p.tool == FeaturePicker::Finish(Finish::SketchOnFace) {
            parts.push(format!(
                "SketchOnFace(open={})",
                app.ui.button(cx, ids!(sketch_on_face)).open()
            ));
        } else {
            parts.push(format!("{:?}", of(p.tool)));
        }
    }
    if app.ui.widget(cx, ids!(feature_pick_panel)).visible() {
        parts.push(format!(
            "form={:?}/{:?}",
            text(live_id!(feature_pick_value)),
            text(live_id!(feature_pick_count))
        ));
    }
    for (yes, name) in [
        (s.visit.is_some(), "visit"),
        (s.edge_edit.is_some(), "Edges"),
        (s.pattern_waiting(), "pattern?"),
        (s.revolve_waiting(), "axis?"),
        (s.plane_waiting(), "plane?"),
        (s.sketch_pick_target.is_some(), "repair?"),
        (s.end_face_target().is_some(), "end?"),
        (s.delete_question.is_some(), "delete?"),
        (s.section_face_pending(), "section?"),
        (app.inspector.is_some(), "inspect"),
        (s.drag.is_some(), "drag"),
        (s.hole_draft.is_some(), "hole-draft"),
    ] {
        if yes {
            parts.push(name.into());
        }
    }
    if s.confirm_discard.is_some() {
        parts.push("discard?".into());
    }
    if app.pending_plane.is_some() {
        parts.push("building-plane".into());
    }
    if app.pending_face_sketch.is_some() {
        parts.push("building-sketch".into());
    }
    if let Some((_, _, uv)) = s.hole_draft {
        parts.push(format!("uv={uv:?}"));
    }
    if app.input_is_held() {
        parts.push("held".into());
    }
    if let Some(words) = s.edges_count_words() {
        parts.push(words);
    }
    if let Some(h) = &s.edge_hole {
        parts.push(format!("HoleEdges(first={})", h.first.is_some()));
    }
    if s.measuring() {
        parts.push(s.measurement.status());
    }
    if s.view_section().is_some() {
        parts.push(format!("section={}", text(live_id!(section_offset))));
    }
    if let Some(name) = s.pending_feature_name() {
        parts.push(format!("building={name}"));
    }
    if let Some(e) = &s.editor {
        let d = &e.drawing;
        parts.push(format!(
            "sk{}={:?} corners={} end={:?} size={:?}",
            e.id,
            d.tool,
            d.corner_count(),
            d.last_corner(),
            text(live_id!(sketch_size))
        ));
        if d.arc_armed() {
            parts.push(d.status());
        }
        if e.drag.is_some() {
            parts.push("point-drag".into());
        }
        if e.choosing_reference {
            parts.push("reference?".into());
        }
        if !e.source_picks.is_empty() {
            parts.push(format!("sources={}", e.source_picks.len()));
        }
        if !e.picked.is_empty() {
            parts.push(format!("lit={:?}", e.picked));
        }
        if let Some(session) = &e.pick_session {
            parts.push(format!("{:?}", session.command()));
        }
        if let Some(copy) = e.pending_copy {
            parts.push(format!("copy={copy:?}"));
        }
        if app.ui.view(cx, ids!(sketch_pattern_fields)).visible() {
            let mut values = vec![text(live_id!(copy_count))];
            if app.ui.view(cx, ids!(copy_row_fields)).visible() {
                values.extend([text(live_id!(copy_spacing)), text(live_id!(copy_direction))]);
                if app.ui.view(cx, ids!(copy_grid_fields)).visible() {
                    values.extend([text(live_id!(copy_second_count)), text(live_id!(copy_second_spacing))]);
                }
            }
            parts.push(format!("{}={values:?}", app.ui.label(cx, ids!(copy_heading)).text()));
        }
    }
    parts.join(" ")
}

#[derive(Clone, Copy, Debug)]
enum PressSave {
    Alone,
    Blur,
    Return,
    Escape,
}

struct Observation {
    built: Vec<u8>,
    file: Option<Vec<u8>>,
    before: String,
    at_press: String,
    typed: bool,
    after: String,
    bar: String,
    draft: bool,
}

#[derive(Clone, Copy)]
enum Route {
    Command,
    Button,
    Shortcut(KeyModifiers),
}

fn run(case: Case, press: PressSave) -> Observation {
    run_via(
        case,
        press,
        if matches!(case, Case::Toolbar(_)) {
            Route::Button
        } else {
            Route::Command
        },
    )
}

// A TextInput needs an actual area for Makepad to send it text keys.
// Lay out the field and deliver the focus event, without a native window.
fn caret(cx: &mut Cx, app: &App, id: LiveId) -> (DrawPass, DrawList2d) {
    let widget = app.ui.widget(cx, &[id]);
    let size = dvec2(170., 32.);
    let pass = DrawPass::new(cx);
    pass.set_size(cx, size);
    let mut list = DrawList2d::new(cx);
    {
        let event = DrawEvent::default();
        let mut draw = CxDraw::new(cx, &event);
        let mut canvas = Cx2d::new(&mut draw);
        canvas.begin_pass(&pass, None);
        list.begin_always(&mut canvas);
        canvas.begin_root_turtle(size, Layout::flow_down());
        widget.draw_walk_all(&mut canvas, &mut Scope::empty(), Walk::fixed(size.x, size.y));
        canvas.end_pass_sized_turtle();
        list.end(&mut canvas);
        canvas.end_pass(&pass);
    }
    let prev = cx.keyboard.key_focus();
    app.ui.text_input(cx, &[id]).set_key_focus(cx);
    cx.action(());
    cx.handle_actions();
    let focus = cx.keyboard.key_focus();
    widget.handle_event(cx, &Event::KeyFocus(KeyFocusEvent { prev, focus }), &mut Scope::empty());
    assert!(cx.key_focus_takes_text(), "caret in {id:?}");
    (pass, list)
}

// At 900 wide a multi-line status has 872 points (bar_fit::ALONE).
// Report cuts without pinning the length of the test's path.
fn report_cut(case: Case, cx: &mut Cx, app: &App) {
    let (said, pieces) = &app.status_said;
    let shown = app.bar_shows(cx, said, pieces.as_ref(), 872.);
    if shown.ends_with(crate::refresh::STATUS_CUT) {
        eprintln!("CUT900 {case:?} {shown}");
    }
}

fn run_via(case: Case, press: PressSave, route: Route) -> Observation {
    let place = TempPlace::new("savehand");
    let path = place.join("part.solid");
    let (mut cx, mut app, focus) = case.start();
    app.s.path = Some(path.clone());
    let _layout = focus
        .filter(|_| matches!(press, PressSave::Alone))
        .map(|id| caret(&mut cx, &app, id));
    let built = app.s.doc.to_json().into_bytes();
    let before = hand(&cx, &app, focus);
    let cue = app
        .s
        .feature_pick
        .filter(|_| !app.s.section_face_pending() && !case.pending())
        .map(|p| p.tool.next_pick(&app.s));
    if !matches!(press, PressSave::Alone) {
        let cancel = matches!(press, PressSave::Escape);
        if let Some(id) = focus {
            let value = app.ui.text_input(&cx, &[id]).text();
            field_action(
                &mut cx,
                &mut app,
                id,
                if matches!(press, PressSave::Blur) {
                    TextInputAction::KeyFocusLost
                } else if cancel {
                    TextInputAction::Escaped
                } else {
                    TextInputAction::Returned(value, Default::default())
                },
            );
        } else {
            key(
                &mut cx,
                &mut app,
                if cancel { KeyCode::Escape } else { KeyCode::ReturnKey },
                false,
            );
            // The controller hands this Escape to the viewport. Its reply cancels the preview.
            if cancel && matches!(case, Case::PointDrag) {
                viewport(
                    &mut cx,
                    &mut app,
                    Action::SketchDrag {
                        point: sketch::ORIGIN,
                        snap: Snap::Free,
                        reach: 0.1,
                    },
                );
                viewport(&mut cx, &mut app, Action::SketchDragEnd);
            }
        }
        settle(&mut cx, &mut app);
    }
    match route {
        Route::Command => {
            app.command(&mut cx, Command::Save);
        }
        Route::Button => {
            if matches!(case, Case::Toolbar(_)) && matches!(press, PressSave::Alone) {
                let field = app.ui.text_input(&cx, &[focus.unwrap()]).widget_uid();
                let button = app.ui.button(&cx, ids!(save_doc)).widget_uid();
                let batch = cx.capture_actions(|cx| {
                    cx.widget_action(field, TextInputAction::KeyFocusLost);
                    cx.widget_action(button, ButtonAction::Clicked(Default::default()));
                });
                app.handle_actions(&mut cx, &batch);
            } else {
                toolbar(&mut cx, &mut app);
            }
        }
        Route::Shortcut(modifiers) => app.handle_event(
            &mut cx,
            &Event::KeyDown(KeyEvent {
                key_code: KeyCode::KeyS,
                modifiers,
                ..Default::default()
            }),
        ),
    }
    if _layout.is_some() {
        // The window loop transfers key focus after handling an event.
        // Deferred input checks this before it can replay a held Save.
        cx.action(());
        cx.handle_actions();
        assert_eq!(cx.key_focus(), cx.next_key_focus());
    }
    crate::tests::wait_for_file(&mut cx, &mut app);
    // Take the file answer first. A feature submitted before Save may
    // still change the document and replace the bar after that answer.
    let at_press = hand(&cx, &app, focus);
    let receipt = status(&cx, &app).replace(path.to_str().unwrap(), "<file>");
    if matches!(press, PressSave::Alone) {
        if let Some(cue) = cue {
            let tail = receipt.split_once("Saved <file>").unwrap().1;
            let after = tail.split_once("not in the file.").map_or(tail, |(_, after)| after);
            assert!(after.contains(cue), "{case:?} missing {cue}: {tail}");
        }
        report_cut(case, &mut cx, &app);
    }
    settle(&mut cx, &mut app);
    let bar = status(&cx, &app).replace(path.to_str().unwrap(), "<file>");
    if bar != receipt && matches!(press, PressSave::Alone) {
        report_cut(case, &mut cx, &app);
    }
    if case.lands() && matches!(press, PressSave::Alone) {
        assert!(
            receipt.contains("still being made") && bar.starts_with(&receipt),
            "{case:?} {receipt} => {bar}"
        );
    }
    let bar = if app.s.worker.is_none() && receipt.starts_with("Saved ") && !bar.starts_with(&receipt) {
        format!("{receipt} => {bar}")
    } else {
        bar
    };
    let after = hand(&cx, &app, focus);
    let file = if path.exists() {
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{case:?} {press:?} {bar}: {e}"));
        Document::open(&path).unwrap();
        Some(bytes)
    } else {
        assert!(!path.exists());
        None
    };
    // Ignore view-only settings and ordinary selection. Count unfinished
    // selections for an operation, including a point awaiting its mate.
    let draft = matches!(case, Case::Pick(..) | Case::Draw(..))
        && focus.is_some_and(|id| {
            let value = app.ui.text_input(&cx, &[id]).text();
            !value.is_empty() && file.as_ref() == Some(&built)
        })
        || file.as_ref().is_some_and(|b| *b != app.s.doc.to_json().as_bytes())
        || app.s.editor.as_ref().is_some_and(|e| {
            e.drawing.in_progress()
                || e.drag.is_some()
                || !e.source_picks.is_empty()
                || (e.gathering_picks()
                    || e.choosing_reference
                    || e.pending_copy.is_some()
                    || e.drawing.tool == SketchTool::Dimension && !matches!(e.picked.as_slice(), [Pick::Label(_)]))
                    && !e.picked.is_empty()
        })
        || app.s.hole_draft.is_some();
    if case.lands() && matches!(press, PressSave::Alone) {
        assert!(
            app.s.doc.is_modified(),
            "{case:?} answer left the document clean: {bar}"
        );
        let landed = app.s.doc.to_json().into_bytes();
        assert!(landed != built, "{case:?} did not land: {bar}");
        app.command(&mut cx, Command::Save);
        settle(&mut cx, &mut app);
        assert!(!app.s.doc.is_modified(), "{case:?} second Save");
        assert!(
            !status(&cx, &app).contains("not in the file"),
            "{case:?} stale omission: {}",
            status(&cx, &app)
        );
        assert!(std::fs::read(&path).unwrap() == landed, "{case:?} second file");
        Document::open(&path).unwrap();
    }
    Observation {
        built,
        at_press,
        typed: focus.is_some(),
        before,
        after,
        bar,
        file,
        draft,
    }
}

fn cell(case: Case) -> String {
    use PressSave::*;
    let s = run_via(case, Alone, Route::Button);
    let k = run_via(
        case,
        Alone,
        Route::Shortcut(KeyModifiers {
            logo: true,
            ..Default::default()
        }),
    );
    assert!(s.file == k.file, "{case:?} files");
    assert_eq!(
        (&s.before, &s.at_press, &s.after, &s.bar),
        (&k.before, &k.at_press, &k.after, &k.bar),
        "{case:?}"
    );
    let r = run(case, Return);
    let e = run(case, Escape);
    for other in [&r, &e] {
        assert_eq!(s.before, other.before, "{case:?}");
        assert!(s.built == other.built, "different starting documents for {case:?}");
    }
    case.check(&s, &r, &e);
    let equal = match (
        s.file.is_some() && s.file == r.file,
        s.file.is_some() && s.file == e.file,
    ) {
        (true, true) => "both",
        (true, false) => "Return",
        (false, true) => "Escape",
        _ => "neither",
    };
    // FNV-1a distinguishes edited snapshots in the record. Equality above
    // and equality with the starting document below use all the bytes.
    let change = |o: &Observation| match &o.file {
        Some(bytes) if bytes == &s.built => "built".to_string(),
        Some(bytes) => format!(
            "edit-{:016x}",
            bytes.iter().fold(0xcbf29ce484222325u64, |a, b| (a ^ u64::from(*b))
                .wrapping_mul(0x100000001b3))
        ),
        None => "no-write".into(),
    };
    let different = s.draft || s.file.is_none() || case.omitted().is_some();
    let said = different && (s.bar.contains("not saved") || s.bar.contains("not in the file"));
    let first = s
        .bar
        .split_once("Saved ")
        .is_some_and(|(prefix, _)| !prefix.trim().is_empty());
    let yn = |v| if v { "Y" } else { "N" };
    format!(
        "{case:?} | {equal} | {}/{}/{} | {}/{}/{} | {} -> {} | {}",
        change(&s),
        change(&r),
        change(&e),
        yn(!different),
        yn(said),
        yn(first),
        s.before,
        s.after,
        s.bar
    )
}

#[test]
fn save_with_work_in_hand() {
    let mut expected = include_str!("savehand/cells.txt").lines();
    for case in inventory::cases() {
        let line = cell(case);
        eprintln!("CELL {line}");
        assert_eq!(Some(line.as_str()), expected.next(), "{case:?}");
    }
    assert_eq!(expected.next(), None, "obsolete Save cells");
}

// The v0.33 demo selects the newly drilled Hole and saves. Hole is
// a repeating tool. Escape closes it, leaving the result selected.
#[test]
fn saving_the_result_of_hole_leaves_the_tool_for_escape() {
    let place = TempPlace::new("save-hole-again");
    let path = place.join("part.solid");
    let (mut cx, mut app, _) = Case::Form(Tool::Hole, "placing").start();
    app.s.path = Some(path.clone());
    settle(&mut cx, &mut app);
    let hole = app.s.properties_row().unwrap().0;
    app.command(&mut cx, Command::Pick(Some(hole), false));
    let before = hand(&cx, &app, None);
    let built = app.s.doc.to_json();
    toolbar(&mut cx, &mut app);
    settle(&mut cx, &mut app);
    assert_eq!(hand(&cx, &app, None), before);
    assert_eq!(std::fs::read(&path).unwrap(), built.as_bytes());
    assert_eq!(
        status(&cx, &app),
        format!(
            "Saved {}. {}",
            path.display(),
            crate::commands::picking::FeaturePicker::Hole.prompt()
        )
    );
    key(&mut cx, &mut app, KeyCode::Escape, false);
    assert_eq!(
        status(&cx, &app),
        "Hole tool closed. Click a part or sketch to select it."
    );
    assert_eq!(app.s.inputs().rows(), [hole]);
    key(&mut cx, &mut app, KeyCode::Escape, false);
    assert_eq!(status(&cx, &app), "Nothing selected");
    assert!(app.s.inputs().rows().is_empty());
}

// No OS loop and no grant to queue a dialog. Stop at Asked::Save,
// before the system can receive a request or supply a destination.
#[test]
fn first_save_without_a_path() {
    use makepad_widgets::makepad_draw::makepad_platform::script::HostGrants;
    let mut expected = include_str!("savehand/first_save.txt").lines();
    for case in inventory::cases() {
        let (mut cx, mut app, focus) = case.start();
        cx.script_data.std.set_grants(HostGrants::NONE);
        assert!(app.s.path.is_none());
        let before = hand(&cx, &app, focus);
        app.command(&mut cx, Command::Save);
        if app.input_is_held() {
            settle(&mut cx, &mut app);
        }
        assert!(app.s.file.is_none() && app.s.path.is_none());
        let asked = matches!(app.s.asked, Some(Asked::Save));
        assert_eq!(asked, !matches!(case, Case::Drag(_) | Case::PointDrag), "{case:?}");
        let after = hand(&cx, &app, focus);
        let line = format!("{case:?} | asked={asked} | {before} -> {after} | {}", app.status_text());
        eprintln!("FIRST {line}");
        assert_eq!(Some(line.as_str()), expected.next(), "{case:?}");
    }
    assert_eq!(expected.next(), None, "obsolete pathless Save cells");
}

#[test]
fn a_second_save_keeps_the_last_accepted_form_value() {
    let place = TempPlace::new("save-form-again");
    let path = place.join("part.solid");
    let (mut cx, mut app, focus) = Case::Form(Tool::Linear, "value").start();
    let id = focus.unwrap();
    app.s.path = Some(path.clone());
    let doc = app.s.doc.to_json();
    type_text(&mut cx, &mut app, id, "1 in");
    toolbar(&mut cx, &mut app);
    settle(&mut cx, &mut app);
    assert!(app.status_text().starts_with("Spacing 25.4 mm. Saved "));
    assert_eq!(app.ui.text_input(&cx, &[id]).text(), "1 in");
    type_text(&mut cx, &mut app, id, "65");
    let original = hand(&cx, &app, focus);
    for (text, receipt) in [
        ("65", "Spacing 65 mm. "),
        ("65", ""),
        ("-", "Entry not applied. Kept 65 mm. "),
    ] {
        type_text(&mut cx, &mut app, id, text);
        toolbar(&mut cx, &mut app);
        settle(&mut cx, &mut app);
        assert_eq!(hand(&cx, &app, focus), original);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), doc);
        assert_eq!(
            status(&cx, &app),
            format!(
                "{receipt}Saved {}. Linear Pattern is still open and is not in the file. Pick a direction edge, or press Return or Apply to use the default direction.",
                path.display()
            )
        );
    }
}

#[test]
fn size_of_the_inventory() {
    use Case::*;
    let cases = inventory::cases();
    let mut counts = [0; 10];
    let mut unique = std::collections::BTreeSet::new();
    for case in &cases {
        assert!(unique.insert(format!("{case:?}")), "duplicate {case:?}");
        let i = match case {
            Visit(..) => 0,
            Form(..) => 1,
            Panel(_) => 2,
            Field(_) => 3,
            Draw(..) => 4,
            Pick(..) => 5,
            Drag(_) | PointDrag => 6,
            Submitted(_) => 7,
            Toolbar(_) => 8,
            Face(_) => 9,
        };
        counts[i] += 1;
    }
    assert_eq!(counts, [49, 51, 21, 21, 50, 56, 3, 7, 4, 3]);
    assert_eq!(cases.len(), 265);
}

fn toolbar(cx: &mut Cx, app: &mut App) {
    let uid = app.ui.button(cx, ids!(save_doc)).widget_uid();
    let batch = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &batch);
}

#[test]
fn routes_to_save() {
    assert!(App::TOOLBAR_COMMANDS
        .iter()
        .any(|(id, c)| *id == ids!(save_doc) && matches!(c, Command::Save)));
    let check = |route| {
        let case = Case::Draw(SketchTool::Path, "segment");
        let s = run_via(case, PressSave::Alone, route);
        assert_ne!(s.file.as_ref().unwrap(), &s.built);
        (s.file, s.bar, s.after)
    };
    let direct = check(Route::Command);
    assert_eq!(direct, check(Route::Button));
    for logo in [true, false] {
        let modifiers = KeyModifiers {
            logo,
            control: !logo,
            ..Default::default()
        };
        assert!(matches!(
            crate::commands::shortcut(KeyCode::KeyS, modifiers, false),
            Some(Command::Save)
        ));
        assert!(matches!(
            crate::commands::shortcut(KeyCode::KeyS, modifiers, true),
            Some(Command::Save)
        ));
        assert_eq!(direct, check(Route::Shortcut(modifiers)));
    }
}
