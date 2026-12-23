// Review DF probe for Item 7:
// - BASE saves 11 .solid documents (Lofts whose joining changes + Fillet/Chamfer/Hole/Shell + companion 10x10x10 Box).
// - TRIAL opens all 11 saved .solid documents, checks finish location, volume vs hand, refusal truth, and companion Box.
// - TRIAL also tests the merge junction: Chamfer on Loft joined anew with exact stock AND from triangles.
use solid_engine::{
    rounded_within, shown_step, Engine, FacePick, Mesh, MeshEngine, Outline, Plane,
    Profile, ProfileSection, Segment, SketchFrame, Solid, P2, P3,
};
use solid_model::Document;
use std::io::Write;
use std::time::Duration;

fn rot(p: P2, deg: f64) -> P2 {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

fn rect(w: f64, h: f64, deg: f64) -> Vec<P2> {
    [[-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2.], [-w / 2., h / 2.]]
        .iter()
        .map(|&p| rot(p, deg))
        .collect()
}

fn add_loft(doc: &mut Document, secs: &[(f64, Vec<P2>)]) -> solid_model::ItemId {
    let mut ids = Vec::new();
    for (z, pts) in secs {
        let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., *z], [0.; 3]).unwrap();
        let outline = Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        };
        doc.try_sketch_add(sk, outline).unwrap();
        ids.push(sk);
    }
    doc.loft(&ids).unwrap()
}

fn add_companion_box(doc: &mut Document) -> solid_model::ItemId {
    let sk = doc.add_sketch_placed(Plane::Xy, [100., 0., 0.], [0.; 3]).unwrap();
    doc.try_sketch_add(sk, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
    doc.extrude(sk, 10.).unwrap()
}

// Find an edge point on `mesh` that leaves `corner` (in z=0) going upward (z > 0.5).
fn pick_edge_from_corner(mesh: &Mesh, corner: P3) -> P3 {
    let mut best: Option<(f64, P3)> = None;
    for seg in &mesh.edges {
        let a = seg[0].map(f64::from);
        let b = seg[1].map(f64::from);
        let da = ((a[0] - corner[0]).powi(2) + (a[1] - corner[1]).powi(2) + (a[2] - corner[2]).powi(2)).sqrt();
        let db = ((b[0] - corner[0]).powi(2) + (b[1] - corner[1]).powi(2) + (b[2] - corner[2]).powi(2)).sqrt();
        let (p0, p1, d) = if da < db { (a, b, da) } else { (b, a, db) };
        if d < 1e-3 && (p1[2] - p0[2]).abs() > 0.5 {
            let mid = [0, 1, 2].map(|k| 0.5 * (p0[k] + p1[k]));
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, mid));
            }
        }
    }
    best.expect("no upward edge from corner on mesh").1
}

// Find a crease edge on BASE's sq20 mesh that does NOT touch any bottom corner of 30x30 square.
fn pick_non_corner_crease(mesh: &Mesh) -> P3 {
    let corners = [[-15., -15., 0.], [15., -15., 0.], [15., 15., 0.], [-15., 15., 0.]];
    let top_corners: Vec<P3> = rect(30., 30., 20.).into_iter().map(|p| [p[0], p[1], 25.]).collect();
    let near_any = |p: P3| {
        corners.iter().chain(&top_corners).any(|c| {
            ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt() < 0.5
        })
    };
    for seg in &mesh.edges {
        let a = seg[0].map(f64::from);
        let b = seg[1].map(f64::from);
        if (b[2] - a[2]).abs() > 0.5 && !near_any(a) && !near_any(b) {
            // Check it's in the interior of z
            let mid = [0, 1, 2].map(|k| 0.5 * (a[k] + b[k]));
            if mid[2] > 1.0 && mid[2] < 24.0 {
                return mid;
            }
        }
    }
    // Fallback: pick midpoint between (15, 0, 0) and top seam (BASE's seam crease)
    [15., 0., 12.5]
}

fn dist_to_line(p: P3, a: P3, b: P3) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let t = (ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / (ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2]);
    let d = [ap[0] - t * ab[0], ap[1] - t * ab[1], ap[2] - t * ab[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

fn changed_middle(bare: &Mesh, finished: &Mesh) -> Option<P3> {
    let key = |p: [f32; 3]| p.map(|x| (f64::from(x) * 1e3).round() as i64);
    let old: std::collections::HashSet<[i64; 3]> = bare.positions.iter().copied().map(key).collect();
    let new: Vec<P3> = finished
        .positions
        .iter()
        .filter(|p| !old.contains(&key(**p)))
        .map(|p| p.map(f64::from))
        .collect();
    if new.is_empty() {
        return None;
    }
    let n = new.len() as f64;
    Some([0, 1, 2].map(|k| new.iter().map(|p| p[k]).sum::<f64>() / n))
}

#[test]
fn df_item7_save_on_base() {
    let dir = std::env::var("DF_DOC_DIR").expect("DF_DOC_DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let mut log = std::fs::File::create(format!("{dir}/base_saved.tsv")).unwrap();
    writeln!(log, "doc\tpick\tbase_route\tbase_vol\tbase_vw\tbase_vs\tbase_err").unwrap();
    let mut engine = MeshEngine::new();

    let sq20_secs = vec![(0., rect(30., 30., 0.)), (25., rect(30., 30., 20.))];
    let rect15_secs = vec![(0., rect(40., 20., 0.)), (25., rect(20., 20., 15.))];
    let rect3_secs = vec![
        (0., rect(40., 20., 0.)),
        (12.5, rect(30., 20., 0.)),
        (25., rect(20., 20., 0.)),
    ];
    let broken_secs = vec![
        (0., vec![[-20., -10.], [0., -10.], [20., -10.], [20., 10.], [-20., 10.]]),
        (25., rect(20., 20., 0.)),
    ];

    // Build bare meshes on BASE to grab real BASE edge picks!
    let build_bare = |engine: &mut MeshEngine, secs: &[(f64, Vec<P2>)]| {
        let mut d = Document::new();
        let l = add_loft(&mut d, secs);
        engine.build_within(&d.tagged_solid_of(l).unwrap(), Duration::from_secs(120)).unwrap()
    };
    let m_sq20 = build_bare(&mut engine, &sq20_secs);
    let m_rect15 = build_bare(&mut engine, &rect15_secs);
    let m_rect3 = build_bare(&mut engine, &rect3_secs);
    let m_broken = build_bare(&mut engine, &broken_secs);

    let p_sq20_edge = pick_edge_from_corner(&m_sq20, [15., 15., 0.]);
    let p_sq20_crease = pick_non_corner_crease(&m_sq20);
    let p_rect15_edge = pick_edge_from_corner(&m_rect15, [20., 10., 0.]);
    let p_rect3_edge = pick_edge_from_corner(&m_rect3, [20., 10., 0.]);
    let p_broken_edge = pick_edge_from_corner(&m_broken, [20., 10., 0.]);

    let mut save_case = |name: &str, doc: Document, target: solid_model::ItemId, pick_desc: String| {
        let json = doc.to_json();
        std::fs::write(format!("{dir}/{name}.solid"), &json).unwrap();
        let solid = doc.tagged_solid_of(target).unwrap();
        match engine.build_within(&solid, Duration::from_secs(120)) {
            Ok(m) => {
                let sv = m.shown_volume(0.);
                let vw = rounded_within(sv.value, sv.error);
                let vs = shown_step(sv.error);
                let route = if m.exact { "exact" } else { "about" };
                writeln!(log, "{name}\t{pick_desc}\t{route}\t{:.6}\t{:.6}\t{:.6}\t", m.volume, vw, vs).unwrap();
            }
            Err(e) => {
                writeln!(log, "{name}\t{pick_desc}\tERR\t0\t0\t0\t{}", e.message.replace('\t', " ")).unwrap();
            }
        }
    };

    // 1. sq20_fillet
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &sq20_secs);
        let f = d.fillet(l, 0.5, vec![p_sq20_edge]).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("01_sq20_fillet", d, f, format!("{p_sq20_edge:?}"));
    }
    // 2. sq20_chamfer
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &sq20_secs);
        let c = d.chamfer(l, 0.5, vec![p_sq20_edge]).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("02_sq20_chamfer", d, c, format!("{p_sq20_edge:?}"));
    }
    // 3. sq20_hole_top
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &sq20_secs);
        let h = d.hole(l, 4.0, Some(8.0), FacePick { point: [0., 0., 25.], normal: [0., 0., 1.] }).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("03_sq20_hole_top", d, h, "top(0,0,25)".into());
    }
    // 4. sq20_shell_top
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &sq20_secs);
        let s = d.shell(l, 1.0, Some(FacePick { point: [0., 0., 25.], normal: [0., 0., 1.] })).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("04_sq20_shell_top", d, s, "top(0,0,25)".into());
    }
    // 5. rect15_fillet
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &rect15_secs);
        let f = d.fillet(l, 0.5, vec![p_rect15_edge]).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("05_rect15_fillet", d, f, format!("{p_rect15_edge:?}"));
    }
    // 6. rect15_chamfer
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &rect15_secs);
        let c = d.chamfer(l, 0.5, vec![p_rect15_edge]).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("06_rect15_chamfer", d, c, format!("{p_rect15_edge:?}"));
    }
    // 7. rect15_hole_top
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &rect15_secs);
        let h = d.hole(l, 3.0, Some(6.0), FacePick { point: [0., 0., 25.], normal: [0., 0., 1.] }).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("07_rect15_hole_top", d, h, "top(0,0,25)".into());
    }
    // 8. rect15_shell_top
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &rect15_secs);
        let s = d.shell(l, 1.0, Some(FacePick { point: [0., 0., 25.], normal: [0., 0., 1.] })).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("08_rect15_shell_top", d, s, "top(0,0,25)".into());
    }
    // 9. rect3_fillet
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &rect3_secs);
        let f = d.fillet(l, 0.5, vec![p_rect3_edge]).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("09_rect3_fillet", d, f, format!("{p_rect3_edge:?}"));
    }
    // 10. broken_chamfer (has extra point on bottom edge -> NO exact stock on base; saved on old edge!)
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &broken_secs);
        let c = d.chamfer(l, 0.5, vec![p_broken_edge]).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("10_broken_chamfer", d, c, format!("{p_broken_edge:?}"));
    }
    // 11. sq20_non_corner_crease (should refuse cleanly, not land elsewhere!)
    {
        let mut d = Document::new();
        let l = add_loft(&mut d, &sq20_secs);
        let c = d.chamfer(l, 0.5, vec![p_sq20_crease]).unwrap();
        let _b = add_companion_box(&mut d);
        save_case("11_sq20_crease_chamfer", d, c, format!("{p_sq20_crease:?}"));
    }
}

#[test]
fn df_item7_open_on_trial() {
    let dir = std::env::var("DF_DOC_DIR").expect("DF_DOC_DIR");
    let mut log = std::fs::File::create(format!("{dir}/trial_opened.tsv")).unwrap();
    writeln!(log, "doc\troute\tvol\tsv_val\tsv_err\tvw\tvs\tdist_to_target\tbox_vol\treason_or_err").unwrap();
    let mut engine = MeshEngine::new();

    // Expected corner-to-corner edge lines for edge-based finishes
    let sq20_top = rect(30., 30., 20.);
    let rect15_top = rect(20., 20., 15.);
    let targets: Vec<(&str, Option<[P3; 2]>)> = vec![
        ("01_sq20_fillet", Some([[15., 15., 0.], [sq20_top[2][0], sq20_top[2][1], 25.]])),
        ("02_sq20_chamfer", Some([[15., 15., 0.], [sq20_top[2][0], sq20_top[2][1], 25.]])),
        ("03_sq20_hole_top", None),
        ("04_sq20_shell_top", None),
        ("05_rect15_fillet", Some([[20., 10., 0.], [rect15_top[2][0], rect15_top[2][1], 25.]])),
        ("06_rect15_chamfer", Some([[20., 10., 0.], [rect15_top[2][0], rect15_top[2][1], 25.]])),
        ("07_rect15_hole_top", None),
        ("08_rect15_shell_top", None),
        ("09_rect3_fillet", Some([[20., 10., 0.], [15., 10., 12.5]])),
        ("10_broken_chamfer", Some([[20., 10., 0.], [10., 10., 25.]])),
        ("11_sq20_crease_chamfer", Some([[15., 15., 0.], [sq20_top[2][0], sq20_top[2][1], 25.]])),
    ];

    for (name, target_edge) in targets {
        let json = std::fs::read_to_string(format!("{dir}/{name}.solid")).unwrap();
        let doc = Document::from_json(&json).unwrap();
        // Roots: root 0 is the finished loft, root 1 is the companion 10x10x10 Box!
        let roots = doc.roots();
        assert_eq!(roots.len(), 2, "{name}: expected 2 roots");
        let finish_id = roots[0].id;
        let box_id = roots[1].id;
        let box_mesh = engine.build_within(&doc.tagged_solid_of(box_id).unwrap(), Duration::from_secs(120)).unwrap();

        // Also find the parent loft id (first Loft item) to compute changed_middle
        let loft_id = doc.items().iter().find(|it| matches!(it.kind, solid_model::Kind::Loft { .. })).unwrap().id;
        let bare = engine.build_within(&doc.tagged_solid_of(loft_id).unwrap(), Duration::from_secs(120)).unwrap();

        match engine.build_within(&doc.tagged_solid_of(finish_id).unwrap(), Duration::from_secs(120)) {
            Err(e) => {
                writeln!(log, "{name}\tERR\t0\t0\t0\t0\t0\t-\t{:.6}\t{}", box_mesh.volume, e.message.replace('\t', " ").replace('\n', " ")).unwrap();
            }
            Ok(m) => {
                let sv = m.shown_volume(0.);
                let vw = rounded_within(sv.value, sv.error);
                let vs = shown_step(sv.error);
                let route = if m.exact { "exact" } else { "about" };
                let dist = match (target_edge, changed_middle(&bare, &m)) {
                    (Some([a, b]), Some(mid)) => format!("{:.6}", dist_to_line(mid, a, b)),
                    (None, Some(mid)) => format!("mid=({:.2},{:.2},{:.2})", mid[0], mid[1], mid[2]),
                    _ => "no_change".into(),
                };
                let reason = m.approximation_reason().map(|s| s.replace('\t', " ").replace('\n', " ")).unwrap_or_default();
                writeln!(
                    log,
                    "{name}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{dist}\t{:.6}\t{reason}",
                    m.volume, sv.value, sv.error, vw, vs, box_mesh.volume
                )
                .unwrap();
            }
        }
    }

    // Also test the merge junction (mesh_engine.rs:1096-1104):
    // Chamfer on an edge of a Loft joined anew:
    // (a) with exact stock (40x20 -> 20x20 over 25, corner edge (20,10,0)->(10,10,25), fresh pick & saved-old pick!)
    // (b) from triangles (same solid via MeshEngine::mesh_only(), AND 3-section 40x20->30x20->20x20, AND broken, AND 40x20->20x20 turned 15 deg)
    let mut jlog = std::fs::File::create(format!("{dir}/trial_junction.tsv")).unwrap();
    writeln!(jlog, "case\tmode\thand\troute\tvol\tsv_val\tsv_err\tvw\tvs\treason_or_err").unwrap();
    let sec = |z: f64, pts: &[P2]| ProfileSection {
        frame: SketchFrame { plane: Plane::Xy, position: [0., 0., z], rotation: [0.; 3] },
        profile: Profile { outlines: vec![Outline::Path { start: pts[0], segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect() }] },
    };
    let loft_exact = Solid::Loft { sections: vec![sec(0., &rect(40., 20., 0.)), sec(25., &rect(20., 20., 0.))] };
    let hand_ch = 15000. - 0.125 * 725.0_f64.sqrt();
    // Fresh pick on the exact edge (15, 10, 12.5)
    let ch_exact_fresh = Solid::Chamfer { solid: Box::new(loft_exact.clone()), size: 0.5, edges: vec![[15., 10., 12.5]] };
    // Saved-old pick on BASE's old edge of 40x20->20x20 (if saved from triangles/preview on BASE!)
    // On BASE's old joining, corner (20,10,0) is at fraction (10+20)/120 = 0.25? No: start right of centroid is (20,0), perimeter 120:
    // (20,0)->(20,10) is 10/120 = 1/12. On top 20x20 (perim 80), 1/12 of 80 = 6.6667 -> (10, 6.6667, 25)!
    // So midpoint at z=12.5 on BASE's old joining edge from (20,10,0) is (15, 8.333333, 12.5)!
    let ch_exact_oldpick = Solid::Chamfer { solid: Box::new(loft_exact.clone()), size: 0.5, edges: vec![[15., 8.333333333333, 12.5]] };
    let loft_3sec = Solid::Loft { sections: vec![sec(0., &rect(40., 20., 0.)), sec(12.5, &rect(30., 20., 0.)), sec(25., &rect(20., 20., 0.))] };
    let ch_3sec_fresh = Solid::Chamfer { solid: Box::new(loft_3sec.clone()), size: 0.5, edges: vec![[17.5, 10., 6.25]] };
    let ch_3sec_oldpick = Solid::Chamfer { solid: Box::new(loft_3sec.clone()), size: 0.5, edges: vec![[19.72222137451172, 9.907407760620117, 0.6944444179534912]] };

    for (name, solid, hand) in [
        ("exact_stock_fresh_pick", ch_exact_fresh, hand_ch),
        ("exact_stock_old_pick", ch_exact_oldpick, hand_ch),
        ("tri_3sec_fresh_pick", ch_3sec_fresh, hand_ch),
        ("tri_3sec_old_pick", ch_3sec_oldpick, hand_ch),
    ] {
        for (mode, res) in [
            ("build_within", engine.build_within(&solid, Duration::from_secs(120))),
            ("mesh_only", MeshEngine::mesh_only().build(&solid)),
        ] {
            match res {
                Err(e) => writeln!(jlog, "{name}\t{mode}\t{hand:.6}\tERR\t0\t0\t0\t0\t0\t{}", e.message.replace('\t', " ").replace('\n', " ")).unwrap(),
                Ok(m) => {
                    let sv = m.shown_volume(0.);
                    let vw = rounded_within(sv.value, sv.error);
                    let vs = shown_step(sv.error);
                    let route = if m.exact { "exact" } else { "about" };
                    let reason = m.approximation_reason().map(|s| s.replace('\t', " ").replace('\n', " ")).unwrap_or_default();
                    writeln!(jlog, "{name}\t{mode}\t{hand:.6}\t{route}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{reason}", m.volume, sv.value, sv.error, vw, vs).unwrap();
                }
            }
        }
    }
}
