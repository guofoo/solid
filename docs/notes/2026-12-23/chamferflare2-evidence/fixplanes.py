from pathlib import Path
p=Path('crates/engine/src/shell/direct/convex.rs')
s=p.read_text().replace('    let mut planes=Vec::<Plane>::new();','''    let mut planes=Vec::<Plane>::new();
    let fixed=|n:Vec3d| c.points.iter().all(|&p|(p-c.points[0]).dot(n).abs()<=eps);
    let left=c.segment_normals.iter().map(|p|p.0).find(|&n|fixed(n));
    let right=c.segment_normals.iter().map(|p|p.1).find(|&n|fixed(n));
    if left.is_none() && right.is_none(){return None}''').replace('        let axis=(w[1]-w[0]).normalize();','''        let n=left.unwrap_or(n);
        let m=right.unwrap_or(m);
        let axis=n.cross(m).normalize();''')
p.write_text(s)
p=Path('crates/engine/src/mesh_engine.rs')
s=p.read_text().replace('std::mem::discriminant(&graph.node(source).op)','match graph.node(source).op {csg::Op::Transform{source,..}=>Some(source),_=>None}')
p.write_text(s)
