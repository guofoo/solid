//! Time never decides whether a feature exists (N-088): the designer's new Hole, Mirror and
//! Extrude Cut of the fifth by-hand session, through the window's own command path.
use super::*;
use solid_viewport::Part;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../crates/model/tests/fixtures/by-hand-5/");

pub(super) fn open(name: &str) -> (Cx, App, std::path::PathBuf) {
    open_edited(name, "", |text| text)
}

/// The fixture `name` as `edit` leaves its text, in a folder of this test's own.
pub(super) fn open_edited(name: &str, variant: &str, edit: impl FnOnce(String) -> String) -> (Cx, App, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("solid-new-features-{}-{name}{variant}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.solid"));
    std::fs::write(&path, edit(std::fs::read_to_string(format!("{FIXTURES}{name}.solid")).unwrap())).unwrap();
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    app.open_from(&mut cx, path.clone());
    wait_for_file(&mut cx, &mut app);
    (cx, app, dir)
}

/// Takes what the workers finish until `done` holds, up to the gate's wait.
pub(super) fn until(cx: &mut Cx, app: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    let limit = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !done(app) {
        assert!(std::time::Instant::now() < limit, "waiting until {what}: {}", app.ui.label(cx, ids!(status)).text());
        app.take_built(cx);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

pub(super) fn root(app: &App) -> ItemId {
    let roots: Vec<_> = app.s.doc.roots().into_iter().filter(|i| i.is_body()).map(|i| i.id).collect();
    assert_eq!(roots.len(), 1, "{:?}", app.s.doc.roots().iter().map(|i| &i.name).collect::<Vec<_>>());
    roots[0]
}

/// The part is shown exact, by the display worker's final answer.
pub(super) fn exact(app: &App) -> bool {
    let id = root(app);
    app.s.bodies.get(&id).is_some_and(|b| b.current && b.mesh.exact) && !app.s.root_builds.pending.contains(&id)
}

fn named(app: &App, name: &str) -> Option<ItemId> {
    app.s.doc.items().iter().find(|i| i.name == name).map(|i| i.id)
}

/// The command's CPU from the press to its row: the press and the worker's answer.
fn command_to_row(cx: &mut Cx, app: &mut App, row: &str, press: impl FnOnce(&mut Cx, &mut App)) -> std::time::Duration {
    let ((), cost) = solid_engine::exact_cost(|| {
        press(cx, app);
        until(cx, app, &format!("{row} is a row of the tree"), |app| named(app, row).is_some());
    });
    cost.cpu
}

#[test]
fn a_new_hole_on_the_vented_cover_makes_its_row_and_ends_exact() {
    let (mut cx, mut app, dir) = open("cover-mirror-timeout");
    until(&mut cx, &mut app, "the cover is exact", exact);
    let body = root(&app);
    let mesh = app.s.bodies[&body].mesh.clone();
    let (face, info) = mesh.face_info.iter().enumerate()
        .filter(|(_, f)| f.normal.is_some_and(|n| n[1] > 0.999))
        .min_by(|a, b| a.1.middle[1].total_cmp(&b.1.middle[1])).unwrap();
    app.s.pick_part(Some(PickedPart { body, part: Part::Face(face as u32), point: info.middle, normal: [0., 1., 0.] }), false);
    let cpu = command_to_row(&mut cx, &mut app, "Hole 3", |cx, app| { app.command(cx, Command::Finish(finish::Finish::Hole)); });
    eprintln!("cover Hole: {cpu:?} of CPU from the press to the row");
    let before = mesh.volume;
    until(&mut cx, &mut app, "the cover with Hole 3 is exact", exact);
    let after = app.s.bodies[&root(&app)].mesh.volume;
    assert!(before - after > 1. && before - after < 100., "{before} -> {after}");
    // Undo takes the row away in one step.
    app.undo(&mut cx);
    assert!(named(&app, "Hole 3").is_none());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_mirror_of_a_hole_on_the_cover_makes_its_row() {
    let (mut cx, mut app, dir) = open_edited("cover-mirror-timeout", "-mirror", |text| text);
    until(&mut cx, &mut app, "the cover is exact", exact);
    let hole = named(&app, "Hole 2").unwrap();
    app.s.selection = vec![hole];
    let cpu = command_to_row(&mut cx, &mut app, "Mirror 3", |cx, app| {
        app.command(cx, Command::Pattern(patterns::PatternTool::Mirror));
        app.mirror_chosen(cx, Some(solid_engine::Plane3::Yz));
    });
    eprintln!("cover Mirror: {cpu:?} of CPU from the press to the row");
    until(&mut cx, &mut app, "the mirrored cover is exact", exact);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_cut_from_a_plane_above_the_cover_is_answered_in_words_or_makes_its_row() {
    // The designer's plane, 20 above Top: a Blind 10 cut from it ends above the rim (at 7). It
    // used to be dropped for time; it is now refused at once, in words.
    let (mut cx, mut app, dir) = open("cover-planecut-timeout");
    until(&mut cx, &mut app, "the cover is exact", exact);
    app.s.selection = vec![named(&app, "Sketch 5").unwrap()];
    app.command(&mut cx, Command::Sketch(SketchCommand::Feature(features::Feature::Cut)));
    until(&mut cx, &mut app, "the cut is answered", |app| app.s.pending_extrusion.is_none());
    let status = app.ui.label(&cx, ids!(status)).text();
    assert!(status.contains("removes no material") && !status.contains("timed out"), "{status}");
    let _ = std::fs::remove_dir_all(dir);
    // One step to the side: the plane 9 above Top, where the cut reaches the plate.
    let (mut cx, mut app, dir) = open_edited("cover-planecut-timeout", "-9", |text| text.replace("\"offset\": 20.0", "\"offset\": 9.0"));
    until(&mut cx, &mut app, "the cover is exact", exact);
    app.s.selection = vec![named(&app, "Sketch 5").unwrap()];
    let before = app.s.bodies[&root(&app)].mesh.volume;
    let cpu = command_to_row(&mut cx, &mut app, "Cut 3", |cx, app| {
        app.command(cx, Command::Sketch(SketchCommand::Feature(features::Feature::Cut)));
    });
    eprintln!("cover plane Cut: {cpu:?} of CPU from the press to the row");
    until(&mut cx, &mut app, "the cut cover is exact", exact);
    let removed = before - app.s.bodies[&root(&app)].mesh.volume;
    assert!(removed > 1., "{before} -> {removed}");
    let _ = std::fs::remove_dir_all(dir);
}
