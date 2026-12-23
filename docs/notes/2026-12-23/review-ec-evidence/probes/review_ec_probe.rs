//! Review EC probe (not for commit): Box 60x10x40 at the origin joined to a Cylinder (axis y,
//! height 10, centre y = 10) at (cx, 10, cz) of radius r; a Fillet 2 or Chamfer 1 of picked
//! edges. Prints each route's answer, raw and shown volume, and the down-facing area at
//! y = 5 + size and at y = 5.
use solid_engine::{Mesh, MeshEngine};
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::time::Duration;

const FINAL: Duration = Duration::from_secs(120);

fn part(cx: f64, cz: f64, r: f64) -> (Document, u64) {
    let mut doc = Document::new();
    let b = doc.add(ShapeKind::Box);
    doc.set_shape(b, Shape::Box { width: 60., height: 10., depth: 40. });
    doc.set_position(b, [0., 0., 0.]);
    let c = doc.add(ShapeKind::Cylinder);
    doc.set_shape(c, Shape::Cylinder { radius: r, height: 10. });
    doc.set_position(c, [cx, 10., cz]);
    let u = doc.combine(CombineMode::Union, &[b, c]).unwrap();
    (doc, u)
}

/// Area of down-facing triangles (normal.y < -0.99) whose centroid is at height y.
fn down_area(m: &Mesh, y: f64) -> f64 {
    let mut a = 0.;
    for tri in m.indices.chunks_exact(3) {
        let p: [[f64; 3]; 3] = [tri[0], tri[1], tri[2]].map(|i| m.positions[i as usize].map(f64::from));
        let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
        let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
        let cr = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let len = (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
        if len < 1e-12 {
            continue;
        }
        let cy = (p[0][1] + p[1][1] + p[2][1]) / 3.;
        if cr[1] / len < -0.99 && (cy - y).abs() < 1e-3 {
            a += 0.5 * len;
        }
    }
    a
}

fn line(label: &str, route: &str, r: Result<std::sync::Arc<Mesh>, solid_engine::BuildError>, size: f64) {
    match r {
        Ok(m) => {
            let v = m.shown_volume(0.);
            println!(
                "ROW\t{label}\t{route}\tOK\texact={}\traw_V={:.6}\tshown_V={:.6}\terr={:.6}\tdown_y5ps={:.4}\tdown_y5={:.4}\treason={:?}",
                m.exact,
                m.volume,
                v.value,
                v.error,
                down_area(&m, 5. + size),
                down_area(&m, 5.),
                m.approximation_reason()
            );
        }
        Err(e) => println!("ROW\t{label}\t{route}\tERR\t{}", e.message),
    }
}

#[test]
fn review_ec_rows() {
    // (label, cx, cz, r, round, size, picks)
    let rows: Vec<(&str, f64, f64, f64, bool, f64, Vec<[f64; 3]>)> = vec![
        ("c10_F2_half", 0., 10., 10., true, 2., vec![[-15., 5., 20.]]),
        ("c10_C1_half", 0., 10., 10., false, 1., vec![[-15., 5., 20.]]),
        ("z12_F2_half", 0., 12., 10., true, 2., vec![[-15., 5., 20.]]),
        ("z12_C1_half", 0., 12., 10., false, 1., vec![[-15., 5., 20.]]),
        ("z14_F2_half", 0., 14., 10., true, 2., vec![[-15., 5., 20.]]),
        ("z14_C1_half", 0., 14., 10., false, 1., vec![[-15., 5., 20.]]),
        ("z9.5_F2", 0., 9.5, 10., true, 2., vec![[-15., 5., 20.]]),
        ("z9.5_C1", 0., 9.5, 10., false, 1., vec![[-15., 5., 20.]]),
        ("x10_F2_half", 10., 10., 10., true, 2., vec![[-15., 5., 20.]]),
        ("x10_C1_half", 10., 10., 10., false, 1., vec![[-15., 5., 20.]]),
        ("r5_F2_half", 0., 15., 5., true, 2., vec![[-15., 5., 20.]]),
        ("r5_C1_half", 0., 15., 5., false, 1., vec![[-15., 5., 20.]]),
        ("x10_F2_whole", 10., 10., 10., true, 2., vec![[-15., 5., 20.], [20., 5., 20.]]),
        ("r5_C1_whole", 0., 15., 5., false, 1., vec![[-15., 5., 20.], [15., 5., 20.]]),
    ];
    for (label, cx, cz, r, round, size, picks) in rows {
        let (base, body) = part(cx, cz, r);
        let stock = base.tagged_solid_of(body).unwrap();
        line(&format!("{label}_stock"), "exact", MeshEngine::new().build_within(&stock, FINAL), size);
        line(&format!("{label}_stock"), "mesh_only", MeshEngine::mesh_only().build_within(&stock, FINAL), size);
        let mut doc = Document::from_json(&base.to_json()).unwrap();
        let id = if round { doc.fillet(body, size, picks) } else { doc.chamfer(body, size, picks) };
        let Some(id) = id else {
            println!("ROW\t{label}\t-\tNO_FEATURE");
            continue;
        };
        let solid = doc.tagged_solid_of(id).unwrap();
        line(label, "exact", MeshEngine::new().build_within(&solid, FINAL), size);
        line(label, "mesh_only", MeshEngine::mesh_only().build_within(&solid, FINAL), size);
    }
}
