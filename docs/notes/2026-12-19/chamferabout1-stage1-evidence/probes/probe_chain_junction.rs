use solid_engine::{BoolMode, Engine, Mesh, MeshEngine, Solid};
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

fn main() {
    let mut ex = MeshEngine::new();
    let mut tr = MeshEngine::mesh_only();

    // 1. Check non-manifold on cube_fillet_R2 s=1, 2, 3 and R5 s=2, 5, 6
    for (r, sizes) in [(1.0, vec![0.5, 1.0, 1.5]), (2.0, vec![1.0, 2.0, 3.0]), (3.0, vec![1.5, 3.0, 4.0]), (5.0, vec![2.0, 5.0, 6.0])] {
        let cube = Solid::Placed { solid: Box::new(Solid::Box { size: [20.,20.,20.] }), position: [10.,10.,10.], rotation: [0.,0.,0.] };
        let fil = Solid::Fillet { solid: Box::new(cube), radius: r, edges: vec![[10.,0.,20.]] };
        for s in sizes {
            let ch = Solid::Chamfer { solid: Box::new(fil.clone()), size: s, edges: vec![[20.,10.,20.]] };
            let m = tr.build(&ch).unwrap();
            println!("cube_fillet_R{r} s={s}: vol={:.4} non_manifold={}", m.volume, non_manifold(&m));
        }
    }

    // 2. Test T-junction: a 20x20x20 cube with a 10x10x10 boss or cut that puts a third sharp edge at the tangent vertex (20, 2, 20)!
    // E.g. Box [0,20]^3, Fillet R=2 on (10,0,20). Add a box [20,30]x[2,20]x[0,20]? No, that changes x=20.
    // Instead: cut a shallow step on the z=20 face for x in [0,20], y in [2,20], z in [19,20]?
    // Better: Union cube [0,20]^3 with a flange on y in [2,20], z in [20,25], x in [0,10]? No, that doesn't touch (20,2,20).
    // What puts a third sharp edge AT the tangent vertex (20, 2, 20)?
    // Put a horizontal step on the x=20 face at y=2! E.g. box [0,20]x[0,20]x[0,20] + box [20,25]x[0,2]x[0,18] -> no, leaves (20,2,20) alone.
    // Wait: Union two boxes to make an L-block, fillet an edge, or put a box [0,20]x[2,20]x[0,20] union [0,20]x[0,2]x[0,20] -> coplanar merged!
    // What about a 45-degree chamfer or angled cut meeting (20, 2, 20), or a cylinder/step meeting at (20, 2, 20)?
    // Even simpler: Box [0,20]^3, Fillet R=2 on (10,0,20), then Union a vertical rib [10,20]x[2,20]x[20,25] -> wait, that has a sharp edge at y=2, z=20 from x=10 to x=20, meeting the tangent junction (20, 2, 20)!
    let cube = Solid::Placed { solid: Box::new(Solid::Box { size: [20.,20.,20.] }), position: [10.,10.,10.], rotation: [0.,0.,0.] };
    let fil2 = Solid::Fillet { solid: Box::new(cube), radius: 2.0, edges: vec![[10.,0.,20.]] };
    // A thin pad on the x=20 face? No, on the z=20 face: x in [0,20], y in [10,20], z in [20,25] -> creates a sharp edge (20, 10, 20) along x=[0,20] at y=10, z=20!
    // Wait: at (20, 10, 20) the straight vertical edge x=20, z=20 has a T-junction with the horizontal edge y=10, z=20!
    let pad = Solid::Placed { solid: Box::new(Solid::Box { size: [20., 10., 5.] }), position: [10., 15., 22.5], rotation: [0.,0.,0.] };
    let t_stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(fil2), tools: vec![pad] };
    let m_t_ex = ex.build(&t_stock).unwrap();
    let m_t_tr = tr.build(&t_stock).unwrap();
    println!("T-junction stock: ex.exact={} ex.edges={} tr.edges={}", m_t_ex.exact, m_t_ex.edge_info.len(), m_t_tr.edge_info.len());
    // Inspect edge chains on m_t_tr around x=20, z=20, y=6 (below y=10)
    let mut tm = makepad_csg_mesh::TriMesh::new();
    for p in &m_t_tr.positions { tm.add_vertex(makepad_csg_math::dvec3(p[0] as f64, p[1] as f64, p[2] as f64)); }
    for t in m_t_tr.indices.chunks_exact(3) { tm.add_triangle(t[0], t[1], t[2]); }
    for (ci, c) in cad::feature_edges(&tm, 30.0).iter().enumerate() {
        if c.points.iter().any(|p| p.x > 19.9 && p.z > 19.9 && p.y > 2.5 && p.y < 9.5) {
            println!("  tr chain #{ci}: shape={:?} len={:.4} first={:?} last={:?}", c.shape, c.length(), c.points.first(), c.points.last());
        }
    }
    // Now chamfer at (20, 6, 20) with Size 1
    let ch_t = Solid::Chamfer { solid: Box::new(t_stock), size: 1.0, edges: vec![[20., 6., 20.]] };
    println!("T-junction chamfer s=1: exact={:?}", ex.build(&ch_t).map(|m| (m.exact, m.volume, m.approximation_reason().map(str::to_owned))));
    println!("T-junction chamfer s=1: mesh={:?}", tr.build(&ch_t).map(|m| (m.volume, non_manifold(&m))));
}
