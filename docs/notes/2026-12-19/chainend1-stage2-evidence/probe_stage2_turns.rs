use solid_engine::{
    import_step, BoolMode, Engine, FacePick, HoleShape, Mesh, MeshEngine, Outline, PatternStep,
    Plane, Plane3, Profile, ProfileSection, Segment, SketchFrame, Solid, SweepPath, P3,
};
use std::f64::consts::PI;
use std::fs::{self, File};
use std::io::{BufWriter, Write};

fn sub(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: P3, b: P3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: P3) -> f64 { dot(a, a).sqrt() }
fn dist2_seg(p: P3, a: P3, b: P3) -> f64 {
    let ab = sub(b, a);
    let ap = sub(p, a);
    let ab2 = dot(ab, ab);
    let k = if ab2 > 0. { (dot(ap, ab) / ab2).clamp(0., 1.) } else { 0. };
    let d = sub(ap, [ab[0] * k, ab[1] * k, ab[2] * k]);
    dot(d, d)
}

fn placed(solid: Solid, position: P3, rotation: P3) -> Solid {
    Solid::Placed { solid: Box::new(solid), position, rotation }
}

fn diff(a: Solid, tool: Solid) -> Solid {
    Solid::Boolean { mode: BoolMode::Difference, a: Box::new(a), tools: vec![tool] }
}

fn union(a: Solid, tool: Solid) -> Solid {
    Solid::Boolean { mode: BoolMode::Union, a: Box::new(a), tools: vec![tool] }
}

fn box_at(size: P3, pos: P3) -> Solid {
    placed(Solid::Box { size }, pos, [0.; 3])
}

struct TurnStats {
    found: bool,
    chain_id: usize,
    closed: bool,
    segs: usize,
    len: f64,
    pick_d: f64,
    raw_max: f64,
    thin_1e3_max: f64,
    thin_rel_max: f64,
    median: f64,
}

fn measure_turns_on_segs(segs: &[[P3; 2]], closed: bool, min_len: f64) -> (f64, f64) {
    let dirs: Vec<P3> = segs
        .iter()
        .filter_map(|s| {
            let v = sub(s[1], s[0]);
            let l = norm(v);
            (l >= min_len).then_some([v[0] / l, v[1] / l, v[2] / l])
        })
        .collect();
    if dirs.len() <= 1 {
        return (0., 0.);
    }
    let limit = if closed { dirs.len() } else { dirs.len() - 1 };
    let mut turns = Vec::with_capacity(limit);
    for i in 0..limit {
        let j = (i + 1) % dirs.len();
        let ang = dot(dirs[i], dirs[j]).clamp(-1., 1.).acos().to_degrees();
        turns.push(ang);
    }
    turns.sort_by(f64::total_cmp);
    let max_t = *turns.last().unwrap_or(&0.);
    let med = turns[turns.len() / 2];
    (max_t, med)
}

/// Find the chain nearest `pick` (or if `pick` is None, the curved chain with the largest segment count).
fn inspect_target_chain(mesh: &Mesh, pick: Option<P3>) -> TurnStats {
    if mesh.edges.is_empty() || mesh.edge_info.is_empty() {
        return TurnStats { found: false, chain_id: 0, closed: false, segs: 0, len: 0., pick_d: f64::INFINITY, raw_max: 0., thin_1e3_max: 0., thin_rel_max: 0., median: 0. };
    }
    let (best_id, pick_d) = if let Some(p) = pick {
        let mut bid = 0u32;
        let mut bd2 = f64::INFINITY;
        for (seg, &id) in mesh.edges.iter().zip(&mesh.edge_of) {
            let d2 = dist2_seg(p, seg[0].map(f64::from), seg[1].map(f64::from));
            if d2 < bd2 {
                bd2 = d2;
                bid = id;
            }
        }
        (bid as usize, bd2.sqrt())
    } else {
        // Pick the chain with the most segments (the curved intersection / imported curve)
        let mut counts = vec![0usize; mesh.edge_info.len()];
        for &id in &mesh.edge_of {
            counts[id as usize] += 1;
        }
        let (bid, _) = counts.iter().enumerate().max_by_key(|(_, &c)| c).unwrap();
        (bid, 0.)
    };
    let segs: Vec<[P3; 2]> = mesh
        .edges
        .iter()
        .zip(&mesh.edge_of)
        .filter(|(_, &id)| id as usize == best_id)
        .map(|(s, _)| [s[0].map(f64::from), s[1].map(f64::from)])
        .collect();
    let info = &mesh.edge_info[best_id];
    let (raw_max, med) = measure_turns_on_segs(&segs, info.closed, 1e-9);
    let (thin_1e3_max, _) = measure_turns_on_segs(&segs, info.closed, 1e-3);
    let (thin_rel_max, _) = measure_turns_on_segs(&segs, info.closed, (1e-4 * info.length).max(1e-9));
    TurnStats {
        found: true,
        chain_id: best_id,
        closed: info.closed,
        segs: segs.len(),
        len: info.length,
        pick_d,
        raw_max,
        thin_1e3_max,
        thin_rel_max,
        median: med,
    }
}

fn record(
    w: &mut BufWriter<File>,
    eng: &mut MeshEngine,
    maker: &str,
    rule: &str,
    size_dep: &str,
    kind: &str, // "closed" or "open"
    r: f64,
    solid: &Solid,
    pick: Option<P3>,
) {
    match eng.build(solid) {
        Ok(mesh) => {
            let st = inspect_target_chain(&mesh, pick);
            writeln!(
                w,
                "{maker}\t{rule}\t{size_dep}\t{kind}\t{r}\tok\t{}\t{}\t{:.6}\t{:.6}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t",
                st.closed, st.segs, st.len, st.pick_d, st.raw_max, st.thin_1e3_max, st.thin_rel_max, st.median
            ).unwrap();
        }
        Err(e) => {
            let msg = e.message.replace(['\t', '\n', '\r'], " ");
            writeln!(
                w,
                "{maker}\t{rule}\t{size_dep}\t{kind}\t{r}\tERR\t-\t0\t-\t-\t-\t-\t-\t-\t{msg}"
            ).unwrap();
        }
    }
}

fn main() {
    let out_path = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/stage2_turns.tsv";
    let mut w = BufWriter::new(File::create(out_path).unwrap());
    writeln!(
        w,
        "maker\trule_file_line\tsize_dependent\tkind\tradius_mm\tstatus\tchain_closed\tsegs\tchain_len\tpick_d\traw_max_deg\tthin_1e3_max_deg\tthin_rel_max_deg\tmedian_deg\tnote"
    ).unwrap();

    let mut eng = MeshEngine::mesh_only();
    let radii = [0.1_f64, 1.0, 10.0, 100.0, 1000.0];

    for &r in &radii {
        let h = 2.0 * r;

        // 1. Sketch circle extruded (closed & cut open)
        {
            let prof = Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: r }] };
            let ext = Solid::Extrude { profile: prof, plane: Plane::Xy, height: h, both: false };
            record(&mut w, &mut eng, "sketch_circle_extrude", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "closed", r, &ext, Some([r, 0., h]));
            let cut = diff(ext, box_at([4. * r, 4. * r, 4. * r], [-2. * r, 0., r]));
            record(&mut w, &mut eng, "sketch_circle_extrude", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "open", r, &cut, Some([r, 0., h]));
        }

        // 2. Sketch circle cut (hole in box, closed & cut open)
        {
            let bx = box_at([4. * r, 4. * r, h], [0., 0., h * 0.5]);
            let prof = Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: r }] };
            let cyl = placed(Solid::Extrude { profile: prof, plane: Plane::Xy, height: 2. * h, both: false }, [0., 0., -0.5 * h], [0.; 3]);
            let bore = diff(bx, cyl);
            record(&mut w, &mut eng, "sketch_circle_cut", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "closed", r, &bore, Some([r, 0., h]));
            let bore_open = diff(bore, box_at([6. * r, 6. * r, 4. * r], [-3. * r, 0., r]));
            record(&mut w, &mut eng, "sketch_circle_cut", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "open", r, &bore_open, Some([r, 0., h]));
        }

        // 3. Sketch arc extruded & cut (D-shape semicircle arc)
        {
            let d_prof = Profile {
                outlines: vec![Outline::Path {
                    start: [0., -r],
                    segments: vec![
                        Segment::Arc { through: [r, 0.], to: [0., r] },
                        Segment::Line { to: [0., -r] },
                    ],
                }],
            };
            let ext = Solid::Extrude { profile: d_prof.clone(), plane: Plane::Xy, height: h, both: false };
            record(&mut w, &mut eng, "sketch_arc_extrude", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "open", r, &ext, Some([r, 0., h]));
            let bx = box_at([4. * r, 4. * r, h], [0., 0., h * 0.5]);
            let cut_tool = placed(Solid::Extrude { profile: d_prof, plane: Plane::Xy, height: 2. * h, both: false }, [0., 0., -0.5 * h], [0.; 3]);
            let cut = diff(bx, cut_tool);
            record(&mut w, &mut eng, "sketch_arc_cut", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "open", r, &cut, Some([r, 0., h]));
        }

        // 4. Sketch slot end extruded & cut (closed tangent stadium, and cut open)
        {
            let slot_prof = Profile {
                outlines: vec![Outline::Path {
                    start: [-r, -r],
                    segments: vec![
                        Segment::Line { to: [r, -r] },
                        Segment::Arc { through: [2. * r, 0.], to: [r, r] },
                        Segment::Line { to: [-r, r] },
                        Segment::Arc { through: [-2. * r, 0.], to: [-r, -r] },
                    ],
                }],
            };
            let ext = Solid::Extrude { profile: slot_prof.clone(), plane: Plane::Xy, height: h, both: false };
            record(&mut w, &mut eng, "sketch_slot_extrude", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "closed", r, &ext, Some([2. * r, 0., h]));
            let ext_open = diff(ext, box_at([6. * r, 6. * r, 4. * r], [-3. * r, 0., r]));
            record(&mut w, &mut eng, "sketch_slot_extrude", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "open", r, &ext_open, Some([2. * r, 0., h]));
            let bx = box_at([8. * r, 6. * r, h], [0., 0., h * 0.5]);
            let tool = placed(Solid::Extrude { profile: slot_prof, plane: Plane::Xy, height: 2. * h, both: false }, [0., 0., -0.5 * h], [0.; 3]);
            let cut = diff(bx, tool);
            record(&mut w, &mut eng, "sketch_slot_cut", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "closed", r, &cut, Some([2. * r, 0., h]));
            let cut_open = diff(cut, box_at([8. * r, 8. * r, 4. * r], [-4. * r, 0., r]));
            record(&mut w, &mut eng, "sketch_slot_cut", "sketch.rs:120 min_segments=72 (Tolerance)", "yes_above_chord", "open", r, &cut_open, Some([2. * r, 0., h]));
        }

        // 5. Revolve around axis (360 closed & 180 open) and along profile's arc
        {
            let rect = Profile {
                outlines: vec![Outline::Rect { center: [1.5 * r, 0.5 * r], size: [r, r] }],
            };
            let rev360 = Solid::Revolve { profile: rect.clone(), plane: Plane::Xy, angle: 360. };
            record(&mut w, &mut eng, "revolve_axis", "mesh_engine.rs:774 Op::Revolve (tol min_segments=72)", "yes_above_chord", "closed", r, &rev360, Some([r, r, 0.]));
            let rev180 = Solid::Revolve { profile: rect, plane: Plane::Xy, angle: 180. };
            record(&mut w, &mut eng, "revolve_axis", "mesh_engine.rs:774 Op::Revolve (tol min_segments=72)", "yes_above_chord", "open", r, &rev180, None);
            // Profile with semicircle arc revolved 180 deg -> exposes profile's arc on z=0 end cap
            let d_prof = Profile {
                outlines: vec![Outline::Path {
                    start: [2. * r, -r],
                    segments: vec![
                        Segment::Arc { through: [3. * r, 0.], to: [2. * r, r] },
                        Segment::Line { to: [2. * r, -r] },
                    ],
                }],
            };
            let rev_arc = Solid::Revolve { profile: d_prof, plane: Plane::Xy, angle: 180. };
            record(&mut w, &mut eng, "revolve_profile_arc", "sketch.rs:120 + Op::Revolve", "yes_above_chord", "open", r, &rev_arc, Some([3. * r, 0., 0.]));
        }

        // 6. Sweep along an arc (open 90 deg and closed 360 deg circle) and S-curve (2 tangent arcs)
        {
            let sq = Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [0.4 * r, 0.4 * r] }] };
            let prof_sec = ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [r, 0., 0.], rotation: [0.; 3] },
                profile: sq.clone(),
            };
            let path_open = SweepPath {
                frame: SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] },
                start: [r, 0.],
                segments: vec![Segment::Arc { through: [r * (PI / 4.).cos(), r * (PI / 4.).sin()], to: [0., r] }],
                closed: false,
            };
            let sw_open = Solid::Sweep { profile: Box::new(prof_sec.clone()), path: Box::new(path_open) };
            let outer_r = 1.2 * r;
            record(&mut w, &mut eng, "sweep_arc", "sketch.rs:453 tolerance().segments(r,sweep)", "yes_above_chord", "open", r, &sw_open, Some([outer_r * (PI / 4.).cos(), outer_r * (PI / 4.).sin(), 0.2 * r]));

            let path_closed = SweepPath {
                frame: SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] },
                start: [r, 0.],
                segments: vec![
                    Segment::Arc { through: [0., r], to: [-r, 0.] },
                    Segment::Arc { through: [0., -r], to: [r, 0.] },
                ],
                closed: true,
            };
            let sw_closed = Solid::Sweep { profile: Box::new(prof_sec.clone()), path: Box::new(path_closed) };
            record(&mut w, &mut eng, "sweep_arc", "sketch.rs:453 tolerance().segments(r,sweep)", "yes_above_chord", "closed", r, &sw_closed, Some([outer_r, 0., 0.2 * r]));

            // Tangent S-curve (closest Sweep non-circular smooth curve)
            let path_s = SweepPath {
                frame: SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] },
                start: [r, 0.],
                segments: vec![
                    Segment::Arc { through: [r * (PI / 4.).cos(), r * (PI / 4.).sin()], to: [0., r] },
                    Segment::Arc { through: [-r * (PI / 4.).cos(), r * (2. - (PI / 4.).sin())], to: [-r, 2. * r] },
                ],
                closed: false,
            };
            let sw_s = Solid::Sweep { profile: Box::new(prof_sec), path: Box::new(path_s) };
            record(&mut w, &mut eng, "sweep_s_curve", "sketch.rs:453 tolerance().segments(r,sweep)", "yes_above_chord", "open", r, &sw_s, Some([outer_r * (PI / 4.).cos(), outer_r * (PI / 4.).sin(), 0.2 * r]));
        }

        // 7. Loft between circles (closed & cut open)
        {
            let s0 = ProfileSection {
                frame: SketchFrame { plane: Plane::Xy, position: [0., 0., 0.], rotation: [0.; 3] },
                profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: r }] },
            };
            let s1 = ProfileSection {
                frame: SketchFrame { plane: Plane::Xy, position: [0., 0., h], rotation: [0.; 3] },
                profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: 0.6 * r }] },
            };
            let lf = Solid::Loft { sections: vec![s0, s1] };
            record(&mut w, &mut eng, "loft_circles", "sections.rs + sketch.rs:120 min_segments=72", "yes_above_chord", "closed", r, &lf, Some([r, 0., 0.]));
            let lf_open = diff(lf, box_at([4. * r, 4. * r, 4. * r], [-2. * r, 0., r]));
            record(&mut w, &mut eng, "loft_circles", "sections.rs + sketch.rs:120 min_segments=72", "yes_above_chord", "open", r, &lf_open, Some([r, 0., 0.]));
        }

        // 8. Hole's rim and Countersink (closed & cut open)
        {
            let bx = box_at([6. * r, 6. * r, 4. * r], [0., 0., 0.]);
            let hole = Solid::Hole {
                solid: Box::new(bx.clone()),
                shape: HoleShape::Straight,
                diameter: 2. * r,
                depth: Some(2. * r),
                at: FacePick { point: [0., 0., 2. * r], normal: [0., 0., 1.] },
            };
            record(&mut w, &mut eng, "hole_rim", "mesh_engine.rs:23,863 ROUND_SEGMENTS=72", "no_fixed_72", "closed", r, &hole, Some([r, 0., 2. * r]));
            let hole_open = diff(hole, box_at([8. * r, 8. * r, 6. * r], [-4. * r, 0., 0.]));
            record(&mut w, &mut eng, "hole_rim", "mesh_engine.rs:23,863 ROUND_SEGMENTS=72", "no_fixed_72", "open", r, &hole_open, Some([r, 0., 2. * r]));

            let csk = Solid::Hole {
                solid: Box::new(bx),
                shape: HoleShape::Countersink { diameter: 3. * r, angle: 90. },
                diameter: 2. * r,
                depth: Some(2. * r),
                at: FacePick { point: [0., 0., 2. * r], normal: [0., 0., 1.] },
            };
            record(&mut w, &mut eng, "hole_countersink", "mesh_engine.rs:23,863 ROUND_SEGMENTS=72", "no_fixed_72", "closed", r, &csk, Some([1.5 * r, 0., 2. * r]));
            let csk_open = diff(csk, box_at([8. * r, 8. * r, 6. * r], [-4. * r, 0., 0.]));
            record(&mut w, &mut eng, "hole_countersink", "mesh_engine.rs:23,863 ROUND_SEGMENTS=72", "no_fixed_72", "open", r, &csk_open, Some([1.5 * r, 0., 2. * r]));
        }

        // 9. Draft on a round (closed & cut open)
        {
            let prof = Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: r }] };
            let dr = Solid::DraftedExtrude { profile: prof, plane: Plane::Xy, height: h, both: false, draft: 10. };
            record(&mut w, &mut eng, "draft_round", "mesh_engine.rs:753 Op::Extrude draft (tol min=72)", "yes_above_chord", "closed", r, &dr, Some([r, 0., 0.]));
            let dr_open = diff(dr, box_at([6. * r, 6. * r, 4. * r], [-3. * r, 0., r]));
            record(&mut w, &mut eng, "draft_round", "mesh_engine.rs:753 Op::Extrude draft (tol min=72)", "yes_above_chord", "open", r, &dr_open, Some([r, 0., 0.]));
        }

        // 10. Shell's inside rounds (Cylinder shelled open top, closed & cut open)
        {
            let cyl = Solid::Cylinder { radius: r, top_radius: r, height: 3. * r };
            let wall = (0.2 * r).max(0.05);
            let sh = Solid::Shell {
                solid: Box::new(cyl),
                thickness: wall,
                open: vec![FacePick { point: [0., 1.5 * r, 0.], normal: [0., 1., 0.] }],
            };
            record(&mut w, &mut eng, "shell_inside_cyl", "mesh_engine.rs:23,726 ROUND_SEGMENTS=72 + shell.rs", "no_fixed_72", "closed", r, &sh, Some([r - wall, 1.5 * r, 0.]));
            let sh_open = diff(sh, box_at([4. * r, 6. * r, 4. * r], [-2. * r, 0., 0.]));
            record(&mut w, &mut eng, "shell_inside_cyl", "mesh_engine.rs:23,726 ROUND_SEGMENTS=72 + shell.rs", "no_fixed_72", "open", r, &sh_open, Some([r - wall, 1.5 * r, 0.]));
        }

        // 11. Fillet's arc (box vertical edge filleted R -> 90 deg arc on flat top; cylinder rim filleted 0.25R -> closed)
        {
            let bx = box_at([6. * r, 6. * r, 4. * r], [0., 0., 0.]);
            let fil = Solid::Fillet { solid: Box::new(bx), radius: r, edges: vec![[3. * r, 3. * r, 0.]] };
            let arc_pt = [2. * r + r * (PI / 4.).cos(), 2. * r + r * (PI / 4.).sin(), 2. * r];
            record(&mut w, &mut eng, "fillet_arc_on_flat", "finish.rs:610 tol.segments(r,sweep).max(4)", "yes_above_chord", "open", r, &fil, Some(arc_pt));
            // Also fillet of radius r on an obtuse 120 deg corner? No, 90 deg is standard; also check closed cylinder rim fillet (r = 0.25*r_cyl -> radius r on cyl of radius 4r)
            let cyl4 = Solid::Cylinder { radius: 4. * r, top_radius: 4. * r, height: 6. * r };
            let cfil = Solid::Fillet { solid: Box::new(cyl4), radius: r, edges: vec![[4. * r, 3. * r, 0.]] };
            record(&mut w, &mut eng, "fillet_closed_rim", "finish.rs:552 cad::edge_tool (tol min=72)", "yes_above_chord", "closed", r, &cfil, None);
            // Cut filleted cylinder open by x < 0 -> exposes fillet's 90-deg transverse arc on x = 0 plane!
            let cfil_open = diff(cfil, box_at([12. * r, 12. * r, 12. * r], [-6. * r, 0., 0.]));
            let t_arc_pt = [0., 2. * r + r * (PI / 4.).sin(), 3. * r + r * (PI / 4.).cos()];
            record(&mut w, &mut eng, "fillet_curved_transverse", "finish.rs:552 cad::edge_tool (tol min=72)", "yes_above_chord", "open", r, &cfil_open, Some(t_arc_pt));
        }

        // 12. Mirror and Pattern of a cut-open cylinder (open arc)
        {
            let cyl = Solid::Cylinder { radius: r, top_radius: r, height: 2. * r };
            let half = diff(cyl, box_at([4. * r, 4. * r, 4. * r], [-2. * r, 0., 0.]));
            let mir = Solid::Mirror { solid: Box::new(half.clone()), plane: Plane3::Yz, offset: 2. * r, keep: true };
            record(&mut w, &mut eng, "mirror_open_arc", "mesh_engine.rs:726 ROUND_SEGMENTS=72", "no_fixed_72", "open", r, &mir, Some([3. * r, r, 0.]));
            let pat = Solid::Pattern { solid: Box::new(half), step: PatternStep::Linear([3. * r, 0., 0.]), count: 2 };
            record(&mut w, &mut eng, "pattern_open_arc", "mesh_engine.rs:726 ROUND_SEGMENTS=72", "no_fixed_72", "open", r, &pat, Some([4. * r, r, 0.]));
        }

        // 13. Boolean: Cylinder with Cylinder (crossing T-pipe: R along Y union 0.7R along X; closed & cut open)
        {
            let c1 = Solid::Cylinder { radius: r, top_radius: r, height: 4. * r };
            let c2 = placed(Solid::Cylinder { radius: 0.7 * r, top_radius: 0.7 * r, height: 4. * r }, [0.; 3], [0., 0., 90.]);
            let cc = union(c1, c2);
            // Intersection curve passes through (sqrt(r^2 - (0.7r)^2), 0, 0.7r) and (r, 0.7r, 0)
            record(&mut w, &mut eng, "bool_cyl_cyl", "mesh_engine.rs:23 ROUND_SEGMENTS=72 x 72", "no_fixed_72", "closed", r, &cc, Some([r, 0.7 * r, 0.]));
            let cc_open = diff(cc, box_at([6. * r, 6. * r, 6. * r], [0., 0., -3. * r]));
            record(&mut w, &mut eng, "bool_cyl_cyl", "mesh_engine.rs:23 ROUND_SEGMENTS=72 x 72", "no_fixed_72", "open", r, &cc_open, Some([r * (1.0_f64 - 0.7 * 0.7 / 2.).sqrt(), 0.7 * r * 0.7071, 0.7 * r * 0.7071]));
        }

        // 14. Boolean: Sphere cut off-centre & meridian plane (closed circle & open arc!)
        {
            let sph = Solid::Sphere { radius: r };
            let sph_c = diff(sph.clone(), box_at([4. * r, 4. * r, 4. * r], [2.3 * r, 0., 0.]));
            let rc = (r * r - (0.3 * r) * (0.3 * r)).sqrt();
            record(&mut w, &mut eng, "bool_sphere_offcenter_x", "mesh_engine.rs:23,25,730 ROUND=72 rings=36", "no_fixed_72x36", "closed", r, &sph_c, Some([0.3 * r, rc, 0.]));
            let sph_open = diff(sph_c, box_at([4. * r, 4. * r, 4. * r], [0., 0., -2. * r]));
            record(&mut w, &mut eng, "bool_sphere_offcenter_x", "mesh_engine.rs:23,25,730 ROUND=72 rings=36", "no_fixed_72x36", "open", r, &sph_open, Some([0.3 * r, 0., rc]));
            // Meridian plane z = 0 passes through both poles -> exposes 36-ring meridian!
            let sph_m = diff(sph, box_at([4. * r, 4. * r, 4. * r], [0., 0., -2. * r]));
            record(&mut w, &mut eng, "bool_sphere_meridian", "mesh_engine.rs:25,730 CROSS_SEGMENTS=36 rings", "no_fixed_36", "closed", r, &sph_m, Some([r, 0., 0.]));
            let sph_m_open = diff(sph_m, box_at([4. * r, 4. * r, 4. * r], [-2. * r, 0., 0.]));
            record(&mut w, &mut eng, "bool_sphere_meridian", "mesh_engine.rs:25,730 CROSS_SEGMENTS=36 rings", "no_fixed_36", "open", r, &sph_m_open, Some([r, 0., 0.]));
        }

        // 15. Boolean: Torus cut by a plane (vertical plane -> 36-seg tube cross-section, closed & open!)
        {
            let tor = Solid::Torus { radius: 2. * r, tube: r };
            // Torus lies in XZ plane (around Y axis). Cut x < 0 -> exposes two 36-seg tube circles on x = 0 at z = +-2r!
            let tor_c = diff(tor, box_at([8. * r, 6. * r, 8. * r], [-4. * r, 0., 0.]));
            record(&mut w, &mut eng, "bool_torus_tube_plane", "mesh_engine.rs:25,738 CROSS_SEGMENTS=36", "no_fixed_36", "closed", r, &tor_c, Some([0., r, 2. * r]));
            // Cut open by y < 0 -> exposes semicircular OPEN arc of the 36-seg tube circle!
            let tor_open = diff(tor_c, box_at([8. * r, 6. * r, 8. * r], [0., -3. * r, 0.]));
            record(&mut w, &mut eng, "bool_torus_tube_plane", "mesh_engine.rs:25,738 CROSS_SEGMENTS=36", "no_fixed_36", "open", r, &tor_open, Some([0., r, 2. * r]));
        }

        // 16. Boolean: Cone cut aslant (30 deg tilted plane -> slanted ellipse, closed & open!)
        {
            let cone = Solid::Cylinder { radius: r, top_radius: 0.2 * r, height: 3. * r };
            // Cut top with 30 deg tilted box passing through y = 0
            let cutter = placed(Solid::Box { size: [6. * r, 6. * r, 6. * r] }, [0., 3. * r, 0.], [0., 0., 30.]);
            let cone_c = diff(cone, cutter);
            // Intersection at x = 0, z = r_mid: cone radius at y=0 is 0.6*r; at (0, 0, 0.6*r) plane y=0 passes through!
            record(&mut w, &mut eng, "bool_cone_aslant", "mesh_engine.rs:23,726 ROUND_SEGMENTS=72", "no_fixed_72", "closed", r, &cone_c, Some([0., 0., 0.6 * r]));
            let cone_open = diff(cone_c, box_at([6. * r, 6. * r, 6. * r], [0., 0., -3. * r]));
            record(&mut w, &mut eng, "bool_cone_aslant", "mesh_engine.rs:23,726 ROUND_SEGMENTS=72", "no_fixed_72", "open", r, &cone_open, Some([0., 0., 0.6 * r]));
        }
    }

    // 17. Imported STEP bodies across radii 0.1, 1, 10, 100, 1000 (cylinder & sphere, closed & cut open) + cone fixture
    if let Ok(cyl_tpl) = fs::read_to_string("crates/engine/tests/step_fixtures/cylinder-seam.step") {
        for &r in &radii {
            let h = 2. * r;
            let text = cyl_tpl
                .replace(",2.);", &format!(",{r});"))
                .replace("(0.,0.,3.)", &format!("(0.,0.,{h})"))
                .replace("(2.,0.,0.)", &format!("({r},0.,0.)"))
                .replace("(2.,0.,3.)", &format!("({r},0.,{h})"));
            if let Ok(mut res) = import_step(&text) {
                if !res.bodies.is_empty() {
                    let imp = Solid::Imported(res.bodies.remove(0).1);
                    record(&mut w, &mut eng, "step_import_cylinder", "exact/recipe.rs:8 CHORD=0.05 (import preview)", "yes_chord_0.05", "closed", r, &imp, Some([r, 0., h]));
                    let imp_open = diff(imp, box_at([4. * r, 4. * r, 4. * r], [-2. * r, 0., r]));
                    record(&mut w, &mut eng, "step_import_cylinder", "exact/recipe.rs:8 CHORD=0.05 (import preview)", "yes_chord_0.05", "open", r, &imp_open, Some([r, 0., h]));
                }
            }
        }
    }
    if let Ok(sph_tpl) = fs::read_to_string("crates/engine/tests/step_fixtures/sphere-seam.step") {
        for &r in &radii {
            let text = sph_tpl
                .replace(",5.);", &format!(",{r});"))
                .replace("(0.,0.,-5.)", &format!("(0.,0.,-{r})"))
                .replace("(0.,0.,5.)", &format!("(0.,0.,{r})"));
            if let Ok(mut res) = import_step(&text) {
                if !res.bodies.is_empty() {
                    let imp = Solid::Imported(res.bodies.remove(0).1);
                    let imp_c = diff(imp, box_at([4. * r, 4. * r, 4. * r], [-2. * r, 0., 0.]));
                    let cut_pt = [0., r * (PI / 4.).cos(), r * (PI / 4.).sin()];
                    record(&mut w, &mut eng, "step_import_sphere_cut", "exact/import.rs:235 + tess.rs:298 CHORD=0.05", "yes_chord_0.05", "closed", r, &imp_c, Some(cut_pt));
                    let imp_open = diff(imp_c, box_at([4. * r, 4. * r, 4. * r], [0., -2. * r, 0.]));
                    record(&mut w, &mut eng, "step_import_sphere_cut", "exact/import.rs:235 + tess.rs:298 CHORD=0.05", "yes_chord_0.05", "open", r, &imp_open, Some(cut_pt));
                }
            }
        }
    }
    if let Ok(text) = fs::read_to_string("crates/engine/tests/step_fixtures/cone-apex.step") {
        if let Ok(mut res) = import_step(&text) {
            if !res.bodies.is_empty() {
                let imp = Solid::Imported(res.bodies.remove(0).1);
                record(&mut w, &mut eng, "step_import_cone", "exact/recipe.rs:8 CHORD=0.05 (import preview)", "yes_chord_0.05", "closed", 2.0, &imp, None);
                let imp_open = diff(imp, box_at([100., 100., 100.], [-50., 0., 0.]));
                record(&mut w, &mut eng, "step_import_cone", "exact/recipe.rs:8 CHORD=0.05 (import preview)", "yes_chord_0.05", "open", 2.0, &imp_open, None);
            }
        }
    }

    w.flush().unwrap();
    eprintln!("Wrote {}", out_path);
}
