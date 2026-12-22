    for (ii,b) in [(0,&*source),(1,&*shell)]{
      for id in p1::faces(b,None)?{
       let face=b.face(id)?;
       if let Some(s)=face.surface.as_ref(){
        if let SurfaceKind::SurfOfRevolution(rev)=s.kind(){
         let d=face.uv_domain;
         let z=s.evaluate_point(k,d.mid())?.z;
         if ii==1&&z>18.1{continue;}
         let (u,v,pts)=rev.base().control_points()?;
         let n=rev.base().gw_nurb().unwrap();let (p,q)=n.degrees();
         let a=pts.iter().map(|pt|[pt.x,pt.y,pt.z,pt.w]).collect::<Vec<_>>();
         let dom=[d.min().x,d.max().x,d.min().y,d.max().y];
         eprintln!("NET\t{ii}\t{u}\t{v}\t{p}\t{q}\t{:?}\t{:?}\t{dom:?}\t{a:?}",n.u_knots(),n.v_knots());
        }
       }
      }
    }
