use solid_engine::{
    BoolMode, Bounded, Mesh, MeshEngine, Outline, Plane, Profile, Segment, Solid,
};
use solid_model::{CombineMode, Document, Shape, ShapeKind};
use std::collections::BTreeMap;
use std::time::Duration;

const FINAL: Duration = Duration::from_secs(120);

fn fmt_bounded(b: Bounded) -> String {
    let step = solid_engine::shown_step(b.error);
    let written = match b.readable(None) {
        Some(v) => format!("{v:.6}"),
        None => "UNREADABLE".into(),
    };
    format!(
        "val={:.6} err={:.6} step={} written={}",
        b.value, b.error, step, written
    )
}

fn describe_build(label: &str, res: Result<std::sync::Arc<Mesh>, solid_engine::BuildError>) -> Option<std::sync::Arc<Mesh>> {
    match res {
        Ok(m) => {
            let sv = m.shown_volume(0.);
            let sa = m.shown_area(0.);
            println!(
                "{label} | OK | exact={} | reason={:?} | raw_V={:.6} | raw_A={:.6} | shown_V=({}) | shown_A=({}) | runs={:?}",
                m.exact,
                m.approximation_reason(),
                m.volume,
                m.area,
                fmt_bounded(sv),
                fmt_bounded(sa),
                m.finish_runs
            );
            Some(m)
        }
        Err(e) => {
            println!("{label} | ERR | msg={:?}", e.message);
            None
        }
    }
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn inspect_region(label: &str, m: &Mesh, center: [f64; 3], radius: f64) {
    println!("  --- {label}: faces within {radius} mm of ({:.1}, {:.1}, {:.1}) ---", center[0], center[1], center[2]);
    // Track per face_id: total tris, local tris, local area, local bbox
    let mut per_face: BTreeMap<u32, (usize, usize, f64, [f64; 3], [f64; 3])> = BTreeMap::new();
    // Also group local triangles by rounded normal + plane d
    let mut clusters: BTreeMap<(i32, i32, i32, i32), (usize, f64, [f64; 3], [f64; 3], [f64; 3])> = BTreeMap::new();

    for (ti, tri) in m.indices.chunks_exact(3).enumerate() {
        let p: [[f64; 3]; 3] = [tri[0], tri[1], tri[2]].map(|i| m.positions[i as usize].map(f64::from));
        let c = [
            (p[0][0] + p[1][0] + p[2][0]) / 3.,
            (p[0][1] + p[1][1] + p[2][1]) / 3.,
            (p[0][2] + p[1][2] + p[2][2]) / 3.,
        ];
        let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
        let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
        let cr = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let len = (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
        let area = 0.5 * len;
        let fid = m.face_of[ti];

        let near = dist3(c, center) <= radius
            || dist3(p[0], center) <= radius
            || dist3(p[1], center) <= radius
            || dist3(p[2], center) <= radius;

        let entry = per_face.entry(fid).or_insert((
            0,
            0,
            0.,
            [f64::INFINITY; 3],
            [f64::NEG_INFINITY; 3],
        ));
        entry.0 += 1;
        if near {
            entry.1 += 1;
            entry.2 += area;
            for v in p {
                for k in 0..3 {
                    entry.3[k] = entry.3[k].min(v[k]);
                    entry.4[k] = entry.4[k].max(v[k]);
                }
            }
            if len > 1e-12 {
                let n = [cr[0] / len, cr[1] / len, cr[2] / len];
                let d = n[0] * c[0] + n[1] * c[1] + n[2] * c[2];
                let key = (
                    (n[0] * 100.).round() as i32,
                    (n[1] * 100.).round() as i32,
                    (n[2] * 100.).round() as i32,
                    (d * 10.).round() as i32,
                );
                let cl = clusters.entry(key).or_insert((
                    0,
                    0.,
                    [f64::INFINITY; 3],
                    [f64::NEG_INFINITY; 3],
                    [0.; 3],
                ));
                cl.0 += 1;
                cl.1 += area;
                for v in p {
                    for k in 0..3 {
                        cl.2[k] = cl.2[k].min(v[k]);
                        cl.3[k] = cl.3[k].max(v[k]);
                    }
                }
                for k in 0..3 {
                    cl.4[k] += n[k] * area;
                }
            }
        }
    }

    for (fid, (tot, loc, loc_area, lo, hi)) in per_face {
        if loc == 0 {
            continue;
        }
        let fi = &m.face_info[fid as usize];
        println!(
            "    face[{fid:2}] normal={:?} full_area={:.4} local_area={:.4} tris={loc}/{tot} local_bbox=[({:.3},{:.3},{:.3})..({:.3},{:.3},{:.3})]",
            fi.normal.map(|n| [
                (n[0] * 1000.).round() / 1000.,
                (n[1] * 1000.).round() / 1000.,
                (n[2] * 1000.).round() / 1000.,
            ]),
            fi.area,
            loc_area,
            lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
        );
    }
    println!("  --- {label}: triangle normal clusters within {radius} mm ---");
    for ((_nx, _ny, _nz, dk), (cnt, area, lo, hi, nsum)) in clusters {
        if area < 1e-4 {
            continue;
        }
        let nlen = (nsum[0] * nsum[0] + nsum[1] * nsum[1] + nsum[2] * nsum[2]).sqrt().max(1e-12);
        let n = [nsum[0] / nlen, nsum[1] / nlen, nsum[2] / nlen];
        println!(
            "    n=({:+.3},{:+.3},{:+.3}) d≈{:.1} tris={cnt:3} area={area:.4} bbox=[({:.3},{:.3},{:.3})..({:.3},{:.3},{:.3})]",
            n[0], n[1], n[2], dk as f64 / 10., lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
        );
    }
}

fn inspect_undercut(label: &str, m: &Mesh) {
    // Check triangles whose centroid lies inside the cylinder's foot (x^2 + (z-10)^2 < 10^2) and y < 5 - 1e-3 (or y in [2.9, 5.001])
    let mut undercut_tris = 0usize;
    let mut undercut_area = 0.0f64;
    let mut x_lo = f64::INFINITY;
    let mut x_hi = f64::NEG_INFINITY;
    let mut y_lo = f64::INFINITY;
    let mut y_hi = f64::NEG_INFINITY;
    let mut z_lo = f64::INFINITY;
    let mut z_hi = f64::NEG_INFINITY;
    let mut foot_cap_tris = 0usize;
    let mut foot_cap_area = 0.0f64;
    let mut cyl_wall_below5 = 0usize;
    let mut max_bevel_x = f64::NEG_INFINITY;
    let mut min_bevel_x = f64::INFINITY;

    for tri in m.indices.chunks_exact(3) {
        let p: [[f64; 3]; 3] = [tri[0], tri[1], tri[2]].map(|i| m.positions[i as usize].map(f64::from));
        let c = [
            (p[0][0] + p[1][0] + p[2][0]) / 3.,
            (p[0][1] + p[1][1] + p[2][1]) / 3.,
            (p[0][2] + p[1][2] + p[2][2]) / 3.,
        ];
        let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
        let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
        let cr = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let len = (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
        let area = 0.5 * len;
        let n = if len > 1e-12 { [cr[0] / len, cr[1] / len, cr[2] / len] } else { [0.; 3] };

        let r2 = c[0] * c[0] + (c[2] - 10.).powi(2);
        // Any downward-facing triangle on y=5 inside cylinder foot? That's the overhanging cylinder bottom!
        if (c[1] - 5.0).abs() < 1e-3 && n[1] < -0.9 && r2 < 100.0 + 1e-2 {
            foot_cap_tris += 1;
            foot_cap_area += area;
        }
        // Any bevel/fillet triangle (n.y > 0.05 && n.z > 0.05) near the cut
        if n[1] > 0.05 && n[2] > 0.05 && c[1] > 2.5 && c[2] > 17.5 {
            for v in p {
                max_bevel_x = max_bevel_x.max(v[0]);
                min_bevel_x = min_bevel_x.min(v[0]);
            }
            if r2 < 100.0 - 1e-2 {
                undercut_tris += 1;
                undercut_area += area;
                for v in p {
                    x_lo = x_lo.min(v[0]);
                    x_hi = x_hi.max(v[0]);
                    y_lo = y_lo.min(v[1]);
                    y_hi = y_hi.max(v[1]);
                    z_lo = z_lo.min(v[2]);
                    z_hi = z_hi.max(v[2]);
                }
            }
        }
        if c[1] < 4.99 && c[1] > 2.5 && (r2.sqrt() - 10.0).abs() < 0.15 {
            cyl_wall_below5 += 1;
        }
    }
    println!(
        "  --- {label}: undercut check --- bevel_x=[{min_bevel_x:.4}..{max_bevel_x:.4}] undercut_tris={undercut_tris} area={undercut_area:.4} bbox=[({x_lo:.3},{y_lo:.3},{z_lo:.3})..({x_hi:.3},{y_hi:.3},{z_hi:.3})] overhang_foot_tris(n.y<-0.9,y=5)={foot_cap_tris} area={foot_cap_area:.4} cyl_wall_below5={cyl_wall_below5}"
    );
}

#[test]
fn probe_1b_branch_part() {
    let branch_json = include_str!("../../../app/src/finish/reach_parts/branch.solid");
    let doc = Document::from_json(branch_json).unwrap();
    let stock_solid = doc.tagged_solid_of(3).unwrap();

    println!("=== 1b: STOCK (Union 1) ===");
    let stock_exact = describe_build("stock_normal", MeshEngine::new().build_within(&stock_solid, FINAL)).unwrap();
    let stock_tri = describe_build("stock_mesh_only", MeshEngine::mesh_only().build_within(&stock_solid, FINAL)).unwrap();
    let exact_stock_v = 24000.0 + 1000.0 * std::f64::consts::PI;
    let facet_loss = exact_stock_v - stock_tri.volume;
    println!(
        "Hand exact stock V = {exact_stock_v:.6}; stock_exact.V = {:.6}; stock_tri.V = {:.6}; facet_loss = {facet_loss:.6}",
        stock_exact.volume, stock_tri.volume
    );
    let f_half_rem = (1.0 - std::f64::consts::FRAC_PI_4) * 4.0 * 30.0;
    let c_half_rem = 0.5 * 1.0 * 30.0;
    println!(
        "Half-edge straight cut hand V (exact stock): Fillet2={:.6} (rem={f_half_rem:.6}), Chamfer1={:.6} (rem={c_half_rem:.6})",
        exact_stock_v - f_half_rem, exact_stock_v - c_half_rem
    );
    println!(
        "Half-edge straight cut hand V (tri stock):   Fillet2={:.6}, Chamfer1={:.6}",
        stock_tri.volume - f_half_rem, stock_tri.volume - c_half_rem
    );
    println!(
        "Full-60mm straight cut hand V (tri stock):   Fillet2={:.6}, Chamfer1={:.6}",
        stock_tri.volume - 2.0 * f_half_rem, stock_tri.volume - 2.0 * c_half_rem
    );

    println!("\n=== 1b: FILLET 2 mm at (-15, 5, 20) ===");
    let mut doc_f = Document::from_json(branch_json).unwrap();
    let fid = doc_f.fillet(3, 2.0, vec![[-15.0, 5.0, 20.0]]).unwrap();
    let f_solid = doc_f.tagged_solid_of(fid).unwrap();
    let f_norm = describe_build("fillet2_normal", MeshEngine::new().build_within(&f_solid, FINAL));
    let f_mesh = describe_build("fillet2_mesh_only", MeshEngine::mesh_only().build_within(&f_solid, FINAL));
    if let Some(m) = f_norm.as_ref() {
        println!(
            "  fillet2_normal diff vs (exact_stock - half) = {:+.6}; vs (tri_stock - half) = {:+.6}; raw_removed_from_tri_stock = {:.6}",
            m.volume - (exact_stock_v - f_half_rem),
            m.volume - (stock_tri.volume - f_half_rem),
            stock_tri.volume - m.volume
        );
        inspect_region("fillet2_normal", m, [0., 5., 20.], 3.0);
        inspect_region("fillet2_normal", m, [-3., 5., 19.], 3.0);
        inspect_undercut("fillet2_normal", m);
    }
    if let Some(m) = f_mesh.as_ref() {
        println!(
            "  fillet2_mesh_only diff vs (tri_stock - half) = {:+.6}; raw_removed_from_tri_stock = {:.6}",
            m.volume - (stock_tri.volume - f_half_rem),
            stock_tri.volume - m.volume
        );
    }

    println!("\n=== 1b: CHAMFER 1 mm at (-15, 5, 20) ===");
    let mut doc_c = Document::from_json(branch_json).unwrap();
    let cid = doc_c.chamfer(3, 1.0, vec![[-15.0, 5.0, 20.0]]).unwrap();
    let c_solid = doc_c.tagged_solid_of(cid).unwrap();
    let c_norm = describe_build("chamfer1_normal", MeshEngine::new().build_within(&c_solid, FINAL));
    let c_mesh = describe_build("chamfer1_mesh_only", MeshEngine::mesh_only().build_within(&c_solid, FINAL));
    if let Some(m) = c_norm.as_ref() {
        println!(
            "  chamfer1_normal diff vs (exact_stock - half) = {:+.6}; vs (tri_stock - half) = {:+.6}; raw_removed_from_tri_stock = {:.6}",
            m.volume - (exact_stock_v - c_half_rem),
            m.volume - (stock_tri.volume - c_half_rem),
            stock_tri.volume - m.volume
        );
        inspect_region("chamfer1_normal", m, [0., 5., 20.], 3.0);
        inspect_region("chamfer1_normal", m, [-3., 5., 19.], 3.0);
        inspect_undercut("chamfer1_normal", m);
    }
    if let Some(m) = c_mesh.as_ref() {
        println!(
            "  chamfer1_mesh_only diff vs (tri_stock - half) = {:+.6}; raw_removed_from_tri_stock = {:.6}",
            m.volume - (stock_tri.volume - c_half_rem),
            stock_tri.volume - m.volume
        );
    }
}

fn try_candidate(name: &str, stock: Solid, pick: [f64; 3], size: f64, round: bool) {
    let sm = match MeshEngine::new().build_within(&stock, FINAL) {
        Ok(m) => m,
        Err(e) => {
            println!("1d | {name:34} | STOCK_ERR: {}", e.message);
            return;
        }
    };
    let edge_idx = sm.edge_at(pick);
    let run_edges = edge_idx.map(|e| sm.tangent_run(&[e as usize])).unwrap_or_default();
    let run_len: f64 = run_edges.iter().map(|&e| sm.edge_info[e].length).sum();

    let finish = if round {
        Solid::Fillet { solid: stock.into(), radius: size, edges: vec![pick] }
    } else {
        Solid::Chamfer { solid: stock.into(), size, edges: vec![pick] }
    };
    match MeshEngine::new().build_within(&finish, FINAL) {
        Ok(m) => {
            let status = if m.exact { "EXACT" } else { "TRIANGLES" };
            let sv = m.shown_volume(0.);
            println!(
                "1d | {name:34} | stock_exact={} | pre_run=({} edges, {:.3} mm) | {status:9} | runs={:?} | V={:.3} (±{:.3}) | reason={:?}",
                sm.exact, run_edges.len(), run_len, m.finish_runs, sv.value, sv.error, m.approximation_reason()
            );
        }
        Err(e) => {
            println!(
                "1d | {name:34} | stock_exact={} | pre_run=({} edges, {:.3} mm) | REFUSED   | msg={:?}",
                sm.exact, run_edges.len(), run_len, e.message
            );
        }
    }
}

#[test]
fn probe_1d_n340_search() {
    println!("=== 1d: Searching for exact-refused + triangle-built parts ===");

    // 1. 4-point flared trapezoid (1 edge, true corners)
    let trap = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-0.25, 0.],
                segments: vec![
                    Segment::Line { to: [0.25, 0.] },
                    Segment::Line { to: [10.25, 10.] },
                    Segment::Line { to: [-10.25, 10.] },
                    Segment::Line { to: [-0.25, 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 3.,
        both: false,
    };
    try_candidate("1a_trap4_C2", trap.clone(), [0., 0., 3.], 2., false);
    try_candidate("1b_trap4_F2", trap.clone(), [0., 0., 3.], 2., true);

    // 2. Box with R1 vertical fillet on front-right edge -> 3-edge tangent run on top, then F2 / C2
    let box_vfillet_r1 = Solid::Fillet {
        solid: Solid::Box { size: [40., 10., 40.] }.into(),
        radius: 1.0,
        edges: vec![[20., 0., 20.]],
    };
    try_candidate("2a_box_vR1_top_F2", box_vfillet_r1.clone(), [0., 5., 20.], 2.0, true);
    try_candidate("2b_box_vR1_top_C2", box_vfillet_r1.clone(), [0., 5., 20.], 2.0, false);
    try_candidate("2c_box_vR1_top_F3", box_vfillet_r1.clone(), [0., 5., 20.], 3.0, true);
    try_candidate("2d_box_vR1_top_C3", box_vfillet_r1.clone(), [0., 5., 20.], 3.0, false);

    // 3. Box with R1 vertical fillets on ALL 4 vertical edges -> 8-edge closed tangent loop on top, then F2 / C2 / F3 / C3
    let box_4v_r1 = Solid::Fillet {
        solid: Solid::Box { size: [40., 10., 40.] }.into(),
        radius: 1.0,
        edges: vec![[20., 0., 20.], [-20., 0., 20.], [20., 0., -20.], [-20., 0., -20.]],
    };
    try_candidate("3a_box_4vR1_top_F2", box_4v_r1.clone(), [0., 5., 20.], 2.0, true);
    try_candidate("3b_box_4vR1_top_C2", box_4v_r1.clone(), [0., 5., 20.], 2.0, false);
    try_candidate("3c_box_4vR1_top_F3", box_4v_r1.clone(), [0., 5., 20.], 3.0, true);
    try_candidate("3d_box_4vR1_top_C3", box_4v_r1.clone(), [0., 5., 20.], 3.0, false);

    // 4. Slot/stadium with R3 semicircles (4-edge tangent loop), height 10, F2.5 / F3.5 / C3.5
    let slot_r3 = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-20., -3.],
                segments: vec![
                    Segment::Line { to: [20., -3.] },
                    Segment::Arc { through: [23., 0.], to: [20., 3.] },
                    Segment::Line { to: [-20., 3.] },
                    Segment::Arc { through: [-23., 0.], to: [-20., -3.] },
                ],
            }],
        },
        plane: Plane::Xz,
        height: 10.,
        both: false,
    };
    try_candidate("4a_slot_r3_F2.5", slot_r3.clone(), [0., 10., 3.], 2.5, true);
    try_candidate("4b_slot_r3_F3.5", slot_r3.clone(), [0., 10., 3.], 3.5, true);
    try_candidate("4c_slot_r3_C2.5", slot_r3.clone(), [0., 10., 3.], 2.5, false);
    try_candidate("4d_slot_r3_C3.5", slot_r3.clone(), [0., 10., 3.], 3.5, false);

    // 5. Lug (a-step1.solid.unchecked, 7-edge tangent run) with F3 / C3 / F4 / C4 (larger than its R2 vertical fillet!)
    let lug_doc = Document::from_json(include_str!("../../../docs/notes/2026-12-13/by-hand-15-parts/a-step1.solid.unchecked")).unwrap();
    let lug_stock = lug_doc.tagged_solid_of(4).unwrap();
    try_candidate("5a_lug_F2.5", lug_stock.clone(), [20., 4., 0.], 2.5, true);
    try_candidate("5b_lug_C2.5", lug_stock.clone(), [20., 4., 0.], 2.5, false);
    try_candidate("5c_lug_F3", lug_stock.clone(), [20., 4., 0.], 3.0, true);
    try_candidate("5d_lug_C3", lug_stock.clone(), [20., 4., 0.], 3.0, false);

    // 6. Flared corner + tangent R2 arc on the other corner (open 2-edge tangent run ending at true corners!)
    // Outline in XY: (-1,0) -> (1,0) -> arc R2 tangent to y=0 at (1,0) going to (3,2) -> (3,20) -> (-11,20) -> (-11,10) -> (-1,0)
    let flared_arc = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [-1., 0.],
                segments: vec![
                    Segment::Line { to: [1., 0.] },
                    Segment::Arc {
                        through: [1. + 2f64.sqrt(), 2. - 2f64.sqrt()],
                        to: [3., 2.],
                    },
                    Segment::Line { to: [3., 20.] },
                    Segment::Line { to: [-11., 20.] },
                    Segment::Line { to: [-11., 10.] },
                    Segment::Line { to: [-1., 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 10.,
        both: false,
    };
    try_candidate("6a_flared_arcR2_F2.5", flared_arc.clone(), [0., 0., 10.], 2.5, true);
    try_candidate("6b_flared_arcR2_C2.5", flared_arc.clone(), [0., 0., 10.], 2.5, false);
    try_candidate("6c_flared_arcR2_F3", flared_arc.clone(), [0., 0., 10.], 3.0, true);
    try_candidate("6d_flared_arcR2_C3", flared_arc.clone(), [0., 0., 10.], 3.0, false);

    // 7. Box + flush step block (true corner at concave step, 1 edge)
    let box_step = Solid::Boolean {
        mode: BoolMode::Union,
        a: Solid::Box { size: [60., 10., 40.] }.into(),
        tools: vec![Solid::Placed {
            solid: Solid::Box { size: [20., 10., 20.] }.into(),
            position: [20., 10., 10.],
            rotation: [0.; 3],
        }],
    };
    try_candidate("7a_box_step_F2", box_step.clone(), [-15., 5., 20.], 2.0, true);
    try_candidate("7b_box_step_C1", box_step.clone(), [-15., 5., 20.], 1.0, false);
    try_candidate("7c_box_step_F4", box_step.clone(), [-15., 5., 20.], 4.0, true);
    try_candidate("7d_box_step_C4", box_step.clone(), [-15., 5., 20.], 4.0, false);

    // 8. Cylinder cut flat (from chamfer_flare)
    let cyl_flat = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Solid::Cylinder { radius: 20., top_radius: 20., height: 40. }.into(),
        tools: vec![Solid::Placed {
            solid: Solid::Box { size: [40., 60., 60.] }.into(),
            position: [10., 0., 0.],
            rotation: [0.; 3],
        }],
    };
    try_candidate("8a_cyl_flat_x-10_C4", cyl_flat.clone(), [-10., 0., (400f64 - 100.).sqrt()], 4.0, false);
    try_candidate("8b_cyl_flat_x-10_F4", cyl_flat.clone(), [-10., 0., (400f64 - 100.).sqrt()], 4.0, true);

    // 9. Box + Cylinder clear by 5 mm, 2 mm, 1 mm
    for (label, cz) in [("9a_cyl_clear5", 5.0), ("9b_cyl_clear2", 8.0), ("9c_cyl_clear1", 9.0)] {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 60., height: 10., depth: 40. });
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: 10., height: 10. });
        d.set_position(c, [0., 10., cz]);
        let u = d.combine(CombineMode::Union, &[b, c]).unwrap();
        let s = d.tagged_solid_of(u).unwrap();
        try_candidate(&format!("{label}_F2"), s.clone(), [-15., 5., 20.], 2.0, true);
        try_candidate(&format!("{label}_C1"), s.clone(), [-15., 5., 20.], 1.0, false);
    }

    // 10. Two tangent arcs + straight (S-curve / rounded L with small inner R1.5 fillet) -> 4-edge tangent run, pick straight with F2 / C2
    let l_shape = Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [0., 0.],
                segments: vec![
                    Segment::Line { to: [30., 0.] },
                    Segment::Line { to: [30., 10.] },
                    Segment::Line { to: [12., 10.] },
                    Segment::Arc {
                        through: [12. - 2f64.sqrt(), 12. - 2f64.sqrt()],
                        to: [10., 12.],
                    },
                    Segment::Line { to: [10., 30.] },
                    Segment::Line { to: [0., 30.] },
                    Segment::Line { to: [0., 0.] },
                ],
            }],
        },
        plane: Plane::Xy,
        height: 10.,
        both: false,
    };
    try_candidate("10a_L_innerR2_F2.5", l_shape.clone(), [20., 10., 10.], 2.5, true);
    try_candidate("10b_L_innerR2_C2.5", l_shape.clone(), [20., 10., 10.], 2.5, false);
    try_candidate("10c_L_innerR2_F3", l_shape.clone(), [20., 10., 10.], 3.0, true);
    try_candidate("10d_L_innerR2_C3", l_shape.clone(), [20., 10., 10.], 3.0, false);

    // 11. Rounded plate from reach_parts/plate-r8.solid with F9 / C9 (larger than R8 corners!) and F4 / C4 on thin h=4
    let plate_r8 = Document::from_json(include_str!("../../../app/src/finish/reach_parts/plate-r8.solid")).unwrap();
    let plate_stock = plate_r8.tagged_solid_of(2).unwrap();
    try_candidate("11a_plate_r8_F5", plate_stock.clone(), [0., 8., 20.], 5.0, true);
    try_candidate("11b_plate_r8_C5", plate_stock.clone(), [0., 8., 20.], 5.0, false);
    try_candidate("11c_plate_r8_F7", plate_stock.clone(), [0., 8., 20.], 7.0, true);
    try_candidate("11d_plate_r8_C7", plate_stock.clone(), [0., 8., 20.], 7.0, false);
}
