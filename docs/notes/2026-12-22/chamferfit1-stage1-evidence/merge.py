from pathlib import Path
p=Path('vendor/csg_brep/src/blend/fillet_executive/session/finish.rs')
s=p.read_text()
line='            session.mark_corner_patches()?;'
assert s.count(line)==1
s=s.replace(line,line+'''
            // Trial K: leave solver construction alone, but distinguish
            // nearby topology at rounding when inserting a bevel.
            if session.objects.corners.iter().any(|c| c.is_bevel_corner()) {
                let other = session.objects.intermediate.as_mut().ok_or_else(failure)?;
                for body in [&mut *session.objects.target, other] {
                    let vertices = p1::vertices(body, None)?;
                    let mut reach = 1.0_f64;
                    for &v in &vertices {
                        reach = reach.max(body.vertex(v)?.point.max_dimension());
                    }
                    let zone = 4.0 * f64::EPSILON * reach;
                    body.set_tolerance(zone);
                    for v in vertices { body.vertex_mut(v)?.tolerance = zone; }
                    for e in p1::edges(body, None)? { body.edge_mut(e)?.tolerance = zone; }
                    for f in p1::faces(body, None)? { body.face_mut(f)?.tolerance = zone; }
                }
            }''')
p.write_text(s)
