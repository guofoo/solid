use solid_engine::{Engine,MeshEngine,Outline,Plane,SketchFrame};
use solid_model::{CombineMode,Document,Kind};

fn plate() -> (Document,u64) {
    let mut d=Document::new();
    let s=d.add_sketch(Plane::Xz);
    d.sketch_add(s,Outline::Rect {center:[0.;2],size:[60.,40.]}).unwrap();
    let plate=d.extrude(s,10.).unwrap();
    (d,plate)
}
fn circle(d:&mut Document,base:u64,engine:&mut MeshEngine) -> u64 {
    let mesh=engine.build(&d.tagged_solid_of(base).unwrap()).unwrap();
    let face=mesh.face_at([12.,10.,0.],[0.,1.,0.]).unwrap() as usize;
    let (name,grid,plane)=mesh.sketch_support(face).unwrap();
    let SketchFrame {position,rotation,..}=mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
    let s=d.add_sketch(plane);
    d.attach_sketch(s,base,name,grid,plane,(position,rotation)).unwrap();
    d.sketch_add(s,Outline::Circle {center:[12.,0.],radius:8.}).unwrap();
    s
}
#[test]
fn a_boss_and_a_blind_pocket_keep_their_height_and_depth_through_plate_edits_and_reopen() {
    for (mode,height) in [(CombineMode::Union,8.),(CombineMode::Cut,-3.)] {
        let (mut d,base)=plate();
        let mut engine=MeshEngine::new();
        let s=circle(&mut d,base,&mut engine);
        let tool=d.extrude(s,height).unwrap();
        let root=d.combine_on_face(mode,base,tool).unwrap();
        for thick in [10.,4.,20.] {
            d.set_extrude(base,thick,false);
            let text=d.to_json();
            assert!(text.contains("\"version\": 15"));
            let opened=Document::from_json(&text).unwrap();
            assert_eq!(opened.items(),d.items());
            for doc in [&d,&opened] {
                let mesh=engine.build(&doc.tagged_solid_of(root).unwrap()).unwrap();
                assert!(mesh.exact,"{:?}",mesh.approximation_reason());
                assert!((mesh.volume-(2400.*thick+std::f64::consts::PI*64.*height)).abs()<1e-5);
                let check=engine.build(&doc.sketch_plane_query(s).unwrap()).unwrap().sketch_frame.unwrap();
                assert!((check.position[1]-thick).abs()<1e-8);
                assert_eq!(doc.to_json(),text);
            }
        }
        assert!(d.check_sketch_support(s,root).is_err());
        let cyclic=d.to_json().replace(&format!("\"body\":{base},"),&format!("\"body\":{root},"));
        assert!(Document::from_json(&cyclic).is_err());
        let original=engine.build(&d.tagged_solid_of(root).unwrap()).unwrap();
        let copy=d.duplicate(&[root])[0];
        let Kind::Combine {inputs,..}=&d.item(copy).unwrap().kind else {panic!()};
        let Kind::Extrude{sketch,..}=d.item(inputs[1]).unwrap().kind else {panic!()};
        assert_eq!(d.sketch_attachment(sketch).unwrap().target,inputs[0]);
        assert!((engine.build(&d.tagged_solid_of(copy).unwrap()).unwrap().volume-original.volume).abs()<1e-7);
    }
}

#[test]
fn inserting_a_boss_under_a_later_feature_keeps_its_place_and_turns_the_grid_with_the_plate() {
    let (mut d,base)=plate();
    let mut e=MeshEngine::new();
    let s=circle(&mut d,base,&mut e);
    let other=d.add(solid_model::ShapeKind::Box);
    let parent=d.combine(CombineMode::Union,&[base,other]).unwrap();
    let tool=d.extrude(s,8.).unwrap();
    let wrap=d.combine_on_face(CombineMode::Union,base,tool).unwrap();
    assert_eq!(d.inputs_of(parent)[0].id,wrap);
    d.set_position(base,[10.,20.,30.]);
    d.set_rotation(base,[0.,0.,90.]);
    let f=e.build(&d.sketch_plane_query(s).unwrap()).unwrap().sketch_frame.unwrap();
    assert!(f.position.iter().zip([0.,20.,30.]).all(|(a,b)|(a-b).abs()<1e-7));
    assert!((solid_engine::placement_matrix(f.position,f.rotation)[0][1]+1.).abs()<1e-7);
}
