//! N-650, round 4 of `shellwalls1`: a body that a construction puts somewhere else has its
//! corners worked out again where it lands, and they round to the doubles there. Each of the
//! constructions that put a body somewhere else (`Solid::Placed`, which a Combine makes of each
//! input; `Solid::Pattern`'s copies; `Solid::Mirror`, kept or not) is held here through a
//! document, with a flat Shell and with a Box that is not one, against hand figures, where it
//! lands far out and where it is brought back to the origin. A Shell
//! built at the origin, moved 3.3e8 mm out and joined to a 1 mm Box 1.5 mm beside it was
//! written 7678.602 at a step of 0.001 where the body is 7678.6 (review CW, finding 2).
use solid_engine::{rounded_within, shown_step, Mesh, MeshEngine, Plane3};
use solid_model::{Axis, CombineMode, Document, FacePick, ItemId, PatternKind, Shape, ShapeKind};
use std::time::Duration;

/// The Box of the app's `walls.rs`, 20 x 24 x 12 a unit, about its middle at the origin:
/// shelled `t` with both Y ends open, and +X as well where `n` is 3; a whole Box where `n` is 0.
pub(super) fn body(d: &mut Document, g: f64, t: f64, n: usize) -> ItemId {
    let i = d.add(ShapeKind::Box);
    d.set_shape(i, Shape::Box { width: 20. * g, height: 24. * g, depth: 12. * g });
    d.set_position(i, [0.; 3]);
    if n == 0 {
        return i;
    }
    let faces = [
        FacePick { point: [2. * g, 12. * g, 2. * g], normal: [0., 1., 0.] },
        FacePick { point: [2. * g, -12. * g, 2. * g], normal: [0., -1., 0.] },
        FacePick { point: [10. * g, -1. * g, 2. * g], normal: [1., 0., 0.] },
    ];
    d.shell_faces(i, t, faces[..n].to_vec()).unwrap()
}

/// Its volume, area and centre about its middle. Open at both Y ends a section is
/// S = 2t(W + D) - 4t² and the area 2S + H(4W + 4D - 8t); open at +X as well S = t(2W + D - 2t),
/// the area 2S + H(4W + 2D - 2t) and the centre (t/2)(W - t)(D - 2t)/S to -X. Expanded so that
/// nothing cancels.
pub(super) fn hand(g: f64, t: f64, n: usize) -> (f64, f64, [f64; 3]) {
    let (w, h, d) = (20. * g, 24. * g, 12. * g);
    match n {
        0 => (w * h * d, 2. * (w * h + h * d + w * d), [0.; 3]),
        2 => {
            let s = 2. * t * (w + d) - 4. * t * t;
            (h * s, 2. * s + h * (4. * w + 4. * d - 8. * t), [0.; 3])
        }
        _ => {
            let s = t * (2. * w + d - 2. * t);
            (h * s, 2. * s + h * (4. * w + 2. * d - 2. * t), [-(t / 2.) * (w - t) * (d - 2. * t) / s, 0., 0.])
        }
    }
}

/// Bodies apart, each a hand figure moved to its place: the volume, area and centre together.
fn together(parts: &[((f64, f64, [f64; 3]), [f64; 3])]) -> [f64; 5] {
    let volume: f64 = parts.iter().map(|((v, ..), _)| v).sum();
    let area: f64 = parts.iter().map(|((_, a, _), _)| a).sum();
    let centre = [0, 1, 2].map(|k| parts.iter().map(|((v, _, c), at)| v * (c[k] + at[k])).sum::<f64>() / volume);
    [volume, area, centre[0], centre[1], centre[2]]
}

/// What is wrong with a built body against its hand figures: each figure as the window writes
/// it within its step, and no coordinate written finer than the doubles at its place.
pub(super) fn misses(m: &Mesh, truth: [f64; 5]) -> Vec<String> {
    println!("HAND\t{}\t{}",truth[0],truth[1]);
    let (v, a) = (m.shown_volume(0.), m.shown_area(0.));
    let (c, e) = m.shown_centre(0.);
    let mut bad = vec![];
    for (j, (value, error)) in [(v.value, v.error), (a.value, a.error), (c[0], e), (c[1], e), (c[2], e)].into_iter().enumerate() {
        let step = shown_step(error);
        let written = format!("{:.3}", rounded_within(value, error)).parse::<f64>().unwrap();
        let name = ["volume", "area", "centre X", "centre Y", "centre Z"][j];
        if !((written - truth[j]).abs() <= step + 1e-9) {
            bad.push(format!("{name} written {written} vs {} step {step} (raw {value}, error {error})", truth[j]));
        }
        let apart = f64::from_bits(value.abs().to_bits() + 1) - value.abs();
        if j >= 2 && step < apart {
            bad.push(format!("{name} written to {step} where the doubles are {apart} apart"));
        }
    }
    bad
}

/// Out to where the doubles are a thousandth apart: 1e7 mm, review CW's 3.3e8 and 4.6e10, and
/// 5.5e12 mm on every axis.
const PLACES: [f64; 5] = [1e7, -334664010.61363024, 458489695.77067345, 4.5848969577067345e10, 5.5e12];

#[test]
fn bodies_put_elsewhere_are_written_within_their_step_where_they_land() {
    let mut bad = vec![];
    let mut rows = 0;
    for g in [10., 1000.] {
        for (t, n) in [(0.05, 0), (0.05, 2), (0.05, 3), (0.5, 3)] {
            let one = hand(g, t, n);
            let what = if n == 0 { "Box".to_string() } else { format!("Shell {t} open {n}") };
            for p in PLACES {
                let mut made: Vec<(String, Document, ItemId, [f64; 5])> = vec![];
                // Moved, then joined to a 1 mm Box 1.5 mm beside it: the Combine places both.
                let mut d = Document::new();
                let b = body(&mut d, g, t, n);
                d.set_position(b, [p; 3]);
                let cube = d.add(ShapeKind::Box);
                d.set_shape(cube, Shape::Box { width: 1., height: 1., depth: 1. });
                let beside = [p + 10. * g + 2., p, p];
                d.set_position(cube, beside);
                let joined = d.combine(CombineMode::Union, &[b, cube]).unwrap();
                made.push(("moved and joined".into(), d, joined, together(&[(one, [p; 3]), ((1., 6., [0.; 3]), beside)])));
                // A Pattern whose one copy stands at p along X.
                let mut d = Document::new();
                let b = body(&mut d, g, t, n);
                let row = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 }).unwrap();
                made.push(("patterned".into(), d, row, together(&[(one, [0.; 3]), (one, [p, 0., 0.])])));
                // A Mirror that keeps the body, in the plane X = p / 2.
                let mut d = Document::new();
                let b = body(&mut d, g, t, n);
                let kept = d.mirror(b, Plane3::Yz, p / 2., true).unwrap();
                let image = (one.0, one.1, [-one.2[0], one.2[1], one.2[2]]);
                made.push(("mirrored and kept".into(), d, kept, together(&[(one, [0.; 3]), (image, [p, 0., 0.])])));
                // Rounded out there and brought back: placed at p along X and mirrored, not
                // kept, in the plane X = p / 2; and mirrored out to p and back again. Where it
                // ends the doubles are fine, and only what put it out there can say how its
                // corners were rounded.
                let mut d = Document::new();
                let b = body(&mut d, g, t, n);
                d.set_position(b, [p, 0., 0.]);
                let back = d.mirror(b, Plane3::Yz, p / 2., false).unwrap();
                made.push(("placed out and mirrored back".into(), d, back, together(&[(image, [0.; 3])])));
                let mut d = Document::new();
                let b = body(&mut d, g, t, n);
                let there = d.mirror(b, Plane3::Yz, p / 2., false).unwrap();
                let back = d.mirror(there, Plane3::Yz, p / 2., false).unwrap();
                made.push(("mirrored out and back".into(), d, back, together(&[(one, [0.; 3])])));
                for (how, d, id, truth) in made {
                    let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(id).unwrap();
                    for (route, engine) in [("exact", MeshEngine::new as fn() -> MeshEngine), ("mesh", MeshEngine::mesh_only)] {
                        let label = format!("{what} scale {g} {how} at {p} ({route})");
                        rows += 1;
                        match engine().logged(&solid, Duration::from_secs(120)) {
                            Ok(m) => bad.extend(misses(&m, truth).into_iter().map(|e| format!("{label}: {e}"))),
                            Err(e) => bad.push(format!("{label}: refused, {}", e.message)),
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} of {rows} rows:\n{}", bad.len(), bad.join("\n"));
}

/// N-666 and N-657. The move rounds the coordinates it changes at their
/// destination. The integral also counts four roundings at the final reach.
/// This costs the distant Box and the Pattern one decimal. The step alone
/// can no longer distinguish charging one copy from adding every path.
#[test]
fn a_moved_exact_body_pays_for_its_move_and_not_for_its_size() {
    use solid_engine::{FacePick, Outline, Plane, Segment, Solid};
    let placed = |s: Solid, at: [f64; 3]| Solid::Placed { solid: Box::new(s), position: at, rotation: [0.; 3] };
    let g = 100.;
    let (x, y, h, c) = (40. * g, 30. * g, 20. * g, 20. * g);
    let points = [[-x, -y], [x, -y], [x, -y + c], [0., -y + c], [0., y], [-x, y]];
    let profile = solid_engine::Profile { outlines: vec![Outline::Path { start: points[0], segments: points[1..].iter().map(|&to| Segment::Line { to }).collect() }] };
    let l = Solid::Extrude { profile, plane: Plane::Xy, height: 2. * h, both: true };
    let at = [12345.678, -2345.6, 777.7];
    // Review DE's form: shelled where it was placed, open at its top.
    let t = 0.057;
    let shelled = Solid::Shell { solid: Box::new(placed(l, at)), thickness: t, open: vec![FacePick { point: [-x / 2. + at[0], at[1], h + at[2]], normal: [0., 0., 1.] }] };
    // The L has area 32 m² and perimeter 28 m. Above its floor the
    // wall strips overlap at five outer corners and leave one inner corner.
    let l_volume = 32_000_000. * t + (28_000. * t - 4. * t * t) * (4000. - t);
    // Bottom, rim and inner floor together have twice the footprint.
    // The inset loses 8t of perimeter. Place and Shell each round all
    // three coordinates once, in addition to the integral at this reach.
    let l_area = 2. * 32_000_000. + 28_000. * 4000. + (28_000. - 8. * t) * (4000. - t);
    let end = [at[0].abs() + x, at[1].abs() + y, at[2].abs() + h];
    let corner = end.iter().map(|v| v * v).sum::<f64>().sqrt();
    let l_allowance = f64::EPSILON * (4. * end[0] + corner) * l_area;
    let copies = Solid::Pattern { solid: Box::new(Solid::Box { size: [200., 240., 120.] }), step: solid_engine::PatternStep::Linear([3000., 0., 0.]), count: 32 };
    let rows = [
        ("4 m Box moved 100 mm", placed(Solid::Box { size: [4000.; 3] }, [100., 0., 0.]), 6.4e10, 0.001),
        ("2 m Box moved 100 m", placed(Solid::Box { size: [2000.; 3] }, [1e5, 0., 0.]), 8e9, 0.01),
        ("8 x 6 x 4 m L shelled 0.057 where it was moved 12.3 m", shelled, l_volume, shown_step(l_allowance)),
        ("32 Boxes 3 m apart", copies, 32. * 5760000., 0.01),
    ];
    let mut bad = vec![];
    for (what, solid, hand, expected) in rows {
        let m = MeshEngine::new().logged(&solid, Duration::from_secs(120)).unwrap_or_else(|e| panic!("{what}: {}", e.message));
        println!("HAND\t{hand}\t-\t{what}");
        let v = m.shown_volume(0.);
        let step = shown_step(v.error);
        let written = rounded_within(v.value, v.error);
        if matches!(solid, Solid::Shell { .. }) && (v.error - l_allowance).abs() > 1e-12 * l_allowance {
            bad.push(format!("{what}: error {} expected {l_allowance} at step {step}", v.error));
        }
        if matches!(solid, Solid::Pattern { .. }) {
            // The last copy ends at 31 pitches plus half a box along X.
            // Its translation rounds on that axis only, at most half ε.
            let reach = 31. * 3000. + 100.;
            let area = 32. * 2. * (200. * 240. + 240. * 120. + 120. * 200.);
            let allowance = (4. + 0.5) * f64::EPSILON * reach * area;
            if (v.error - allowance).abs() > 1e-12 * allowance {
                bad.push(format!("{what}: error {} expected {allowance} at step {step}", v.error));
            }
        }
        if !m.exact || step != expected || (written - hand).abs() > step {
            bad.push(format!("{what}: exact {} written {written} step {step} expected step {expected} (hand {hand}, error {})", m.exact, v.error));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

use crate::Record as _;
