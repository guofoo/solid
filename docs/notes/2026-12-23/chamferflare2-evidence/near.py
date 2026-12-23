from pathlib import Path
p=Path('crates/engine/src/finish/rails.rs')
s=p.read_text().replace('    Some((crate::shell::bevel_tool(mesh, &planes, stop)?, ends))','''    // A supporting plane can meet another copy. Reject any cut of
    // vertices beyond the neighbourhood of this run.
    for &i in mesh.triangles.iter().flatten() {
        let v=mesh.vertices[i as usize];
        if planes.iter().any(|&(n,d)|(v-center).dot(n)>d+eps)
            && super::distance(c,[v.x,v.y,v.z])>4.*size*size {
            return None;
        }
    }
    Some((crate::shell::bevel_tool(mesh, &planes, stop)?, ends))''')
p.write_text(s)
p=Path('crates/engine/src/shell/direct/convex.rs')
s=p.read_text().replace('    let radius = (bb.max - bb.min).length();','    let radius = (bb.max - bb.min).length() * 0.75;')
p.write_text(s)
