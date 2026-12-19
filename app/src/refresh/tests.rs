use super::*;

#[test]
fn the_measure_line_is_exact() {
    use solid_engine::Engine;
    let mut s = State::default();
    let id=s.doc.add(ShapeKind::Cylinder);
    for (r,line) in [(22.5,"45 x 40 x 45 mm, volume 63617.251 mm3"),(15.,"30 x 40 x 30 mm, volume 28274.334 mm3")] {
        s.doc.set_shape(id, Shape::Cylinder{radius:r,height:40.});
        s.accept_body(id,MeshEngine::new().build(&s.doc.solid_of(id).unwrap()));
        assert_eq!(s.measure(s.doc.item(id).unwrap()), line);
    }
}

#[test]
fn the_title_names_the_file_and_marks_unsaved_changes() {
    assert_eq!(title_of(&None, false), "Untitled - Solid");
    assert_eq!(title_of(&Some(PathBuf::from("/parts/bracket.solid")), true), "bracket.solid * - Solid");
}

#[test]
fn a_fit_pressed_before_the_first_part_is_shown_fits_the_part_when_it_arrives() {
    // N-088, finding N12 of the fifth by-hand session: on opening a file the view is empty
    // for some seconds, and Fit then fitted the planes alone.
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let part = app.s.doc.add(ShapeKind::Box);
    assert!(app.s.first_body_pending());
    assert!(app.command(&mut cx, Command::Fit));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), crate::state::FIT_WHEN_SHOWN);
    assert!(app.s.fit_when_shown);
    // Shown: the kept Fit is done, once.
    let recipe = app.s.doc.tagged_solid_of(part).unwrap();
    app.s.accept_body(part, MeshEngine::new().build(&recipe));
    app.show_scene(&mut cx);
    assert!(!app.s.first_body_pending() && !app.s.fit_when_shown);
    // With the part shown, Fit fits at once; with no part at all (planes only), too.
    assert!(app.command(&mut cx, Command::Fit));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Fit to view");
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    assert!(!app.s.first_body_pending());
    assert!(app.command(&mut cx, Command::Fit));
    assert!(!app.s.fit_when_shown);
    // A hidden part is not waited for.
    let hidden = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_visible(hidden, false);
    assert!(!app.s.first_body_pending());
}

/// Every status and tree the window shows, from now until the round is over: no row is
/// checked or building, the last part's history (when one failed) has answered, and so has
/// every history asked for in this round (a body shown in a part's place, rolled back, has a
/// history of its own).
pub(crate) fn round(app: &mut App, cx: &mut Cx) -> Vec<(String, Vec<String>)> {
    #[cfg(feature = "testtime")]
    let _phase = solid_engine::testtime::span(solid_engine::testtime::Phase::Round);
    let mut seen: Vec<(String, Vec<String>)> = Vec::new();
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    loop {
        #[cfg(feature = "testtime")]
        let poll = solid_engine::testtime::poll_start();
        let before = combine::TAKES.get();
        health_table::notices::take(app, cx);
        let rows: Vec<_> = app.s.tree_rows().into_iter().map(|r| r.name).collect();
        let status = app.ui.label(cx, ids!(status)).text();
        if seen.last().is_none_or(|(s, r)| *s != status || *r != rows) {
            #[cfg(feature = "testtime")]
            solid_engine::testtime::observation("sample", combine::TAKES.get(), &status, &rows);
            seen.push((status, rows.clone()));
        }
        if quiet(app) { break; }
        assert!(std::time::Instant::now() < end, "the round did not end: {seen:#?}");
        // Drain again immediately after a change, including a new history request.
        if combine::TAKES.get() == before {
            #[cfg(feature = "testtime")]
            solid_engine::testtime::unchanged(poll);
            crate::tests::worker_notice::wait(end, format_args!("display, nested build or history answer in round {seen:#?}"));
        }
    }
    #[cfg(feature = "testtime")]
    if let Some((status, rows)) = seen.last() {
        solid_engine::testtime::observation("settled", combine::TAKES.get(), status, rows);
    }
    seen
}

/// The round is over: no row is checked or building, the last part's history (when one failed)
/// has answered, and so has every history asked for in this round.
fn quiet(app: &mut App) -> bool {
    app.s.root_builds.pending.is_empty() && app.s.nested_builds.pending.is_empty()
        && !app.s.marked_rows().iter().any(|r| r.mark == Mark::Checking)
        && app.s.doc.roots().iter().filter(|r| r.is_body() && app.s.failures.contains_key(&r.id))
            .all(|r| app.s.history.parts.contains_key(&r.id))
        && app.s.history.request.as_ref().is_none_or(|(revision, document, roots)| *revision != app.s.root_builds.revision
            || *document != app.s.doc.revision() || roots.iter().all(|id| app.s.history.parts.contains_key(id)))
}

/// While a round runs, a row says "(failed" and the status names a failure only for a feature
/// in `failing`, whose own build says so; the rest are checked, waiting or built.
fn assert_round(seen: &[(String, Vec<String>)], failing: &[&str]) {
    for (status, rows) in seen {
        for row in rows {
            let Some((name, _)) = row.split_once(" (failed") else { continue };
            assert!(failing.contains(&name), "{name} reads failed: {status} {rows:?}\n{seen:#?}");
        }
        for row in rows {
            let name = row.split(" (").next().unwrap();
            if failing.contains(&name) { continue; }
            for claim in [format!("{name} failed"), format!("{name} and "), format!("{name} could not be built"), format!("{name} lost")] {
                assert!(!status.contains(&claim), "the status blames {name}: {status}\n{seen:#?}");
            }
        }
    }
}

const BRACKET: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/bracket.solid");
const CHAMFER: ItemId = 14;
const FILLET: ItemId = 13;
const CUT: ItemId = 12;

fn opened(text: &str) -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(text).unwrap();
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    let first = round(&mut app, &mut cx);
    assert_round(&first, &[]);
    (cx, app)
}

fn type_size(app: &mut App, cx: &mut Cx, id: ItemId, text: &str) {
    let message = crate::fields::apply_field(&mut app.s.doc, id, Field::Size(0), text);
    app.status(cx, &message);
    app.document_changed(cx);
}

fn last(seen: &[(String, Vec<String>)]) -> (&str, Vec<&str>) {
    let (status, rows) = seen.last().unwrap();
    (status, rows.iter().filter(|r| r.contains(" (failed")).map(String::as_str).collect())
}

#[test]
fn the_designers_bracket_chamfer_too_large_names_only_the_chamfer() {
    let (mut cx, mut app) = opened(BRACKET);
    type_size(&mut app, &mut cx, CHAMFER, "15");
    // The nested worker's answers are taken before the part's history (refreshflake, C3: this
    // in-between state was seen only when a busy machine happened to give the answers so).
    let seen = orders::round_in_order(&mut app, &mut cx, orders::WHOLE[0], 1);
    assert_round(&seen, &["Chamfer 1"]);
    // Hole 1 came back failed before Chamfer 1's history did: it is being checked.
    assert!(seen[1].1.iter().any(|r| r == "Hole 1 (checking)"), "{seen:#?}");
    let (status, failed) = last(&seen);
    assert!(status.starts_with("Size 15 mm. Chamfer 1 failed and is left out"), "{status}");
    assert_eq!(failed, ["Chamfer 1 (failed)"]);
}

#[test]
fn a_failure_in_the_last_feature_and_two_in_one_round_are_named_as_they_are() {
    let (mut cx, mut app) = opened(BRACKET);
    type_size(&mut app, &mut cx, FILLET, "50");
    let seen = round(&mut app, &mut cx);
    assert_round(&seen, &["Fillet 1"]);
    assert_eq!(last(&seen).1, ["Fillet 1 (failed)"]);
    // Two in one round: the chamfer and the fillet together.
    let _ = crate::fields::apply_field(&mut app.s.doc, CHAMFER, Field::Size(0), "15");
    app.document_changed(&mut cx);
    let seen = round(&mut app, &mut cx);
    assert_round(&seen, &["Chamfer 1", "Fillet 1"]);
    let (status, failed) = last(&seen);
    assert!(status.contains("Chamfer 1") && status.contains("Fillet 1"), "{status}");
    assert_eq!(failed, ["Chamfer 1 (failed)", "Fillet 1 (failed)"]);
}

#[test]
fn a_failure_in_the_first_feature_with_a_mirror_after_it() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let first = app.s.doc.fillet(stock, 1., vec![]).unwrap();
    let hole = app.s.doc.hole(first, 3., None, solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    let mirror = app.s.doc.mirror_with_mode(hole, solid_model::Plane3::Yz, 30., true, true).unwrap();
    let last_feature = app.s.doc.chamfer(mirror, 0.5, vec![]).unwrap();
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    assert_round(&round(&mut app, &mut cx), &[]);
    let name = |app: &App, id| app.s.doc.item(id).unwrap().name.clone();
    let first_name = name(&app, first);
    type_size(&mut app, &mut cx, first, "50");
    let seen = round(&mut app, &mut cx);
    assert_round(&seen, &[&first_name]);
    let (status, _) = last(&seen);
    assert!(status.contains(&format!("{first_name} failed")), "{status}");
    // In the middle: the hole's own failure, the mirror and the chamfer after it.
    type_size(&mut app, &mut cx, first, "1");
    assert_round(&round(&mut app, &mut cx), &[]);
    let last_name = name(&app, last_feature);
    type_size(&mut app, &mut cx, last_feature, "40");
    let seen = round(&mut app, &mut cx);
    assert_round(&seen, &[&last_name]);
    assert_eq!(last(&seen).1, [format!("{last_name} (failed)")]);
}

#[test]
fn an_undo_while_the_round_runs_leaves_nothing_failed() {
    let (mut cx, mut app) = opened(BRACKET);
    type_size(&mut app, &mut cx, CHAMFER, "15");
    app.take_built(&mut cx);
    app.command(&mut cx, Command::Undo);
    let seen = round(&mut app, &mut cx);
    assert_round(&seen, &[]);
    let (status, failed) = last(&seen);
    assert!(failed.is_empty() && !status.contains("failed"), "{status}");
    // And twice quickly: 15, then 4 before the first round is over.
    type_size(&mut app, &mut cx, CHAMFER, "15");
    app.take_built(&mut cx);
    type_size(&mut app, &mut cx, CHAMFER, "4");
    let seen = round(&mut app, &mut cx);
    assert_round(&seen, &["Chamfer 1"]);
    let (status, failed) = last(&seen);
    assert!(failed.is_empty() && !status.contains("failed"), "{status}");
}

#[test]
fn rolled_back_the_chamfer_alone_reads_failed() {
    let (mut cx, mut app) = opened(BRACKET);
    app.pick(&mut cx, Some(CUT), false);
    app.command(&mut cx, Command::RollBack);
    assert_round(&round(&mut app, &mut cx), &[]);
    type_size(&mut app, &mut cx, CHAMFER, "15");
    let seen = round(&mut app, &mut cx);
    assert_round(&seen, &["Chamfer 1"]);
    let (status, failed) = last(&seen);
    assert!(status.contains("Chamfer 1"), "{status}");
    assert_eq!(failed, ["Chamfer 1 (failed)"]);
}

#[test]
fn an_approximate_feature_in_the_middle_of_a_failing_round_never_reads_failed() {
    let (mut cx, mut app) = opened(include_str!("../../../samples/handle-and-funnel.solid"));
    // Sweep 1 is approximate (a curved path); its Mirror in the middle is approximate too,
    // and a Chamfer after it that cannot be built fails the round.
    let mirror = app.s.doc.mirror_with_mode(3, solid_model::Plane3::Yz, 60., true, true).unwrap();
    app.document_changed(&mut cx);
    assert_round(&round(&mut app, &mut cx), &[]);
    let approximate = app.s.bodies.get(&mirror).is_some_and(|b| !b.mesh.exact);
    assert!(approximate, "the mirror of a swept handle is approximate");
    let chamfer = app.s.doc.chamfer(mirror, 50., vec![]).unwrap();
    app.document_changed(&mut cx);
    let seen = round(&mut app, &mut cx);
    let name = app.s.doc.item(chamfer).unwrap().name.clone();
    assert_round(&seen, &[&name]);
    let (status, failed) = last(&seen);
    assert_eq!(failed, [format!("{name} (failed)")], "{status}");
    let mirror_name = app.s.doc.item(mirror).unwrap().name.clone();
    assert!(seen.iter().all(|(status, rows)| !status.contains(&format!("{mirror_name} failed"))
        && !rows.iter().any(|r| r.starts_with(&format!("{mirror_name} (failed")))), "{seen:#?}");
}

/// The reviewer's bracket: Sketch 1's closed profile replaced by a point: Extrude 1, the
/// first solid, cannot build, and every sketch and plane on the part stands on it.
fn bracket_without_its_first_profile() -> String {
    let start = BRACKET.find(r#""next_ids": [7, 7, 12]"#).unwrap();
    let tail = r#""outlines": [{"id": 1, "curves": [1, 2, 3, 4, 5, 6]}]"#;
    let end = BRACKET.find(tail).unwrap() + tail.len();
    format!("{}{}{}", &BRACKET[..start],
        r#""next_ids": [2, 1, 1], "points": [{"id": 1, "at": [2.0, 3.0]}], "curves": [], "constraints": [], "outlines": []"#,
        &BRACKET[end..])
}

fn waiting_rows(seen: &[(String, Vec<String>)]) -> Vec<String> {
    seen.last().unwrap().1.iter().filter(|r| r.contains(" (waiting")).cloned().collect()
}

fn broken_bracket() -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc = Document::from_json(&bracket_without_its_first_profile()).unwrap();
    app.s.worker = Some(display_worker());
    app.document_changed(&mut cx);
    (cx, app)
}

/// Line 6 of Sketch 1 taken out: the first solid's profile is open and Extrude 1 cannot build.
fn break_first_profile(app: &mut App, cx: &mut Cx) {
    app.s.doc.sketch_remove_curve(1, 6).unwrap();
    app.document_changed(cx);
}

fn assert_one_failure_and_its_waiters(seen: &[(String, Vec<String>)]) {
    assert_round(seen, &["Extrude 1"]);
    let (status, failed) = last(seen);
    assert_eq!(failed, ["Extrude 1 (failed)"], "{status}");
    // The part's summary, or a row's own answer that names what it waits for: one failure.
    let summary = status.contains("Extrude 1 failed. ") && status.contains("wait for it");
    let waits = status.contains("waits for Extrude 1, which failed");
    assert!((summary || waits) && !status.contains("other feature"), "{status}");
    let waiting = waiting_rows(seen);
    for name in ["Plane 1", "Sketch 2", "Sketch 3", "Sketch 4", "Mirror 1", "Hole 1"] {
        assert!(waiting.contains(&format!("{name} (waiting for Extrude 1)")), "{name}: {waiting:?}");
    }
}

#[test]
fn a_first_solid_that_cannot_build_is_the_one_failure_and_what_stands_on_it_waits() {
    // The reviewer's file: Sketch 1's profile replaced by a point.
    let (mut cx, mut app) = broken_bracket();
    assert_one_failure_and_its_waiters(&round(&mut app, &mut cx));
    // The designer's bracket, its first profile opened, then repaired with Undo.
    let (mut cx, mut app) = opened(BRACKET);
    break_first_profile(&mut app, &mut cx);
    assert_one_failure_and_its_waiters(&round(&mut app, &mut cx));
    app.command(&mut cx, Command::Undo);
    let seen = round(&mut app, &mut cx);
    assert_round(&seen, &["Extrude 1"]);
    let (status, failed) = last(&seen);
    assert!(failed.is_empty() && waiting_rows(&seen).is_empty(), "{status} {seen:?}");
}

#[test]
fn a_repair_by_undo_before_the_last_answer_and_a_second_part_that_is_fine() {
    let (mut cx, mut app) = opened(BRACKET);
    let other = app.s.doc.add(ShapeKind::Box);
    app.document_changed(&mut cx);
    assert_round(&round(&mut app, &mut cx), &[]);
    let box_name = app.s.doc.item(other).unwrap().name.clone();
    break_first_profile(&mut app, &mut cx);
    let seen = round(&mut app, &mut cx);
    assert_one_failure_and_its_waiters(&seen);
    assert!(seen.last().unwrap().1.contains(&box_name), "the other part is fine: {seen:?}");
    // Broken again, and repaired by Undo before its first answers are taken.
    app.command(&mut cx, Command::Redo);
    app.take_built(&mut cx);
    app.command(&mut cx, Command::Undo);
    let seen = round(&mut app, &mut cx);
    assert_round(&seen, &["Extrude 1"]);
    assert!(last(&seen).1.is_empty() && waiting_rows(&seen).is_empty(), "{seen:?}");
}


mod drafts;

/// The designer's bracket with a separate boss that stands on its first solid: on a face of
/// Extrude 1 itself (`on_plane` false) or on Plane 1, which is on that face (true).
fn bracket_with_a_satellite(on_plane: bool) -> (Cx, App) {
    use solid_engine::Engine;
    let (mut cx, mut app) = opened(BRACKET);
    let sketch = if on_plane {
        app.s.doc.add_sketch_on_plane(3).unwrap()
    } else {
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(2).unwrap()).unwrap();
        let face = (0..mesh.face_info.len()).find(|&i| mesh.face_info[i].normal == Some([0., 1., 0.])
            && mesh.sketch_support(i).is_some()).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sketch = app.s.doc.add_sketch(plane);
        app.s.doc.attach_sketch(sketch, 2, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        sketch
    };
    app.s.doc.try_sketch_add(sketch, solid_engine::Outline::Circle { center: [0., 0.], radius: 3. }).unwrap();
    app.s.doc.extrude(sketch, 5.).unwrap();
    app.document_changed(&mut cx);
    assert_round(&round(&mut app, &mut cx), &[]);
    (cx, app)
}

/// At every moment the status gives a number of waiting features, it is the number of rows
/// the tree shows as "(waiting for ...)" then.
fn assert_counts_agree(seen: &[(String, Vec<String>)]) {
    for (status, rows) in seen {
        let shown = rows.iter().filter(|r| r.contains(" (waiting for ")).count();
        let said = status.split(". ").find_map(|part| {
            let words: Vec<_> = part.split_whitespace().collect();
            match words.as_slice() {
                [n, "features", "wait", ..] | [n, "feature", "waits", ..] => n.parse::<usize>().ok(),
                _ => None,
            }
        });
        if let Some(said) = said {
            assert_eq!(said, shown, "the status says {said}, the tree shows {shown}: {status}\n{rows:?}\n{seen:#?}");
        }
    }
}

#[test]
fn the_status_counts_the_waiting_rows_the_tree_shows_in_every_part() {
    for on_plane in [false, true] {
        for _try in 0..3 {
            let (mut cx, mut app) = bracket_with_a_satellite(on_plane);
            break_first_profile(&mut app, &mut cx);
            let seen = round(&mut app, &mut cx);
            assert_counts_agree(&seen);
            let (status, rows) = seen.last().unwrap();
            let waiting = rows.iter().filter(|r| r.contains(" (waiting for Extrude 1)")).count();
            assert!(waiting >= 13 && status.contains(&format!("{waiting} features wait for it")),
                "{on_plane}: {status} {rows:?}");
            // The boss on its own part waits too.
            assert!(rows.iter().any(|r| r.starts_with("Extrude 4 (waiting for Extrude 1)")), "{rows:?}");
        }
    }
}
mod meanings;
mod orders;
mod health_table;
mod shown_parts;
mod seed_off;
mod approx1;
pub(super) mod bar_fit;
mod rename_exits;
mod field_numbers;
mod bar_history;
mod bar_answers;
mod sketch_area;

pub(crate) fn status_pieces(app: &App) -> Option<StatusPieces> {
    app.bar_content().1.clone()
}
