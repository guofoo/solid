//! Probe for shellcorner2 item 5 and ruled 4 (not committed): the CPU seconds of `ops::shell`
//! alone, row by row, on the stocks of the table that have a curved face, and on a plate with a
//! round post, an L with a round post, and two cylinders that meet. One line a row:
//! `key <tab> cpu_s <tab> volume or refusal`. Run with `--ignored --nocapture`.
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep_model::{guarded, new_kernel, ops::{self, Body, BoolMode::Union}, profile::Frame, query, stack_size, BrepError, CancelToken};
use makepad_csg_cad::{Seg, Shape, Sketch};
use makepad_csg_graph::HoleKind;
use makepad_hal::clock::thread_cpu_ns;

fn stock(k: &mut Kernel, name: char, extra: char, t: f64) -> Result<Body, BrepError> {
    let pull = |k: &mut Kernel, s, z, h| ops::extrude(k, &Sketch::new(vec![s]), &Frame { origin: [0., 0., z], u: [1., 0., 0.], v: [0., 1., 0.] }, [0., 0., 1.], h);
    let circle = |x, y, r| Shape::Circle { center: [x, y], r };
    if name == 'C' {
        let a = pull(k, circle(-9., 0., 15.), 0., 10.)?;
        let b = pull(k, circle(9., 0., 15.), 0., 10.)?;
        return ops::boolean(k, Union, a, b);
    }
    let p: &[[i32; 2]] = match name {
        'L' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 40], [0, 40]],
        'U' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 0], [60, 0], [60, 40], [0, 40]],
        'T' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 40], [-20, 40], [-20, 20], [0, 20]],
        'S' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 40], [60, 40], [60, 60], [0, 60]],
        'X' => &[[0, 0], [20, 0], [20, 20], [40, 20], [40, 40], [20, 40], [20, 60], [0, 60], [0, 40], [-20, 40], [-20, 20], [0, 20]],
        'N' => &[[0, 0], [20, 0], [20, 9], [30, 9], [30, 0], [50, 0], [50, 20], [30, 20], [30, 11], [20, 11], [20, 20], [0, 20]],
        'P' => &[[0, 0], [20, 0], [20, 20], [0, 20]],
        _ => unreachable!(),
    };
    let points: Vec<_> = p.iter().map(|a| a.map(f64::from)).collect();
    let mut segs: Vec<_> = points[1..].iter().copied().map(Seg::Line).collect();
    if extra == 'E' {
        segs[0] = Seg::ArcThrough { through: [10., -10.], to: [20., 0.] };
    }
    let mut b = pull(k, Shape::Path { start: points[0], segs }, 0., 10.)?;
    match extra {
        'F' | 'H' | 'J' => {
            let (x, y) = match extra {
                'F' if name == 'N' && t == 2. => (7., 7.),
                'F' => (10., 10.),
                _ => (19. - t * if extra == 'H' { 0.6 } else { 1.6 }, points[2][1]),
            };
            b = ops::hole(k, b, HoleKind::Simple, 2., None, &[[x, y, 10.]], [0., 0., -1.])?;
        }
        'R' => {
            let id = query::edges(k, &mut b)?.into_iter().find(|e| e.mid[0].hypot(e.mid[1]) < 1e-6).unwrap().id;
            ops::fillet(k, &mut b, &[id], 6.)?;
        }
        'B' => {
            let post = pull(k, circle(10., 10., 5.05), 9., 9.)?;
            b = ops::boolean(k, Union, b, post)?;
        }
        _ => {}
    }
    Ok(b)
}

fn cell(name: char, extra: char, t: f64, n: usize) -> Result<String, BrepError> {
    let mut k = new_kernel();
    let mut b = stock(&mut k, name, extra, t)?;
    let f = query::faces(&k, &mut b)?;
    let top = if extra == 'B' { 18. } else { 10. };
    let caps = [top, 0.].map(|z| f.iter().find(|fc| fc.normal.is_some_and(|a| a[2].abs() > 0.999999) && (fc.centroid[2] - z).abs() < 1e-6).unwrap().id);
    let start = thread_cpu_ns();
    let result = ops::shell(&mut k, &b, t, &caps[..n]);
    let cpu = (thread_cpu_ns() - start) as f64 * 1e-9;
    Ok(match result {
        Ok(mut out) => format!("{cpu:.6}\t{:.9}", query::volume_area(&k, &mut out, 1e-9)?.0),
        Err(e) => format!("{cpu:.6}\trefused: {e}"),
    })
}

#[test]
#[ignore]
fn price() {
    std::thread::Builder::new().stack_size(stack_size()).spawn(|| {
        let mut rows: Vec<(char, char)> = Vec::new();
        for name in ['L', 'U', 'T', 'S', 'X', 'N'] {
            for extra in ['F', 'H', 'J', 'R', 'E', 'B'] {
                rows.push((name, extra));
            }
        }
        rows.push(('P', 'B'));
        rows.push(('C', '_'));
        for (name, extra) in rows {
            for t in [0.5, 1., 2., 4.9] {
                for n in [0, 1, 2] {
                    let key = format!("{name}{extra}-{t}-{n}");
                    let line = guarded(stack_size(), &CancelToken::new(), None, || cell(name, extra, t, n)).unwrap_or_else(|e| format!("\tstock or probe failed: {e}"));
                    println!("ROW\t{key}\t{line}");
                }
            }
        }
    }).unwrap().join().unwrap();
}
