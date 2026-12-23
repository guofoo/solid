
#[test]
fn inspect_flush() {
    for (stock,k,ky) in [("loft",0.2,0.175),("wedge",0.25,0.)] {
        for t in [0.05,3.95] {
            let (_,steps,_,_)=layouts(k).pop().unwrap();
            let (d,hand)=make(stock,k,ky,"flush",&steps,false,t);
            let last=d.items().last().unwrap();
            let Kind::Shell{source,..}=last.kind else{panic!()};
            for id in [source,last.id] {
                let s=d.tagged_solid_of(id).unwrap();
                let mesh=MeshEngine::new().build_within(&s,Duration::from_secs(120)).unwrap();
                let (mut volume,mut area)=(0.,0.);
                let mut vertices=std::collections::BTreeSet::new();
                for (_, [a,b,c]) in mesh.face_triangles() {
                    let u:[f64;3]=std::array::from_fn(|i| b[i]-a[i]);
                    let v:[f64;3]=std::array::from_fn(|i| c[i]-a[i]);
                    let n=[0,1,2].map(|i|u[(i+1)%3]*v[(i+2)%3]-v[(i+1)%3]*u[(i+2)%3]);
                    volume+=(0..3).map(|i|a[i]*n[i]).sum::<f64>()/6.;
                    area+=n.iter().map(|x|x*x).sum::<f64>().sqrt()/2.;
                    for [x,y,z] in [a,b,c] {
                        if x>60.&&y.abs()<5.&&z>30. {
                            vertices.insert(format!("{x:.10},{y:.10},{z:.10}"));
                        }
                    }
                }
                let (v,b,a,l)=frustum_va(160.,140.,k,ky,40.,0.,0.);
                let (hv,ha)=if id==source {(v+1920.,b+a+l+672.)}else{hand};
                eprintln!("CHECK\t{stock}\t{t}\t{}\t{}\t{hv}\t{ha}\t{}\t{}\t{volume}\t{area}\t{vertices:?}",id==last.id,mesh.exact,mesh.volume,mesh.area);
            }
        }
    }
}
