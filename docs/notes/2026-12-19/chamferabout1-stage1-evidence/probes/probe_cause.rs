use solid_engine::{BoolMode, Engine, MeshEngine, Solid, P3};
use makepad_csg_cad as cad;
use std::collections::HashMap;

fn non_manifold(m: &solid_engine::Mesh) -> usize {
    let mut edge_cnt: HashMap<([i64;3],[i64;3]), i32> = HashMap::new();
    let key = |p: P3| [(p[0]*1e5).round() as i64, (p[1]*1e5).round() as i64, (p[2]*1e5).round() as i64];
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
    let mut tr = MeshEngine::mesh_only();

    // === PROBE A: Cause of Fault 1 (cube_fillet_R2 s=1 vs s=2) ===
    println!("=== CAUSE PROBE 1: TANGENT CHAIN (cube_fillet_R2) ===");
    let cube = Solid::Placed { solid: Box::new(Solid::Box { size: [20.,20.,20.] }), position: [10.,10.,10.], rotation: [0.,0.,0.] };
    let fil2 = Solid::Fillet { solid: Box::new(cube), radius: 2.0, edges: vec![[10.,0.,20.]] };
    let stock_m = tr.build(&fil2).unwrap();
    let mut tm = makepad_csg_mesh::TriMesh::new();
    for p in &stock_m.positions { tm.add_vertex(makepad_csg_math::dvec3(p[0] as f64, p[1] as f64, p[2] as f64)); }
    for t in stock_m.indices.chunks_exact(3) { tm.add_triangle(t[0], t[1], t[2]); }
    let chains = cad::feature_edges(&tm, 30.0);
    let c0 = chains.iter().find(|c| c.length() > 30.0 && c.points[0].x > 19.9).unwrap();
    println!("  stock vol={:.6}, feature_edges count={}, tangent chain shape={:?}, pts={}, len={:.4}, first=({:.1},{:.1},{:.1}), last=({:.1},{:.1},{:.1})",
        stock_m.volume, chains.len(), c0.shape, c0.points.len(), c0.length(),
        c0.points[0].x, c0.points[0].y, c0.points[0].z,
        c0.points.last().unwrap().x, c0.points.last().unwrap().y, c0.points.last().unwrap().z);
    for s in [1.0, 2.0, 3.0] {
        let ch = Solid::Chamfer { solid: Box::new(fil2.clone()), size: s, edges: vec![[20.,10.,20.]] };
        let m = tr.build(&ch).unwrap();
        let x20_area: f64 = m.face_info.iter().filter(|f| f.normal.is_some_and(|n| n[0] > 0.99)).map(|f| f.area).sum();
        let x0_area: f64 = m.face_info.iter().filter(|f| f.normal.is_some_and(|n| n[0] < -0.99)).map(|f| f.area).sum();
        let corner_d = m.face_triangles().flat_map(|(_, t)| t)
            .map(|p| ((p[0]-20.).powi(2)+(p[1]-20.).powi(2)+(p[2]-20.).powi(2)).sqrt())
            .fold(f64::INFINITY, f64::min);
        println!("  s={s}: raw_vol={:.6} delta={:.6} nm_edges={} corner(20,20,20)_dist={:.6} x20_area={:.4} x0_area={:.4} area_diff={:.4}",
            m.volume, stock_m.volume - m.volume, non_manifold(&m), corner_d, x20_area, x0_area, x0_area - x20_area);
    }

    // === PROBE B: Cause of Fault 2 (cyl_h5_s8 rail measurement + planar face classification) ===
    println!("\n=== CAUSE PROBE 2: CURVED FACE DOUBT (cyl_h5_s8) ===");
    let cyl = Solid::Cylinder { radius: 20., top_radius: 20., height: 40. };
    let cut = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(cyl),
        tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [40., 60., 60.] }), position: [25., 0., 0.], rotation: [0.,0.,0.] }],
    };
    let r = (400.0_f64 - 25.0).sqrt();
    let ch = Solid::Chamfer { solid: Box::new(cut.clone()), size: 8.0, edges: vec![[5., 0., r]] };
    let m = tr.build(&ch).unwrap();
    let sv = m.shown_volume(0.);
    println!("  cyl_h5_s8: raw={:.6} corr={:.6} added={:.6} err={:.6} faces={}",
        m.volume, sv.value, sv.value - m.volume, sv.error, m.face_info.len());
    // Find the bevel face (normal with nx > 0.1 and nz > 0.1) and inspect its rail endpoints at y=0
    for (fi, info) in m.face_info.iter().enumerate() {
        println!("    face #{fi}: area={:.4} normal={:?}", info.area, info.normal);
    }
    // Collect vertices of the bevel face (normal has nx > 0.1 and nz > 0.1, ny ~ 0)
    let bevel_fi = m.face_info.iter().position(|f| f.normal.is_some_and(|n| n[0] > 0.1 && n[2] > 0.1 && n[1].abs() < 0.01)).unwrap();
    let mut min_x = f64::INFINITY;
    let mut cyl_pt = [0.0; 3];
    let mut flat_pt = [0.0; 3];
    let mut min_z_at_x5 = f64::INFINITY;
    for (fi, tri) in m.face_triangles() {
        if fi as usize != bevel_fi { continue; }
        for p in tri {
            if (p[0] - 5.0).abs() < 1e-4 && p[2] < min_z_at_x5 {
                min_z_at_x5 = p[2];
                flat_pt = p;
            }
            if p[0] < min_x {
                min_x = p[0];
                cyl_pt = p;
            }
        }
    }
    let flat_rail = r - flat_pt[2];
    let ang0 = r.atan2(5.0);
    let ang1 = cyl_pt[2].atan2(cyl_pt[0]);
    let cyl_arc_rail = 20.0 * (ang1 - ang0).abs();
    let cyl_chord_rail = ((cyl_pt[0] - 5.0).powi(2) + (cyl_pt[2] - r).powi(2)).sqrt();
    let cyl_pt_rad = cyl_pt[0].hypot(cyl_pt[2]);
    println!("  bevel face #{bevel_fi} is planar={}", m.face_info[bevel_fi].normal.is_some());
    println!("  flat rail pt=({:.6},{:.6}), distance along x=5 face = {:.6} mm (requested 8.000000)", flat_pt[0], flat_pt[2], flat_rail);
    println!("  cyl  rail pt=({:.6},{:.6}, r={:.6}), arc_len = {:.6} mm, chord = {:.6} mm (requested 8.000000, shortfall = {:.6} mm)",
        cyl_pt[0], cyl_pt[2], cyl_pt_rad, cyl_arc_rail, cyl_chord_rail, 8.0 - cyl_arc_rail);

    // Also measure what straight_tool's f2*d point was!
    let mut tm_cyl = makepad_csg_mesh::TriMesh::new();
    let mc = tr.build(&cut).unwrap();
    for p in &mc.positions { tm_cyl.add_vertex(makepad_csg_math::dvec3(p[0] as f64, p[1] as f64, p[2] as f64)); }
    for t in mc.indices.chunks_exact(3) { tm_cyl.add_triangle(t[0], t[1], t[2]); }
    let c_cyl = cad::feature_edges(&tm_cyl, 30.0).into_iter()
        .find(|c| c.points.iter().all(|p| (p.x - 5.0).abs() < 0.01 && p.z > 15.0)).unwrap();
    let axis = (*c_cyl.points.last().unwrap() - c_cyl.points[0]).normalize();
    let u = c_cyl.n1.cross(axis).normalize();
    let f2 = axis.cross(c_cyl.n2).normalize();
    let p0 = c_cyl.points[0];
    let pt_u = p0 + u * 8.0;
    let pt_f2 = p0 + f2 * 8.0;
    println!("  straight_tool: shape={:?} n1=({:.4},{:.4},{:.4}) n2=({:.4},{:.4},{:.4})",
        c_cyl.shape, c_cyl.n1.x, c_cyl.n1.y, c_cyl.n1.z, c_cyl.n2.x, c_cyl.n2.y, c_cyl.n2.z);
    println!("  straight_tool rail1 (u*8)  = ({:.4},{:.4}), r={:.4}", pt_u.x, pt_u.z, pt_u.x.hypot(pt_u.z));
    println!("  straight_tool rail2 (f2*8) = ({:.4},{:.4}), r={:.4} (OUTSIDE cylinder R=20 by {:.4} mm!)",
        pt_f2.x, pt_f2.z, pt_f2.x.hypot(pt_f2.z), pt_f2.x.hypot(pt_f2.z) - 20.0);
}
