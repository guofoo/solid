use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, Segment, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, PatternKind, PlaneFace, PlaneSupport,
    ReferencePlane,
};
use std::fs;
use std::path::Path;
use std::sync::Arc;

const UP: P3 = [0., 0., 1.];

fn build_all(doc: &Document, root: ItemId) -> Result<(Arc<Mesh>, Vec<(ItemId, String)>), String> {
    let h = doc
        .build_history(root, &mut MeshEngine::new(), &|| false)
        .ok_or_else(|| "history: none".to_string())?;
    let mut faults: Vec<(ItemId, String)> = h
        .rows
        .iter()
        .filter_map(|(&id, r)| r.reason().map(|s| (id, s.to_string())))
        .collect();
    faults.sort_by_key(|(id, _)| *id);
    let m = h
        .rows
        .get(&root)
        .and_then(|r| r.mesh.clone())
        .ok_or_else(|| {
            let fs: Vec<_> = faults.iter().map(|(i, s)| format!("{i}: {s}")).collect();
            format!("NO-MESH [{}]", fs.join(" | "))
        })?;
    Ok((m, faults))
}

fn mesh_ok(doc: &Document, root: ItemId) -> Arc<Mesh> {
    let (m, faults) = build_all(doc, root).expect("build failed");
    assert!(faults.is_empty(), "unexpected faults: {faults:?}");
    assert!(m.exact, "expected exact mesh");
    m
}

fn measure_doc(doc: &Document, base: Option<ItemId>, root: ItemId) -> String {
    let h = match doc.build_history(root, &mut MeshEngine::new(), &|| false) {
        Some(h) => h,
        None => return "HISTORY_NONE".into(),
    };
    let mut faults: Vec<(ItemId, String)> = h
        .rows
        .iter()
        .filter_map(|(&id, r)| r.reason().map(|s| (id, s.to_string())))
        .collect();
    faults.sort_by_key(|(id, _)| *id);
    let fault_str = faults
        .iter()
        .map(|(i, s)| format!("{i}: {s}"))
        .collect::<Vec<_>>()
        .join(" || ");
    let after = match h.rows.get(&root).and_then(|r| r.mesh.as_ref()) {
        Some(m) => m,
        None => return format!("NO_MESH\tfaults={fault_str}"),
    };
    let (bv, bc) = match base {
        Some(b) => match h.rows.get(&b).and_then(|r| r.mesh.as_ref()) {
            Some(m) => (m.volume, m.centre),
            None => return format!("BASE_NO_MESH\tfaults={fault_str}"),
        },
        None => (0., [0.; 3]),
    };
    let dv = after.volume - bv;
    if dv.abs() < 1e-9 {
        return format!(
            "vol={:.6}\tdv=0.000000\tat=NONE\texact={}\tfaults={fault_str}",
            after.volume, after.exact
        );
    }
    let at: P3 = [0, 1, 2].map(|i| (after.volume * after.centre[i] - bv * bc[i]) / dv);
    format!(
        "vol={:.6}\tdv={:.6}\tat=({:.6},{:.6},{:.6})\texact={}\tfaults={fault_str}",
        after.volume, dv, at[0], at[1], at[2], after.exact
    )
}

fn place_flat_hole(d: &mut Document, body: ItemId, at: P3, normal: P3, kind: &str, off: [f64; 2]) -> Result<ItemId, String> {
    let (m, faults) = build_all(d, body)?;
    if !faults.is_empty() { return Err(format!("seed faults: {faults:?}")); }
    if !m.exact { return Err("seed mesh not exact".into()); }
    let fi = m.face_at(at, normal).ok_or_else(|| format!("face_at({at:?},{normal:?}) None"))? as usize;
    let fname = m.face_name(fi).ok_or("face_name None")?;
    let (hit, mut name) = m.anchored_hole_entry(fname, FacePick { point: at, normal }).ok_or("anchored_hole_entry None")?;
    let h = d.hole(body, 2., Some(2.), hit).ok_or("hole None")?;
    let id_mat = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    if kind == "centre" {
        let hp = HolePlacement::new(&m, id_mat, hit, Some(&name)).ok_or("HolePlacement None")?;
        let (cp, cn) = hp.centred().map_err(|e| e.message)?;
        d.set_hole_pick(h, cp);
        name = cn;
    } else if kind == "offset" {
        name.set_offset(off);
    }
    d.set_pick_names(h, vec![Some(name)]);
    Ok(h)
}

fn place_radial_hole(d: &mut Document, body: ItemId, pt: P3, normal: P3, upper: bool, from_end: f64) -> Result<ItemId, String> {
    let (m, faults) = build_all(d, body)?;
    if !faults.is_empty() { return Err(format!("seed faults: {faults:?}")); }
    if !m.exact { return Err("seed mesh not exact".into()); }
    let fi = m.face_at(pt, normal).ok_or_else(|| format!("cyl face_at({pt:?}) None"))?;
    let mut pk = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(fi), point: pt, normal })
        .map_err(|e| e.message)?
        .ok_or("cylinder_hole_pick None")?;
    pk.location.upper = upper;
    pk.location.from_end = from_end;
    d.hole_on_cylinder(body, pk, 2.).ok_or("hole_on_cylinder None".into())
}

fn square_on(doc: &mut Document, body: ItemId, p: P3, normal: P3, sx: f64, sy: f64, height: f64, mode: CombineMode) -> ItemId {
    let m = mesh_ok(doc, body);
    let face = m.face_at(p, normal).expect("face_at");
    let (name, grid, plane) = m.sketch_support(face as usize).expect("sketch_support");
    let frame = m.resolve_sketch_plane(&name, &grid, plane).expect("resolve_sketch_plane");
    let (u, v, _) = frame.axes();
    let center = [u, v].map(|a| (0..3).map(|i| a[i] * (p[i] - frame.position[i])).sum());
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, body, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    doc.try_sketch_add(sketch, Outline::Rect { center, size: [sx, sy] }).unwrap();
    doc.extrude_on_body(mode, body, sketch, height).unwrap().0
}

fn run_flat(lines: &mut Vec<String>, label: &str, seed: &Document, body: ItemId, at: P3, normal: P3, off: [f64; 2], edit: &dyn Fn(&mut Document)) {
    for kind in ["centre", "offset"] {
        let mut d = Document::from_json(&seed.to_json()).unwrap();
        match place_flat_hole(&mut d, body, at, normal, kind, off) {
            Ok(h) => {
                let before = measure_doc(&d, Some(body), h);
                edit(&mut d);
                let re = Document::from_json(&d.to_json()).unwrap();
                let after = measure_doc(&re, Some(body), h);
                lines.push(format!("{label}\t{kind}\t{before}\t{after}"));
            }
            Err(e) => {
                lines.push(format!("{label}\t{kind}\tMAKE_ERR:{e}\tN/A"));
            }
        }
    }
}

fn probe_3a(out_path: &Path) {
    let mut lines = vec!["case\tplacement\tbefore\tafter".to_string()];

    // 1. L-shaped outline (thick 6mm legs: x in [-25,-15], y in [-20,-10], cutout x in [-19,-15], y in [-14,-10]; bbox centre (-20,-15) IS inside!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let pts = [[-25., -20.], [-15., -20.], [-15., -14.], [-19., -14.], [-19., -10.], [-25., -10.]];
        let segs: Vec<Segment> = (1..=6).map(|i| Segment::Line { to: pts[i % 6] }).collect();
        d.try_sketch_add(s, Outline::Path { start: pts[0], segments: segs }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        // Copy 2 spans x in [-5, 5], y in [-20, -10]. Join at spacing=10 -> Copy 2 at [-15, -5], bbox centre (-10, -15)
        run_flat(&mut lines, "3a_l_shape_thick", &d, r, [0., -15., 10.], UP, [1., -2.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // 2. L-shaped outline with thin 3mm legs: bbox centre (-20,-15) is OUTSIDE! Offset [-3,-3] -> (-23,-18) IS inside!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let pts = [[-25., -20.], [-15., -20.], [-15., -17.], [-22., -17.], [-22., -10.], [-25., -10.]];
        let segs: Vec<Segment> = (1..=6).map(|i| Segment::Line { to: pts[i % 6] }).collect();
        d.try_sketch_add(s, Outline::Path { start: pts[0], segments: segs }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        // Click inside thin leg on Copy 2 at (-3, -18.5, 10)
        run_flat(&mut lines, "3a_l_shape_thin", &d, r, [-3., -18.5, 10.], UP, [-3., -3.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // 3. Round-cornered square (10x10 with R2 corners, x in [-5,5], y in [-5,5])
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        let q = std::f64::consts::SQRT_2; // 2 * cos(45) = sqrt(2)
        let segs = vec![
            Segment::Line { to: [3., -5.] },
            Segment::Arc { through: [3. + q, -3. - q], to: [5., -3.] },
            Segment::Line { to: [5., 3.] },
            Segment::Arc { through: [3. + q, 3. + q], to: [3., 5.] },
            Segment::Line { to: [-3., 5.] },
            Segment::Arc { through: [-3. - q, 3. + q], to: [-5., 3.] },
            Segment::Line { to: [-5., -3.] },
            Segment::Arc { through: [-3. - q, -3. - q], to: [-3., -5.] },
        ];
        d.try_sketch_add(s, Outline::Path { start: [-3., -5.], segments: segs }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        // Join at spacing=8 (overlap so rounded corners fuse smoothly!)
        run_flat(&mut lines, "3a_round_corner_overlap", &d, r, [20., 0., 10.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }));
        });
    }

    // 4. Outline with a hole in it (two outlines in one sketch: 10x10 rect + r=1.5 circle at (-3, -3))
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [-3., -3.], radius: 1.5 }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        run_flat(&mut lines, "3a_outline_with_hole", &d, r, [20., 0., 10.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // 5. Seed with a Fillet on top edge before pattern
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let f = d.fillet(b, 1., vec![[0., 5., 10.]]).unwrap(); // top +Y edge filleted -> top shrinks to y in [-5, 4], centre y=-0.5!
        let r = d.pattern(f, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        run_flat(&mut lines, "3a_fillet_before_pat", &d, r, [20., -0.5, 10.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // 6. Seed with a Chamfer on top edge before pattern
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let ch = d.chamfer(b, 1., vec![[0., 5., 10.]]).unwrap(); // top shrinks to y in [-5, 4], centre y=-0.5!
        let r = d.pattern(ch, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        run_flat(&mut lines, "3a_chamfer_before_pat", &d, r, [20., -0.5, 10.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // 7. Seed with a Draft before pattern (draft=5 deg -> Solid::DraftedExtrude)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        d.set_extrude_draft(b, 5.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        let (m, _) = build_all(&d, r).unwrap();
        lines.push(format!("3a_draft_before_pat\tinfo\texact={}\tN/A", m.exact));
    }

    // 8. Two features before pattern: boss with a Cut in it (whole_body=true)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let cut = square_on(&mut d, b, [0., 3.5, 10.], UP, 10., 3., 4., CombineMode::Cut); // trims y in [2, 5], top now y in [-5, 2], centre y=-1.5!
        let r = d.pattern(cut, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(false) { assert!(d.set_whole_body(r, true)); }
        run_flat(&mut lines, "3a_boss_with_cut_before", &d, r, [20., -1.5, 10.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // 9. Two features before pattern: boss on a boss (whole_body=true)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let b1 = d.extrude(s, 10.).unwrap();
        let b2 = square_on(&mut d, b1, [0., 0., 10.], UP, 6., 6., 6., CombineMode::Union);
        let r = d.pattern(b2, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        // Spacing=6 fuses upper bosses (6x6) and overlaps lower bosses!
        run_flat(&mut lines, "3a_boss_on_boss", &d, r, [20., 0., 16.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 6., count: 2 }));
        });
    }

    // 10. Revolve (cylindrical 360 deg around Y axis: r=5, y in [0, 10]) -> RadialHole lower & upper AND flat cap
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        // Revolve revolves around sketch Y axis (u=x, v=y): rect x in [0, 5], y in [0, 10]
        d.try_sketch_add(s, Outline::Rect { center: [2.5, 5.], size: [5., 10.] }).unwrap();
        let rev = d.revolve(s, 360.).unwrap();
        let mut d_cap = Document::from_json(&d.to_json()).unwrap();
        let r = d.pattern(rev, PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 2 }).unwrap();
        for (upper, tag) in [(false, "lower"), (true, "upper")] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            match place_radial_hole(&mut dd, r, [5., 25., 0.], [1., 0., 0.], upper, 3.) {
                Ok(h) => {
                    let before = measure_doc(&dd, Some(r), h);
                    assert!(dd.set_pattern(r, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
                    let re = Document::from_json(&dd.to_json()).unwrap();
                    let after = measure_doc(&re, Some(r), h);
                    lines.push(format!("3a_revolve_cyl\tradial_{tag}\t{before}\t{after}"));
                }
                Err(e) => lines.push(format!("3a_revolve_cyl\tradial_{tag}\tMAKE_ERR:{e}\tN/A")),
            }
        }
        // Also Revolve flat top cap (y=10 is top cap with normal +Y)
        let r2 = d_cap.pattern(rev, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        run_flat(&mut lines, "3a_revolve_cap", &d_cap, r2, [20., 10., 0.], [0., 1., 0.], [1., 0.], &|doc| {
            assert!(doc.set_pattern(r2, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }));
        });
    }

    // 11. Loft (rectangular 10x10 at z=0 to 10x10 at z=10, and circular r=5 at z=0 to r=5 at z=10)
    {
        let mut d = Document::new();
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let s2 = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(s2, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let lf = d.loft(&[s1, s2]).unwrap();
        let r = d.pattern(lf, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        run_flat(&mut lines, "3a_loft_rect", &d, r, [20., 0., 10.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }
    {
        let mut d = Document::new();
        let s1 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s1, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let s2 = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(s2, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let lf = d.loft(&[s1, s2]).unwrap();
        let r = d.pattern(lf, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        for (upper, tag) in [(false, "lower"), (true, "upper")] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            match place_radial_hole(&mut dd, r, [5., 0., 25.], [1., 0., 0.], upper, 3.) {
                Ok(h) => {
                    let before = measure_doc(&dd, Some(r), h);
                    assert!(dd.set_pattern(r, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
                    let re = Document::from_json(&dd.to_json()).unwrap();
                    let after = measure_doc(&re, Some(r), h);
                    lines.push(format!("3a_loft_cyl\tradial_{tag}\t{before}\t{after}"));
                }
                Err(e) => lines.push(format!("3a_loft_cyl\tradial_{tag}\tMAKE_ERR:{e}\tN/A")),
            }
        }
    }

    // 12. Seed on a tilted plane (rotated 30 deg about X: normal = (0, -sin30, cos30) = (0, -0.5, 0.866025))
    {
        let mut d = Document::new();
        let tilt = 30.0_f64.to_radians();
        let s = d.add_sketch_placed(Plane::Xy, [0., 0., 0.], [30., 0., 0.]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        let n = [0., -tilt.sin(), tilt.cos()];
        let top_c2 = [20., -10. * tilt.sin(), 10. * tilt.cos()];
        // Hand after spacing=10: Copy 2 top centre is (10, -5, 8.660254), hole depth 2 inward (centroid at depth 1) -> (10, -4.5, 7.794229)!
        run_flat(&mut lines, "3a_tilted_plane", &d, r, top_c2, n, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // 13. Seed on a face of another rotated body (plate rotated 30 deg about Z, boss extruded on its top face, patterned along a face edge!)
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0., 0., 0.], [0., 0., 30.]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [0., 0., 10.], UP, 10., 10., 10., CombineMode::Union);
        let m_b = mesh_ok(&d, b);
        let (ei, dir) = m_b.edge_info.iter().enumerate().find_map(|(idx, e)| {
            if (e.middle[2] - 20.).abs() > 1e-4 { return None; }
            let [p0, p1] = m_b.straight_edge(idx)?;
            let v = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let len = (v[0]*v[0] + v[1]*v[1] + v[2]*v[2]).sqrt();
            (len > 1.).then_some((idx, [v[0]/len, v[1]/len, v[2]/len]))
        }).expect("boss top edge");
        let se = m_b.straight_edge_name(ei).expect("straight_edge_name");
        let r = d.pattern_on_edge(b, 20., 2, se).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let m_r = mesh_ok(&d, r);
        let c2_pos = if m_r.face_at([20. * dir[0], 20. * dir[1], 20.], UP).is_some() {
            [20. * dir[0], 20. * dir[1], 20.]
        } else {
            [-20. * dir[0], -20. * dir[1], 20.]
        };
        run_flat(&mut lines, "3a_face_of_rotated_body", &d, r, c2_pos, UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::LinearEdge { spacing: 10., count: 2 }));
        });
    }

    // 14. *** ADVERSARIAL *** Boss half off the plate's edge via extrude_on_body (z in [0,20], bottom [0,10] swallowed by plate -> -X side face is z in [10,20], centre z=15, uncut z=10!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let s2 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s2, Outline::Rect { center: [50., -15.], size: [10., 10.] }).unwrap();
        let b = d.extrude_on_body(CombineMode::Union, plate, s2, 20.).unwrap().0;
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        // -X side face at x=45 (normal -X): visible z in [10, 20], centre z=15; after spacing 20->10, copy 2 at y in [-10, 0], true centre (45, -5, 15)!
        // Note: uncut z=10 is ON THE EDGE of [10,20], so also test plate height 6 -> visible z in [6,20], centre z=13, uncut z=10 IS INSIDE [6,20]!
        run_flat(&mut lines, "3a_boss_half_off_side_h10", &d, r, [45., 5., 15.], [-1., 0., 0.], [0., 1.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
        });
    }
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 6.).unwrap();
        let s2 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s2, Outline::Rect { center: [50., -15.], size: [10., 10.] }).unwrap();
        let b = d.extrude_on_body(CombineMode::Union, plate, s2, 20.).unwrap().0;
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        // -X side face at x=45: visible z in [6, 20], true centre z=13.0! Uncut midpoint is z=10.0 (3.0 mm off, INSIDE [6, 20]!)
        run_flat(&mut lines, "3a_boss_half_off_side_h6", &d, r, [45., 5., 13.], [-1., 0., 0.], [0., 1.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
        });
    }

    // 15. *** ADVERSARIAL *** Taller wall on stock swallows left 4mm of boss (visible top is 6x10, x in [-21,-15], TRUE centre x=-18.0; uncut outline midpoint is x=-20.0!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        // Taller wall covering x in [-50, -21], y in [-50, 50], z in [10, 30]
        let wall = square_on(&mut d, plate, [-35.5, 0., 10.], UP, 29., 100., 20., CombineMode::Union);
        // Boss Extrude x in [-25, -15], y in [-20, -10], z in [10, 20] -> left 4mm [-25,-21] swallowed by wall!
        let s3 = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(s3, Outline::Rect { center: [-20., -15.], size: [10., 10.] }).unwrap();
        let b = d.extrude_on_body(CombineMode::Union, wall, s3, 10.).unwrap().0;
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        // Copy 2 visible top is x in [-21,-15], y in [0,10], z=20 -> TRUE centre (-18.0, 5.0, 20)!
        // After spacing 20->10: Copy 2 visible top is x in [-21,-15], y in [-10,0] -> TRUE centre (-18.0, -5.0, 19)!
        run_flat(&mut lines, "3a_stock_wall_trims_boss_top", &d, r, [-18., 5., 20.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
        });
    }

    // 16. *** ADVERSARIAL *** Cut applied AFTER pattern (before Centred/Offset Hole), trimming y in [-14,-10] off both copies!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        // Now Cut away y in [-14, -10] across x in [-40, 40], z in [15, 20] -> visible top of each boss is 10x6 (y in [-20, -14], TRUE centre y = -17.0)!
        let sc = d.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        d.try_sketch_add(sc, Outline::Rect { center: [0., -12.], size: [80., 4.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, r, sc, -5.).unwrap().0;
        // Copy 2 visible top is x in [-5, 5], y in [-20, -14], z=20 -> TRUE centre (0.0, -17.0, 19)!
        // After spacing 20->10: Copy 2 visible top is x in [-15, -5], y in [-20, -14] -> TRUE centre (-10.0, -17.0, 19)!
        run_flat(&mut lines, "3a_cut_after_pattern_boss", &d, cut, [0., -17., 20.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // 17. *** ADVERSARIAL *** Cut applied AFTER pattern on cylinder, trimming bottom 3mm of Copy 1 (or top 3mm of Copy 2)!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let r = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        // Cut top 3mm of Copy 2 (z in [27, 30])? No, if spacing changes 20->10, a fixed world Cut at z∈[27,30] misses Copy 2 at [10,20].
        // Instead, Cut bottom 3mm of Copy 1 (z in [0, 3])! Copy 1 stays at [3, 10] BEFORE and AFTER spacing 20->10!
        let sc = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sc, Outline::Rect { center: [0., 0.], size: [20., 20.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, r, sc, 3.).unwrap().0;
        // Put RadialHole on Copy 1 (original, instance 0!) lower, from_end = 3 -> visible lower end is z = 3, so TRUE hole is at z = 6.0!
        match place_radial_hole(&mut d, cut, [5., 0., 6.], [1., 0., 0.], false, 3.) {
            Ok(h) => {
                let before = measure_doc(&d, Some(cut), h);
                assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
                let re = Document::from_json(&d.to_json()).unwrap();
                let after = measure_doc(&re, Some(cut), h);
                lines.push(format!("3a_cut_after_pattern_cyl_orig\tradial_lower\t{before}\t{after}"));
            }
            Err(e) => lines.push(format!("3a_cut_after_pattern_cyl_orig\tradial_lower\tMAKE_ERR:{e}\tN/A")),
        }
    }

    // 18. *** ADVERSARIAL *** Cylinder embedded 4mm into plate (plate z∈[0,4], cylinder Extrude starts at z=0 height=10 -> visible z∈[4,10]), patterned along Z!
    {
        let mut d = Document::new();
        let sp = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sp, Outline::Rect { center: [0., 0.], size: [40., 40.] }).unwrap();
        let plate = d.extrude(sp, 4.).unwrap();
        let sc = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sc, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, plate, sc, 10.).unwrap().0; // z∈[0,10], bottom 4mm inside plate!
        let r = d.pattern(cyl, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        // Original visible cylinder is z∈[4,10], Copy 2 is z∈[20,30]. Put RadialHole on Original (instance 0!) lower, from_end=3 -> TRUE z = 7.0!
        match place_radial_hole(&mut d, r, [5., 0., 7.], [1., 0., 0.], false, 3.) {
            Ok(h) => {
                let before = measure_doc(&d, Some(r), h);
                assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
                let re = Document::from_json(&d.to_json()).unwrap();
                let after = measure_doc(&re, Some(r), h);
                lines.push(format!("3a_stock_embeds_cyl_orig\tradial_lower\t{before}\t{after}"));
            }
            Err(e) => lines.push(format!("3a_stock_embeds_cyl_orig\tradial_lower\tMAKE_ERR:{e}\tN/A")),
        }
    }

    // 18b. *** ADVERSARIAL *** Cylinder embedded 4mm into plate, from_end = 5.0 (visible 4+5=9, uncut 0+5=5 STILL ON CYLINDER!)
    {
        let mut d = Document::new();
        let sp = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sp, Outline::Rect { center: [0., 0.], size: [40., 40.] }).unwrap();
        let plate = d.extrude(sp, 4.).unwrap();
        let sc = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sc, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, plate, sc, 10.).unwrap().0;
        let r = d.pattern(cyl, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        match place_radial_hole(&mut d, r, [5., 0., 8.], [1., 0., 0.], false, 5.) {
            Ok(h) => {
                let before = measure_doc(&d, Some(r), h);
                assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
                let re = Document::from_json(&d.to_json()).unwrap();
                let after = measure_doc(&re, Some(r), h);
                lines.push(format!("3a_stock_embeds_cyl_orig_fe5\tradial_lower\t{before}\t{after}"));
            }
            Err(e) => lines.push(format!("3a_stock_embeds_cyl_orig_fe5\tradial_lower\tMAKE_ERR:{e}\tN/A")),
        }
    }

    // 19. *** ADVERSARIAL *** Mirror across Z=10 (Keep false->true), Cut trims top 3mm of Copy 2 (z in [17,20]) AFTER Mirror -> RadialHole on Copy 2 Upper from_end=3 (true z=14, uncut z=17!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let r = d.mirror_with_mode(c, Plane3::Xy, 10., false, true).unwrap();
        let sc = d.add_sketch_placed(Plane::Xy, [0., 0., 17.], [0.; 3]).unwrap();
        d.try_sketch_add(sc, Outline::Rect { center: [0., 0.], size: [20., 20.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, r, sc, 5.).unwrap().0;
        // Copy 2 spans z in [10, 17]. In reflected frame, local lower is z=20 -> Wait: Upper=false (from z=20 down) or Upper=true (from z=10 up)?
        // Test BOTH lower and upper on Copy 2!
        for (upper, tag) in [(false, "lower"), (true, "upper")] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            match place_radial_hole(&mut dd, cut, [5., 0., 13.5], [1., 0., 0.], upper, 3.) {
                Ok(h) => {
                    let before = measure_doc(&dd, Some(cut), h);
                    assert!(dd.set_mirror(r, Plane3::Xy, 10., true));
                    let re = Document::from_json(&dd.to_json()).unwrap();
                    let after = measure_doc(&re, Some(cut), h);
                    lines.push(format!("3a_mirror_cut_after_cyl_c2\tradial_{tag}\t{before}\t{after}"));
                }
                Err(e) => lines.push(format!("3a_mirror_cut_after_cyl_c2\tradial_{tag}\tMAKE_ERR:{e}\tN/A")),
            }
        }
    }

    // 20. *** ADVERSARIAL *** Chamfer 2mm on top +Y edge of Copy 2 AFTER pattern! (top shrinks y in [-20, -12], true centre y=-16, uncut y=-15!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let ch = d.chamfer(r, 2., vec![[0., -10., 20.], [-20., -10., 20.]]).unwrap();
        run_flat(&mut lines, "3a_chamfer_after_pat", &d, ch, [0., -16., 20.], UP, [1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // 21. *** ADVERSARIAL *** Patterned Cut pocket (10x10) half off plate +X edge (exposed floor x in [45,50], true centre x=47.5, uncut x=50!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let sp = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(sp, Outline::Rect { center: [48., -15.], size: [10., 10.] }).unwrap();
        // Cut x in [43, 53], exposed floor in plate is x in [43, 50] (width 7, true centre x = 46.5; uncut midpoint = 48.0, 1.5 mm off and INSIDE [43, 50]!)
        let cut = d.extrude_on_body(CombineMode::Cut, plate, sp, 4.).unwrap().0;
        let r = d.pattern(cut, PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        run_flat(&mut lines, "3a_pocket_half_off_plate", &d, r, [46.5, 5., 6.], UP, [-1., 0.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 2 }));
        });
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    for l in &lines { println!("P3A\t{l}"); }
}

fn probe_3b(out_path: &Path) {
    let mut lines = vec!["case\tplacement\tbefore\tafter".to_string()];
    let off = [1000., -700., 300.];

    // 1. Item 1 RadialHole moved by (1000, -700, 300)
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, off, [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let r = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        for (upper, tag) in [(false, "lower"), (true, "upper")] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = place_radial_hole(&mut dd, r, [off[0] + 5., off[1], off[2] + 25.], [1., 0., 0.], upper, 3.).unwrap();
            let before = measure_doc(&dd, Some(r), h);
            assert!(dd.set_pattern(r, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
            let after = measure_doc(&Document::from_json(&dd.to_json()).unwrap(), Some(r), h);
            // Hand: lower -> (1000, -700, 313), upper -> (1000, -700, 317)
            lines.push(format!("3b_radial_moved\tradial_{tag}\t{before}\t{after}"));
        }
    }

    // 2. Item 1 Centred Hole moved by (1000, -700, 300)
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, off, [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [off[0] - 20., off[1] - 15., off[2] + 10.], UP, 10., 10., 10., CombineMode::Union);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        for kind in ["centre", "offset"] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = place_flat_hole(&mut dd, r, [off[0] + 20., off[1] - 15., off[2] + 20.], UP, kind, [1., 0.]).unwrap();
            let before = measure_doc(&dd, Some(r), h);
            assert!(dd.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }));
            let after = measure_doc(&Document::from_json(&dd.to_json()).unwrap(), Some(r), h);
            // Hand: centre -> (1000, -715, 319), offset -> (1001, -715, 319)
            lines.push(format!("3b_flat_moved\t{kind}\t{before}\t{after}"));
        }
    }

    // 3. Pattern direction that is NO axis: LinearEdge along a 30-degree edge, moved by (1000, -700, 300)!
    {
        let ang = 30.0_f64.to_radians();
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, off, [0., 0., 30.]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let mb = mesh_ok(&d, b);
        let (ei, dir) = mb.edge_info.iter().enumerate().find_map(|(idx, e)| {
            if (e.middle[2] - (off[2] + 10.)).abs() > 1e-4 { return None; }
            let [p0, p1] = mb.straight_edge(idx)?;
            let v = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let len = (v[0]*v[0] + v[1]*v[1] + v[2]*v[2]).sqrt();
            let d = [v[0]/len, v[1]/len, v[2]/len];
            // Pick the edge parallel to (cos30, sin30, 0)
            ((d[0]*ang.cos() + d[1]*ang.sin()).abs() > 0.99).then_some((idx, [ang.cos(), ang.sin(), 0.]))
        }).expect("30 deg edge");
        let se = mb.straight_edge_name(ei).expect("straight_edge_name");
        let r = d.pattern_on_edge(b, 20., 3, se).unwrap();
        let mr = mesh_ok(&d, r);
        let sign = if mr.face_at([off[0] + 40. * dir[0], off[1] + 40. * dir[1], off[2] + 10.], UP).is_some() { 1. } else { -1. };
        let c3 = [off[0] + sign * 40. * dir[0], off[1] + sign * 40. * dir[1], off[2] + 10.];
        for kind in ["centre", "offset"] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = place_flat_hole(&mut dd, r, c3, UP, kind, [1., 0.]).unwrap();
            let before = measure_doc(&dd, Some(r), h);
            assert!(dd.set_pattern(r, PatternKind::LinearEdge { spacing: 10., count: 3 }));
            let after = measure_doc(&Document::from_json(&dd.to_json()).unwrap(), Some(r), h);
            // Hand: copy 3 centre = off + sign * 20 * (cos30, sin30, 0) = (1000 +/- 17.320508, -700 +/- 10.0, 309)
            lines.push(format!("3b_lin_edge_30deg_sign{sign:+.0}\t{kind}\t{before}\t{after}"));
        }
    }

    // 4. Circular Pattern about a picked axis AWAY from the origin at (1000, -700, 300)
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, off, [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let sp = d.add_sketch_placed(Plane::Xy, [off[0], off[1], off[2] + 10.], [0.; 3]).unwrap();
        d.try_sketch_add(sp, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let post = d.extrude_on_body(CombineMode::Union, plate, sp, 10.).unwrap().0;
        let b = square_on(&mut d, post, [off[0] - 20., off[1] - 15., off[2] + 10.], UP, 10., 10., 10., CombineMode::Union);
        let mb = mesh_ok(&d, b);
        let ax = mb.face_at([off[0] + 5., off[1], off[2] + 15.], [1., 0., 0.]).unwrap();
        let an = mb.face_name(ax as usize).unwrap().clone();
        let r = d.pattern_about_pick(b, 90., 4, an).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        for kind in ["centre", "offset"] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = place_flat_hole(&mut dd, r, [off[0] + 15., off[1] - 20., off[2] + 20.], UP, kind, [1., 0.]).unwrap();
            let before = measure_doc(&dd, Some(r), h);
            assert!(dd.set_pattern(r, PatternKind::CircularPick { angle: 80., count: 4 }));
            let after = measure_doc(&Document::from_json(&dd.to_json()).unwrap(), Some(r), h);
            // Hand: centre -> (1011.299153, -722.300878, 319)
            lines.push(format!("3b_circ_picked_moved\t{kind}\t{before}\t{after}"));
        }
    }

    // 5. Mirror across a plane that is NO principal plane (30-degree rotated boss mirrored across its own rotated side face!)
    {
        let ang = 30.0_f64.to_radians();
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, off, [0., 0., 30.]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
        let b = d.extrude(s, 10.).unwrap();
        let mb = mesh_ok(&d, b);
        let n_side = [ang.cos(), ang.sin(), 0.];
        let pt_side = [off[0] + 5. * n_side[0], off[1] + 5. * n_side[1], off[2] + 5.];
        let fi_side = mb.face_at(pt_side, n_side).expect("rotated side face");
        let r = d.mirror_on_face(b, mb.face_name(fi_side as usize).unwrap().clone()).unwrap();
        assert!(d.set_mirror(r, Plane3::Yz, 0., false)); // Keep=false first so copy stands apart at off + 10*n_side!
        let copy_c = [off[0] + 10. * n_side[0], off[1] + 10. * n_side[1], off[2] + 10.];
        for kind in ["centre", "offset"] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = place_flat_hole(&mut dd, r, copy_c, UP, kind, [1., 0.]).unwrap();
            let before = measure_doc(&dd, Some(r), h);
            assert!(dd.set_mirror(r, Plane3::Yz, 0., true)); // Keep=true fuses across 30-deg plane!
            let after = measure_doc(&Document::from_json(&dd.to_json()).unwrap(), Some(r), h);
            // Hand: copy centre = (1008.660254, -695.0, 309)
            lines.push(format!("3b_mirror_nonprincipal_30deg\t{kind}\t{before}\t{after}"));
        }
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    for l in &lines { println!("P3B\t{l}"); }
}

fn probe_3e(out_path: &Path, stocks_dir: &Path) {
    fs::create_dir_all(stocks_dir).unwrap();
    let mut lines = vec!["case\treader\tbefore\tafter".to_string()];
    let id_mat = solid_engine::placement_matrix([0.; 3], [0.; 3]);

    // Build 10 Two-Edges cases + 10 Up-to-Face cases across Mirror, Linear 1D, Linear 2D, Circular (picked & origin)
    let make_plate_boss = |with_post: bool| -> (Document, ItemId) {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let parent = if with_post {
            let sp = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
            d.try_sketch_add(sp, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
            d.extrude_on_body(CombineMode::Union, plate, sp, 10.).unwrap().0
        } else { plate };
        let b = square_on(&mut d, parent, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        (d, b)
    };

    // Helper: make a Hole placed by two edge distances on copy face
    let make_two_edges = |d: &mut Document, r: ItemId, at: P3, e1_pt: P3, e2_pt: P3| -> ItemId {
        let m = mesh_ok(d, r);
        let fi = m.face_at(at, UP).unwrap() as usize;
        let (hit, name) = m.anchored_hole_entry(m.face_name(fi).unwrap(), FacePick { point: at, normal: UP }).unwrap();
        let hp = HolePlacement::new(&m, id_mat, hit, Some(&name)).unwrap();
        let edges = [e1_pt, e2_pt].map(|p| hp.edge_at(m.edge_at(p).expect("edge_at") as usize, p).expect("edge_at_hp"));
        let (new_at, names) = hp.from_edges(&edges).expect("from_edges");
        let h = d.hole(r, 2., Some(2.), new_at).unwrap();
        d.set_pick_names(h, names);
        h
    };

    let make_up_to_face = |d: &mut Document, r: ItemId, copy_top: P3| -> ItemId {
        let m = mesh_ok(d, r);
        let fi = m.face_at(copy_top, UP).unwrap() as usize;
        let fname = m.face_name(fi).unwrap().clone();
        let s = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [-10., 25.], size: [2., 2.] }).unwrap();
        let ext = d.extrude_on_body(CombineMode::Union, r, s, 5.).unwrap().0;
        d.set_extrusion_end(ext, ExtrusionEnd::UpToFace, Some(fname)).unwrap();
        ext
    };

    // 1-2: Mirror x=-15 (fuse), Keep false->true (two edges & up-to-face)
    for (tag, off, cx, e1x) in [
        ("mirror_fuse", -15., -10., -15.),
        ("mirror_overlap", -17., -14., -19.),
    ] {
        let (mut d, b) = make_plate_boss(false);
        let r = d.mirror_with_mode(b, Plane3::Yz, off, false, false).unwrap();
        {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = make_two_edges(&mut dd, r, [cx, -15., 20.], [e1x, -15., 20.], [cx, -10., 20.]);
            let before = measure_doc(&dd, Some(r), h);
            assert!(dd.set_mirror(r, Plane3::Yz, off, true));
            if tag == "mirror_fuse" { fs::write(stocks_dir.join("3e-twoedges-mirror.solid.unchecked"), dd.to_json()).unwrap(); }
            let after = measure_doc(&dd, Some(r), h);
            lines.push(format!("{tag}\ttwo_edges\t{before}\t{after}"));
        }
        {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let ext = make_up_to_face(&mut dd, r, [cx, -15., 20.]);
            let before = measure_doc(&dd, Some(r), ext);
            assert!(dd.set_mirror(r, Plane3::Yz, off, true));
            if tag == "mirror_fuse" { fs::write(stocks_dir.join("3e-uptoface-mirror.solid.unchecked"), dd.to_json()).unwrap(); }
            let after = measure_doc(&dd, Some(r), ext);
            lines.push(format!("{tag}\tup_to_face\t{before}\t{after}"));
        }
    }

    // 3-6: Linear 1D fuse (10) & overlap (8), copy 2 & copy 3
    for (tag, pitch, copy_i) in [
        ("lin1d_fuse_c2", 10., 1),
        ("lin1d_fuse_c3", 10., 2),
        ("lin1d_ov_c2", 8., 1),
        ("lin1d_ov_c3", 8., 2),
    ] {
        let (mut d, b) = make_plate_boss(false);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let cx = -20. + 20. * f64::from(copy_i);
        {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = make_two_edges(&mut dd, r, [cx, -15., 20.], [cx - 5., -15., 20.], [cx, -10., 20.]);
            let before = measure_doc(&dd, Some(r), h);
            assert!(dd.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: pitch, count: 3 }));
            if tag == "lin1d_fuse_c3" { fs::write(stocks_dir.join("3e-twoedges-lin1d.solid.unchecked"), dd.to_json()).unwrap(); }
            let after = measure_doc(&dd, Some(r), h);
            lines.push(format!("{tag}\ttwo_edges\t{before}\t{after}"));
        }
        {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let ext = make_up_to_face(&mut dd, r, [cx, -15., 20.]);
            let before = measure_doc(&dd, Some(r), ext);
            assert!(dd.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: pitch, count: 3 }));
            let after = measure_doc(&dd, Some(r), ext);
            lines.push(format!("{tag}\tup_to_face\t{before}\t{after}"));
        }
    }

    // 7-10: Circular picked & origin (90->80 count 4 copy 4; 60->45 count 3 copy 2)
    for (tag, picked, a0, n0, a1, n1, ci) in [
        ("circ_pick_90to80_c4", true,  90., 4, 80., 4, 3),
        ("circ_orig_90to80_c4", false, 90., 4, 80., 4, 3),
        ("circ_pick_60to45_c2", true,  60., 3, 45., 3, 1),
        ("circ_orig_45_2to3_c2", false, 45., 2, 45., 3, 1),
    ] {
        let (mut d, b) = make_plate_boss(picked);
        let r = if picked {
            let mb = mesh_ok(&d, b);
            let ax = mb.face_at([5., 0., 15.], [1., 0., 0.]).unwrap();
            d.pattern_about_pick(b, a0, n0, mb.face_name(ax as usize).unwrap().clone()).unwrap()
        } else {
            d.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: a0, count: n0 }).unwrap()
        };
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let ang = (a0 / f64::from(n0 - 1) * f64::from(ci)).to_radians();
        let (s, c) = ang.sin_cos();
        let rot = |x: f64, y: f64| [x * c - y * s, x * s + y * c, 20.];
        let at = rot(-20., -15.);
        let e1 = rot(-25., -15.);
        let e2 = rot(-20., -10.);
        {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = make_two_edges(&mut dd, r, at, e1, e2);
            let before = measure_doc(&dd, Some(r), h);
            let next = if picked { PatternKind::CircularPick { angle: a1, count: n1 } }
                       else { PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: a1, count: n1 } };
            assert!(dd.set_pattern(r, next));
            let after = measure_doc(&dd, Some(r), h);
            lines.push(format!("{tag}\ttwo_edges\t{before}\t{after}"));
        }
        {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let ext = make_up_to_face(&mut dd, r, at);
            let before = measure_doc(&dd, Some(r), ext);
            let next = if picked { PatternKind::CircularPick { angle: a1, count: n1 } }
                       else { PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: a1, count: n1 } };
            assert!(dd.set_pattern(r, next));
            if tag == "circ_pick_90to80_c4" { fs::write(stocks_dir.join("3e-uptoface-circ.solid.unchecked"), dd.to_json()).unwrap(); }
            let after = measure_doc(&dd, Some(r), ext);
            lines.push(format!("{tag}\tup_to_face\t{before}\t{after}"));
        }
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    for l in &lines { println!("P3E\t{l}"); }
}

fn probe_3f(out_path: &Path) {
    let mut lines = vec!["case\tstep\tdetail".to_string()];

    // 1. Pattern of a Pattern: inner Linear X (20 -> 10 -> 20 -> 8) inside outer Linear Y (25, count 2); centred Hole on (inner=1, outer=1)!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let inner = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        if d.item(inner).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(inner, false)); }
        let outer = d.pattern(inner, PatternKind::Linear { axis: Axis::Y, spacing: 25., count: 2 }).unwrap();
        if d.item(outer).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(outer, false)); }
        for kind in ["centre", "offset", "anchor"] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = place_flat_hole(&mut dd, outer, [0., 10., 20.], UP, kind, [1., 0.]).unwrap();
            for (lbl, sp) in [("join_10", 10.), ("part_20", 20.), ("rejoin_8", 8.)] {
                assert!(dd.set_pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 }));
                let re = Document::from_json(&dd.to_json()).unwrap();
                let res = measure_doc(&re, Some(outer), h);
                lines.push(format!("3f_pat_of_pat_{kind}\t{lbl}\t{res}"));
            }
        }
    }

    // 2. Mirror of a Pattern: inner Linear X (15 -> 10 -> 15 -> 8) inside outer Mirror YZ x=0; centred Hole on (inner=1, outer=1)!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-35., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let inner = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if d.item(inner).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(inner, false)); }
        let outer = d.mirror_with_mode(inner, Plane3::Yz, 0., true, false).unwrap();
        for kind in ["centre", "offset", "anchor"] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = place_flat_hole(&mut dd, outer, [20., -15., 20.], UP, kind, [1., 0.]).unwrap();
            for (lbl, sp) in [("join_10", 10.), ("part_15", 15.), ("rejoin_8", 8.)] {
                assert!(dd.set_pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 }));
                let re = Document::from_json(&dd.to_json()).unwrap();
                let res = measure_doc(&re, Some(outer), h);
                lines.push(format!("3f_mirror_of_pat_{kind}\t{lbl}\t{res}"));
            }
        }
    }

    // 3. Second Hole made on a joined face while joined, then the join undone!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        // First Hole: centred on Copy 3 at (20, -15)
        let h1 = place_flat_hole(&mut d, r, [20., -15., 20.], UP, "centre", [0.; 2]).unwrap();
        // Join: spacing 20 -> 10 (tops fuse to [-25, +5] x [-20, -10]; h1 moves to (0, -15))
        assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }));
        let m_joined = measure_doc(&d, Some(r), h1);
        lines.push(format!("3f_second_hole\th1_after_join\t{m_joined}"));
        // Make SECOND Hole on the joined face at (-10, -15, 20) (anchored, AND also test a second centred hole!)
        for (h2_tag, h2_kind, h2_pt) in [
            ("h2_anchor_on_copy2", "anchor", [-10., -15., 20.]),
            ("h2_centre_on_joined", "centre", [-10., -15., 20.]),
            ("h2_anchor_on_copy1", "anchor", [-20., -15., 20.]),
        ] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            // Place h2 on r (or h1 if h1 succeeded) so both trial and main can place h2 while joined
            let h1_ok = build_all(&dd, h1).map(|(_, f)| f.is_empty()).unwrap_or(false);
            let target = if h1_ok { h1 } else { r };
            match place_flat_hole(&mut dd, target, h2_pt, UP, h2_kind, [0.; 2]) {
                Ok(h2) => {
                    let both_joined = measure_doc(&dd, Some(r), h2);
                    lines.push(format!("3f_{h2_tag}\tjoined\t{both_joined}"));
                    assert!(dd.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }));
                    let re = Document::from_json(&dd.to_json()).unwrap();
                    let h1_parted = measure_doc(&re, Some(r), h1);
                    let h2_parted = measure_doc(&re, Some(target), h2);
                    lines.push(format!("3f_{h2_tag}\tparted_h1\t{h1_parted}"));
                    lines.push(format!("3f_{h2_tag}\tparted_h2\t{h2_parted}"));
                }
                Err(e) => lines.push(format!("3f_{h2_tag}\tMAKE_ERR\t{e}")),
            }
        }
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    for l in &lines { println!("P3F\t{l}"); }
}

fn probe_3a_extra(out_path: &Path, stocks_dir: &Path) {
    fs::create_dir_all(stocks_dir).unwrap();
    let mut lines = vec!["case\tplacement\tbefore\tafter".to_string()];

    // A. Cylinder h=12 embedded 4mm in plate (visible z in [4,12]), patterned Z (20->12), RadialHole on Copy 1 (original!) Lower from_end=5.5 -> BEFORE z=9.5 exact, AFTER hand z=9.5 exact!
    {
        let mut d = Document::new();
        let sp = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sp, Outline::Rect { center: [0., 0.], size: [40., 40.] }).unwrap();
        let plate = d.extrude(sp, 4.).unwrap();
        let sc = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sc, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, plate, sc, 12.).unwrap().0;
        let r = d.pattern(cyl, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let h = place_radial_hole(&mut d, r, [5., 0., 8.], [1., 0., 0.], false, 5.5).unwrap();
        let before = measure_doc(&d, Some(r), h);
        fs::write(stocks_dir.join("3a-cyl-embed-h12-before.solid.unchecked"), d.to_json()).unwrap();
        assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::Z, spacing: 12., count: 2 }));
        let re = Document::from_json(&d.to_json()).unwrap();
        let after = measure_doc(&re, Some(r), h);
        lines.push(format!("3a_cyl_embed_h12_orig\tradial_lower_fe5.5\t{before}\t{after}"));
    }

    // B. Mirror across Z=10 (Keep false->true), Cut trims top 2mm of Copy 2 (z in [18,20]) -> Copy 2 spans [10,18]; RadialHole Copy 2 Lower from_end=4 -> hand z=14.0 exact, trial z=16.0 FULL EXACT HOLE 2mm off!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        let r = d.mirror_with_mode(c, Plane3::Xy, 10., false, true).unwrap();
        let sc = d.add_sketch_placed(Plane::Xy, [0., 0., 18.], [0.; 3]).unwrap();
        d.try_sketch_add(sc, Outline::Rect { center: [0., 0.], size: [20., 20.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, r, sc, 5.).unwrap().0;
        let h = place_radial_hole(&mut d, cut, [5., 0., 14.], [1., 0., 0.], false, 4.).unwrap();
        let before = measure_doc(&d, Some(cut), h);
        fs::write(stocks_dir.join("3a-mirror-cut-c2-before.solid.unchecked"), d.to_json()).unwrap();
        assert!(d.set_mirror(r, Plane3::Xy, 10., true));
        let re = Document::from_json(&d.to_json()).unwrap();
        let after = measure_doc(&re, Some(cut), h);
        lines.push(format!("3a_mirror_cut2mm_c2\tradial_lower_fe4\t{before}\t{after}"));
    }

    // C. Save stock-wall-trims-boss-top & cut-after-pattern-boss before-edit stocks for window replays!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let wall = square_on(&mut d, plate, [-35.5, 0., 10.], UP, 29., 100., 20., CombineMode::Union);
        let s3 = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(s3, Outline::Rect { center: [-20., -15.], size: [10., 10.] }).unwrap();
        let b = d.extrude_on_body(CombineMode::Union, wall, s3, 10.).unwrap().0;
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let _h = place_flat_hole(&mut d, r, [-18., 5., 20.], UP, "centre", [0.; 2]).unwrap();
        fs::write(stocks_dir.join("3a-stock-wall-before.solid.unchecked"), d.to_json()).unwrap();
    }
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let sc = d.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        d.try_sketch_add(sc, Outline::Rect { center: [0., -12.], size: [80., 4.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, r, sc, -5.).unwrap().0;
        let _h = place_flat_hole(&mut d, cut, [0., -17., 20.], UP, "centre", [0.; 2]).unwrap();
        fs::write(stocks_dir.join("3a-cut-boss-before.solid.unchecked"), d.to_json()).unwrap();
    }

    // D. Chamfer on NON-MERGING outer +X edge of Copy 2 AFTER pattern! (Copy 2 top x in [-5,5] -> [-5,3] before, [-15,-5] -> [-15,-7] after! Hand centre x=-11.0, uncut x=-10.0!)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let ch = d.chamfer(r, 2., vec![[5., -15., 20.]]).unwrap(); // outer +X edge of Copy 2 DOES NOT MERGE!
        run_flat(&mut lines, "3a_chamfer_outer_edge_after_pat", &d, ch, [-1., -15., 20.], UP, [0., 1.], &|doc| {
            assert!(doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
        });
    }

    // E. 3f clean comparison on main & trial: Hole placed directly on joined face (no h1), then parted!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        for (tag, kind, pt) in [
            ("joined_then_parted_c2_anchor", "anchor", [-10., -15., 20.]),
            ("joined_then_parted_c1_anchor", "anchor", [-20., -15., 20.]),
            ("joined_then_parted_centre", "centre", [-10., -15., 20.]),
        ] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let h = place_flat_hole(&mut dd, r, pt, UP, kind, [0.; 2]).unwrap();
            let before = measure_doc(&dd, Some(r), h);
            assert!(dd.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }));
            let after = measure_doc(&Document::from_json(&dd.to_json()).unwrap(), Some(r), h);
            lines.push(format!("3f_{tag}\t{kind}\t{before}\t{after}"));
        }
    }

    // F. Save 3c stock (Sketch + Plane on Copy 2 of Linear Pattern) & 3d stocks (joined & unjoined faces)
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let m = mesh_ok(&d, r);
        let fi = m.face_at([0., -15., 20.], UP).unwrap() as usize;
        let (fname, grid, plane) = m.sketch_support(fi).unwrap();
        let frame = m.resolve_sketch_plane(&fname, &grid, plane).unwrap();
        let sk = d.add_sketch(plane);
        d.attach_sketch(sk, r, fname.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
        d.try_sketch_add(sk, Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
        let _pl = d.add_reference_plane(
            ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: r, grid, plane }), offset: 5. },
            vec![fname],
        ).unwrap();
        fs::write(stocks_dir.join("3c-sketch-plane.solid.unchecked"), d.to_json()).unwrap();
    }
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        // Unjoined Hole on Copy 3 (10x10 face)
        let mut d_un = Document::from_json(&d.to_json()).unwrap();
        let _h_un = place_flat_hole(&mut d_un, r, [20., -15., 20.], UP, "centre", [0.; 2]).unwrap();
        fs::write(stocks_dir.join("3d-unjoined-hole.solid.unchecked"), d_un.to_json()).unwrap();
        // Joined: existing marked Hole on Copy 3, then spacing 20->10
        assert!(d_un.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }));
        fs::write(stocks_dir.join("3d-marked-joined-hole.solid.unchecked"), d_un.to_json()).unwrap();
        // New Hole placed directly on the already-joined 30x10 face
        assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }));
        let _h_new = place_flat_hole(&mut d, r, [-10., -15., 20.], UP, "centre", [0.; 2]).unwrap();
        fs::write(stocks_dir.join("3d-new-on-joined-hole.solid.unchecked"), d.to_json()).unwrap();
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    for l in &lines { println!("P3AX\t{l}"); }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("3a") => probe_3a(Path::new(&args[2])),
        Some("3a-extra") => probe_3a_extra(Path::new(&args[2]), Path::new(&args[3])),
        Some("3b") => probe_3b(Path::new(&args[2])),
        Some("3e") => probe_3e(Path::new(&args[2]), Path::new(&args[3])),
        Some("3f") => probe_3f(Path::new(&args[2])),
        other => panic!("unknown: {other:?}"),
    }
}
