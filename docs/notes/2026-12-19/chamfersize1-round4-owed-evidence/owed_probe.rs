use solid_engine::{Engine, MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId};

#[derive(Clone, Copy, Debug)]
enum Wall {
    Loft,
    TorusArc,
}

fn radius(lean: f64, w: f64) -> f64 {
    4.75 + lean * w / 20.0
}

fn offset(wall: Wall, lean: f64, u: f64, w: f64) -> f64 {
    let chord = |r: f64| (r * r - u * u).sqrt();
    match wall {
        Wall::Loft => chord(radius(lean, w)),
        Wall::TorusArc => chord(12.0 + (25.0 - (lean - w).powi(2)).sqrt()),
    }
}

fn length(wall: Wall, lean: f64, both: bool, u: f64, w: f64) -> f64 {
    50.0 - offset(wall, lean, u, w) * if both { 2.0 } else { 1.0 }
}

fn build_tool(d: &mut Document, wall: Wall, lean: f64, x: f64) -> ItemId {
    let center = [x, -20.0];
    let section = |d: &mut Document, z, outline| {
        let sk = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
        d.sketch_add(sk, outline).unwrap();
        sk
    };
    let (a, b) = (radius(lean, 25.0), radius(lean, -5.0));
    match wall {
        Wall::Loft => {
            let [bottom, top] = [(-5.0, a), (25.0, b)].map(|(z, r)| {
                section(d, z, Outline::Circle { center, radius: r })
            });
            d.loft(&[bottom, top]).unwrap()
        }
        Wall::TorusArc => {
            let sk = d.add_sketch(Plane::Xy);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [12.0, -5.0],
                    segments: vec![Segment::Arc { through: [17.0, 0.0], to: [12.0, 5.0] }],
                },
            )
            .unwrap();
            let id = d.revolve(sk, 360.0).unwrap();
            d.set_position(id, [x, -20.0, 20.0 - lean]);
            d.set_rotation(id, [90.0, 0.0, 0.0]);
            id
        }
    }
}

fn build_stock(wall: Wall, lean: f64, both: bool) -> (Document, ItemId) {
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(sk, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let mut id = d.extrude(sk, 20.0).unwrap();
    let xs: &[f64] = if both { &[-25.0, 25.0] } else { &[0.0] };
    for &x in xs {
        let tool = build_tool(&mut d, wall, lean, x);
        id = d.combine(CombineMode::Cut, &[id, tool]).unwrap();
    }
    (d, id)
}

#[test]
fn probe_owed_rows() {
    let tag = std::env::var("OWED_TAG").unwrap_or_else(|_| "head".into());
    let mut out = String::new();
    let mut engine = MeshEngine::new();
    for wall in [Wall::Loft, Wall::TorusArc] {
        let wname = match wall {
            Wall::Loft => "conical Loft",
            Wall::TorusArc => "torus (arc)",
        };
        for &(lean, both) in &[(1.0, false), (-1.0, false), (1.0, true), (-1.0, true)] {
            let dir = if lean > 0.0 { "widens below" } else { "narrows below" };
            let ends = if both { "both ends" } else { "one end" };
            let (d, stock) = build_stock(wall, lean, both);
            let before = engine.build(&d.tagged_solid_of(stock).unwrap()).unwrap();
            let len = length(wall, lean, both, 0.0, 0.0);
            let at = [if both { 0.0 } else { 50.0 - len / 2.0 }, -20.0, 20.0];
            let edge = before.edge_at(at).unwrap() as usize;
            let ename = before.edge_name(edge);
            for &s in &[0.5, 1.0, 2.0] {
                let mut part = d.save_snapshot().into_document();
                let id = part.chamfer(stock, s, vec![at]).unwrap();
                part.set_pick_names(id, vec![ename.clone()]);
                let m = engine.build(&part.tagged_solid_of(id).unwrap()).unwrap();
                let removed = before.volume - m.volume;
                let row = format!("{wname}, {dir}, {ends} | Chamfer {s}");
                out.push_str(&format!(
                    "{row}\t{:.12}\t{}\t{}\t{:?}\n",
                    removed,
                    m.exact,
                    m.chamfer_unmeasured,
                    m.approximation_reason()
                ));
            }
        }
    }

    // Loft rims from loft_grids.rs
    let mut d = Document::new();
    let ids = [(8.0, 0.0, 0.0), (15.0, -40.0, 180.0)].map(|(r, z, y)| {
        let id = d.add_sketch(Plane::Xy);
        d.set_rotation(id, [0.0, y, 0.0]);
        d.set_position(id, [0.0, 0.0, z]);
        d.try_sketch_add(id, Outline::Circle { center: [0.0, 0.0], radius: r }).unwrap();
        id
    });
    let loft = d.loft(&ids).unwrap();
    for (label, point) in [
        ("loft_grids small rim [-8,0,0] | Chamfer 1", [-8.0, 0.0, 0.0]),
        ("loft_grids large rim [-15,0,-40] | Chamfer 1", [-15.0, 0.0, -40.0]),
    ] {
        let mut part = Document::from_json(&d.to_json()).unwrap();
        let id = part.chamfer(loft, 1.0, vec![point]).unwrap();
        match engine.build(&part.tagged_solid_of(id).unwrap()) {
            Ok(m) => out.push_str(&format!(
                "{label}\t{:.12}\t{}\t{}\t{:?}\n",
                m.volume,
                m.exact,
                m.chamfer_unmeasured,
                m.approximation_reason()
            )),
            Err(e) => out.push_str(&format!("{label}\tERR\tfalse\t0\t{}\n", e.message)),
        }
    }

    let path = format!(
        "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1-r4/owed_{tag}.tsv"
    );
    std::fs::write(&path, out).unwrap();
    eprintln!("wrote {path}");
}
