// Trial C: keep a reference only for an isolated orthogonal corner
// or a convex straight run with two square ends.
fn after_weld(
    k: &Kernel,
    stock: &Kept,
    op: &BrepOp,
    tool: Option<&Kept>,
) -> Option<ops::WeldReference> {
    use makepad_csg_brep::math::Vec3;
    let weld = stock.chamfer_weld;
    let mut reference = weld.local?;
    if weld.distance == 0. { return None; }
    let vec = |[x,y,z]: [f64;3]| Vec3::new(x,y,z);
    let entities = |input: &Kept| entities_of(k, &mut input.body.as_ref().clone(), &input.body, None).ok();
    let (edges, faces) = entities(stock)?;
    if edges.iter().any(|e| e.kind != "line") { return None; }
    let normal = |id| faces.iter().find(|f| f.id==id)?.normal.map(vec);
    let (centre, axes, half, need, loss, centroid, area_change) = match op {
        BrepOp::Boolean{mode:BoolMode::Difference} => {
            let (lines, sides) = entities(tool?)?;
            if lines.len()!=12 || sides.len()!=6 || lines.iter().any(|e|e.kind!="line") {return None;}
            let corner = vec(*lines[0].points.first()?);
            let mut dirs = vec![];
            for e in &lines {
                let [a,b] = e.points.as_slice() else {return None};
                let (a,b) = (vec(*a),vec(*b));
                if (a-corner).length()<1e-9 { dirs.push(b-corner); }
                else if (b-corner).length()<1e-9 { dirs.push(a-corner); }
            }
            let [a,b,c] = dirs.as_slice() else {return None};
            let centre = corner+(*a+*b+*c)*0.5;
            let axes = [a.unitize().ok()?,b.unitize().ok()?,c.unitize().ok()?];
            let half = [a.length()/2.,b.length()/2.,c.length()/2.];
            (centre,axes,half,[1,1,1],a.length()*b.length()*c.length(),centre,0.)
        }
        BrepOp::Chamfer{size,edges:sel} if sel.named.is_empty() && !sel.any.is_empty() => {
            let pick = vec(sel.any[0].near?);
            let e = edges.iter().find(|e| (vec(e.at)-pick).length()<1e-8 && e.convex)?;
            if sel.any.iter().any(|f| f.near.is_none_or(|p| (vec(p)-pick).length()>1e-8)){return None;}
            let [a,b] = e.faces.as_slice() else {return None};
            let u = normal(*a)?;
            let v = normal(*b)?;
            let along = (vec(*e.points.first()?)-vec(*e.points.last()?)).unitize().ok()?;
            let s = *size;
            let mid = vec(e.at);
            (mid-(u+v)*(s/2.),[along,u,v],[e.size/2.,s/2.,s/2.],[2,1,1],
             e.size*s*s/2.,mid-(u+v)*(s/3.),e.size*s*(2f64.sqrt()-2.)-s*s)
        }
        _=>return None,
    };
    for i in 0..3 {
        for j in 0..i { if axes[i].dot(axes[j]).abs()>1e-12 {return None;} }
    }
    // Only the outward stock walls of the corner may intersect
    // the padded tool. Project each planar polygon onto the tool
    // axes and test its plane as well. Ambiguity drops the carry.
    let pad = weld.distance + 1e-8;
    let mut walls = [0u8;3];
    for f in &faces {
        let n = vec(f.normal?);
        let pts:Vec<_> = edges.iter().filter(|e| e.faces.contains(&f.id)).flat_map(|e| &e.points).map(|p|vec(*p)-centre).collect();
        if pts.is_empty() {return None;}
        let offset = (vec(f.at)-centre).dot(n);
        let extent = (0..3).map(|i|half[i]*n.dot(axes[i]).abs()).sum::<f64>();
        if offset.abs()>extent+pad || (0..3).any(|i|[-1.,1.].iter().any(|sign|pts.iter().all(|p| p.dot(axes[i])*sign>half[i]+pad))){continue;}
        let i = (0..3).find(|&i| n.cross(axes[i]).length()<1e-10 && (offset-half[i]).abs()<1e-8)?;
        let side = if n.dot(axes[i])>0. {1}else{2};
        if walls[i]&side!=0 {return None;}
        walls[i]|=side;
    }
    if (0..3).any(|i|walls[i].count_ones()!=need[i]) {return None;}
    reference.volume -= loss;
    if reference.volume<=0. {return None;}
    reference.area += area_change;
    for (m,q) in reference.moment.iter_mut().zip([centroid.x,centroid.y,centroid.z]) { *m -= loss*q; }
    Some(reference)
}
