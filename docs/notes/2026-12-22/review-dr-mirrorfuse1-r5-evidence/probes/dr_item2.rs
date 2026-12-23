//! Review DR Item 2: independent table of seeds, repeats, gaps, free/plate, readers, copies, states.
//! Uses at most 4 worker threads and MeshEngine::build_within(120s).
use solid_engine::{
    FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, Segment,
    P2, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ItemId, PatternKind, PlaneFace, PlaneSupport, ReferencePlane,
};
use std::{
    f64::consts::PI,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

const CPU: Duration = Duration::from_secs(120);
const THREADS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seed {
    Hex,
    Slot,
    DShape,
    Tube,
}
const SEEDS: [Seed; 4] = [Seed::Hex, Seed::Slot, Seed::DShape, Seed::Tube];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Repeat {
    Circ5,
    Circ7,
    Lin45,
    MirPat,
    PatPat,
}
const REPEATS: [Repeat; 5] = [
    Repeat::Circ5,
    Repeat::Circ7,
    Repeat::Lin45,
    Repeat::MirPat,
    Repeat::PatPat,
];

const GAPS: [f64; 4] = [-0.5, 0.05, 1.0, 3.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reader {
    Radial,
    Centre,
    CentreSide,
    Offset,
    Edges,
    Sketch,
    Plane,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CopySlot {
    Orig,
    Last,
}

#[derive(Clone, Copy)]
struct Job {
    seed: Seed,
    repeat: Repeat,
    gap: f64,
    plate: bool,
    reader: Reader,
    slot: CopySlot,
}

impl Seed {
    fn name(self) -> &'static str {
        match self {
            Self::Hex => "hex",
            Self::Slot => "slot",
            Self::DShape => "dshape",
            Self::Tube => "tube",
        }
    }
    fn readers(self) -> &'static [Reader] {
        match self {
            Self::Hex => &[
                Reader::Centre,
                Reader::CentreSide,
                Reader::Offset,
                Reader::Edges,
                Reader::Sketch,
                Reader::Plane,
            ],
            Self::Slot => &[
                Reader::Radial,
                Reader::Centre,
                Reader::CentreSide,
                Reader::Offset,
                Reader::Sketch,
                Reader::Plane,
            ],
            Self::DShape => &[
                Reader::Radial,
                Reader::Centre,
                Reader::CentreSide,
                Reader::Offset,
                Reader::Sketch,
                Reader::Plane,
            ],
            Self::Tube => &[Reader::Radial, Reader::Offset, Reader::Sketch, Reader::Plane],
        }
    }
    /// Sample points on the seed's 2D boundary in seed-local coordinates for exact support calculations.
    fn boundary_samples(self) -> Vec<P2> {
        let mut pts = Vec::new();
        match self {
            Self::Hex => {
                for k in 0..6 {
                    let a = (k as f64) * PI / 3.;
                    pts.push([5. * a.cos(), 5. * a.sin()]);
                }
            }
            Self::Slot => {
                for k in 0..=64 {
                    let a = -PI / 2. + (k as f64) * PI / 64.;
                    pts.push([3. + 3. * a.cos(), 3. * a.sin()]);
                    pts.push([-3. - 3. * a.cos(), 3. * a.sin()]);
                }
            }
            Self::DShape => {
                let a0 = (4.0_f64).atan2(3.0);
                let span = 2. * PI - 2. * a0;
                for k in 0..=128 {
                    let a = a0 + (k as f64) * span / 128.;
                    pts.push([5. * a.cos(), 5. * a.sin()]);
                }
            }
            Self::Tube => {
                for k in 0..128 {
                    let a = (k as f64) * 2. * PI / 128.;
                    pts.push([5. * a.cos(), 5. * a.sin()]);
                }
            }
        }
        pts
    }
    fn add_to_sketch(self, d: &mut Document, s: ItemId) {
        match self {
            Self::Hex => {
                let v = |k: usize| {
                    let a = (k as f64) * PI / 3.;
                    [5. * a.cos(), 5. * a.sin()]
                };
                let segs: Vec<_> = (1..6).map(|k| Segment::Line { to: v(k) }).collect();
                d.try_sketch_add(s, Outline::Path { start: v(0), segments: segs }).unwrap();
            }
            Self::Slot => {
                let segs = vec![
                    Segment::Line { to: [3., -3.] },
                    Segment::Arc { through: [6., 0.], to: [3., 3.] },
                    Segment::Line { to: [-3., 3.] },
                    Segment::Arc { through: [-6., 0.], to: [-3., -3.] },
                ];
                d.try_sketch_add(s, Outline::Path { start: [-3., -3.], segments: segs }).unwrap();
            }
            Self::DShape => {
                let segs = vec![
                    Segment::Line { to: [3., 4.] },
                    Segment::Arc { through: [-5., 0.], to: [3., -4.] },
                ];
                d.try_sketch_add(s, Outline::Path { start: [3., -4.], segments: segs }).unwrap();
            }
            Self::Tube => {
                d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
                d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 2.5 }).unwrap();
            }
        }
    }
    /// Cap bounding-box midpoint in seed-local 2D.
    fn cap_mid(self) -> P2 {
        match self {
            Self::Hex | Self::Slot | Self::Tube => [0., 0.],
            Self::DShape => [-1., 0.],
        }
    }
    /// Support half-span along unit direction `(ux, uy)` in seed-local 2D: `[min, max]`.
    fn span_along(self, ux: f64, uy: f64) -> [f64; 2] {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for p in self.boundary_samples() {
            let v = p[0] * ux + p[1] * uy;
            lo = lo.min(v);
            hi = hi.max(v);
        }
        [lo, hi]
    }
}

impl Repeat {
    fn name(self) -> &'static str {
        match self {
            Self::Circ5 => "circ5",
            Self::Circ7 => "circ7",
            Self::Lin45 => "lin45",
            Self::MirPat => "mirpat",
            Self::PatPat => "patpat",
        }
    }
}

impl Reader {
    fn name(self) -> &'static str {
        match self {
            Self::Radial => "radial",
            Self::Centre => "centre",
            Self::CentreSide => "centreside",
            Self::Offset => "offset",
            Self::Edges => "edges",
            Self::Sketch => "sketch",
            Self::Plane => "plane",
        }
    }
}

/// Exact radial drill volume and radial distance of removed material centroid from cylinder axis.
fn radial_drill_hand(cyl_r: f64, hole_d: f64, depth: f64) -> (f64, f64) {
    let r = hole_d / 2.;
    let n = 400usize;
    let mut vol = 0.0;
    let mut mom = 0.0;
    let dy = 2. * r / (n as f64);
    for i in 0..n {
        let y = -r + (i as f64 + 0.5) * dy;
        let chord_z = 2. * (r * r - y * y).max(0.).sqrt();
        let x_out = (cyl_r * cyl_r - y * y).max(0.).sqrt();
        let x_in = cyl_r - depth;
        let len = (x_out - x_in).max(0.);
        let dv = chord_z * len * dy;
        vol += dv;
        mom += dv * 0.5 * (x_out + x_in);
    }
    (vol, mom / vol)
}

/// Compute the touching parameter for (seed, repeat):
/// - Circ5/Circ7: radius R of seed origin from Z such that adjacent copies touch along the symmetry bisector.
/// - Lin45: spacing along X (when sketch is rotated +45 deg) such that adjacent copies touch.
/// - MirPat: Y spacing of outer Linear Pattern (with inner Mirror keeping copies 4 mm apart in X).
/// - PatPat: Y spacing of outer Linear Pattern (with inner X Pattern keeping copies 4 mm apart in X).
fn touch_param(seed: Seed, rep: Repeat) -> f64 {
    match rep {
        Repeat::Circ5 | Repeat::Circ7 => {
            let n = if rep == Repeat::Circ5 { 5. } else { 7. };
            let half = PI / n;
            // For a seed at (R, 0), signed distance of (R + x, y) to the bisector at +half
            // (normal (-sin(half), cos(half)) pointing toward copy 1):
            // copy 0's max projection toward the bisector is max_{p in seed} (-p.x*sin(h) + p.y*cos(h)).
            // Touch when R*sin(half) = max_proj!
            let [_, hi] = seed.span_along(-half.sin(), half.cos());
            // Also check -half bisector for asymmetric shapes (DShape is symmetric in Y, so both agree).
            let [_, hi2] = seed.span_along(-half.sin(), -half.cos());
            hi.max(hi2) / half.sin()
        }
        Repeat::Lin45 => {
            // Sketch is rotated +45 deg; stepping along +X in world is stepping along (cos(-45), sin(-45)) in seed local.
            let c = std::f64::consts::FRAC_1_SQRT_2;
            let [lo, hi] = seed.span_along(c, -c);
            hi - lo
        }
        Repeat::MirPat | Repeat::PatPat => {
            // Outer pattern steps along +Y in world (same as +Y in seed local).
            let [lo, hi] = seed.span_along(0., 1.);
            hi - lo
        }
    }
}

/// Transform a point `(p, normal)` from seed-local 3D to world 3D for the given `(seed, rep, gap, slot)`.
fn carry_pt(seed: Seed, rep: Repeat, gap: f64, slot: CopySlot, p: P3) -> P3 {
    let t = touch_param(seed, rep);
    match rep {
        Repeat::Circ5 | Repeat::Circ7 => {
            let n = if rep == Repeat::Circ5 { 5 } else { 7 };
            let r = t + gap / (2. * (PI / (n as f64)).sin());
            let q = [p[0] + r, p[1], p[2]];
            let a = match slot {
                CopySlot::Orig => 0.,
                CopySlot::Last => 2. * PI * ((n - 1) as f64) / (n as f64),
            };
            let (s, c) = a.sin_cos();
            [c * q[0] - s * q[1], s * q[0] + c * q[1], q[2]]
        }
        Repeat::Lin45 => {
            let s2 = std::f64::consts::FRAC_1_SQRT_2;
            // Sketch rotated +45 deg around Z
            let q = [s2 * p[0] - s2 * p[1], s2 * p[0] + s2 * p[1], p[2]];
            let shift = match slot {
                CopySlot::Orig => 0.,
                CopySlot::Last => 2. * (t + gap),
            };
            [q[0] + shift, q[1], q[2]]
        }
        Repeat::MirPat => {
            let [_, hi_x] = seed.span_along(1., 0.);
            // Seed placed at x = -(hi_x + 2.0) so mirrored copy is separated by 4 mm in X.
            let x_off = -(hi_x + 2.0);
            let q = [p[0] + x_off, p[1], p[2]];
            match slot {
                CopySlot::Orig => q,
                CopySlot::Last => [-q[0], q[1] + (t + gap), q[2]],
            }
        }
        Repeat::PatPat => {
            let [lo_x, hi_x] = seed.span_along(1., 0.);
            let sp_x = (hi_x - lo_x) + 4.0;
            match slot {
                CopySlot::Orig => p,
                CopySlot::Last => [p[0] + sp_x, p[1] + (t + gap), p[2]],
            }
        }
    }
}

fn carry_vec(rep: Repeat, slot: CopySlot, v: P3) -> P3 {
    match rep {
        Repeat::Circ5 | Repeat::Circ7 => {
            let n = if rep == Repeat::Circ5 { 5 } else { 7 };
            let a = match slot {
                CopySlot::Orig => 0.,
                CopySlot::Last => 2. * PI * ((n - 1) as f64) / (n as f64),
            };
            let (s, c) = a.sin_cos();
            [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
        }
        Repeat::Lin45 => {
            let s2 = std::f64::consts::FRAC_1_SQRT_2;
            [s2 * v[0] - s2 * v[1], s2 * v[0] + s2 * v[1], v[2]]
        }
        Repeat::MirPat => match slot {
            CopySlot::Orig => v,
            CopySlot::Last => [-v[0], v[1], v[2]],
        },
        Repeat::PatPat => v,
    }
}

fn build_exact(eng: &mut MeshEngine, doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let solid = doc.tagged_solid_of(id).ok_or_else(|| format!("no solid for {id}"))?;
    eng.build_within(&solid, CPU).map_err(|e| e.message)
}

fn build_base(seed: Seed, rep: Repeat, gap: f64, plate: bool) -> (Document, ItemId, ItemId, Option<ItemId>) {
    let mut d = Document::new();
    let plate_id = if plate {
        let ps = d.add_sketch(Plane::Xy);
        d.try_sketch_add(ps, Outline::Rect { center: [0.; 2], size: [140.; 2] }).unwrap();
        Some(d.extrude(ps, 4.).unwrap())
    } else {
        None
    };

    let t = touch_param(seed, rep);
    let (sk_pos, sk_rot) = match rep {
        Repeat::Circ5 | Repeat::Circ7 => {
            let n = if rep == Repeat::Circ5 { 5. } else { 7. };
            let r = t + gap / (2. * (PI / n).sin());
            ([r, 0., 0.], [0.; 3])
        }
        Repeat::Lin45 => ([0.; 3], [0., 0., 45.]),
        Repeat::MirPat => {
            let [_, hi_x] = seed.span_along(1., 0.);
            ([-(hi_x + 2.0), 0., 0.], [0.; 3])
        }
        Repeat::PatPat => ([0.; 3], [0.; 3]),
    };

    let s = d.add_sketch_placed(Plane::Xy, sk_pos, sk_rot).unwrap();
    seed.add_to_sketch(&mut d, s);
    let ext = if let Some(p) = plate_id {
        d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0
    } else {
        d.extrude(s, 10.).unwrap()
    };

    let set_not_whole = |d: &mut Document, id: ItemId| {
        if plate && d.item(id).unwrap().kind.whole_body() == Some(true) {
            assert!(d.set_whole_body(id, false));
        }
    };

    let (body, edit_target) = match rep {
        Repeat::Circ5 => {
            let r = d.pattern(ext, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 5 }).unwrap();
            set_not_whole(&mut d, r);
            (r, s) // edit sketch position to change circle radius
        }
        Repeat::Circ7 => {
            let r = d.pattern(ext, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 7 }).unwrap();
            set_not_whole(&mut d, r);
            (r, s)
        }
        Repeat::Lin45 => {
            let r = d.pattern(ext, PatternKind::Linear { axis: Axis::X, spacing: t + gap, count: 3 }).unwrap();
            set_not_whole(&mut d, r);
            (r, r)
        }
        Repeat::MirPat => {
            let m = d.mirror_with_mode(ext, Plane3::Yz, 0., true, !plate).unwrap();
            let r = d.pattern(m, PatternKind::Linear { axis: Axis::Y, spacing: t + gap, count: 2 }).unwrap();
            set_not_whole(&mut d, r);
            (r, r)
        }
        Repeat::PatPat => {
            let [lo_x, hi_x] = seed.span_along(1., 0.);
            let sp_x = (hi_x - lo_x) + 4.0;
            let r1 = d.pattern(ext, PatternKind::Linear { axis: Axis::X, spacing: sp_x, count: 2 }).unwrap();
            set_not_whole(&mut d, r1);
            let r2 = d.pattern(r1, PatternKind::Linear { axis: Axis::Y, spacing: t + gap, count: 2 }).unwrap();
            set_not_whole(&mut d, r2);
            (r2, r2)
        }
    };
    (d, body, edit_target, plate_id)
}

fn apply_gap_edit(d: &mut Document, seed: Seed, rep: Repeat, edit_target: ItemId, new_gap: f64) -> bool {
    let t = touch_param(seed, rep);
    match rep {
        Repeat::Circ5 | Repeat::Circ7 => {
            let n = if rep == Repeat::Circ5 { 5. } else { 7. };
            let r = t + new_gap / (2. * (PI / n).sin());
            d.set_position(edit_target, [r, 0., 0.]);
            true
        }
        Repeat::Lin45 => {
            d.set_pattern(edit_target, PatternKind::Linear { axis: Axis::X, spacing: t + new_gap, count: 3 })
        }
        Repeat::MirPat | Repeat::PatPat => {
            d.set_pattern(edit_target, PatternKind::Linear { axis: Axis::Y, spacing: t + new_gap, count: 2 })
        }
    }
}

/// Returns (feature_id, expected_local_point, expected_dv, is_separate_body)
fn make_reader(
    eng: &mut MeshEngine,
    d: &mut Document,
    body: ItemId,
    job: Job,
) -> Result<(ItemId, P3, f64, bool), String> {
    let m = build_exact(eng, d, body)?;
    if !m.exact {
        return Err("base not exact".into());
    }
    let identity = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let up = [0., 0., 1.];
    let z_side = if job.plate { 7.0 } else { 5.0 };

    match job.reader {
        Reader::Radial => {
            let (cyl_c, cyl_r, out_dir, hole_d, depth) = match job.seed {
                Seed::Tube => ([0., 0.], 5.0, [1., 0., 0.], 1.6, 2.0),
                Seed::DShape => ([0., 0.], 5.0, [-1., 0., 0.], 2.0, 3.0),
                Seed::Slot => ([3., 0.], 3.0, [1., 0., 0.], 1.5, 2.0),
                Seed::Hex => unreachable!(),
            };
            let p_loc = [cyl_c[0] + cyl_r * out_dir[0], cyl_c[1] + cyl_r * out_dir[1], z_side];
            let pw = carry_pt(job.seed, job.repeat, job.gap, job.slot, p_loc);
            let nw = carry_vec(job.repeat, job.slot, out_dir);
            let face = m.face_at(pw, nw).ok_or_else(|| "no radial face".to_string())?;
            let mut pick = m
                .cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point: pw, normal: nw })
                .map_err(|e| e.message)?
                .ok_or_else(|| "cylinder_hole_pick None".to_string())?;
            pick.location.upper = false;
            pick.location.from_end = if job.plate { 3.0 } else { 5.0 };
            let h = d.hole_on_cylinder(body, pick, hole_d).ok_or_else(|| "hole_on_cylinder None".to_string())?;
            assert!(d.set_hole(h, hole_d, Some(depth)));
            let (vol, out) = radial_drill_hand(cyl_r, hole_d, depth);
            let exp_loc = [cyl_c[0] + out * out_dir[0], cyl_c[1] + out * out_dir[1], z_side];
            Ok((h, exp_loc, -vol, false))
        }
        Reader::Centre => {
            let mid = job.seed.cap_mid();
            let pw = carry_pt(job.seed, job.repeat, job.gap, job.slot, [mid[0], mid[1], 10.]);
            let face = m.face_at(pw, up).ok_or_else(|| "no top face".to_string())? as usize;
            let fname = m.face_name(face).ok_or_else(|| "no face_name".to_string())?;
            let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pw, normal: up }).ok_or_else(|| "anchored None".to_string())?;
            let h = d.hole(body, 2., Some(2.), at).ok_or_else(|| "hole None".to_string())?;
            let (at, centre) = HolePlacement::new(&m, identity, at, Some(&name))
                .ok_or_else(|| "HolePlacement None".to_string())?
                .centred()
                .map_err(|e| e.message)?;
            d.set_hole_pick(h, at);
            d.set_pick_names(h, vec![Some(centre)]);
            Ok((h, [mid[0], mid[1], 9.0], -2. * PI, false))
        }
        Reader::CentreSide => {
            let (side_p, side_n, hole_d) = match job.seed {
                Seed::Hex => ([0., 2.5 * 3f64.sqrt(), z_side], [0., 1., 0.], 2.0),
                Seed::Slot => ([0., 3.0, z_side], [0., 1., 0.], 1.5),
                Seed::DShape => ([3.0, 0., z_side], [1., 0., 0.], 2.0),
                Seed::Tube => unreachable!(),
            };
            let pw = carry_pt(job.seed, job.repeat, job.gap, job.slot, side_p);
            let nw = carry_vec(job.repeat, job.slot, side_n);
            let face = m.face_at(pw, nw).ok_or_else(|| "no side face".to_string())? as usize;
            let fname = m.face_name(face).ok_or_else(|| "no side face_name".to_string())?;
            let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pw, normal: nw }).ok_or_else(|| "anchored None".to_string())?;
            let h = d.hole(body, hole_d, Some(2.), at).ok_or_else(|| "hole None".to_string())?;
            let (at, centre) = HolePlacement::new(&m, identity, at, Some(&name))
                .ok_or_else(|| "HolePlacement None".to_string())?
                .centred()
                .map_err(|e| e.message)?;
            d.set_hole_pick(h, at);
            d.set_pick_names(h, vec![Some(centre)]);
            let exp_loc = [side_p[0] - side_n[0], side_p[1] - side_n[1], z_side];
            let dv = -PI * (hole_d / 2.).powi(2) * 2.0;
            Ok((h, exp_loc, dv, false))
        }
        Reader::Offset => {
            let (pick_loc, hole_d) = match job.seed {
                Seed::Tube => ([3.7, 0.0], 1.2),
                _ => {
                    let mid = job.seed.cap_mid();
                    ([mid[0] + 0.5, mid[1] + 0.3], 1.5)
                }
            };
            let pw = carry_pt(job.seed, job.repeat, job.gap, job.slot, [pick_loc[0], pick_loc[1], 10.]);
            let face = m.face_at(pw, up).ok_or_else(|| "no top face".to_string())? as usize;
            let fname = m.face_name(face).ok_or_else(|| "no face_name".to_string())?;
            let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pw, normal: up }).ok_or_else(|| "anchored None".to_string())?;
            let h = d.hole(body, hole_d, Some(2.), at).ok_or_else(|| "hole None".to_string())?;
            let hp = HolePlacement::new(&m, identity, at, Some(&name)).ok_or_else(|| "HolePlacement None".to_string())?;
            let off = match job.seed {
                Seed::Tube => [3.7, 0.0],
                _ => [0.5, 0.3],
            };
            let (at, off_name) = hp.at_offset(off).map_err(|e| e.message)?;
            // Compute actual local point where Offset placed the hole (since Offset is in face grid axes)
            let made_pt = at.point;
            d.set_hole_pick(h, at);
            d.set_pick_names(h, vec![off_name]);
            // Invert carry_pt to recover exact seed-local coordinates of made_pt (for continuity check!)
            let local_pt = invert_carry_pt(job.seed, job.repeat, job.gap, job.slot, [made_pt[0], made_pt[1], 9.0]);
            let dv = -PI * (hole_d / 2.).powi(2) * 2.0;
            Ok((h, local_pt, dv, false))
        }
        Reader::Edges => {
            // Hex only: two adjacent straight edges on top cap
            let pw = carry_pt(job.seed, job.repeat, job.gap, job.slot, [0., 0., 10.]);
            let face = m.face_at(pw, up).ok_or_else(|| "no top face".to_string())? as usize;
            let fname = m.face_name(face).ok_or_else(|| "no face_name".to_string())?;
            let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pw, normal: up }).ok_or_else(|| "anchored None".to_string())?;
            let hp = HolePlacement::new(&m, identity, at, Some(&name)).ok_or_else(|| "HolePlacement None".to_string())?;
            // Edge 1: top horizontal edge y = 2.5*sqrt(3), midpoint (0, 2.5*sqrt(3), 10)
            // Edge 2: upper-right edge from (5,0) to (2.5, 2.5*sqrt(3)), midpoint (3.75, 1.25*sqrt(3), 10)
            let e1_pt = carry_pt(job.seed, job.repeat, job.gap, job.slot, [0., 2.5 * 3f64.sqrt(), 10.]);
            let e2_pt = carry_pt(job.seed, job.repeat, job.gap, job.slot, [3.75, 1.25 * 3f64.sqrt(), 10.]);
            let i1 = m.edge_at(e1_pt).ok_or_else(|| "no edge 1".to_string())? as usize;
            let i2 = m.edge_at(e2_pt).ok_or_else(|| "no edge 2".to_string())? as usize;
            let n1 = hp.edge_at(i1, e1_pt).map_err(|e| e.message)?;
            let n2 = hp.edge_at(i2, e2_pt).map_err(|e| e.message)?;
            let (at, names) = hp.from_edges(&[n1, n2]).map_err(|e| e.message)?;
            let h = d.hole(body, 2., Some(2.), at).ok_or_else(|| "hole None".to_string())?;
            d.set_pick_names(h, names);
            Ok((h, [0., 0., 9.0], -2. * PI, false))
        }
        Reader::Sketch => {
            let pick_loc = match job.seed {
                Seed::Tube => [3.7, 0.0],
                _ => job.seed.cap_mid(),
            };
            let pw = carry_pt(job.seed, job.repeat, job.gap, job.slot, [pick_loc[0], pick_loc[1], 10.]);
            let face = m.face_at(pw, up).ok_or_else(|| "no top face".to_string())? as usize;
            let (name, grid, plane) = m.sketch_support(face).ok_or_else(|| "no sketch_support".to_string())?;
            let frame = m.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
            let (u, v, _) = frame.axes();
            let center = [u, v].map(|ax| (0..3).map(|j| ax[j] * (pw[j] - frame.position[j])).sum());
            let sk = d.add_sketch(plane);
            d.attach_sketch(sk, body, name, grid, plane, (frame.position, frame.rotation))
                .map_err(|e| format!("{e:?}"))?;
            d.try_sketch_add(sk, Outline::Rect { center, size: [1.; 2] }).map_err(|e| format!("{e:?}"))?;
            let ex = d.extrude_on_body(CombineMode::Union, body, sk, 2.).map_err(|e| format!("{e:?}"))?.0;
            Ok((ex, [pick_loc[0], pick_loc[1], 11.0], 2.0, false))
        }
        Reader::Plane => {
            let pick_loc = match job.seed {
                Seed::Tube => [3.7, 0.0],
                _ => job.seed.cap_mid(),
            };
            let pw = carry_pt(job.seed, job.repeat, job.gap, job.slot, [pick_loc[0], pick_loc[1], 10.]);
            let face = m.face_at(pw, up).ok_or_else(|| "no top face".to_string())? as usize;
            let (name, grid, plane) = m.sketch_support(face).ok_or_else(|| "no sketch_support".to_string())?;
            let frame = m.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
            let (u, v, _) = frame.axes();
            let center = [u, v].map(|ax| (0..3).map(|j| ax[j] * (pw[j] - frame.position[j])).sum());
            let pid = d.add_reference_plane(
                ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: body, grid, plane }), offset: 3. },
                vec![name],
            ).map_err(|e| format!("{e:?}"))?;
            let sk = d.add_sketch_on_plane(pid).ok_or_else(|| "add_sketch_on_plane None".to_string())?;
            d.try_sketch_add(sk, Outline::Rect { center, size: [1.; 2] }).map_err(|e| format!("{e:?}"))?;
            let ex = d.extrude(sk, 2.).ok_or_else(|| "extrude on plane None".to_string())?;
            Ok((ex, [pick_loc[0], pick_loc[1], 14.0], 2.0, true))
        }
    }
}

fn invert_carry_pt(seed: Seed, rep: Repeat, gap: f64, slot: CopySlot, w: P3) -> P3 {
    let t = touch_param(seed, rep);
    match rep {
        Repeat::Circ5 | Repeat::Circ7 => {
            let n = if rep == Repeat::Circ5 { 5 } else { 7 };
            let r = t + gap / (2. * (PI / (n as f64)).sin());
            let a = match slot {
                CopySlot::Orig => 0.,
                CopySlot::Last => -2. * PI * ((n - 1) as f64) / (n as f64),
            };
            let (s, c) = a.sin_cos();
            let q = [c * w[0] - s * w[1], s * w[0] + c * w[1], w[2]];
            [q[0] - r, q[1], q[2]]
        }
        Repeat::Lin45 => {
            let shift = match slot {
                CopySlot::Orig => 0.,
                CopySlot::Last => 2. * (t + gap),
            };
            let q = [w[0] - shift, w[1], w[2]];
            let s2 = std::f64::consts::FRAC_1_SQRT_2;
            [s2 * q[0] + s2 * q[1], -s2 * q[0] + s2 * q[1], q[2]]
        }
        Repeat::MirPat => {
            let [_, hi_x] = seed.span_along(1., 0.);
            let x_off = -(hi_x + 2.0);
            let q = match slot {
                CopySlot::Orig => w,
                CopySlot::Last => [-w[0], w[1] - (t + gap), w[2]],
            };
            [q[0] - x_off, q[1], q[2]]
        }
        Repeat::PatPat => {
            let [lo_x, hi_x] = seed.span_along(1., 0.);
            let sp_x = (hi_x - lo_x) + 4.0;
            match slot {
                CopySlot::Orig => w,
                CopySlot::Last => [w[0] - sp_x, w[1] - (t + gap), w[2]],
            }
        }
    }
}

fn eval_state(
    eng: &mut MeshEngine,
    d: &Document,
    body: ItemId,
    feat: ItemId,
    exp_at: P3,
    exp_dv: f64,
    separate_body: bool,
) -> String {
    if separate_body {
        match build_exact(eng, d, feat) {
            Ok(a) => {
                let err = (0..3).map(|i| (a.centre[i] - exp_at[i]).abs()).fold(0., f64::max);
                let dv_err = (a.volume - exp_dv).abs();
                let st = if err < 0.01 && dv_err < 0.05 { "AT" } else { "OFF" };
                format!(
                    "{st}\t{:.6},{:.6},{:.6}\t{:.6},{:.6},{:.6}\t{:.2e}\t{:.6}\t{}",
                    a.centre[0], a.centre[1], a.centre[2], exp_at[0], exp_at[1], exp_at[2], err, a.volume, a.exact
                )
            }
            Err(e) => {
                let clean = e.replace('\t', " ").replace('\n', " ");
                format!("FAIL\t-\t{:.6},{:.6},{:.6}\t-\t-\t{clean}", exp_at[0], exp_at[1], exp_at[2])
            }
        }
    } else {
        let b = match build_exact(eng, d, body) {
            Ok(m) => m,
            Err(e) => {
                let clean = e.replace('\t', " ").replace('\n', " ");
                return format!("BASE_FAIL\t-\t{:.6},{:.6},{:.6}\t-\t-\t{clean}", exp_at[0], exp_at[1], exp_at[2]);
            }
        };
        match build_exact(eng, d, feat) {
            Ok(a) => {
                let dv = a.volume - b.volume;
                if dv.abs() < 1e-6 {
                    return format!(
                        "OFF\tNO_MAT\t{:.6},{:.6},{:.6}\t-\t{:.6}\t{}",
                        exp_at[0], exp_at[1], exp_at[2], dv, a.exact
                    );
                }
                let at = [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv);
                let err = (0..3).map(|i| (at[i] - exp_at[i]).abs()).fold(0., f64::max);
                let dv_err = (dv - exp_dv).abs();
                let st = if err < 0.01 && dv_err < 0.25 { "AT" } else { "OFF" };
                format!(
                    "{st}\t{:.6},{:.6},{:.6}\t{:.6},{:.6},{:.6}\t{:.2e}\t{:.6}\t{}",
                    at[0], at[1], at[2], exp_at[0], exp_at[1], exp_at[2], err, dv, a.exact
                )
            }
            Err(e) => {
                let clean = e.replace('\t', " ").replace('\n', " ");
                format!("FAIL\t-\t{:.6},{:.6},{:.6}\t-\t-\t{clean}", exp_at[0], exp_at[1], exp_at[2])
            }
        }
    }
}

fn run_job(eng: &mut MeshEngine, job: Job) -> Vec<String> {
    let key = format!(
        "{}\t{}\t{}\t{}\t{}\t{}",
        job.seed.name(),
        job.repeat.name(),
        job.gap,
        if job.plate { "plate" } else { "free" },
        job.reader.name(),
        if job.slot == CopySlot::Orig { "orig" } else { "last" },
    );
    let (mut d, body, edit_target, _) = build_base(job.seed, job.repeat, job.gap, job.plate);
    let (feat, exp_loc, exp_dv, sep) = match make_reader(eng, &mut d, body, job) {
        Ok(x) => x,
        Err(e) => {
            let clean = e.replace('\t', " ").replace('\n', " ");
            return ["made", "edit_join", "edit_away", "undo", "redo", "reopen"]
                .into_iter()
                .map(|st| format!("{key}\t{st}\tMAKE_ERR\t-\t-\t-\t-\t{clean}"))
                .collect();
        }
    };

    let (g_join, g_away) = if job.gap > 0. {
        (-0.5, job.gap)
    } else {
        (-1.0, 2.0)
    };

    let mut rows = Vec::with_capacity(6);
    // 1. made
    let exp_made = carry_pt(job.seed, job.repeat, job.gap, job.slot, exp_loc);
    rows.push(format!("{key}\tmade\t{}", eval_state(eng, &d, body, feat, exp_made, exp_dv, sep)));

    // 2. edit_join
    let ok_join = apply_gap_edit(&mut d, job.seed, job.repeat, edit_target, g_join);
    let exp_join = carry_pt(job.seed, job.repeat, g_join, job.slot, exp_loc);
    if !ok_join {
        rows.push(format!("{key}\tedit_join\tEDIT_REFUSED\t-\t-\t-\t-\tedit_join refused"));
    } else {
        rows.push(format!("{key}\tedit_join\t{}", eval_state(eng, &d, body, feat, exp_join, exp_dv, sep)));
    }
    let json_at_join = d.to_json();

    // 3. edit_away
    let ok_away = apply_gap_edit(&mut d, job.seed, job.repeat, edit_target, g_away);
    let exp_away = carry_pt(job.seed, job.repeat, g_away, job.slot, exp_loc);
    if !ok_away {
        rows.push(format!("{key}\tedit_away\tEDIT_REFUSED\t-\t-\t-\t-\tedit_away refused"));
    } else {
        rows.push(format!("{key}\tedit_away\t{}", eval_state(eng, &d, body, feat, exp_away, exp_dv, sep)));
    }

    // 4. undo (back to edit_join)
    if ok_away && d.undo() {
        rows.push(format!("{key}\tundo\t{}", eval_state(eng, &d, body, feat, exp_join, exp_dv, sep)));
    } else {
        rows.push(format!("{key}\tundo\tEDIT_REFUSED\t-\t-\t-\t-\tundo refused"));
    }

    // 5. redo (back to edit_away)
    if ok_away && d.redo() {
        rows.push(format!("{key}\tredo\t{}", eval_state(eng, &d, body, feat, exp_away, exp_dv, sep)));
    } else {
        rows.push(format!("{key}\tredo\tEDIT_REFUSED\t-\t-\t-\t-\tredo refused"));
    }

    // 6. reopen (at edit_join)
    match Document::from_json(&json_at_join) {
        Ok(reopened) => {
            rows.push(format!("{key}\treopen\t{}", eval_state(eng, &reopened, body, feat, exp_join, exp_dv, sep)));
        }
        Err(e) => {
            let clean = e.replace('\t', " ").replace('\n', " ");
            rows.push(format!("{key}\treopen\tFAIL\t-\t-\t-\t-\treopen: {clean}"));
        }
    }
    rows
}

fn main() {
    let mut jobs = Vec::new();
    for seed in SEEDS {
        for rep in REPEATS {
            for gap in GAPS {
                for plate in [false, true] {
                    for &reader in seed.readers() {
                        for slot in [CopySlot::Orig, CopySlot::Last] {
                            jobs.push(Job { seed, repeat: rep, gap, plate, reader, slot });
                        }
                    }
                }
            }
        }
    }
    let total = jobs.len();
    eprintln!("item2: {total} jobs ({} cells) on {THREADS} threads", total * 6);
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, Vec<String>)>> = Mutex::new(Vec::with_capacity(total));

    std::thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                let mut eng = MeshEngine::new();
                loop {
                    let idx = next.fetch_add(1, Ordering::Relaxed);
                    if idx >= total {
                        break;
                    }
                    let rows = run_job(&mut eng, jobs[idx]);
                    results.lock().unwrap().push((idx, rows));
                    if (idx + 1) % 200 == 0 || idx + 1 == total {
                        eprintln!("  done {}/{total}", idx + 1);
                    }
                }
            });
        }
    });

    let mut out = results.into_inner().unwrap();
    out.sort_by_key(|(idx, _)| *idx);
    println!("seed\trepeat\tgap\tstock\treader\tslot\tstate\tstatus\tactual\texpected\terr\tdv\tinfo");
    for (_, rows) in out {
        for r in rows {
            println!("{r}");
        }
    }
}
