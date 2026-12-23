//! Review DR Item 4: notched-octagon tilted Mirror (apart by 0.63 mm, boxes overlap by 5.5 mm,
//! non-parallel, two collinear sides on u=+10 so flat_side=None -> measure_kept=false!).
//! ONLY seed_face_whole decides!
use solid_engine::{FacePick, HolePlacement, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, P3};
use solid_model::{Axis, Document, ItemId, PatternKind};
use std::{sync::Arc, time::Duration};

const CPU: Duration = Duration::from_secs(120);

fn build(eng: &mut MeshEngine, d: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let s = d.tagged_solid_of(id).ok_or_else(|| format!("no solid {id}"))?;
    eng.build_within(&s, CPU).map_err(|e| e.message)
}

fn measure(eng: &mut MeshEngine, d: &Document, body: ItemId, feat: ItemId) -> Result<(f64, P3, bool), String> {
    let b = build(eng, d, body)?;
    let a = build(eng, d, feat)?;
    let dv = a.volume - b.volume;
    let at = [0, 1, 2].map(|i| (a.volume * a.centre[i] - b.volume * b.centre[i]) / dv);
    Ok((dv, at, a.exact))
}

fn centre_pick(
    eng: &mut MeshEngine,
    d: &mut Document,
    body: ItemId,
    pt: P3,
    n: P3,
    diam: f64,
    depth: f64,
) -> Result<ItemId, String> {
    let m = build(eng, d, body)?;
    let f = m.face_at(pt, n).ok_or_else(|| format!("no face at {pt:?} n={n:?}"))? as usize;
    let fname = m.face_name(f).ok_or_else(|| "no face_name".to_string())?;
    let (at, name) = m.anchored_hole_entry(fname, FacePick { point: pt, normal: n }).ok_or_else(|| "anchored None".to_string())?;
    let h = d.hole(body, diam, Some(depth), at).ok_or_else(|| "hole None".to_string())?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, cname) = HolePlacement::new(&m, id, at, Some(&name))
        .ok_or_else(|| "HolePlacement None".to_string())?
        .centred()
        .map_err(|e| e.message)?;
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![Some(cname)]);
    Ok(h)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "trial".into());
    println!("# item4_oct mode={mode}");
    let mut eng = MeshEngine::new();

    // Octagon [-10,10]^2 minus 4 corners of leg 5 (area = 400 - 4*12.5 = 350)
    // minus notch [6,10] x [-2,2] (area 16) => area = 334, height 4 => vol = 1336 (2 copies apart = 2672.000).
    let rot = [0.0_f64, 30.0, 45.0];
    let sf = solid_engine::SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: rot };
    let (u, v, w) = sf.axes();
    let to_w = |lx: f64, ly: f64, lz: f64| -> P3 {
        [
            lx * u[0] + ly * v[0] + lz * w[0],
            lx * u[1] + ly * v[1] + lz * w[1],
            lx * u[2] + ly * v[2] + lz * w[2],
        ]
    };

    for &x_off in &[11.5_f64, 12.0, 12.5] {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d.try_sketch_add(s, Outline::Path {
            start: [-10., -5.],
            segments: vec![
                Segment::Line { to: [-5., -10.] },
                Segment::Line { to: [5., -10.] },
                Segment::Line { to: [10., -5.] },
                Segment::Line { to: [10., -2.] },
                Segment::Line { to: [6., -2.] },
                Segment::Line { to: [6., 2.] },
                Segment::Line { to: [10., 2.] },
                Segment::Line { to: [10., 5.] },
                Segment::Line { to: [5., 10.] },
                Segment::Line { to: [-5., 10.] },
                Segment::Line { to: [-10., 5.] },
            ],
        }).unwrap();
        let seed = d.extrude(s, 4.).unwrap();
        let mir = d.mirror_with_mode(seed, Plane3::Yz, x_off, true, true).unwrap();
        let bm = build(&mut eng, &d, mir).unwrap();
        // Pick the upper-right collinear flat side: u=10, v in [2, 5], w in [0, 4], midpoint (10, 3.5, 2), normal +u
        let pt = to_w(10., 3.5, 2.);
        let res = centre_pick(&mut eng, &mut d, mir, pt, u, 1.5, 2.)
            .and_then(|h| measure(&mut eng, &d, mir, h));
        match res {
            Ok((dv, at, ex)) => println!("oct_x{x_off}_orig\tvol={:.3}\tOK\t{dv:.6}\t({:.6},{:.6},{:.6})\texact={ex}", bm.volume, at[0], at[1], at[2]),
            Err(e) => println!("oct_x{x_off}_orig\tvol={:.3}\tFAIL\t-\t-\t{e}", bm.volume),
        }
        // Also on the mirrored copy!
        let mut d2 = Document::new();
        let s2 = d2.add_sketch_placed(Plane::Xy, [0.; 3], rot).unwrap();
        d2.try_sketch_add(s2, Outline::Path {
            start: [-10., -5.],
            segments: vec![
                Segment::Line { to: [-5., -10.] },
                Segment::Line { to: [5., -10.] },
                Segment::Line { to: [10., -5.] },
                Segment::Line { to: [10., -2.] },
                Segment::Line { to: [6., -2.] },
                Segment::Line { to: [6., 2.] },
                Segment::Line { to: [10., 2.] },
                Segment::Line { to: [10., 5.] },
                Segment::Line { to: [5., 10.] },
                Segment::Line { to: [-5., 10.] },
                Segment::Line { to: [-10., 5.] },
            ],
        }).unwrap();
        let seed2 = d2.extrude(s2, 4.).unwrap();
        let mir2 = d2.mirror_with_mode(seed2, Plane3::Yz, x_off, true, true).unwrap();
        let pt2 = [2. * x_off - pt[0], pt[1], pt[2]];
        let n2 = [-u[0], u[1], u[2]];
        let res2 = centre_pick(&mut eng, &mut d2, mir2, pt2, n2, 1.5, 2.)
            .and_then(|h| measure(&mut eng, &d2, mir2, h));
        match res2 {
            Ok((dv, at, ex)) => println!("oct_x{x_off}_copy\tvol={:.3}\tOK\t{dv:.6}\t({:.6},{:.6},{:.6})\texact={ex}", bm.volume, at[0], at[1], at[2]),
            Err(e) => println!("oct_x{x_off}_copy\tvol={:.3}\tFAIL\t-\t-\t{e}", bm.volume),
        }
    }

    // Also inspect what Hole pick_names are saved for 3E_circX_edit_centre_orig!
    {
        let mut d = Document::new();
        let s = d.add_sketch_placed(Plane::Xy, [0., 14., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let pat = d.pattern(seed, PatternKind::Circular { axis: Axis::X, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        let h = centre_pick(&mut eng, &mut d, pat, [0., 14., 10.], [0., 0., 1.], 2., 2.).unwrap();
        println!("3E_orig_hole_picks: {:?}", d.item(h).unwrap().pick_names);
    }
}
