use solid_engine::{BoolMode, Engine, Mesh, MeshEngine, Outline, Plane, Profile, Segment, Solid};
use makepad_csg_cad as cad;
use std::collections::HashMap;

fn non_manifold(m: &Mesh) -> usize {
    let mut edge_cnt: HashMap<([i64;3],[i64;3]), i32> = HashMap::new();
    let key = |p: [f64;3]| [(p[0]*1e5).round() as i64, (p[1]*1e5).round() as i64, (p[2]*1e5).round() as i64];
    for (_, [a,b,c]) in m.face_triangles() {
        let ka = key(a); let kb = key(b); let kc = key(c);
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            if u == v { continue; }
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *edge_cnt.entry(k).or_insert(0) += s;
        }
    }
    edge_cnt.values().filter(|&&v| v != 0).count()
}

fn stadium_outline(l: f64, r: f64) -> Outline {
    let hl = l / 2.0;
    Outline::Path {
        start: [-hl, r],
        segments: vec![
            Segment::Line { to: [hl, r] },
            Segment::Arc { through: [hl + r, 0.], to: [hl, -r] },
            Segment::Line { to: [-hl, -r] },
            Segment::Arc { through: [-hl - r, 0.], to: [-hl, r] },
        ],
    }
}

fn rounded_rect_outline(w: f64, d: f64, r: f64) -> Outline {
    let hw = w / 2.0; let hd = d / 2.0; let c = std::f64::consts::FRAC_1_SQRT_2;
    Outline::Path {
        start: [-hw + r, hd],
        segments: vec![
            Segment::Line { to: [hw - r, hd] },
            Segment::Arc { through: [hw - r + r*c, hd - r + r*c], to: [hw, hd - r] },
            Segment::Line { to: [hw, -hd + r] },
            Segment::Arc { through: [hw - r + r*c, -hd + r - r*c], to: [hw - r, -hd] },
            Segment::Line { to: [-hw + r, -hd] },
            Segment::Arc { through: [-hw + r - r*c, -hd + r - r*c], to: [-hw, -hd + r] },
            Segment::Line { to: [-hw, hd - r] },
            Segment::Arc { through: [-hw + r - r*c, hd - r + r*c], to: [-hw + r, hd] },
        ],
    }
}

fn main() {
    let mut ex = MeshEngine::new();
    let mut tr = MeshEngine::mesh_only();

    // Check non-manifold for slot, rounded_rect, plate_fillet, closed_stadium
    let slot = Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [60.,30.] }, stadium_outline(20., 4.)] },
        plane: Plane::Xz, height: 20., both: false,
    };
    for s in [2., 4., 5.] {
        let m = tr.build(&Solid::Chamfer { solid: Box::new(slot.clone()), size: s, edges: vec![[0., 20., -4.]] }).unwrap();
        println!("slot_cutout_R4 s={s}: vol={:.4} nm={}", m.volume, non_manifold(&m));
    }

    let rrect = Solid::Extrude {
        profile: Profile { outlines: vec![rounded_rect_outline(40., 30., 4.)] },
        plane: Plane::Xz, height: 20., both: false,
    };
    for s in [2., 4., 5.] {
        let m = tr.build(&Solid::Chamfer { solid: Box::new(rrect.clone()), size: s, edges: vec![[0., 20., -15.]] }).unwrap();
        println!("rounded_rect_R4 s={s}: vol={:.4} nm={}", m.volume, non_manifold(&m));
    }

    let plate = Solid::Fillet {
        solid: Box::new(Solid::Placed { solid: Box::new(Solid::Box { size: [40.,16.,30.] }), position: [0.,8.,0.], rotation: [0.,0.,0.] }),
        radius: 4., edges: vec![[20.,8.,-15.],[20.,8.,15.],[-20.,8.,15.],[-20.,8.,-15.]],
    };
    for s in [2., 4., 5.] {
        let m = tr.build(&Solid::Chamfer { solid: Box::new(plate.clone()), size: s, edges: vec![[0., 16., -15.]] }).unwrap();
        println!("plate_fillet_R4 s={s}: vol={:.4} nm={}", m.volume, non_manifold(&m));
    }

    let stad = Solid::Extrude {
        profile: Profile { outlines: vec![stadium_outline(20., 5.)] },
        plane: Plane::Xz, height: 20., both: false,
    };
    for s in [2., 5., 6.] {
        let m = tr.build(&Solid::Chamfer { solid: Box::new(stad.clone()), size: s, edges: vec![[0., 20., -5.]] }).unwrap();
        println!("closed_stadium_R5 s={s}: vol={:.4} nm={}", m.volume, non_manifold(&m));
    }

    // Now test a split-vertex tangent chain: Box [0,20]^3 with a diagonal/V-boss on top touching (10,20,20) at a single vertex!
    // Triangle boss on y in [20, 25]: vertices in XZ (u=+X, v=-Z): (10, -20), (14, -14), (6, -14) -> touches edge y=20,z=20 at x=10!
    let tri_boss = Solid::Placed {
        solid: Box::new(Solid::Extrude {
            profile: Profile {
                outlines: vec![Outline::Path {
                    start: [10., -20.],
                    segments: vec![Segment::Line { to: [14., -14.] }, Segment::Line { to: [6., -14.] }],
                }],
            },
            plane: Plane::Xz, height: 5., both: false,
        }),
        position: [0., 20., 0.],
        rotation: [0., 0., 0.],
    };
    let cube = Solid::Placed { solid: Box::new(Solid::Box { size: [20.,20.,20.] }), position: [10.,10.,10.], rotation: [0.,0.,0.] };
    let split_stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(cube), tools: vec![tri_boss] };
    let ch_split = Solid::Chamfer { solid: Box::new(split_stock.clone()), size: 2.0, edges: vec![[5., 20., 20.]] };
    let m_s_ex = ex.build(&ch_split);
    let m_s_tr = tr.build(&ch_split);
    let ms = tr.build(&split_stock).unwrap();
    let mut tm = makepad_csg_mesh::TriMesh::new();
    for p in &ms.positions { tm.add_vertex(makepad_csg_math::dvec3(p[0] as f64, p[1] as f64, p[2] as f64)); }
    for t in ms.indices.chunks_exact(3) { tm.add_triangle(t[0], t[1], t[2]); }
    println!("split_vertex feature_edges along y=20,z=20:");
    for (ci, c) in cad::feature_edges(&tm, 30.0).iter().enumerate() {
        if c.points.iter().all(|p| (p.y - 20.).abs() < 0.01 && (p.z - 20.).abs() < 0.01) {
            println!("  chain #{ci}: len={:.3} ({:.1},{:.1},{:.1})..({:.1},{:.1},{:.1})",
                c.length(), c.points[0].x, c.points[0].y, c.points[0].z,
                c.points.last().unwrap().x, c.points.last().unwrap().y, c.points.last().unwrap().z);
        }
    }
    println!("split_vertex chamfer s=2 (pick x=5): exact={:?}", m_s_ex.map(|m| (m.exact, m.volume, m.approximation_reason().map(str::to_owned))));
    println!("split_vertex chamfer s=2 (pick x=5): mesh={:?}", m_s_tr.map(|m| (m.volume, non_manifold(&m))));
}
