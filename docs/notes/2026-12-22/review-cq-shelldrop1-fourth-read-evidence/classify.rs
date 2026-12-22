    {
        let mut spec=None;
        for parent in p1::faces(source,None)?{
            let f=source.face(parent)?;
            if let SurfaceKind::SurfOfRevolution(r)=f.surface.as_ref().unwrap().kind(){
                let y=r.position().origin().y.round() as i32;
                let (u,v,a,b) = match y {
                    262144 => (17.,1.,0.26562500000000595,0.40420875528461893),
                    262160 => (17.,15.,0.26562500000001129,0.59579124472392827),
                    500000 => (53.,1.,0.82812500000073842,0.404208755281149),
                    3500000 => (46.,15.,0.718750000000959,0.5957912447315515),
                    _=> continue,
                };
                let d=f.uv_domain;
                let pt=Point2::new(d.min().x+(d.max().x-d.min().x)*a,d.min().y+(d.max().y-d.min().y)*b);
                let cls=face_classify_uv(k,source,parent,pt)?;
                let pc=Carrier::read(k,source,parent)?;
                let pref=build_parent_ref(k,source,parent,pc)?;
                eprintln!("STOCKREF {y} {pt:?} {cls:?} {pc:?} {pref:?}");
                spec=Some((y,u,v,pref));
            }
        }
        if let Some((y,u,v,pref))=spec{
            for id in p1::faces(shell,None)?{
                let f=shell.face(id)?;
                let s=f.surface.as_ref().unwrap();
                if !matches!(s.kind(),SurfaceKind::SurfOfRevolution(_)){continue;}
                let d=f.uv_domain;
                if s.evaluate_point(k,d.mid())?.z>18.1{continue;}
                let uv=Point2::new(d.min().x+(d.max().x-d.min().x)*u/64.,d.min().y+(d.max().y-d.min().y)*v/16.);
                let cls=face_classify_uv(k,shell,id,uv)?;
                let mid=face_point_normal(k,shell,id,d.mid(),if crate::tess::material_use(shell,id)?.1{1.}else{-1.})?.unwrap();
                let ok=if let Some(r)=pref{matches_parent_bounded(k,shell,id,mid,r,t)?}else{false};
                eprintln!("CAVREF {y} {uv:?} {cls:?} bounded={ok} {:?}",Carrier::read(k,shell,id)?);
            }
        }
    }
