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
                        let gen=rr.gen_curve().unwrap();
                        let (a,last)=if rr.swap_uv(){(d.min().x,d.max().x)}else{(d.min().y,d.max().y)};
                        let (x,y)=(gen.evaluate_point(k,a)?,gen.evaluate_point(k,last)?);
                        let e=y-x;let angle=e.dot(ax).abs().atan2(e.cross(ax).length())-std::f64::consts::FRAC_PI_4;
                        let car=Carrier::read(k,b,id)?;
                        eprintln!("GEN {ii} {x:?} {y:?} {angle:e} {car:?}");
                                                let mut max_d=0f64;let mut max_a=0f64;let mut witness=None;
                        let inner=pt.z<18.1;
                        let target=30.5-if inner{2.*2f64.sqrt()}else{0.};
                        let mut middle=0f64;
                        for h in 1..64 {for l in 1..16{
                            let uv=Point2::new(d.min().x+(d.max().x-d.min().x)*h as f64/64., d.min().y+(d.max().y-d.min().y)*l as f64/16.);
                            let Some((point,unit))=face_point_normal(k,b,id,uv,1.)? else{continue;};
                            let q=point-Point3::new(ro.x.round(),ro.y.round(),0.);
                            let radius=q.x.hypot(q.y);
                            let expected=Vec3::new(q.x/radius,q.y/radius,1.)*(1./2f64.sqrt());
                            let error=expected.cross(unit).length().atan2(expected.dot(unit).abs());
                            let dist=(point.z+radius-target).abs()/2f64.sqrt();
                            if error>max_a {max_a=error;witness=Some((h,l,point,unit));}
                            if h==32&&l==8{middle=error;}
                            max_d=max_d.max(dist);
                        }}
                        eprintln!("DEV\t{ii}\t{inner}\t{angle:e}\t{max_d:e}\t{max_a:e}\t{middle:e}\t{witness:?}");
for i in 0..=64{
                            let uv=Point2::new(d.min().x+(d.max().x-d.min().x)*i as f64/64.,d.mid().y);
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
