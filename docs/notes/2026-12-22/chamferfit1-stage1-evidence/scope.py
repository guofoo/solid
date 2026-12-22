from pathlib import Path
p=Path('vendor/csg_brep/src/blend/fillet_executive/session/finish.rs')
s=p.read_text()
a=s.index('            // Trial K')
b=s.index('            let editing',a)
s=s[:a]+'''            // Trial K. Preserve distinct rail ends when the stock corner is
            // inside the ordinary intersection zone. Keep the solver's own
            // construction tolerance and restore the stock zone after insertion.
            let stock_zone = session.objects.target.tolerance();
            let mut tightened = false;
            if session.objects.corners.iter().any(|c| c.is_bevel_corner()) {
                let other = session.objects.intermediate.as_mut().ok_or_else(failure)?;
                let stock = &mut *session.objects.target;
                let old = p1::vertices(stock, None)?;
                for v in p1::vertices(other, None)? {
                    let p = other.vertex(v)?.point;
                    for &u in &old {
                        let q = stock.vertex(u)?.point;
                        let gap = p.distance(q);
                        let scale = p.max_dimension().max(q.max_dimension()).max(1.0);
                        if gap > 8.0 * f64::EPSILON * scale && gap <= 6.0 * stock_zone {
                            tightened = true;
                            break;
                        }
                    }
                    if tightened { break; }
                }
                if tightened {
                    for body in [stock, other] {
                        let vertices = p1::vertices(body, None)?;
                        let mut reach = 1.0_f64;
                        for &v in &vertices {
                            reach = reach.max(body.vertex(v)?.point.max_dimension());
                        }
                        let zone = 4.0 * f64::EPSILON * reach;
                        body.set_tolerance(zone);
                        for v in vertices {
                            body.vertex_mut(v)?.tolerance = zone;
                        }
                        for e in p1::edges(body, None)? {
                            body.edge_mut(e)?.tolerance = zone;
                        }
                        for f in p1::faces(body, None)? {
                            body.face_mut(f)?.tolerance = zone;
                        }
                    }
                }
            }
'''+s[b:]
s=s.replace('            session.objects.target.set_editing_enabled(editing);','''            session.objects.target.set_editing_enabled(editing);
            if tightened {
                crate::topology::brep::p2::set_tolerance(k, session.objects.target, stock_zone, true, true)?;
            }''')
p.write_text(s)
