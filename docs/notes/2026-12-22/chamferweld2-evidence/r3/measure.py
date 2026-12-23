from pathlib import Path
src=Path('vendor/csg_brep_model/src')
p=src/'tess.rs'
s=p.read_text().replace('Result<(Vec<TargetRailStats>, HashSet<usize>), BrepError>', 'Result<(Vec<TargetRailStats>, HashSet<usize>, HashSet<VertexId>), BrepError>').replace('    Ok((results, surviving_old))','''    // A weld can be at any split of the rail, including a contact
    // inside a trim with no vertex at all on the original stock.
    let corners = face_vertices.into_iter().filter(|(f, _)| is_new(*f))
        .flat_map(|(_, vertices)| vertices).collect();
    Ok((results, surviving_old, corners))''')
p.write_text(s)
p=src/'ops.rs'
s=p.read_text().replace('let (stats, surviving) = crate::tess','let (stats, surviving, corners) = crate::tess').replace('stock, b, edges, size, snap, &surviving)?','stock, b, edges, size, snap, &surviving, &corners)?')
p.write_text(s)
p=src/'ops/weld.rs'
s=p.read_text().replace('use std::collections::HashSet;', '''use makepad_csg_brep::topology::{edge, VertexId};
use std::collections::HashSet;''').replace('pub(super) fn measure(','''// An edge has both a trimmed carrier and topological endpoints. In a
// weld the vertex can stay on either carrier. Compare *all* incidences
// at the new faces, including the stock trims terminating there. An
// interior touch or a pair of merged intersections splits the trim here
// even when neither rail has a measurable setback error. The distance
// along an oblique trim may exceed the intersection zone by 1/sin(a).
fn separation(k: &Kernel, body: &Body, corners: &HashSet<VertexId>) -> Result<f64, BrepError> {
    let mut distance = 0_f64;
    for id in p1::edges(body, None)? {
        let (a, b) = edge::start_end_vertices(body, id)?;
        let interval = body.edge(id)?.interval;
        for (end, t) in [(a, interval.min()), (b, interval.max())] {
            let Some(v) = end.filter(|v| corners.contains(v)) else { continue };
            let Some(curve) = edge::curve(body, id)? else { continue };
            let p = body.vertex(v)?.point;
            let Ok(q) = curve.evaluate_point(k,t) else { continue };
            let shift = p.distance(q);
            let rounding = 64. * f64::EPSILON * p.max_dimension().max(1.);
            if shift > rounding {
                distance = distance.max(shift + rounding);
            }
        }
    }
    Ok(distance)
}

pub(super) fn measure(''').replace('    surviving: &HashSet<usize>,','    surviving: &HashSet<usize>,\n    corners: &HashSet<VertexId>,').replace('    if distance == 0. {','    let shift = separation(k, result, corners)?;\n    distance = distance.max(shift);\n    if distance == 0. {')
p.write_text(s)
p=Path('crates/engine/src/mesh_engine.rs')
s=p.read_text().replace('            picks.spread.volume += as_before_allowance(before.removed, before.angles);','''            picks.spread.volume += as_before_allowance(before.removed, before.angles);
            // The rolling ball sets each rail back by size / tan(a/2).
            // Count the strips on both sides and both margins of the
            // bevel, plus the change of section at both ends of each run.
            let setback = |a: f64| size / (0.5 * a).tan();
            let (lo, hi) = (setback(before.angles.1), setback(before.angles.0));
            let change = (hi - size).abs().max((lo - size).abs());
            picks.spread.area += change * (4. * run.length() + (size + hi) * run.runs().len() as f64);''')
p.write_text(s)
