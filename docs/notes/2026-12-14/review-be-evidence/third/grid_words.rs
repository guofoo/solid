
#[test]
fn third_read_grid_copy_number(){
    let mut d=Document::new();
    let l=loft(&mut d,&[square(10.),square(10.)]);
    let p=d.pattern(l,PatternKind::LinearGrid{axis:Some(Axis::X),spacing:30.,count:2,
        second:solid_model::PatternDirection{axis:Axis::Y,spacing:24.,count:2}}).unwrap();
    let m=build(&d,p);
    assert!(m.exact && (m.volume-8000.).abs()<1e-6);
    let mut bad=vec![];
    for x in [0.,30.] { for y in [0.,24.] {
        let side=m.face_at([x+5.,y,10.],[1.,0.,0.]).unwrap() as usize;
        let edge=m.edge_at([x+5.,y,20.]).unwrap() as usize;
        let vertical=m.edge_at([x+5.,y+5.,10.]).unwrap() as usize;
        for pick in [m.face_name(side).unwrap().clone(),m.edge_name(edge).unwrap(),m.edge_name(vertical).unwrap()] {
            let words=d.pick_description(&pick);
            println!("GRID {x} {y} {words}");
            if words.contains("copy 201 ") || words.contains("copy 202 "){bad.push(words);}
        }
    }}
    assert!(bad.is_empty(),"a two-by-two pattern only contains four copies, got {bad:?}");
}
