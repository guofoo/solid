use super::*;
use solid_engine::{Engine, Outline};

fn boss() -> (State, ItemId) {
    let mut s = State::default();
    let sketch = s.doc.add_sketch(Plane::Xy);
    s.doc
        .sketch_add(
            sketch,
            Outline::Circle {
                center: [0.; 2],
                radius: 10.,
            },
        )
        .unwrap();
    let id = s.doc.extrude(sketch, 20.).unwrap();
    (s, id)
}

#[test]
fn draft_follows_depth_precedes_both_sides_and_defaults_to_zero_in_the_properties() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let (s, id) = boss();
    app.s = s;
    app.s.set_input_rows(vec![id]);
    app.document_changed(&mut cx);
    assert_eq!(app.ui.label(&cx, ids!(param0_label)).text(), "Depth");
    assert_eq!(app.ui.label(&cx, ids!(param1_label)).text(), "Draft");
    assert_eq!(app.ui.text_input(&cx, ids!(param1)).text(), "0");
    let visible = [ids!(param0_row), ids!(param1_row), ids!(both_sides)].map(|p| {
        let w = app.ui.widget(&cx, p);
        assert!(w.visible());
        w.widget_uid()
    });
    let mut children = Vec::new();
    app.ui
        .widget(&cx, ids!(props))
        .children(&mut |_, child| children.push(child.widget_uid()));
    let indices = visible.map(|id| children.iter().position(|&w| w == id).unwrap());
    assert!(indices[0] < indices[1] && indices[1] < indices[2]);
}

#[test]
fn a_draft_edit_uses_degrees_preserves_height_and_both_sides_and_undo_restores_the_exact_measure() {
    let (mut s, id) = boss();
    s.doc.set_extrude(id, 20., true);
    let before = s.doc.items().to_vec();
    let exact = s.doc.volume_of(id);
    assert_eq!(
        apply_field(&mut s.doc, id, Field::Size(1), "5"),
        "Draft 5 degrees"
    );
    assert!(matches!(
        s.doc.item(id).unwrap().kind,
        solid_model::Kind::Extrude {
            height: 20.,
            both: true,
            draft: 5.,
            ..
        }
    ));
    assert_eq!(s.doc.volume_of(id), None);
    let mesh = MeshEngine::mesh_only().build(&s.doc.solid_of(id).unwrap()).unwrap();
    s.accept_body(id, Ok(mesh));
    // A frustum of 20 pi / 3 (100 + 82.502 + 68.066) = 5247.895; its facets alone hold 5240.312
    // (N-088: written to the digits the facets bear out). Since v0.34.1 a body whose facets are
    // cut evenly keeps its estimate to the unit: "about 5247", within one step of 5247.895 (it
    // read "about 5250" under the wider bound).
    let measure = s.measure(s.doc.item(id).unwrap());
    assert!(measure.contains("about 5247 mm3"), "{measure}");
    assert!(s.doc.undo());
    assert_eq!(s.doc.items(), before);
    assert_eq!(s.doc.volume_of(id), exact);
    let revision = s.doc.revision();
    for bad in ["80", "-80", "nan"] {
        assert!(!apply_field(&mut s.doc, id, Field::Size(1), bad).starts_with("Draft "));
        assert_eq!(s.doc.revision(), revision);
    }
}

#[test]
fn a_draft_that_collapses_keeps_the_last_good_mesh_marks_failure_and_rebuilds_on_undo() {
    let (mut s, id) = boss();
    let job = s.next_job().unwrap();
    let good = MeshEngine::new().build(&job.bodies[0].1).unwrap();
    s.accept_body(id, Ok(good.clone()));
    apply_field(&mut s.doc, id, Field::Size(1), "45");
    let job = s.next_job().unwrap();
    assert!(Arc::ptr_eq(&s.bodies[&id].mesh, &good));
    assert!(!s.bodies[&id].current);
    let error = MeshEngine::new().build(&job.bodies[0].1).unwrap_err();
    let reason = error.message.clone();
    assert_eq!(
        s.accept_body(id, Err(error)),
        Some(format!("Extrude 1 could not be built: {reason}"))
    );
    assert!(Arc::ptr_eq(&s.bodies[&id].mesh, &good));
    assert_eq!(s.tree_rows().into_iter().find(|r| !r.heading && r.id == id).unwrap().name, "Extrude 1 (failed)");
    assert_eq!(s.measure(s.doc.item(id).unwrap()), reason);
    let reopened = solid_model::Document::from_json(&s.doc.to_json()).unwrap();
    let straight = crate::combine::surviving_body(&reopened, id, &mut MeshEngine::new(), &|| false).unwrap();
    assert_eq!(straight.volume, good.volume);
    assert_eq!(straight.centre, good.centre);
    assert!(s.doc.undo());
    let job = s.next_job().unwrap();
    s.accept_body(id, MeshEngine::new().build(&job.bodies[0].1));
    assert_eq!(s.tree_rows().into_iter().find(|r| !r.heading && r.id == id).unwrap().name, "Extrude 1");
    assert!(s.bodies[&id].current);
}

#[test]
fn the_properties_panel_shows_the_exact_volume_of_the_drafted_boss() {
    let (mut s,id)=boss();
    s.doc.set_extrude(id,20.,true);
    apply_field(&mut s.doc,id,Field::Size(1),"5");
    let mesh=MeshEngine::new().build(&s.doc.solid_of(id).unwrap()).unwrap();
    let t=10.-20.*5_f64.to_radians().tan();
    let v=std::f64::consts::PI*20.*(100.+10.*t+t*t)/3.;
    assert!(mesh.exact && (mesh.volume-v).abs()<1e-4);
    s.accept_body(id,Ok(mesh));
    assert!(s.measure(s.doc.item(id).unwrap()).contains(&format!("volume {} mm3",show_number(v))));
}
