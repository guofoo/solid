//! N-355. Start at the widget actions, including the field exit before a
//! toolbar press and the list's mapping of a click to a row or a heading.
use super::*;
use bar_fit::readout;
use makepad_widgets::ui_checks::UiCheckTarget;

mod finish;

macro_rules! measured_part {
    ($name:literal) => { include_str!(concat!("../../../../../docs/notes/2026-12-15/finishsay1-stage1-evidence/parts/", $name, ".solid.unchecked")) };
}

mod numbers;
mod support;
mod hidden;

const WINDOWS: [u32; 3] = [760, 1000, 1320];

macro_rules! part {
    ($name:literal) => { include_str!(concat!("../../../../docs/notes/2026-12-14/barfit4-stage1-evidence/parts/", $name, ".solid.unchecked")) };
}

const BOX: &str = part!("none");
const FAILED: &str = part!("F");
const THREE: &str = part!("FFF");

pub(super) fn click(app: &mut App, cx: &mut Cx, id: ItemId, heading: bool, shift: bool, taps: u32) {
    if taps == 2 { click(app, cx, id, heading, shift, 1); }
    let tree = app.ui.object_list(cx, ids!(object_list));
    let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i) == Some((id, heading))).unwrap();
    let uid = tree.portal_list(cx, ids!(list)).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, PortalListAction::ItemClicked {
        item_id: Some(index), abs: Default::default(), taps, modifiers: KeyModifiers { shift, ..Default::default() },
    }));
    app.handle_actions(cx, &actions);
}

fn press(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let uid = app.ui.button(cx, path).widget_uid();
    let actions = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
    app.handle_actions(cx, &actions);
}

fn key(app: &mut App, cx: &mut Cx, key_code: KeyCode) {
    app.handle_event(cx, &Event::KeyDown(KeyEvent { key_code, modifiers: Default::default(), is_repeat: false, time: 0. }));
}

fn type_field(app: &mut App, cx: &mut Cx, field: Field, value: &str, enter: bool) {
    let key = app.s.shown_fields.iter().find(|(_, f, _)| *f == field).unwrap().0;
    let input = app.ui.text_input(cx, &[key]);
    input.set_key_focus(cx);
    app.type_into_field(&input, cx, value);
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(), if enter {
        TextInputAction::Returned(value.to_owned(), Default::default())
    } else { TextInputAction::KeyFocusLost }));
    app.handle_actions(cx, &actions);
}

// round() checks an unabridged status. Here a real width has already been drawn.
fn settle(app: &mut App, cx: &mut Cx) {
    let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !quiet(app) || app.input_is_held() {
        assert!(std::time::Instant::now() < end, "waiting for the bar's document and fields");
        crate::tests::frame_for_asked_field(cx, app);
        app.handle_signal(cx);
        std::thread::yield_now();
    }
}

fn draw(app: &mut App, cx: &mut Cx, target: &mut UiCheckTarget, window: u32) -> String {
    let bar = app.ui.widget(cx, ids!(status_bar));
    for _ in 0..3 {
        target.draw(cx, &bar, dvec2(window as f64, 40.));
        app.refit_bar(cx);
    }
    app.ui.label(cx, ids!(status)).text()
}

#[derive(Debug, Clone, Copy)]
enum Panel { Nothing, Plain, Heading, Several, Pick, Operand, Selected(ItemId), Fit(ItemId) }

fn show(app: &mut App, cx: &mut Cx, panel: Panel, plain: ItemId, marked: ItemId) {
    key(app, cx, KeyCode::Escape);
    if app.s.properties_row().is_some() { key(app, cx, KeyCode::Escape); }
    match panel {
        Panel::Nothing => press(app, cx, ids!(view_fit)),
        Panel::Plain => click(app, cx, plain, false, false, 1),
        Panel::Heading => click(app, cx, plain, true, false, 1),
        Panel::Several => {
            click(app, cx, marked, false, false, 1);
            click(app, cx, plain, false, true, 1);
            assert_eq!(app.s.tree_selection().len(), 2);
        }
        Panel::Pick | Panel::Operand => {
            press(app, cx, ids!(fillet));
            let id = if matches!(panel, Panel::Operand) { marked } else { plain };
            click(app, cx, id, false, false, 1);
            assert!(app.s.feature_pick.is_some() && !app.s.tool_rows().is_empty());
        }
        Panel::Selected(id) | Panel::Fit(id) => {
            click(app, cx, id, false, false, 1);
            if matches!(panel, Panel::Fit(_)) { press(app, cx, ids!(view_fit)); }
        }
    }
}

// One failure per part here. Read owners independently from the names on
// health sentences and the clicked row. Never ask joined() for the closing.
fn check_closing(app: &mut App, cx: &mut Cx, target: &mut UiCheckTarget, size: (u32, f64),
    marked: &[ItemId], panel: Panel, what: &str, failures: &mut Vec<String>) -> usize {
    let (w, width) = size;
    let actual = draw(app, cx, target, w);
    let current = match panel {
        Panel::Selected(id) | Panel::Fit(id) => {
            assert_eq!(app.s.properties_row(), Some((id, false)));
            Some(id)
        }
        _ => None,
    };
    let p = app.status_said.1.as_ref().unwrap();
    if matches!(panel, Panel::Operand) {
        let id = marked[0];
        let detail = app.s.change_notice(id).or_else(|| app.s.failure_text(id)).unwrap();
        if !p.rows.first().is_some_and(|r| r.owners == [id] && r.words == detail) {
            failures.push(format!("{what} {w}: expected a separate notice {detail:?} before the tool prompt, got {actual:?}"));
            key(app, cx, KeyCode::Escape);
            return 0;
        }
    }
    let owners: Vec<_> = p.rows.iter().map(|r| {
        let id = marked.iter().copied().find(|&id| {
            let name = &app.s.doc.item(id).unwrap().name;
            r.words.starts_with(&format!("{name}: ")) || r.words.starts_with(&format!("{name} failed"))
                || r.words.starts_with(&format!("{name} waits for"))
        }).or(current).or_else(|| matches!(panel, Panel::Operand).then_some(marked[0])).unwrap_or_else(|| panic!("{what} {panel:?}: {:?}", r.words));
        if r.owners != [id] { failures.push(format!("{what} {panel:?} {} belongs to {:?}, expected {id}", r.words, r.owners)); }
        id
    }).collect();
    let (expected, omitted) = (0..=owners.len()).rev().find_map(|k| {
        let omitted = &owners[k..];
        let here = current.is_some_and(|id| omitted.contains(&id));
        let elsewhere = omitted.iter().any(|id| Some(*id) != current);
        let closing = match (here, elsewhere) {
            (false, false) => "",
            (true, false) => "The rest is in Properties",
            (true, true) => "The rest is in Properties and at the other marked rows in the tree",
            _ if current.is_some() => "There is more: select another marked row in the tree to read it",
            _ if matches!(panel, Panel::Pick | Panel::Operand) => "There is more: leave the tool, then select a marked row in the tree to read it",
            _ => "There is more: select a marked row in the tree to read it",
        };
        let mut parts = vec![p.receipt.as_str()];
        parts.extend(p.rows[..k].iter().map(|r| r.words.as_str()));
        if matches!(panel, Panel::Operand) {
            parts.insert(1 + usize::from(k > 0), "Pick edges on one body to round, or select the body for all sharp edges. Press Return or Apply.");
        }
        parts.extend(p.after.iter().map(String::as_str));
        parts.push(closing);
        let words = join_status(&parts);
        (app.bar_lines(cx, &words, width) <= 3).then_some((words, omitted))
    }).unwrap();
    if actual != expected { failures.push(format!("{what} {panel:?} {w}: {actual:?}, expected {expected:?}")); }
    if matches!(panel, Panel::Pick | Panel::Operand) { key(app, cx, KeyCode::Escape); }
    for &id in omitted.iter().filter(|&&id| Some(id) == current).chain(omitted.iter().filter(|&&id| Some(id) != current)) {
        if current != Some(id) { click(app, cx, id, false, false, 1); }
        let panel_words = [ids!(selection_note), ids!(build_state)].map(|path| app.ui.label(cx, path).text());
        let detail = app.s.change_notice(id).or_else(|| app.s.failure_text(id)).unwrap();
        if app.s.props_item != Some(id) || !panel_words.iter().any(|s| s.contains(detail.trim_end_matches('.'))) {
            failures.push(format!("{what} {panel:?} {w}: missing {detail:?} in {panel_words:?}"));
        }
    }
    omitted.len()
}

#[test]
fn every_omission_leads_to_the_whole_notice() {
    use solid_model::{Axis, CombineMode, PatternKind, Plane3};
    let widths = readout::measured(WINDOWS);
    let mut failures = Vec::new();
    let (mut cells, mut visits) = (0, 0);
    // row_notice: counted (copies and edge ends), repeat and combination.
    // Health also speaks for failures, including the owner of a wait.
    for (kind, source, first) in [
        ("copies", part!("P3"), 7), ("split", part!("m1"), 6), ("ends", part!("m3"), 6),
        ("Fillet", part!("F"), 21), ("Chamfer", part!("c1"), 6), ("lost", part!("lost"), 6),
        ("apart", part!("none"), 0), ("ineffective", part!("none"), 0),
        ("split cut", BOX, 0), ("repeat", BOX, 0), ("empty cut", BOX, 0),
        ("full count", BOX, 0), ("cut copies", BOX, 0), ("loose repeat", BOX, 0),
    ] {
        for count in 1..=3 {
            let mut doc = Document::from_json(source).unwrap();
            let first = if first != 0 { first } else if kind == "full count" {
                let face = solid_engine::FacePick { point: [0., 5., 0.], normal: [0., 1., 0.] };
                let hole = doc.hole(1, 4., Some(6.), face).unwrap();
                doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }).unwrap()
            } else if kind == "cut copies" {
                let sk = doc.add_sketch_placed(Plane::Xz, [0., 5., 0.], [0.; 3]).unwrap();
                doc.sketch_add(sk, solid_engine::Outline::Rect { center: [0., 0.], size: [4., 4.] }).unwrap();
                let (seed, _) = doc.extrude_on_body(CombineMode::Cut, 1, sk, -4.).unwrap();
                doc.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap()
            } else {
                let b = doc.add(ShapeKind::Box);
                doc.set_position(b, match kind {
                    "apart" | "empty cut" => [90., 0., 0.],
                    "repeat" | "loose repeat" => [0., 10., 0.],
                    _ => [0.; 3],
                });
                let mode = if kind == "empty cut" { CombineMode::Cut } else if kind == "split cut" {
                    doc.set_shape(b, Shape::Box { width: 5., height: 30., depth: 80. });
                    CombineMode::Cut
                } else {
                    if kind == "ineffective" { doc.set_shape(b, Shape::Box { width: 5., height: 5., depth: 5. }); }
                    CombineMode::Union
                };
                let union = doc.combine(mode, &[1, b]).unwrap();
                match kind {
                    "repeat" | "loose repeat" => doc.mirror_with_mode(union, Plane3::Yz,
                        if kind == "repeat" { 0. } else { 80. }, true, false).unwrap(),
                    _ => union,
                }
            };
            let plain = doc.add(ShapeKind::Box);
            let mut marked = vec![first];
            for n in 1..count {
                let body = doc.add(ShapeKind::Box);
                let id = doc.fillet(body, 60., vec![[0., 55., 55.]]).unwrap();
                doc.rename_row(id, &format!("Corner {n} on the long side of the lower mounting plate behind the support for the upper bearing")).unwrap();
                marked.push(id);
            }
            // The failed sketch owns the health sentence. Its waiting
            // extrusion can also have a piece of its own when clicked.
            if kind == "lost" { marked.push(7); }
            let (mut cx, mut app) = orders::opened_as_saved(&doc.to_json());
            round(&mut app, &mut cx);
            let what = format!("{kind}/{count}");
            let mut target = UiCheckTarget::new(&mut cx);
            let tree = app.ui.widget(&cx, ids!(object_list));
            target.draw(&mut cx, &tree, dvec2(230., 900.));
            let list = tree.portal_list(&cx, ids!(list));
            for &id in &marked {
                let (index, row) = app.s.tree_rows().into_iter().enumerate().find(|(_, r)| !r.heading && r.id == id).unwrap();
                assert!(app.s.change_notice(id).or_else(|| app.s.failure_text(id)).is_some(), "{what}: {row:?}");
                let (_, widget) = list.get_item(index).unwrap();
                let button = widget.button(&cx, ids!(name)).text();
                let mark = widget.label(&cx, ids!(notice_mark));
                let name = &app.s.doc.item(id).unwrap().name;
                if matches!(kind, "apart" | "ineffective" | "empty cut" | "split cut" | "repeat" | "loose repeat") && id == first {
                    assert_eq!(&button, name, "{what}: keep the accessible row name");
                }
                if &button == name && !(mark.visible() && mark.text() == "(notice)" && mark.area().rect(&cx).size.x > 0.) {
                    failures.push(format!("{what}: {name} unmarked"));
                }
            }
            for size in widths {
                let check = |app: &mut App, cx: &mut Cx, target: &mut UiCheckTarget, panel, failures: &mut Vec<_>| {
                    check_closing(app, cx, target, size, &marked, panel, &what, failures)
                };
                if kind == "copies" {
                    click(&mut app, &mut cx, first, false, false, 1);
                    if size.0 != WINDOWS[0] { type_field(&mut app, &mut cx, Field::Size(2), "3", true); }
                    type_field(&mut app, &mut cx, Field::Size(2), "6", true);
                    settle(&mut app, &mut cx);
                    assert!(app.status_text().starts_with("Count 6"), "{}", app.status_text());
                    visits += check(&mut app, &mut cx, &mut target, Panel::Fit(first), &mut failures);
                    cells += 1;
                }
                for panel in [Panel::Nothing, Panel::Plain, Panel::Heading, Panel::Several, Panel::Pick, Panel::Operand].into_iter()
                    .chain(marked.iter().flat_map(|&id| [Panel::Selected(id), Panel::Fit(id)])) {
                    show(&mut app, &mut cx, panel, plain, first);
                    visits += check(&mut app, &mut cx, &mut target, panel, &mut failures);
                    cells += 1;
                }
            }
        }
    }
    eprintln!("closing: {cells} cells, {visits} visits, {} faults", failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn refused_shell_names_the_body_in_properties_on_every_selection() {
    use std::sync::Arc;
    let (mut cx,mut app)=crate::tests::widget_tree_without_a_window();
    app.s.doc=Document::from_json(include_str!("../../../../docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-shell.solid.unchecked")).unwrap();
    let root=app.s.doc.roots().into_iter().find(|i| i.is_body()).unwrap().id;
    let history=app.s.doc.build_history(root,&mut MeshEngine::mesh_only(),&||false).unwrap();
    let view=Some(Arc::new(crate::view_mesh(history.rows[&root].mesh.as_ref().unwrap())));
    app.s.install_history(crate::history::EvaluatedPart{
        root,revision:app.s.root_builds.revision,document:app.s.doc.revision(),history,view,
    });
    let mut missing=vec![];
    for selection in 1..=8 {
        app.s.set_input_rows(vec![root]);
        app.refresh_panels(&mut cx);
        let words=app.s.gesture_status();
        app.status(&mut cx,&words);
        let status=app.ui.label(&cx,ids!(status)).text();
        let measure=app.ui.label(&cx,ids!(measure)).text();
        assert!(measure.contains("10906.667"),"{measure}");
        // The repair directions can move to Properties at small widths.
        // The name still tells the reader whose volume the panel gives.
        let (said, pieces) = app.status_said.clone();
        let narrow = app.bar_shows(&mut cx, &said, pieces.as_ref(), 348.);
        if !status.contains("Showing Loft 1") || !status.contains("do not close") || !narrow.contains("Showing Loft 1") {
            missing.push(format!("{selection} {status} / narrow: {narrow}"));
        }
    }
    assert!(missing.is_empty(),"{}",missing.join("\n"));
}

/// The Loft of `Between.solid` with a Chamfer of 100 that fails, a through Hole, and a
/// Fillet of 90 that fails (and with `count` 3 a Chamfer of 80 after it that fails too): the
/// document, the first Chamfer, the failing rows and the part's root.
fn between(count: usize) -> (Document, ItemId, Vec<ItemId>, ItemId) {
    use solid_engine::{FacePick, Outline, Plane};
    let mut d = Document::new();
    let ids = [0., 12., 24.].map(|y| {
        let i = d
            .add_sketch_placed(Plane::Xz, [0., y, 0.], [0.; 3])
            .unwrap();
        d.sketch_add(
            i,
            Outline::Rect {
                center: [0.; 2],
                size: [20., 12.],
            },
        )
        .unwrap();
        i
    });
    let l = d.loft(&ids).unwrap();
    let a = d.chamfer(l, 100., vec![[0., 24., 6.]]).unwrap();
    let h = d
        .hole(
            a,
            4.,
            None,
            FacePick {
                point: [0., 24., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let f = d.fillet(h, 90., vec![[0., 24., 6.]]).unwrap();
    let mut failures = vec![a, f];
    if count == 3 {
        failures.push(d.chamfer(f, 80., vec![[0., 24., -6.]]).unwrap())
    }
    let root = *failures.last().unwrap();
    (d, a, failures, root)
}

/// The part's history, built on triangles, as the worker hands it to the window.
fn install_between(app: &mut App, root: ItemId) {
    let history = app
        .s
        .doc
        .build_history(root, &mut MeshEngine::mesh_only(), &|| false)
        .unwrap();
    let view = Some(std::sync::Arc::new(crate::view_mesh(
        history.rows[&root].mesh.as_ref().unwrap(),
    )));
    app.s.install_history(crate::history::EvaluatedPart {
        root,
        revision: app.s.root_builds.revision,
        document: app.s.doc.revision(),
        history,
        view,
    });
}

fn select_row(app: &mut App, cx: &mut Cx, id: ItemId) {
    app.s.set_input_rows(vec![id]);
    app.refresh_panels(cx);
    let words = app.s.gesture_status();
    app.status(cx, &words);
}

#[test]
fn several_failed_rows_name_the_measured_stock() {
    let mut bad = vec![];
    for count in [2, 3] {
        let (d, a, failures, root) = between(count);
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = d;
        install_between(&mut app, root);
        let mut target = UiCheckTarget::new(&mut cx);
        for width in [483, 760, 1320] {
            for _ in 0..2 {
                for &id in &failures {
                    assert!(app.s.failures.contains_key(&id));
                    select_row(&mut app, &mut cx, id);
                    let status = draw(&mut app, &mut cx, &mut target, width);
                    let measure = app.ui.label(&cx, ids!(measure)).text();
                    // 5760 before the through hole; 5760 - 96π = 5458.407 after it.
                    let (name, volume) = if id == a {
                        ("Loft 1", "5760")
                    } else {
                        ("Hole 1", "5458")
                    };
                    if !status.contains(name) || !measure.contains(volume) {
                        bad.push(format!("{width} {count} {id} {measure}: {status}"))
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// N-473, law H (c), review BU's third read, finding 2: the click comes before the failure.
/// The row is selected while it is still plain, the history arrives after it, nothing is
/// clicked again: the bar is the one a click after the failure gives, and it names Loft 1,
/// whose 5760 mm3 Properties measures (Hole 1 is 5458.407).
#[test]
fn a_click_before_the_failure_names_the_measured_stock() {
    let mut bad = vec![];
    for count in [2, 3] {
        for width in [483, 760, 1320] {
            let [after, before] = [false, true].map(|before| {
                let (d, a, _, root) = between(count);
                let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
                app.s.doc = d;
                // The window has drawn the document it opened: a click is a selection's
                // receipt, not an edit's (`App::refresh_document`).
                app.displayed_revision = app.s.doc.revision();
                let mut target = UiCheckTarget::new(&mut cx);
                if before {
                    select_row(&mut app, &mut cx, a);
                    assert!(!app.s.failures.contains_key(&a), "the failure came before the click");
                    assert_eq!(app.status_text(), "Selected Chamfer 1");
                    // The display's failure comes first, in words the history then replaces
                    // (in the window: "Checking the input to Chamfer 1").
                    app.s.failures.insert(a, solid_engine::BuildError::new("The input is being checked."));
                    app.publish_build_notices(&mut cx, Vec::new());
                    assert!(app.status_text().starts_with("Selected Chamfer 1. "), "{}", app.status_text());
                }
                install_between(&mut app, root);
                app.refresh_panels(&mut cx);
                app.publish_build_notices(&mut cx, Vec::new());
                if !before {
                    select_row(&mut app, &mut cx, a);
                }
                assert!(app.s.failures.contains_key(&a));
                let status = draw(&mut app, &mut cx, &mut target, width);
                (status, app.ui.label(&cx, ids!(measure)).text())
            });
            if before != after || !before.0.contains("Loft 1") || !before.1.contains("5760") {
                bad.push(format!("{width} {count}\n  before: {before:?}\n  after:  {after:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn saved_thin_shell_opens_on_its_stock() {
    let mut d = Document::new();
    let i = d.add(ShapeKind::Box);
    d.set_shape(
        i,
        solid_model::Shape::Box {
            width: 20.,
            height: 24.,
            depth: 12.,
        },
    );
    let id = d.shell(i, 0.00000006, None).unwrap();
    let folder = crate::tests::temp_place::TempPlace::new("thin-shell");
    let file = folder.join("thin.solid");
    d.save(&file).unwrap();
    let before = std::fs::read(&file).unwrap();
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    app.open_from(&mut cx, file.clone());
    crate::tests::wait_for_file(&mut cx, &mut app);
    settle(&mut app, &mut cx);
    app.pick(&mut cx, Some(id), false);
    settle(&mut app, &mut cx);
    assert_eq!(before, std::fs::read(file).unwrap());
    let status = app.ui.label(&cx, ids!(status)).text();
    let measure = app.ui.label(&cx, ids!(measure)).text();
    assert!(
        app.s.failures.contains_key(&id)
            && measure.contains("5760")
            && status.contains("Showing Box 1")
            && status.contains("0.00000006 mm"),
        "{measure} / {status}"
    );
}
