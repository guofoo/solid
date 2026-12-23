from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
a='    // Each selected face must itself meet the cavity along an edge.'
assert s.count(a)==1
p.write_text(s.replace(a,'''    // A shared trim vertex must lie on each incident inner plane.
    // A merge can weld two distinct intersections even with exact carriers.
    for &id in &inner {
        let Some(plane) = Carrier::read(k, shell, id)? else { continue };
        if !matches!(plane.kind, SurfaceType::Plane) {
            continue;
        }
        for v in face::p4::vertices(shell, id, None, false, None)? {
            let distance = (shell.vertex(v)?.point - plane.origin).dot(plane.axis).abs();
            if !(distance <= DIST) {
                return Ok(why());
            }
        }
    }
'''+a))
