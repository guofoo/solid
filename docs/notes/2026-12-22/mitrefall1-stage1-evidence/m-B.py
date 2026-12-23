from pathlib import Path
p=Path("crates/engine/src/shell.rs")
s=p.read_text().replace('    let dual = push(graph, Op::Hull { points: normals })?;', '''    // Trial B. A global hull is a box on an orthogonal stock. With
    // other directions, a remote tangent plane may truncate a local
    // re-entrant mitre. Exempt convex stock (all planes support it).
    let oblique = normals.iter().enumerate().any(|(i, &n)| normals[..i].iter().any(|&m| {
        let cos = dot(n, m).abs();
        cos > 1e-12 && cos < 1. - 1e-12
    }));
    if oblique && (0..mesh.triangles.len()).any(|i| {
        let n = mesh.triangle_normal(i);
        let p = mesh.vertices[mesh.triangles[i][0] as usize];
        mesh.vertices.iter().any(|&q| (q-p).dot(n) > EPS)
    }) {
        return Err(BuildError::new("The inner corners could not be verified on this stepped body. Try another thickness."));
    }
    let dual = push(graph, Op::Hull { points: normals })?;''')
p.write_text(s)
s=p.read_text().replace('Trial B.', 'Trial B.').replace('Difference(NodeId),','Difference(NodeId, bool),').replace('let (inner, planar) =','let mut doubtful = false;\n    let (inner, planar) =').replace('t, &opened, nested, stop)?','t, &opened, nested, &mut doubtful, stop)?').replace('nested: bool,\n    stop:', 'nested: bool,\n    doubtful: &mut bool,\n    stop:',1).replace('.map(Construction::Difference)', '.map(|node|Construction::Difference(node, doubtful))').replace('        return Err(BuildError::new("The inner corners could not be verified on this stepped body. Try another thickness."));','        *doubtful = true;')
p.write_text(s)
p=p.with_name("mesh_engine.rs")
s=p.read_text().replace('Construction::Difference(node) =>','Construction::Difference(node, _) =>').replace('Construction::Direct(_) => crate::shell::placement_spread(&mesh),','Construction::Direct(_) => crate::shell::placement_spread(&mesh),\n                    Construction::Difference(_, true) => return Err(BuildError::new("The inner corners could not be verified on this stepped body. Try another thickness.")),')
p.write_text(s)
