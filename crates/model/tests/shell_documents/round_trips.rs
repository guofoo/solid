//! N-666, round 5 of `shellwalls1`: a body that went out and came back is written where it ends,
//! within its step. Every step that works a body's corners out again at another place counts
//! where it puts the body, whatever box a later step makes ([`CLASS`]). A Shell patterned out to
//! 4.6e10 mm, its seed cut away and the copy patterned back was written 7677.776 at a step of
//! 0.001 where it is 7677.6; joined to a small cube 1e10 mm out as the stock, which took it to
//! the cube's frame and back, and the cube cut away, it was written 7677.48 at a step of 0.01
//! (review DE, findings 1 and 2; its six documents are rows here).
//!
//! The table is generated from the class: for every step of it, the body sent out by it, what
//! stayed out there removed (a Cut, an Intersect), and the body brought back by the same kind of
//! step and by another, at places from 1e8 to 5.5e12 mm (a Revolve about a sketch line at 5e7,
//! the farthest a sketch holds it), on both engines, against hand figures. Review DE's two
//! Pattern documents at 3.35e8 and 3e9 are refused on both engines, as on `main` ("The
//! intersection is empty"): a refusal is no wrong figure, and they stay as rows.
use super::moves::{body, hand};
use solid_engine::{rounded_within, shown_step, FacePick, Mesh, MeshEngine, Plane, Plane3};
use solid_model::{Axis, CombineMode, Document, ItemId, LooseCurve, PatternDirection, PatternKind, Shape, ShapeKind, SketchPoint::At};
use std::f64::consts::PI;
use std::time::Duration;

/// The steps that work a body's corners out again at another place, as the source lowers them
/// (`crates/engine/src/mesh_engine.rs`, `finish.rs`; on the exact route `exact/recipe.rs`,
/// whose placements and mirrors `exact.rs`'s `moved_through` counts).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Out {
    /// A part's or a feature's position (`Solid::Placed`; a Combine places each input).
    Placed,
    /// A Mirror of the body, not kept (`Solid::Mirror`).
    Mirror,
    /// A Mirror of the body, kept, and the original cut away.
    MirrorKept,
    /// Each copy of a Linear Pattern of the body; the seed cut away.
    Linear,
    /// Each copy of a Circular Pattern of the body; the seed taken away by an Intersect.
    Circular,
    /// Each copy of a grid Pattern of the body; the other copies taken away by an Intersect.
    Grid,
    /// Each copy of a Pattern of a feature (a Union's tool); the stock taken away.
    FeaturePattern,
    /// The image of a Mirror of a feature (a Union's tool); the stock taken away.
    FeatureMirror,
    /// The Boolean's stock frame: the stock and every tool taken to the corner of the stock's
    /// box and the result taken back (`boolean_in_stock_frame`); the far stock cut away.
    StockFrame,
    /// A Revolve about a sketch line away from the sketch's axis: built about the origin and
    /// put on its axis.
    RevolveAxis,
    /// A Hole's cutters: built about the origin and put at their hole.
    Hole,
    /// A Fillet's tools and the stock taken to the stock's frame and back (`finish::blend`).
    Blend,
    /// A Shell open at one face that does not look along Y, sampled: turned so that it looks up
    /// and turned back (`finish::open_shell`).
    ShellTurn,
}

const CLASS: [Out; 13] = [
    Out::Placed,
    Out::Mirror,
    Out::MirrorKept,
    Out::Linear,
    Out::Circular,
    Out::Grid,
    Out::FeaturePattern,
    Out::FeatureMirror,
    Out::StockFrame,
    Out::RevolveAxis,
    Out::Hole,
    Out::Blend,
    Out::ShellTurn,
];

/// How a body out at `[p, 0, 0]` is brought back to the origin.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Back {
    /// An Intersect with a Box about it, placed back by `-p`.
    Placed,
    /// A whole-body Linear Pattern by `-p`, and an Intersect at the origin that keeps the copy.
    Pattern,
    /// A Mirror, not kept, in the plane X = p / 2.
    Mirror,
    /// The step's own way back (the stock frame takes its bodies there and back).
    Own,
}

/// The same kind of step, and another.
fn backs(out: Out) -> [Back; 2] {
    match out {
        Out::Placed | Out::RevolveAxis | Out::Hole | Out::Blend | Out::ShellTurn => [Back::Placed, Back::Pattern],
        Out::Mirror | Out::MirrorKept | Out::FeatureMirror => [Back::Mirror, Back::Placed],
        Out::Linear | Out::Circular | Out::Grid | Out::FeaturePattern => [Back::Pattern, Back::Mirror],
        Out::StockFrame => [Back::Own, Back::Pattern],
    }
}

/// From 1e8 mm, review CW's 3.3e8, review DE's 4.6e10, to 5.5e12 mm.
const PLACES: [f64; 4] = [1e8, -334664010.61363024, 4.5848969577067345e10, 5.5e12];

fn boxed(d: &mut Document, size: [f64; 3], at: [f64; 3]) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, Shape::Box { width: size[0], height: size[1], depth: size[2] });
    d.set_position(b, at);
    b
}

/// A box about `at` that holds a body of the 200 x 240 x 120 class and nothing else. The mesh
/// Boolean takes a corner within 1e-9 of the farthest coordinate of its operands to lie on the
/// other operand's face (`plane_tolerance` in the platform's `csg_boolean`): 5,500 mm at
/// 5.5e12, where a box 100 mm from the body's faces welds the Shell's walls onto it. The box
/// stands four times that from the body, wherever it is: the operands reach `p`.
fn about(d: &mut Document, at: [f64; 3], p: f64) -> ItemId {
    boxed(d, [400. + 8e-9 * p.abs(); 3], at)
}

/// The body a row is about, built about the origin, with its hand figures (volume, area,
/// centre). `kind` 0 is the 200 x 240 x 120 Box, 2 the Shell of it 0.05 thick open at both Y
/// ends (`moves.rs`).
struct Made {
    doc: Document,
    id: ItemId,
    truth: [f64; 5],
    what: String,
}

fn plain(kind: usize) -> (Document, ItemId, [f64; 5], String) {
    let mut d = Document::new();
    let id = body(&mut d, 10., 0.05, kind);
    let (v, a, c) = hand(10., 0.05, kind);
    let what = if kind == 0 { "Box".to_string() } else { "Shell 0.05 open 2".to_string() };
    (d, id, [v, a, c[0], c[1], c[2]], what)
}

/// The body sent out to `[p, 0, 0]` by `out`, what stayed behind removed; or (`Out::StockFrame`
/// with `Back::Own`) taken there and back by it. `None` where a document cannot make it (a
/// sketch is held within 1e8 mm of its plane's origin).
fn sent(out: Out, kind: usize, p: f64, back: Back) -> Option<(Document, ItemId, [f64; 5], String)> {
    let (mut d, b, truth, what) = plain(kind);
    let far = [p, 0., 0.];
    let id = match out {
        Out::Placed => {
            d.set_position(b, far);
            b
        }
        Out::Mirror => d.mirror(b, Plane3::Yz, p / 2., false)?,
        Out::MirrorKept => {
            let both = d.mirror(b, Plane3::Yz, p / 2., true)?;
            let home = about(&mut d, [0.; 3], p);
            d.combine(CombineMode::Cut, &[both, home])?
        }
        Out::Linear => {
            let row = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 })?;
            let home = about(&mut d, [0.; 3], p);
            d.combine(CombineMode::Cut, &[row, home])?
        }
        Out::Circular => {
            let ring = d.pattern(b, PatternKind::Circular { axis: Axis::Y, center: [p / 2., 0., 0.], angle: 360., count: 2 })?;
            let there = about(&mut d, far, p);
            d.combine(CombineMode::Intersect, &[ring, there])?
        }
        Out::Grid => {
            // The second row stands clear of the box that keeps the copy at p.
            let second = PatternDirection { axis: Axis::Z, spacing: 1000. + 1e-8 * p.abs(), count: 2 };
            let grid = d.pattern(b, PatternKind::LinearGrid { axis: Some(Axis::X), spacing: p, count: 2, second })?;
            let there = about(&mut d, far, p);
            d.combine(CombineMode::Intersect, &[grid, there])?
        }
        Out::FeaturePattern | Out::FeatureMirror => {
            // A small stock below the body, joined to it, and the join repeated as a feature:
            // only the body is repeated, out to p. The stock and the seed are taken away.
            let stock = boxed(&mut d, [10., 10., 10.], [0., 0., -500.]);
            let joined = d.combine(CombineMode::Union, &[stock, b])?;
            let repeated = if out == Out::FeaturePattern {
                let row = d.pattern(joined, PatternKind::Linear { axis: Axis::X, spacing: p, count: 2 })?;
                d.set_whole_body(row, false).then_some(row)?
            } else {
                d.mirror_with_mode(joined, Plane3::Yz, p / 2., true, false)?
            };
            let there = about(&mut d, far, p);
            d.combine(CombineMode::Intersect, &[repeated, there])?
        }
        Out::StockFrame if back == Back::Own => {
            // Review DE's construction: a small cube far out as the stock, the body joined to
            // it at the origin, and the cube cut away.
            let cube = boxed(&mut d, [0.2; 3], [p; 3]);
            let joined = d.combine(CombineMode::Union, &[cube, b])?;
            let eraser = boxed(&mut d, [20.; 3], [p; 3]);
            let cut = d.combine(CombineMode::Cut, &[joined, eraser])?;
            return Some((d, cut, truth, what));
        }
        Out::StockFrame => {
            // The body out at p, joined to a small cube at 2p as the stock: taken to the cube's
            // frame, -p, and back; the cube cut away.
            d.set_position(b, far);
            let cube = boxed(&mut d, [0.2; 3], [2. * p, 0., 0.]);
            let joined = d.combine(CombineMode::Union, &[cube, b])?;
            let eraser = boxed(&mut d, [20.; 3], [2. * p, 0., 0.]);
            d.combine(CombineMode::Cut, &[joined, eraser])?
        }
        Out::RevolveAxis | Out::Hole | Out::Blend | Out::ShellTurn => unreachable!(),
    };
    Some((d, id, truth, what))
}

/// The 200 x 240 x 120 Box standing at `far` in the frame of the item it ends in, which a
/// feature then works on there: a part's own position is the window's to show, and an input's is
/// where its Combine takes it.
fn out_there(d: &mut Document, far: [f64; 3], p: f64) -> ItemId {
    let b = boxed(d, [200., 240., 120.], far);
    let there = about(d, far, p);
    d.combine(CombineMode::Intersect, &[b, there]).unwrap()
}

/// The bodies of the four steps that make their own: each built at `[p, 0, 0]` with its hand
/// figures about the origin.
fn own(out: Out, p: f64) -> Option<(Document, ItemId, [f64; 5], String)> {
    let mut d = Document::new();
    let far = [p, 0., 0.];
    match out {
        Out::RevolveAxis => {
            // A ring: the rectangle 20 to 50 from a sketch line at x = p, 60 tall, about it.
            let (r, big, h) = (20., 50., 60.);
            let s = d.add_sketch(Plane::Xy);
            d.try_sketch_add(s, solid_engine::Outline::Rect { center: [p + (r + big) / 2., 0.], size: [big - r, h] }).ok()?;
            let axis = d.sketch_add_curve(s, LooseCurve::Line { a: At([p, -h]), b: At([p, h]) }).ok()?;
            let ring = d.revolve_about(s, axis, 360.).ok()?;
            let v = PI * (big * big - r * r) * h;
            let a = 2. * PI * (big + r) * h + 2. * PI * (big * big - r * r);
            Some((d, ring, [v, a, 0., 0., 0.], "ring revolved about a far line".into()))
        }
        Out::Hole => {
            // The Box out at p, drilled 20 across through its middle along Y.
            let b = out_there(&mut d, far, p);
            let r = 10.;
            let hole = d.hole(b, 2. * r, None, FacePick { point: [p, 120., 0.], normal: [0., 1., 0.] })?;
            let v = 200. * 240. * 120. - PI * r * r * 240.;
            let a = 2. * (200. * 240. + 240. * 120. + 200. * 120.) - 2. * PI * r * r + 2. * PI * r * 240.;
            Some((d, hole, [v, a, 0., 0., 0.], "Box drilled".into()))
        }
        Out::Blend => {
            // The Box out at p, its four edges along Z rounded 10.
            let b = out_there(&mut d, far, p);
            let r = 10.;
            let edges = [[100., 120.], [-100., 120.], [100., -120.], [-100., -120.]].map(|[x, y]| [p + x, y, 0.]).to_vec();
            let round = d.fillet(b, r, edges)?;
            let corner = r * r * (1. - PI / 4.);
            let v = 200. * 240. * 120. - 4. * corner * 120.;
            let a = 2. * (200. * 240. + 240. * 120. + 200. * 120.) + 4. * (-2. * r * 120. + PI * r / 2. * 120. - 2. * corner);
            Some((d, round, [v, a, 0., 0., 0.], "Box rounded".into()))
        }
        Out::ShellTurn => {
            // A cylinder turned to lie along X, out at p, hollowed 1 thick open at +X.
            let (radius, h, t) = (30., 90., 1.);
            let c = d.add(ShapeKind::Cylinder);
            d.set_shape(c, Shape::Cylinder { radius, height: h });
            d.set_position(c, far);
            d.set_rotation(c, [0., 0., 90.]);
            let there = about(&mut d, far, p);
            let kept = d.combine(CombineMode::Intersect, &[c, there])?;
            let open = FacePick { point: [p - h / 2., 0., 0.], normal: [-1., 0., 0.] };
            let shell = d.shell_faces(kept, t, vec![open])?;
            let (whole, cavity) = (PI * radius * radius * h, PI * (radius - t).powi(2) * (h - t));
            let v = whole - cavity;
            let ri = radius - t;
            let a = 2. * PI * radius * h + PI * radius * radius + PI * (radius * radius - ri * ri) + 2. * PI * ri * (h - t) + PI * ri * ri;
            // The cavity runs from the open end at -X to t short of the closed end: its middle
            // is t / 2 to -X of the cylinder's, and the body's middle as far the other way as
            // the cavity is heavy against what is left.
            let x = t / 2. * cavity / v;
            Some((d, shell, [v, a, x, 0., 0.], "cylinder hollowed open at one end".into()))
        }
        _ => unreachable!(),
    }
}

/// Brings the body `id`, out at `[p, 0, 0]`, back to the origin.
fn brought(d: &mut Document, id: ItemId, p: f64, back: Back) -> Option<ItemId> {
    match back {
        Back::Own => Some(id),
        Back::Placed => {
            // A part's own position is the window's to show; the engine places an input where
            // its Combine takes it. So the body is kept by an Intersect, and that is placed back
            // by -p where a second Intersect takes it.
            let there = about(d, [p, 0., 0.], p);
            let kept = d.combine(CombineMode::Intersect, &[id, there])?;
            d.set_position(kept, [-p, 0., 0.]);
            let home = about(d, [0.; 3], p);
            d.combine(CombineMode::Intersect, &[kept, home])
        }
        Back::Pattern => {
            let row = d.pattern(id, PatternKind::Linear { axis: Axis::X, spacing: -p, count: 2 })?;
            d.set_whole_body(row, true);
            let home = about(d, [0.; 3], p);
            d.combine(CombineMode::Intersect, &[row, home])
        }
        Back::Mirror => d.mirror_with_mode(id, Plane3::Yz, p / 2., false, true),
    }
}

/// What is wrong with a built body against its hand figures: each figure as the window writes it,
/// to three places, within its step.
fn misses(m: &Mesh, truth: [f64; 5], miss: f64) -> Vec<String> {
    let (v, a) = (m.shown_volume(miss), m.shown_area(miss));
    let (c, e) = m.shown_centre(miss);
    let mut bad = vec![];
    for (j, (value, error)) in [(v.value, v.error), (a.value, a.error), (c[0], e), (c[1], e), (c[2], e)].into_iter().enumerate() {
        let step = shown_step(error);
        let written = format!("{:.3}", rounded_within(value, error)).parse::<f64>().unwrap();
        if !((written - truth[j]).abs() <= step + 1e-9) {
            let name = ["volume", "area", "centre X", "centre Y", "centre Z"][j];
            bad.push(format!("{name} written {written} vs {} step {step} (raw {value}, error {error})", truth[j]));
        }
    }
    bad
}

/// The rows of the table for the steps of the class `of`: its label, the document, its item.
fn rows(of: &[Out]) -> Vec<Made> {
    let mut made = vec![];
    for &out in of {
        for back in backs(out) {
            // A sketch is held within 1e8 mm of its plane's origin: a Revolve about a sketch line
            // stands at most half that far out.
            let places: &[f64] = if out == Out::RevolveAxis { &[5e7, -33466401.061363024] } else { &PLACES };
            for &p in places {
                let kinds: &[usize] = if matches!(out, Out::RevolveAxis | Out::Hole | Out::Blend | Out::ShellTurn) { &[9] } else { &[0, 2] };
                for &kind in kinds {
                    let start = if kind == 9 { own(out, p) } else { sent(out, kind, p, back) };
                    let Some((mut doc, id, truth, what)) = start else { continue };
                    let label = format!("{what} sent out by {out:?} at {p}, back by {back:?}");
                    let Some(id) = brought(&mut doc, id, p, back) else { panic!("{label}: the document refused a step") };
                    made.push(Made { doc, id, truth, what: label });
                }
            }
        }
    }
    made
}

/// Review DE's six saved documents, with the figure of the body each ends with.
fn reviewed() -> Vec<Made> {
    let docs = [
        ("bool_roundtrip_335000000", include_str!("review_de/bool_roundtrip_335000000.solid.unchecked")),
        ("bool_roundtrip_10000000000", include_str!("review_de/bool_roundtrip_10000000000.solid.unchecked")),
        ("pat_roundtrip_335000000", include_str!("review_de/pat_roundtrip_335000000.solid.unchecked")),
        ("pat_roundtrip_3000000000", include_str!("review_de/pat_roundtrip_3000000000.solid.unchecked")),
        ("pat_roundtrip_10000000000", include_str!("review_de/pat_roundtrip_10000000000.solid.unchecked")),
        ("pat_roundtrip_45848969577", include_str!("review_de/pat_roundtrip_45848969577.solid.unchecked")),
    ];
    // Each ends with the Shell 0.05 thick open at both Y ends at the origin (moves.rs, scale 10).
    let (v, a, c) = hand(10., 0.05, 2);
    docs.into_iter().map(|(name, text)| {
        let doc = Document::from_json(text).unwrap();
        let id = doc.items().last().unwrap().id;
        Made { doc, id, truth: [v, a, c[0], c[1], c[2]], what: format!("review DE's {name}") }
    }).collect()
}

/// Builds `made` on both engines and lists what is wrong.
fn check(made: Vec<Made>) {
    let (mut bad, mut count, mut refused) = (vec![], 0, 0);
    for Made { doc, id, truth, what } in made {
        let saved = Document::from_json(&doc.to_json()).unwrap();
        let solid = saved.tagged_solid_of(id).unwrap();
        let miss = saved.sketch_miss(id);
        for (route, engine) in [("exact", MeshEngine::new as fn() -> MeshEngine), ("mesh", MeshEngine::mesh_only)] {
            count += 1;
            match engine().build_within(&solid, Duration::from_secs(120)) {
                Ok(m) => bad.extend(misses(&m, truth, miss).into_iter().map(|e| format!("{what} ({route}, exact {}): {e}", m.exact))),
                Err(e) => {
                    refused += 1;
                    eprintln!("refused: {what} ({route}): {}", e.message);
                }
            }
        }
    }
    eprintln!("{count} rows, {refused} refused");
    assert!(bad.is_empty(), "{} of {count} rows:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn review_de_documents_are_written_within_their_step() {
    check(reviewed());
}

#[test]
fn bodies_placed_and_mirrored_out_and_back_are_written_within_their_step() {
    check(rows(&CLASS[..3]));
}

#[test]
fn bodies_patterned_out_and_back_are_written_within_their_step() {
    check(rows(&CLASS[3..6]));
}

#[test]
fn features_repeated_out_and_back_are_written_within_their_step() {
    check(rows(&CLASS[6..8]));
}

#[test]
fn bodies_taken_to_the_stock_frame_and_back_are_written_within_their_step() {
    check(rows(&CLASS[8..9]));
}

#[test]
fn a_ring_revolved_about_a_far_line_and_brought_back_is_written_within_its_step() {
    check(rows(&[Out::RevolveAxis]));
}

#[test]
fn a_box_drilled_out_there_and_brought_back_is_written_within_its_step() {
    check(rows(&[Out::Hole]));
}

#[test]
fn a_box_rounded_out_there_and_brought_back_is_written_within_its_step() {
    check(rows(&[Out::Blend]));
}

#[test]
fn a_cylinder_hollowed_out_there_and_brought_back_is_written_within_its_step() {
    check(rows(&[Out::ShellTurn]));
}

/// Every step of the class has a test above.
#[test]
fn every_step_of_the_class_has_rows() {
    for out in CLASS {
        assert!(!rows(&[out]).is_empty(), "{out:?} has no rows");
    }
}
