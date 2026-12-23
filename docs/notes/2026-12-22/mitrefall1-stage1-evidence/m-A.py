from pathlib import Path
p=Path('crates/engine/src/shell/mitres.rs')
s=p.read_text()
i=s.index('pub(super) fn cutter(')
s=s[:i]+'''// At the instant the corner reaches the moving plane, use the finite
// face, including its boundary. Even/odd handles holes and disconnected
// patches. Retain all the original checks for skew edges and closure.
fn touches(rings: &[Vec<u32>], n: Vec3d, before: &[Vec3d], after: &[Vec3d],
           index: usize, fraction: f64) -> bool {
    let at = |i: usize| before[i] + (after[i] - before[i]) * fraction;
    let p = at(index);
    let u = n.cross(if n.x.abs() < 0.8 {
        Vec3d::new(1., 0., 0.)
    } else {
        Vec3d::new(0., 1., 0.)
    }).normalize();
    let v = n.cross(u);
    let mut inside = false;
    for ring in rings {
        for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            let a = at(a as usize) - p;
            let b = at(b as usize) - p;
            let edge = b - a;
            if edge.length_sq() <= EPS * EPS || (a + edge * (-a.dot(edge) / edge.length_sq()).clamp(0., 1.)).length() <= EPS {
                return true;
            }
            let (y, z) = (a.dot(v), b.dot(v));
            if (y > 0.) != (z > 0.) && a.dot(u) + edge.dot(u) * y / (y - z) > 0. {
                inside = !inside;
            }
        }
    }
    inside
}

'''+s[i:]
s=s.replace('let mut original = vec![];', 'let mut original = vec![];\n    let mut events = vec![vec![]; faces.len()];')
s=s.replace('super::WHY.set("L220"); return None;', 'events[j].push((original.len(), 0., "L220"));').replace('super::WHY.set("L223"); return None;', 'events[j].push((original.len(), (a / (a - b)).clamp(0., 1.), "L223"));')
s=s.replace('        fill(&mut out, face.normal, loops)', '''        for &(i, time, reason) in &events[j] {
            if touches(&loops, face.normal, &original, &out.vertices, i, time) {
                super::WHY.set(reason);
                return None;
            }
        }
        fill(&mut out, face.normal, loops)''')
p.write_text(s)
