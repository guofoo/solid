use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, Segment, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternDirection, PatternKind, PlaneFace, PlaneSupport,
    ReferencePlane,
};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

fn build(doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let h = doc
        .build_history(id, &mut MeshEngine::new(), &|| false)
        .ok_or("history: none")?;
    let mut faults: Vec<String> = h
        .rows
        .iter()
        .filter_map(|(i, r)| r.reason().map(|s| format!("{i}: {s}")))
        .collect();
    faults.sort();
    let m = h.rows.get(&id).and_then(|r| r.mesh.clone());
    match m {
        Some(m) if faults.is_empty() => Ok(m),
        Some(m) => Err(format!(
            "BUILT-WITH-FAULTS vol={:.6} exact={} [{}]",
            m.volume,
            m.exact,
            faults.join(" | ")
        )),
        None => Err(format!("FAILED [{}]", faults.join(" | "))),
    }
}

fn measure_delta(doc: &Document, base: Option<ItemId>, root: ItemId) -> String {
    let after = match build(doc, root) {
        Ok(m) => m,
        Err(e) => return e.replace(['\t', '\n'], " "),
    };
    let (bv, bc) = match base.map(|b| build(doc, b)) {
        Some(Ok(m)) => (m.volume, m.centre),
        Some(Err(e)) => return format!("BASE {e}").replace(['\t', '\n'], " "),
        None => (0., [0.; 3]),
    };
    let dv = after.volume - bv;
    if dv.abs() < 1e-9 {
        return format!("NO-MATERIAL vol={:.6} exact={}", after.volume, after.exact);
    }
    let at: P3 = [0, 1, 2].map(|i| (after.volume * after.centre[i] - bv * bc[i]) / dv);
    format!(
        "vol={:.6} dv={:.6} at=({:.4},{:.4},{:.4}) exact={}",
        after.volume, dv, at[0], at[1], at[2], after.exact
    )
}

fn parse_at(s: &str) -> Option<P3> {
    let idx = s.find("at=(")?;
    let rest = &s[idx + 4..];
    let end = rest.find(')')?;
    let parts: Vec<f64> = rest[..end].split(',').filter_map(|x| x.parse().ok()).collect();
    if parts.len() == 3 {
        Some([parts[0], parts[1], parts[2]])
    } else {
        None
    }
}

fn assert_near(label: &str, measured: &str, expected: P3) -> Result<(), String> {
    let at = parse_at(measured).ok_or_else(|| format!("{label}: no centroid in `{measured}`"))?;
    if (0..3).all(|i| (at[i] - expected[i]).abs() < 0.01) {
        Ok(())
    } else {
        Err(format!("{label}: at={at:?} expected={expected:?} ({measured})"))
    }
}

fn to_local(frame: &solid_engine::SketchFrame, p: P3) -> [f64; 2] {
    let (u, v, _) = frame.axes();
    [u, v].map(|a| (0..3).map(|i| a[i] * (p[i] - frame.position[i])).sum())
}

fn rect(doc: &mut Document, c: [f64; 2], size: f64, h: f64) -> ItemId {
    let s = doc.add_sketch(Plane::Xy);
    doc.try_sketch_add(s, Outline::Rect { center: c, size: [size; 2] }).unwrap();
    doc.extrude(s, h).unwrap()
}

fn boss_on(doc: &mut Document, body: ItemId, p: P3, size: f64, h: f64) -> ItemId {
    let m = build(doc, body).unwrap();
    let f = m.face_at(p, [0., 0., 1.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(f).unwrap();
    let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let s = doc.add_sketch(plane);
    doc.attach_sketch(s, body, name, grid, plane, (fr.position, fr.rotation)).unwrap();
    doc.try_sketch_add(s, Outline::Rect { center: to_local(&fr, p), size: [size; 2] }).unwrap();
    doc.extrude_on_body(CombineMode::Union, body, s, h).unwrap().0
}

fn boss() -> (Document, ItemId) {
    let mut doc = Document::new();
    let plate = rect(&mut doc, [0., 0.], 100., 10.);
    let b = boss_on(&mut doc, plate, [-20., -15., 10.], 10., 10.);
    (doc, b)
}

fn feature(doc: &mut Document, id: ItemId) {
    if doc.item(id).unwrap().kind.whole_body() == Some(true) {
        assert!(doc.set_whole_body(id, false));
    }
}

fn lin(axis: Axis, spacing: f64, count: u32) -> PatternKind {
    PatternKind::Linear { axis, spacing, count }
}

fn later(
    doc: &mut Document,
    body: ItemId,
    p: P3,
    row: &str,
) -> Result<(ItemId, Option<ItemId>), String> {
    let m = build(doc, body)?;
    let f = m.face_at(p, [0., 0., 1.]).ok_or("no face at p")? as usize;
    match row {
        "Hole" => {
            let n = m.face_name(f).ok_or("no name")?.clone();
            let (pt, a) = m
                .anchored_hole_entry(&n, FacePick { point: p, normal: [0., 0., 1.] })
                .ok_or("no anchored entry")?;
            let id = doc.hole(body, 2., Some(2.), pt).ok_or("no hole")?;
            doc.set_pick_names(id, vec![Some(a)]);
            Ok((id, Some(body)))
        }
        "Extrude" | "Cut" | "Plane" => {
            let (name, grid, plane) = m.sketch_support(f).ok_or("no support")?;
            let fr = m.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
            let s = if row == "Plane" {
                let pid = doc.add_reference_plane(
                    ReferencePlane {
                        support: PlaneSupport::Face(PlaneFace { target: body, grid, plane }),
                        offset: 3.,
                    },
                    vec![name],
                )?;
                doc.add_sketch_on_plane(pid).ok_or("no plane sketch")?
            } else {
                let s = doc.add_sketch(plane);
                doc.attach_sketch(s, body, name, grid, plane, (fr.position, fr.rotation))?;
                s
            };
            let center = to_local(&fr, p);
            doc.try_sketch_add(s, Outline::Rect { center, size: [1., 1.] })
                .map_err(|e| format!("{e:?}"))?;
            Ok(match row {
                "Plane" => (doc.extrude(s, 2.).ok_or("no extrude")?, None),
                "Cut" => (doc.extrude_on_body(CombineMode::Cut, body, s, -2.)?.0, Some(body)),
                _ => (doc.extrude_on_body(CombineMode::Union, body, s, 2.)?.0, Some(body)),
            })
        }
        _ => unreachable!(),
    }
}

fn file_version(text: &str) -> String {
    text.lines()
        .find(|l| l.contains("\"version\""))
        .unwrap_or("")
        .trim()
        .to_string()
}

fn extract_marks(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("\"fixed_to\":") {
        let after = &rest[i + 11..];
        let end = after.find(']').map(|j| j + 1).unwrap_or(after.len().min(30));
        out.push(after[..end].to_string());
        rest = &after[end..];
    }
    out
}

fn hash_str(s: &str) -> u64 {
    // Simple deterministic FNV-1a 64-bit hash for byte comparison across runs
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn check_roundtrip(label: &str, doc: &Document) -> Result<(), String> {
    let saved = doc.to_json();
    let reopened = Document::from_json(&saved)
        .map_err(|e| format!("FINDING[{label}]: reader refused build-written file: {e}"))?;
    if !reopened.open_notes().is_empty() {
        return Err(format!(
            "FINDING[{label}]: build-written file opened with notes: {:?} (marks={:?})",
            reopened.open_notes(),
            extract_marks(&saved)
        ));
    }
    let resaved = reopened.to_json();
    if resaved != saved {
        return Err(format!(
            "FINDING[{label}]: reopen/resave bytes differed (len {} vs {})",
            saved.len(),
            resaved.len()
        ));
    }
    Ok(())
}

// =========================================================================
// 1. F1 REPLAY
// =========================================================================
fn cmd_f1(out_dir: &Path) {
    let dir = out_dir.join("f1");
    std::fs::create_dir_all(&dir).unwrap();

    // Case C: nested Pattern X 15 x2 inside Mirror YZ offset 10 keep=true
    let (mut seed_c, b) = boss();
    let inner = seed_c.pattern(b, lin(Axis::X, 15., 2)).unwrap();
    feature(&mut seed_c, inner);
    let outer = seed_c.mirror_with_mode(inner, Plane3::Yz, 10., true, false).unwrap();
    println!("# C-nested ids: inner={inner} outer={outer}");

    let p_c = [25., -15., 20.];
    for row in ["Extrude", "Hole", "Plane"] {
        let mut doc = Document::from_json(&seed_c.to_json()).unwrap();
        let (root, base) = later(&mut doc, outer, p_c, row).unwrap();
        let text = doc.to_json();
        let mark = format!(r#""fixed_to":[{inner}, {outer}]"#);
        assert!(text.contains(&mark), "expected mark {mark} in C-{row}");

        let variants: Vec<(&str, String)> = vec![
            ("as-saved", text.clone()),
            ("cut-inner-6", text.replace(&mark, &format!(r#""fixed_to":[{inner}]"#))),
            ("cut-outer-7", text.replace(&mark, &format!(r#""fixed_to":[{outer}]"#))),
            ("reversed-7-6", text.replace(&mark, &format!(r#""fixed_to":[{outer}, {inner}]"#))),
            ("field-removed", text.replace(&format!(",{mark}"), "")),
            ("empty", text.replace(&mark, r#""fixed_to":[]"#)),
            ("non-repeat-1", text.replace(&mark, r#""fixed_to":[1]"#)),
            ("absent-999", text.replace(&mark, r#""fixed_to":[999]"#)),
            ("dup-6-6", text.replace(&mark, &format!(r#""fixed_to":[{inner}, {inner}]"#))),
            ("dup-6-7-7", text.replace(&mark, &format!(r#""fixed_to":[{inner}, {outer}, {outer}]"#))),
            ("superset-1-6-7", text.replace(&mark, &format!(r#""fixed_to":[1, {inner}, {outer}]"#))),
            ("string", text.replace(&mark, r#""fixed_to":["6"]"#)),
            ("negative", text.replace(&mark, r#""fixed_to":[-1]"#)),
            ("fraction", text.replace(&mark, r#""fixed_to":[6.5]"#)),
            ("object", text.replace(&mark, r#""fixed_to":{}"#)),
            ("null", text.replace(&mark, r#""fixed_to":null"#)),
            ("v45-with-mark", text.replace(r#""version": 46"#, r#""version": 45"#)),
        ];

        for (vname, content) in variants {
            let fname = format!("C-{row}--{vname}.solid.unchecked");
            std::fs::write(dir.join(&fname), &content).unwrap();
            match Document::from_json(&content) {
                Err(e) => println!("F1\tC-{row}\t{vname}\tREFUSED\t{e}"),
                Ok(opened) => {
                    let notes = opened.open_notes().join(" | ");
                    let placed = measure_delta(&opened, base, root);
                    let resaved = opened.to_json();
                    let marks_after = extract_marks(&resaved);
                    // Also check what happens after unticking Keep on field-removed (should behave like legacy!)
                    let mut extra = String::new();
                    if vname == "field-removed" {
                        let mut d2 = Document::from_json(&content).unwrap();
                        d2.set_mirror(outer, Plane3::Yz, 10., false);
                        extra = format!("\tafter-untick={}", measure_delta(&d2, base, root));
                    }
                    println!(
                        "F1\tC-{row}\t{vname}\tOPENED\tnotes=[{notes}]\tmarks={marks_after:?}\t{placed}{extra}"
                    );
                }
            }
        }
    }

    // Case G: Hole at sketch point (-20,-15) -> Mirror YZ -> Pattern Y 25 x2; Extrude on floor at (20,10,12)
    {
        let mut doc = Document::new();
        let plate = rect(&mut doc, [0., 0.], 100., 20.);
        let pts = doc.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        doc.sketch_add_point(pts, [-20., -15.], &[]).unwrap();
        let hole = doc.hole_at_sketch_points(plate, pts, Default::default(), 10., Some(8.)).unwrap();
        let m = doc.mirror_with_mode(hole, Plane3::Yz, 0., true, false).unwrap();
        let pat = doc.pattern(m, lin(Axis::Y, 25., 2)).unwrap();
        feature(&mut doc, pat);
        println!("# G-hole ids: hole={hole} mirror={m} pat={pat}");
        let (root, base) = later(&mut doc, pat, [20., 10., 12.], "Extrude").unwrap();
        let text = doc.to_json();
        let mark = format!(r#""fixed_to":[{m}, {pat}]"#);
        assert!(text.contains(&mark), "expected mark {mark} in G");
        let variants = vec![
            ("as-saved", text.clone()),
            ("with-drill-point-4-5-6", text.replace(&mark, &format!(r#""fixed_to":[{hole}, {m}, {pat}]"#))),
            ("cut-mirror-5", text.replace(&mark, &format!(r#""fixed_to":[{m}]"#))),
            ("cut-pattern-6", text.replace(&mark, &format!(r#""fixed_to":[{pat}]"#))),
            ("reversed-6-5", text.replace(&mark, &format!(r#""fixed_to":[{pat}, {m}]"#))),
            ("field-removed", text.replace(&format!(",{mark}"), "")),
        ];
        for (vname, content) in variants {
            let fname = format!("G-Extrude--{vname}.solid.unchecked");
            std::fs::write(dir.join(&fname), &content).unwrap();
            match Document::from_json(&content) {
                Err(e) => println!("F1\tG-Extrude\t{vname}\tREFUSED\t{e}"),
                Ok(opened) => {
                    let notes = opened.open_notes().join(" | ");
                    let placed = measure_delta(&opened, base, root);
                    println!("F1\tG-Extrude\t{vname}\tOPENED\tnotes=[{notes}]\t{placed}");
                }
            }
        }
    }
}

// =========================================================================
// 2. SIDE PROBES: HUNT FOR REFUSED BUILD-WRITTEN MARKS & EDGE CASES
// =========================================================================
fn cmd_side(out_dir: &Path) {
    let dir = out_dir.join("side");
    std::fs::create_dir_all(&dir).unwrap();
    let mut total_checks = 0usize;
    let mut findings: Vec<String> = Vec::new();
    macro_rules! check {
        ($label:expr, $doc:expr) => {{
            total_checks += 1;
            if let Err(e) = check_roundtrip($label, $doc) {
                println!("FAIL\t{e}");
                findings.push(e);
            }
        }};
    }

    // (A) 3-deep copies: Pattern X -> Mirror YZ -> Pattern Y (feature & whole_body)
    for whole in [false, true] {
        let mode = if whole { "whole" } else { "feat" };
        let (mut seed, b) = boss();
        let p1 = seed.pattern(b, lin(Axis::X, 12., 2)).unwrap();
        if seed.item(p1).unwrap().kind.whole_body() != Some(whole) {
            seed.set_whole_body(p1, whole);
        }
        // boss at (-20,-15), p1 copy 1 at (-8,-15)
        let m1 = seed.mirror_with_mode(p1, Plane3::Yz, 10., true, whole).unwrap();
        // reflect (-8,-15) across X=10 -> (28,-15)
        let p2 = seed.pattern(m1, lin(Axis::Y, 25., 2)).unwrap();
        if seed.item(p2).unwrap().kind.whole_body() != Some(whole) {
            seed.set_whole_body(p2, whole);
        }
        // shift +25 in Y -> (28, 10, 20)
        // Wait: in whole_body mode, mirror across X=10 of plate [-50,50] gives [-50,70], shift Y+25 gives [-50,75]; boss copy is at (28, 10, 20).
        let pt = [28., 10., 20.];
        for row in ["Extrude", "Hole", "Plane"] {
            let mut doc = Document::from_json(&seed.to_json()).unwrap();
            let (root, base) = match later(&mut doc, p2, pt, row) {
                Ok(x) => x,
                Err(e) => {
                    println!("SIDE\t3deep-{mode}-{row}\tSETUP-ERR\t{e}");
                    continue;
                }
            };
            let lbl = format!("3deep-{mode}-{row}");
            check!(&format!("{lbl}-made"), &doc);
            let marks = extract_marks(&doc.to_json());
            let m0 = measure_delta(&doc, base, root);
            println!("SIDE\t{lbl}\tmade\tmarks={marks:?}\t{m0}");

            // Edit inner pitch 12 -> 13: (-20+13=-7 -> mirror X=10 -> 27, +Y25 -> (27,10))
            let mut d1 = Document::from_json(&doc.to_json()).unwrap();
            assert!(d1.set_pattern(p1, lin(Axis::X, 13., 2)));
            check!(&format!("{lbl}-p1"), &d1);
            let exp_z = match row { "Extrude" => 21., "Hole" => 19., _ => 24. };
            let m1_res = measure_delta(&d1, base, root);
            if let Err(e) = assert_near(&format!("{lbl}-p1"), &m1_res, [27., 10., exp_z]) {
                findings.push(e);
            }
            println!("SIDE\t{lbl}\tp1=13\t{m1_res}");

            // Edit middle mirror: untick Keep + offset 11: (-7 -> mirror X=11 -> 29, +Y25 -> (29,10))
            assert!(d1.set_mirror(m1, Plane3::Yz, 11., false));
            check!(&format!("{lbl}-m1"), &d1);
            let m2_res = measure_delta(&d1, base, root);
            if let Err(e) = assert_near(&format!("{lbl}-m1"), &m2_res, [29., 10., exp_z]) {
                findings.push(e);
            }
            println!("SIDE\t{lbl}\tm1-off11-nokeep\t{m2_res}");

            // Edit outer pitch 25 -> 27: (29, 12)
            assert!(d1.set_pattern(p2, lin(Axis::Y, 27., 2)));
            check!(&format!("{lbl}-p2"), &d1);
            let m3_res = measure_delta(&d1, base, root);
            if let Err(e) = assert_near(&format!("{lbl}-p2"), &m3_res, [29., 12., exp_z]) {
                findings.push(e);
            }
            println!("SIDE\t{lbl}\tp2=27\t{m3_res}");

            // Duplicate of 3-deep body!
            let dup = d1.duplicate(&[root])[0];
            check!(&format!("{lbl}-dup"), &d1);
            let m_dup = build(&d1, dup);
            println!("SIDE\t{lbl}\tdup\t{:?}", m_dup.map(|m| (m.volume, m.exact)));
        }
    }

    // (B) 3-deep Mirror -> Mirror -> Mirror (YZ -> XZ -> XY)
    {
        let (mut seed, b) = boss();
        let m1 = seed.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let m2 = seed.mirror_with_mode(m1, Plane3::Xz, 0., true, false).unwrap();
        let m3 = seed.mirror_with_mode(m2, Plane3::Xy, 0., true, true).unwrap();
        // Boss top was at (-20,-15,20); m1 -> (20,-15,20); m2 -> (20,15,20); m3 across Z=0 flips normal to -Z at (20,15,-20).
        // Let's pick (20, 15, -20) with normal [0,0,-1]!
        let m = build(&seed, m3).unwrap();
        let f = m.face_at([20., 15., -20.], [0., 0., -1.]).unwrap() as usize;
        let (name, grid, plane) = m.sketch_support(f).unwrap();
        let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let s = seed.add_sketch(plane);
        seed.attach_sketch(s, m3, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        seed.try_sketch_add(s, Outline::Rect { center: to_local(&fr, [20., 15., -20.]), size: [1., 1.] }).unwrap();
        let root = seed.extrude_on_body(CombineMode::Union, m3, s, 2.).unwrap().0;
        check!("3deep-MMM-made", &seed);
        let marks = extract_marks(&seed.to_json());
        let res0 = measure_delta(&seed, Some(m3), root);
        println!("SIDE\t3deep-MMM\tmade\tmarks={marks:?}\t{res0}");
        // Untick all three mirrors and shift offsets!
        assert!(seed.set_mirror(m1, Plane3::Yz, 1., false));
        assert!(seed.set_mirror(m2, Plane3::Xz, 2., false));
        assert!(seed.set_mirror(m3, Plane3::Xy, -1., false));
        check!("3deep-MMM-edited", &seed);
        // (-20,-15,20) -> m1(X=1): (22,-15,20) -> m2(Y=2): (22,19,20) -> m3(Z=-1): (22,19,-22), extrude +2 along -Z -> -23
        let res1 = measure_delta(&seed, Some(m3), root);
        if let Err(e) = assert_near("3deep-MMM-edited", &res1, [22., 19., -23.]) {
            findings.push(e);
        }
        println!("SIDE\t3deep-MMM\tedited\t{res1}");
    }

    // (C) 3-deep Hole-by-feature: Hole at 2 sketch points -> Mirror YZ -> Pattern Y -> Mirror XZ (whole_body=false)
    {
        let mut doc = Document::new();
        let plate = rect(&mut doc, [0., 0.], 120., 20.);
        let pts = doc.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        doc.sketch_add_point(pts, [-40., -40.], &[]).unwrap();
        doc.sketch_add_point(pts, [-40., -20.], &[]).unwrap();
        let holes = doc.hole_at_sketch_points(plate, pts, Default::default(), 6., Some(6.)).unwrap();
        let m1 = doc.mirror_with_mode(holes, Plane3::Yz, 0., true, false).unwrap();
        // point 2 (-40,-20) -> m1 -> (40,-20)
        let p1 = doc.pattern(m1, lin(Axis::Y, 12., 2)).unwrap();
        feature(&mut doc, p1);
        // -> p1 copy 1 -> (40, -8)
        let m2 = doc.mirror_with_mode(p1, Plane3::Xz, 10., true, false).unwrap();
        // -> m2 across Y=10 -> (40, 28, 14)
        let (root, base) = later(&mut doc, m2, [40., 28., 14.], "Extrude").unwrap();
        check!("3deep-drill-made", &doc);
        let marks = extract_marks(&doc.to_json());
        let res0 = measure_delta(&doc, base, root);
        println!("SIDE\t3deep-drill\tmade\tmarks={marks:?}\t{res0}");
        // Edit all three! m1 offset 1 -> (42,-20); p1 pitch 13 -> (42,-7); m2 offset 11 keep=false -> (42, 29, 15)
        assert!(doc.set_mirror(m1, Plane3::Yz, 1., false));
        assert!(doc.set_pattern(p1, lin(Axis::Y, 13., 2)));
        assert!(doc.set_mirror(m2, Plane3::Xz, 11., false));
        check!("3deep-drill-edited", &doc);
        let res1 = measure_delta(&doc, base, root);
        if let Err(e) = assert_near("3deep-drill-edited", &res1, [42., 29., 15.]) {
            findings.push(e);
        }
        println!("SIDE\t3deep-drill\tedited\t{res1}");
    }

    // (D) Insert a repeat BETWEEN two repeats that are in a row's mark!
    {
        let (mut doc, b) = boss();
        let inner = doc.pattern(b, lin(Axis::X, 15., 2)).unwrap();
        feature(&mut doc, inner);
        // Make outer whole_body=true so wrap_body(inner, ...) is permitted!
        let outer = doc.mirror_with_mode(inner, Plane3::Yz, 10., true, true).unwrap();
        let (root, base) = later(&mut doc, outer, [25., -15., 20.], "Extrude").unwrap();
        let before_bytes = doc.to_json();
        check!("insert-between-before", &doc);
        // Insert a Pattern Y (feature or whole) between inner and outer via wrap_body!
        let inserted = doc.wrap_body(inner, |d| d.pattern(inner, lin(Axis::Y, 20., 2)));
        println!("SIDE\tinsert-between-pattern\tinserted={inserted:?}");
        if let Some(mid) = inserted {
            check!("insert-between-after-pattern", &doc);
            let res_after = measure_delta(&doc, base, root);
            println!("SIDE\tinsert-between-pattern\tafter\tmarks={:?}\t{res_after}", extract_marks(&doc.to_json()));
            // Suppress mid -> should recover!
            assert!(doc.set_suppressed(mid, true));
            check!("insert-between-mid-suppressed", &doc);
            let res_sup = measure_delta(&doc, base, root);
            println!("SIDE\tinsert-between-pattern\tmid-suppressed\t{res_sup}");
            assert!(doc.set_suppressed(mid, false));
            // Undo back to before!
            assert!(doc.undo()); // undo resume
            assert!(doc.undo()); // undo suppress
            assert!(doc.undo()); // undo wrap_body
            check!("insert-between-undone", &doc);
            let res_undone = measure_delta(&doc, base, root);
            if let Err(e) = assert_near("insert-between-undone", &res_undone, [25., -15., 21.]) {
                findings.push(e);
            }
            println!("SIDE\tinsert-between-pattern\tundone\t{res_undone}");
        }
        // Also insert a Mirror(keep=true) between inner and outer via wrap_body!
        let inserted_m = doc.wrap_body(inner, |d| d.mirror_with_mode(inner, Plane3::Xz, 0., true, true));
        println!("SIDE\tinsert-between-mirror\tinserted={inserted_m:?}");
        if let Some(_mid) = inserted_m {
            check!("insert-between-after-mirror", &doc);
            let res_after = measure_delta(&doc, base, root);
            println!("SIDE\tinsert-between-mirror\tafter\tmarks={:?}\t{res_after}", extract_marks(&doc.to_json()));
            assert!(doc.undo());
            check!("insert-between-mirror-undone", &doc);
        }
        let _ = before_bytes;
        // Also insert a non-repeat (Chamfer on plate edge) between inner and outer!
        let inserted_c = doc.wrap_body(inner, |d| d.chamfer(inner, 1., vec![[50., 50., 5.]]));
        println!("SIDE\tinsert-between-chamfer\tinserted={inserted_c:?}");
        if let Some(_mid) = inserted_c {
            check!("insert-between-after-chamfer", &doc);
            let res_after = measure_delta(&doc, base, root);
            println!("SIDE\tinsert-between-chamfer\tafter\t{res_after}");
            if let Err(e) = assert_near("insert-between-chamfer", &res_after, [25., -15., 21.]) {
                findings.push(e);
            }
        }
    }

    // (E) Pattern count lowered under the copy and raised again!
    {
        let (mut doc, b) = boss();
        let pat = doc.pattern(b, lin(Axis::X, 20., 3)).unwrap();
        feature(&mut doc, pat);
        // Copy 3 (slot 2) at (20, -15, 20)
        let (root, base) = later(&mut doc, pat, [20., -15., 20.], "Extrude").unwrap();
        check!("count-lower-made", &doc);
        // Lower count to 2 (copy 3 gone!)
        assert!(doc.set_pattern(pat, lin(Axis::X, 20., 2)));
        check!("count-lowered-to-2", &doc);
        let res_low = measure_delta(&doc, base, root);
        println!("SIDE\tcount-lower\tcount=2\tmarks={:?}\t{res_low}", extract_marks(&doc.to_json()));
        assert!(res_low.contains("is gone"), "expected 'is gone' when count=2: {res_low}");
        // Raise count back to 3 and shift pitch to 21!
        assert!(doc.set_pattern(pat, lin(Axis::X, 21., 3)));
        check!("count-raised-to-3", &doc);
        let res_hi = measure_delta(&doc, base, root);
        if let Err(e) = assert_near("count-raised-to-3", &res_hi, [22., -15., 21.]) {
            findings.push(e);
        }
        println!("SIDE\tcount-lower\tcount=3,pitch=21\t{res_hi}");

        // Nested: inner count lowered under copy and raised again
        let (mut ndoc, nb) = boss();
        let inner = ndoc.pattern(nb, lin(Axis::X, 15., 3)).unwrap();
        feature(&mut ndoc, inner);
        let outer = ndoc.mirror_with_mode(inner, Plane3::Yz, 20., true, false).unwrap();
        // Copy 3 of inner at (-20+30=10,-15) -> mirror across X=20 -> (30,-15)
        let (nroot, nbase) = later(&mut ndoc, outer, [30., -15., 20.], "Extrude").unwrap();
        check!("nested-count-made", &ndoc);
        assert!(ndoc.set_pattern(inner, lin(Axis::X, 15., 2)));
        check!("nested-count-low", &ndoc);
        let nlow = measure_delta(&ndoc, nbase, nroot);
        println!("SIDE\tnested-count\tcount=2\t{nlow}");
        assert!(ndoc.set_pattern(inner, lin(Axis::X, 14., 3)));
        check!("nested-count-high", &ndoc);
        // (-20+28=8) -> mirror X=20 -> (32,-15)
        let nhi = measure_delta(&ndoc, nbase, nroot);
        if let Err(e) = assert_near("nested-count-high", &nhi, [32., -15., 21.]) {
            findings.push(e);
        }
        println!("SIDE\tnested-count\tcount=3,pitch=14\t{nhi}");
    }

    // (F) Repeat reordered / mode changed (whole_body toggle, axis swap, mirror plane swap, repeat deleted alone)
    {
        let (mut doc, b) = boss();
        let inner = doc.pattern(b, lin(Axis::X, 15., 2)).unwrap();
        feature(&mut doc, inner);
        let outer = doc.mirror_with_mode(inner, Plane3::Yz, 10., true, false).unwrap();
        let (root, base) = later(&mut doc, outer, [25., -15., 20.], "Extrude").unwrap();
        // Swap outer to whole_body = true and back
        assert!(doc.set_whole_body(outer, true));
        check!("reorder-outer-whole", &doc);
        let r1 = measure_delta(&doc, base, root);
        println!("SIDE\trepeat-mode\touter-whole=true\t{r1}");
        assert!(doc.set_whole_body(outer, false));
        check!("reorder-outer-feat", &doc);
        let r2 = measure_delta(&doc, base, root);
        if let Err(e) = assert_near("reorder-outer-feat", &r2, [25., -15., 21.]) {
            findings.push(e);
        }
        // Swap mirror plane YZ -> XZ -> YZ
        assert!(doc.set_mirror_plane(outer, Plane3::Xz, 10., true));
        check!("mirror-plane-xz", &doc);
        let rxz = measure_delta(&doc, base, root);
        // (-5,-15) reflected across Y=10 -> (-5, 35, 21)
        if let Err(e) = assert_near("mirror-plane-xz", &rxz, [-5., 35., 21.]) {
            findings.push(e);
        }
        println!("SIDE\tmirror-plane-xz\t{rxz}");
        assert!(doc.set_mirror_plane(outer, Plane3::Yz, 10., true));
        check!("mirror-plane-yz-back", &doc);

        // Suppress & resume inner and outer (repeattoggle1 overlap!)
        for (which, id) in [("inner", inner), ("outer", outer), ("maker", b)] {
            assert!(doc.set_suppressed(id, true));
            check!(&format!("suppress-{which}"), &doc);
            let rs = measure_delta(&doc, base, root);
            println!("SIDE\tsuppress\t{which}\t{rs}");
            assert!(doc.set_suppressed(id, false));
            check!(&format!("resume-{which}"), &doc);
            let rr = measure_delta(&doc, base, root);
            if let Err(e) = assert_near(&format!("resume-{which}"), &rr, [25., -15., 21.]) {
                findings.push(e);
            }
        }
        // Delete outer repeat alone (keep inner and root)
        let plan = doc.delete_plan(&[outer], &HashSet::new()).unwrap();
        doc.delete_planned(&plan).unwrap();
        check!("delete-outer-alone", &doc);
        let rdel = measure_delta(&doc, Some(inner), root);
        println!("SIDE\tdelete-outer-alone\tmarks={:?}\t{rdel}", extract_marks(&doc.to_json()));
    }

    // (G) Hole placement modes on a copy: centred, offset, from_edges, on_piece (Use Pick), AND point-only Hole!
    {
        let (mut doc, b) = boss();
        let m = doc.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        // 1) New Hole on copy -> Centre -> Keep untick & offset 1
        let (h, _) = later(&mut doc, m, [19., -14., 20.], "Hole").unwrap();
        check!("hole-centred-init", &doc);
        let mesh = build(&doc, m).unwrap();
        let id_mat = solid_engine::placement_matrix([0.; 3], [0.; 3]);
        let item = doc.item(h).unwrap();
        let solid_model::Kind::Hole { at, .. } = item.kind else { unreachable!() };
        let pname = item.pick_names[0].clone();
        let hp = HolePlacement::new(&mesh, id_mat, at, pname.as_ref()).unwrap();
        let (cpick, cname) = hp.centred().unwrap();
        doc.set_hole_pick(h, cpick);
        doc.set_pick_names(h, vec![Some(cname)]);
        check!("hole-centred", &doc);
        assert!(doc.set_mirror(m, Plane3::Yz, 1., false));
        check!("hole-centred-edited", &doc);
        let rc = measure_delta(&doc, Some(m), h);
        if let Err(e) = assert_near("hole-centred-edited", &rc, [22., -15., 19.]) {
            findings.push(e);
        }
        println!("SIDE\thole-centred\tedited\tmarks={:?}\t{rc}", extract_marks(&doc.to_json()));

        // 2) New Hole on copy -> From Edges -> Keep untick & offset 1
        let (mut doc2, b2) = boss();
        let m2 = doc2.mirror_with_mode(b2, Plane3::Yz, 0., true, false).unwrap();
        let (h2, _) = later(&mut doc2, m2, [21., -14., 20.], "Hole").unwrap();
        let mesh2 = build(&doc2, m2).unwrap();
        let item2 = doc2.item(h2).unwrap();
        let solid_model::Kind::Hole { at: at2, .. } = item2.kind else { unreachable!() };
        let pname2 = item2.pick_names[0].clone();
        let hp2 = HolePlacement::new(&mesh2, id_mat, at2, pname2.as_ref()).unwrap();
        // Boss copy top is [15..25] x [-20..-10] at z=20; edges at x=25,y=-15 and x=20,y=-10
        let e1_idx = mesh2.edge_at([25., -15., 20.]).unwrap() as usize;
        let e2_idx = mesh2.edge_at([20., -10., 20.]).unwrap() as usize;
        let e1 = hp2.edge_at(e1_idx, [25., -15., 20.]).unwrap();
        let e2 = hp2.edge_at(e2_idx, [20., -10., 20.]).unwrap();
        let (epick, enames) = hp2.from_edges(&[e1, e2]).unwrap();
        doc2.set_hole_pick(h2, epick);
        doc2.set_pick_names(h2, enames);
        check!("hole-from-edges", &doc2);
        assert!(doc2.set_mirror(m2, Plane3::Yz, 1., false));
        check!("hole-from-edges-edited", &doc2);
        let re = measure_delta(&doc2, Some(m2), h2);
        // Copy shifts +2 in X -> x=21 becomes 23, y=-14 stays -14
        if let Err(e) = assert_near("hole-from-edges-edited", &re, [23., -14., 19.]) {
            findings.push(e);
        }
        println!("SIDE\thole-from-edges\tedited\tmarks={:?}\t{re}", extract_marks(&doc2.to_json()));

        // 3) Hole on_piece (Use Pick) moving an old hole onto a copy
        let (mut doc3, b3) = boss();
        let m3 = doc3.mirror_with_mode(b3, Plane3::Yz, 0., true, false).unwrap();
        let (h3, _) = later(&mut doc3, m3, [-20., -15., 20.], "Hole").unwrap();
        let mesh3 = build(&doc3, m3).unwrap();
        let f_copy = mesh3.face_at([20., -15., 20.], [0., 0., 1.]).unwrap() as usize;
        let item3 = doc3.item(h3).unwrap();
        let solid_model::Kind::Hole { at: at3, .. } = item3.kind else { unreachable!() };
        let hp3 = HolePlacement::on_piece(&mesh3, id_mat, f_copy, [20., -15., 20.], at3, item3.pick_names[0].as_ref()).unwrap();
        let coords = hp3.coordinates(FacePick { point: [20., -15., 20.], normal: [0., 0., 1.] });
        let (npick, nname) = hp3.at_offset(coords).unwrap();
        doc3.set_hole_pick(h3, npick);
        doc3.set_pick_names(h3, vec![nname]);
        check!("hole-on-piece", &doc3);
        assert!(doc3.set_mirror(m3, Plane3::Yz, 1., false));
        check!("hole-on-piece-edited", &doc3);
        let rop = measure_delta(&doc3, Some(m3), h3);
        if let Err(e) = assert_near("hole-on-piece-edited", &rop, [22., -15., 19.]) {
            findings.push(e);
        }
        println!("SIDE\thole-on-piece\tedited\tmarks={:?}\t{rop}", extract_marks(&doc3.to_json()));
    }

    // (H) RadialHole on a mirrored & patterned cylinder (both keep toggle and offset/pitch)
    {
        let mut doc = Document::new();
        let s = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(s, Outline::Circle { center: [-20., 0.], radius: 6. }).unwrap();
        let cyl = doc.extrude(s, 20.).unwrap();
        let m = doc.mirror_with_mode(cyl, Plane3::Yz, 0., true, true).unwrap();
        let pat = doc.pattern(m, lin(Axis::Y, 20., 2)).unwrap();
        let mesh = build(&doc, pat).unwrap();
        let pt = [26., 20., 10.];
        let norm = [1., 0., 0.];
        let part = MeshPart::Face(mesh.face_at(pt, norm).unwrap());
        let pick = mesh.cylinder_hole_pick(MeshHit { part, point: pt, normal: norm }).unwrap().unwrap();
        let root = doc.hole_on_cylinder(pat, pick, 2.).unwrap();
        assert!(doc.set_hole(root, 2., Some(3.)));
        check!("radial-nested-made", &doc);
        let marks = extract_marks(&doc.to_json());
        assert!(doc.set_mirror(m, Plane3::Yz, 1., false));
        assert!(doc.set_pattern(pat, lin(Axis::Y, 22., 2)));
        check!("radial-nested-edited", &doc);
        // Cylinder at (-20,0) -> mirror X=1 -> (22,0) -> pattern Y+22 -> (22,22). Hole on +X side -> x = 22 + 4.48962 = 26.48962
        let rr = measure_delta(&doc, Some(pat), root);
        if let Err(e) = assert_near("radial-nested-edited", &rr, [26.48962, 22., 10.]) {
            findings.push(e);
        }
        println!("SIDE\tradial-nested\tmarks={marks:?}\t{rr}");
    }

    // (I) Rib repeated by Mirror (feature mode, stock cloned inside Rib!) — row on Rib copy AND row on stock beneath Rib
    {
        let mut rdoc = Document::new();
        let plate = rect(&mut rdoc, [0., 0.], 100., 10.);
        let wall = boss_on(&mut rdoc, plate, [-20., -15., 10.], 10., 10.);
        let m = rdoc.mirror_with_mode(wall, Plane3::Yz, 0., true, false).unwrap();
        // Add a small Rib touching the original wall at x=-15..0, y=-15
        let rs = rdoc.add_sketch_placed(Plane::Xz, [0., -15., 0.], [0.; 3]).unwrap();
        rdoc.sketch_add_path(rs, [-15., -18.], &[Segment::Line { to: [-5., -10.] }], &[]).unwrap();
        let rkind = Kind::Rib { source: m, sketch: rs, thickness: 4., flipped: false };
        if let Ok(rib) = rdoc.commit_built_section(rdoc.revision(), &rkind) {
            if build(&rdoc, rib).is_ok() {
                let (root, base) = later(&mut rdoc, rib, [20., -15., 20.], "Extrude").unwrap();
                check!("rib-over-mirror-made", &rdoc);
                assert!(rdoc.set_mirror(m, Plane3::Yz, 1., false));
                check!("rib-over-mirror-edited", &rdoc);
                let rr = measure_delta(&rdoc, base, root);
                if let Err(e) = assert_near("rib-over-mirror-edited", &rr, [22., -15., 21.]) {
                    findings.push(e);
                }
                println!("SIDE\trib-over-mirror\tedited\t{rr}");
            }
        }
    }

    println!("SIDE_SUMMARY\tchecks={total_checks}\tfindings={}", findings.len());
    for f in &findings {
        println!("SIDE_FINDING\t{f}");
    }
}

// =========================================================================
// 3. LAW F: 24 DIVERSE MAIN-SAVED DOCUMENTS OPENED & EDITED ON BOTH BUILDS
// =========================================================================
fn build_lawf_suite() -> Vec<(String, Document, ItemId, P3, &'static str, Vec<(&'static str, Box<dyn Fn(&mut Document) -> bool>)>)> {
    let mut suite: Vec<(String, Document, ItemId, P3, &'static str, Vec<(&'static str, Box<dyn Fn(&mut Document) -> bool>)>)> = vec![];

    // 1-4: Mirror keep=true (Extrude, Cut, Hole, Plane)
    for row in ["Extrude", "Cut", "Hole", "Plane"] {
        let (mut d, b) = boss();
        let m = d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        suite.push((format!("01-mirror-keep-{row}"), d, m, [20., -15., 20.], row, vec![
            ("untick", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 0., false))),
            ("offset1", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 1., true))),
            ("suppress-resume", Box::new(move |d| d.set_suppressed(m, true) && d.set_suppressed(m, false))),
        ]));
    }
    // 5-6: Mirror keep=false (Extrude, Hole)
    for row in ["Extrude", "Hole"] {
        let (mut d, b) = boss();
        let m = d.mirror_with_mode(b, Plane3::Yz, 0., false, false).unwrap();
        suite.push((format!("02-mirror-nokeep-{row}"), d, m, [20., -15., 20.], row, vec![
            ("tick", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 0., true))),
            ("offset1", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 1., false))),
        ]));
    }
    // 7-9: Linear Pattern (Extrude, Hole, Plane)
    for row in ["Extrude", "Hole", "Plane"] {
        let (mut d, b) = boss();
        let p = d.pattern(b, lin(Axis::X, 20., 3)).unwrap();
        feature(&mut d, p);
        suite.push((format!("03-linpat-{row}"), d, p, [20., -15., 20.], row, vec![
            ("pitch21", Box::new(move |d| d.set_pattern(p, lin(Axis::X, 21., 3)))),
            ("count2", Box::new(move |d| d.set_pattern(p, lin(Axis::X, 20., 2)))),
        ]));
    }
    // 10-12: Nested Pattern + Mirror (Extrude, Hole, Plane)
    for row in ["Extrude", "Hole", "Plane"] {
        let (mut d, b) = boss();
        let inner = d.pattern(b, lin(Axis::X, 15., 2)).unwrap();
        feature(&mut d, inner);
        let outer = d.mirror_with_mode(inner, Plane3::Yz, 10., true, false).unwrap();
        suite.push((format!("04-nested-{row}"), d, outer, [25., -15., 20.], row, vec![
            ("inner-pitch13", Box::new(move |d| d.set_pattern(inner, lin(Axis::X, 13., 2)))),
            ("outer-untick", Box::new(move |d| d.set_mirror(outer, Plane3::Yz, 10., false))),
        ]));
    }
    // 13-14: Mirror of Mirror (Extrude, Cut)
    for row in ["Extrude", "Cut"] {
        let (mut d, b) = boss();
        let m1 = d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let m2 = d.mirror_with_mode(m1, Plane3::Xz, 0., true, false).unwrap();
        suite.push((format!("05-mm-{row}"), d, m2, [20., 15., 20.], row, vec![
            ("m1-untick", Box::new(move |d| d.set_mirror(m1, Plane3::Yz, 0., false))),
            ("m2-offset1", Box::new(move |d| d.set_mirror(m2, Plane3::Xz, 1., true))),
        ]));
    }
    // 15-16: Hole at sketch point under Mirror & Pattern (Extrude, Cut)
    for row in ["Extrude", "Cut"] {
        let mut d = Document::new();
        let plate = rect(&mut d, [0., 0.], 100., 20.);
        let pts = d.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        d.sketch_add_point(pts, [-20., -15.], &[]).unwrap();
        let h = d.hole_at_sketch_points(plate, pts, Default::default(), 10., Some(8.)).unwrap();
        let m = d.mirror_with_mode(h, Plane3::Yz, 0., true, false).unwrap();
        let p = d.pattern(m, lin(Axis::Y, 25., 2)).unwrap();
        feature(&mut d, p);
        suite.push((format!("06-drill-{row}"), d, p, [20., 10., 12.], row, vec![
            ("m-untick", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 0., false))),
            ("p-pitch26", Box::new(move |d| d.set_pattern(p, lin(Axis::Y, 26., 2)))),
        ]));
    }
    // 17-18: Whole-body Mirror & Pattern (Extrude, Hole)
    for row in ["Extrude", "Hole"] {
        let (mut d, b) = boss();
        let m = d.mirror_with_mode(b, Plane3::Yz, 60., true, true).unwrap();
        suite.push((format!("07-whole-mirror-{row}"), d, m, [140., -15., 20.], row, vec![
            ("untick", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 60., false))),
            ("offset61", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 61., true))),
        ]));
    }
    // 19-20: Grid pattern (Extrude, Hole)
    for row in ["Extrude", "Hole"] {
        let (mut d, b) = boss();
        let g = d.pattern(b, PatternKind::LinearGrid {
            axis: Some(Axis::X), spacing: 20., count: 3,
            second: PatternDirection { axis: Axis::Y, spacing: 25., count: 2 },
        }).unwrap();
        feature(&mut d, g);
        suite.push((format!("08-grid-{row}"), d, g, [20., 10., 20.], row, vec![
            ("pitch-x21", Box::new(move |d| d.set_pattern(g, PatternKind::LinearGrid {
                axis: Some(Axis::X), spacing: 21., count: 3,
                second: PatternDirection { axis: Axis::Y, spacing: 25., count: 2 },
            }))),
        ]));
    }
    // 21-24: Mirror beneath later features (Chamfer, Fillet, Shell, ExtrudeUntil)
    {
        let (mut d, b) = boss();
        let m = d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let c = d.chamfer(m, 1., vec![[50., 50., 5.]]).unwrap();
        suite.push(("09-chamfer-Extrude".into(), d, c, [20., -15., 20.], "Extrude", vec![
            ("untick", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 0., false))),
            ("offset1", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 1., true))),
        ]));
    }
    {
        let (mut d, b) = boss();
        let m = d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let f = d.fillet(m, 1., vec![[50., 50., 5.]]).unwrap();
        suite.push(("10-fillet-Hole".into(), d, f, [20., -15., 20.], "Hole", vec![
            ("untick", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 0., false))),
            ("offset1", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 1., true))),
        ]));
    }
    {
        let (mut d, b) = boss();
        let m = d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let sh = d.shell(m, 2., Some(FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] })).unwrap();
        suite.push(("11-shell-Extrude".into(), d, sh, [20., -15., 20.], "Extrude", vec![
            ("untick", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 0., false))),
            ("offset1", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 1., true))),
        ]));
    }
    {
        let (mut d, b) = boss();
        let m = d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap();
        let s = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0., 25.], size: [4., 4.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, m, s, -3.).unwrap().0;
        d.set_extrusion_end(cut, ExtrusionEnd::ThroughAll, None).unwrap();
        suite.push(("12-extrudeuntil-Extrude".into(), d, cut, [20., -15., 20.], "Extrude", vec![
            ("untick", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 0., false))),
            ("offset1", Box::new(move |d| d.set_mirror(m, Plane3::Yz, 1., true))),
        ]));
    }

    suite
}

fn cmd_make_lawf(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    let mut manifest = String::new();
    for (name, mut doc, body, p, row, _) in build_lawf_suite() {
        let (root, base) = later(&mut doc, body, p, row).unwrap();
        let text = doc.to_json();
        std::fs::write(dir.join(format!("{name}.solid")), &text).unwrap();
        let base_s = base.map_or("none".to_string(), |id| id.to_string());
        manifest.push_str(&format!("{name}\t{base_s}\t{root}\n"));
    }
    std::fs::write(dir.join("manifest.tsv"), manifest).unwrap();
    println!("LAW_F_MADE\t24");
}

fn cmd_eval_lawf(dir: &Path) {
    let manifest = std::fs::read_to_string(dir.join("manifest.tsv")).unwrap();
    let mut meta: HashMap<String, (Option<ItemId>, ItemId)> = HashMap::new();
    for line in manifest.lines() {
        let parts: Vec<_> = line.split('\t').collect();
        let base = if parts[1] == "none" { None } else { Some(parts[1].parse().unwrap()) };
        let root: ItemId = parts[2].parse().unwrap();
        meta.insert(parts[0].to_string(), (base, root));
    }
    for (name, _, _, _, _, edits) in build_lawf_suite() {
        let orig = std::fs::read_to_string(dir.join(format!("{name}.solid"))).unwrap();
        let (base, root) = meta[&name];
        let opened = Document::from_json(&orig).unwrap();
        let resaved = opened.to_json();
        let byte_eq = resaved == orig;
        let notes = opened.open_notes().join(" | ");
        let m0 = measure_delta(&opened, base, root);
        println!(
            "LAWF\t{name}\topen\tbyte_eq={byte_eq}\thash={:016x}\tver={}\tnotes=[{notes}]\t{m0}",
            hash_str(&resaved),
            file_version(&resaved)
        );
        for (ename, edit) in edits {
            let mut d = Document::from_json(&orig).unwrap();
            let ok = edit(&mut d);
            let saved = d.to_json();
            let me = measure_delta(&d, base, root);
            println!(
                "LAWF\t{name}\t{ename}\tok={ok}\thash={:016x}\tver={}\tmarks={}\t{me}",
                hash_str(&saved),
                file_version(&saved),
                extract_marks(&saved).len()
            );
        }
    }
}

// =========================================================================
// 4. OLD HOLE ENTRIES (THE 6 CASES) + CHANGELOG CHECKS
// =========================================================================
fn cmd_old_holes(tag: &str, out_dir: &Path) {
    let dir = out_dir.join("old_holes");
    std::fs::create_dir_all(&dir).unwrap();
    // Create the 6 cases (Mirror/Pattern x offset/anchor/centred) as unmarked legacy files
    for rep_kind in ["Mirror", "Pattern"] {
        for mode in ["offset", "anchor", "centred"] {
            let file = dir.join(format!("{rep_kind}-{mode}.solid"));
            if tag == "main" {
                let (mut doc, b) = boss();
                let rep = if rep_kind == "Mirror" {
                    doc.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap()
                } else {
                    let p = doc.pattern(b, lin(Axis::X, 20., 3)).unwrap();
                    feature(&mut doc, p);
                    p
                };
                let mesh = build(&doc, rep).unwrap();
                let at = FacePick { point: [20., -15., 20.], normal: [0., 0., 1.] };
                let f = mesh.face_at(at.point, at.normal).unwrap() as usize;
                let mut n = mesh.face_name(f).unwrap().clone();
                let h = doc.hole(rep, 2., Some(2.), at).unwrap();
                match mode {
                    "offset" => {
                        n.set_offset([0., 0.]);
                        doc.set_pick_names(h, vec![Some(n)]);
                    }
                    "anchor" => {
                        let (pt, a) = mesh.anchored_hole_entry(&n, at).unwrap();
                        doc.set_hole_pick(h, pt);
                        doc.set_pick_names(h, vec![Some(a)]);
                    }
                    "centred" => {
                        n.set_centred();
                        doc.set_pick_names(h, vec![Some(n)]);
                    }
                    _ => unreachable!(),
                }
                std::fs::write(&file, doc.to_json()).unwrap();
            }
            let text = std::fs::read_to_string(&file).unwrap();
            let mut doc = Document::from_json(&text).unwrap();
            let rep = 6;
            let h = 7;
            // Convert through anchored_hole_entry as the app does on legacy holes
            let mesh0 = build(&doc, rep).unwrap();
            let solid_model::Kind::Hole { at, .. } = doc.item(h).unwrap().kind else { unreachable!() };
            let old_name = doc.item(h).unwrap().pick_names[0].clone().unwrap();
            let (conv_at, conv_name) = mesh0.anchored_hole_entry(&old_name, at).unwrap();
            doc.set_hole_pick(h, conv_at);
            doc.set_pick_names(h, vec![Some(conv_name)]);
            let after_conv = doc.to_json();
            // Now edit offset +1 or pitch +1 -> expect x = 20 (for 22) on BOTH builds!
            if rep_kind == "Mirror" {
                assert!(doc.set_mirror(rep, Plane3::Yz, 1., true));
            } else {
                assert!(doc.set_pattern(rep, lin(Axis::X, 21., 3)));
            }
            let m_edit = measure_delta(&doc, Some(rep), h);
            println!(
                "OLDHOLE\t{tag}\t{rep_kind}-{mode}\tconv_marks={}\t{m_edit}",
                extract_marks(&after_conv).len()
            );
            // On trial, also test picking the face again (as changelog says) -> should travel to x = 22!
            if tag == "trial" {
                let mut doc2 = Document::from_json(&text).unwrap();
                let m2 = build(&doc2, rep).unwrap();
                let at2 = FacePick { point: [20., -15., 20.], normal: [0., 0., 1.] };
                let f2 = m2.face_at(at2.point, at2.normal).unwrap() as usize;
                let fresh = m2.face_name(f2).unwrap().clone();
                let (pt2, name2) = m2.anchored_hole_entry(&fresh, at2).unwrap();
                doc2.set_hole_pick(h, pt2);
                doc2.set_pick_names(h, vec![Some(name2)]);
                let repicked = doc2.to_json();
                if rep_kind == "Mirror" {
                    assert!(doc2.set_mirror(rep, Plane3::Yz, 1., true));
                } else {
                    assert!(doc2.set_pattern(rep, lin(Axis::X, 21., 3)));
                }
                let m_repick = measure_delta(&doc2, Some(rep), h);
                println!(
                    "OLDHOLE_REPICK\t{tag}\t{rep_kind}-{mode}\tmarks={:?}\t{m_repick}",
                    extract_marks(&repicked)
                );
            }
        }
    }
}

fn cmd_changelog(tag: &str, out_dir: &Path) {
    // 1. Fused Across mirror (mirrorfuse1 still-open line):
    // Mirror across the boss's side face at x=-15 (keep=true, feature mode): coplanar top faces merge!
    let (mut doc, b) = boss();
    let m0 = build(&doc, b).unwrap();
    let side = m0.face_at([-15., -15., 15.], [1., 0., 0.]).unwrap() as usize;
    let mirror = doc.mirror_on_face(b, m0.face_name(side).unwrap().clone()).unwrap();
    // Copy top is at (-10, -15, 20) fused with original (-20, -15, 20)
    let (root, base) = later(&mut doc, mirror, [-10., -15., 20.], "Extrude").unwrap();
    let saved = doc.to_json();
    let m_keep = measure_delta(&doc, base, root);
    assert!(doc.set_mirror(mirror, Plane3::Yz, 0., false));
    let m_untick = measure_delta(&doc, base, root);
    println!(
        "CHANGELOG\t{tag}\tfused-mirror\tmarks={:?}\tkeep=[{m_keep}]\tuntick=[{m_untick}]",
        extract_marks(&saved)
    );

    // 2. Version-46 refusal on main:
    let v46_path = out_dir.join("f1/C-Extrude--as-saved.solid.unchecked");
    if v46_path.exists() {
        let v46 = std::fs::read_to_string(&v46_path).unwrap();
        match Document::from_json(&v46) {
            Ok(_) => println!("CHANGELOG\t{tag}\tv46-open\tOPENED"),
            Err(e) => println!("CHANGELOG\t{tag}\tv46-open\tREFUSED\t{e}"),
        }
    }
}

// =========================================================================
// 5. MAKE STOCKS FOR THE 7 KINDS IN WINDOWS (saved by main so both open!)
// =========================================================================
fn cmd_make_kinds_stocks(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    // All stocks are built so that the copy's top face sits clearly visible in Front view (or Top/Right for RadialHole)
    // Boss is at (-20,-15,10..20) on plate [-50..50] x [-50..50] x [0..10].
    // Under Mirror YZ offset 0 keep=true -> copy top at (20, -15, 20).
    // Under Pattern Linear X spacing 20 count 3 -> copy 2 at (0,-15,20), copy 3 at (20,-15,20).
    // Note: in `Front` view (looking along -Z? Wait: let's check what Front/Top views look at in review-ci's win_replay.sh!
    // In win_replay.sh: `press:Front fit click:20,-15`! Wait: Front view looks down +Z onto XY plane (X right, Y up)!
    // So clicking (20,-15) in Front view hits the +Z face at (20, -15, 20)!
    let make_base = |kind: &str, rep: &str| -> (Document, ItemId) {
        if kind == "HoleToNext" {
            // Shelled plate so Up to Next finds a void (cavity inside)!
            let mut d = Document::new();
            let plate = rect(&mut d, [0., 0.], 100., 20.);
            let b = boss_on(&mut d, plate, [-20., -15., 20.], 10., 10.);
            let sh = d.shell(b, 2., None).unwrap(); // closed hollow shell!
            let r = if rep == "Mirror" {
                d.mirror_with_mode(sh, Plane3::Yz, 60., true, true).unwrap()
                // Wait: whole-body mirror at X=60 puts copy boss at (140, -15, 30) — let's keep it simpler!
            } else {
                d.pattern(sh, lin(Axis::X, 110., 2)).unwrap()
            };
            // Wait: even simpler! Mirror the boss FIRST (feature mode), THEN shell the whole body (closed cavity), THEN HoleToNext on the plate at (0, 25, 20)!
            let _ = (d, r);
            let mut d = Document::new();
            let plate = rect(&mut d, [0., 0.], 100., 20.);
            let b = boss_on(&mut d, plate, [-20., -15., 20.], 10., 10.);
            let r = if rep == "Mirror" {
                d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap()
            } else {
                let p = d.pattern(b, lin(Axis::X, 20., 3)).unwrap();
                feature(&mut d, p);
                p
            };
            // Closed hollow shell (wall 2 mm) so HoleToNext at (0, 25, 20) breaks into the internal void!
            let sh = d.shell(r, 2., None).unwrap();
            let h = d.hole(sh, 4., None, FacePick { point: [0., 25., 20.], normal: [0., 0., 1.] }).unwrap();
            assert!(d.set_hole_to_next(h, true));
            return (d, h);
        }
        if kind == "RadialHole" {
            // Plate with boss + a cylinder post at (0, 25, 10..26) with a RadialHole on the post!
            // Repeat is BELOW the RadialHole!
            let (mut d, b) = boss();
            let r = if rep == "Mirror" {
                d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap()
            } else {
                let p = d.pattern(b, lin(Axis::X, 20., 3)).unwrap();
                feature(&mut d, p);
                p
            };
            let sc = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
            d.try_sketch_add(sc, Outline::Circle { center: [0., 25.], radius: 8. }).unwrap();
            let post = d.extrude_on_body(CombineMode::Union, r, sc, 16.).unwrap().0;
            let m = build(&d, post).unwrap();
            let pt = [8., 25., 18.];
            let norm = [1., 0., 0.];
            let part = MeshPart::Face(m.face_at(pt, norm).unwrap());
            let pick = m.cylinder_hole_pick(MeshHit { part, point: pt, normal: norm }).unwrap().unwrap();
            let rh = d.hole_on_cylinder(post, pick, 3.).unwrap();
            assert!(d.set_hole(rh, 3., Some(4.)));
            return (d, rh);
        }
        if kind == "DeferredRepeat" {
            // Mirror Across a face (or Linear Pattern along an edge) -> DeferredRepeat node!
            let (mut d, b) = boss();
            if rep == "Mirror" {
                // Mirror across a face of an auxiliary block at x=0 (so copy doesn't fuse with original boss at x=-20!)
                let m_b = build(&d, b).unwrap();
                let side = m_b.face_at([-15., -15., 15.], [1., 0., 0.]).unwrap() as usize;
                let mirror = d.mirror_on_face(b, m_b.face_name(side).unwrap().clone()).unwrap();
                // Shift offset by 15 so mirror plane is at x=0, copy boss at (20, -15, 20)!
                assert!(d.set_mirror(mirror, Plane3::Yz, 15., true));
                return (d, mirror);
            } else {
                // Linear Pattern along the plate's bottom straight edge (+X direction)
                let m_b = build(&d, b).unwrap();
                let edge_i = m_b.edge_at([0., -50., 10.]).unwrap() as usize;
                let se = m_b.straight_edge_name(edge_i).unwrap();
                let pat = d.pattern_on_edge(b, 20., 3, se).unwrap();
                feature(&mut d, pat);
                // Check which direction copy 3 landed (+20 or -20)
                let mp = build(&d, pat).unwrap();
                if mp.face_at([20., -15., 20.], [0., 0., 1.]).is_none() {
                    // flip spacing sign
                    assert!(d.set_pattern(pat, PatternKind::LinearEdge { spacing: -20., count: 3 }));
                }
                return (d, pat);
            }
        }
        // Standard base: boss -> Mirror or Pattern, then apply the kind ABOVE the repeat!
        let (mut d, b) = boss();
        let r = if rep == "Mirror" {
            d.mirror_with_mode(b, Plane3::Yz, 0., true, false).unwrap()
        } else {
            let p = d.pattern(b, lin(Axis::X, 20., 3)).unwrap();
            feature(&mut d, p);
            p
        };
        let top_id = match kind {
            "ExtrudeUntil" => {
                // Extrude on top of plate at (0, 25) Cut Up to the bottom face of the plate!
                let m = build(&d, r).unwrap();
                let bot_i = m.face_at([0., 0., 0.], [0., 0., -1.]).unwrap() as usize;
                let bot_name = m.face_name(bot_i).unwrap().clone();
                let s = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
                d.try_sketch_add(s, Outline::Rect { center: [0., 25.], size: [4., 4.] }).unwrap();
                let cut = d.extrude_on_body(CombineMode::Cut, r, s, -3.).unwrap().0;
                d.set_extrusion_end(cut, ExtrusionEnd::UpToFace, Some(bot_name)).unwrap();
                cut
            }
            "OnFace" => {
                // A feature sketched on the plate's top face (0, 25, 10) -> OnFace!
                boss_on(&mut d, r, [0., 25., 10.], 6., 4.)
            }
            "OnPlane" => {
                // A Reference Plane offset from plate's top face, then a sketch + Cut/Union on that plane -> OnPlane!
                let m = build(&d, r).unwrap();
                let f = m.face_at([0., 25., 10.], [0., 0., 1.]).unwrap() as usize;
                let (name, grid, plane) = m.sketch_support(f).unwrap();
                let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
                let pid = d.add_reference_plane(
                    ReferencePlane {
                        support: PlaneSupport::Face(PlaneFace { target: r, grid, plane }),
                        offset: 2.,
                    },
                    vec![name],
                ).unwrap();
                let s = d.add_sketch_on_plane(pid).unwrap();
                d.try_sketch_add(s, Outline::Rect { center: to_local(&fr, [0., 25., 12.]), size: [6., 6.] }).unwrap();
                d.extrude_on_body(CombineMode::Union, r, s, -4.).unwrap().0
            }
            "SketchHoles" => {
                // A sketch with TWO points on the plate at (0, 25) and (12, 25) -> SketchHoles!
                let s = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
                d.sketch_add_point(s, [0., 25.], &[]).unwrap();
                d.sketch_add_point(s, [12., 25.], &[]).unwrap();
                d.hole_at_sketch_points(r, s, Default::default(), 4., Some(4.)).unwrap()
            }
            _ => unreachable!("{kind}"),
        };
        (d, top_id)
    };

    for kind in [
        "ExtrudeUntil",
        "OnFace",
        "OnPlane",
        "DeferredRepeat",
        "SketchHoles",
        "RadialHole",
        "HoleToNext",
    ] {
        for rep in ["Mirror", "Pattern"] {
            let (doc, root) = make_base(kind, rep);
            let m = build(&doc, root).unwrap_or_else(|e| panic!("stock {kind}-{rep} failed: {e}"));
            let target_z = if kind == "HoleToNext" { 30. } else { 20. };
            assert!(
                m.face_at([20., -15., target_z], [0., 0., 1.]).is_some(),
                "stock {kind}-{rep} missing copy top at (20,-15,{target_z})"
            );
            let path = dir.join(format!("{kind}-{rep}.solid"));
            std::fs::write(&path, doc.to_json()).unwrap();
            println!(
                "STOCK\t{kind}\t{rep}\troot={root}\tvol={:.6}\tc=({:.4},{:.4},{:.4})\tz={target_z}",
                m.volume, m.centre[0], m.centre[1], m.centre[2]
            );
        }
    }
}

// =========================================================================
// 6. MEASURE ANY SAVED DOCUMENT
// =========================================================================
fn cmd_measure(path: &Path, base_arg: Option<ItemId>, root_arg: Option<ItemId>) {
    let text = std::fs::read_to_string(path).unwrap();
    let ver = file_version(&text);
    let marks = extract_marks(&text);
    match Document::from_json(&text) {
        Err(e) => println!("MEASURE\t{}\tREFUSED\tver={ver}\tmarks={marks:?}\t{e}", path.display()),
        Ok(doc) => {
            let notes = doc.open_notes().join(" | ");
            let roots: Vec<ItemId> = if let Some(r) = root_arg {
                vec![r]
            } else {
                doc.items().iter().filter(|i| doc.parent_of(i.id).is_none() && i.is_body()).map(|i| i.id).collect()
            };
            let mut parts = Vec::new();
            for r in roots {
                let base = base_arg.or_else(|| doc.inputs_of(r).first().map(|i| i.id));
                let delta = measure_delta(&doc, base, r);
                let solo = match build(&doc, r) {
                    Ok(m) => format!("root_vol={:.6} root_c=({:.6},{:.6},{:.6}) exact={}", m.volume, m.centre[0], m.centre[1], m.centre[2], m.exact),
                    Err(e) => format!("root_err={}", e.replace(['\t', '\n'], " ")),
                };
                parts.push(format!("id={r} [{solo}] [delta_vs_{base:?}: {delta}]"));
            }
            println!(
                "MEASURE\t{}\tOPENED\tver={ver}\tmarks={marks:?}\tnotes=[{notes}]\t{}",
                path.display(),
                parts.join(" ; ")
            );
        }
    }
}

fn cmd_side2() {
    let mut checks = 0usize;
    let mut findings: Vec<String> = Vec::new();
    macro_rules! check {
        ($label:expr, $doc:expr) => {{
            checks += 1;
            if let Err(e) = check_roundtrip($label, $doc) {
                println!("FAIL2\t{e}");
                findings.push(e);
            }
        }};
    }

    // 1. Repeat of a feature that itself stands on a copy!
    // Boss (-20,-15) -> Mirror1 YZ(0, keep=true) -> Boss2 (4x4x4) on copy at (20,-15,20..24)
    // -> Pattern1 (feature repeat of Boss2, Y spacing 20, count 2) -> copy of Boss2 at (20,5,24)
    // Wait: Boss2 sits on the mirrored boss (20,-15), Pattern1 repeats Boss2 in Y by +20 to (20,5) (on plate? plate is z=10, boss is z=20, so let's make Boss2 on copy of plate or wide boss!)
    {
        let mut doc = Document::new();
        let plate = rect(&mut doc, [0., 0.], 100., 10.);
        // Wide boss (-30..-10) x (-30..30) x (10..20)
        let s = doc.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Rect { center: [-20., 0.], size: [20., 60.] }).unwrap();
        let wb = doc.extrude_on_body(CombineMode::Union, plate, s, 10.).unwrap().0;
        let m1 = doc.mirror_with_mode(wb, Plane3::Yz, 0., true, false).unwrap();
        // Boss2 on copy of wide boss at (20, -15, 20), 6x6x4 -> top at z=24
        let b2 = boss_on(&mut doc, m1, [20., -15., 20.], 6., 4.);
        // Pattern1 (feature mode) of b2 along Y spacing 25 count 2 -> copy at (20, 10, 24)
        let p1 = doc.pattern(b2, lin(Axis::Y, 25., 2)).unwrap();
        feature(&mut doc, p1);
        // Row R on top of copy of b2 at (20, 10, 24)!
        let (root, base) = later(&mut doc, p1, [20., 10., 24.], "Extrude").unwrap();
        check!("feat-on-copy-repeated-made", &doc);
        let marks = extract_marks(&doc.to_json());
        let r0 = measure_delta(&doc, base, root);
        println!("SIDE2\tfeat-on-copy-repeated\tmade\tmarks={marks:?}\t{r0}");
        // Edit m1 (untick Keep, offset 1 -> wide boss copy shifts +2 in X to x=22, so b2 & its pattern shift to x=22!)
        // AND edit p1 (pitch 25 -> 27 -> copy of b2 shifts to y=-15+27=12)!
        assert!(doc.set_mirror(m1, Plane3::Yz, 1., false));
        assert!(doc.set_pattern(p1, lin(Axis::Y, 27., 2)));
        check!("feat-on-copy-repeated-edited", &doc);
        let r1 = measure_delta(&doc, base, root);
        println!("SIDE2\tfeat-on-copy-repeated\tedited\t{r1}");
        if let Err(e) = assert_near("feat-on-copy-repeated-edited", &r1, [22., 12., 25.]) {
            findings.push(e);
        }
        // Also test Hole on that same copy of b2 (at x=24, y=12, clear of the 1x1 stud at x=22)!
        let (hroot, hbase) = later(&mut doc, root, [24., 12., 24.], "Hole").unwrap();
        check!("feat-on-copy-repeated-hole-made", &doc);
        assert!(doc.set_mirror(m1, Plane3::Yz, 2., false));
        assert!(doc.set_pattern(p1, lin(Axis::Y, 28., 2)));
        check!("feat-on-copy-repeated-hole-edited", &doc);
        let rh = measure_delta(&doc, hbase, hroot);
        println!("SIDE2\tfeat-on-copy-repeated-hole\tedited\t{rh}");
        if let Err(e) = assert_near("feat-on-copy-repeated-hole-edited", &rh, [26., 13., 23.]) {
            findings.push(e);
        }
    }

    // 2. Non-monotonic IDs via wrap_body (insert-between), THEN create a new row on the 3-deep copy!
    {
        let (mut doc, b) = boss();
        let inner = doc.pattern(b, lin(Axis::X, 12., 2)).unwrap();
        feature(&mut doc, inner);
        let outer = doc.mirror_with_mode(inner, Plane3::Yz, 10., true, true).unwrap();
        // Insert Pattern Y (whole_body=true) BETWEEN inner(6) and outer(7) -> mid gets id 8!
        let mid = doc.wrap_body(inner, |d| d.pattern(inner, lin(Axis::Y, 25., 2))).unwrap();
        // Copy (inner=1, mid=1, outer=1): (-20,-15) -> +X12 (-8,-15) -> +Y25 (-8,10) -> mirror X=10 (28,10,20)
        let (root, base) = later(&mut doc, outer, [28., 10., 20.], "Extrude").unwrap();
        check!("nonmono-3deep-made", &doc);
        let marks = extract_marks(&doc.to_json());
        let r0 = measure_delta(&doc, base, root);
        println!("SIDE2\tnonmono-3deep\tids=({inner},{mid},{outer})\tmarks={marks:?}\t{r0}");
        assert!(doc.set_pattern(inner, lin(Axis::X, 13., 2)));
        assert!(doc.set_pattern(mid, lin(Axis::Y, 27., 2)));
        assert!(doc.set_mirror(outer, Plane3::Yz, 11., false));
        check!("nonmono-3deep-edited", &doc);
        // (-20+13=-7, -15+27=12) -> mirror X=11 -> (29, 12, 21)
        let r1 = measure_delta(&doc, base, root);
        println!("SIDE2\tnonmono-3deep\tedited\t{r1}");
        if let Err(e) = assert_near("nonmono-3deep-edited", &r1, [29., 12., 21.]) {
            findings.push(e);
        }
    }

    // 3. Tilted Across mirror (45° chamfered face) + row on reflected copy!
    {
        let mut doc = Document::new();
        let plate = rect(&mut doc, [0., 0.], 100., 10.);
        let b = boss_on(&mut doc, plate, [-20., -15., 10.], 10., 10.);
        // Chamfer the +X,+Z edge of the plate at (50, 0, 10) by size 4 -> 45° face at normal (+1/sqrt2, 0, +1/sqrt2)!
        // Better: chamfer the +X,+Y vertical edge of the plate at (50, 50, 5) by size 10 -> 45° vertical face in XY!
        // Normal of that chamfer is (+1/sqrt2, +1/sqrt2, 0), passing through (45, 45, 5), i.e., x + y = 90!
        let ch = doc.chamfer(b, 10., vec![[50., 50., 5.]]).unwrap();
        let mch = build(&doc, ch).unwrap();
        let n45 = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2, 0.];
        let cf = mch.face_at([45., 45., 5.], n45).unwrap() as usize;
        let mirror = doc.mirror_on_face(ch, mch.face_name(cf).unwrap().clone()).unwrap();
        // Set offset = -45*sqrt(2) = -63.639610... or just offset = -30*sqrt(2)?
        // Wait: with offset = 0, plane is x + y = 90. Reflecting (-20, -15) across x+y=90:
        // d = ((-20)+(-15) - 90)/sqrt(2) = -125/sqrt(2); reflected = (-20, -15) - 2*d*n = (105, 110)!
        // Whole body is mirrored across x+y=90! Let's check face at (105, 110, 20)!
        let mm = build(&doc, mirror).unwrap();
        assert!(mm.face_at([105., 110., 20.], [0., 0., 1.]).is_some(), "missing 45-deg reflected boss");
        for row in ["Extrude", "Hole", "Plane"] {
            let mut d = Document::from_json(&doc.to_json()).unwrap();
            let (root, base) = later(&mut d, mirror, [105., 110., 20.], row).unwrap();
            check!(&format!("tilted-across-{row}-made"), &d);
            // Untick Keep + change offset from 0 to +sqrt(2) (shifts plane by +sqrt(2) along n45 -> x+y = 92 -> reflection shifts by (+2,+2) to (107,112)!)
            let off = std::f64::consts::SQRT_2;
            assert!(d.set_mirror(mirror, Plane3::Yz, off, false));
            check!(&format!("tilted-across-{row}-edited"), &d);
            let res = measure_delta(&d, base, root);
            let ez = match row { "Extrude" => 21., "Hole" => 19., _ => 24. };
            println!("SIDE2\ttilted-across-{row}\tedited\tmarks={:?}\t{res}", extract_marks(&d.to_json()));
            if let Err(e) = assert_near(&format!("tilted-across-{row}-edited"), &res, [107., 112., ez]) {
                findings.push(e);
            }
        }
    }

    // 4. Circular Pattern about Z (90° x4 -> 60° x4) with Extrude, Hole, Plane
    {
        let (mut doc, b) = boss();
        let pat = doc.pattern(b, PatternKind::Circular {
            axis: Axis::Z, center: [0., 0., 0.], angle: 90., count: 4,
        }).unwrap();
        feature(&mut doc, pat);
        // Copy 1 (+90° about Z): (-20, -15) -> (15, -20) or (-15, 20)
        let mp = build(&doc, pat).unwrap();
        let (p0, sign) = if mp.face_at([15., -20., 20.], [0., 0., 1.]).is_some() {
            ([15., -20., 20.], 1.0f64)
        } else {
            ([-15., 20., 20.], -1.0f64)
        };
        // Change angle to 60°: rotate (-20, -15) by sign * 60° about Z!
        // Note: if +90 mapped (-20,-15) -> (15,-20), that's (x', y') = (-y, x) = +90° CCW! Wait: (-(-15), -20) = (15, -20)! YES, CCW!
        // For CCW by 60°: x' = x cos60 - y sin60 = -10 + 15*sqrt(3)/2 = 2.990381; y' = x sin60 + y cos60 = -20*sqrt(3)/2 - 7.5 = -24.820508
        let th = sign * 60.0f64.to_radians();
        let ex = -20. * th.cos() - (-15.) * th.sin();
        let ey = -20. * th.sin() + (-15.) * th.cos();
        for row in ["Extrude", "Hole", "Plane"] {
            let mut d = Document::from_json(&doc.to_json()).unwrap();
            let (root, base) = later(&mut d, pat, p0, row).unwrap();
            check!(&format!("circular-z-{row}-made"), &d);
            assert!(d.set_pattern(pat, PatternKind::Circular {
                axis: Axis::Z, center: [0., 0., 0.], angle: 60., count: 4,
            }));
            check!(&format!("circular-z-{row}-edited"), &d);
            let res = measure_delta(&d, base, root);
            let ez = match row { "Extrude" => 21., "Hole" => 19., _ => 24. };
            println!("SIDE2\tcircular-z-{row}\tedited\tmarks={:?}\texp=({ex:.4},{ey:.4},{ez})\t{res}", extract_marks(&d.to_json()));
            if let Err(e) = assert_near(&format!("circular-z-{row}-edited"), &res, [ex, ey, ez]) {
                findings.push(e);
            }
        }
    }

    // 5. Rib repeated by Mirror (feature mode, stock cloned inside Rib!) + row on copy of Rib AND row on copy of stock!
    {
        let mut doc = Document::new();
        // L-shaped body: base plate [-50..50] x [-50..50] x [0..10], vertical wall [-50..-40] x [-50..50] x [10..40]
        let plate = rect(&mut doc, [0., 0.], 100., 10.);
        let s = doc.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Rect { center: [-45., 0.], size: [10., 100.] }).unwrap();
        let wall = doc.extrude_on_body(CombineMode::Union, plate, s, 30.).unwrap().0;
        // Mirror the wall across YZ (x=0, keep=true) so we have two opposing walls at x=-45 and x=+45!
        let m_wall = doc.mirror_with_mode(wall, Plane3::Yz, 0., true, false).unwrap();
        // Add a Rib in XZ plane at y = -20 connecting the wall (-40, 30) to plate (-20, 10)
        // Wait: in Plane::Xz, sketch coordinates (u, v) map to (x, -z) or (x, z)? Let's check plane_axes(Plane::Xz):
        // u = [1,0,0], v = [0,0,-1], n = [0,1,0]. So (u, v) = (-40, -30) -> (-40, -20, 30) and (-20, -10) -> (-20, -20, 10)!
        let rs = doc.add_sketch_placed(Plane::Xz, [0., -20., 0.], [0.; 3]).unwrap();
        doc.sketch_add_path(rs, [-40., -30.], &[Segment::Line { to: [-20., -10.] }], &[]).unwrap();
        let rib = doc.commit_built_section(doc.revision(), &Kind::Rib {
            source: m_wall, sketch: rs, thickness: 4., flipped: false,
        }).unwrap();
        // Now Pattern the Rib (feature mode!) along Y spacing 40 count 2 -> copy of Rib at y = +20!
        let p_rib = doc.pattern(rib, lin(Axis::Y, 40., 2)).unwrap();
        feature(&mut doc, p_rib);
        let m_pr = build(&doc, p_rib).unwrap();
        // Check a row on the side face of the copied Rib at (-35, 22, 15) normal [0,1,0] AND a row on the mirrored wall top at (45, 0, 40)!
        let f_rib = m_pr.face_at([-35., 22., 15.], [0., 1., 0.]).unwrap() as usize;
        let (rname, rgrid, rplane) = m_pr.sketch_support(f_rib).unwrap();
        let rfr = m_pr.resolve_sketch_plane(&rname, &rgrid, rplane).unwrap();
        let sk1 = doc.add_sketch(rplane);
        doc.attach_sketch(sk1, p_rib, rname, rgrid, rplane, (rfr.position, rfr.rotation)).unwrap();
        doc.try_sketch_add(sk1, Outline::Rect { center: to_local(&rfr, [-35., 22., 15.]), size: [1., 1.] }).unwrap();
        let e1 = doc.extrude_on_body(CombineMode::Union, p_rib, sk1, 2.).unwrap().0;
        check!("rib-feature-repeat-made", &doc);
        // Also place a row on the mirrored wall copy at (45, 0, 40) ABOVE the patterned Rib!
        let (e2, _) = later(&mut doc, e1, [45., 0., 40.], "Extrude").unwrap();
        check!("rib-feature-repeat-both-made", &doc);
        println!("SIDE2\trib-feat-repeat\tmade\tmarks={:?}", extract_marks(&doc.to_json()));
        // Edit BOTH p_rib spacing 40 -> 42 (e1 moves y=23 -> y=25) AND m_wall offset 0 -> 1 (e2 moves x=45 -> x=47)!
        assert!(doc.set_pattern(p_rib, lin(Axis::Y, 42., 2)));
        assert!(doc.set_mirror(m_wall, Plane3::Yz, 1., true));
        check!("rib-feature-repeat-both-edited", &doc);
        let res_e1 = measure_delta(&doc, Some(p_rib), e1);
        let res_e2 = measure_delta(&doc, Some(e1), e2);
        println!("SIDE2\trib-feat-repeat\te1(rib-copy)={res_e1}");
        println!("SIDE2\trib-feat-repeat\te2(wall-copy)={res_e2}");
        if let Err(e) = assert_near("rib-feat-repeat-e1", &res_e1, [-35., 25., 15.]) {
            findings.push(e);
        }
        if let Err(e) = assert_near("rib-feat-repeat-e2", &res_e2, [47., 0., 41.]) {
            findings.push(e);
        }
    }

    println!("SIDE2_SUMMARY\tchecks={checks}\tfindings={}", findings.len());
    for f in &findings {
        println!("SIDE2_FINDING\t{f}");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("f1") => cmd_f1(Path::new(&args[2])),
        Some("side") => cmd_side(Path::new(&args[2])),
        Some("side2") => cmd_side2(),
        Some("make-lawf") => cmd_make_lawf(Path::new(&args[2])),
        Some("eval-lawf") => cmd_eval_lawf(Path::new(&args[2])),
        Some("old-holes") => cmd_old_holes(&args[2], Path::new(&args[3])),
        Some("changelog") => cmd_changelog(&args[2], Path::new(&args[3])),
        Some("make-kinds-stocks") => cmd_make_kinds_stocks(Path::new(&args[2])),
        Some("measure") => {
            let base = args.get(3).and_then(|s| s.parse().ok());
            let root = args.get(4).and_then(|s| s.parse().ok());
            cmd_measure(Path::new(&args[2]), base, root);
        }
        _ => {
            eprintln!("usage: cn-probe <f1|side|make-lawf|eval-lawf|old-holes|changelog|make-kinds-stocks|measure> ...");
            std::process::exit(2);
        }
    }
}
