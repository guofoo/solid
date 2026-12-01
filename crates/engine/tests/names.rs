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

#[test]
fn a_mesh_finish_on_a_union_still_remembers_an_exact_input_edge() {
    use solid_engine::BoolMode;
    let a=Solid::Box {size:[60.,10.,40.]}.tagged(NodeTag::new(1,"Plate"));
    let b=Solid::Cylinder {radius:5.,top_radius:5.,height:10.}.tagged(NodeTag::new(2,"Boss"));
    let union=Solid::Boolean {mode:BoolMode::Union,a:Box::new(a),tools:vec![Solid::Placed{
        solid:Box::new(b),position:[0.,5.,0.],rotation:[0.;3],
    }]}.tagged(NodeTag::new(3,"Union 1"));
    let finish=|tag| Solid::Fillet{solid:Box::new(union.clone()),edges:vec![[30.,5.,0.]],radius:1.}.tagged(tag);
    let mut tag=NodeTag::new(4,"Fillet 1");
    tag.capture=true;
    let mut engine=MeshEngine::for_command();
    let m=engine.build(&finish(tag.clone())).unwrap();
    assert!(!m.exact);
    assert!(m.captured.first().is_some_and(Option::is_some));
    tag.capture=false;
    tag.picks=m.captured.clone();
    let rebuilt=MeshEngine::new().build(&finish(tag)).unwrap();
    assert!((rebuilt.volume-m.volume).abs()<1e-7);
}

#[test]
fn a_centred_hole_moves_with_its_face_in_the_plane_and_along_the_normal() {
    use solid_engine::FacePick;
    let drill = |x,h,tag| Solid::Hole {
        solid:Box::new(Solid::Placed {solid:Box::new(Solid::Box{size:[60.,h,40.]}.tagged(NodeTag::new(1,"Plate"))),
            position:[x,0.,0.],rotation:[0.;3]}), diameter:4.,depth:Some(3.),
        at:FacePick{point:[0.,5.,0.],normal:[0.,1.,0.]},
    }.tagged(tag);
    let mut tag=NodeTag::new(2,"Hole 1");
    tag.capture=true;
    let mut e=MeshEngine::new();
    tag.picks=e.build(&drill(0.,10.,tag.clone())).unwrap().captured.clone();
    tag.capture=false;
    let shifted=e.build(&drill(90.,20.,tag)).unwrap();
    assert!((shifted.centre[0]-90.).abs()<1e-8);
}
