use super::*;
use solid_engine::Engine;

fn boss() -> (State, ItemId, ItemId, ItemId) {
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let tool = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_position(plate, [0.; 3]);
    s.doc.set_position(tool, [0., 10., 0.]);
    let union = s.doc.combine(CombineMode::Union, &[plate, tool]).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(union).unwrap()).unwrap();
    assert!(mesh.exact);
    s.accept_body(union, Ok(mesh));
    (s, plate, tool, union)
}

fn face(s: &State, body: ItemId, owner: ItemId) -> PickedPart {
    let mesh = &s.bodies[&body].mesh;
    let index = (0..mesh.face_info.len()).find(|&i|
        mesh.face_name(i).is_some_and(|n| n.faces[0].item == owner)).unwrap();
    PickedPart { body, part: Part::Face(index as u32), point: mesh.face_info[index].middle,
        normal: mesh.face_info[index].normal.unwrap_or([0.; 3]) }
}

#[test]
fn selecting_a_ribs_row_lights_the_rib_and_not_the_base() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tools/gate/parts/f1.solid");
    let mut s = State::default();
    s.doc = solid_model::Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let rib = s.doc.items().iter().find(|i| i.name == "Rib 1").unwrap().id;
    let root = combine::root_of(&s.doc, rib).unwrap().id;
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(root).unwrap()).unwrap();
    assert!(mesh.exact);
    s.accept_body(root, Ok(mesh.clone()));
    s.set_input_rows(vec![rib]);
    s.lit_feature = Some(rib);
    let lit: Vec<_> = s.highlighted_parts().into_iter().map(|(_, part)| {
        let Part::Face(i) = part else { panic!("{part:?}") };
        mesh.face_description(i as usize).unwrap().to_owned()
    }).collect();
    assert_eq!(lit, ["the side of Rib 1 along Line 1", "the start of Rib 1", "the end of Rib 1"]);
}

#[test]
fn stock_and_added_faces_light_their_rows_in_both_directions_without_becoming_command_picks() {
    let (mut s,plate,tool,union)=boss();
    let stock=face(&s,union,plate);
    let added=face(&s,union,tool);
    s.pick_part(Some(added),false);
    s.pick_part(Some(stock),true);
    let lit: Vec<_>=s.tree_rows().into_iter().filter(|r|r.selected).map(|r|r.id).collect();
    assert_eq!(lit,[plate,union]);
    s.set_input_parts(Vec::new());
    for (row,expected,excluded) in [(plate,stock,added),(tool,added,stock),(union,added,stock)] {
        s.set_input_rows(vec![row]);
        s.lit_feature=Some(row);
        let highlight=s.highlighted_parts();
        assert!(highlight.contains(&(union,expected.part)));
        assert!(!highlight.contains(&(union,excluded.part)));
        assert!(s.inputs().parts().is_empty());
    }
}

#[test]
fn deleting_a_picked_plate_face_keeps_the_boss_and_deleting_the_boss_face_removes_the_union() {
    let (mut s, plate, tool, union) = boss();
    s.pick_part(Some(face(&s, union, plate)), false);
    let revision = s.doc.revision();
    assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
    assert!(s.delete_question.take().unwrap().question().starts_with("Delete Box 1 and what is built on it: Union 1?"));
    assert_eq!(revision, s.doc.revision());
    s.pick_part(Some(face(&s, union, tool)), false);
    assert!(s.delete_selection().contains("Delete 2"));
    let plan = s.delete_question.take().unwrap();
    assert!(plan.question().contains("Union 1 together with Cylinder 1"));
    s.delete_planned(&plan);
    assert_eq!(s.doc.roots()[0].id, plate);
}

#[test]
fn named_picks_select_both_features_and_unresolved_picks_leave_the_document_untouched() {
    let (mut s, plate, tool, union) = boss();
    s.pick_part(Some(face(&s, union, plate)), false);
    s.pick_part(Some(face(&s, union, tool)), true);
    let rev = s.doc.revision();
    assert_eq!(s.tree_selection(), [(plate, false), (union, false)]);
    assert!(s.delete_targets(false).is_ok_and(|plan| plan.selected == [plate, union]));
    let hit = s.inputs().parts()[0];
    let mut failures = Vec::new();
    for refusal in ["updating", "mesh only", "unnamed exact"] {
        let pick = if refusal == "updating" {
            s.bodies.get_mut(&union).unwrap().current = false;
            hit
        } else {
            let mut engine = if refusal == "mesh only" { MeshEngine::mesh_only() } else { MeshEngine::new() };
            let mesh = engine.build(&s.doc.solid_of(union).unwrap()).unwrap();
            assert_eq!(mesh.exact, refusal == "unnamed exact");
            assert!(mesh.face_name(0).is_none());
            s.accept_body(union, Ok(mesh));
            PickedPart {body: union, part: Part::Face(0), point: [0.;3], normal: [0.;3]}
        };
        let click = s.pick_part(Some(pick), false);
        let selected = s.selection_status();
        assert!(selected.starts_with("Selected ") && selected.ends_with("The feature could not be identified"), "{refusal}: {selected}");
        assert!(!click.to_lowercase().contains("delet"), "{refusal}: {click}");
        let before = s.selected_value();
        let bytes = s.doc.to_json();
        if !s.delete_selection().contains("select the feature in the tree") || s.selected_value() != before || s.doc.to_json() != bytes {
            failures.push(refusal);
        }
    }
    assert!(failures.is_empty(), "ambiguous refusals changed the document or selection: {failures:?}");
    assert_eq!(rev, s.doc.revision());
    assert_eq!(s.inputs().rows(), [union]);
}
#[test]
fn the_rim_and_wall_of_a_named_hole_delete_one_hole_and_a_plain_mesh_box_still_deletes() {
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    let hole = s.doc.hole(stock, 4., Some(3.), solid_engine::FacePick {
        point: [0.,10.,0.], normal: [0.,1.,0.] }).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(hole).unwrap()).unwrap();
    let rim = (0..mesh.edge_info.len()).find(|&i| mesh.edge_name(i)
        .is_some_and(|n| n.faces.iter().any(|f| f.item == stock) && n.faces.iter().any(|f| f.item == hole))).unwrap();
    s.accept_body(hole, Ok(mesh));
    let wall = face(&s, hole, hole);
    s.pick_part(Some(PickedPart {part: Part::Edge(rim as u32), ..wall}), false);
    s.pick_part(Some(wall), true);
    assert!(s.delete_selection().contains("Removed Hole 1"));
    assert_eq!(s.doc.roots()[0].id, stock);
    s.accept_body(stock, MeshEngine::mesh_only().build(&s.doc.solid_of(stock).unwrap()));
    s.pick_part(Some(PickedPart {body: stock, part: Part::Face(0), ..wall}), false);
    // The part goes with its only row, and the receipt says so (delete4, ruling 4).
    assert_eq!(s.delete_selection(), "Deleted Part 1 (Box 1)");
}

#[test]
fn deleting_a_blend_under_a_hole_keeps_the_hole_on_the_original_stock() {
    let mut s = State::default();
    let stock = s.doc.add(ShapeKind::Box);
    let blend = s.doc.fillet(stock, 1., vec![]).unwrap();
    let hole = s.doc.hole(blend, 3., None, solid_engine::FacePick {
        point: [0.,10.,0.], normal: [0.,1.,0.] }).unwrap();
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(hole).unwrap()).unwrap();
    s.accept_body(hole, Ok(mesh));
    s.pick_part(Some(face(&s, hole, blend)), false);
    assert!(s.delete_selection().starts_with("Removed Fillet 1"));
    assert_eq!(s.doc.inputs_of(hole)[0].id, stock);
}
