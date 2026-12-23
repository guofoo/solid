// A shallow crease can look smooth in the display. Admit a Loft here
// only when the actual ruled panels are flat and convex. In sections::loft
// the side triangles precede the caps, two per matched edge per band.
// Check that layout as well as the plane of each quad. Arcs and twists
// must not be recognised from their polygonal approximation.
fn convex_panels(mut solid: &Solid, mesh: &TriMesh, stop: &dyn Fn() -> bool) -> bool {
    while let Solid::Tagged { solid: s, .. } | Solid::Placed { solid: s, .. } = solid {
        solid = s;
    }
    let Solid::Loft { sections } = solid else { return false };
    if sections.len() < 2 || !sections.iter().all(|s| {
        s.profile.outlines.iter().all(|o| match o {
            crate::Outline::Rect { .. } => true,
            crate::Outline::Path { segments, .. } => segments.iter().all(|s| matches!(s, crate::Segment::Line { .. })),
            _ => false,
        })
    }) {
        return false;
    }
    let n = mesh.vertices.len() / sections.len();
    if n < 3 || n * sections.len() != mesh.vertices.len() {
        return false;
    }
    for i in 0..mesh.vertices.len() - n {
        let j = if (i + 1) % n == 0 { i + 1 - n } else { i + 1 };
        let [a,b,c,d] = [i,j,i+n,j+n].map(|k| k as u32);
        if stop() || mesh.triangles.get(2*i..2*i+2) != Some(&[[a,b,d],[a,d,c]][..]) {
            return false;
        }
        let normal = mesh.triangle_normal(2*i);
        let height = |p| normal.dot(p - mesh.vertices[i]);
        if !(height(mesh.vertices[i+n]).abs() < EPS)
            || mesh.vertices.iter().any(|&p| height(p) > EPS) {
            return false;
        }
    }
    true
}
