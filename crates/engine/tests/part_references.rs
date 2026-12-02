use solid_engine::{Engine, MeshEngine, NodeTag, Solid};

#[test]
fn a_flat_support_offers_four_distinct_named_boundary_lines_or_one_round_rim() {
    let mut engine = MeshEngine::new();
    for (solid, expected) in [(Solid::Box {size:[60.,10.,40.]},4),
        (Solid::Cylinder { radius:18., top_radius:18., height:10. },1)] {
        let mesh = engine.build(&solid.tagged(NodeTag::new(4,"Stock"))).unwrap();
        let face = mesh.face_info.iter().position(|f| f.normal==Some([0.,1.,0.])).unwrap();
        let (name,grid,plane)=mesh.sketch_support(face).unwrap();
        let frame=mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
        let edges=mesh.project_edges(&name,frame).unwrap();
        assert_eq!(edges.iter().filter(|e|e.boundary).count(),expected);
        assert!(edges.iter().filter(|e|e.boundary).all(|e|e.curve.is_some()));
        let preview=MeshEngine::mesh_only().build(&Solid::Box{size:[2.;3]}).unwrap();
        assert!(preview.project_edges(&name,frame).unwrap_err().message.contains("exact"));
    }
}
