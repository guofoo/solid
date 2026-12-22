from pathlib import Path
import sys
p=Path('vendor/csg_brep_model/src/ops.rs')
s=p.read_text()
if sys.argv[1]=='F':
 a=s.index('    chamfer_trial(k, b, edges, size).map')
 b=s.index('    if size <= 0.0',a)
 s=s[:a]+s[b:]
 s=s.replace(') -> Result<(usize, f64), BrepError> {',') -> Result<usize, BrepError> {').replace('Ok((count, 0.0))','Ok(count)')
else:
 a=s.index('    let mut displacement = 0.0_f64;')
 b=s.index('    if displacement == 0.0',a)
 s=s[:a]+'''    // Trial D. A single end can weld even when both rails measured.
    // Compare old corners with their nearest final vertices within the
    // blend insertion zone. Include the boundary at five stock zones.
    use makepad_csg_brep::topology::brep::p1;
    let new = p1::vertices(b, None)?;
    let mut displacement = 0.0_f64;
    for u in p1::vertices(pre, None)? {
        let point = pre.vertex(u)?.point;
        let mut gap = f64::INFINITY;
        for &v in &new {
            gap = gap.min(point.distance(b.vertex(v)?.point));
        }
        let rounding = 8.0 * f64::EPSILON * point.max_dimension().max(1.0);
        let zone = 4.0 * pre.tolerance() + pre.vertex(u)?.tolerance;
        if gap > rounding && gap <= zone + rounding {
            displacement = displacement.max(gap + rounding);
        }
    }
'''+s[b:]
 s=s.replace('&snap, size, &pre, edges)', '&snap, size, &pre)').replace('    pre: &Body,\n    edges: &[EdgeId],','    pre: &Body,').replace('    let mut consumed = Vec::new();\n','').replace('CHAMFER_RAIL_TOL, &mut consumed)', 'CHAMFER_RAIL_TOL)')
p.write_text(s)
