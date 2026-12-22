    if std::env::var_os("CQ_TRACE").is_some(){
        for (ii,b) in [(0,&*source),(1,&*shell)] {
            for id in p1::faces(b,None)?{
                let face=b.face(id)?;
                let Some(s)=face.surface.as_ref() else{continue;};
                let d=face.uv_domain;
                if let Some((pt,n))=face_point_normal(k,b,id,d.mid(),1.)?{
                    if let SurfaceKind::SurfOfRevolution(rr)=s.kind(){
                        let ax=rr.position().z_axis();
                        let ro=rr.position().origin();
                        let mut args=vec![];
                        for i in 0..=8{
                            let uv=Point2::new(d.min().x+(d.max().x-d.min().x)*i as f64/8.,d.mid().y);
                            let Some((p,m))=face_point_normal(k,b,id,uv,1.)? else{continue;};
                            let q=p-ro;let rd=q-ax*q.dot(ax);
                            let actual=m.dot(ax).abs().atan2(m.cross(ax).length());
                            args.push(actual-std::f64::consts::FRAC_PI_4);
                            if i==4{eprintln!("AXIS {ii} pt={pt:?} n={n:?} {ax:?} r={}",rd.length());}
                        }
                        eprintln!("ANGLE {ii} {args:?}");
                    }else if let SurfaceKind::Plane(_)=s.kind(){
                        eprintln!("PLANAR {ii} {pt:?} {n:?}");
                    }
                }
            }
        }
    }
