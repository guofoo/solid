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
