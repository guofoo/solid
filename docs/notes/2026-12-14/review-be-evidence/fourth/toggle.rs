
#[test]
fn a_removed_grid_row_is_not_copy_202() {
    let mut wrong=Vec::new();
    for row in 1..=2 {
        for col in 1..=2 {
            let mut d=Document::new();
            let l=loft(&mut d,&[square(10.),square(10.)]);
            let p=d.pattern(l,PatternKind::LinearGrid{
                axis:Some(Axis::X),spacing:30.,count:2,
                second:solid_model::PatternDirection{axis:Axis::Y,spacing:24.,count:2},
            }).unwrap();
            let at=[30.*(col-1) as f64 + 5.,24.*(row-1) as f64,20.];
            let m=build(&d,p);
            let name=m.edge_name(m.edge_at(at).unwrap() as usize).unwrap();
            let f=d.chamfer(p,1.,vec![at]).unwrap();
            d.set_pick_names(f,vec![Some(name)]);
            assert!(state(&d,f).2.is_empty());
            assert!(d.set_pattern(p,PatternKind::Linear{axis:Axis::X,spacing:30.,count:2}));
            let before=state(&d,f);
            let back=Document::from_json(&d.to_json()).unwrap();
            assert_eq!(before,state(&back,f));
            let words=back.pick_description(back.item(f).unwrap().pick_names[0].as_ref().unwrap());
            println!("TOGGLE row {row} column {col} -> {words}, issues {:?}",before.2);
            if row==1 {assert!(before.2.is_empty());}
            else {
                assert!(before.2.iter().any(|s|s.contains("is gone")));
                if before.2.iter().any(|s|s.contains("copy 201 ") || s.contains("copy 202 ")) {wrong.push((row,col));}
            }
        }
    }
    assert!(wrong.is_empty(),"bad ordinals after turning off Second direction {wrong:?}");
}
