from pathlib import Path
d=Path('crates/engine/src')
p=d/'mesh_engine.rs'
s=p.read_text()
s=s[:s.index('            if !round {eprintln!("SRC')]+'''            // A placed Fillet may have joined the straight pick to a round.
            let mut base = source;
            for _ in 0..graph.nodes.len() {
                let csg::Op::Transform { source: child, .. } = graph.node(base).op else { break };
                base = child;
            }
            let joined_round = !round && picks.extended_round == Some(base);
            let cut = blend_checked(graph, engine, stop, source, edges, *size, round, joined_round)?;
'''+s[s.index('            if round && cut.extended'):]
s=s[:s.index('    let mut blend = crate::finish::blend')]+'''    let blend = crate::finish::blend(graph, source, &mesh, edges, size, round, stop, joined_round)?;
    let result = engine.evaluator.mesh(graph, blend.node, Some(stop)).map_err(|e| build_error(graph, e))?;
'''+s[s.index('    crate::finish::check_blend_body'):]
p.write_text(s)
p=d/'finish.rs'
s=p.read_text().replace('    mitre: bool,','    joined_round: bool,')
s=s.replace('    let mut chosen_chains = Vec::new();','    let mut chosen_chains = Vec::new();\n    let mut cut = BoolMode::Difference;')
s=s[:s.index('        let mut tool = if mitre')]+'''        let joined = joined_round && count == 1 && !c.closed && !c.concave && matches!(c.shape, cad::EdgeShape::Curve);
        let mut tool = if let Some((tool, ends)) = joined.then(|| rails::connected(mesh, c, size, stop)).flatten() {
            cut = BoolMode::Intersection;
            rails.extend(ends);
            Ok(tool)
        } else if matches!(c.shape, cad::EdgeShape::Line { .. }) {
'''+s[s.index('            // Two selected tools'):]
s=s.replace('    let cut = if mitre { BoolMode::Intersection } else { BoolMode::Difference };\n','')
p.write_text(s)
p=d/'shell/direct/convex.rs'
s=p.read_text()
s=s[:s.index('// An extended round')]+'''// The intersection of supporting half-spaces inside a box enclosing
// the stock. Plane offsets are relative to the centre of the box.
pub(crate) fn bevel_tool(stock:&TriMesh,bevels:&[(Vec3d,f64)],stop:&dyn Fn()->bool)->Option<TriMesh>{
    let bb=stock.bounding_box();
    let center=(bb.min+bb.max)*0.5;
    let radius=(bb.max-bb.min).length();
    let eps=2e-6;
    let mut planes:Vec<_>=bevels.iter().map(|&(n,d)|Plane{n,d,open:false}).collect();
'''+s[s.index('    for axis in [dvec3(1.,0.,0.)'):]
s=s.replace('    eprintln!("PLANES {}",planes.len());let pts=corners(&planes,eps,stop)?; eprintln!("PTS {}",pts.len());','    let pts=corners(&planes,eps,stop)?;')
p.write_text(s)
p=d/'finish/rails.rs'
s=p.read_text()
s=s.replace('#[test]\nfn losing_any', '''// An extended round can connect a previously isolated edge to a
// tangent run. Near the radius the swept bevel folds over on its inner
// rail. On a convex run with one common plane, intersect the bevel
// planes at Size instead. The outside ends still meet their stock trims.
pub(super) fn connected(mesh:&TriMesh,c:&EdgeChain,size:f64,stop:&dyn Fn()->bool)->Option<(TriMesh, Vec<End>)>{
    let center=super::bbox_mid(mesh);
    let eps=2e-6;
    let mut planes=Vec::<(Vec3d,f64)>::new();
    let mut ends=vec![];
    // A sliver can give its own short segment a noisy normal. Use
    // one stock plane along the entire shared side of the run.
    let fixed=|n:Vec3d| c.points.iter().all(|&p|(p-c.points[0]).dot(n).abs()<=eps);
    let left=c.segment_normals.iter().map(|p|p.0).find(|&n|fixed(n));
    let right=c.segment_normals.iter().map(|p|p.1).find(|&n|fixed(n));
    if left.is_none() && right.is_none(){return None}
    for (i,(w,&(n,m))) in c.points.windows(2).zip(&c.segment_normals).enumerate() {
        if stop(){return None}
        let n=left.unwrap_or(n);
        let m=right.unwrap_or(m);
        let axis=n.cross(m).normalize();
        if (w[1]-w[0]).dot(axis)<=0.{return None}
        let section=[n.cross(axis)*size,axis.cross(m)*size];
        if i==0 {trace(mesh,w[0],-axis,&section,&mut ends)?;}
        if i+2==c.points.len(){trace(mesh,w[1],axis,&section,&mut ends)?;}
        let normal=(n+m).normalize();
        let d=normal.dot(w[0]-center+section[0]);
        if planes.iter().any(|&(v,h)|v.dot(normal)>1.-1e-10 && (h-d).abs()<eps){continue}
        if planes.len()>=32 || mesh.triangles.iter().flatten().any(|&i|{
            let v=mesh.vertices[i as usize]-w[0];
            v.dot(n)>eps||v.dot(m)>eps
        }){return None}
        planes.push((normal,d));
    }
    Some((crate::shell::bevel_tool(mesh,&planes,stop)?,ends))
}

#[test]
fn losing_any''')
p.write_text(s)
