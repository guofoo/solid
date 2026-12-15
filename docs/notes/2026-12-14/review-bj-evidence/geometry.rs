#[test]
fn bj_geometry() {
    let p=std::path::Path::new(env!("REVIEW")).join("parts");
    let right=[0.,12.,9.];
    let far=[0.,12.,-9.];
    let bottom=[0.,0.,9.];
    let mut cases=vec![
        ("same","oval",2,vec![right,far,[36.,12.,0.]]),
        ("both","oval",2,vec![right,bottom]),
        ("solo","nose0",2,vec![[0.,12.,0.]]),
        ("twin","twins",2,vec![right]),
        ("mirror","half",3,vec![[-13.,12.,9.]]),
        ("fork","fork",3,vec![[-10.,7.,24.]]),
    ];
    for (file,angle) in [("nose0",0.),("nose0.02",0.02),("nose1",1.),("nose2.95",2.95),("nose3.05",3.05),("nose4",4.)] {
        cases.push((file,file,2,vec![[9.+17.5*f64::to_radians(angle).tan(),12.,-17.5]]));
    }
    for (tag,file,body,points) in cases {
        let text=std::fs::read_to_string(p.join(format!("{file}.solid"))).unwrap();
        for tool in TOOLS {
            let mut case=cases_for_bj();
            case.text=Box::leak(text.clone().into_boxed_str());
            let mut w=Window::open(&case,|doc|{
                if tag=="mirror" {
                    assert_eq!(doc.mirror(2,solid_model::Plane3::Yz,0.,true),Some(3));
                    std::fs::write(p.join("mirror.solid"),doc.to_json()).unwrap();
                }
            });
            let start=w.volume(body);
            let second=w.volume(3);
            eprintln!("BEGIN {tag} {tool:?} input={start:?} second={second:?}");
            w.run(Command::Finish(tool));
            w.size(tool);
            for (k,&point) in points.iter().enumerate(){ w.click(body,point,k>0); }
            let before=w.note();
            assert!(w.app.feature_pick_key(&mut w.cx,KeyCode::ReturnKey));
            w.settle(tag);
            let id=w.app.s.properties_row().map(|r|r.0);
            let built=id.and_then(|i|w.volume(i));
            let run=id.and_then(|i|w.app.s.finish_run(i));
            eprintln!("RESULT {tag} {tool:?} {before:?} | {:?} | {:?} | {built:?} {run:?} second={:?}",w.status(),w.row_line(),w.volume(3));
            std::fs::write(p.join(format!("{tag}-{tool:?}.solid")),w.app.s.doc.to_json()).unwrap();
        }
    }
}
fn cases_for_bj()->Case { cases().remove(2) }
