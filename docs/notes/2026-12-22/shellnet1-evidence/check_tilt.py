from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
i=s.index('                    let verdict = verify(',s.index('fn law_v_cone_holds_the_net'))
s=s[:i]+'''                    // Independently read the seam's meridian tangent.
                    // Its component along the reference normal is a lower
                    // bound on the sine of the net's turn at this corner.
                    let RefSurface::Cone { origin, axis, slope, .. } = reference.surface
                    else { unreachable!() };
                    let start = net.cpt(0, 0)?.to_euclid();
                    let tangent = net.cpt(0, 1)?.to_euclid() - start;
                    let delta = start - origin;
                    let radial = delta - axis * delta.dot(axis);
                    let n = (radial * (1. / radial.length()) - axis * slope) * (1. / slope.hypot(1.));
                    let sine = tangent.dot(n).abs() / tangent.length();
                    eprintln!("TILT\\t{y}\\t{ratio}\\t{limit}\\t{sine}");
                    assert!((sine / limit - ratio).abs() < 0.01, "Y={y} sine={sine}, limit={limit}");
'''+s[i:]
s=s.replace('                assert!(build_parent_ref(k, &b, id, c)?.is_none(), "edited {top}");','''                assert!(build_parent_ref(k, &b, id, c)?.is_none(), "edited {top}");''')
p.write_text(s)
