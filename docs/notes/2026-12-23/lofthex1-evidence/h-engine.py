from pathlib import Path
d=Path('crates/engine/src/shell')
p=d/'direct/convex.rs'
s=p.read_text().replace('    let pts = corners(&planes, eps, stop)?;','''    intersection(planes, center, eps, stop)
}

// The cutter has already proved every face a support. Unlike a bevel
// tool, these planes bound the cavity without extra enclosing planes.
pub(in crate::shell) fn cavity(
    supports: impl Iterator<Item = (Vec3d, Vec3d)>,
    center: Vec3d,
    eps: f64,
    stop: &dyn Fn() -> bool,
) -> Option<TriMesh> {
    let planes = supports
        .map(|(n, p)| Plane { n, d: n.dot(p - center), open: false })
        .collect();
    intersection(planes, center, eps, stop)
}

fn intersection(
    planes: Vec<Plane>,
    center: Vec3d,
    eps: f64,
    stop: &dyn Fn() -> bool,
) -> Option<TriMesh> {
    let pts = corners(&planes, eps, stop)?;''')
p.write_text(s)
p=d/'direct/mod.rs'
p.write_text(p.read_text().replace('mod convex;', 'mod convex;\npub(super) use convex::cavity;'))
p=d/'mitres.rs'
s=p.read_text().replace('//! Erosion is safe only on convex or orthogonal stock.','//! A convex cavity is the intersection of the inset support planes.').replace('''// A global offset polyhedron gives the right half-spaces on convex
// stock. On orthogonal stock it is a box and preserves re-entrant
// corners too. Otherwise a distant slope can clip a local mitre.''','''// On orthogonal stock the erosion tool is a box. Its square facets
// reach the rim and preserve re-entrant corners even when an arm fills.''')
s=s.replace('''    if supports.iter().all(|&s| s) {
        return Some(Offset::Erode);
    }''','''    if supports.iter().all(|&s| s) {
        // At an open rim the normal foot of an inset point can lie
        // beyond the wall triangle. A sweep clipped by another face's
        // normal then falls short. Keep the entire supporting plane,
        // with zero shift on openings so the cutter reaches the rim.
        let b = stock.bounding_box();
        let center = (b.min + b.max) * 0.5;
        let inset = faces.iter().map(|f| (f.normal, f.point - f.normal * f.shift));
        return super::direct::cavity(inset, center, EPS, stop).map(Offset::Cavity);
    }''')
p.write_text(s)
