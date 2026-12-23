//! Review DW Round 2, Item 5: Read-only probe to count how many edge ends
//! separation(corners: None) skips (shift > edge.tolerance + body.tolerance)
//! and the largest skipped shift on ArcDip and oblique touching/near joins at 1x, 100x, 1000x.
use makepad_csg_brep::topology::{brep::p1, edge};
use makepad_csg_brep_model::{
    new_kernel, ops, profile::Frame, query, guarded, stack_size, Body, BrepError, CancelToken,
};
use makepad_csg_cad::{Seg, Shape, Sketch};
use std::io::Write;

#[test]
fn item5_count_skipped_edge_ends() {
    const OUT_PATH: &str = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/r2/tables/r2-trial-item5-skipped.tsv";
    let work = || -> Result<(), BrepError> {
        let mut f = std::fs::File::create(OUT_PATH).unwrap();
        writeln!(
            f,
            "case\tscale\tgap\tdz\ttotal_ends\tskipped_count\tmax_skipped_shift\tmax_kept_shift\tbody_tol\tmax_skipped_edge_tol"
        )
        .unwrap();

        let frame = Frame {
            origin: [0.0; 3],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        };

        let mut inspect_body = |name: &str, k_scale: f64, gap: f64, dz: f64, k: &makepad_csg_brep::Kernel, body: &Body| -> Result<(), BrepError> {
            let mut total_ends = 0usize;
            let mut skipped = 0usize;
            let mut max_skip = 0.0_f64;
            let mut max_kept = 0.0_f64;
            let mut max_skip_etol = 0.0_f64;
            let btol = body.tolerance();
            for id in p1::edges(body, None)? {
                let (a, b) = edge::start_end_vertices(body, id)?;
                let interval = body.edge(id)?.interval;
                let etol = body.edge(id)?.tolerance;
                for (end, t) in [(a, interval.min()), (b, interval.max())] {
                    let Some(v) = end else { continue };
                    let Some(curve) = edge::curve(body, id)? else { continue };
                    let p = body.vertex(v)?.point;
                    let Ok(q) = curve.evaluate_point(k, t) else { continue };
                    let shift = p.distance(q);
                    total_ends += 1;
                    if shift > etol + btol {
                        skipped += 1;
                        if shift > max_skip {
                            max_skip = shift;
                            max_skip_etol = etol;
                        }
                    } else if shift > max_kept {
                        max_kept = shift;
                    }
                }
            }
            writeln!(
                f,
                "{name}\t{k_scale}\t{gap}\t{dz}\t{total_ends}\t{skipped}\t{max_skip:.12e}\t{max_kept:.12e}\t{btol:.12e}\t{max_skip_etol:.12e}"
            )
            .unwrap();
            eprintln!(
                "[item5_skip] {name}: ends={total_ends} skipped={skipped} max_skip={max_skip:.3e} max_kept={max_kept:.3e} btol={btol:.3e}"
            );
            Ok(())
        };

        // ArcDip at 1x, 100x, 1000x
        for &ks in &[1.0_f64, 100.0, 1000.0] {
            let h = 20.0 * ks;
            for &gap in &[-1e-5_f64, -4.5e-5, 1e-5] {
                let s = 2.0 * ks + gap;
                let mut dz_list = vec![0.0, 1e-5, 1e-4, -1e-5, -1e-4];
                if ks > 1.0 {
                    dz_list.push(1e-5 * ks);
                    dz_list.push(-1e-5 * ks);
                }
                for dz in dz_list {
                    let mut k = new_kernel();
                    let sk = Sketch::new(vec![Shape::Path {
                        start: [0.0, 0.0],
                        segs: vec![
                            Seg::Line([30.0 * ks, 0.0]),
                            Seg::Line([30.0 * ks, 6.0 * ks]),
                            Seg::ArcThrough {
                                through: [15.0 * ks, 2.0 * ks],
                                to: [0.0, 6.0 * ks],
                            },
                            Seg::Line([0.0, 0.0]),
                        ],
                    }]);
                    let mut b1 = ops::extrude(&mut k, &sk, &frame, [0.0, 0.0, 1.0], h)?;
                    let picked = query::edges(&k, &mut b1)?
                        .into_iter()
                        .min_by(|a, b| {
                            let da = (a.mid[0] - 15.0 * ks).hypot(a.mid[1]).hypot(a.mid[2]);
                            let db = (b.mid[0] - 15.0 * ks).hypot(b.mid[1]).hypot(b.mid[2]);
                            da.total_cmp(&db)
                        })
                        .unwrap()
                        .id;
                    if ops::chamfer(&mut k, &mut b1, &[picked], s).is_err() {
                        continue;
                    }
                    let mut b2 = ops::copy_body(&mut k, &b1, 1)?;
                    ops::place(&mut k, &mut b2, [0.0, 0.0, h + dz], [0.0; 3])?;
                    if let Ok(joined) = ops::boolean(&mut k, ops::BoolMode::Union, b1, b2) {
                        inspect_body(&format!("arcdip_k{ks}_g{gap:+.1e}_dz{dz:+.1e}"), ks, gap, dz, &k, &joined)?;
                    }
                }
            }
        }

        // Oblique 15° touching join at 1x, 100x, 1000x
        for &ks in &[1.0_f64, 100.0, 1000.0] {
            let h = 20.0 * ks;
            let x3 = (2.0 * ks) / 15.0_f64.to_radians().tan();
            for &gap in &[-4.5e-5_f64, -3e-5, -1e-5] {
                let s = 2.0 * ks + gap;
                let mut k = new_kernel();
                let sk = Sketch::new(vec![Shape::Polygon {
                    points: vec![[0.0, 0.0], [30.0 * ks, 0.0], [30.0 * ks, 6.0 * ks], [x3, 2.0 * ks]],
                    fillet: 0.0,
                }]);
                let mut b1 = ops::extrude(&mut k, &sk, &frame, [0.0, 0.0, 1.0], h)?;
                let picked = query::edges(&k, &mut b1)?
                    .into_iter()
                    .min_by(|a, b| {
                        let da = (a.mid[0] - 15.0 * ks).hypot(a.mid[1]).hypot(a.mid[2]);
                        let db = (b.mid[0] - 15.0 * ks).hypot(b.mid[1]).hypot(b.mid[2]);
                        da.total_cmp(&db)
                    })
                    .unwrap()
                    .id;
                if ops::chamfer(&mut k, &mut b1, &[picked], s).is_err() {
                    continue;
                }
                let mut b2 = ops::copy_body(&mut k, &b1, 1)?;
                ops::place(&mut k, &mut b2, [0.0, 0.0, h], [0.0; 3])?;
                if let Ok(joined) = ops::boolean(&mut k, ops::BoolMode::Union, b1, b2) {
                    inspect_body(&format!("oblique15_k{ks}_g{gap:+.1e}"), ks, gap, 0.0, &k, &joined)?;
                }
            }
        }
        Ok(())
    };
    std::thread::Builder::new()
        .stack_size(stack_size())
        .spawn(move || guarded(stack_size(), &CancelToken::new(), None, work).unwrap())
        .unwrap()
        .join()
        .unwrap();
}
