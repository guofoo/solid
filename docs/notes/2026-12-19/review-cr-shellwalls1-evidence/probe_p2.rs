use solid_engine::{
    shown_step, Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Profile, Segment, Solid,
};
use solid_model::{Axis, CombineMode, Document, Kind, PatternKind, Shape, ShapeKind};
use std::io::Write;
use std::path::Path;

fn box_face(size: [f64; 3], i: usize) -> FacePick {
    let mut point = [0.; 3];
    let mut normal = [0.; 3];
    normal[i / 2] = if i % 2 == 0 { 1. } else { -1. };
    point[i / 2] = normal[i / 2] * size[i / 2] / 2.;
    FacePick { point, normal }
}

fn format_num(v: f64, err: f64) -> String {
    let m = solid_engine::Bounded { value: v, error: err };
    if m.readable(None).is_none() {
        return "UNAVAILABLE".to_string();
    }
    let s = format!("{:.3}", m.shown());
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn poly_profile(pts: &[[f64; 2]]) -> Profile {
    Profile {
        outlines: vec![Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }],
    }
}

fn summarize_mesh(m: &Mesh) -> String {
    let sv = m.shown_volume(0.);
    let sa = m.shown_area(0.);
    format!(
        "OK\tex={}\ttris={}\tv={:.9}\ta={:.9}\tsh_v={}\tv_step={}\tsh_a={}\ta_step={}\treason={}",
        m.exact,
        m.indices.len() / 3,
        sv.value,
        sa.value,
        format_num(sv.value, sv.error),
        shown_step(sv.error),
        format_num(sa.value, sa.error),
        shown_step(sa.error),
        m.approximation_reason().unwrap_or("-")
    )
}

#[test]
fn run_probe_p2() {
    let mode = std::env::var("PROBE_MODE").expect("PROBE_MODE=main|trial");
    let base_dir = Path::new("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cr");
    let later_dir = base_dir.join("later30");
    std::fs::create_dir_all(&later_dir).unwrap();
    let out_path = base_dir.join(format!("probe_p2_{mode}.tsv"));
    let mut out = std::fs::File::create(&out_path).unwrap();

    // =========================================================================
    // PART 1: 30+ DOCUMENTS SAVED BY MAIN WITH A TRIANGLE SHELL + LATER FEATURE
    // =========================================================================
    if mode == "main" {
        // Helper to make a triangle-shell base document:
        // Notice:
        // - Base A: 40x30x20 box, open 5 faces (+X,-X,+Y,-Y,+Z) leaving -Z plate? No, let's use
        //   multiple stocks that are GUARANTEED exact=false on main's Shell AND A2 on trial!
        //   (1) 40x30x20 box, wall t=0.05 (exact refuses 0.05 on box -> exact=false on main!)
        //   (2) 120000x80000x60000 box, wall t=2000 (size > 100000 -> exact=false on main!)
        //   (3) 40x30x20 box, open 5 faces, wall t=2 (exact=false on main!)
        //   (4) 80x60x40 box, 3 top chamfers c=1, wall t=2 (let's check if exact=false on main!)
        //   (5) 40x30x20 box, wall t=2 with a small cut / or 120000x80000x60000 with 1,2,3 openings!
        //   (6) 60x40x30 box with 2mm chamfer on 1 edge, wall t=0.05 (exact=false!)
        // Let's generate 36 documents and verify EVERY ONE has shell exact==false AND root builds OK on main!
        let mut docs: Vec<(String, Document, solid_model::ItemId, solid_model::ItemId)> = Vec::new();

        // Stock builders returning (doc, shell_id, box_size, wall_t)
        let make_thin_box = |w: f64, h: f64, d: f64, t: f64, open_idxs: &[usize]| {
            let mut doc = Document::new();
            let b = doc.add(ShapeKind::Box);
            doc.set_shape(b, Shape::Box { width: w, height: h, depth: d });
            let picks = open_idxs.iter().map(|&i| box_face([w, h, d], i)).collect();
            let sh = doc.shell_faces(b, t, picks).unwrap();
            (doc, sh)
        };

        // 1..6: FILLET on triangle Shells
        for (idx, (sz, t, opens, rad, edge)) in [
            ([120000., 80000., 60000.], 2000., vec![2], 500., [60000., -40000., 0.]),
            ([120000., 80000., 60000.], 2000., vec![2, 3], 500., [60000., 0., 30000.]),
            ([120000., 80000., 60000.], 2000., vec![0, 2], 500., [-60000., -40000., 0.]),
            ([40., 30., 20.], 2., vec![0, 1, 2, 3, 4], 0.5, [20., 0., -10.]),
            ([60., 40., 30.], 0.05, vec![2], 0.5, [30., -20., 0.]),
            ([80., 60., 40.], 0.05, vec![0, 2], 0.5, [-40., -30., 0.]),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut doc, sh) = make_thin_box(sz[0], sz[1], sz[2], t, &opens);
            let f = doc.fillet(sh, rad, vec![edge]).unwrap();
            docs.push((format!("d{:02}_fillet", idx + 1), doc, sh, f));
        }

        // 7..12: CHAMFER on triangle Shells
        for (idx, (sz, t, opens, csz, edge)) in [
            ([120000., 80000., 60000.], 2000., vec![2], 500., [60000., -40000., 0.]),
            ([120000., 80000., 60000.], 2000., vec![2, 3], 500., [60000., 0., 30000.]),
            ([120000., 80000., 60000.], 2000., vec![0, 2, 4], 500., [-60000., -40000., 0.]),
            ([40., 30., 20.], 2., vec![0, 1, 2, 3, 4], 0.5, [20., 0., -10.]),
            ([60., 40., 30.], 0.05, vec![2], 0.5, [30., -20., 0.]),
            ([80., 60., 40.], 0.05, vec![2, 3], 0.5, [40., 0., 20.]),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut doc, sh) = make_thin_box(sz[0], sz[1], sz[2], t, &opens);
            let c = doc.chamfer(sh, csz, vec![edge]).unwrap();
            docs.push((format!("d{:02}_chamfer", idx + 7), doc, sh, c));
        }

        // 13..18: HOLE on triangle Shells (outer wall, bottom wall, inner wall!)
        for (idx, (sz, t, opens, dia, depth, pick)) in [
            ([120000., 80000., 60000.], 2000., vec![2], 6000., Some(2000.), FacePick { point: [0., -40000., 0.], normal: [0., -1., 0.] }),
            ([120000., 80000., 60000.], 2000., vec![2], 6000., None, FacePick { point: [60000., 0., 0.], normal: [1., 0., 0.] }),
            ([120000., 80000., 60000.], 2000., vec![2, 3], 6000., Some(1500.), FacePick { point: [0., 0., 30000.], normal: [0., 0., 1.] }),
            ([40., 30., 20.], 2., vec![0, 1, 2, 3, 4], 4., None, FacePick { point: [0., 0., -10.], normal: [0., 0., -1.] }),
            ([60., 40., 30.], 0.05, vec![2], 4., None, FacePick { point: [0., -20., 0.], normal: [0., -1., 0.] }),
            ([80., 60., 40.], 0.05, vec![0, 2], 6., None, FacePick { point: [-40., 0., 0.], normal: [-1., 0., 0.] }),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut doc, sh) = make_thin_box(sz[0], sz[1], sz[2], t, &opens);
            let h = doc.hole(sh, dia, depth, pick).unwrap();
            docs.push((format!("d{:02}_hole", idx + 13), doc, sh, h));
        }

        // 19..24: CUT on triangle Shells (boolean difference with a Box / Cylinder tool)
        for (idx, (sz, t, opens, c_sz, c_pos)) in [
            ([120000., 80000., 60000.], 2000., vec![2], [20000., 20000., 80000.], [0., 0., 0.]),
            ([120000., 80000., 60000.], 2000., vec![2, 3], [140000., 20000., 20000.], [0., 0., 0.]),
            ([120000., 80000., 60000.], 2000., vec![0, 2], [20000., 20000., 20000.], [-55000., -35000., 0.]),
            ([40., 30., 20.], 2., vec![0, 1, 2, 3, 4], [10., 10., 10.], [0., 0., -10.]),
            ([60., 40., 30.], 0.05, vec![2], [10., 10., 40.], [0., 0., 0.]),
            ([80., 60., 40.], 0.05, vec![2, 3], [90., 10., 10.], [0., 0., 0.]),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut doc, sh) = make_thin_box(sz[0], sz[1], sz[2], t, &opens);
            let tool = doc.add(ShapeKind::Box);
            doc.set_shape(tool, Shape::Box { width: c_sz[0], height: c_sz[1], depth: c_sz[2] });
            doc.set_position(tool, c_pos);
            let cut = doc.combine(CombineMode::Cut, &[sh, tool]).unwrap();
            docs.push((format!("d{:02}_cut", idx + 19), doc, sh, cut));
        }

        // 25..30: PATTERN & MIRROR on triangle Shells
        for (idx, (sz, t, opens, kind)) in [
            ([120000., 80000., 60000.], 2000., vec![2], 0usize),
            ([120000., 80000., 60000.], 2000., vec![2, 3], 1),
            ([40., 30., 20.], 2., vec![0, 1, 2, 3, 4], 2),
            ([60., 40., 30.], 0.05, vec![2], 3),
            ([80., 60., 40.], 0.05, vec![0, 2], 4),
            ([40., 30., 20.], 2., vec![0, 1, 2, 3, 4], 5),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut doc, sh) = make_thin_box(sz[0], sz[1], sz[2], t, &opens);
            let root = match kind {
                0 => doc.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: 140000., count: 2 }).unwrap(),
                1 => doc.pattern(sh, PatternKind::Circular { axis: Axis::Y, center: [100000., 0., 0.], angle: 180., count: 2 }).unwrap(),
                2 => doc.pattern(sh, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: 3 }).unwrap(),
                3 => doc.pattern(sh, PatternKind::Linear { axis: Axis::X, spacing: 70., count: 2 }).unwrap(),
                4 => doc.mirror(sh, Plane3::Yz, 60., true).unwrap(),
                _ => doc.mirror(sh, Plane3::Xy, -15., true).unwrap(),
            };
            docs.push((format!("d{:02}_pattern", idx + 25), doc, sh, root));
        }

        // 31..36: SKETCH ON FACE + EXTRUDE (boss or cut) on triangle Shells!
        // Note: sketch_support on a triangle mesh might use face_at; let's try attaching on outer & inner & rim faces!
        for (idx, (sz, t, opens, fpt, fnrm, mode_c, depth)) in [
            ([120000., 80000., 60000.], 2000., vec![2], [0., -40000., 0.], [0., -1., 0.], CombineMode::Union, 5000.),
            ([120000., 80000., 60000.], 2000., vec![2], [60000., 0., 0.], [1., 0., 0.], CombineMode::Cut, -5000.),
            ([120000., 80000., 60000.], 2000., vec![2], [0., -38000., 0.], [0., 1., 0.], CombineMode::Union, 5000.), // INNER floor face!
            ([40., 30., 20.], 2., vec![0, 1, 2, 3, 4], [0., 0., -10.], [0., 0., -1.], CombineMode::Union, 4.),
            ([60., 40., 30.], 0.05, vec![2], [0., -20., 0.], [0., -1., 0.], CombineMode::Union, 3.),
            ([80., 60., 40.], 0.05, vec![2, 3], [40., 0., 0.], [1., 0., 0.], CombineMode::Union, 4.),
        ]
        .into_iter()
        .enumerate()
        {
            let (mut doc, sh) = make_thin_box(sz[0], sz[1], sz[2], t, &opens);
            let mut eng = MeshEngine::new();
            let sm = eng.build(&doc.tagged_solid_of(sh).unwrap()).unwrap();
            let f = sm.face_at(fpt, fnrm);
            if let Some(fi) = f {
                if let Some((name, grid, plane)) = sm.sketch_support(fi as usize) {
                    if let Ok(frame) = sm.resolve_sketch_plane(&name, &grid, plane) {
                        let sk = doc.add_sketch(plane);
                        doc.attach_sketch(sk, sh, name, grid, plane, (frame.position, frame.rotation)).unwrap();
                        let r = (sz[0] * 0.05).min(10000.);
                        doc.sketch_add(sk, Outline::Rect { center: [0., 0.], size: [r, r] }).unwrap();
                        let (feat, _) = doc.extrude_on_body(mode_c, sh, sk, depth).unwrap();
                        docs.push((format!("d{:02}_sketchface", idx + 31), doc, sh, feat));
                    } else {
                        writeln!(out, "later30\td{:02}_sketchface\tsetup\tERR\tresolve_sketch_plane=None", idx + 31).unwrap();
                    }
                } else {
                    // Fallback: placed sketch on face without lasting name (e.g. if mesh has no face name)
                    writeln!(out, "later30\td{:02}_sketchface\tsetup\tERR\tsketch_support=None(ex={})", idx + 31, sm.exact).unwrap();
                }
            } else {
                writeln!(out, "later30\td{:02}_sketchface\tsetup\tERR\tface_at=None", idx + 31).unwrap();
            }
        }

        // Save all built later30 docs and evaluate on main!
        let mut manifest = Vec::new();
        for (name, doc, sh, root) in &docs {
            let json = doc.to_json();
            let path = later_dir.join(format!("{name}.solid.unchecked"));
            std::fs::write(&path, &json).unwrap();
            manifest.push(format!("{name}\t{sh}\t{root}"));
            let reopened = Document::from_json(&json).unwrap();
            for (rname, mut eng) in [
                ("mesh_only", MeshEngine::mesh_only()),
                ("for_command", MeshEngine::for_command()),
                ("new", MeshEngine::new()),
            ] {
                let sh_res = eng.build(&reopened.tagged_solid_of(*sh).unwrap());
                let sh_str = match sh_res {
                    Ok(m) => summarize_mesh(&m),
                    Err(e) => format!("ERR\tmsg={}", e.message),
                };
                let rt_res = eng.build(&reopened.tagged_solid_of(*root).unwrap());
                let rt_str = match rt_res {
                    Ok(m) => summarize_mesh(&m),
                    Err(e) => format!("ERR\tmsg={}", e.message),
                };
                writeln!(out, "later30_sh\t{name}\t{rname}\t{sh_str}").unwrap();
                writeln!(out, "later30_rt\t{name}\t{rname}\t{rt_str}").unwrap();
            }
        }
        std::fs::write(later_dir.join("manifest.tsv"), manifest.join("\n") + "\n").unwrap();

        // Also save Finding 1 (chev_600m) and Finding 2 (draft_doc_wrong) as .solid.unchecked for hidden windows!
        {
            // Finding 2: 80x60x40 drafted extrusion, c=1.2, deg=atan(1.2/40), t=1, both Z ends open
            let mut doc = Document::new();
            let sk = doc.add_sketch(Plane::Xy);
            doc.sketch_centre_rectangle(sk, [0., 0.], [80., 60.], None, false, &[]).unwrap();
            let ex = doc.extrude(sk, 40.).unwrap();
            let deg = (1.2_f64 / 40.).atan().to_degrees();
            doc.set_extrude_draft(ex, deg).unwrap();
            let _sh = doc.shell_faces(ex, 1.0, vec![
                FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] },
                FacePick { point: [0., 0., 40.], normal: [0., 0., 1.] },
            ]).unwrap();
            std::fs::write(base_dir.join("docs/finding2_draft_wrong.solid.unchecked"), doc.to_json()).unwrap();
        }
        {
            // Finding 1: 600m chevron, t=40000, top Z open
            let chev_pts = [
                [-300000., -300000.], [300000., -300000.], [300000., 300000.], [100000., 300000.],
                [0., 85550.], [-100000., 300000.], [-300000., 300000.],
            ];
            let mut doc = Document::new();
            let sk = doc.add_sketch(Plane::Xy);
            doc.sketch_add(sk, Outline::Path {
                start: chev_pts[0],
                segments: chev_pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
            }).unwrap();
            let ex = doc.extrude(sk, 300000.).unwrap();
            let _sh = doc.shell_faces(ex, 40000., vec![
                FacePick { point: [0., -200000., 300000.], normal: [0., 0., 1.] },
            ]).unwrap();
            std::fs::write(base_dir.join("docs/finding1_chev600m.solid.unchecked"), doc.to_json()).unwrap();
        }
    } else {
        // TRIAL: reopen every saved document from later30/, check byte-for-byte re-save, and build!
        let manifest = std::fs::read_to_string(later_dir.join("manifest.tsv")).unwrap();
        for line in manifest.lines() {
            let mut parts = line.split('\t');
            let name = parts.next().unwrap();
            let sh: u64 = parts.next().unwrap().parse().unwrap();
            let root: u64 = parts.next().unwrap().parse().unwrap();
            let path = later_dir.join(format!("{name}.solid.unchecked"));
            let orig = std::fs::read_to_string(&path).unwrap();
            let reopened = Document::from_json(&orig).unwrap();
            let resaved = reopened.save_snapshot().into_document().to_json();
            let byte_eq = orig == resaved;
            writeln!(out, "later30_bytes\t{name}\t-\tbyte_eq={byte_eq}").unwrap();
            for (rname, mut eng) in [
                ("mesh_only", MeshEngine::mesh_only()),
                ("for_command", MeshEngine::for_command()),
                ("new", MeshEngine::new()),
            ] {
                let sh_str = match eng.build(&reopened.tagged_solid_of(sh).unwrap()) {
                    Ok(m) => summarize_mesh(&m),
                    Err(e) => format!("ERR\tmsg={}", e.message),
                };
                let rt_str = match eng.build(&reopened.tagged_solid_of(root).unwrap()) {
                    Ok(m) => summarize_mesh(&m),
                    Err(e) => format!("ERR\tmsg={}", e.message),
                };
                writeln!(out, "later30_sh\t{name}\t{rname}\t{sh_str}").unwrap();
                writeln!(out, "later30_rt\t{name}\t{rname}\t{rt_str}").unwrap();
            }
        }
    }

    // =========================================================================
    // PART 2: 4 MORE EXACT SHELLS (to reach 20 confirmed exact=true Shells!)
    //         + MIRROR KNOWN_PLANAR CHECK
    // =========================================================================
    {
        let more_exact: Vec<(&str, Solid)> = vec![
            ("ex21_box_t5_open1", Solid::Shell { solid: Box::new(Solid::Box { size: [50., 40., 30.] }), thickness: 5., open: vec![box_face([50., 40., 30.], 0)] }),
            ("ex22_extrude_tri", Solid::Shell { solid: Box::new(Solid::Extrude { profile: poly_profile(&[[-20., -15.], [20., -15.], [0., 20.]]), plane: Plane::Xy, height: 25., both: true }), thickness: 2., open: vec![FacePick { point: [0., 0., 12.5], normal: [0., 0., 1.] }] }),
            ("ex23_box_union_L", Solid::Shell { solid: Box::new(Solid::Boolean { mode: solid_engine::BoolMode::Union, a: Box::new(Solid::Box { size: [30., 20., 20.] }), tools: vec![Solid::Placed { solid: Box::new(Solid::Box { size: [20., 30., 20.] }), position: [10., 10., 0.], rotation: [0.; 3] }] }), thickness: 2., open: vec![FacePick { point: [0., 0., 10.], normal: [0., 0., 1.] }] }),
            ("ex24_revolve_cyl", Solid::Shell { solid: Box::new(Solid::Revolve { profile: Profile { outlines: vec![Outline::Rect { center: [10., 0.], size: [8., 20.] }] }, plane: Plane::Xy, angle: 360. }), thickness: 1.5, open: vec![FacePick { point: [10., 10., 0.], normal: [0., 1., 0.] }] }),
            // Bonus: Mirror of a Box + 4 top chamfers! Does Mirror bypass known_planar?
            ("mirror_chamfer4", Solid::Shell {
                solid: Box::new(Solid::Mirror {
                    solid: Box::new(Solid::Chamfer {
                        solid: Box::new(Solid::Box { size: [80., 60., 40.] }),
                        size: 1.0,
                        edges: vec![[40., 30., 0.], [0., 30., -20.], [-40., 30., 0.], [0., 30., 20.]],
                    }),
                    plane: Plane3::Yz,
                    offset: 0.,
                    keep: false,
                }),
                thickness: 1.0,
                open: vec![FacePick { point: [0., -30., 0.], normal: [0., -1., 0.] }],
            }),
        ];
        for (name, solid) in &more_exact {
            for (rname, mut eng) in [
                ("mesh_only", MeshEngine::mesh_only()),
                ("for_command", MeshEngine::for_command()),
                ("new", MeshEngine::new()),
            ] {
                let s = match eng.build(solid) {
                    Ok(m) => summarize_mesh(&m),
                    Err(e) => format!("ERR\tmsg={}", e.message),
                };
                writeln!(out, "more_exact\t{name}\t{rname}\t{s}").unwrap();
            }
        }
    }

    // =========================================================================
    // PART 3: ALL 109 TRACKED .SOLID PARTS WITH A SHELL
    // =========================================================================
    {
        let root_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let list = std::fs::read_to_string(base_dir.join("tracked_shell_solid.txt")).unwrap();
        for rel in list.lines().filter(|l| !l.trim().is_empty()) {
            let full = root_dir.join(rel);
            let txt = std::fs::read_to_string(&full).unwrap();
            let doc = match Document::from_json(&txt) {
                Ok(d) => d,
                Err(e) => {
                    writeln!(out, "tracked\t{rel}\tparse\tERR\tmsg={e}").unwrap();
                    continue;
                }
            };
            let shell_ids: Vec<_> = doc
                .items()
                .iter()
                .filter(|i| matches!(i.kind, Kind::Shell { .. }))
                .map(|i| (i.id, i.name.clone(), i.suppressed))
                .collect();
            for (sid, sname, sup) in shell_ids {
                let Some(solid) = doc.tagged_solid_of(sid) else {
                    writeln!(out, "tracked\t{rel}#{sid}({sname},sup={sup})\trecipe\tERR\tmsg=None").unwrap();
                    continue;
                };
                for (rname, mut eng) in [
                    ("mesh_only", MeshEngine::mesh_only()),
                    ("for_command", MeshEngine::for_command()),
                    ("new", MeshEngine::new()),
                ] {
                    let s = match eng.build(&solid) {
                        Ok(m) => summarize_mesh(&m),
                        Err(e) => format!("ERR\tmsg={}", e.message.replace('\t', " ").replace('\n', " ")),
                    };
                    writeln!(out, "tracked\t{rel}#{sid}({sname},sup={sup})\t{rname}\t{s}").unwrap();
                }
            }
        }
    }
}
