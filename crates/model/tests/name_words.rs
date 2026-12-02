use solid_engine::{Engine, MeshEngine, Outline, Plane};
use solid_model::Document;

#[test]
fn extrusion_caps_say_start_and_end_or_world_top_and_bottom_in_both_directions() {
    for (plane, angle, sign, end, start) in [
        (Plane::Xy, 0., 1., "end", "start"),
        (Plane::Yz, 0., -1., "end", "start"),
        (Plane::Xz, 0., 1., "top", "bottom"),
        (Plane::Xz, 0., -1., "bottom", "top"),
        (Plane::Xz, 90., 1., "end", "start"),
        (Plane::Xz, 180., 1., "bottom", "top"),
    ] {
        let mut doc = Document::new();
        let s = doc.add_sketch(plane);
        doc.sketch_add(
            s,
            Outline::Rect {
                center: [0.; 2],
                size: [12., 8.],
            },
        )
        .unwrap();
        let id = doc.extrude(s, sign * 10.).unwrap();
        doc.set_rotation(id, [angle, 0., 0.]);
        let mesh = MeshEngine::new()
            .build(&doc.tagged_solid_of(id).unwrap())
            .unwrap();
        let axis = solid_engine::plane_axes(plane).2.map(|v| v * sign);
        for (h, normal, word) in [(10., axis, end), (0., axis.map(|v| -v), start)] {
            let face = mesh.face_at(axis.map(|n| n * h), normal).unwrap() as usize;
            assert_eq!(
                mesh.face_description(face),
                Some(format!("the {word} of Extrude 1").as_str())
            );
            assert_eq!(
                doc.pick_description(mesh.face_name(face).unwrap()),
                format!("the {word} of Extrude 1")
            );
        }
        let side_edge = mesh
            .edge_names
            .iter()
            .flatten()
            .find(|n| n.faces.iter().all(|f| f.curve.is_some()))
            .unwrap();
        assert_eq!(side_edge.description.matches("Extrude 1").count(), 1);
        assert!(
            side_edge.description.contains("Line") && side_edge.description.chars().count() < 46,
            "{}",
            side_edge.description
        );
    }
}
