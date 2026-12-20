use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, PatternDirection, PatternKind, PlaneFace,
    PlaneSupport, ReferencePlane,
};
use std::collections::HashSet;
use std::f64::consts::PI;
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

fn square_on(doc: &mut Document, body: ItemId, p: P3, normal: P3, size: f64, height: f64, mode: CombineMode) -> ItemId {
    let m = mesh_ok(doc, body);
    let face = m.face_at(p, normal).expect("face_at");
    let (name, grid, plane) = m.sketch_support(face as usize).expect("sketch_support");
    let frame = m.resolve_sketch_plane(&name, &grid, plane).expect("resolve_sketch_plane");
    let (u, v, _) = frame.axes();
    let center = [u, v].map(|a| (0..3).map(|i| a[i] * (p[i] - frame.position[i])).sum());
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, body, name, grid, plane, (frame.position, frame.rotation))
        .expect("attach_sketch");
    doc.try_sketch_add(sketch, Outline::Rect { center, size: [size; 2] })
        .expect("sketch rect");
    doc.extrude_on_body(mode, body, sketch, height).expect("extrude_on_body").0
}

fn plate_with_boss(with_post: bool) -> (Document, ItemId, Option<ItemId>) {
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100.; 2] }).unwrap();
    let base = doc.extrude(s, 10.).unwrap();
    let parent = if with_post {
        let s = doc.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        doc.extrude_on_body(CombineMode::Union, base, s, 10.).unwrap().0
    } else {
        base
    };
    let boss = square_on(&mut doc, parent, [-20., -15., 10.], UP, 10., 10., CombineMode::Union);
    (doc, boss, with_post.then_some(parent))
}

fn standalone_boss() -> (Document, ItemId) {
    let mut doc = Document::new();
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [10.; 2] }).unwrap();
    let b = doc.extrude(s, 20.).unwrap();
    (doc, b)
}

#[derive(Clone, Copy, Debug)]
enum RowKind {
    Sketch,
    Hole,
    Plane,
    Extrude,
    Cut,
}
const ROWS: [RowKind; 5] = [RowKind::Sketch, RowKind::Hole, RowKind::Plane, RowKind::Extrude, RowKind::Cut];

impl RowKind {
    fn make_on(self, d: &mut Document, body: ItemId, m: &Mesh, at: P3, normal: P3) -> ItemId {
        let face = m.face_at(at, normal).expect("face_at") as usize;
        if matches!(self, Self::Hole) {
            let (hit, name) = m
                .anchored_hole_entry(
                    m.face_name(face).expect("face_name"),
                    FacePick { point: at, normal },
                )
                .expect("anchored_hole_entry");
            let h = d.hole(body, 2., Some(2.), hit).expect("hole");
            d.set_pick_names(h, vec![Some(name)]);
            return h;
        }
        let (name, grid, plane) = m.sketch_support(face).expect("sketch_support");
        let frame = m.resolve_sketch_plane(&name, &grid, plane).expect("resolve_sketch_plane");
        let (u, v, _) = frame.axes();
        let center = [u, v].map(|axis| (0..3).map(|j| axis[j] * (at[j] - frame.position[j])).sum());
        let s = if matches!(self, Self::Plane) {
            let reference = ReferencePlane {
                support: PlaneSupport::Face(PlaneFace { target: body, grid, plane }),
                offset: 3.,
            };
            let id = d.add_reference_plane(reference, vec![name]).expect("add_reference_plane");
            d.add_sketch_on_plane(id).expect("add_sketch_on_plane")
        } else {
            let s = d.add_sketch(plane);
            d.attach_sketch(s, body, name, grid, plane, (frame.position, frame.rotation))
                .expect("attach_sketch");
            s
        };
        d.try_sketch_add(s, Outline::Rect { center, size: [1.; 2] }).expect("rect");
        match self {
            Self::Cut => d.extrude_on_body(CombineMode::Cut, body, s, -2.).unwrap().0,
            Self::Extrude => d.extrude_on_body(CombineMode::Union, body, s, 2.).unwrap().0,
            Self::Plane | Self::Sketch => d.extrude(s, 2.).unwrap(),
            Self::Hole => unreachable!(),
        }
    }

    fn expected_dv_and_shift(self) -> (f64, f64) {
        match self {
            Self::Sketch | Self::Extrude => (2., 1.),
            Self::Plane => (2., 4.),
            Self::Hole => (-2. * PI, -1.),
            Self::Cut => (-2., -1.),
        }
    }

    fn verify(self, d: &Document, body: ItemId, root: ItemId, at: P3, normal: P3) -> Result<(f64, P3), String> {
        let (after, faults) = build_all(d, root)?;
        if !faults.is_empty() {
            return Err(format!("FAULTS {:?}", faults));
        }
        if !after.exact {
            return Err("NOT_EXACT".into());
        }
        let (bv, bc) = if matches!(self, Self::Sketch | Self::Plane) {
            (0., [0.; 3])
        } else {
            let (bm, bfaults) = build_all(d, body)?;
            if !bfaults.is_empty() {
                return Err(format!("BASE_FAULTS {:?}", bfaults));
            }
            (bm.volume, bm.centre)
        };
        let (exp_dv, shift) = self.expected_dv_and_shift();
        let dv = after.volume - bv;
        if (dv - exp_dv).abs() > 1e-4 {
            return Err(format!("DV_MISMATCH got={dv:.6} exp={exp_dv:.6}"));
        }
        let actual: P3 = [0, 1, 2].map(|i| (after.volume * after.centre[i] - bv * bc[i]) / dv);
        let expected: P3 = [0, 1, 2].map(|i| at[i] + shift * normal[i]);
        let err = [0, 1, 2].map(|i| (actual[i] - expected[i]).abs()).into_iter().fold(0., f64::max);
        if err > 0.002 {
            return Err(format!("POS_MISMATCH got={actual:?} exp={expected:?} err={err:.6}"));
        }
        Ok((after.volume, actual))
    }
}

fn make_stocks(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    // M1: Mirror across boss side x=-15, keep=false, whole=false
    {
        let (mut d, b, _) = plate_with_boss(false);
        let m = mesh_ok(&d, b);
        let side = m.face_at([-15., -15., 15.], [1., 0., 0.]).unwrap();
        let r = d.mirror_on_face(b, m.face_name(side as usize).unwrap().clone()).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) {
            assert!(d.set_whole_body(r, false));
        }
        assert!(d.set_mirror(r, Plane3::Yz, 0., false));
        fs::write(dir.join("M1-across.solid"), d.to_json()).unwrap();
        println!("STOCK\tM1-across\trep={r}\tcopy=(-10,-15,20)");
    }
    // M2: Mirror YZ offset=-17, keep=false, whole=false (overlap when keep=true)
    {
        let (mut d, b, _) = plate_with_boss(false);
        let r = d.mirror_with_mode(b, Plane3::Yz, -17., false, false).unwrap();
        fs::write(dir.join("M2-overlap.solid"), d.to_json()).unwrap();
        println!("STOCK\tM2-overlap\trep={r}\tcopy=(-14,-15,20)");
    }
    // M3: Whole body Mirror YZ offset=-15, keep=false, whole=true
    {
        let (mut d, b) = standalone_boss();
        let r = d.mirror_with_mode(b, Plane3::Yz, -15., false, true).unwrap();
        fs::write(dir.join("M3-whole.solid"), d.to_json()).unwrap();
        println!("STOCK\tM3-whole\trep={r}\tcopy=(-10,-15,20)");
    }
    // C1: Circular picked axis, 90 deg, count 4 -> edit angle 80
    {
        let (mut d, b, _) = plate_with_boss(true);
        let m = mesh_ok(&d, b);
        let axis = m.face_at([5., 0., 15.], [1., 0., 0.]).unwrap();
        let name = m.face_name(axis as usize).unwrap().clone();
        let r = d.pattern_about_pick(b, 90., 4, name).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) {
            assert!(d.set_whole_body(r, false));
        }
        fs::write(dir.join("C1-picked-angle.solid"), d.to_json()).unwrap();
        println!("STOCK\tC1-picked-angle\trep={r}\tcopy=(15,-20,20)");
    }
    // C2: Circular origin Z, 45 deg, count 2 -> edit count 3
    {
        let (mut d, b, _) = plate_with_boss(false);
        let r = d.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 45., count: 2 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) {
            assert!(d.set_whole_body(r, false));
        }
        fs::write(dir.join("C2-origin-count.solid"), d.to_json()).unwrap();
        println!("STOCK\tC2-origin-count\trep={r}\tcopy=(-3.535534,-24.748737,20)");
    }
    // C3: Circular picked axis, 60 deg, count 3 -> edit angle 45
    {
        let (mut d, b, _) = plate_with_boss(true);
        let m = mesh_ok(&d, b);
        let axis = m.face_at([5., 0., 15.], [1., 0., 0.]).unwrap();
        let name = m.face_name(axis as usize).unwrap().clone();
        let r = d.pattern_about_pick(b, 60., 3, name).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) {
            assert!(d.set_whole_body(r, false));
        }
        fs::write(dir.join("C3-picked-angle2.solid"), d.to_json()).unwrap();
        println!("STOCK\tC3-picked-angle2\trep={r}\tcopy=(-9.820508,-22.990381,20)");
    }
    // B: Mirror YZ offset=0, keep=true, whole=false (separate copy at (20,-15,20))
    {
        let (mut d, b, _) = plate_with_boss(false);
        let r = d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        fs::write(dir.join("B-mirror.solid"), d.to_json()).unwrap();
        println!("STOCK\tB-mirror\trep={r}\tcopy=(20,-15,20)");
    }
}

fn turn_z(p: P3, deg: f64) -> P3 {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]
}

fn run_side_linear_nested(out_path: &Path) {
    let mut lines = vec!["case\trow\tstage\tstatus\tdetail".to_string()];
    let mut pass = 0usize;
    let mut fail = 0usize;

    let mut check_case = |label: &str, seed: &Document, body: ItemId, from: P3, to: P3, normal: P3, edit: &dyn Fn(&mut Document) -> bool| {
        let m = mesh_ok(seed, body);
        for row in ROWS {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, body, &m, from, normal);
            let made = d.to_json();
            let has_mark = made.contains("fixed_to");
            assert!(edit(&mut d), "{label} edit returned false");
            for (stage, doc_ref) in [
                ("edit", None),
                ("reopen", Some(d.to_json())),
            ] {
                let target_doc;
                let doc_use = if let Some(txt) = doc_ref {
                    target_doc = Document::from_json(&txt).unwrap();
                    if target_doc.to_json() != txt {
                        fail += 1;
                        lines.push(format!("{label}\t{row:?}\t{stage}\tFAIL\troundtrip bytes differ"));
                        continue;
                    }
                    &target_doc
                } else {
                    &d
                };
                match row.verify(doc_use, body, root, to, normal) {
                    Ok((vol, at)) => {
                        pass += 1;
                        lines.push(format!("{label}\t{row:?}\t{stage}\tOK\tmark={has_mark} vol={vol:.6} at=({:.4},{:.4},{:.4})", at[0], at[1], at[2]));
                    }
                    Err(e) => {
                        fail += 1;
                        lines.push(format!("{label}\t{row:?}\t{stage}\tFAIL\tmark={has_mark} {e}"));
                    }
                }
            }
            // Undo then Redo
            assert!(d.undo(), "{label} undo");
            if d.to_json() != made {
                fail += 1;
                lines.push(format!("{label}\t{row:?}\tundo\tFAIL\tundo bytes differ"));
            } else {
                pass += 1;
                lines.push(format!("{label}\t{row:?}\tundo\tOK\tbytes_equal"));
            }
            assert!(d.redo(), "{label} redo");
            match row.verify(&d, body, root, to, normal) {
                Ok((vol, at)) => {
                    pass += 1;
                    lines.push(format!("{label}\t{row:?}\tredo\tOK\tvol={vol:.6} at=({:.4},{:.4},{:.4})", at[0], at[1], at[2]));
                }
                Err(e) => {
                    fail += 1;
                    lines.push(format!("{label}\t{row:?}\tredo\tFAIL\t{e}"));
                }
            }
        }
    };

    // 1. Linear 1D: apart (spacing=20, count=3) -> fuse (spacing=10) & overlap (spacing=8)
    for (pitch, tag) in [(10., "fuse"), (8., "overlap")] {
        for copy_idx in [1u32, 2u32] {
            let (mut d, b, _) = plate_with_boss(false);
            let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
            if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
            let from = [-20. + 20. * f64::from(copy_idx), -15., 20.];
            let to = [-20. + pitch * f64::from(copy_idx), -15., 20.];
            check_case(&format!("lin1d_{tag}_c{copy_idx}"), &d, r, from, to, UP, &|doc| {
                doc.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: pitch, count: 3 })
            });
        }
    }

    // 2. Linear 2D (grid): apart (20,20, 2x2) -> fuse both (10,10), overlap both (8,8), fuse X only (10,20)
    for (sx, sy, tag) in [(10., 10., "fuse2d"), (8., 8., "overlap2d"), (10., 20., "fusex_only")] {
        for (ix, iy) in [(1, 0), (0, 1), (1, 1)] {
            let (mut d, b, _) = plate_with_boss(false);
            let grid = |px, py| PatternKind::LinearGrid {
                axis: Some(Axis::X),
                spacing: px,
                count: 2,
                second: PatternDirection { axis: Axis::Y, spacing: py, count: 2 },
            };
            let r = d.pattern(b, grid(20., 20.)).unwrap();
            if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
            let from = [-20. + 20. * f64::from(ix), -15. + 20. * f64::from(iy), 20.];
            let to = [-20. + sx * f64::from(ix), -15. + sy * f64::from(iy), 20.];
            check_case(&format!("lin2d_{tag}_r{iy}c{ix}"), &d, r, from, to, UP, &|doc| {
                doc.set_pattern(r, grid(sx, sy))
            });
        }
    }

    // 3. Nested: Linear (inner, X spacing 20 -> 10) inside Mirror (outer, YZ offset 0 keep=true)
    // Wait: inner bosses at -20, 0 -> mirror across x=25 puts copies at 70, 50 (no, keep inside 100x100 plate: [-50, 50]!)
    // Use boss at (-35, -15), inner Linear X count 2 spacing 15 (apart: -35, -20; fuse: spacing 10 -> -35, -25),
    // outer Mirror YZ at offset=0 (apart: +35, +20; if offset=-20 -> inner fuse + outer fuse all 4!)
    {
        let mut seed = Document::new();
        let s = seed.add_sketch(Plane::Xy);
        seed.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100.; 2] }).unwrap();
        let base = seed.extrude(s, 10.).unwrap();
        let b = square_on(&mut seed, base, [-35., -15., 10.], UP, 10., 10., CombineMode::Union);
        let inner = seed.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if seed.item(inner).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(inner, false)); }
        let outer = seed.mirror_with_mode(inner, Plane3::Yz, 0., true, false).unwrap();
        // Copy (inner=1, outer=1): inner=1 is at x=-20, mirrored across x=0 is at x=+20!
        // 3a: fuse inner only (spacing 15 -> 10): inner=1 moves to x=-25, mirrored across x=0 is x=+25
        check_case("nest_mirror_of_lin_inner_join", &seed, outer, [20., -15., 20.], [25., -15., 20.], UP, &|doc| {
            doc.set_pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 })
        });
        // 3b: fuse outer only (mirror plane 0 -> -15, inner=1 at -20 mirrors to -10, touching -20 at -15!)
        check_case("nest_mirror_of_lin_outer_join", &seed, outer, [20., -15., 20.], [-10., -15., 20.], UP, &|doc| {
            doc.set_mirror(outer, Plane3::Yz, -15., true)
        });
        // 3c: fuse BOTH inner AND outer (spacing 15->10 AND mirror 0->-20: inner bosses at -35,-25 -> mirror across -20 -> -15,-5 -> ALL FOUR FUSE!)
        check_case("nest_mirror_of_lin_both_join", &seed, outer, [20., -15., 20.], [-15., -15., 20.], UP, &|doc| {
            doc.begin_group();
            let a = doc.set_pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 });
            let b = doc.set_mirror(outer, Plane3::Yz, -20., true);
            doc.end_group();
            a && b
        });
    }

    // 4. Nested: Mirror (inner, YZ offset=-15 keep=false) inside Linear (outer, X spacing 25 -> 20 or 10)
    {
        let mut seed = Document::new();
        let s = seed.add_sketch(Plane::Xy);
        seed.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100.; 2] }).unwrap();
        let base = seed.extrude(s, 10.).unwrap();
        let b = square_on(&mut seed, base, [-35., -15., 10.], UP, 10., 10., CombineMode::Union);
        let inner = seed.mirror_with_mode(b, Plane3::Yz, -30., false, false).unwrap(); // copy at -25
        let outer = seed.pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: 25., count: 2 }).unwrap();
        if seed.item(outer).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(outer, false)); }
        // (inner=1, outer=1) is at -25 + 25 = 0!
        // 4a: tick inner keep=true (bosses at -35,-25 fused, and -10,0 fused; outer still apart)
        check_case("nest_lin_of_mirror_inner_join", &seed, outer, [0., -15., 20.], [0., -15., 20.], UP, &|doc| {
            doc.set_mirror(inner, Plane3::Yz, -30., true)
        });
        // 4b: tick inner keep=true AND outer spacing 25->20 (bosses at -35,-25 and -15,-5 -> ALL FOUR FUSE!)
        check_case("nest_lin_of_mirror_both_join", &seed, outer, [0., -15., 20.], [-5., -15., 20.], UP, &|doc| {
            doc.begin_group();
            let a = doc.set_mirror(inner, Plane3::Yz, -30., true);
            let b = doc.set_pattern(outer, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 });
            doc.end_group();
            a && b
        });
    }

    // 5. Nested: Circular (inner, 90 deg, count 2 -> 45 deg, count 3) inside Mirror (outer, XZ plane y=0 -> copy at y=+15/+20!)
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let inner = seed.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 45., count: 2 }).unwrap();
        if seed.item(inner).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(inner, false)); }
        let outer = seed.mirror_with_mode(inner, Plane3::Xz, 0., true, false).unwrap();
        let p_in = turn_z([-20., -15., 20.], 45.);
        let from = [p_in[0], -p_in[1], 20.]; // mirrored across y=0
        let p_to = turn_z([-20., -15., 20.], 22.5);
        let to = [p_to[0], -p_to[1], 20.];
        check_case("nest_mirror_of_circ_inner_join", &seed, outer, from, to, UP, &|doc| {
            doc.set_pattern(inner, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 45., count: 3 })
        });
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    println!("SIDE_LINEAR_NESTED\tpass={pass}\tfail={fail}");
}

fn run_side_exactone(out_path: &Path) {
    let mut lines = vec!["case\trow\tstatus\tdetail".to_string()];

    // 1. Mirror about plane of symmetry: start with boss at (-20,-15), mirror at x=0 (apart, copy at (+20,-15)).
    // Pick copy top at (+20,-15), then move mirror plane to x=-20 (plane of symmetry of boss! Copy coincides with original!).
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let m = mesh_ok(&seed, r);
        for row in ROWS {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [20., -15., 20.], UP);
            assert!(d.set_mirror(r, Plane3::Yz, -20., true));
            let base = if matches!(row, RowKind::Sketch | RowKind::Plane) { None } else { Some(r) };
            let res = measure_doc(&d, base, root);
            lines.push(format!("mirror_symmetry\t{row:?}\tMEASURED\t{res}"));
        }
    }

    // 2. Pattern spacing=0 or angle=360/720 refused?
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r_lin = seed.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap();
        let zero_ok = seed.set_pattern(r_lin, PatternKind::Linear { axis: Axis::X, spacing: 0., count: 2 });
        let tiny_ok = seed.set_pattern(r_lin, PatternKind::Linear { axis: Axis::X, spacing: 1e-9, count: 2 });
        lines.push(format!("linear_spacing_0\tN/A\tAPI\tset_pattern(0)={zero_ok} set_pattern(1e-9)={tiny_ok}"));

        let (mut seed2, b2, _) = plate_with_boss(false);
        let r_circ = seed2.pattern(b2, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 90., count: 3 }).unwrap();
        let a720 = seed2.set_pattern(r_circ, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 720., count: 3 });
        let a360 = seed2.set_pattern(r_circ, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 3 });
        lines.push(format!("circ_angle_bounds\tN/A\tAPI\tset_pattern(720)={a720} set_pattern(360)={a360}"));

        // Near-360 partial sweep where last copy almost coincides with first! e.g. angle = 359.999999, count = 3 (step 179.9999995, copy 3 at 359.999999 on top of copy 1!)
        let (mut seed3, b3, _) = plate_with_boss(false);
        let r3 = seed3.pattern(b3, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 180., count: 3 }).unwrap();
        if seed3.item(r3).unwrap().kind.whole_body() == Some(true) { assert!(seed3.set_whole_body(r3, false)); }
        let m3 = mesh_ok(&seed3, r3);
        let p_c3 = turn_z([-20., -15., 20.], 180.); // (20, 15, 20)
        for (ang_label, ang) in [("359.99", 359.99), ("359.9999", 359.9999), ("359.999999", 359.999999)] {
            for row in [RowKind::Sketch, RowKind::Hole, RowKind::Extrude] {
                let mut d = Document::from_json(&seed3.to_json()).unwrap();
                let root = row.make_on(&mut d, r3, &m3, p_c3, UP);
                let ok = d.set_pattern(r3, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: ang, count: 3 });
                let res = if ok { measure_doc(&d, Some(r3), root) } else { "REFUSED".into() };
                lines.push(format!("circ_near360_{ang_label}\t{row:?}\tMEASURED\tok={ok} {res}"));
            }
        }
    }

    // 3. Split-joined face: boss with a through-groove splitting its top into TWO coplanar faces.
    // Mirror keep=false (2 top pieces on copy), pick one piece, then tick keep=true so BOTH pieces fuse with original's 2 pieces!
    // Contributor (boss, top, mirror=1) now contributes to TWO joined faces -> joined_faces maps it to None!
    {
        let (mut seed, b, _) = plate_with_boss(false);
        // Cut a 2mm wide groove along X across the boss top at y=-15 (splitting top into y∈[-20,-16] and y∈[-14,-10])
        let m0 = mesh_ok(&seed, b);
        let face = m0.face_at([-20., -15., 20.], UP).unwrap();
        let (name, grid, plane) = m0.sketch_support(face as usize).unwrap();
        let frame = m0.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let (u, v, _) = frame.axes();
        let center = [u, v].map(|a| (0..3).map(|i| a[i] * ([-20., -15., 20.][i] - frame.position[i])).sum());
        let s = seed.add_sketch(plane);
        seed.attach_sketch(s, b, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        seed.try_sketch_add(s, Outline::Rect { center, size: [12., 2.] }).unwrap();
        let grooved = seed.extrude_on_body(CombineMode::Cut, b, s, -3.).unwrap().0;

        // Mirror grooved boss (whole_body=false? wait: if we mirror grooved boss, mirror of a Cut only mirrors Cut; use standalone grooved boss with whole_body=true!)
        let (mut sb, b2) = standalone_boss();
        let m1 = mesh_ok(&sb, b2);
        let f1 = m1.face_at([-20., -15., 20.], UP).unwrap();
        let (n1, g1, pl1) = m1.sketch_support(f1 as usize).unwrap();
        let fr1 = m1.resolve_sketch_plane(&n1, &g1, pl1).unwrap();
        let (u1, v1, _) = fr1.axes();
        let c1 = [u1, v1].map(|a| (0..3).map(|i| a[i] * ([-20., -15., 20.][i] - fr1.position[i])).sum());
        let s1 = sb.add_sketch(pl1);
        sb.attach_sketch(s1, b2, n1, g1, pl1, (fr1.position, fr1.rotation)).unwrap();
        sb.try_sketch_add(s1, Outline::Rect { center: c1, size: [12., 2.] }).unwrap();
        let gboss = sb.extrude_on_body(CombineMode::Cut, b2, s1, -3.).unwrap().0;
        let _ = grooved;

        let r = sb.mirror_with_mode(gboss, Plane3::Yz, -15., false, true).unwrap();
        let mg = mesh_ok(&sb, r);
        // Pick the upper top piece of copy at (-10, -12, 20)
        for row in ROWS {
            let mut d = Document::from_json(&sb.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &mg, [-10., -12., 20.], UP);
            let base = if matches!(row, RowKind::Sketch | RowKind::Plane) { None } else { Some(r) };
            let before = measure_doc(&d, base, root);
            assert!(d.set_mirror(r, Plane3::Yz, -15., true));
            let after = measure_doc(&d, base, root);
            lines.push(format!("split_two_joined_faces\t{row:?}\tMEASURED\tbefore=[{before}] after=[{after}]"));
        }
    }

    // 4. Mirror about plane of symmetry where boss is symmetric AND also a non-symmetric pick at (-18, -15) reflected to (-22, -15):
    // Verify it moves to the reflected point (-22,-15) (which IS copy 1's point) rather than staying at (-18,-15)!
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let m = mesh_ok(&seed, r);
        // Original boss is [-25,-15]. Copy is [+15,+25]. Pick off-center on copy at (18, -15, 20) (which is 2mm inward from copy center 20, i.e., mirror of -18!).
        // Move mirror plane from x=0 to x=-20: copy of (-18,-15) is at 2*(-20) - (-18) = -22!
        for row in [RowKind::Extrude, RowKind::Hole] {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [18., -15., 20.], UP);
            assert!(d.set_mirror(r, Plane3::Yz, -20., true));
            let base = if matches!(row, RowKind::Sketch | RowKind::Plane) { None } else { Some(r) };
            let res = measure_doc(&d, base, root);
            lines.push(format!("mirror_sym_offcenter\t{row:?}\tMEASURED\t{res}"));
        }
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    println!("SIDE_EXACTONE\trows={}", lines.len() - 1);
}

fn run_side_priority(out_path: &Path) {
    let mut lines = vec!["case\trow\tstep\tstatus\tdetail".to_string()];
    let mut pass = 0usize;
    let mut fail = 0usize;

    // 1. Circular: apart (90 deg, 4) -> join (80 deg) -> part (120 deg) -> join (70 deg) -> Undo x3 -> Redo x3 -> Reopen
    let (mut seed, b, _) = plate_with_boss(true);
    let m0 = mesh_ok(&seed, b);
    let axis = m0.face_at([5., 0., 15.], [1., 0., 0.]).unwrap();
    let aname = m0.face_name(axis as usize).unwrap().clone();
    let r = seed.pattern_about_pick(b, 90., 4, aname).unwrap();
    if seed.item(r).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(r, false)); }
    let m = mesh_ok(&seed, r);
    let p_at = |ang: f64| turn_z([-20., -15., 20.], ang);

    for row in ROWS {
        let mut d = Document::from_json(&seed.to_json()).unwrap();
        let root = row.make_on(&mut d, r, &m, p_at(90.), UP);
        let s0 = d.to_json();
        let steps: &[(&str, Option<f64>, f64)] = &[
            ("join_80", Some(80.), 80.),
            ("part_120", Some(120.), 120.),
            ("join_70", Some(70.), 70.),
            ("undo_to_120", None, 120.),
            ("undo_to_80", None, 80.),
            ("undo_to_90", None, 90.),
        ];
        for &(label, set_ang, exp_ang) in steps {
            if let Some(a) = set_ang {
                assert!(d.set_pattern(r, PatternKind::CircularPick { angle: a, count: 4 }));
            } else {
                assert!(d.undo());
            }
            match row.verify(&d, r, root, p_at(exp_ang), UP) {
                Ok((vol, at)) => { pass += 1; lines.push(format!("circ_cycle\t{row:?}\t{label}\tOK\tvol={vol:.6} at=({:.4},{:.4},{:.4})", at[0], at[1], at[2])); }
                Err(e) => { fail += 1; lines.push(format!("circ_cycle\t{row:?}\t{label}\tFAIL\t{e}")); }
            }
        }
        if d.to_json() != s0 {
            fail += 1;
            lines.push(format!("circ_cycle\t{row:?}\tundo_bytes\tFAIL\tbytes mismatch"));
        }
        for &(label, exp_ang) in &[("redo_80", 80.), ("redo_120", 120.), ("redo_70", 70.)] {
            assert!(d.redo());
            match row.verify(&d, r, root, p_at(exp_ang), UP) {
                Ok((vol, at)) => { pass += 1; lines.push(format!("circ_cycle\t{row:?}\t{label}\tOK\tvol={vol:.6} at=({:.4},{:.4},{:.4})", at[0], at[1], at[2])); }
                Err(e) => { fail += 1; lines.push(format!("circ_cycle\t{row:?}\t{label}\tFAIL\t{e}")); }
            }
        }
        let reopened = Document::from_json(&d.to_json()).unwrap();
        match row.verify(&reopened, r, root, p_at(70.), UP) {
            Ok((vol, at)) => { pass += 1; lines.push(format!("circ_cycle\t{row:?}\treopen_70\tOK\tvol={vol:.6} at=({:.4},{:.4},{:.4})", at[0], at[1], at[2])); }
            Err(e) => { fail += 1; lines.push(format!("circ_cycle\t{row:?}\treopen_70\tFAIL\t{e}")); }
        }
    }

    // 2. Direct-name priority: Mirror keep=false (apart) -> keep=true (joined) -> keep=false (apart) -> move offset -> keep=true (joined)
    // Plus check: pick on original (instance 0 / direct name) is never rerouted!
    {
        let (mut s2, b2, _) = plate_with_boss(false);
        let r2 = s2.mirror_with_mode(b2, Plane3::Yz, -15., false, false).unwrap();
        let m2 = mesh_ok(&s2, r2);
        for row in ROWS {
            let mut d = Document::from_json(&s2.to_json()).unwrap();
            let root = row.make_on(&mut d, r2, &m2, [-10., -15., 20.], UP);
            for (lbl, off, keep, exp_x) in [
                ("join_m15", -15., true, -10.),
                ("part_keep_off", -15., false, -10.),
                ("part_x0_keep_on", 0., true, 20.),
                ("join_m17_keep_on", -17., true, -14.),
            ] {
                assert!(d.set_mirror(r2, Plane3::Yz, off, keep));
                match row.verify(&d, r2, root, [exp_x, -15., 20.], UP) {
                    Ok((vol, at)) => { pass += 1; lines.push(format!("mirror_cycle\t{row:?}\t{lbl}\tOK\tvol={vol:.6} at=({:.4},{:.4},{:.4})", at[0], at[1], at[2])); }
                    Err(e) => { fail += 1; lines.push(format!("mirror_cycle\t{row:?}\t{lbl}\tFAIL\t{e}")); }
                }
            }
        }
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    println!("SIDE_PRIORITY\tpass={pass}\tfail={fail}");
}

fn run_side_damaged(out_path: &Path) {
    let mut lines = vec!["case\trow\tdamage\tstatus\tdetail".to_string()];
    let mut pass = 0usize;
    let mut fail = 0usize;

    // Case 1: single Mirror joined face (Keep=true at x=-15)
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.mirror_with_mode(b, Plane3::Yz, -15., false, false).unwrap();
        let m = mesh_ok(&seed, r);
        for row in ROWS {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [-10., -15., 20.], UP);
            assert!(d.set_mirror(r, Plane3::Yz, -15., true));
            let text = d.to_json();
            let mark = format!(r#""fixed_to":[{r}]"#);
            assert!(text.contains(&mark), "expected {mark}");
            for (tag, repl) in [
                ("foreign_add", format!(r#""fixed_to":[{r}, 999]"#)),
                ("foreign_only", r#""fixed_to":[999]"#.to_string()),
                ("dup", format!(r#""fixed_to":[{r}, {r}]"#)),
                ("empty", r#""fixed_to":[]"#.to_string()),
                ("string_id", r#""fixed_to":["1"]"#.to_string()),
            ] {
                let dmg = text.replace(&mark, &repl);
                let res = Document::from_json(&dmg);
                if matches!(row, RowKind::Plane) {
                    if let Err(err) = res {
                        pass += 1;
                        lines.push(format!("single_joined\t{row:?}\t{tag}\tOK_REFUSED\t{err}"));
                    } else {
                        fail += 1;
                        lines.push(format!("single_joined\t{row:?}\t{tag}\tFAIL_OPENED\tshould refuse Plane"));
                    }
                } else {
                    match res {
                        Ok(opened) => {
                            let notes = opened.open_notes().join(" | ");
                            let has_mark_after = opened.to_json().contains("fixed_to");
                            let meas = measure_doc(&opened, Some(r), root);
                            if !notes.is_empty() && !has_mark_after {
                                // Check it stayed at (-10,-15) (saved plane / stored point), never jumped elsewhere!
                                let ok_pos = match row.verify(&opened, r, root, [-10., -15., 20.], UP) {
                                    Ok(_) => true,
                                    Err(_) => false,
                                };
                                if ok_pos {
                                    pass += 1;
                                    lines.push(format!("single_joined\t{row:?}\t{tag}\tOK_NOTICE\tnotes=[{notes}] {meas}"));
                                } else {
                                    fail += 1;
                                    lines.push(format!("single_joined\t{row:?}\t{tag}\tFAIL_POS\tnotes=[{notes}] {meas}"));
                                }
                            } else {
                                fail += 1;
                                lines.push(format!("single_joined\t{row:?}\t{tag}\tFAIL_NO_NOTICE\tnotes=[{notes}] mark_after={has_mark_after} {meas}"));
                            }
                        }
                        Err(e) => {
                            fail += 1;
                            lines.push(format!("single_joined\t{row:?}\t{tag}\tFAIL_ERR\t{e}"));
                        }
                    }
                }
            }
        }
    }

    // Case 2: nested joined face (inner Linear + outer Mirror, BOTH joined! fixed_to has 2 ids)
    {
        let mut seed = Document::new();
        let s = seed.add_sketch(Plane::Xy);
        seed.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100.; 2] }).unwrap();
        let base = seed.extrude(s, 10.).unwrap();
        let b = square_on(&mut seed, base, [-35., -15., 10.], UP, 10., 10., CombineMode::Union);
        let inner = seed.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if seed.item(inner).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(inner, false)); }
        let outer = seed.mirror_with_mode(inner, Plane3::Yz, 0., true, false).unwrap();
        let m = mesh_ok(&seed, outer);
        for row in ROWS {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, outer, &m, [20., -15., 20.], UP);
            // Join both inner and outer -> copy moves to (-15, -15, 20)!
            assert!(d.set_pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }));
            assert!(d.set_mirror(outer, Plane3::Yz, -20., true));
            let text = d.to_json();
            let mark = format!(r#""fixed_to":[{inner}, {outer}]"#);
            let mark_alt = format!(r#""fixed_to":[{outer}, {inner}]"#);
            let actual_mark = if text.contains(&mark) { mark } else { assert!(text.contains(&mark_alt)); mark_alt };
            // First test reversed order (MUST be valid!)
            let rev = if actual_mark.contains(&format!("[{inner},")) {
                format!(r#""fixed_to":[{outer}, {inner}]"#)
            } else {
                format!(r#""fixed_to":[{inner}, {outer}]"#)
            };
            {
                let d_rev = Document::from_json(&text.replace(&actual_mark, &rev)).unwrap();
                let ok_rev = d_rev.open_notes().is_empty() && row.verify(&d_rev, outer, root, [-15., -15., 20.], UP).is_ok();
                if ok_rev {
                    pass += 1;
                    lines.push(format!("nested_joined\t{row:?}\treversed_valid\tOK\tnotes=empty"));
                } else {
                    fail += 1;
                    lines.push(format!("nested_joined\t{row:?}\treversed_valid\tFAIL\tnotes={:?}", d_rev.open_notes()));
                }
            }
            for (tag, repl) in [
                ("cut_inner_only", format!(r#""fixed_to":[{inner}]"#)),
                ("cut_outer_only", format!(r#""fixed_to":[{outer}]"#)),
                ("add_foreign", format!(r#""fixed_to":[{inner}, {outer}, 999]"#)),
            ] {
                let dmg = text.replace(&actual_mark, &repl);
                let res = Document::from_json(&dmg);
                if matches!(row, RowKind::Plane) {
                    if let Err(err) = res {
                        pass += 1;
                        lines.push(format!("nested_joined\t{row:?}\t{tag}\tOK_REFUSED\t{err}"));
                    } else {
                        fail += 1;
                        lines.push(format!("nested_joined\t{row:?}\t{tag}\tFAIL_OPENED\tshould refuse Plane"));
                    }
                } else {
                    match res {
                        Ok(opened) => {
                            let notes = opened.open_notes().join(" | ");
                            let has_mark_after = opened.to_json().contains("fixed_to");
                            let meas = measure_doc(&opened, Some(outer), root);
                            // Note: saved plane / stored point was at the MADE position [20,-15,20] (since attach_sketch/hole stored the initial pose when created before the move!).
                            // Wait: what matters is it produces the unreadable-name notice, drops fixed_to, and does NOT silently use a partial frame!
                            if !notes.is_empty() && !has_mark_after {
                                pass += 1;
                                lines.push(format!("nested_joined\t{row:?}\t{tag}\tOK_NOTICE\tnotes=[{notes}] {meas}"));
                            } else {
                                fail += 1;
                                lines.push(format!("nested_joined\t{row:?}\t{tag}\tFAIL\tnotes=[{notes}] mark_after={has_mark_after} {meas}"));
                            }
                        }
                        Err(e) => {
                            fail += 1;
                            lines.push(format!("nested_joined\t{row:?}\t{tag}\tFAIL_ERR\t{e}"));
                        }
                    }
                }
            }
        }
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    println!("SIDE_DAMAGED\tpass={pass}\tfail={fail}");
}

fn lawf_gen(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    let mut index = Vec::new();
    let mut save = |idx: usize, name: &str, d: &Document, base: ItemId, root: ItemId| {
        let fname = format!("{idx:02}-{name}.solid");
        fs::write(dir.join(&fname), d.to_json()).unwrap();
        index.push(format!("{fname}\t{base}\t{root}"));
    };
    let mut n = 0usize;

    // 1-5: Mirror apart (x=0, keep=true), 5 rows on copy
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let m = mesh_ok(&seed, r);
        for row in ROWS {
            n += 1;
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [20., -15., 20.], UP);
            save(n, &format!("mirror_apart_{row:?}"), &d, r, root);
        }
    }
    // 6-10: Mirror JOINED (x=-15, keep=true, fused top!), 5 rows picked on joined face
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.mirror_with_mode(b, Plane3::Yz, -15., true, false).unwrap();
        let m = mesh_ok(&seed, r);
        for row in ROWS {
            n += 1;
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [-10., -15., 20.], UP);
            save(n, &format!("mirror_joined_{row:?}"), &d, r, root);
        }
    }
    // 11-15: Mirror apart -> keep toggled to joined (x=-15, keep=false -> made -> keep=true)
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.mirror_with_mode(b, Plane3::Yz, -15., false, false).unwrap();
        let m = mesh_ok(&seed, r);
        for row in ROWS {
            n += 1;
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [-10., -15., 20.], UP);
            assert!(d.set_mirror(r, Plane3::Yz, -15., true));
            save(n, &format!("mirror_became_joined_{row:?}"), &d, r, root);
        }
    }
    // 16-20: Circular JOINED (6 bosses over 30 deg), 5 rows picked on last boss's joined top
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 30., count: 6 }).unwrap();
        if seed.item(r).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(r, false)); }
        let m = mesh_ok(&seed, r);
        let p = turn_z([-20., -15., 20.], 30.);
        for row in ROWS {
            n += 1;
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, p, UP);
            save(n, &format!("circ_joined_{row:?}"), &d, r, root);
        }
    }
    // 21-25: Circular apart (90 deg, 4) -> joined (80 deg), 5 rows
    {
        let (mut seed, b, _) = plate_with_boss(true);
        let m0 = mesh_ok(&seed, b);
        let ax = m0.face_at([5., 0., 15.], [1., 0., 0.]).unwrap();
        let an = m0.face_name(ax as usize).unwrap().clone();
        let r = seed.pattern_about_pick(b, 90., 4, an).unwrap();
        if seed.item(r).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(r, false)); }
        let m = mesh_ok(&seed, r);
        for row in ROWS {
            n += 1;
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [15., -20., 20.], UP);
            assert!(d.set_pattern(r, PatternKind::CircularPick { angle: 80., count: 4 }));
            save(n, &format!("circ_became_joined_{row:?}"), &d, r, root);
        }
    }
    // 26-28: Linear 1D joined (spacing=10, count=3): Sketch, Hole, Extrude
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }).unwrap();
        if seed.item(r).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(r, false)); }
        let m = mesh_ok(&seed, r);
        for row in [RowKind::Sketch, RowKind::Hole, RowKind::Extrude] {
            n += 1;
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [-10., -15., 20.], UP);
            save(n, &format!("lin1d_joined_{row:?}"), &d, r, root);
        }
    }
    // 29-30: Linear 2D joined (spacing 10x10, 2x2): Cut & Plane
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.pattern(b, PatternKind::LinearGrid {
            axis: Some(Axis::X), spacing: 10., count: 2,
            second: PatternDirection { axis: Axis::Y, spacing: 10., count: 2 },
        }).unwrap();
        if seed.item(r).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(r, false)); }
        let m = mesh_ok(&seed, r);
        for row in [RowKind::Cut, RowKind::Plane] {
            n += 1;
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [-10., -5., 20.], UP);
            save(n, &format!("lin2d_joined_{row:?}"), &d, r, root);
        }
    }
    // 31-32: Mirror deleted alone (legacy main doc!) -> check sentence stays identical!
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let m = mesh_ok(&seed, r);
        for row in [RowKind::Sketch, RowKind::Hole] {
            n += 1;
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [20., -15., 20.], UP);
            d.delete_rows(&[r], &HashSet::new()).unwrap();
            save(n, &format!("mirror_deleted_legacy_{row:?}"), &d, b, root);
        }
    }

    fs::write(dir.join("index.tsv"), index.join("\n") + "\n").unwrap();
    println!("LAWF_GEN\tcount={n}");
}

fn lawf_check(dir: &Path, out_path: &Path) {
    let idx = fs::read_to_string(dir.join("index.tsv")).unwrap();
    let mut lines = vec!["file\tbytes_eq\topen_notes\tresult".to_string()];
    for line in idx.lines() {
        let parts: Vec<_> = line.split('\t').collect();
        let fname = parts[0];
        let base: ItemId = parts[1].parse().unwrap();
        let root: ItemId = parts[2].parse().unwrap();
        let orig = fs::read_to_string(dir.join(fname)).unwrap();
        let doc = Document::from_json(&orig).unwrap();
        let saved = doc.to_json();
        let bytes_eq = saved == orig;
        let notes = doc.open_notes().join(" | ");
        let meas = measure_doc(&doc, Some(base), root);
        lines.push(format!("{fname}\t{bytes_eq}\t{notes}\t{meas}"));
    }
    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    println!("LAWF_CHECK\trows={}", lines.len() - 1);
}

fn run_side_b(out_path: &Path) {
    let mut lines = vec!["case\trow\taction\tstatus\tdetail".to_string()];

    // Helper for Mirror, Linear1D, Linear2D, Circular
    let make_rep = |kind: &str| -> (Document, ItemId, ItemId, P3) {
        let (mut d, b, _) = plate_with_boss(false);
        match kind {
            "mirror" => {
                let r = d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
                (d, b, r, [20., -15., 20.])
            }
            "lin1d" => {
                let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
                if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
                (d, b, r, [20., -15., 20.])
            }
            "lin2d" => {
                let r = d.pattern(b, PatternKind::LinearGrid {
                    axis: Some(Axis::X), spacing: 20., count: 2,
                    second: PatternDirection { axis: Axis::Y, spacing: 20., count: 2 },
                }).unwrap();
                if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
                (d, b, r, [0., 5., 20.])
            }
            "circ" => {
                let r = d.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 90., count: 4 }).unwrap();
                if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
                (d, b, r, [15., -20., 20.])
            }
            _ => unreachable!(),
        }
    };

    for kind in ["mirror", "lin1d", "lin2d", "circ"] {
        let (seed, b, r, pt) = make_rep(kind);
        let m = mesh_ok(&seed, r);
        for row in ROWS {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, pt, UP);
            let before_json = d.to_json();

            let base_live = if matches!(row, RowKind::Sketch | RowKind::Plane) { None } else { Some(r) };
            let base_gone = if matches!(row, RowKind::Sketch | RowKind::Plane) { None } else { Some(b) };
            // 1. Suppress repeat
            assert!(d.set_suppressed(r, true));
            let s_sup = measure_doc(&d, base_gone, root);
            lines.push(format!("{kind}\t{row:?}\tsuppress\tMEASURED\t{s_sup}"));

            // 2. Resume repeat
            assert!(d.set_suppressed(r, false));
            let s_res = measure_doc(&d, base_live, root);
            lines.push(format!("{kind}\t{row:?}\tresume\tMEASURED\t{s_res}"));

            // 3. Delete repeat alone
            d.delete_rows(&[r], &HashSet::new()).unwrap();
            let s_del = measure_doc(&d, base_gone, root);
            lines.push(format!("{kind}\t{row:?}\tdelete_alone\tMEASURED\t{s_del}"));
            // Reopen after delete
            let del_txt = d.to_json();
            let reopened = Document::from_json(&del_txt).unwrap();
            let s_del_reopen = measure_doc(&reopened, base_gone, root);
            lines.push(format!("{kind}\t{row:?}\tdelete_reopen\tMEASURED\tbytes_eq={} {s_del_reopen}", reopened.to_json() == del_txt));

            // 4. Undo delete -> must match before_json!
            assert!(d.undo());
            let s_undo = measure_doc(&d, base_live, root);
            lines.push(format!("{kind}\t{row:?}\tundo_delete\tMEASURED\tbytes_eq={} {s_undo}", d.to_json() == before_json));

            // 5. Delete with dependents
            let plan = d.delete_plan(&[r], &HashSet::new()).unwrap();
            d.delete_planned(&plan).unwrap();
            let s_with = measure_doc(&d, None, b);
            lines.push(format!("{kind}\t{row:?}\tdelete_with_deps\tMEASURED\tn_deps={} item_gone={} {s_with}", plan.built_on.len(), d.item(root).is_none()));
        }

        // Unmarked rows: Fillet & Chamfer & Shell on copy
        {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            // Edge on copy top: pt + [5, 0, 0]
            let e_pt = [pt[0] + 5., pt[1], 20.];
            let f = d.fillet(r, 1., vec![e_pt]).unwrap();
            let m_pre = mesh_ok(&d, r);
            if let Some(ei) = m_pre.edge_at(e_pt) {
                if let Some(en) = m_pre.edge_name(ei as usize) {
                    d.set_pick_names(f, vec![Some(en)]);
                }
            }
            d.delete_rows(&[r], &HashSet::new()).unwrap();
            let s_fil = measure_doc(&d, Some(b), f);
            lines.push(format!("{kind}\tFillet_unmarked\tdelete_alone\tMEASURED\t{s_fil}"));
        }
        {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let face_i = m.face_at(pt, UP).unwrap() as usize;
            let fn_opt = m.face_name(face_i).cloned();
            let sh = d.shell(r, 1., Some(FacePick { point: pt, normal: UP })).unwrap();
            if let Some(fnm) = fn_opt {
                d.set_pick_names(sh, vec![Some(fnm)]);
            }
            d.delete_rows(&[r], &HashSet::new()).unwrap();
            let s_sh = measure_doc(&d, Some(b), sh);
            lines.push(format!("{kind}\tShell_unmarked\tdelete_alone\tMEASURED\t{s_sh}"));
        }
    }

    // Nested repeat: delete inner alone, and delete outer alone!
    {
        let mut seed = Document::new();
        let s = seed.add_sketch(Plane::Xy);
        seed.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100.; 2] }).unwrap();
        let base = seed.extrude(s, 10.).unwrap();
        let b = square_on(&mut seed, base, [-35., -15., 10.], UP, 10., 10., CombineMode::Union);
        let inner = seed.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        if seed.item(inner).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(inner, false)); }
        let outer = seed.mirror_with_mode(inner, Plane3::Yz, 0., true, false).unwrap();
        let m = mesh_ok(&seed, outer);
        for (del_tag, del_ids) in [("del_outer", vec![outer]), ("del_inner", vec![inner]), ("del_both", vec![outer, inner])] {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = RowKind::Extrude.make_on(&mut d, outer, &m, [20., -15., 20.], UP);
            match d.delete_rows(&del_ids, &HashSet::new()) {
                Ok(_) => {
                    let res = measure_doc(&d, Some(b), root);
                    lines.push(format!("nested\tExtrude\t{del_tag}\tMEASURED\t{res}"));
                }
                Err(msg) => {
                    lines.push(format!("nested\tExtrude\t{del_tag}\tREFUSED\t{msg}"));
                }
            }
        }
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    println!("SIDE_B\trows={}", lines.len() - 1);
}

fn run_side_doors(out_path: &Path) {
    let mut lines = vec!["door\tstage\tstatus\tdetail".to_string()];

    // 1. SketchHoles (Hole from a sketch of circles/points on copy's top, then join via Keep=true!)
    {
        let (mut d, b, _) = plate_with_boss(false);
        let r = d.mirror_with_mode(b, Plane3::Yz, -15., false, false).unwrap();
        let m = mesh_ok(&d, r);
        let face = m.face_at([-10., -15., 20.], UP).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(face).unwrap();
        let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let (u, v, _) = frame.axes();
        let to_2d = |p: P3| [u, v].map(|a| (0..3).map(|i| a[i] * (p[i] - frame.position[i])).sum());
        let s = d.add_sketch(plane);
        d.attach_sketch(s, r, name, grid, plane, (frame.position, frame.rotation)).unwrap();
        // Two circles in sketch (or two points for hole_at_sketch_points)
        d.try_sketch_add(s, Outline::Circle { center: to_2d([-12., -15., 20.]), radius: 1. }).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: to_2d([-8., -15., 20.]), radius: 1. }).unwrap();
        let cut_circles = d.extrude_on_body(CombineMode::Cut, r, s, -2.).unwrap().0;
        let before = measure_doc(&d, Some(r), cut_circles);
        assert!(d.set_mirror(r, Plane3::Yz, -15., true));
        let after = measure_doc(&d, Some(r), cut_circles);
        lines.push(format!("sketch_circles_cut\tjoin\tMEASURED\tbefore=[{before}] after=[{after}]"));

        // Also hole_at_sketch_points (SketchHoles) on copy's top, then join!
        let (mut d2, b2, _) = plate_with_boss(false);
        let r2 = d2.mirror_with_mode(b2, Plane3::Yz, -15., false, false).unwrap();
        let m2 = mesh_ok(&d2, r2);
        let f2 = m2.face_at([-10., -15., 20.], UP).unwrap() as usize;
        let (n2, g2, pl2) = m2.sketch_support(f2).unwrap();
        let fr2 = m2.resolve_sketch_plane(&n2, &g2, pl2).unwrap();
        let (u2, v2, _) = fr2.axes();
        let to2 = |p: P3| [u2, v2].map(|a| (0..3).map(|i| a[i] * (p[i] - fr2.position[i])).sum());
        let s2 = d2.add_sketch(pl2);
        d2.attach_sketch(s2, r2, n2, g2, pl2, (fr2.position, fr2.rotation)).unwrap();
        d2.sketch_add_point(s2, to2([-12., -15., 20.]), &[]).unwrap();
        d2.sketch_add_point(s2, to2([-8., -15., 20.]), &[]).unwrap();
        let sh = d2.hole_at_sketch_points(r2, s2, Default::default(), 2., Some(2.)).unwrap();
        let b_sh = measure_doc(&d2, Some(r2), sh);
        assert!(d2.set_mirror(r2, Plane3::Yz, -15., true));
        let a_sh = measure_doc(&d2, Some(r2), sh);
        lines.push(format!("sketch_holes_points\tjoin\tMEASURED\tbefore=[{b_sh}] after=[{a_sh}]"));
    }

    // 2. HoleToNext on copy's top, then join! (Use standalone boss so Up to Next exits bottom at z=0, depth 20!)
    {
        let (mut d, b) = standalone_boss();
        let r = d.mirror_with_mode(b, Plane3::Yz, -15., false, true).unwrap();
        let m = mesh_ok(&d, r);
        let face = m.face_at([-10., -15., 20.], UP).unwrap() as usize;
        let (hit, name) = m.anchored_hole_entry(m.face_name(face).unwrap(), FacePick { point: [-10., -15., 20.], normal: UP }).unwrap();
        let h = d.hole(r, 2., None, hit).unwrap();
        d.set_pick_names(h, vec![Some(name)]);
        assert!(d.set_hole_to_next(h, true));
        let b_hn = measure_doc(&d, Some(r), h);
        assert!(d.set_mirror(r, Plane3::Yz, -15., true));
        let a_hn = measure_doc(&d, Some(r), h);
        // Expected: dv = -20*pi ≈ -62.831853, at=(-10, -15, 10)
        lines.push(format!("hole_to_next\tjoin\tMEASURED\tbefore=[{b_hn}] after=[{a_hn}]"));
    }

    // 3. RadialHole on a mirrored/patterned cylinder boss, then join (coaxial / overlapping)!
    {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100.; 2] }).unwrap();
        let base = d.extrude(s, 10.).unwrap();
        let sc = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(sc, Outline::Circle { center: [-20., -15.], radius: 5. }).unwrap();
        let cyl = d.extrude_on_body(CombineMode::Union, base, sc, 20.).unwrap().0;
        // Mirror across YZ at x=0 (apart: copy cylinder centered at (20,-15), radius 5, z in [10,30])
        let r = d.mirror_with_mode(cyl, Plane3::Yz, 0., true, false).unwrap();
        let m = mesh_ok(&d, r);
        let hit_pt = [25., -15., 20.];
        let f_cyl = m.face_at(hit_pt, [1., 0., 0.]).unwrap();
        let pick = m.cylinder_hole_pick(MeshHit {
            part: MeshPart::Face(f_cyl),
            point: hit_pt,
            normal: [1., 0., 0.],
        }).unwrap().unwrap();
        let rh = d.hole_on_cylinder(r, pick, 2.).unwrap();
        let b_rh = measure_doc(&d, Some(r), rh);
        // Move mirror plane to x=-20 (coaxial! original and copy cylinders fuse into one!)
        assert!(d.set_mirror(r, Plane3::Yz, -20., true));
        let a_rh_sym = measure_doc(&d, Some(r), rh);
        // Move mirror plane to x=-16 (overlapping cylinders, intersecting!)
        assert!(d.set_mirror(r, Plane3::Yz, -16., true));
        let a_rh_ov = measure_doc(&d, Some(r), rh);
        lines.push(format!("radial_hole_mirror\tsym_and_ov\tMEASURED\tbefore=[{b_rh}] sym=[{a_rh_sym}] ov=[{a_rh_ov}]"));

        // Also Linear Pattern along Z (coaxial stacking of cylinders!)
        let mut d2 = Document::new();
        let s2 = d2.add_sketch(Plane::Xy);
        d2.try_sketch_add(s2, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let cyl2 = d2.extrude(s2, 10.).unwrap();
        let r2 = d2.pattern(cyl2, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        let m2 = mesh_ok(&d2, r2);
        let hp2 = [5., 0., 25.];
        let fc2 = m2.face_at(hp2, [1., 0., 0.]).unwrap();
        let pk2 = m2.cylinder_hole_pick(MeshHit {
            part: MeshPart::Face(fc2),
            point: hp2,
            normal: [1., 0., 0.],
        }).unwrap().unwrap();
        let rh2 = d2.hole_on_cylinder(r2, pk2, 2.).unwrap();
        let b_rh2 = measure_doc(&d2, Some(r2), rh2);
        // Change Z spacing from 20 to 10 -> two coaxial cylinders FUSE into one 20mm tall cylinder!
        assert!(d2.set_pattern(r2, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 2 }));
        let a_rh2 = measure_doc(&d2, Some(r2), rh2);
        lines.push(format!("radial_hole_linz_fuse\tjoin\tMEASURED\tbefore=[{b_rh2}] after=[{a_rh2}]"));
    }

    // 4. Sketch, Extrude, Cut, Hole, Plane on copy's SIDE face (y=-10, normal +Y) which FUSES into one 20x10 side face when Keep=true at x=-15!
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.mirror_with_mode(b, Plane3::Yz, -15., false, false).unwrap();
        let m = mesh_ok(&seed, r);
        let side_at = [-10., -10., 15.];
        let side_n = [0., 1., 0.];
        for row in ROWS {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, side_at, side_n);
            let base = if matches!(row, RowKind::Sketch | RowKind::Plane) { None } else { Some(r) };
            let before = measure_doc(&d, base, root);
            assert!(d.set_mirror(r, Plane3::Yz, -15., true));
            let after = measure_doc(&d, base, root);
            let ver = row.verify(&d, r, root, side_at, side_n);
            lines.push(format!("side_face_mirror_{row:?}\tjoin\t{}\tbefore=[{before}] after=[{after}]", if ver.is_ok() { "OK" } else { "FAIL" }));
        }
    }

    // 5. Sketch, Extrude, Cut, Hole, Plane on copy's SIDE face in Linear Pattern (spacing 20 -> 10, side y=-10 fuses into 30x10!)
    {
        let (mut seed, b, _) = plate_with_boss(false);
        let r = seed.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        if seed.item(r).unwrap().kind.whole_body() == Some(true) { assert!(seed.set_whole_body(r, false)); }
        let m = mesh_ok(&seed, r);
        for row in ROWS {
            let mut d = Document::from_json(&seed.to_json()).unwrap();
            let root = row.make_on(&mut d, r, &m, [0., -10., 15.], [0., 1., 0.]); // copy 2 side face
            assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }));
            let ver = row.verify(&d, r, root, [-10., -10., 15.], [0., 1., 0.]);
            let after = measure_doc(&d, Some(r), root);
            lines.push(format!("side_face_lin1d_{row:?}\tjoin\t{}\t{after}", if ver.is_ok() { "OK" } else { "FAIL" }));
        }
    }

    // 6. Up to Face (ExtrusionEnd::UpToFace) on a copy's top face that joins!
    {
        let (mut d, b, _) = plate_with_boss(false);
        let r = d.mirror_with_mode(b, Plane3::Yz, -15., false, false).unwrap();
        let m = mesh_ok(&d, r);
        let copy_top_i = m.face_at([-10., -15., 20.], UP).unwrap() as usize;
        let copy_top_name = m.face_name(copy_top_i).unwrap().clone();
        // Sketch on plate top at (-10, 20, 10) extruding Up to Face = copy top (height 10!)
        let s = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [-10., 20.], size: [2.; 2] }).unwrap();
        let ext = d.extrude_on_body(CombineMode::Union, r, s, 5.).unwrap().0;
        d.set_extrusion_end(ext, ExtrusionEnd::UpToFace, Some(copy_top_name)).unwrap();
        let before = measure_doc(&d, Some(r), ext);
        assert!(d.set_mirror(r, Plane3::Yz, -15., true));
        let after = measure_doc(&d, Some(r), ext);
        lines.push(format!("up_to_face\tjoin\tMEASURED\tbefore=[{before}] after=[{after}]"));
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    println!("SIDE_DOORS\trows={}", lines.len() - 1);
}

fn run_changelog_ex(out_path: &Path) {
    let mut lines = vec!["step\tdetail".to_string()];
    let (mut d, b, _) = plate_with_boss(false);
    let r = d.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 30., count: 6 }).unwrap();
    if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
    let m = mesh_ok(&d, r);
    let last_30 = turn_z([-20., -15., 20.], 30.);
    let root = RowKind::Extrude.make_on(&mut d, r, &m, last_30, UP);
    let has_mark = d.to_json().contains("fixed_to");
    let at_30 = measure_doc(&d, Some(r), root);
    lines.push(format!("made_30deg\tmark={has_mark} last_boss=({:.6},{:.6}) {at_30}", last_30[0], last_30[1]));
    assert!(d.set_pattern(r, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 90., count: 6 }));
    let last_90 = turn_z([-20., -15., 20.], 90.);
    let at_90 = measure_doc(&d, Some(r), root);
    lines.push(format!("edited_90deg\tlast_boss=({:.6},{:.6}) {at_90}", last_90[0], last_90[1]));
    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    for l in &lines { println!("CHANGELOG\t{l}"); }
}

fn run_findings_probe(out_path: &Path, stocks_dir: &Path) {
    fs::create_dir_all(stocks_dir).unwrap();
    let mut lines = vec!["case\thand_at\tbefore\tafter\tafter_reopen".to_string()];

    // --- Finding 1: RadialHole on coaxial joined cylinders ---
    let make_cyl_doc = || -> (Document, ItemId) {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
        let c = d.extrude(s, 10.).unwrap();
        (d, c)
    };

    // R1: Linear Z count=2, spacing 20->10 (fuse) and 20->8 (overlap), upper=false, from_end=5
    for (tag, new_sp, hand_z) in [("rad_linz_c2_u0_fuse", 10., 15.), ("rad_linz_c2_u0_overlap", 8., 13.)] {
        let (mut d, c) = make_cyl_doc();
        let r = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 2 }).unwrap();
        if tag == "rad_linz_c2_u0_fuse" {
            fs::write(stocks_dir.join("F1-radial-linz.solid"), d.to_json()).unwrap();
        }
        let m = mesh_ok(&d, r);
        let hp = [5., 0., 25.];
        let fc = m.face_at(hp, [1., 0., 0.]).unwrap();
        let pk = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(fc), point: hp, normal: [1., 0., 0.] }).unwrap().unwrap();
        let rh = d.hole_on_cylinder(r, pk, 2.).unwrap();
        let before = measure_doc(&d, Some(r), rh);
        assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::Z, spacing: new_sp, count: 2 }));
        let after = measure_doc(&d, Some(r), rh);
        let re = Document::from_json(&d.to_json()).unwrap();
        let after_re = measure_doc(&re, Some(r), rh);
        lines.push(format!("{tag}\t(0,0,{hand_z:.1})\t{before}\t{after}\t{after_re}"));
    }

    // R2: Linear Z count=3, spacing 20->10, on Copy 2 (z in [20,30] -> [10,20]), upper=false (from_end=5 -> hand z=15) AND upper=true (from_end=3 -> hand z=17)
    for (tag, upper, click_z, hand_z) in [
        ("rad_linz_c3_c2_u0_fuse", false, 25., 15.),
        ("rad_linz_c3_c2_u1_fuse", true,  27., 17.),
    ] {
        let (mut d, c) = make_cyl_doc();
        let r = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 20., count: 3 }).unwrap();
        let m = mesh_ok(&d, r);
        let hp = [5., 0., click_z];
        let fc = m.face_at(hp, [1., 0., 0.]).unwrap();
        let mut pk = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(fc), point: hp, normal: [1., 0., 0.] }).unwrap().unwrap();
        if upper {
            pk.location.upper = true;
            pk.location.from_end = 3.;
        }
        let rh = d.hole_on_cylinder(r, pk, 2.).unwrap();
        let before = measure_doc(&d, Some(r), rh);
        assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 3 }));
        let after = measure_doc(&d, Some(r), rh);
        let re = Document::from_json(&d.to_json()).unwrap();
        let after_re = measure_doc(&re, Some(r), rh);
        lines.push(format!("{tag}\t(0,0,{hand_z:.1})\t{before}\t{after}\t{after_re}"));
    }

    // R3: Mirror across cylinder end cap z=10 (and z=8 overlap), Keep: false -> true
    for (tag, offset, upper, from_end, hand_z) in [
        ("rad_mirror_endcap_u1_fuse",    10., true,  3., 13.),
        ("rad_mirror_endcap_u0_fuse",    10., false, 3., 17.),
        ("rad_mirror_endcap_u1_overlap",  8., true,  3.,  9.),
    ] {
        let (mut d, c) = make_cyl_doc();
        let r = d.mirror_with_mode(c, Plane3::Xy, offset, false, true).unwrap();
        let m = mesh_ok(&d, r);
        // Copy cylinder spans [2*offset - 10, 2*offset]; midpoint is 2*offset - 5
        let hp = [5., 0., 2. * offset - 5.];
        let fc = m.face_at(hp, [1., 0., 0.]).unwrap();
        let mut pk = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(fc), point: hp, normal: [1., 0., 0.] }).unwrap().unwrap();
        pk.location.upper = upper;
        pk.location.from_end = from_end;
        let rh = d.hole_on_cylinder(r, pk, 2.).unwrap();
        let before = measure_doc(&d, Some(r), rh);
        assert!(d.set_mirror(r, Plane3::Xy, offset, true));
        let after = measure_doc(&d, Some(r), rh);
        let re = Document::from_json(&d.to_json()).unwrap();
        let after_re = measure_doc(&re, Some(r), rh);
        lines.push(format!("{tag}\t(0,0,{hand_z:.1})\t{before}\t{after}\t{after_re}"));
    }

    // --- Finding 2: Centred Hole (PickName::is_centred) on a copy whose face joins ---
    let identity = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    // C2a: Mirror x=-15 (fuse) and x=-17 (overlap), Keep: false -> true
    for (tag, off, copy_x) in [("centred_mirror_fuse", -15., -10.), ("centred_mirror_overlap", -17., -14.)] {
        let (mut d, b, _) = plate_with_boss(false);
        let r = d.mirror_with_mode(b, Plane3::Yz, off, false, false).unwrap();
        let m = mesh_ok(&d, r);
        let at = [copy_x, -15., 20.];
        let fi = m.face_at(at, UP).unwrap() as usize;
        let (hit, name) = m.anchored_hole_entry(m.face_name(fi).unwrap(), FacePick { point: at, normal: UP }).unwrap();
        let h = d.hole(r, 2., Some(2.), hit).unwrap();
        d.set_pick_names(h, vec![Some(name.clone())]);
        let hp = HolePlacement::new(&m, identity, hit, Some(&name)).unwrap();
        let (cpick, cname) = hp.centred().unwrap();
        d.set_hole_pick(h, cpick);
        d.set_pick_names(h, vec![Some(cname)]);
        let before = measure_doc(&d, Some(r), h);
        assert!(d.set_mirror(r, Plane3::Yz, off, true));
        let after = measure_doc(&d, Some(r), h);
        let re = Document::from_json(&d.to_json()).unwrap();
        let after_re = measure_doc(&re, Some(r), h);
        lines.push(format!("{tag}\t({copy_x:.1},-15.0,19.0)\t{before}\t{after}\t{after_re}"));
    }
    // C2b: Linear 1D count=3, spacing 20 -> 10, centred Hole on Copy 3 (at x=20 -> hand x=0)
    {
        let (mut d, b, _) = plate_with_boss(false);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 3 }).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        fs::write(stocks_dir.join("F2-centred-lin1d.solid"), d.to_json()).unwrap();
        let m = mesh_ok(&d, r);
        let at = [20., -15., 20.];
        let fi = m.face_at(at, UP).unwrap() as usize;
        let (hit, name) = m.anchored_hole_entry(m.face_name(fi).unwrap(), FacePick { point: at, normal: UP }).unwrap();
        let h = d.hole(r, 2., Some(2.), hit).unwrap();
        d.set_pick_names(h, vec![Some(name.clone())]);
        let hp = HolePlacement::new(&m, identity, hit, Some(&name)).unwrap();
        let (cpick, cname) = hp.centred().unwrap();
        d.set_hole_pick(h, cpick);
        d.set_pick_names(h, vec![Some(cname)]);
        let before = measure_doc(&d, Some(r), h);
        assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 }));
        let after = measure_doc(&d, Some(r), h);
        let re = Document::from_json(&d.to_json()).unwrap();
        let after_re = measure_doc(&re, Some(r), h);
        lines.push(format!("centred_lin1d_c3_fuse\t(0.0,-15.0,19.0)\t{before}\t{after}\t{after_re}"));
    }
    // C2c: Circular picked axis count=4, angle 90 -> 80, centred Hole on Copy 4 (15,-20 -> hand 11.299,-22.301)
    {
        let (mut d, b, _) = plate_with_boss(true);
        let m0 = mesh_ok(&d, b);
        let ax = m0.face_at([5., 0., 15.], [1., 0., 0.]).unwrap();
        let an = m0.face_name(ax as usize).unwrap().clone();
        let r = d.pattern_about_pick(b, 90., 4, an).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let m = mesh_ok(&d, r);
        let at = [15., -20., 20.];
        let fi = m.face_at(at, UP).unwrap() as usize;
        let (hit, name) = m.anchored_hole_entry(m.face_name(fi).unwrap(), FacePick { point: at, normal: UP }).unwrap();
        let h = d.hole(r, 2., Some(2.), hit).unwrap();
        d.set_pick_names(h, vec![Some(name.clone())]);
        let hp = HolePlacement::new(&m, identity, hit, Some(&name)).unwrap();
        let (cpick, cname) = hp.centred().unwrap();
        d.set_hole_pick(h, cpick);
        d.set_pick_names(h, vec![Some(cname)]);
        let before = measure_doc(&d, Some(r), h);
        assert!(d.set_pattern(r, PatternKind::CircularPick { angle: 80., count: 4 }));
        let after = measure_doc(&d, Some(r), h);
        let re = Document::from_json(&d.to_json()).unwrap();
        let after_re = measure_doc(&re, Some(r), h);
        lines.push(format!("centred_circ_c4_90to80\t(11.299,-22.301,19.0)\t{before}\t{after}\t{after_re}"));
    }

    // --- Hollow HoleToNext control ---
    {
        // Standalone boss with a 2mm shell (front side y=-20 open -> top wall z∈[18,20], void z∈[2,18], floor z∈[0,2]), mirrored Keep: false -> true
        let (mut d, b) = standalone_boss();
        let sh = d.shell(b, 2., Some(FacePick { point: [-20., -20., 10.], normal: [0., -1., 0.] })).unwrap();
        let r = d.mirror_with_mode(sh, Plane3::Yz, -15., false, true).unwrap();
        let m = mesh_ok(&d, r);
        let at = [-10., -15., 20.];
        let fi = m.face_at(at, UP).unwrap() as usize;
        let (hit, name) = m.anchored_hole_entry(m.face_name(fi).unwrap(), FacePick { point: at, normal: UP }).unwrap();
        let h = d.hole(r, 2., None, hit).unwrap();
        d.set_pick_names(h, vec![Some(name)]);
        assert!(d.set_hole_to_next(h, true));
        let before = measure_doc(&d, Some(r), h);
        assert!(d.set_mirror(r, Plane3::Yz, -15., true));
        let after = measure_doc(&d, Some(r), h);
        let re = Document::from_json(&d.to_json()).unwrap();
        let after_re = measure_doc(&re, Some(r), h);
        lines.push(format!("hollow_hole_to_next\t(-10.0,-15.0,19.0)\t{before}\t{after}\t{after_re}"));
    }

    fs::write(out_path, lines.join("\n") + "\n").unwrap();
    for l in &lines { println!("FINDING\t{l}"); }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("make-stocks") => make_stocks(Path::new(&args[2])),
        Some("measure") => {
            let text = fs::read_to_string(&args[2]).unwrap();
            let doc = Document::from_json(&text).unwrap();
            let base: Option<ItemId> = if args[3] == "none" { None } else { Some(args[3].parse().unwrap()) };
            let root: ItemId = args[4].parse().unwrap();
            println!("{}", measure_doc(&doc, base, root));
        }
        Some("side-linear-nested") => run_side_linear_nested(Path::new(&args[2])),
        Some("side-exactone") => run_side_exactone(Path::new(&args[2])),
        Some("side-priority") => run_side_priority(Path::new(&args[2])),
        Some("side-damaged") => run_side_damaged(Path::new(&args[2])),
        Some("lawf-gen") => lawf_gen(Path::new(&args[2])),
        Some("lawf-check") => lawf_check(Path::new(&args[2]), Path::new(&args[3])),
        Some("side-b") => run_side_b(Path::new(&args[2])),
        Some("side-doors") => run_side_doors(Path::new(&args[2])),
        Some("changelog-ex") => run_changelog_ex(Path::new(&args[2])),
        Some("findings-probe") => run_findings_probe(Path::new(&args[2]), Path::new(&args[3])),
        other => panic!("unknown cmd: {other:?}"),
    }
}
