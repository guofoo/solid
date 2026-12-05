//! Ruling I: the curve under the pointer is the curve clicked, whatever its kind. A table:
//! the kind of the nearest curve by the kind of the next by whether the next is inside the
//! pick distance.
use super::*;
use solid_engine::Segment;
use solid_model::{LooseCurve, SketchPoint::At};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Drawing,
    Construction,
}

fn add(s: &mut State, id: ItemId, kind: Kind, a: [f64; 2], b: [f64; 2]) -> u32 {
    match kind {
        Kind::Drawing => s.doc.sketch_add_path(id, a, &[Segment::Line { to: b }], &[]).unwrap()[0],
        Kind::Construction => s.doc.sketch_add_curve(id, LooseCurve::Line { a: At(a), b: At(b) }).unwrap(),
    }
}

#[test]
fn the_nearest_curve_is_the_one_clicked_whatever_its_kind() {
    let reach = 1.;
    let mut failed = Vec::new();
    let mut count = 0;
    for nearest in [Kind::Drawing, Kind::Construction] {
        for next in [Kind::Drawing, Kind::Construction] {
            for inside in [true, false] {
                count += 1;
                let mut s = State::default();
                s.new_sketch(Plane::Xy);
                let id = s.inputs().rows()[0];
                // A drawn cutter across both, so that either could be cut.
                add(&mut s, id, Kind::Drawing, [5., -5.], [5., 5.]);
                let a = add(&mut s, id, nearest, [-20., 0.], [20., 0.]);
                let y = if inside { 0.6 } else { 3. };
                let b = add(&mut s, id, next, [-20., y], [20., y]);
                s.edit_sketch();
                let before = s.doc.to_json();
                let answer = s.trim_at([-10., 0.05], reach);
                let name = s.doc.sketch_curve_name(id, a).unwrap();
                let ok = match nearest {
                    Kind::Construction => {
                        answer == format!("{name} is construction geometry: it marks where Trim cuts and is not cut itself. Click a drawing curve to trim.")
                            && s.doc.to_json() == before
                    }
                    Kind::Drawing => {
                        let g = s.doc.sketch_geometry(id).unwrap();
                        let length = |k: u32| {
                            let (p, q) = g.curves.iter().find(|c| c.0 == k).unwrap().1.ends().unwrap();
                            let at = |p: u32| g.points.iter().find(|r| r.0 == p).unwrap().1;
                            (at(q)[0] - at(p)[0]).abs()
                        };
                        answer.starts_with(&format!("Trimmed {name} ")) && (length(a) - 15.).abs() < 1e-9 && (length(b) - 40.).abs() < 1e-9
                    }
                };
                if !ok {
                    failed.push(format!("nearest {nearest:?}, next {next:?} {}: {answer}", if inside { "inside" } else { "outside" }));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{} of {count} cells failed:\n{}", failed.len(), failed.join("\n"));
}
