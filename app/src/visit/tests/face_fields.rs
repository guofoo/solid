use super::*;

pub(super) fn stocked(app: &mut App, mode: solid_model::CombineMode) -> (ItemId, ItemId, ItemId) {
    let doc = &mut app.s.doc;
    let stock = doc.add(ShapeKind::Box);
    let sketch = doc.add_sketch(Plane::Xz);
    doc.try_sketch_add(sketch, solid_engine::Outline::Circle { center: [0.; 2], radius: 3. }).unwrap();
    let (result, extrude) = doc.extrude_on_body(mode, stock, sketch, 15.).unwrap();
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(result).unwrap()).unwrap();
    app.s.accept_body(result, Ok(mesh));
    (result, extrude, stock)
}

fn return_name(cx: &mut Cx, app: &mut App, name: &str) {
    let field = app.ui.text_input(cx, ids!(name));
    field.set_key_focus(cx);
    app.type_into_field(&field, cx, name);
    let actions = cx.capture_actions(|cx| cx.widget_action(field.widget_uid(),
        TextInputAction::Returned(name.into(), Default::default())));
    app.handle_actions(cx, &actions);
}

#[test]
fn selecting_a_face_replaces_each_properties_row_for_delete_and_field_return() {
    #[derive(Clone, Copy, Debug)]
    enum Gesture { Delete(End), Rename }
    let mut cells = 0;
    for row in 0..6 {
        for action in [Gesture::Delete(End::Delete), Gesture::Delete(End::DeletePart), Gesture::Rename] {
            let (mut cx, mut app, f) = fixture();
            let (union, extrude, _) = stocked(&mut app, solid_model::CombineMode::Union);
            let prior = [extrude, f.fillet, f.body, f.profile, union, f.other][row];
            app.pick_tree_row(&mut cx, prior, false, false, false);
            assert_eq!(app.s.props_item, Some(prior));
            let hit = top_face(&f);
            press(&mut cx, &mut app, Pressed::View(Some(hit)));
            agree(&cx, &app).unwrap();
            assert_eq!(app.s.selected_value().parts(), [hit]);
            assert_eq!(shown_selection(&cx, &app), [(f.block, false)]);
            let bytes = app.s.doc.to_json();
            match action {
                Gesture::Delete(last) => {
                    let want = agreement::delete_lit(&bytes, &[(f.block, false)], last);
                    end(&mut cx, &mut app, last).unwrap();
                    assert_eq!(saved(&mut app), want, "prior {prior} {action:?}");
                }
                Gesture::Rename => {
                    return_name(&mut cx, &mut app, "Selected stock");
                    let mut expected = Document::from_json(&bytes).unwrap();
                    expected.rename_row(f.block, "Selected stock").unwrap();
                    assert_eq!(saved(&mut app), expected.to_json().as_bytes(), "prior {prior}");
                }
            }
            cells += 1;
        }
    }
    eprintln!("selected face table: {cells} cells");
}

#[test]
fn the_end_fields_face_belongs_to_its_visit_by_every_exit() {
    #[derive(Clone, Copy, Debug)]
    enum Leave { Waiting, Accept, Repick, Refuse, Row, Heading, Empty, By(Exit) }
    let mut cells = 0;
    for mode in [solid_model::CombineMode::Union, solid_model::CombineMode::Cut] {
        for exit in [Leave::Waiting, Leave::Accept, Leave::Repick, Leave::Refuse, Leave::Row, Leave::Heading, Leave::Empty]
            .into_iter().chain(EXITS.map(Leave::By)) {
            for last in [End::Delete, End::DeletePart] {
                let (mut cx, mut app, f) = fixture();
                let (result, _, stock) = stocked(&mut app, mode);
                app.pick_tree_row(&mut cx, result, false, false, false);
                let before = app.s.selected_value();
                let bytes = app.s.doc.to_json();
                app.choose_field_value(&mut cx, result, live_id!(param0), "Up to Face".into());
                assert_eq!(app.s.end_face_target(), Some(result));
                assert_eq!(app.s.doc.to_json(), bytes);
                assert_eq!(app.s.selected_value(), before);
                assert!(app.ui.label(&cx, ids!(status)).text().contains("Click the flat face to extrude up to"));
                agree(&cx, &app).unwrap();
                match exit {
                    Leave::Waiting => {}
                    Leave::By(exit) => leave(&mut cx, &mut app, Tool::UsePick, exit),
                    Leave::Empty => press(&mut cx, &mut app, Pressed::View(None)),
                    Leave::Refuse => press(&mut cx, &mut app, Pressed::View(Some(bore(&f)))),
                    Leave::Row => press(&mut cx, &mut app, Pressed::Row(f.block)),
                    Leave::Heading => press(&mut cx, &mut app, Pressed::Heading(f.body)),
                    Leave::Accept | Leave::Repick => {
                        let mesh = &app.s.bodies[&result].mesh;
                        let (i, face) = mesh.face_info.iter().enumerate().find(|(i, face)|
                            face.normal.is_some() && mesh.face_name(*i).is_some_and(|n| n.faces.iter().any(|f| f.item == stock))).unwrap();
                        let hit = PickedPart { body: result, part: Part::Face(i as u32), point: face.middle, normal: face.normal.unwrap() };
                        press(&mut cx, &mut app, Pressed::View(Some(hit)));
                        assert_eq!(app.s.doc.extrusion_settings(result).unwrap().end, solid_model::ExtrusionEnd::UpToFace);
                        let status = app.ui.label(&cx, ids!(status)).text();
                        assert!(status.starts_with("Picked: ") && status.contains("Up to Face follows"), "{status}");
                        if matches!(exit, Leave::Repick) {
                            app.choose_field_value(&mut cx, result, live_id!(param0), "Up to Face".into());
                            assert_eq!(app.s.end_face_target(), Some(result));
                            key(&mut cx, &mut app, KeyCode::Escape, false);
                        }
                    }
                }
                if !matches!(exit, Leave::Waiting) { assert!(app.s.end_face_target().is_none(), "{exit:?}"); }
                match exit {
                    Leave::Row => assert_eq!(shown_selection(&cx, &app), [(f.block,false)]),
                    Leave::Heading => assert_eq!(shown_selection(&cx, &app), [(f.body,true)]),
                    Leave::Empty => assert!(shown_selection(&cx, &app).is_empty()),
                    Leave::By(Exit::Undo) => assert!(app.s.doc.item(result).is_none()),
                    Leave::By(exit) if replaces(exit) => assert_eq!(app.s.selected_value(), Default::default()),
                    Leave::By(Exit::Delete) if app.s.doc.to_json() != bytes => assert!(app.s.doc.item(result).is_none()),
                    _ => assert_eq!(app.s.selected_value(), before, "{exit:?}"),
                }
                if !matches!(exit, Leave::By(Exit::Undo | Exit::Delete | Exit::New | Exit::Open | Exit::OpenAnyway) | Leave::Accept | Leave::Repick) {
                    assert_eq!(app.s.doc.to_json(), bytes);
                }
                agree(&cx, &app).unwrap_or_else(|e| panic!("{mode:?}/{exit:?}/{last:?}: {e}"));
                let shown = shown_selection(&cx, &app);
                let want = agreement::delete_lit(&app.s.doc.to_json(), &shown, last);
                end(&mut cx, &mut app, last).unwrap();
                assert_eq!(saved(&mut app), want, "{mode:?} / {exit:?} / {last:?}");
                cells += 1;
            }
        }
    }
    eprintln!("End field table: {cells} cells");
}
