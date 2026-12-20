use solid_engine::{Engine, MeshEngine, Solid};
use makepad_csg_cad as cad;
use std::collections::HashMap;

fn inspect_mesh_details(label: &str, m: &solid_engine::Mesh) {
    // Check edge manifoldness, signed volume of connected components, and where vertices are
    let mut edge_cnt: HashMap<([i64;3],[i64;3]), i32> = HashMap::new();
    let key = |p: [f64;3]| [(p[0]*1e5).round() as i64, (p[1]*1e5).round() as i64, (p[2]*1e5).round() as i64];
    let mut tris_info = Vec::new();
    for (fi, [a,b,c]) in m.face_triangles() {
        let ka = key(a); let kb = key(b); let kc = key(c);
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            if u == v { continue; }
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *edge_cnt.entry(k).or_insert(0) += s;
        }
        tris_info.push((fi, a, b, c));
    }
    let non_zero = edge_cnt.values().filter(|&&v| v != 0).count();
    // Check triangles whose vertices lie inside x < 19.999 and x > 0.001, y > 0.001, z < 19.999
    let mut inner_tris = Vec::new();
    for &(fi, a, b, c) in &tris_info {
        let inside = [a,b,c].iter().any(|p| p[0] > 0.01 && p[0] < 19.99 && p[1] > 0.01 && p[1] < 19.99 && p[2] > 0.01 && p[2] < 19.99);
        if inside {
            // Check if NOT on fillet cylinder (y-2)^2+(z-18)^2=4
            let on_fil = [a,b,c].iter().all(|p| ((p[1]-2.).hypot(p[2]-18.) - 2.).abs() < 0.05);
            if !on_fil {
                inner_tris.push((fi, a, b, c));
            }
        }
    }
    // Check total volume contributed by each face_id (signed volume wrt (10,10,10))
    let mut face_vols = vec![0.0f64; m.face_info.len()];
    let mut face_tcnt = vec![0usize; m.face_info.len()];
    let mut face_boxes = vec![([f64::INFINITY;3], [f64::NEG_INFINITY;3]); m.face_info.len()];
    for &(fi, a, b, c) in &tris_info {
        let o = [10., 10., 10.];
        let a0 = [a[0]-o[0], a[1]-o[1], a[2]-o[2]];
        let b0 = [b[0]-o[0], b[1]-o[1], b[2]-o[2]];
        let c0 = [c[0]-o[0], c[1]-o[1], c[2]-o[2]];
        let ab = [b0[0]-a0[0], b0[1]-a0[1], b0[2]-a0[2]];
        let ac = [c0[0]-a0[0], c0[1]-a0[1], c0[2]-a0[2]];
        let n = [ab[1]*ac[2]-ab[2]*ac[1], ab[2]*ac[0]-ab[0]*ac[2], ab[0]*ac[1]-ab[1]*ac[0]];
        let v = (a0[0]*n[0]+a0[1]*n[1]+a0[2]*n[2]) / 6.0;
        face_vols[fi as usize] += v;
        face_tcnt[fi as usize] += 1;
        for p in [a,b,c] {
            for k in 0..3 {
                face_boxes[fi as usize].0[k] = face_boxes[fi as usize].0[k].min(p[k]);
                face_boxes[fi as usize].1[k] = face_boxes[fi as usize].1[k].max(p[k]);
            }
        }
    }
    println!("=== {label}: vol={:.6} tris={} non_manifold_edges={} inner_non_fillet_tris={} ===",
        m.volume, tris_info.len(), non_zero, inner_tris.len());
    for (fi, info) in m.face_info.iter().enumerate() {
        let (lo, hi) = face_boxes[fi];
        println!("  f#{fi:2}: tris={:3} area={:8.4} sv={:10.4} norm={:?} bb=({:.2},{:.2},{:.2})..({:.2},{:.2},{:.2})",
            face_tcnt[fi], info.area, face_vols[fi], info.normal, lo[0],lo[1],lo[2], hi[0],hi[1],hi[2]);
    }
    for (k, &(fi, a, b, c)) in inner_tris.iter().take(10).enumerate() {
        println!("  inner[{k}] f#{fi}: ({:.3},{:.3},{:.3}) ({:.3},{:.3},{:.3}) ({:.3},{:.3},{:.3})",
            a[0],a[1],a[2], b[0],b[1],b[2], c[0],c[1],c[2]);
    }
}

fn main() {
    let mut eng = MeshEngine::mesh_only();
    let cube = Solid::Placed {
        solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
        position: [10., 10., 10.],
        rotation: [0., 0., 0.],
    };
    let fil2 = Solid::Fillet { solid: Box::new(cube.clone()), radius: 2.0, edges: vec![[10., 0., 20.]] };
    let ch2 = Solid::Chamfer { solid: Box::new(fil2.clone()), size: 2.0, edges: vec![[20., 10., 20.]] };
    let m2 = eng.build(&ch2).unwrap();
    inspect_mesh_details("cube_fillet_R2 s=2", &m2);

    // Also inspect edge_tool(s=2) vs edge_tool(s=1) self-intersection!
    let ms = eng.build(&fil2).unwrap();
    let mut tm = makepad_csg_mesh::TriMesh::new();
    for p in &ms.positions { tm.add_vertex(makepad_csg_math::dvec3(p[0] as f64, p[1] as f64, p[2] as f64)); }
    for t in ms.indices.chunks_exact(3) { tm.add_triangle(t[0], t[1], t[2]); }
    let chains = cad::feature_edges(&tm, 30.0);
    let c0 = chains.iter().find(|c| c.length() > 30.0 && c.points[0].x > 19.9).unwrap();
    for s in [1.0, 2.0, 3.0] {
        let (tool, _) = cad::edge_tool(c0, cad::EdgeOp::Chamfer(s), &cad::Tolerance::default()).unwrap();
        // Check inverted triangles along the arc (z > 15, y < 5)
        let mut neg_x_norm = 0;
        let mut min_arc_r = f64::INFINITY;
        let mut max_arc_r = 0.0f64;
        // Count how many vertices have y > 2.0 and z < 18.0 (past the center of curvature (2, 18)!)
        let mut past_center = 0;
        for p in &tool.vertices {
            if p.x < 19.99 && p.y > 2.001 && p.z < 17.999 && p.y < 10.0 && p.z > 10.0 {
                past_center += 1;
            }
            if p.y < 2.0 && p.z > 18.0 {
                let rad = (p.y - 2.0).hypot(p.z - 18.0);
                min_arc_r = min_arc_r.min(rad);
                max_arc_r = max_arc_r.max(rad);
            }
        }
        for i in 0..tool.triangles.len() {
            let n = tool.triangle_normal(i);
            let (a, b, c) = tool.triangle_vertices(i);
            let mid = (a + b + c) / 3.0;
            if mid.x < 19.9 && mid.y < 4.0 && mid.z > 16.0 && n.x > 0.1 {
                neg_x_norm += 1;
            }
        }
        println!("edge_tool R=2 s={s}: tris={} verts={} past_curvature_center_verts={} flipped_inward_tris={}",
            tool.triangles.len(), tool.vertices.len(), past_center, neg_x_norm);
    }

    // Also inspect cube_fillet_R5 s=5 vs s=6
    let fil5 = Solid::Fillet { solid: Box::new(cube), radius: 5.0, edges: vec![[10., 0., 20.]] };
    for s in [5.0, 6.0] {
        let ch = Solid::Chamfer { solid: Box::new(fil5.clone()), size: s, edges: vec![[20., 10., 20.]] };
        let m = eng.build(&ch).unwrap();
        inspect_mesh_details(&format!("cube_fillet_R5 s={s}"), &m);
    }
}
