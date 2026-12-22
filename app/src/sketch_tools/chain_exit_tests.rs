//! Every way out that can finish a chain, on each side of the dispatcher.
//! A stale joint exercises a refusal after real solver calls. The path
//! is built directly so the same refusal also reaches the Save policy.
use super::*;
use crate::sections::Sections;
use crate::tests::{sources, temp_place::TempPlace};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Finish,
    Row,
    EditRow,
    Heading,
    Hole,
    PickedHole,
    Sweep,
    ApplySweep,
    Rib,
    Save,
    Escape,
    Coincident,
}
use Act::*;

// Entries without acts are internal edges of the same call graph. Keep
// multiplicity so another call in the same function is visible too.
// Guard direct callers and one level above them. A new command calling
// self.s.start_sections(Sections::Rib) is one level farther and goes unseen.
const CALLERS: &[(&str, &str, &str, &[Act])] = &[
    (
        "features.rs",
        "finish_sketch",
        "finish_chain",
        &[Finish, Row, EditRow, Heading, PickedHole],
    ),
    (
        "features/sketch_inputs.rs",
        "finish_sketch_for_hole",
        "finish_for_command",
        &[Hole],
    ),
    (
        "features/sketch_inputs.rs",
        "prepare_feature_sketch",
        "finish_for_command",
        &[Sweep, ApplySweep, Rib],
    ),
    ("disk/recovery.rs", "write_document", "save_chain", &[Save]),
    (
        "sketch_tools/path.rs",
        "finish_for_command",
        "finish_chain",
        &[],
    ),
    ("sketch_tools/path.rs", "finish_chain", "commit_path", &[]),
    ("sketch_tools/path.rs", "finish_chain", "commit_path", &[]),
    ("sketch_tools/path.rs", "save_chain", "commit_path", &[]),
    ("sketch_tools/path.rs", "prepare_path", "commit_path", &[]),
    ("sketch_tools/path.rs", "commit_path", "commit_receipt", &[]),
    ("sketch_tools/relations.rs", "commit", "commit_receipt", &[]),
    (
        "sketch_ui.rs",
        "apply_drawing_effect",
        "commit_receipt",
        &[Escape, Coincident],
    ),
    (
        "sketch_ui.rs",
        "apply_drawing_effect",
        "commit_receipt",
        &[],
    ),
    ("working_files.rs", "run", "finish_chain", &[]),
    // One more level out, including every destination of Save.
    ("actions.rs", "file_dialog_actions", "write_document", &[]),
    (
        "commands/picking.rs",
        "finish_picked_hole",
        "finish_sketch",
        &[],
    ),
    (
        "commands.rs",
        "execute_command",
        "finish_sketch_for_hole",
        &[],
    ),
    (
        "deferred_input.rs",
        "apply_deferred_input",
        "write_document",
        &[],
    ),
    ("disk/recovery.rs", "write_document", "write_document", &[]),
    (
        "disk/recovery.rs",
        "handle_save_choices",
        "write_document",
        &[],
    ),
    (
        "disk/recovery.rs",
        "handle_save_choices",
        "write_document",
        &[],
    ),
    (
        "features/sketch_inputs.rs",
        "finish_sketch_for_hole",
        "finish_sketch",
        &[],
    ),
    (
        "features/sketch_inputs.rs",
        "finish_sketch_for_feature",
        "prepare_feature_sketch",
        &[],
    ),
    (
        "features/sketch_inputs.rs",
        "finish_sketch_for_feature",
        "finish_sketch",
        &[],
    ),
    (
        "features.rs",
        "make_feature_at_depth",
        "finish_sketch_for_feature",
        &[],
    ),
    ("file_commands.rs", "save_to", "write_document", &[]),
    ("file_commands.rs", "save_in_hand", "write_document", &[]),
    (
        "file_commands.rs",
        "answer_open_elsewhere",
        "write_document",
        &[],
    ),
    ("picks.rs", "pick_item", "finish_sketch", &[]),
    (
        "sections/editor.rs",
        "ask_for_section_sketches",
        "prepare_feature_sketch",
        &[],
    ),
    (
        "sections/editor.rs",
        "build_picked_sections",
        "prepare_feature_sketch",
        &[],
    ),
    (
        "sections/editor.rs",
        "build_picked_sections",
        "finish_sketch",
        &[],
    ),
    (
        "sections.rs",
        "start_sections",
        "finish_sketch_for_feature",
        &[],
    ),
    // sketch_command only answers Size for this body; it is the level above.
    (
        "sketch_ui.rs",
        "sketch_command_result",
        "finish_sketch",
        &[],
    ),
];

#[test]
fn chain_commit_callers() {
    let mut expected: Vec<_> = CALLERS
        .iter()
        .map(|(file, caller, callee, _)| format!("{file} {caller} {callee}"))
        .collect();
    let mut actual = vec![];
    for path in sources::rust_files() {
        let Ok(file) = path.strip_prefix(sources::root().join("app/src")) else {
            continue;
        };
        // Document-only fixtures also call State directly. Guard the
        // production callers, including those in files with inline tests.
        let fixture = file.components().any(|c| c.as_os_str() == "tests")
            || file.to_string_lossy().ends_with("tests.rs");
        let code = sources::code_alone(&std::fs::read_to_string(&path).unwrap());
        let code = code.replace('(', " ( ");
        let tokens: Vec<_> = code
            .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '(')
            .filter(|s| !s.is_empty())
            .collect();
        let mut caller = "";
        let mut test = false;
        for (index, pair) in tokens.windows(2).enumerate() {
            if pair[0] == "fn" {
                test = index > 0 && tokens[index - 1] == "test";
                caller = pair[1];
                continue;
            }
            // Keep the original five guarded even in fixtures and when
            // someone takes a function pointer instead of calling it.
            let direct = matches!(
                pair[1],
                "commit_receipt"
                    | "commit_path"
                    | "save_chain"
                    | "finish_chain"
                    | "finish_for_command"
            );
            if direct
                || (!test
                    && !fixture
                    && tokens.get(index + 2) == Some(&"(")
                    && CALLERS.iter().any(|r| r.2 == pair[1]))
            {
                actual.push(format!("{} {caller} {}", file.display(), pair[1]));
            }
        }
    }
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected);
}

fn act(cx: &mut Cx, app: &mut App, action: Act, other: ItemId) {
    let command = match action {
        Finish => Command::Sketch(SketchCommand::Finish),
        Row | EditRow => return app.pick_tree_row(cx, other, false, false, action == EditRow),
        Heading => Command::PickHeading(other, false),
        Hole => Command::Finish(crate::finish::Finish::Hole),
        // Resume where the pick has already changed the model, never repeat the pick.
        PickedHole => {
            app.finish_picked_hole(cx, "Hole added".into(), false);
            return;
        }
        Sweep => Command::Sketch(SketchCommand::Sections(Sections::Sweep)),
        ApplySweep => {
            app.begin_feature_pick(
                cx,
                crate::commands::picking::FeaturePicker::Sections(Sections::Sweep),
            );
            app.apply_feature_pick(cx);
            return;
        }
        Rib => Command::Sketch(SketchCommand::Sections(Sections::Rib)),
        Save => Command::Save,
        Coincident => Command::Sketch(SketchCommand::Constrain(
            crate::dimensions::Command::Coincident,
        )),
        Escape => {
            app.sketch_key(cx, KeyCode::Escape, false);
            return;
        }
    };
    app.command(cx, command);
}

fn draft(app: &mut App, act_kind: Act, refuse: bool) {
    let d = &mut app.s.editor.as_mut().unwrap().drawing;
    d.set_reach(8. / 3.29, false);
    if act_kind == Save {
        d.choose(SketchTool::Path);
    }
    // Three successive contacts. A short path with just one point
    // joint can be cheap even on the 63-curve polyline.
    let h = 3. / 2_f64.sqrt();
    let (x, y) = (200. + h, 60. + h);
    for (at, curve) in [([x, y], 1), ([x + 9., y], 2), ([x + 18., y + 9.], 12)] {
        assert_eq!(
            step(d, Step::Tied(at, SketchTie::Curve(curve))),
            Effect::Preview
        );
    }
    assert_eq!(step(d, Step::P([x, y + 18.])), Effect::Preview);
    if refuse {
        // Simulate a stale joined size. The old landing is now a
        // different arc. Holding the new landing would move the
        // joint, so choose_sizes must refuse the entire edit.
        // This is injected draft state, not a pointer sequence.
        d.ties[1].1[0] = SketchTie::Curve(3);
        d.made[0].1.length = Some(9.);
        d.made[0].1.angle = Some(0.);
    }
}

// The worker helper drains the mailbox directly. Give the window the
// dispatch boundary too, after any Save and the full queue of held input.
fn answered(cx: &mut Cx, app: &mut App) {
    settle(cx, app);
    crate::tests::wait_for_file(cx, app);
    if app.s.entry.is_some() {
        use makepad_widgets::{AppMain, Event};
        app.handle_event(cx, &Event::Signal);
    }
}

fn compare(case: Case, act_kind: Act, refuse: bool, source: &str, other: ItemId) {
    let run = |here: bool| {
        let (mut cx, mut app, id) = open();
        app.s.doc = Document::from_json(source).unwrap();
        let place = TempPlace::new("chain-exit");
        let path = place.join("saved.solid");
        app.s.path = Some(path.clone());
        draft(&mut app, act_kind, refuse);
        app.document_changed(&mut cx);
        let before = crate::features::sketch(&app.s.doc, id)
            .unwrap()
            .curves
            .len();
        crate::dimension_edit::DRAW_HERE.set(here);
        closework::WINDOW_COMMITS.set(0);
        act(&mut cx, &mut app, act_kind, other);
        crate::dimension_edit::DRAW_HERE.set(false);
        let label = format!("{case:?} {act_kind:?} refused={refuse} here={here}");
        assert_eq!(
            closework::WINDOW_COMMITS.get(),
            usize::from(here),
            "{label} {}",
            status(&cx, &app)
        );
        if !here {
            assert_eq!(status(&cx, &app), "Solving sketch", "{label}");
        }
        answered(&mut cx, &mut app);
        let words = status(&cx, &app).replace(&*path.to_string_lossy(), "<file>");
        assert_eq!(
            closework::WINDOW_COMMITS.get(),
            usize::from(here),
            "{label} {words}"
        );
        let saved = app.s.doc.save_snapshot().into_document();
        assert_eq!(
            crate::features::sketch(&saved, id).unwrap().curves.len(),
            before + if refuse { 0 } else { 3 },
            "{label} {words}"
        );
        if act_kind == EditRow {
            assert_eq!(app.s.editor.as_ref().unwrap().id, other);
        }
        if refuse && !matches!(act_kind, PickedHole | EditRow) {
            assert!(
                words.contains("Could not solve the joined side"),
                "{label} {words}"
            );
        }
        if act_kind == Save {
            assert_eq!(std::fs::read_to_string(path).unwrap(), saved.to_json());
        }
        (words, saved.to_json(), app.s.lit_feature)
    };
    let baseline = run(true);
    let worker = run(false);
    assert_eq!(worker.2, baseline.2);
    assert_eq!(worker.0, baseline.0, "{case:?} {act_kind:?} {refuse}");
    assert!(
        worker.1 == baseline.1,
        "{case:?} {act_kind:?} {refuse} saved document"
    );
}

fn table(case: Case) {
    let (_, mut app, other, _) = background(case);
    let id = app.s.editor.as_ref().unwrap().id;
    app.s.doc.sketch_add_point(id, [-70., -60.], &[]).unwrap();
    if matches!(case, Case::Boundary(20)) {
        for c in 1..=20 {
            app.s
                .doc
                .sketch_constrain(id, Constraint::Radius(c, 3.))
                .unwrap();
        }
    }
    let source = app.s.doc.to_json();
    for refuse in [false, true] {
        for &action in CALLERS.iter().flat_map(|r| r.3) {
            eprintln!("cell {case:?} {action:?} {refuse}");
            compare(case, action, refuse, &source, other);
        }
    }
}

#[test]
fn arc63() {
    table(Case::Middle);
}
#[test]
fn outline63() {
    table(Case::Outline);
}
#[test]
fn equal63() {
    table(Case::Equal);
}
#[test]
fn ninety() {
    table(Case::Ninety);
}
#[test]
fn twenty() {
    table(Case::Boundary(20));
}

#[path = "held_exit_tests.rs"]
mod held_exits;
