// Round 5 probe (not committed): the about tests' three-section rectangle Loft, its stock
// triangles and its Shell at each wall, on this tree.
use solid_engine::{Engine, FacePick, MeshEngine, Outline, Plane};
use solid_model::{Document, ItemId};

fn make(shell: Option<f64>) -> (Document, ItemId) {
    let mut d = Document::new();
    let mut ids = vec![];
    for (y, r) in [(0., 8.), (20., 11.5), (40., 15.)] {
        let id = d.add_sketch_placed(Plane::Xz, [0., y, 0.], [0.; 3]).unwrap();
        d.sketch_add(id, Outline::Rect { center: [0.; 2], size: [2. * r, r] }).unwrap();
        ids.push(id);
    }
    let mut id = d.loft(&ids).unwrap();
    if let Some(t) = shell {
        id = d.shell(id, t, Some(FacePick { point: [3., 40., 2.], normal: [0., 1., 0.] })).unwrap();
    }
    (d, id)
}

fn cavity(s: f64) -> f64 {
    let (a, b) = (7_f64 / 40., 3.5_f64 / 40.);
    let (u, w) = (a.hypot(1.), b.hypot(1.));
    let x = |y: f64| 8. + a * y - s * u;
    let z = |y: f64| 4. + b * y - s * w;
    let area = |y: f64| 4. * x(y) * z(y);
    let h = 40. - s;
    let mid = s + h / 2.;
    h * (area(s) + 4. * area(mid) + area(40.)) / 6.
}

#[test]
fn shell_of_the_about_loft() {
    let (d, id) = make(None);
    let m = MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()).unwrap();
    let mut tris: Vec<String> = m.face_triangles().map(|(_, t)| format!("{:?}", t.map(|p| p.map(|x| (x * 1e6).round() / 1e6)))).collect();
    tris.sort();
    println!("STOCK triangles={} volume={:.9}", tris.len(), m.volume);
    for t in &tris { println!("TRI {t}"); }
    for j in 2..=31 {
        let t = j as f64 / 10.;
        let (d, id) = make(Some(t));
        let hand = cavity(0.) - cavity(t);
        match MeshEngine::mesh_only().build(&d.tagged_solid_of(id).unwrap()) {
            Ok(m) => println!("SHELL {t:.1} ok volume={:.6} hand={hand:.6} diff={:.6} triangles={}", m.volume, m.volume - hand, m.indices.len() / 3),
            Err(e) => println!("SHELL {t:.1} refused: {}", e.message),
        }
    }
    let path = format!("{}/../../docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-shell.solid.unchecked", env!("CARGO_MANIFEST_DIR"));
    let d = Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    match MeshEngine::mesh_only().build(&d.tagged_solid_of(5).unwrap()) {
        Ok(m) => println!("BQ ok volume={:.6} triangles={}", m.volume, m.indices.len() / 3),
        Err(e) => println!("BQ refused: {}", e.message),
    }
}
