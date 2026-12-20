//! N-382. Deliver window events with the worker mailboxes held. A button action is the
//! platform's action, including the group around a portal row's name. Only Makepad's
//! private tap count is supplied for that button.
use super::*;
use crate::answer_gate::{Answer as Mail, AnswerGate, ANSWERS};
use crate::tests::{widget_tree_without_a_window, worker_notice};
use Answer::*;
use Entry::*;
use Order::*;

choices!(Order, Before, During, After, Preview, OldAnswer, Recovery, Selection, File, Escape, Twice);
const GUIDE: &str = include_str!("../../../docs/notes/2026-12-14/areawait1-handback-evidence/guide.solid.unchecked");
const ROLLED: &str = include_str!("../../../docs/notes/2026-12-14/review-bh-evidence/rollback-input.solid.unchecked");
const FACE: &str = include_str!("../../../docs/notes/2026-12-05/review-t-work/face-click.solid");
const WAIT: &str = "Checking support edges for Sketch 3. Esc cancels";

fn fixture(way: Entry, outcome: Answer, order: Order) -> (Document, ItemId, ItemId) {
    if outcome == Waiting {
        // The face of a failed Fillet becomes available through recovery of its Box.
        let text = FACE.replace("\"next_id\": 3", "\"next_id\": 4")
            .replace("\"body\":1", "\"body\":3")
            .replacen("\"position\": [0.0, 5.0, 0.0]", "\"position\": [0.0, 0.0, 0.0]", 1)
            .replace("\"id\": 2,\n      \"name\": \"Sketch 1\"", r#""id":3,"name":"Fillet 1","fillet":{"source":1,"radius":20.0,"edges":[[0,5,30]]},"suppressed":false,"position":[0,5,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true},{"id": 2, "name": "Sketch 1""#);
        let mut doc = Document::from_json(&text).unwrap();
        doc.rename(2, "Sketch 3");
        doc.sketch_add_point(2, [0., 0.], &[]).unwrap();
        let parent = if way == Points {
            doc.hole_at_sketch_points_from(3, 2, Default::default(), 3., None, None).unwrap()
        } else if way == FeatureMenu {
            doc.sketch_add(2, solid_engine::Outline::Rect { center: [0., 0.], size: [4., 4.] }).unwrap();
            doc.extrude(2, 3.).unwrap()
        } else {
            3
        };
        return (doc, 2, parent);
    }
    // Put a failing Fillet on the stock followed by both curves. Only
    // recovery of Cut 1 can now say if those curves survived.
    let recovery = order == Recovery;
    let guide = if recovery {
        GUIDE.replace(r#""next_id": 8"#,r#""next_id": 9"#)
            .replace(r#"{"id": 6, "name": "Sketch 3""#,r#"{"id": 8, "name": "Fillet 1", "fillet":{"source":5,"radius":200.0,"edges":[]},"suppressed":false,"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}, {"id": 6, "name": "Sketch 3""#)
            .replace("[[5, 5, 5], [6, 7, 5]]","[[5, 5, 8], [6, 7, 8]]")
    } else {
        GUIDE.to_owned()
    };
    guide_fixture(way, outcome, order, &guide)
}

fn guide_fixture(way: Entry, outcome: Answer, order: Order, guide: &str) -> (Document, ItemId, ItemId) {
    let recovery = order == Recovery;
    let mut d = if way == Points {
        let (body, _) = guide.rsplit_once(", {\"id\": 7, \"name\": \"Extrude 3\"").unwrap();
        Document::from_json(&format!("{body}]}}")).unwrap()
    } else {
        Document::from_json(if outcome == Rolled { ROLLED } else { &guide }).unwrap()
    };
    if outcome == Lost {
        assert!(d.sketch_remove(1, 1));
        d.sketch_add(1, solid_engine::Outline::Circle { center: [0., 0.], radius: 60. }).unwrap();
    }
    if outcome == Free && order != OldAnswer {
        d.release_part_edge(6, 5).unwrap();
        d.release_part_edge(6, 6).unwrap();
        assert!(!d.sketch_has_support(6));
    }
    let parent = if way == Points {
        d.sketch_add_point(6, [-20., 0.], &[]).unwrap();
        d.hole_at_sketch_points_from(if recovery { 8 } else { 5 }, 6, Default::default(), 3., None, None).unwrap()
    } else {
        7
    };
    (Document::from_json(&d.to_json()).unwrap(), 6, parent)
}

fn draw(app: &mut App, cx: &mut Cx) {
    for w in cx.windows.id_iter().collect::<Vec<_>>() {
        cx.windows[w].window_geom.inner_size = dvec2(1400., 900.);
        cx.windows[w].window_geom.dpi_factor = 1.;
    }
    cx.redraw_all();
    let draw = Event::Draw(std::mem::take(&mut cx.new_draw_event));
    app.handle_event(cx, &draw);
    while !cx.new_actions.is_empty() {
        let actions = std::mem::take(&mut cx.new_actions);
        app.handle_event(cx, &Event::Actions(actions));
    }
}

fn actions(app: &mut App, cx: &mut Cx, emit: impl FnOnce(&mut Cx)) {
    let actions = cx.capture_actions(emit);
    app.handle_event(cx, &Event::Actions(actions));
}

fn button(app: &mut App, cx: &mut Cx, path: &[LiveId]) {
    let uid = app.ui.button(cx, path).widget_uid();
    actions(app, cx, |cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
}

fn row(app: &mut App, cx: &mut Cx, id: ItemId, taps: u32) {
    let tree = app.ui.object_list(cx, ids!(object_list));
    let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i) == Some((id, false))).unwrap();
    click_row_at(app, cx, index, taps);
}

fn click_row_at(app: &mut App, cx: &mut Cx, index: usize, taps: u32) {
    let uid = app.ui.object_list(cx, ids!(object_list)).portal_list(cx, ids!(list)).widget_uid();
    actions(app, cx, |cx| {
        cx.widget_action(
            uid,
            PortalListAction::ItemClicked {
                item_id: Some(index),
                abs: Default::default(),
                taps,
                modifiers: Default::default(),
            },
        )
    });
}

fn request(app: &mut App, cx: &mut Cx, way: Entry, id: ItemId, parent: ItemId) {
    match way {
        Toolbar => {
            row(app, cx, id, 1);
            button(app, cx, ids!(edit_sketch));
        }
        Row => {
            row(app, cx, id, 1);
            row(app, cx, id, 2);
        }
        Name => {
            draw(app, cx);
            let tree = app.ui.object_list(cx, ids!(object_list));
            let list = tree.portal_list(cx, ids!(list));
            let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i) == Some((id, false))).unwrap();
            let (_, widget) = list.get_item(index).expect("drawn sketch row");
            let uid = widget.button(cx, ids!(name)).widget_uid();
            for second in [false, true] {
                if second {
                    tree.second_name_press(id);
                }
                actions(app, cx, |cx| {
                    cx.group_widget_actions(list.widget_uid(), widget.widget_uid(), |cx| {
                        cx.widget_action(uid, ButtonAction::Clicked(Default::default()))
                    })
                });
            }
        }
        SketchMenu | FeatureMenu => {
            let target = if way == SketchMenu { id } else { parent };
            let tree = app.ui.object_list(cx, ids!(object_list));
            let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i) == Some((target, false))).unwrap();
            let uid = tree.portal_list(cx, ids!(list)).widget_uid();
            actions(app, cx, |cx| {
                cx.widget_action(uid, PortalListAction::ItemContextMenu { item_id: index, abs: dvec2(60., 210.) })
            });
            let menu = app.ui.widget(cx, ids!(tree_menu));
            let edit = menu.borrow::<tree_menu::TreeMenu>().unwrap().edit_index();
            actions(app, cx, |cx| cx.widget_action(menu.widget_uid(), tree_menu::MenuAction::Chosen(edit)));
        }
        Points => {
            row(app, cx, parent, 1);
            button(app, cx, ids!(hole_points));
        }
    }
}

fn wait(app: &mut App, kind: Mail) {
    let end = std::time::Instant::now() + worker_failures::GATE_WAIT;
    while app.s.gate_has_all(kind) == Some(false) {
        assert!(std::time::Instant::now() < end, "waiting for {kind:?} answers");
        worker_notice::wait(end, format_args!("all {kind:?} answers for entry"));
    }
}

fn settle(app: &mut App, cx: &mut Cx) {
    for kind in ANSWERS {
        app.s.gate_release(kind);
    }
    app.handle_event(cx, &Event::Signal);
    crate::refresh::tests::round(app, cx);
    app.handle_event(cx, &Event::Signal);
    // Deliver the projection that the final dispatch can request on
    // discovering that recovery changed the stock under the first one.
    if app.s.entry.is_some() && !app.s.nested_builds.pending.is_empty() {
        crate::refresh::tests::round(app, cx);
        app.handle_event(cx, &Event::Signal);
    }
}

fn mouse(app: &mut App, cx: &mut Cx, down: bool) {
    let window_id = app.ui.window(cx, ids!(main_window)).window_id().unwrap();
    let abs = dvec2(540., 410.);
    let button = MouseButton::PRIMARY;
    let event = if down {
        Event::MouseDown(MouseDownEvent {
            abs,
            button,
            window_id,
            modifiers: Default::default(),
            handled: std::cell::Cell::new(app.ui.widget(cx, ids!(viewport)).area()),
            time: 1.,
        })
    } else {
        Event::MouseUp(MouseUpEvent { abs, button, window_id, modifiers: Default::default(), time: 1.1 })
    };
    app.handle_event(cx, &event);
}

fn part(app: &App, cx: &Cx) -> bool {
    app.s.editor.is_none() && !app.ui.view(cx, ids!(sketch_bar)).visible()
}

struct Projection;
impl dimensions::Projects for Projection {
    fn project(&self, p: [f64; 2]) -> Option<[f64; 2]> {
        Some([400. + p[0] * 4., 400. - p[1] * 4.])
    }
    fn hit(&self, at: [f64; 2]) -> Option<([f64; 2], f64)> {
        Some(([(at[0] - 400.) / 4., (400. - at[1]) / 4.], 2.))
    }
}

fn cell(way: Entry, outcome: Answer, order: Order) {
    let (doc, id, parent) = fixture(way, outcome, order);
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = doc;
    let stale_support = order == OldAnswer && matches!(outcome, Free | Rolled);
    if order == OldAnswer && !stale_support {
        if outcome == Waiting {
            app.s.doc.sketch_add_point(id, [23., 11.], &[]).unwrap();
        } else {
            app.s.doc.sketch_move_point(3, 1, [0., -20.]).unwrap();
        }
    }
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    if stale_support {
        wait(&mut app, Mail::Nested);
        if outcome == Free {
            app.s.doc.release_part_edge(id, 5).unwrap();
            app.s.doc.release_part_edge(id, 6).unwrap();
            app.document_changed(&mut cx);
        }
    }
    if outcome == Rolled {
        row(&mut app, &mut cx, if way == Points { parent } else { 8 }, 1);
        assert!(app.command(&mut cx, Command::RollBack));
        assert!(app.s.rolled_rows().contains(&id));
    }
    if order == Before {
        settle(&mut app, &mut cx);
    }
    if order == OldAnswer && !stale_support {
        wait(&mut app, Mail::Nested);
        let previous = app.s.nested_builds.revision;
        assert!(app.s.doc.undo());
        app.document_changed(&mut cx);
        assert_ne!(previous, app.s.nested_builds.revision);
    }
    // Free and rolled results need no mail. A held key nevertheless
    // leaves the part on screen for another input before settlement.
    let immediate = matches!(outcome, Free | Rolled);
    let hold = immediate && order != Before;
    let key = KeyEvent { key_code: KeyCode::KeyA, modifiers: Default::default(), is_repeat: false, time: 1. };
    if hold {
        app.handle_event(&mut cx, &Event::KeyDown(key));
    }
    let before = app.s.doc.to_json();
    request(&mut app, &mut cx, way, id, parent);
    assert_eq!(app.s.doc.to_json(), before, "entry edited the file");
    if order != Before {
        assert!(part(&app, &cx) && app.status_text().contains(WAIT), "waiting: {}", app.status_text());
        if outcome == Waiting && matches!(order, During | After | Selection | File | Escape | Twice) {
            wait(&mut app, Mail::Nested);
            app.s.gate_release(Mail::Nested);
            app.handle_event(&mut cx, &Event::Signal);
            assert!(app.s.failures.contains_key(&id) && part(&app, &cx), "waiting for recovery");
        }
        match order {
            During => {
                draw(&mut app, &mut cx);
                mouse(&mut app, &mut cx, true);
                assert_eq!(app.ui.solid_viewport(&cx, ids!(viewport)).taps().unwrap().count(), 1);
                settle(&mut app, &mut cx);
                if !immediate {
                    // A failed Hole can publish its positions in the final
                    // part history. nested_job then retires that row.
                    assert!(app.s.nested_builds.finalized.contains(&id) || app.s.history.row(id).is_some());
                    let expected = if outcome == Lost { Lost } else { Solved };
                    assert_eq!(app.s.entry_answer(id), expected);
                }
                assert!(part(&app, &cx), "opened under a press");
                mouse(&mut app, &mut cx, false);
            }
            Preview | OldAnswer => {
                wait(&mut app, Mail::Nested);
                if order == Preview {
                    app.s.gate.as_mut().unwrap().withheld.insert(id);
                    app.s.gate_release(Mail::Nested);
                } else {
                    // The old preview and its final answer were both queued before
                    // the second request. No answer of the new generation is let out.
                    app.s.gate_release_some(Mail::Nested, 2);
                }
                app.handle_event(&mut cx, &Event::Signal);
                if !immediate {
                    assert!(app.s.nested_builds.pending.contains(&id), "the final answer is still held");
                }
                assert!(part(&app, &cx) && app.status_text().contains(WAIT), "early reply");
                app.s.gate.as_mut().unwrap().withheld.clear();
            }
            Recovery => {
                wait(&mut app, Mail::Nested);
                app.s.gate_release(Mail::Nested);
                app.handle_event(&mut cx, &Event::Signal);
                assert!(app.s.failures.contains_key(&id), "the raw failure arrived");
                assert!(part(&app, &cx), "opened on raw failure");
            }
            Selection | File | Escape => {
                let why = match order {
                    Selection => {
                        row(&mut app, &mut cx, 1, 1);
                        "selection changed"
                    }
                    File => {
                        app.replace_document(&mut cx, Document::from_json(GUIDE).unwrap());
                        app.document_changed(&mut cx);
                        app.handle_event(&mut cx, &Event::Signal);
                        "document changed"
                    }
                    Escape => {
                        app.handle_event(
                            &mut cx,
                            &Event::KeyDown(KeyEvent {
                                key_code: KeyCode::Escape,
                                modifiers: Default::default(),
                                is_repeat: false,
                                time: 1.,
                            }),
                        );
                        "Edit Sketch cancelled"
                    }
                    _ => unreachable!(),
                };
                assert!(part(&app, &cx) && app.status_text().contains(why), "cancel: {}", app.status_text());
                if hold {
                    app.handle_event(&mut cx, &Event::KeyUp(key));
                }
                settle(&mut app, &mut cx);
                assert!(part(&app, &cx), "opened after cancellation");
                return;
            }
            Twice => {
                let job = app.s.nested_builds.revision;
                button(&mut app, &mut cx, ids!(edit_sketch));
                assert_eq!(app.s.nested_builds.revision, job);
                assert!(part(&app, &cx) && app.status_text().contains(WAIT));
            }
            After => {}
            Before => unreachable!(),
        }
        if hold {
            settle(&mut app, &mut cx);
            assert!(part(&app, &cx), "opened with key held");
            app.handle_event(&mut cx, &Event::KeyUp(key));
        }
        settle(&mut app, &mut cx);
    }
    if outcome == Rolled {
        assert!(
            part(&app, &cx) && app.status_text().to_lowercase().contains("roll forward"),
            "rolled: {}",
            app.status_text()
        );
        return;
    }
    assert!(
        app.ui.view(&cx, ids!(sketch_bar)).visible() && app.s.editor.as_ref().map(|e| e.id) == Some(id),
        "open: {}",
        app.status_text()
    );
    assert!(!app.status_text().contains(WAIT));
    if order == During {
        assert_eq!(app.ui.solid_viewport(&cx, ids!(viewport)).taps().unwrap().count(), 0, "a part click crossed entry");
    }
    assert!(app.s.unchecked_editor().is_none());
    assert_eq!(app.s.doc.to_json(), before, "opening wrote a pose");
    if order == Recovery && outcome != Waiting {
        assert!(app.s.history.omitted_items().contains(&8));
    }
    if outcome == Lost {
        assert!(app.s.build_failure(id).is_some_and(|e| e.is_lost_curve()));
        assert!(
            way == Points || app.status_text().contains("Click the lost curve, then press Delete to remove it"),
            "{}",
            app.status_text()
        );
    }
    if outcome == Waiting {
        assert!(app.s.history.omitted_items().contains(&3));
        assert!(app.s.display_pose(id).is_some());
    }
    if outcome != Lost || way == Points {
        let first = if way == Points { "Point: click to place a point" } else { "Pick: click an outline to edit it" };
        assert!(app.status_text().starts_with(first), "{}", app.status_text());
    }
    if outcome != Solved {
        return;
    }
    let point = |d: &Document| dimensions::lookup(&d.sketch_geometry(id).unwrap().points, 2).unwrap()[0];
    let pose = app.s.display_geometry(id).unwrap();
    assert_eq!(dimensions::lookup(&pose.points, 2).unwrap()[0], 22.5);
    let mut captions = Vec::new();
    app.ui.widget(&cx, ids!(constraint_rows)).children(&mut |_, w| captions.push(w.text()));
    assert!(captions.iter().any(|w| w.contains("100 mm (reference)")), "{captions:?}");
    if matches!(order, During | After | Twice | OldAnswer) {
        use dimensions::Pick;
        let diameter = matches!(order, During | Twice);
        if diameter {
            button(&mut app, &mut cx, ids!(sketch_dimension));
        }
        let second = if diameter { Pick::Curve(7) } else { Pick::Datum(solid_model::SketchDatum::VerticalAxis) };
        app.s.editor.as_mut().unwrap().picked = vec![Pick::Point(2), second];
        let old = features::sketch(&app.s.doc, id).unwrap().constraints.clone();
        if diameter {
            let at = dimensions::Projects::project(&Projection, [-40., -30.]).unwrap();
            app.sketch_pick(&mut cx, at, None, false, false, &Projection);
        } else {
            button(&mut app, &mut cx, ids!(sketch_dimension));
        }
        let saved = Document::from_json(&app.s.doc.save_snapshot().into_document().to_json()).unwrap();
        let made = features::sketch(&saved, id)
            .unwrap()
            .constraints
            .iter()
            .find(|(key, c)| dimensions::value(*c).is_some() && !old.iter().any(|(k, _)| k == key))
            .map(|(_, c)| *c);
        if diameter {
            assert_eq!(made, Some(solid_engine::Constraint::DiameterToLine(2, 7, 75.)), "{}", app.status_text());
        } else {
            assert!(matches!(made, Some(solid_engine::Constraint::DistanceToLine(2, _, 22.5))), "{made:?}");
        }
        return;
    }
    let editor = app.s.editor.as_mut().unwrap();
    editor.picked = vec![dimensions::Pick::Curve(5)];
    button(&mut app, &mut cx, ids!(release_edge));
    let saved = Document::from_json(&app.s.doc.save_snapshot().into_document().to_json()).unwrap();
    assert_eq!(
        point(&saved),
        22.5,
        "after Release Reference: {} unchanged {}",
        app.status_text(),
        before == saved.to_json()
    );
    assert!(!features::sketch(&saved, id).unwrap().is_part_curve(5));
    button(&mut app, &mut cx, ids!(finish_sketch));
    settle(&mut app, &mut cx);
    if way != Points {
        assert!((app.s.bodies[&7].mesh.volume - 3600.).abs() < 1e-6);
    }
}

#[test]
fn entry_by_answer_by_input_order() {
    let mut total = 0;
    let mut made = 0;
    let mut red = Vec::new();
    for &way in Entry::ALL {
        for &answer in Answer::ALL {
            for &order in Order::ALL {
                total += 1;
                let excluded = match (answer, order) {
                    (Free, Preview | Recovery) => Some("no support job can preview or recover edges for a free sketch"),
                    (Rolled, Preview | Recovery) => Some(
                        "rollback removes this row from the build, so no current support preview or recovery is due",
                    ),
                    _ => None,
                };
                if let Some(reason) = excluded {
                    eprintln!("excluded {way:?} {answer:?} {order:?}: {reason}");
                    continue;
                }
                made += 1;
                if std::panic::catch_unwind(|| cell(way, answer, order)).is_err() {
                    eprintln!("RED {way:?} {answer:?} {order:?}");
                    red.push((way, answer, order));
                }
            }
        }
    }
    eprintln!("entry table: {total} combinations, {made} applicable, {} red", red.len());
    assert_eq!((total, made), (300, 276));
    assert!(red.is_empty(), "{red:?}");
}

fn pending() -> (Cx, App) {
    pending_with(Document::from_json(GUIDE).unwrap())
}

fn pending_with(doc: Document) -> (Cx, App) {
    let (mut cx, mut app) = reentry::start(doc);
    request(&mut app, &mut cx, Toolbar, 6, 7);
    assert!(part(&app, &cx) && app.status_text().contains(WAIT));
    (cx, app)
}

#[test]
fn the_button_and_its_release_belong_to_the_part() {
    let (mut cx, mut app) = pending();
    draw(&mut app, &mut cx);
    mouse(&mut app, &mut cx, true);
    settle(&mut app, &mut cx);
    assert!(part(&app, &cx), "entered under button");
    mouse(&mut app, &mut cx, false);
    assert!(part(&app, &cx), "entered before release actions");
    // A release on a row produces the part's selection. There must never
    // have been a sketch open in which to read it.
    row(&mut app, &mut cx, 1, 1);
    assert_eq!(app.s.inputs().rows(), [1]);
    assert!(part(&app, &cx) && app.status_text().contains("selection changed"));
}

#[test]
fn a_new_selection_ends_entry() {
    cell(Toolbar, Solved, Selection);
}

#[test]
fn the_first_sketch_click_is_a_first_click() {
    cell(Name, Solved, During);
}

#[test]
fn a_different_generation_is_not_the_answer() {
    cell(Toolbar, Solved, OldAnswer);
}

#[test]
fn a_part_key_and_a_menu_wait_for_their_own_end() {
    let (mut cx, mut app) = pending();
    let key = KeyEvent { key_code: KeyCode::KeyA, modifiers: Default::default(), is_repeat: false, time: 1. };
    app.handle_event(&mut cx, &Event::KeyDown(key.clone()));
    settle(&mut app, &mut cx);
    assert!(part(&app, &cx));
    app.open_tree_menu(&mut cx, dvec2(55., 177.), tree_menu::Target::Row(6, false));
    app.handle_event(&mut cx, &Event::KeyUp(key));
    assert!(part(&app, &cx) && app.tree_menu_open(&cx));
    app.close_tree_menu(&mut cx);
    app.handle_event(&mut cx, &Event::Signal);
    assert_eq!(app.s.editor.as_ref().unwrap().drawing.tool, SketchTool::Pick);
}

#[test]
fn a_part_edit_or_another_tool_ends_entry() {
    for (command, words) in
        [(Command::Tool(Tool::Move), "Another tool is active"), (Command::Visibility(5, false), "part was edited")]
    {
        let (mut cx, mut app) = pending();
        app.command(&mut cx, command);
        assert!(part(&app, &cx) && app.status_text().contains(words), "{}", app.status_text());
        settle(&mut app, &mut cx);
        assert!(part(&app, &cx));
    }
}

#[test]
fn an_answer_cannot_take_a_name_being_typed() {
    let (mut cx, mut app) = pending();
    draw(&mut app, &mut cx);
    let key = app.s.shown_fields.iter().find(|(_, f, _)| *f == fields::Field::Name).unwrap().0;
    let input = app.ui.text_input(&cx, &[key]);
    input.set_key_focus(&mut cx);
    input.set_text(&mut cx, "Fixture plate");
    actions(&mut app, &mut cx, |cx| cx.widget_action(input.widget_uid(), TextInputAction::Changed(input.text())));
    settle(&mut app, &mut cx);
    assert!(part(&app, &cx));
    assert_eq!(input.text(), "Fixture plate");
    actions(&mut app, &mut cx, |cx| {
        cx.widget_action(input.widget_uid(), TextInputAction::Returned(input.text(), Default::default()))
    });
    assert!(part(&app, &cx) && app.status_text().contains("part was edited"), "{}", app.status_text());
    let saved = Document::from_json(&app.s.doc.save_snapshot().into_document().to_json()).unwrap();
    assert_eq!(saved.item(6).unwrap().name, "Fixture plate");
}

#[test]
fn the_part_gets_a_queued_click_before_a_ready_answer() {
    let (mut cx, mut app) = pending();
    let uid = app.ui.widget(&cx, ids!(viewport)).widget_uid();
    cx.widget_action(uid, ViewportAction::Pick { id: None, additive: false });
    settle(&mut app, &mut cx);
    assert!(app.s.nested_builds.finalized.contains(&6));
    assert!(part(&app, &cx), "a queued part click would land in Edit Sketch");
    let batch = std::mem::take(&mut cx.new_actions);
    app.handle_event(&mut cx, &Event::Actions(batch));
    assert!(app.s.inputs().rows().is_empty());
    assert!(part(&app, &cx) && app.status_text().contains("selection changed"), "{}", app.status_text());
}

#[test]
fn a_ready_answer_waits_for_held_input() {
    let (mut cx, mut app) = pending();
    mouse(&mut app, &mut cx, true);
    settle(&mut app, &mut cx);
    mouse(&mut app, &mut cx, false);
    app.deferred_input =
        deferred_input::DeferredInput::with_item(deferred_input::After::Command(Command::Pick(Some(1), false)));
    app.handle_event(&mut cx, &Event::Signal);
    assert_eq!(app.s.inputs().rows(), [1]);
    assert!(part(&app, &cx) && app.s.entry.is_none());
}

#[test]
fn free_needs_no_worker_and_a_long_name_keeps_escape() {
    for answer in [Free, Solved] {
        let (mut doc, id, parent) = fixture(Toolbar, answer, Before);
        doc.rename(id, &"Long sketch name ".repeat(8));
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.s.doc = doc;
        app.s.worker = Some(display_worker());
        app.s.gate = Some(AnswerGate::holding_all());
        app.document_changed(&mut cx);
        request(&mut app, &mut cx, Toolbar, id, parent);
        if answer == Free {
            assert!(app.s.editor.is_some());
        } else {
            assert!(
                part(&app, &cx) && app.status_text().contains("…") && app.status_text().contains("Esc cancels"),
                "{}",
                app.status_text()
            );
        }
    }
}

mod transition;
mod endings;
mod reentry;
mod jobs;
mod law_v;

#[test]
fn a_recovered_projection_opens_at_the_built_point() {
    cell(Toolbar, Solved, Recovery);
}

#[test]
fn bs_reenter_after_cancelled_recovery() {
    let (doc, id, parent) = fixture(Toolbar, Solved, Recovery);
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = doc;
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    request(&mut app, &mut cx, Toolbar, id, parent);
    assert!(app.status_text().contains(WAIT));
    app.handle_event(
        &mut cx,
        &Event::KeyDown(KeyEvent {
            key_code: KeyCode::Escape,
            modifiers: Default::default(),
            is_repeat: false,
            time: 1.,
        }),
    );
    app.handle_event(
        &mut cx,
        &Event::KeyUp(KeyEvent {
            key_code: KeyCode::Escape,
            modifiers: Default::default(),
            is_repeat: false,
            time: 1.,
        }),
    );
    settle(&mut app, &mut cx);
    assert!(app.s.entry.is_none() && app.s.editor.is_none());
    assert!(app.s.history.omitted_items().contains(&8));
    eprintln!(
        "prior projection {} pending {} final {} unchecked {}",
        app.s.plane_projection_requested(id),
        app.s.nested_builds.pending.contains(&id),
        app.s.nested_builds.finalized.contains(&id),
        app.s.support_unchecked(id)
    );
    request(&mut app, &mut cx, Toolbar, id, parent);
    settle(&mut app, &mut cx);
    assert_eq!(app.s.editor.as_ref().map(|e| e.id), Some(id));
    let pose = app.s.display_geometry(id).unwrap();
    eprintln!("point {:?} {}", dimensions::lookup(&pose.points, 2), app.status_text());
    app.s.editor.as_mut().unwrap().picked = vec![dimensions::Pick::Curve(5)];
    button(&mut app, &mut cx, ids!(release_edge));
    let saved = app.s.doc.save_snapshot().into_document();
    assert!(!features::sketch(&saved, id).unwrap().is_part_curve(5));
    assert_eq!(dimensions::lookup(&saved.sketch_geometry(id).unwrap().points, 2).unwrap()[0], 22.5);
}

#[test]
fn bs3_unchanged_stock() {
    let guide = GUIDE.replace(r#""next_id": 8"#,r#""next_id": 9"#);
    let (parts, end) = guide.rsplit_once(']').unwrap();
    let source = format!("{parts}, {}]{end}",r#"{"id": 8, "name": "Box 1", "position": [15, 3, 1], "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": true, "shape": {"type": "box", "width": 5.0, "height": 5.0, "depth": 5.0}}"#);
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = Document::from_json(&source).unwrap();
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    settle(&mut app,&mut cx);
    row(&mut app,&mut cx,6,1);
    settle(&mut app,&mut cx);
    let before=app.s.nested_builds.revision;
    request(&mut app,&mut cx,Toolbar,6,7);
    settle(&mut app,&mut cx);
    assert_eq!(app.s.editor.as_ref().map(|e|e.id),Some(6));
    assert_eq!(app.s.nested_builds.revision-before,0,"extra nested jobs");
}

#[test]
fn bs3_shown_end() {
    let (mut cx,mut app)=pending();
    transition::key(&mut app,&mut cx,KeyCode::Escape);
    app.receipt(&mut cx, "Saved /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/round3/w/next0 Factory mezzanine east handrail assembly third flight drawing 2026 December revised/part.solid");
    let full=app.status_text();
    assert!(full.ends_with("Edit Sketch cancelled"));
    let shown=app.bar_shows(&mut cx,&full,None,461.);
    assert!(shown.contains("Edit Sketch cancelled"),"shown {shown}");
}
