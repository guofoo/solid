use super::*;
use crate::tree_menu::Target;
use solid_model::{CombineMode, Shape};

#[derive(Clone, Copy, Debug)]
enum Route { Delete, ShiftDelete, FaceMenu, RowMenu }

fn pocket(mode: CombineMode, finishes: usize) -> (Document, Arc<Mesh>, ItemId, ItemId, ItemId) {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.rename(stock, "Stock");
    let cutter = doc.add(ShapeKind::Box);
    doc.rename(cutter, "Cutter");
    doc.set_shape(stock, Shape::Box { width: 40., height: 20., depth: 30. });
    doc.set_shape(cutter, Shape::Box { width: 16., height: 20., depth: 14. });
    doc.set_position(cutter, [5., 6., 1.]);
    let mut tool = cutter;
    if finishes > 0 {
        tool = doc.fillet(tool, 1., vec![]).unwrap();
        doc.rename(tool, "Tool fillet");
    }
    if finishes > 1 {
        tool = doc.hole(tool, 2., Some(3.), solid_engine::FacePick { point: [0.,10.,0.], normal: [0.,1.,0.] }).unwrap();
        doc.rename(tool, "Tool hole");
    }
    let result = doc.combine(mode, &[stock, tool]).unwrap();
    doc.rename(result, "Pocket feature");
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(result).unwrap()).unwrap();
    assert!(mesh.exact);
    (doc, mesh, stock, cutter, result)
}

#[test]
fn a_boolean_tool_face_names_its_row_and_every_row_that_would_go() {
    let mut failures = Vec::new();
    let mut cells = 0;
    for mode in [CombineMode::Cut, CombineMode::Union, CombineMode::Intersect] {
        for finishes in 0..3 {
            let (doc, mesh, stock, cutter, result) = pocket(mode, finishes);
            let start = doc.to_json();
            let (index, face) = mesh.face_info.iter().enumerate().find(|(i, f)|
                f.normal.is_some() && mesh.face_owner(*i) == Some(cutter)).expect("a plain tool face on the result");
            let hit = PickedPart { body: result, part: Part::Face(index as u32), point: face.middle, normal: face.normal.unwrap() };
            for route in [Route::Delete, Route::ShiftDelete, Route::FaceMenu, Route::RowMenu] {
                for cancel in [false, true] {
                    cells += 1;
                    let cell = format!("{mode:?}/{finishes}/{route:?}/cancel={cancel}");
                    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
                    app.s.doc = Document::from_json(&start).unwrap();
                    app.s.accept_body(result, Ok(mesh.clone()));
                    app.refresh_panels(&mut cx);
                    press(&mut cx, &mut app, Pressed::View(Some(hit)));
                    let words = format!("Selected the face of Pocket feature ({})", mesh.face_description(index).unwrap());
                    if app.ui.label(&cx, ids!(status)).text() != words || shown_selection(&cx, &app) != [(result, false)]
                        || app.ui.text_input(&cx, ids!(name)).text() != "Pocket feature" {
                        failures.push(format!("{cell}: surface, lit row and Properties disagree"));
                    }
                    match route {
                        Route::Delete | Route::ShiftDelete => key(&mut cx, &mut app, KeyCode::Delete, matches!(route, Route::ShiftDelete)),
                        Route::FaceMenu => app.choose_menu_entry(&mut cx, Target::Part(hit), "Delete this feature"),
                        Route::RowMenu => app.choose_menu_entry(&mut cx, Target::Row(result, false), "Delete"),
                    }
                    let whole = matches!(route, Route::ShiftDelete);
                    let rows: Vec<_> = doc.items().iter().filter(|i| whole || i.id == result || mode != CombineMode::Intersect && i.id != stock)
                        .map(|i| i.id).collect();
                    let asked = app.s.delete_question.as_ref();
                    if asked.is_some() != (rows.len() > 1) { failures.push(format!("{cell}: unexpected confirmation state")); }
                    if let Some(question) = asked {
                        let mut targets = question.rows.clone();
                        targets.sort_unstable();
                        if question.selected != [result] || targets != rows || saved(&mut app) != start.as_bytes() {
                            failures.push(format!("{cell}: wrong affected rows or a change before the answer"));
                        }
                        let text = app.ui.label(&cx, ids!(delete_question)).text();
                        if !rows.iter().all(|id| text.contains(&doc.item(*id).unwrap().name)) {
                            failures.push(format!("{cell}: missing name in {text}"));
                        }
                        let answer = if cancel { crate::delete_question::DeleteAnswer::No } else { crate::delete_question::DeleteAnswer::All };
                        app.command(&mut cx, Command::AnswerDelete(answer));
                    }
                    let mut expected = Document::from_json(&start).unwrap();
                    if !cancel || rows.len() == 1 {
                        if whole { expected.remove_parts(&[result]); }
                        else { expected.delete_rows(&[result], &Default::default()).unwrap(); }
                    }
                    if saved(&mut app) != expected.to_json().as_bytes() { failures.push(format!("{cell}: wrong saved document")); }
                }
            }
        }
    }
    eprintln!("Boolean delete table: {cells} cells");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
