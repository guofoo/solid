//! N-403. The second action carries the platform's count even when the
//! same screen point now belongs to another row.
use super::*;
use crate::commands::picking::FeaturePicker;

pub(super) fn key(app: &mut App, cx: &mut Cx, key_code: KeyCode) {
    let key = KeyEvent { key_code, modifiers: Default::default(), is_repeat: false, time: 1. };
    app.handle_event(cx, &Event::KeyDown(key));
    while !cx.new_actions.is_empty() {
        let batch = std::mem::take(&mut cx.new_actions);
        app.handle_event(cx, &Event::Actions(batch));
    }
    app.handle_event(cx, &Event::KeyUp(key));
}

fn tree(app: &mut App, cx: &mut Cx, way: Entry, id: ItemId, second: bool) -> bool {
    use crate::actions::TreeInput;
    draw(app, cx);
    let tree = app.ui.object_list(cx, ids!(object_list));
    let list = tree.portal_list(cx, ids!(list));
    let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i) == Some((id, false))).unwrap();
    let (_, widget) = list.get_item(index).unwrap();
    let uid = widget.button(cx, ids!(name)).widget_uid();
    let batch = cx.capture_actions(|cx| {
        if way == Row {
            cx.widget_action(
                list.widget_uid(),
                PortalListAction::ItemClicked {
                    item_id: Some(index),
                    abs: dvec2(163., 545.),
                    taps: if second { 2 } else { 1 },
                    modifiers: Default::default(),
                },
            )
        } else {
            assert_eq!(way, Name);
            if second {
                tree.second_name_press(id);
            }
            cx.group_widget_actions(list.widget_uid(), widget.widget_uid(), |cx| {
                cx.widget_action(uid, ButtonAction::Clicked(Default::default()))
            });
        }
    });
    let inputs = app.read_tree_actions(cx, &batch);
    let double = match inputs.as_slice() {
        [TreeInput::Pick(_, _, _, d) | TreeInput::Name(_, _, _, d)] => *d,
        _ => panic!("one tree click"),
    };
    app.input_scope(cx, |app, cx| app.apply_action_batch(cx, &batch, false, Some(inputs)));
    double
}

choices!(Change, Same, AnswerHere, Wrapped, Back, Key, Moved, Across);
#[test]
fn two_presses_on_the_same_thing() {
    use Change::*;
    let mut faults = vec![];
    let mut cells = 0;
    for &way in Entry::ALL.iter().filter(|&&w| matches!(w, Row | Name)) {
        for &change in Change::ALL {
            let (mut cx, mut app) = widget_tree_without_a_window();
            app.s.doc = Document::from_json(FACE).unwrap();
            let other = app.s.doc.add_sketch(solid_engine::Plane::Xy);
            app.s.worker = Some(display_worker());
            app.s.gate = Some(AnswerGate::holding_all());
            app.document_changed(&mut cx);
            request(&mut app, &mut cx, Toolbar, 2, 1);
            let saved = |app: &App| app.s.doc.save_snapshot().into_document().to_json();
            let before = saved(&app);
            if change == Back {
                settle(&mut app, &mut cx);
            } else if !matches!(change, AnswerHere | Wrapped) {
                key(&mut app, &mut cx, KeyCode::Escape);
                settle(&mut app, &mut cx);
            }
            tree(&mut app, &mut cx, way, 2, false);
            match change {
                AnswerHere | Wrapped => settle(&mut app, &mut cx),
                Back => button(&mut app, &mut cx, ids!(finish_sketch)),
                Key => key(&mut app, &mut cx, KeyCode::KeyW),
                Moved => {
                    // Remove one displayed row above the two sketches.
                    // The very same list index now belongs to another item.
                    let list = app.ui.object_list(&cx, ids!(object_list));
                    let mut rows = app.s.tree_rows();
                    let slot = (0..rows.len()).find(|&i| list.target(i) == Some((2, false))).unwrap();
                    assert_eq!(list.target(slot + 1), Some((other, false)));
                    rows.remove(0);
                    list.set_rows(&mut cx, rows);
                    assert_eq!(list.target(slot), Some((other, false)));
                }
                Same | Across => {}
            }
            let target = if matches!(change, Wrapped | Moved) { other } else { 2 };
            let landing = if change == Across {
                if way == Name {
                    Row
                } else {
                    Name
                }
            } else {
                way
            };
            let double = tree(&mut app, &mut cx, landing, target, true);
            settle(&mut app, &mut cx);
            let (editor, words) = match change {
                Same => (Some(2), "Pick: click an outline to edit it"),
                AnswerHere => (Some(2), "Pick: click an outline to edit it"),
                Wrapped => (None, "Sketch 1: 2 paths, no closed outline. Selected Sketch 2"),
                Moved => (None, "Selected Sketch 2"),
                Back | Key | Across => (None, "Selected Sketch 1"),
            };
            let actual = app.s.editor.as_ref().map(|e| e.id);
            if double != (change == Same)
                || actual != editor
                || app.s.inputs().rows() != [target]
                || app.status_text() != words
                || saved(&app) != before
            {
                faults.push(format!(
                    "{way:?} {change:?} double {double} editor {actual:?} rows {:?} bar {:?} unchanged {}",
                    app.s.inputs().rows(),
                    app.status_text(),
                    saved(&app) == before
                ));
            }
            cells += 1;
        }
    }
    eprintln!("T tree {cells}, {} red", faults.len());
    assert_eq!(cells, 14);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

choices!(Layer, Menu, Typed, Focus, Delete, Request);
#[test]
fn escape_ends_only_the_innermost() {
    use Layer::*;
    let mut faults = vec![];
    let mut cells = 0;
    for &layer in Layer::ALL {
        for presses in 1..=2 {
            let (mut cx, mut app) = pending();
            let before = app.s.doc.to_json();
            draw(&mut app, &mut cx);
            let name = app.s.shown_fields.iter().find(|(_, f, _)| *f == fields::Field::Name).unwrap().0;
            let field = app.ui.text_input(&cx, &[name]);
            match layer {
                Menu => app.open_tree_menu(&mut cx, dvec2(55., 177.), tree_menu::Target::Row(6, false)),
                Typed | Focus => {
                    field.set_key_focus(&mut cx);
                    cx.dispatch_injected("entry test", &Event::Signal);
                    cx.set_key_focus_takes_text(field.area(), true);
                    assert!(cx.key_focus_takes_text());
                    if layer == Typed {
                        field.set_text(&mut cx, "Sketch 3b");
                        actions(&mut app, &mut cx, |cx| {
                            cx.widget_action(field.widget_uid(), TextInputAction::Changed(field.text()))
                        });
                    }
                }
                Delete => {
                    app.command(&mut cx, Command::Delete);
                    assert!(app.s.delete_question.is_some());
                }
                Request => {}
            }
            for _ in 0..presses {
                key(&mut app, &mut cx, KeyCode::Escape);
                cx.dispatch_injected("entry test", &Event::Signal);
            }
            let expected = match (layer, presses) {
                (Menu, 1) => "Checking support edges for Sketch 3. Esc cancels. Menu closed",
                (Typed | Focus, 1) => "Checking support edges for Sketch 3. Esc cancels. Edit cancelled",
                (Delete, 1) => {
                    "Checking support edges for Sketch 3. Esc cancels. Delete cancelled. Nothing was deleted"
                }
                (Request, 2) => "Nothing selected",
                _ => "Edit Sketch cancelled",
            };
            let live = layer != Request && presses == 1;
            let bar = app.status_text();
            let restored = !matches!(layer, Typed | Focus) || field.text() == "Sketch 3" && !cx.key_focus_takes_text();
            let right = app.s.entry.is_some() == live
                && !app.tree_menu_open(&cx)
                && app.s.delete_question.is_none()
                && restored;
            settle(&mut app, &mut cx);
            if !right || bar != expected || app.s.editor.is_some() != live || app.s.doc.to_json() != before {
                faults.push(format!(
                    "{layer:?} {presses} bar {bar:?} right {right} restored {restored} opened {}",
                    app.s.editor.is_some()
                ));
            }
            cells += 1;
        }
    }
    eprintln!("E {cells}, {} red", faults.len());
    assert_eq!(cells, 10);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

fn pick_words(tool: FeaturePicker) -> &'static str {
    use patterns::PatternTool::*;
    use sections::Sections::*;
    match tool {
        FeaturePicker::Finish(Finish::Fillet) => "Fillet: click the edges. Return takes every edge of Part 2",
        FeaturePicker::Finish(Finish::Chamfer) => "Chamfer: click the edges. Return takes every edge of Part 2",
        FeaturePicker::Finish(Finish::Shell) => "Pick flat faces to leave open on one body. Press Return or Apply.",
        FeaturePicker::Finish(Finish::SketchOnFace) => {
            "Sketch 3 is a sketch. Click a flat face or a plane to start a sketch on it."
        }
        FeaturePicker::Hole => "Click a flat or cylindrical face to drill there, or pick a sketch with points",
        FeaturePicker::Rib => "Pick the part for the rib. Press Return or Apply.",
        FeaturePicker::Cut => "Press Return or Apply to cut the part, or pick the part if several could be cut.",
        FeaturePicker::Revolve => "Pick an unused closed sketch in the tree to revolve it.",
        FeaturePicker::RevolveCut => "Pick an unused closed sketch in the tree to cut a revolve from the part.",
        FeaturePicker::Sections(Sweep) => "Pick the sketch path for Sweep. Press Return or Apply.",
        FeaturePicker::Sections(Loft) => "Pick another closed sketch section for Loft.",
        FeaturePicker::Pattern(Linear) => {
            "Pick the body or feature to copy and, optionally, a direction edge. Press Return or Apply."
        }
        FeaturePicker::Pattern(Circular) => {
            "Pick the body or feature to copy. Press Return or Apply to choose its axis."
        }
        FeaturePicker::Pattern(Mirror) => {
            "Pick the body or feature to mirror, then a plane or flat face. Press Return or Apply."
        }
        FeaturePicker::Finish(Finish::Hole) | FeaturePicker::Sections(Rib) => unreachable!(),
    }
}

#[test]
fn waiting_words_last_exactly_as_long_as_the_request() {
    let mut faults = vec![];
    let mut cells = 0;
    let mut check = |label: String, app: &App, words: String, live: bool| {
        cells += 1;
        if app.status_text() != words || app.s.entry.is_some() != live {
            faults.push(format!(
                "{label} live {} got {:?} expected {words:?}",
                app.s.entry.is_some(),
                app.status_text()
            ));
        }
    };
    let ended = |words: &str| {
        format!("{words}{} Edit Sketch cancelled. Another tool is active", if words.ends_with('.') { "" } else { "." })
    };
    for tool in Tool::ALL {
        let (mut cx, mut app) = pending();
        button(&mut app, &mut cx, tool.button());
        let words = match tool {
            Tool::Move => "Move: drag an arrow, or drag the body over the ground. Alt turns snapping off",
            Tool::Rotate => "Rotate: drag a ring. Alt turns snapping off",
            Tool::Measure => "Pick the first point to measure",
            Tool::Select => "Select: click a body to select it",
        };
        let live = tool == Tool::Select;
        check(format!("{tool:?}"), &app, if live { format!("{WAIT}. {words}") } else { ended(words) }, live);
    }
    let mut pickers = vec![];
    for &(path, cmd) in App::TOOLBAR_COMMANDS {
        let Some(tool) = FeaturePicker::from_command(cmd) else { continue };
        if pickers.contains(&tool) {
            continue;
        }
        pickers.push(tool);
        let (mut cx, mut app) = pending();
        // Where the selected sketch is already an operand, exercise the
        // start of the picker itself, without submitting a feature build.
        if matches!(cmd, Command::Finish(Finish::Fillet | Finish::Chamfer | Finish::Shell | Finish::SketchOnFace)) {
            button(&mut app, &mut cx, path);
        } else {
            app.input_scope(&mut cx, |app, cx| app.begin_feature_pick(cx, tool));
        }
        check(format!("{cmd:?}"), &app, ended(pick_words(tool)), false);
        if tool == FeaturePicker::Finish(Finish::SketchOnFace) {
            endings::check_tool_reply(&app, &mut cx, pick_words(tool));
        }
    }
    assert_eq!(pickers.len(), 14);
    let ends = End::ALL.iter().map(|end| match end {
        End::Document => "file",
        End::Edited => "edit",
        End::Tool => "plane",
        End::Selection => "selection",
        End::Escape => "escape",
    });
    for action in ends.chain(["fit", "orbit", "save", "answer"]) {
        let (mut cx, mut app) = pending();
        let place = crate::tests::temp_place::TempPlace::new("entry-words");
        let path = place.join("piece.solid");
        let (words, live) = match action {
            "selection" => {
                row(&mut app, &mut cx, 1, 1);
                ("Selected Sketch 1. Edit Sketch cancelled. The selection changed".into(), false)
            }
            "edit" => {
                app.command(&mut cx, Command::Visibility(5, false));
                ("Hidden Part 1. Edit Sketch cancelled. The part was edited".into(), false)
            }
            "file" => {
                app.input_scope(&mut cx, |app, cx| {
                    app.replace_document(cx, Document::new());
                    app.document_changed(cx);
                    app.status(cx, "New document");
                });
                ("New document. Edit Sketch cancelled. The document changed".into(), false)
            }
            "escape" => {
                key(&mut app, &mut cx, KeyCode::Escape);
                ("Edit Sketch cancelled".into(), false)
            }
            "fit" => {
                app.command(&mut cx, Command::Fit);
                (format!("{WAIT}. Fit to view when the part is shown"), true)
            }
            "orbit" => {
                let uid = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
                actions(&mut app, &mut cx, |cx| cx.widget_action(uid, ViewportAction::Navigated("Orbited view")));
                (format!("{WAIT}. Orbited view"), true)
            }
            "save" => {
                app.s.path = Some(path.clone());
                app.command(&mut cx, Command::Save);
                crate::tests::wait_for_file(&mut cx, &mut app);
                assert!(path.exists());
                (format!("{WAIT}. Saved {}", path.display()), true)
            }
            "answer" => {
                settle(&mut app, &mut cx);
                ("Pick: click an outline to edit it".into(), false)
            }
            "plane" => {
                app.command(&mut cx, Command::Plane);
                (ended("Plane: click a flat face, Shift-click two parallel faces for a plane midway between them, or choose Front, Top or Right plane. Escape cancels."),false)
            }
            _ => unreachable!(),
        };
        check(action.into(), &app, words, live);
    }
    eprintln!("W {cells}, {} red", faults.len());
    assert_eq!(cells, 27);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// A document behind the view's own click counter. Move a label plate,
// or move the sketch under the same point, between two native times.
#[test]
fn two_presses_in_the_document_view() {
    let mut faults = Vec::new();
    let mut cells = 0;
    for target in ["label", "line", "stock"] {
        // Cross the editor boundary towards the target of the second press.
        let boundary = if target == "stock" { "back" } else { "answer" };
        for change in ["same", "key", boundary, "moved"] {
            let stock = target == "stock";
            let (mut cx, mut app) = if stock {
                let (mut cx, mut app) = widget_tree_without_a_window();
                app.s.doc = Document::from_json(FACE).unwrap();
                app.s.worker = Some(display_worker());
                app.s.gate = Some(AnswerGate::holding_all());
                app.document_changed(&mut cx);
                request(&mut app, &mut cx, Toolbar, 2, 1);
                (cx, app)
            } else {
                pending()
            };
            let view = app.ui.solid_viewport(&cx, ids!(viewport));
            draw(&mut app, &mut cx);
            let bounds = app.ui.widget(&cx, ids!(viewport)).area().rect(&cx);
            let point = if stock { bounds.center() + dvec2(8., 4.) } else { bounds.pos + dvec2(45., 45.) };
            let original = app.s.doc.save_snapshot().into_document().to_json();
            let click = |app: &mut App, cx: &mut Cx, time, plate| {
                let events = view.timed_click_for_test(point, time, plate);
                let mut observed = None;
                for event in &events {
                    match event {
                        ViewportAction::Inspect(_) => observed = Some(true),
                        ViewportAction::Pick { id, .. } if id.is_some() => observed = Some(false),
                        ViewportAction::SketchPick { double, .. } | ViewportAction::SketchClick { double, .. } => {
                            observed = Some(*double)
                        }
                        _ => {}
                    }
                }
                actions(app, cx, |cx| {
                    for action in events {
                        cx.widget_action(view.widget_uid(), action)
                    }
                });
                observed
            };
            if change != "answer" {
                if target == "stock" && change != "back" {
                    key(&mut app, &mut cx, KeyCode::Escape);
                }
                settle(&mut app, &mut cx);
                if target == "line" {
                    button(&mut app, &mut cx, ids!(sketch_line));
                }
            }
            draw(&mut app, &mut cx);
            let plate = (target == "label").then_some(6);
            let edits = crate::dimension_edit::EDITS.get();
            dimensions::ask::ENDS.with(|ends| ends.borrow_mut().clear());
            let first = click(&mut app, &mut cx, 1000., plate);
            if target == "label" && change == "same" { assert!(app.ask().is_none()); }
            match change {
                "answer" => {
                    request(&mut app, &mut cx, Toolbar, 6, 7);
                    settle(&mut app, &mut cx);
                    if target == "line" {
                        button(&mut app, &mut cx, ids!(sketch_line));
                    }
                }
                "key" => {
                    if target == "stock" {
                        key(&mut app, &mut cx, KeyCode::KeyW);
                    } else {
                        if target == "label" {
                            button(&mut app, &mut cx, ids!(sketch_line));
                        } else {
                            key(&mut app, &mut cx, KeyCode::Escape);
                        }
                        key(&mut app, &mut cx, KeyCode::Escape);
                        if target == "line" {
                            button(&mut app, &mut cx, ids!(sketch_line));
                        }
                    }
                }
                "back" => button(&mut app, &mut cx, ids!(finish_sketch)),
                "moved" if target != "label" => view.standard_view(&mut cx, solid_viewport::StandardView::Back),
                _ => {}
            }
            draw(&mut app, &mut cx);
            let second =
                click(&mut app, &mut cx, 1000.2, if change == "moved" && target == "label" { Some(7) } else { plate });
            let saved = app.s.doc.save_snapshot().into_document().to_json() == original;
            let editor = app.s.editor.as_ref().map(|e| e.id);
            let rows = app.s.inputs().rows().to_vec();
            let picked = app.s.editor.as_ref().map(|e| e.picked.as_slice()).unwrap_or_default();
            let ask_words;
            let expected = match (target, change) {
                ("stock", "same") => "Box 1: click a dimension to edit it. Escape closes the dimensions",
                ("stock", "key") => "Move: drag an arrow, or drag the body over the ground. Alt turns snapping off",
                ("stock", "back") => "Selected the top of Box 1",
                ("stock", "moved") => "Selected the back of Box 1",
                ("label", "moved") => "Length 2 = 100 mm (reference)",
                ("label", "same") => {
                    // N-463. A second opening would have ended the first ask.
                    assert_eq!(app.ask(), Some(dimensions::ask::Ask { sketch: 6, label: 6 }));
                    dimensions::ask::ENDS.with(|ends| assert!(ends.borrow().is_empty()));
                    assert_eq!(crate::dimension_edit::EDITS.get(), edits);
                    assert!(app.dimension_edit.is_none());
                    ask_words = dimensions::ask_table::guide_length_ask();
                    &ask_words
                }
                ("label", _) => "Length 1 = 12 mm",
                ("line", "moved") => "2 corners. A click here places nothing: move the pointer farther from the corner, zoom in, or type a length",
                ("line", _) => "1 corner. A click here places nothing: move the pointer farther from the corner, zoom in, or type a length",
                _ => unreachable!(),
            };
            let selection = if target == "label" {
                picked == [dimensions::Pick::Label(if change == "moved" { 7 } else { 6 })]
            } else {
                picked.is_empty()
            };
            // In Move the handle consumes the click. The first click at
            // an empty place in the part before entry has no hit either.
            let wanted = if stock && change == "key" { None } else { Some(change == "same") };
            if first == Some(true)
                || second != wanted
                || !saved
                || !selection
                || rows != [if stock { 1 } else { 6 }]
                || editor != (!stock).then_some(6)
                || app.status_text() != expected
            {
                faults.push(format!("{target} {change} {first:?} {second:?} saved {saved} editor {editor:?} rows {rows:?} picked {picked:?} {:?}",app.status_text()));
            }
            cells += 1;
        }
    }
    eprintln!("T document view {cells}, {} red", faults.len());
    assert_eq!(cells, 12);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn bs_escape_while_save_owns_status() {
    let (mut cx, mut app) = pending();
    let place = crate::tests::temp_place::TempPlace::new("bs-escape");
    let path = place.join("piece.solid");
    app.s.path = Some(path.clone());
    assert!(app.command(&mut cx, Command::Save));
    assert!(app.s.file.is_some() && app.s.entry.is_some());
    eprintln!("during save {:?}", app.status_text());
    let escape = KeyEvent { key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 1. };
    app.handle_event(&mut cx, &Event::KeyDown(escape));
    assert!(app.s.entry.is_none());
    let pressed = app.status_text();
    eprintln!("key down {pressed:?}");
    app.handle_event(&mut cx, &Event::KeyUp(escape));
    let released = app.status_text();
    eprintln!("key up {released:?}");
    crate::tests::wait_for_file(&mut cx, &mut app);
    let saved = app.status_text();
    eprintln!("saved {saved:?}");
    assert!(path.exists());
    settle(&mut app, &mut cx);
    let late = app.status_text();
    eprintln!("late {late:?}");
    assert!(app.s.entry.is_none() && part(&app, &cx));
    assert_eq!(pressed, "Saving ... Edit Sketch cancelled");
    assert_eq!(released, pressed);
    assert_eq!(saved, format!("Saved {}. Edit Sketch cancelled", path.display()));
    assert!(late.ends_with("Edit Sketch cancelled"));
}

// The toolbar enumerates pickers, not the answers a picker can give. A separate
// selection would already have ended the request. Cross the shared writer's
// whole vocabulary (including deferred answers) with the same tool transition.
#[test]
fn support_replies_keep_the_tool_ending() {
    use crate::finish::Obstacle::*;
    let cases = [
        (Empty, "No face here. Click a flat face or a plane to start a sketch on it."),
        (Several, "More than one item is selected. Click one flat face or one plane."),
        (
            Curved { name: Some("the wall of Cylinder 1".into()), origin: String::new() },
            "The wall of Cylinder 1 is curved. Click a flat face or a plane to start a sketch on it.",
        ),
        (
            Curved { name: None, origin: "of Cone 1".into() },
            "That face of Cone 1 is curved. Click a flat face or a plane to start a sketch on it.",
        ),
        (Edge("an edge of Box 1".into()), "You picked an edge of Box 1. Click inside a flat face."),
        (Row("Box 1".into()), "You clicked the Box 1 row. Click a flat face or a plane to start a sketch on it."),
        (Heading("Part 1".into()), "Part 1 is a heading. Click a flat face or a plane to start a sketch on it."),
        (Sketch("Sketch 3".into()), "Sketch 3 is a sketch. Click a flat face or a plane to start a sketch on it."),
        (Hidden("Part 1".into()), "Part 1 is hidden. Show Part 1, then press Sketch on Face and click a flat face."),
        (
            Rolled("Fillet 1".into()),
            "Fillet 1 is rolled back. Roll forward, then press Sketch on Face and click a flat face.",
        ),
        (Failed("Overlapping outlines".into()), "The selected body could not be built: Overlapping outlines"),
        (
            FailedSupport("Overlapping outlines.".into()),
            "The selected body could not be built: Overlapping outlines. Click a flat face or a plane to start a sketch on it.",
        ),
        (Rebuilding, "Wait for the selected body to rebuild, then try the command again"),
        (RebuildingSupport, "The selected body was rebuilding. Click a flat face when it is ready."),
        (BuildingPlane("Plane 1".into()), "Plane 1 was still being built. Click its row again when it is ready."),
        (LostPlane("Plane 1".into()), "Plane 1 lost its reference. Press Escape, select Plane 1 and press Use Pick."),
        (UnavailablePlane("Plane 1".into()), "Plane 1 is unavailable. Click another plane or a flat face."),
        (Changed, "The body changed. Pick a flat face again."),
        (Lost, "The face is no longer selected. Click a flat face."),
        (Replaced, "The displayed part changed while it was being rebuilt. Pick it again"),
        (DuringSolve, "The displayed part changed while solving the sketch. Pick it again"),
        (Unavailable("Box 1".into()), "Box 1 is not displayed separately. Click a face on the displayed part."),
    ];
    // As in endings::replies, a new variant needs a case even when the
    // set of commands in the toolbar stays the same.
    let source = include_str!("../../finish/support.rs");
    let variants = source.split_once("enum Obstacle {").unwrap().1.split_once("\n}").unwrap().0;
    let distinct: std::collections::HashSet<_> = cases.iter().map(|(why, _)| std::mem::discriminant(why)).collect();
    assert_eq!(distinct.len(), variants.lines().filter(|s| !s.trim().is_empty()).count());
    eprintln!("{} support replies from {} obstacles", cases.len(), distinct.len());
    for (reason, reply) in cases {
        let (mut cx, mut app) = pending();
        assert!(app.s.entry.is_some());
        app.input_scope(&mut cx, |app, cx| app.start_support_picker_for_test(cx, reason));
        assert!(app.s.picking_sketch_support() && app.s.entry.is_none(), "{reply}");
        endings::check_tool_reply(&app, &mut cx, reply);
    }
}
