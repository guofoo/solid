from pathlib import Path
p=Path('vendor/csg_brep/src/blend/fillet_executive/session.rs')
s=p.read_text()
line='        let radius_types = vec![radius_type; edges.len()];'
assert s.count(line)==1
s=s.replace(line,'''        if xsect_types.iter().all(|g| *g == FilletSurfaceGeneratorType::Linear) {
            use crate::topology::brep::p1;
            let b = &mut *self.objects.target;
            let vertices = p1::vertices(b, None)?;
            let mut reach = 1.0_f64;
            for &v in &vertices {
                reach = reach.max(b.vertex(v)?.point.max_dimension());
            }
            let zone = 2.0 * f64::EPSILON * reach;
            b.set_tolerance(zone);
            for v in vertices { b.vertex_mut(v)?.tolerance = zone; }
            for e in p1::edges(b, None)? { b.edge_mut(e)?.tolerance = zone; }
            for f in p1::faces(b, None)? { b.face_mut(f)?.tolerance = zone; }
        }
'''+line)
p.write_text(s)
