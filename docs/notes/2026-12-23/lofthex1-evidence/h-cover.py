from pathlib import Path
import os
d=Path(os.environ['P'])
p=Path('crates/model/tests/shell_documents/cover.rs')
s=p.read_text()
s=s[:s.index('/// DQ. At these two offsets')]+'''// Integrate rectangular sections between the two end planes. The
// middle Loft section is on the same four supports as both ends.
fn rectangular_loft(wall: f64) -> (f64, f64) {
    let x = (7_f64 / 40.).hypot(1.);
    let z = (3.5_f64 / 40.).hypot(1.);
    let dimensions = |y: f64| {
        let r = 8. + 7. * y / 40.;
        (2. * (r - wall * x), r - 2. * wall * z)
    };
    let h = 40. - wall;
    let (a, b) = dimensions(wall);
    let (c, d) = dimensions(40.);
    // Simpson's rule is exact for the quadratic cross-sectional area.
    let v = h * (a * b + (a + c) * (b + d) + c * d) / 6.;
    let sides = h * ((a + c) * z + (b + d) * x);
    // The inner top is a hole in the outer top.
    let area = a * b + sides + if wall == 0. { c * d } else { -c * d };
    (v, area)
}

/// DQ. The convex inset now opens the Loft. The short arm stays covered.
#[test]
fn rectangular_loft_opens_and_closed_short_arm_stays_covered() {
    let (volume, area) = rectangular_loft(0.);
'''+s[s.index('    for k in [1., 2.]',s.index('/// DQ. At these two offsets')):]
s=s[:s.index('            let err = MeshEngine::mesh_only()',s.index('fn rectangular_loft_opens'))]+'''            let mesh = MeshEngine::mesh_only()
                .build_within(&d.tagged_solid_of(id).unwrap(), Duration::from_secs(120))
                .unwrap();
            let (air, inside) = rectangular_loft(t);
            let expected = [(volume - air) * k.powi(3), (area + inside) * k.powi(2)];
            let readings = [mesh.shown_volume(0.), mesh.shown_area(0.)];
            for (i, raw) in [mesh.volume, mesh.area].into_iter().enumerate() {
                let step = solid_engine::shown_step(readings[i].error);
                let shown = readings[i].readable(None).unwrap();
                let written = format!("{shown:.3}").parse::<f64>().unwrap();
                assert!((raw - expected[i]).abs() < 1e-6 && (written - expected[i]).abs() <= step,
                    "Loft scale {k} wall {t}: {raw}, wrote {written} at {step}, expected {expected:?}");
            }
            let hits = ray(&mesh, pick, 0., 0.);
            assert_eq!(hits.len(), 2, "{hits:?}");
            assert!((hits[0] - (40. - t) * k).abs() < 1e-6 && (hits[1] - 40. * k).abs() < 1e-6);
        }
    }
'''+s[s.index('    // The 3 mm arm cannot fit',s.index('fn rectangular_loft_opens')):]
s=s[:s.rindex('    assert!(wrong.is_empty()')]+'}\n'
(d/'h-cover.rs').write_text(s)
(d/'h-coverprobe.rs').write_text(s.replace('            let hits = ray(&mesh, pick, 0., 0.);','            eprintln!("LOFT\\t{k}\\t{t}\\t{}\\t{}\\t{}\\t{}\\t{:?}",mesh.volume,mesh.area,expected[0],expected[1],readings);\n            let hits = ray(&mesh, pick, 0., 0.);'))
