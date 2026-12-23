from pathlib import Path
p=Path('crates/engine/src/finish.rs')
s=p.read_text().replace('rails::Rail','rails::End').replace('    if chains.is_empty() {','    let chains = if picks.is_empty() { chains } else { chains.into_iter().flat_map(rails::polygon).collect() };\n    if chains.is_empty() {')
s=s.replace('            straight_tool(mesh, c, op, &tol, &mut rails)', '''            // Two selected tools meeting at a corner trim each other there.
            let joined = |p| chains.iter().enumerate().any(|(k, other)| {
                k != i && chosen[k] && other.points.iter().any(|q| q.distance(p) < 1e-7)
            });
            straight_tool(mesh, c, op, &tol, &mut rails, joined)''').replace('rails: &mut Vec<rails::End>)','rails: &mut Vec<rails::End>, joined: impl Fn(makepad_csg_math::Vec3d) -> bool)')
s=s[:s.index('        let n = points.len();\n        for (i, j)')]+'''        for (i, end, out) in [(0, a, -axis), (1, b, axis)] {
            if !joined(end) {
                reach[i] = rails::trace(mesh, end, out, &points, rails).ok_or("unverified end")?;
            }
        }
    }
'''+s[s.index('    let side = if c.concave'):]
p.write_text(s)
