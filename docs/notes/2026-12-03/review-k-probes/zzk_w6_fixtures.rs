//! Review K, words6: the bracket with a separate boss on its first solid (directly, or on Plane 1), first profile broken.
use solid_engine::{Engine, MeshEngine};
use solid_model::Document;
const BRACKET: &str = include_str!("../../../docs/notes/2026-12-03/by-hand-7/bracket.solid");
#[test]
fn zzk_w6_fixtures() {
    for on_plane in [false, true] {
        let mut doc = Document::from_json(BRACKET).unwrap();
        let sketch = if on_plane { doc.add_sketch_on_plane(3).unwrap() } else {
            let mesh = MeshEngine::new().build(&doc.tagged_solid_of(2).unwrap()).unwrap();
            let face = (0..mesh.face_info.len()).find(|&i| mesh.face_info[i].normal == Some([0., 1., 0.]) && mesh.sketch_support(i).is_some()).unwrap();
            let (name, grid, plane) = mesh.sketch_support(face).unwrap();
            let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let s = doc.add_sketch(plane);
            doc.attach_sketch(s, 2, name, grid, plane, (frame.position, frame.rotation)).unwrap();
            s
        };
        doc.try_sketch_add(sketch, solid_engine::Outline::Circle { center: [0., 0.], radius: 3. }).unwrap();
        doc.extrude(sketch, 5.).unwrap();
        doc.sketch_remove_curve(1, 6).unwrap();
        let name = if on_plane { "plane" } else { "direct" };
        std::fs::write(format!("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ/out/w6/{name}.solid"), doc.to_json()).unwrap();
        println!("W6 wrote {name}: {} items", doc.items().len());
    }
}
