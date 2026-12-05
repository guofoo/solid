//! The words of a fillet the kernel cannot end or close (kernel2): they say what is true of
//! what was picked. With one edge picked they do not say "where the selected edges meet"; they
//! name the vertex (as a point) and what meets there.
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep_model::ops::{self, Body, BoolMode};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::{guard, new_kernel, query, stack_size, BrepError, CancelToken};
use makepad_csg_cad::{Seg, Shape, Sketch};

fn run(f: impl FnOnce() -> Result<(), BrepError> + Send + 'static) {
    let worker = std::thread::Builder::new().stack_size(stack_size());
    worker.spawn(move || guard::guarded(stack_size(), &CancelToken::new(), None, f).unwrap()).unwrap().join().unwrap();
}

/// The designer's lever at boss radius 15: the web (centres 100 apart, ends 15 and 10, 8 thick)
/// and a boss of radius 15 standing 4 above and below it; the junction on top is two arcs that
/// meet at (15, 0, 4), the boss's seam.
fn lever(k: &mut Kernel) -> Result<Body, BrepError> {
    lever_with_step(k, 4.)
}

fn lever_with_step(k: &mut Kernel, step: f64) -> Result<Body, BrepError> {
    let (r1, r2, d): (f64, f64, f64) = (15., 10., 100.);
    let a = ((r1 - r2) / d).asin();
    let (s, c) = (a.sin(), a.cos());
    let outline = Sketch::new(vec![Shape::Path {
        start: [r1 * s, -r1 * c],
        segs: vec![
            Seg::Line([d + r2 * s, -r2 * c]),
            Seg::ArcThrough { through: [d + r2, 0.], to: [d + r2 * s, r2 * c] },
            Seg::Line([r1 * s, r1 * c]),
            Seg::ArcThrough { through: [-r1, 0.], to: [r1 * s, -r1 * c] },
        ],
    }]);
    let web = ops::extrude(k, &outline, &Frame { origin: [0., 0., -4.], u: [1., 0., 0.], v: [0., 1., 0.] }, [0., 0., 1.], 8.)?;
    let circle = Sketch::new(vec![Shape::Circle { center: [0., 0.], r: r1 }]);
    let boss = ops::extrude(k, &circle, &Frame { origin: [0., 0., -4. - step], u: [1., 0., 0.], v: [0., 1., 0.] }, [0., 0., 1.], 8. + 2. * step)?;
    ops::boolean(k, BoolMode::Union, web, boss)
}

/// One half of a tangent chain picked: the fillet cannot end where its edge runs on smoothly
/// into the other half, and the words say so, and where; both halves build.
#[test]
fn a_fillet_on_part_of_a_tangent_chain_is_refused_in_words_that_name_where() {
    run(|| {
        let junction = |k: &Kernel, b: &mut Body| -> Result<Vec<query::EdgeInfo>, BrepError> {
            Ok(query::edges(k, b)?
                .into_iter()
                .filter(|e| (e.mid[2] - 4.).abs() < 1e-7 && ((e.mid[0] * e.mid[0] + e.mid[1] * e.mid[1]).sqrt() - 15.).abs() < 1e-6 && e.mid[0] > 0.)
                .collect())
        };
        let mut k = new_kernel();
        let mut b = lever(&mut k)?;
        let halves = junction(&k, &mut b)?;
        assert_eq!(halves.len(), 2, "the junction's two halves");
        let half = halves.iter().find(|e| e.mid[1] > 0.).unwrap().id;
        let said = format!("{}", ops::fillet(&mut k, &mut b, &[half], 3.).unwrap_err());
        assert!(
            said.contains("the 3 mm fillet cannot end at (15.000, 0.000, 4.000), where the selected edge runs on smoothly into an edge that is not selected"),
            "{said}"
        );
        assert!(!said.contains("selected edges meet"), "{said}");
        let mut k = new_kernel();
        let mut b = lever(&mut k)?;
        let both: Vec<_> = junction(&k, &mut b)?.iter().map(|e| e.id).collect();
        ops::fillet(&mut k, &mut b, &both, 3.)?;
        Ok(())
    });
}

/// A fillet larger than the step it runs up: refused in words that say it does not fit and how
/// wide the face beside the edges is (the kernel itself fails at the corner where the two
/// halves meet).
#[test]
fn a_fillet_larger_than_the_step_beside_it_is_refused_in_words_that_say_so() {
    run(|| {
        let mut k = new_kernel();
        let mut b = lever_with_step(&mut k, 3.)?;
        let both: Vec<_> = query::edges(&k, &mut b)?
            .into_iter()
            .filter(|e| (e.mid[2] - 4.).abs() < 1e-7 && ((e.mid[0] * e.mid[0] + e.mid[1] * e.mid[1]).sqrt() - 15.).abs() < 1e-6 && e.mid[0] > 0.)
            .map(|e| e.id)
            .collect();
        assert_eq!(both.len(), 2, "the junction's two halves");
        let said = format!("{}", ops::fillet(&mut k, &mut b, &both, 4.).unwrap_err());
        assert!(said.contains("the 4 mm fillet does not fit: a face beside the selected edges is 3 mm wide, narrower than that"), "{said}");
        Ok(())
    });
}
