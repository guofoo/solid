use solid_engine::{Engine, MeshEngine, NodeTag, Solid};

#[test]
fn the_named_short_top_edge_moves_with_the_end_of_a_lengthened_plate() {
    let mut engine = MeshEngine::new();
    let plate = |width| Solid::Box { size: [width, 10., 40.] }.tagged(NodeTag::new(4, "Plate"));
    let make = |width, tag| Solid::Fillet {
        solid: Box::new(plate(width)), radius: 2., edges: vec![[30., 5., 0.]],
    }.tagged(tag);
    let mut tag = NodeTag::new(7, "Fillet 1");
    tag.capture = true;
    let first = engine.build(&make(60., tag.clone())).unwrap();
    assert!(first.exact);
    assert_eq!(first.captured.len(), 1);
    tag.picks = first.captured.clone();
    assert!(tag.picks[0].is_some());
    tag.capture = false;
    let after = engine.build(&make(200., tag)).unwrap();
    assert!(after.exact && after.centre[0] < -0.001);
    assert!(after.centre[2].abs() < 1e-8);
}

#[test]
fn a_blind_hole_follows_its_named_top_and_its_resized_rim_keeps_its_chamfer() {
    use solid_engine::FacePick;
    let plate = |w, h| Solid::Box { size: [w,h,40.] }.tagged(NodeTag::new(1, "Plate"));
    let drill = |w,h,d,tag| Solid::Hole {
        solid: Box::new(plate(w,h)), diameter: d, depth: Some(3.),
        at: FacePick {point: [7.,5.,3.], normal: [0.,1.,0.]},
    }.tagged(tag);
    let mut engine = MeshEngine::new();
    let mut tag = NodeTag::new(2,"Hole 1");
    tag.capture = true;
    let original = engine.build(&drill(60.,10.,8.,tag.clone())).unwrap();
    assert!(original.captured.first().is_some_and(Option::is_some));
    tag.capture = false;
    tag.picks = original.captured.clone();
    let changed = engine.build(&drill(200.,24.,16.,tag.clone())).unwrap();
    assert!((changed.volume - (200.*24.*40.-std::f64::consts::PI*64.*3.)).abs()<1e-6);
    let mut bevel = NodeTag::new(3,"Chamfer 1");
    bevel.capture = true;
    let rim = |d, b| Solid::Chamfer {solid:Box::new(drill(60.,10.,d,tag.clone())),size:0.5,edges:vec![[11.,5.,3.]]}.tagged(b);
    let small = engine.build(&rim(8.,bevel.clone())).unwrap();
    assert!(small.captured[0].as_ref().unwrap().faces.iter().any(|f| f.item==2 && f.role=="wall"));
    bevel.capture=false;
    bevel.picks=small.captured.clone();
    assert!(engine.build(&rim(16.,bevel)).unwrap().exact);
}
