//! Temporary measurement probe for repeatin1 stage 1 (Parts C & D).
//! Writes table_c.tsv and table_d.tsv to the report folder; removed before hand-back.

use solid_engine::{
    FacePick, Mesh, MeshEngine, NodeTag, Outline, PatternStep, PickName, Plane, Plane3, Repeat,
    RepeatOperation, Solid, SurfaceName, P3,
};
use solid_model::{Axis, CombineMode, Document, ExtrusionEnd, ItemId, PatternKind};
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
const OUT_DIR: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1";

fn build_exact(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let solid = doc.tagged_solid_of(id).expect("solid");
    let m = engine
        .build_within(&solid, CPU)
        .unwrap_or_else(|e| panic!("build {id}: {}", e.message));
    assert!(m.exact, "not exact for {id}");
    m
}

fn to_local(fr: solid_engine::SketchFrame, pt: P3) -> [f64; 2] {
    let (u, v, _) = fr.axes();
    let d = [
        pt[0] - fr.position[0],
        pt[1] - fr.position[1],
        pt[2] - fr.position[2],
    ];
    [
        d[0] * u[0] + d[1] * u[1] + d[2] * u[2],
        d[0] * v[0] + d[1] * v[1] + d[2] * v[2],
    ]
}

fn boss_at(doc: &mut Document, engine: &mut MeshEngine, cx: f64, cy: f64) -> (ItemId, ItemId) {
    let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    doc.try_sketch_add(
        s,
        Outline::Rect {
            center: [0., 0.],
            size: [100., 100.],
        },
    )
    .unwrap();
    let plate = doc.extrude(s, 10.).unwrap();
    let m = build_exact(engine, doc, plate);
    let top = m.face_at([0., 0., 10.], [0., 0., 1.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(top).unwrap();
    let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation))
        .unwrap();
    let c = to_local(fr, [cx, cy, 10.]);
    doc.try_sketch_add(
        sk,
        Outline::Rect {
            center: c,
            size: [10., 10.],
        },
    )
    .unwrap();
    let (boss, _) = doc.extrude_on_body(CombineMode::Union, plate, sk, 10.).unwrap();
    (plate, boss)
}

fn collect_instance_repeats(f: &SurfaceName, out: &mut BTreeSet<(u64, u32)>) {
    if let Some(rest) = f.role.strip_prefix("instance ") {
        if let Ok(slot) = rest.parse::<u32>() {
            out.insert((f.item, slot));
        }
    }
    for p in &f.parents {
        collect_instance_repeats(p, out);
    }
}

/// Collect all `(repeat_id, slot)` markers present in the body's face names.
fn body_instance_markers(m: &Mesh) -> BTreeSet<(u64, u32)> {
    let mut out = BTreeSet::new();
    for p in m.face_names.iter().flatten() {
        for f in p.faces.iter().chain(p.ends.iter().flatten()) {
            collect_instance_repeats(f, &mut out);
        }
    }
    out
}

fn linear_x(doc: &mut Document, target: ItemId, spacing: f64) -> ItemId {
    let p = doc
        .pattern(
            target,
            PatternKind::Linear {
                axis: Axis::X,
                spacing,
                count: 2,
            },
        )
        .unwrap();
    doc.set_whole_body(p, false);
    p
}

fn chamfer_at(engine: &mut MeshEngine, doc: &mut Document, target: ItemId, pt: P3) -> ItemId {
    let m = build_exact(engine, doc, target);
    let e = m.edge_at(pt).unwrap_or_else(|| panic!("no edge at {pt:?} on {target}")) as usize;
    let nm = m.edge_name_at(e, pt).unwrap();
    let ch = doc.chamfer(target, 1.0, vec![pt]).unwrap();
    doc.set_pick_names(ch, vec![Some(nm)]);
    ch
}

#[test]
fn probe_part_c_finding1() {
    let mut engine = MeshEngine::new();
    let mut rows = vec![
        "scenario\trepeats_in_doc\trepeats_in_makers\trepeats_marking_body\tin_makers_not_marking\tslots_in_body\torig_builds_now\tcopy_builds_now\tunqual_builds_now\tnote".to_string(),
    ];

    let check_mesh = |scenario: &str,
                      doc: &Document,
                      body_id: ItemId,
                      rep_ids: &[ItemId],
                      orig_ch: Option<ItemId>,
                      copy_ch: Option<ItemId>,
                      unqual_ch: Option<ItemId>,
                      note: &str,
                      engine: &mut MeshEngine,
                      rows: &mut Vec<String>| {
        let solid = doc.tagged_solid_of(body_id).unwrap();
        let m = engine.build_within(&solid, CPU).unwrap();
        let markers = body_instance_markers(&m);
        let marked_ids: BTreeSet<u64> = markers.iter().map(|&(id, _)| id).collect();
        // Check which repeat ids are in `solid` tags (makers):
        let in_makers: BTreeSet<u64> = rep_ids
            .iter()
            .copied()
            .filter(|&id| {
                // `Makers::makes` checks `has_item` via a dummy SurfaceName { item: id, curve: None }
                m.face_names.len() > 0 && {
                    let probe = doc.tagged_solid_of(body_id).unwrap();
                    // Check by probing a FaceName or inspecting tags indirectly:
                    // Actually test by running a PickName with `SurfaceName { item: id, role: "instance 0" }`
                    // Wait: we can check directly on `solid` JSON/debug or `doc`!
                    // Even simpler: `doc.item(id)` is unsuppressed and in `body_id`'s input chain -> its tag is in `origins.tags`!
                    // Verify via `format!("{probe:?}")` containing `item: {id},`!
                    format!("{probe:?}").contains(&format!("item: {id},"))
                }
            })
            .collect();
        let in_makers_not_marking: Vec<u64> = in_makers
            .iter()
            .copied()
            .filter(|id| !marked_ids.contains(id))
            .collect();

        let builds = |id_opt: Option<ItemId>, eng: &mut MeshEngine| -> String {
            let Some(id) = id_opt else {
                return "-".into();
            };
            let hb = doc.build_history(id, eng, &|| false).unwrap();
            let fails: Vec<_> = hb.rows.values().filter_map(|r| r.reason()).collect();
            if fails.is_empty() {
                "true".into()
            } else {
                format!("false ({})", fails[0])
            }
        };

        let orig_b = builds(orig_ch, engine);
        let copy_b = builds(copy_ch, engine);
        let unq_b = builds(unqual_ch, engine);

        rows.push(format!(
            "{scenario}\t{rep_ids:?}\t{in_makers:?}\t{marked_ids:?}\t{in_makers_not_marking:?}\t{markers:?}\t{orig_b}\t{copy_b}\t{unq_b}\t{note}"
        ));
    };

    // 1. All 72 nested repeat cells (review-bz): mirror_of_pattern & pattern_of_mirror
    let a = [-15., -15., 20.];
    let b = [-15., 15., 20.];
    let c = [15., -15., 20.];
    let d = [15., 15., 20.];
    let mut nested_mismatch_count = 0usize;
    let mut nested_total = 0usize;
    for order in ["mirror_of_pattern", "pattern_of_mirror"] {
        for (state, off_inner, off_outer) in [
            ("both_on", false, false),
            ("inner_off", true, false),
            ("outer_off", false, true),
            ("both_off", true, true),
        ] {
            let mut doc = Document::new();
            let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
            let (inner, outer) = if order == "mirror_of_pattern" {
                let p = linear_x(&mut doc, boss, 30.);
                let m = doc.mirror_with_mode(p, Plane3::Xz, 0., true, false).unwrap();
                (p, m)
            } else {
                let m = doc.mirror_with_mode(boss, Plane3::Xz, 0., true, false).unwrap();
                let p = linear_x(&mut doc, m, 30.);
                (m, p)
            };
            let base_json = doc.to_json();
            let ch_a = chamfer_at(&mut engine, &mut doc, outer, a);
            let mut d_b = Document::from_json(&base_json).unwrap();
            let ch_b = chamfer_at(&mut engine, &mut d_b, outer, b);
            let mut d_c = Document::from_json(&base_json).unwrap();
            let ch_c = chamfer_at(&mut engine, &mut d_c, outer, c);
            let mut d_d = Document::from_json(&base_json).unwrap();
            let ch_d = chamfer_at(&mut engine, &mut d_d, outer, d);
            // Unqualified pick control (made before repeats, then wrapped):
            let mut doc_unq = Document::new();
            let (_, boss_u) = boss_at(&mut doc_unq, &mut engine, -20., -15.);
            let ch_u = chamfer_at(&mut engine, &mut doc_unq, boss_u, a);
            let (in_u, out_u) = if order == "mirror_of_pattern" {
                let p = doc_unq.wrap_body(boss_u, |dd| Some(linear_x(dd, boss_u, 30.))).unwrap();
                let m = doc_unq.wrap_body(p, |dd| dd.mirror_with_mode(p, Plane3::Xz, 0., true, false)).unwrap();
                (p, m)
            } else {
                let m = doc_unq.wrap_body(boss_u, |dd| dd.mirror_with_mode(boss_u, Plane3::Xz, 0., true, false)).unwrap();
                let p = doc_unq.wrap_body(m, |dd| Some(linear_x(dd, m, 30.))).unwrap();
                (m, p)
            };
            if off_inner {
                doc.set_suppressed(inner, true);
                d_b.set_suppressed(inner, true);
                d_c.set_suppressed(inner, true);
                d_d.set_suppressed(inner, true);
                doc_unq.set_suppressed(in_u, true);
            }
            if off_outer {
                doc.set_suppressed(outer, true);
                d_b.set_suppressed(outer, true);
                d_c.set_suppressed(outer, true);
                d_d.set_suppressed(outer, true);
                doc_unq.set_suppressed(out_u, true);
            }
            let b_ok = d_b.build_history(ch_b, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
            let c_ok = d_c.build_history(ch_c, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
            let d_ok = d_d.build_history(ch_d, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
            let unq_ok = doc_unq.build_history(ch_u, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none());
            nested_total += 1;
            let solid = doc.tagged_solid_of(outer).unwrap();
            let m = engine.build_within(&solid, CPU).unwrap();
            let markers = body_instance_markers(&m);
            let marked_ids: BTreeSet<u64> = markers.iter().map(|&(id, _)| id).collect();
            let in_makers: BTreeSet<u64> = [inner, outer]
                .into_iter()
                .filter(|&id| format!("{solid:?}").contains(&format!("item: {id},")))
                .collect();
            let diff: Vec<u64> = in_makers.iter().copied().filter(|id| !marked_ids.contains(id)).collect();
            if !diff.is_empty() {
                nested_mismatch_count += 1;
            }
            check_mesh(
                &format!("nested/{order}/{state}"),
                &doc,
                outer,
                &[inner, outer],
                Some(ch_a),
                None,
                None,
                &format!("b_ok={b_ok} c_ok={c_ok} d_ok={d_ok} unqual_ok={unq_ok}"),
                &mut engine,
                &mut rows,
            );
        }
    }

    // 2. Seed feature suppressed under a feature repeat (Boss suppressed under Linear Pattern!)
    {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let pat = linear_x(&mut doc, boss, 30.);
        let ch_plate = chamfer_at(&mut engine, &mut doc, pat, [50., 0., 10.]);
        let ch_boss = chamfer_at(&mut engine, &mut doc, ch_plate, a);
        doc.set_suppressed(boss, true);
        check_mesh(
            "seed_boss_suppressed_under_linear_feature",
            &doc,
            pat,
            &[pat],
            Some(ch_boss),
            None,
            None,
            "boss itself suppressed -> pat passes plate through with pat tag still in Makers",
            &mut engine,
            &mut rows,
        );
    }

    // 3. Seed feature suppressed under a CHAIN (Boss suppressed under Mirror of Linear Pattern!)
    {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let pat = linear_x(&mut doc, boss, 30.);
        let mir = doc.mirror_with_mode(pat, Plane3::Xz, 0., true, false).unwrap();
        doc.set_suppressed(boss, true);
        check_mesh(
            "seed_boss_suppressed_under_chain",
            &doc,
            mir,
            &[pat, mir],
            None,
            None,
            None,
            "seed suppressed -> BOTH pat and mir pass plate through with tags in Makers",
            &mut engine,
            &mut rows,
        );
    }

    // 4. Whole-body outer repeat over suppressed inner feature repeat!
    {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let pat = linear_x(&mut doc, boss, 30.);
        let mir = doc.mirror_with_mode(pat, Plane3::Yz, 60., true, true).unwrap();
        let ch = chamfer_at(&mut engine, &mut doc, mir, a);
        doc.set_suppressed(pat, true);
        check_mesh(
            "whole_mirror_over_suppressed_inner_linear",
            &doc,
            mir,
            &[pat, mir],
            Some(ch),
            None,
            None,
            "whole-body outer still marks body (instance 0 & 1); inner pat is suppressed",
            &mut engine,
            &mut rows,
        );
    }

    // 5. Hole repeat where ALL copies land off the part (layout.passed_body!)
    {
        let mut doc = Document::new();
        let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = doc.extrude(s, 20.).unwrap();
        let m0 = build_exact(&mut engine, &doc, plate);
        let at = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
        let f = m0.face_at(at.point, at.normal).unwrap() as usize;
        let n = m0.face_name(f).unwrap().clone();
        let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
        let hole = doc.hole(plate, 10., Some(8.), at).unwrap();
        doc.set_pick_names(hole, vec![Some(n)]);
        // First make a valid pattern (spacing 30 -> copy cuts at +10,-15), put Chamfer on original hole rim
        let pat = doc.pattern(hole, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 }).unwrap();
        doc.set_whole_body(pat, false);
        let ch = chamfer_at(&mut engine, &mut doc, pat, [-15., -15., 20.]);
        // Now move copy off the part (spacing 200 -> copy at +180,-15 misses plate!) -> layout.passed_body!
        assert!(doc.set_pattern(pat, PatternKind::Linear { axis: Axis::X, spacing: 200., count: 2 }));
        check_mesh(
            "hole_repeat_all_copies_off_part_passed_body",
            &doc,
            pat,
            &[pat],
            Some(ch),
            None,
            None,
            "when all hole copies miss, bindings.rs:915 sets layout.passed_body -> body has NO pat marks yet pat is in Makers!",
            &mut engine,
            &mut rows,
        );
    }

    // 6. Mirror with keep=false (body has ONLY instance 1, NO instance 0!)
    {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let mir = doc.mirror_with_mode(boss, Plane3::Xz, 0., true, false).unwrap();
        let base = doc.to_json();
        let ch_orig = chamfer_at(&mut engine, &mut doc, mir, a);
        let mut d_copy = Document::from_json(&base).unwrap();
        let ch_copy = chamfer_at(&mut engine, &mut d_copy, mir, b);
        doc.set_mirror(mir, Plane3::Xz, 0., false);
        d_copy.set_mirror(mir, Plane3::Xz, 0., false);
        check_mesh(
            "mirror_keep_false",
            &doc,
            mir,
            &[mir],
            Some(ch_orig),
            None,
            None,
            &format!(
                "body carries (mir, 1) -> mir IS marking body, so orig pick MUST fail (copy builds={})",
                d_copy.build_history(ch_copy, &mut engine, &|| false).unwrap().rows.values().all(|r| r.failure.is_none())
            ),
            &mut engine,
            &mut rows,
        );
    }

    // 7. Mirror cutting the boss (x=-17, partial merge: top & front merged via common_surface, left/right still marked!)
    {
        let mut doc = Document::new();
        let (_, boss) = boss_at(&mut doc, &mut engine, -20., -15.);
        let mir = doc.mirror_with_mode(boss, Plane3::Yz, -17., true, false).unwrap();
        check_mesh(
            "mirror_cutting_boss_partial_merge",
            &doc,
            mir,
            &[mir],
            None,
            None,
            None,
            "top & front merged via common_surface (no instance), left/right still carry instance 0 & 1",
            &mut engine,
            &mut rows,
        );
    }

    // 8. Mirror whose copy lands off the plate (Cut mirror where copy removes nothing)
    {
        let mut doc = Document::new();
        let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = doc.extrude(s, 20.).unwrap();
        let m0 = build_exact(&mut engine, &doc, plate);
        let top = m0.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
        let (name, grid, plane) = m0.sketch_support(top).unwrap();
        let fr = m0.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sk = doc.add_sketch(plane);
        doc.attach_sketch(sk, plate, name, grid, plane, (fr.position, fr.rotation)).unwrap();
        doc.try_sketch_add(sk, Outline::Rect { center: to_local(fr, [-20., -15., 20.]), size: [10., 10.] }).unwrap();
        let (pocket, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk, -8.).unwrap();
        let mir = doc.mirror_with_mode(pocket, Plane3::Yz, 40., true, false).unwrap();
        let ch = chamfer_at(&mut engine, &mut doc, mir, [-15., -15., 20.]);
        check_mesh(
            "pocket_mirror_copy_off_plate",
            &doc,
            mir,
            &[mir],
            Some(ch),
            None,
            None,
            "copy cuts air at x=+100, original pocket still carries instance 0",
            &mut engine,
            &mut rows,
        );
    }

    // 9. Nested Hole: Mirror of Linear Pattern of Hole, inner suppressed!
    {
        let mut doc = Document::new();
        let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
        let plate = doc.extrude(s, 20.).unwrap();
        let m0 = build_exact(&mut engine, &doc, plate);
        let at = FacePick { point: [-20., -15., 20.], normal: [0., 0., 1.] };
        let f = m0.face_at(at.point, at.normal).unwrap() as usize;
        let n = m0.face_name(f).unwrap().clone();
        let (at, n) = m0.anchored_hole_entry(&n, at).unwrap_or((at, n));
        let hole = doc.hole(plate, 10., Some(8.), at).unwrap();
        doc.set_pick_names(hole, vec![Some(n)]);
        let pat = linear_x(&mut doc, hole, 30.);
        let mir = doc.mirror_with_mode(pat, Plane3::Xz, 0., true, false).unwrap();
        let ch = chamfer_at(&mut engine, &mut doc, mir, [-15., -15., 20.]);
        doc.set_suppressed(pat, true);
        check_mesh(
            "nested_hole_inner_suppressed",
            &doc,
            mir,
            &[pat, mir],
            Some(ch),
            None,
            None,
            "same Finding 1 on chained Hole repeat: outer mir in Makers but marks 0 faces",
            &mut engine,
            &mut rows,
        );
    }

    std::fs::write(format!("{OUT_DIR}/table_c.tsv"), rows.join("\n") + "\n").unwrap();
    println!("PART C SUMMARY: nested_total={nested_total}, nested_in_makers_not_marking={nested_mismatch_count}");
    for r in &rows {
        println!("{r}");
    }
}

#[test]
fn probe_part_d_finding4() {
    let mut engine = MeshEngine::new();
    let mut lines = vec!["line\tdeciding_body_exists\tresult\tdetail".to_string()];

    // --- T3: hole_instances repeat ids in Makers::from_tags (edge_match.rs:59-61) ---
    // Case 3a: Raw engine Solid via Repeat::solid_for(tagged_hole, Some(repeat_id)) WITHOUT outer .tagged(repeat_tag)
    {
        let plate = Solid::Box { size: [100., 100., 20.] }.tagged(NodeTag::new(1, "Box 1"));
        let hole = Solid::Hole {
            solid: Box::new(plate),
            shape: Default::default(),
            diameter: 10.,
            depth: Some(8.),
            at: FacePick { point: [-20., -15., 10.], normal: [0., 0., 1.] },
        }
        .tagged(NodeTag::new(2, "Hole 1"));
        // Repeat with owner = Some(99), NOT wrapped in .tagged(NodeTag::new(99, ...))!
        let rep_solid = Repeat {
            operation: RepeatOperation::Pattern {
                step: PatternStep::Linear([30., 0., 0.]),
                count: 2,
            },
            position: [0.; 3],
            rotation: [0.; 3],
            whole_body: false,
            seed: Some(2),
        }
        .solid_for(hole, Some(99))
        .unwrap();
        let m = engine.build_within(&rep_solid, CPU).unwrap();
        let markers = body_instance_markers(&m);
        let floor_idx = m.face_at([-20., -15., 2.], [0., 0., 1.]).unwrap() as usize;
        let (floor_name, grid, plane) = m.sketch_support(floor_idx).unwrap();
        // Now construct a saved pick that ALSO has an absent outer repeat 77:
        // `2:floor[99:instance 0, 77:instance 0]`!
        // WITH T3: 99 IS in makers (via hole_instances) -> only 77 is stripped -> matches `2:floor[99:instance 0]` -> Ok!
        // WITHOUT T3: 99 is NOT in makers -> BOTH 99 and 77 are stripped -> `2:floor` != `2:floor[99:instance 0]` -> Err("is gone")!
        let mut saved = floor_name.clone();
        saved.faces[0].parents.push(SurfaceName {
            item: 77,
            role: "instance 0".into(),
            curve: None,
            parents: vec![],
        });
        saved.faces[0].parents.sort();
        let lookup = m.resolve_sketch_plane(&saved, &grid, plane);
        let raw_has_99_tag = format!("{rep_solid:?}").contains("item: 99,");
        lines.push(format!(
            "T3_hole_instances_in_Makers\tyes_raw_engine_only\tlookup_ok={}\traw Repeat::solid_for(hole, Some(99)) without outer tag: has_tag_99={raw_has_99_tag}, body_markers={markers:?}, floor={floor_name:?}; Document::recipe_of ALWAYS wraps repeats in .tagged(tag_for()) at document.rs:949",
            lookup.is_ok()
        ));
    }

    // --- T5: Solid::has_origin strip (names.rs:426) ---
    // Build a REAL Document: standalone prism (Extrude 1) + Linear Pattern 1 (whole_body=true) + Chamfer 1 & UpToFace on original Extrude 1.
    // Remove Linear Pattern 1 alone, then set draft=5.0 on Extrude 1 so Extrude 1 stays in the recipe (`has_origin_exact` sees Extrude 1)
    // while becoming approximate (drafted rectangle builds as triangles -> build(source, Exact) returns Ok(None) -> hits source.has_origin(f) in bindings.rs:803 & 992!).
    {
        let mut doc = Document::new();
        let s1 = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
        doc.try_sketch_add(s1, Outline::Rect { center: [-20., -15.], size: [16., 16.] }).unwrap();
        let prism = doc.extrude(s1, 20.).unwrap();
        let pat = doc.pattern(prism, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 }).unwrap();
        let base_json = doc.to_json();
        let ch = chamfer_at(&mut engine, &mut doc, pat, [-12., -15., 20.]);

        let mut doc_utf = Document::from_json(&base_json).unwrap();
        let m_pat = build_exact(&mut engine, &doc_utf, pat);
        let bf = m_pat.face_at([-20., -15., 20.], [0., 0., 1.]).unwrap() as usize;
        let bfn = m_pat.face_name(bf).unwrap().clone();
        let s3 = doc_utf.add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3]).unwrap();
        doc_utf.try_sketch_add(s3, Outline::Circle { center: [-20., -15.], radius: 2. }).unwrap();
        let (utf, _) = doc_utf.extrude_on_body(CombineMode::Cut, pat, s3, 5.).unwrap();
        doc_utf.set_extrusion_end(utf, ExtrusionEnd::UpToFace, Some(bfn)).unwrap();

        // Remove Linear Pattern 1 alone on both docs
        doc.delete_unasked(&[pat], &HashSet::new()).unwrap();
        doc_utf.delete_unasked(&[pat], &HashSet::new()).unwrap();
        // Now add draft=5.0 to Extrude 1 -> drafted rectangle builds as triangles (not exact), while Extrude 1 IS still in source!
        doc.set_extrude_draft(prism, 5.0).unwrap();
        doc_utf.set_extrude_draft(prism, 5.0).unwrap();

        let hb_ch = doc.build_history(ch, &mut engine, &|| false).unwrap();
        let ch_err = hb_ch.rows[&ch].reason().map(str::to_owned);
        let ch_kind = hb_ch.rows[&ch].failure.as_ref().map(|e| format!("{e:?}"));

        let hb_utf = doc_utf.build_history(utf, &mut engine, &|| false).unwrap();
        let utf_err = hb_utf.rows[&utf].reason().map(str::to_owned);
        let utf_kind = hb_utf.rows[&utf].failure.as_ref().map(|e| format!("{e:?}"));

        lines.push(format!(
            "T5_Solid_has_origin_chamfer\tyes_real_document\tkind={ch_kind:?} err={ch_err:?}\tdrafted Extrude 1 stays in recipe while approximate -> hits bindings.rs:992 has_origin; with T5: could not verify (Other), without T5: is gone (MissingPick)"
        ));
        lines.push(format!(
            "T5_Solid_has_origin_uptoface\tyes_real_document\tkind={utf_kind:?} err={utf_err:?}\tdrafted Extrude 1 stays in recipe while approximate -> hits bindings.rs:803 has_origin; with T5: Could not verify (Other), without T5: is gone (MissingPick)"
        ));
    }

    std::fs::write(format!("{OUT_DIR}/table_d.tsv"), lines.join("\n") + "\n").unwrap();
    for l in &lines {
        println!("{l}");
    }
}
