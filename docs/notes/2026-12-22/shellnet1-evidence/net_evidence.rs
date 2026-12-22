    if std::env::var_os("NET_EVIDENCE").is_some(){
        let mut support=None;
        for (ii,b) in [(0,&*source),(1,&*shell)]{
            for id in p1::faces(b,None)?{
                let f=b.face(id)?;
                let Some(s)=&f.surface else{continue};
                let SurfaceKind::SurfOfRevolution(rev)=s.kind() else{continue};
                let d=f.uv_domain;
                if ii==1 && s.evaluate_point(k,d.mid())?.z>18.0{continue;}
                let c=Carrier::read(k,b,id)?;
                if ii==0{
                    let o=rev.position().origin();
                    let a=rev.position().z_axis();
                    support=Some(if let Some(Carrier{kind:SurfaceType::Cone{radius,slope},axis,sign,origin,..})=c{
                        let z=if axis.dot(a)<0.{-a}else{a};
                        (o+z*(origin-o).dot(z),z,sign,radius,slope)
                    }else{(o,a,1.,12.,-1.)});
                }
                let Some((origin,axis,sign,radius,slope))=support else{continue};
                let check=cone_net::ConeNet{origin,axis,radius,slope,sign,wall:ii as f64*t,material:if crate::tess::material_use(b,id)?.1{1.}else{-1.}};
                let net=rev.base().gw_nurb().unwrap();
                let proof=check.bound(net,[d.min().x,d.max().x,d.min().y,d.max().y]);
                let g=rev.gen_curve().unwrap();
                let ends=[d.min().y,d.max().y].map(|t|{let v=g.evaluate_point(k,t).unwrap();[v.x,v.y,v.z]});
                let p=rev.position().origin();
                let (_,_,pts)=rev.base().control_points()?;
                let a=pts.iter().map(|pt|[pt.x,pt.y,pt.z,pt.w]).collect::<Vec<_>>();
                eprintln!("PROOF\t{ii}\t{:?}\t{:?}\t{:?}\t{:?}\t{ends:?}\t{:?}\t{a:?}",[origin.x,origin.y,origin.z,radius,slope],[axis.x,axis.y,axis.z],[p.x,p.y,p.z],proof.map(|b|[b.distance,b.angle,b.spacing_angle]),net.degrees());
            }
        }
    }
