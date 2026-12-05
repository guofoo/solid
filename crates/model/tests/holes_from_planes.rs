//! v0.32: a Hole at a point on a plane away from the part drills to the part (N-083), on a
//! flat face or a round one; Reverse Direction drills from the other side.
//!
//! The part is a tube along Z: outer radius R, bore radius RB, length L, its axis on the
//! world origin. A drill of radius r square to the axis, with its own axis a distance x0 from
//! the tube's, removes from the material between the tube's outer surface y = sqrt(R^2 - x^2)
//! and some lower bound. Over the drill's disc:
//!
//! - `S(R, r)`, the integral of sqrt(R^2 - x^2) over a disc of radius r centred on the axis,
//!   is half the volume of the Steinmetz solid of two cylinders of radii R and r that cross
//!   square to each other: S = (4R/3) [ (R^2 + r^2) E(k) - (R^2 - r^2) K(k) ], k = r/R,
//!   with K and E the complete elliptic integrals of the first and second kind (computed here
//!   by the arithmetic-geometric mean). This is the closed form used for a centred drill.
//! - Off the centre line the same integral is taken numerically, as
//!   integral over theta of 2 r^2 cos^2(theta) sqrt(R^2 - (x0 + r sin theta)^2), by Simpson's
//!   rule, and checked against the closed form at x0 = 0.
use solid_engine::{Mesh, MeshEngine, Plane};
use solid_model::{CombineMode, Document, HoleKind, HoleSpec, ItemId, Metric, PlaneSupport, ReferencePlane, Shape, ShapeKind};
use std::f64::consts::PI;
use std::sync::Arc;

const R: f64 = 20.;
const RB: f64 = 10.;
const L: f64 = 40.;

/// K(k) and E(k) by the arithmetic-geometric mean.
fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let mut c = k;
    let mut sum = c * c / 2.;
    let mut power = 1.;
    for _ in 0..40 {
        let next = ((a + b) / 2., (a * b).sqrt());
        c = (a - b) / 2.;
        power *= 2.;
        sum += power * c * c / 2.;
        (a, b) = next;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}

/// The integral of sqrt(R^2 - x^2) over a disc of radius r centred on the tube's axis (closed form).
fn steinmetz_half(big: f64, r: f64) -> f64 {
    let (k, e) = elliptic(r / big);
    4. * big / 3. * ((big * big + r * r) * e - (big * big - r * r) * k)
}

/// The integral of max(0, sqrt(R^2 - x^2) - floor) over a disc of radius r at x0 (numerical).
fn over_disc(big: f64, r: f64, x0: f64, floor: f64) -> f64 {
    let n = 200_000;
    let h = PI / n as f64;
    let f = |i: usize| {
        let t = -PI / 2. + h * i as f64;
        let x = x0 + r * t.sin();
        let top = (big * big - x * x).max(0.).sqrt();
        2. * r * r * t.cos().powi(2) * (top - floor).max(0.)
    };
    let mut sum = f(0) + f(n);
    for i in 1..n {
        sum += f(i) * if i % 2 == 1 { 4. } else { 2. };
    }
    sum * h / 3.
}

fn tube_volume() -> f64 {
    PI * (R * R - RB * RB) * L
}

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance * b.abs().max(1.)
}

struct Tube {
    doc: Document,
    tube: ItemId,
    sketch: ItemId,
    plane: ItemId,
}

/// The tube under a sketch on a plane parallel to Top at `offset` (Top's u is +X, v is -Z).
fn tube_under_plane(offset: f64, points: &[[f64; 2]]) -> Tube {
    let mut doc = Document::new();
    let outer = doc.add(ShapeKind::Cylinder);
    doc.set_shape(outer, Shape::Cylinder { radius: R, height: L });
    let inner = doc.add(ShapeKind::Cylinder);
    doc.set_shape(inner, Shape::Cylinder { radius: RB, height: L + 20. });
    for id in [outer, inner] {
        doc.set_position(id, [0.; 3]);
        doc.set_rotation(id, [90., 0., 0.]);
    }
    let tube = doc.combine(CombineMode::Cut, &[outer, inner]).unwrap();
    let plane = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset }, vec![]).unwrap();
    let sketch = doc.add_sketch_on_plane(plane).unwrap();
    for &p in points {
        doc.sketch_add_point(sketch, p, &[]).unwrap();
    }
    Tube { doc, tube, sketch, plane }
}

fn build(doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    // The app's own allowance for an exact build, in CPU time (N-081). The first five seconds
    // alone are not enough for a ball's faces on a busy machine's efficiency cores: two
    // engineers saw `up_to_next_does_not_nick_a_spherical_wall_behind_the_first` fail with
    // "Exact geometry timed out" under load and pass on rerun (N-078).
    MeshEngine::new().build_within(&doc.tagged_solid_of(id).unwrap(), std::time::Duration::from_secs(120)).map_err(|e| e.message)
}

fn exact(doc: &Document, id: ItemId) -> Arc<Mesh> {
    let body = build(doc, id).unwrap_or_else(|e| panic!("{e}"));
    assert!(body.exact, "the body should be exact");
    body
}

/// Centres (x, y, z) of the round edges of this diameter, sorted by y.
fn rims(mesh: &Mesh, diameter: f64) -> Vec<[f64; 3]> {
    let mut found: Vec<[f64; 3]> = (0..mesh.edge_info.len())
        .filter_map(|i| mesh.round_edge(i))
        .filter(|r| (r.diameter - diameter).abs() < 1e-6)
        .map(|r| r.center)
        .collect();
    found.sort_by(|a, b| a[1].total_cmp(&b[1]));
    found
}

#[test]
fn the_closed_form_and_the_numerical_integral_agree() {
    for r in [3., 5., 9.] {
        let closed = steinmetz_half(R, r);
        let numeric = over_disc(R, r, 0., 0.);
        assert!(close(closed, numeric, 1e-9), "{r}: {closed} {numeric}");
    }
    // The whole Steinmetz solid of equal radii is 16 R^3 / 3.
    assert!(close(2. * over_disc(R, R, 0., 0.), 16. * R.powi(3) / 3., 1e-6));
}

#[test]
fn an_oil_hole_from_a_plane_over_a_round_boss_drills_into_the_bore() {
    let r = 3.;
    // Through All: through the top wall, the bore and the bottom wall.
    let removed = 2. * (steinmetz_half(R, r) - steinmetz_half(RB, r));
    for offset in [R + 15., R, R / 2., 0.] {
        // Over the part, touching it, inside the wall, on the axis: it still starts outside.
        let mut t = tube_under_plane(offset, &[[0., 0.]]);
        let hole = t.doc.hole_at_sketch_points(t.tube, t.sketch, HoleSpec::default(), 2. * r, None).unwrap();
        let body = exact(&t.doc, hole);
        assert!(close(body.volume, tube_volume() - removed, 1e-7), "offset {offset}: {} {}", body.volume, tube_volume() - removed);
        // Blind 6 from where the drill meets the boss, the top of the tube.
        let blind = 6.;
        assert!(t.doc.set_hole(hole, 2. * r, Some(blind)));
        let body = exact(&t.doc, hole);
        let removed = steinmetz_half(R, r) - PI * r * r * (R - blind);
        assert!(close(body.volume, tube_volume() - removed, 1e-7), "offset {offset}: {} {}", body.volume, tube_volume() - removed);
        let floor = rims(&body, 2. * r);
        assert!(floor.iter().any(|c| (c[1] - (R - blind)).abs() < 1e-6), "{floor:?}");
        let _ = &mut t;
    }
}

#[test]
fn off_the_centre_line_the_oil_hole_enters_and_leaves_at_a_slant() {
    let r = 3.;
    let x0 = 4.;
    let t = tube_under_plane(R + 10., &[[x0, 0.]]);
    let mut doc = t.doc;
    let hole = doc.hole_at_sketch_points(t.tube, t.sketch, HoleSpec::default(), 2. * r, None).unwrap();
    let body = exact(&doc, hole);
    let removed = 2. * (over_disc(R, r, x0, 0.) - over_disc(RB, r, x0, 0.));
    assert!(close(body.volume, tube_volume() - removed, 1e-7), "{} {}", body.volume, tube_volume() - removed);
    // Blind 5 from where the axis meets the boss.
    let start = (R * R - x0 * x0).sqrt();
    assert!(doc.set_hole(hole, 2. * r, Some(5.)));
    let body = exact(&doc, hole);
    let removed = over_disc(R, r, x0, start - 5.);
    assert!(close(body.volume, tube_volume() - removed, 1e-7), "{} {}", body.volume, tube_volume() - removed);
}

#[test]
fn a_point_over_the_edge_of_the_boss_drills_with_half_the_drill_in_the_air() {
    let r = 3.;
    let x0 = R - 1.;
    let t = tube_under_plane(R + 10., &[[x0, 0.]]);
    let hole = t.doc.clone_for_test().hole_at(t.tube, t.sketch, 2. * r);
    let body = exact(&hole.0, hole.1);
    // The bore is far from the drill; the drill takes the boss's side through and through.
    let removed = 2. * over_disc(R, r, x0, 0.);
    assert!(close(body.volume, tube_volume() - removed, 1e-6), "{} {}", body.volume, tube_volume() - removed);

    // Past the side, with another point over the part: the axis misses the part, but the
    // drill's rim takes the boss's side, so it is drilled from where it was put (the ruling on
    // hole3's reviews: what a drill has to remove is decided by its cut, not by its axis), and
    // nothing is left out.
    let t = tube_under_plane(R + 10., &[[0., 0.], [R + 1., 0.]]);
    let (doc, hole) = t.doc.clone_for_test().hole_at(t.tube, t.sketch, 2. * r);
    let body = exact(&doc, hole);
    let removed = 2. * (over_disc(R, r, 0., 0.) - over_disc(RB, r, 0., 0.)) + 2. * over_disc(R, r, R + 1., 0.);
    assert!(close(body.volume, tube_volume() - removed, 1e-6), "{} {}", body.volume, tube_volume() - removed);
    assert!(body.left_out.is_empty(), "{:?}", body.left_out);
    // Wholly past the side: left out and said; the other point is drilled.
    let t = tube_under_plane(R + 10., &[[0., 0.], [R + 4., 0.]]);
    let (doc, hole) = t.doc.clone_for_test().hole_at(t.tube, t.sketch, 2. * r);
    let body = exact(&doc, hole);
    let removed = 2. * (over_disc(R, r, 0., 0.) - over_disc(RB, r, 0., 0.));
    assert!(close(body.volume, tube_volume() - removed, 1e-6), "{} {}", body.volume, tube_volume() - removed);
    assert_eq!(body.left_out.iter().map(|c| c.kind).collect::<Vec<_>>(), [solid_engine::LeftOutKind::OffPart], "{:?}", body.left_out);
    // A Hole of that one point alone names it, as before.
    let t = tube_under_plane(R + 10., &[[R + 1., 0.]]);
    let (doc, hole) = t.doc.clone_for_test().hole_at(t.tube, t.sketch, 2. * r);
    assert_eq!(build(&doc, hole).unwrap_err(), "Hole 1: Point 1 of Sketch 1 is not over the part: its axis misses it.");
}

#[test]
fn a_plane_below_the_part_drills_from_its_side_and_reverse_direction_from_the_other() {
    let r = 3.;
    let blind = 6.;
    let removed = steinmetz_half(R, r) - PI * r * r * (R - blind);
    let t = tube_under_plane(-R - 10., &[[0., 0.]]);
    let mut doc = t.doc;
    let hole = doc.hole_at_sketch_points(t.tube, t.sketch, HoleSpec::default(), 2. * r, Some(blind)).unwrap();
    // Without Reverse Direction it comes from the side of the part the plane is on, from
    // below (N-088; until v0.32 it came from the side the plane faces, from above).
    let body = exact(&doc, hole);
    assert!(close(body.volume, tube_volume() - removed, 1e-7));
    let floors = rims(&body, 2. * r);
    assert!(floors.iter().any(|c| (c[1] + (R - blind)).abs() < 1e-6), "from below: {floors:?}");
    assert_eq!(doc.hole_reversed(hole), Some(false));
    assert!(doc.set_hole_reversed(hole, true));
    assert!(!doc.set_hole_reversed(hole, true));
    let body = exact(&doc, hole);
    assert!(close(body.volume, tube_volume() - removed, 1e-7));
    assert!(rims(&body, 2. * r).iter().any(|c| (c[1] - (R - blind)).abs() < 1e-6), "from above");
    // Undo and Redo go through it; the file keeps it.
    assert!(doc.undo());
    assert_eq!(doc.hole_reversed(hole), Some(false));
    assert!(doc.redo());
    assert_eq!(doc.hole_reversed(hole), Some(true));
    let text = doc.to_json();
    assert!(text.contains("\"version\": 33") && text.contains("\"reversed\": true"), "{text}");
    let reopened = Document::from_json(&text).unwrap();
    assert_eq!(reopened.hole_reversed(hole), Some(true));
    assert!(close(exact(&reopened, hole).volume, tube_volume() - removed, 1e-7));
    // A Hole on a face has no direction of its own.
    assert_eq!(doc.hole_reversed(t.tube), None);
    let _ = t.plane;
}

#[test]
fn a_counterbore_or_countersink_on_a_round_entry_names_the_face_it_cannot_seat_on() {
    for kind in [HoleKind::Counterbore, HoleKind::Countersink] {
        let t = tube_under_plane(R + 10., &[[0., 0.]]);
        let mut doc = t.doc;
        let (spec, diameter) = HoleSpec::preset(kind, Metric::named("M4").unwrap());
        let hole = doc.hole_at_sketch_points(t.tube, t.sketch, spec, diameter, None).unwrap();
        let err = build(&doc, hole).unwrap_err();
        let word = kind.label().to_lowercase();
        assert!(err.starts_with(&format!("Hole 1: a {word} needs a flat face to seat on, and Point 1 of Sketch 1 meets the part on ")), "{err}");
        assert!(err.ends_with("Make it a Simple or Tapped hole, or move the point over a flat face."), "{err}");
        assert!(err.contains("Cylinder 1") && err.contains("which is round"), "the face is named: {err}");
        // A tapped hole is made.
        let (tapped, drill) = HoleSpec::preset(HoleKind::Tapped, Metric::named("M4").unwrap());
        assert!(doc.set_hole_spec(hole, tapped, drill, None));
        let body = exact(&doc, hole);
        let r = drill / 2.;
        let removed = 2. * (steinmetz_half(R, r) - steinmetz_half(RB, r));
        assert!(close(body.volume, tube_volume() - removed, 1e-7), "{} {}", body.volume, tube_volume() - removed);
    }
}

#[test]
fn two_points_over_walls_of_different_thickness_each_start_on_their_own_face() {
    // A step: a 60 x 10 x 40 plate and a 30 x 10 x 40 block on its right half.
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 60., height: 10., depth: 40. });
    doc.set_position(plate, [0., 5., 0.]);
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 30., height: 10., depth: 40. });
    doc.set_position(block, [15., 15., 0.]);
    let part = doc.combine(CombineMode::Union, &[plate, block]).unwrap();
    let datum = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 40. }, vec![]).unwrap();
    let sketch = doc.add_sketch_on_plane(datum).unwrap();
    doc.sketch_add_point(sketch, [-15., 0.], &[]).unwrap();
    doc.sketch_add_point(sketch, [15., 5.], &[]).unwrap();
    let solid = 60. * 10. * 40. + 30. * 10. * 40.;
    let hole = doc.hole_at_sketch_points(part, sketch, HoleSpec::default(), 4., Some(6.)).unwrap();
    let body = exact(&doc, hole);
    assert!(close(body.volume, solid - 2. * PI * 4. * 6., 1e-9), "{}", body.volume);
    let floors = rims(&body, 4.);
    assert!(floors.iter().any(|c| (c[1] - 4.).abs() < 1e-6) && floors.iter().any(|c| (c[1] - 14.).abs() < 1e-6), "{floors:?}");
    // Through All: 10 on the left, 20 on the right.
    assert!(doc.set_hole(hole, 4., None));
    let body = exact(&doc, hole);
    assert!(close(body.volume, solid - PI * 4. * 30., 1e-9), "{}", body.volume);
    // The left drill moves inside the raised step. The right drill starts in air and cuts the lower plate.
    let mirror = doc.mirror_with_mode(hole, solid_engine::Plane3::Yz, 0., true, false).unwrap();
    let body = exact(&doc, mirror);
    assert!(close(body.volume, solid - PI * 4. * (30. + 10.), 1e-9), "{}", body.volume);
    let count = body.hole_counts.iter().find(|c| c.owner == mirror).unwrap();
    assert_eq!((count.cut, count.of), (3, 4));
    assert!(body.left_out.iter().any(|c| c.owner == mirror && c.reason.contains("begins inside")));
}

#[test]
fn a_mirror_of_an_oil_hole_off_the_centre_line_makes_its_twin() {
    let r = 3.;
    let x0 = 6.;
    let t = tube_under_plane(R + 10., &[[x0, 0.]]);
    let mut doc = t.doc;
    let hole = doc.hole_at_sketch_points(t.tube, t.sketch, HoleSpec::default(), 2. * r, None).unwrap();
    let mirror = doc.mirror_with_mode(hole, solid_engine::Plane3::Yz, 0., true, false).unwrap();
    let body = exact(&doc, mirror);
    let removed = 4. * (over_disc(R, r, x0, 0.) - over_disc(RB, r, x0, 0.));
    assert!(close(body.volume, tube_volume() - removed, 1e-7), "{} {}", body.volume, tube_volume() - removed);
}

#[test]
fn the_boss_grows_through_the_plane_and_the_hole_still_starts_on_it() {
    let r = 3.;
    let blind = 6.;
    let t = tube_under_plane(R + 2., &[[0., 0.]]);
    let mut doc = t.doc;
    let hole = doc.hole_at_sketch_points(t.tube, t.sketch, HoleSpec::default(), 2. * r, Some(blind)).unwrap();
    // The outer cylinder grows from 20 to 30: the plane at 22 is now inside the wall.
    let outer = doc.inputs_of(t.tube)[0].id;
    doc.set_shape(outer, Shape::Cylinder { radius: 30., height: L });
    let body = exact(&doc, hole);
    let tube = PI * (900. - RB * RB) * L;
    let removed = steinmetz_half(30., r) - PI * r * r * (30. - blind);
    assert!(close(body.volume, tube - removed, 1e-7), "{} {}", body.volume, tube - removed);
    assert!(rims(&body, 2. * r).iter().any(|c| (c[1] - (30. - blind)).abs() < 1e-6));
}

trait ForTest {
    fn clone_for_test(&self) -> Document;
}
impl ForTest for Document {
    fn clone_for_test(&self) -> Document {
        Document::from_json(&self.to_json()).unwrap()
    }
}
trait HoleAt {
    fn hole_at(self, tube: ItemId, sketch: ItemId, diameter: f64) -> (Document, ItemId);
}
impl HoleAt for Document {
    fn hole_at(mut self, tube: ItemId, sketch: ItemId, diameter: f64) -> (Document, ItemId) {
        let hole = self.hole_at_sketch_points(tube, sketch, HoleSpec::default(), diameter, None).unwrap();
        (self, hole)
    }
}

// Up to Next (N-082): the drill goes through the wall it first enters and stops in the void
// behind it. Over a drill of radius r entirely inside the bore's width, the material it
// removes lies between the outer surface and the bore: S(R, r) - S(RB, r) for a centred drill
// (closed form), the same integrals numerically off the centre line.

fn up_to_next(t: &mut Tube, r: f64) -> ItemId {
    let hole = t.doc.hole_at_sketch_points(t.tube, t.sketch, HoleSpec::default(), 2. * r, None).unwrap();
    assert!(t.doc.set_hole_to_next(hole, true));
    hole
}

#[test]
fn an_oil_hole_up_to_next_ends_in_the_bore_and_follows_the_boss_and_the_bore() {
    let r = 3.;
    for offset in [R + 15., R, R / 2.] {
        let mut t = tube_under_plane(offset, &[[0., 0.]]);
        let hole = up_to_next(&mut t, r);
        let body = exact(&t.doc, hole);
        let removed = steinmetz_half(R, r) - steinmetz_half(RB, r);
        assert!(close(body.volume, tube_volume() - removed, 1e-7), "offset {offset}: {} {}", body.volume, tube_volume() - removed);
    }
    // The boss grows through its plane, then the bore grows: it still ends in the bore.
    let mut t = tube_under_plane(R + 2., &[[0., 0.]]);
    let hole = up_to_next(&mut t, r);
    let outer = t.doc.inputs_of(t.tube)[0].id;
    let inner = t.doc.inputs_of(t.tube)[1].id;
    for (big, bore) in [(30., RB), (30., 14.)] {
        t.doc.set_shape(outer, Shape::Cylinder { radius: big, height: L });
        t.doc.set_shape(inner, Shape::Cylinder { radius: bore, height: L + 20. });
        let body = exact(&t.doc, hole);
        let tube = PI * (big * big - bore * bore) * L;
        let removed = steinmetz_half(big, r) - steinmetz_half(bore, r);
        assert!(close(body.volume, tube - removed, 1e-7), "{big} {bore}: {} {}", body.volume, tube - removed);
    }
    // Undo, Redo and the file keep it.
    let text = t.doc.to_json();
    assert!(text.contains("\"end\": \"next\"") && text.contains("\"version\": 33"), "{text}");
    let reopened = Document::from_json(&text).unwrap();
    assert_eq!(reopened.hole_to_next(hole), Some(true));
    assert!(t.doc.set_hole_to_next(hole, false));
    assert!(t.doc.undo());
    assert_eq!(t.doc.hole_to_next(hole), Some(true));
    assert!(t.doc.redo());
    assert_eq!(t.doc.hole_to_next(hole), Some(false));
}

#[test]
fn up_to_next_off_the_centre_line_from_below_and_mirrored() {
    let r = 3.;
    let x0 = 4.;
    let removed = over_disc(R, r, x0, 0.) - over_disc(RB, r, x0, 0.);
    let mut t = tube_under_plane(R + 10., &[[x0, 0.]]);
    let hole = up_to_next(&mut t, r);
    assert!(close(exact(&t.doc, hole).volume, tube_volume() - removed, 1e-7));
    // A Mirror across the Right plane makes its twin, which ends in the bore too.
    let mirror = t.doc.mirror_with_mode(hole, solid_engine::Plane3::Yz, 0., true, false).unwrap();
    let body = exact(&t.doc, mirror);
    assert!(close(body.volume, tube_volume() - 2. * removed, 1e-7), "{} {}", body.volume, tube_volume() - 2. * removed);
    // From a plane below the part with Reverse Direction: the bottom wall, the same volume.
    let mut t = tube_under_plane(-R - 10., &[[x0, 0.]]);
    let hole = up_to_next(&mut t, r);
    assert!(t.doc.set_hole_reversed(hole, true));
    assert!(close(exact(&t.doc, hole).volume, tube_volume() - removed, 1e-7));
}

#[test]
fn two_points_up_to_next_stop_each_at_their_own_wall() {
    let r = 2.;
    let mut t = tube_under_plane(R + 10., &[[0., 0.], [6., 10.]]);
    let hole = up_to_next(&mut t, r);
    let removed = steinmetz_half(R, r) - steinmetz_half(RB, r) + over_disc(R, r, 6., 0.) - over_disc(RB, r, 6., 0.);
    let body = exact(&t.doc, hole);
    assert!(close(body.volume, tube_volume() - removed, 1e-7), "{} {}", body.volume, tube_volume() - removed);
}

#[test]
fn up_to_next_into_a_solid_block_is_refused_with_what_would_work() {
    let mut doc = Document::new();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 40., height: 20., depth: 40. });
    let datum = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 40. }, vec![]).unwrap();
    let sketch = doc.add_sketch_on_plane(datum).unwrap();
    doc.sketch_add_point(sketch, [0., 0.], &[]).unwrap();
    let hole = doc.hole_at_sketch_points(block, sketch, HoleSpec::default(), 4., None).unwrap();
    assert!(doc.set_hole_to_next(hole, true));
    assert_eq!(build(&doc, hole).unwrap_err(),
        "Hole 1: Up to Next finds no void: the drill would go through the part. Choose Through All, or Blind with a depth.");
}

#[test]
fn a_hole_on_a_face_up_to_next_stops_in_the_cavity_under_it() {
    // A 40 x 20 x 40 block with a 20 x 6 slot through it along Z, 3 below the middle... centred.
    let mut doc = Document::new();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 40., height: 20., depth: 40. });
    doc.set_position(block, [0.; 3]);
    let slot = doc.add(ShapeKind::Box);
    doc.set_shape(slot, Shape::Box { width: 20., height: 6., depth: 60. });
    doc.set_position(slot, [0.; 3]);
    let part = doc.combine(CombineMode::Cut, &[block, slot]).unwrap();
    let hole = doc.hole(part, 4., Some(5.), solid_engine::FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    assert!(doc.set_hole_to_next(hole, true));
    let body = exact(&doc, hole);
    let solid = 40. * 20. * 40. - 20. * 6. * 40.;
    assert!(close(body.volume, solid - PI * 4. * 7., 1e-9), "{}", body.volume);
}


// Review F, findings 4 and 5: whether a point's hole meets the part is decided by the exact
// faces, the same at every azimuth; two points are one only where they are, wherever the part is.

#[test]
fn a_point_just_inside_a_round_cap_drills_at_every_azimuth_and_just_outside_is_refused() {
    let mut doc = Document::new();
    let cap = doc.add(ShapeKind::Cylinder);
    doc.set_shape(cap, Shape::Cylinder { radius: 50., height: 10. });
    doc.set_position(cap, [0.; 3]);
    let base = doc.to_json();
    for degrees in [0., 1., 2.5, 5., 13.] {
        for (r, inside) in [(49.98, true), (49.999, true), (50.001, false)] {
            let mut d = Document::from_json(&base).unwrap();
            let s = d.add_sketch_placed(Plane::Xz, [0., 5., 0.], [0.; 3]).unwrap();
            let (sin, cos) = f64::to_radians(degrees).sin_cos();
            d.sketch_add_point(s, [r * cos, r * sin], &[]).unwrap();
            let h = d.hole_at_sketch_points(cap, s, HoleSpec::default(), 3., Some(2.)).unwrap();
            match build(&d, h) {
                Ok(body) if inside => {
                    assert!(body.exact, "{degrees} {r}");
                    // The drill's rim runs past the cap's edge: less than a whole D3 x 2 is removed.
                    let whole = PI * 2500. * 10.;
                    assert!(body.volume < whole && body.volume > whole - PI * 2.25 * 2. - 1e-9, "{degrees} {r}: {}", body.volume);
                }
                Err(e) if !inside => assert_eq!(e, "Hole 1: Point 1 of Sketch 1 is not over the part: its axis misses it.", "{degrees} {r}"),
                other => panic!("{degrees} degrees, r {r}: {:?}", other.map(|b| b.volume)),
            }
        }
    }
}

#[test]
fn a_point_in_the_opening_of_a_bore_is_in_the_air_at_every_azimuth() {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 50., height: 50., depth: 10. });
    doc.set_position(plate, [0.; 3]);
    let s = doc.add_sketch_placed(Plane::Xy, [0., 0., 5.], [0.; 3]).unwrap();
    doc.sketch_add_point(s, [0., 0.], &[]).unwrap();
    let bored = doc.hole_at_sketch_points(plate, s, HoleSpec::default(), 20., None).unwrap();
    let base = doc.to_json();
    for degrees in [0., 3., 17.] {
        for (r, inside) in [(9.99, false), (9.999, false), (10.001, true)] {
            let mut d = Document::from_json(&base).unwrap();
            let s = d.add_sketch_placed(Plane::Xy, [0., 0., 5.], [0.; 3]).unwrap();
            let (sin, cos) = f64::to_radians(degrees).sin_cos();
            d.sketch_add_point(s, [r * cos, r * sin], &[]).unwrap();
            let h = d.hole_at_sketch_points(bored, s, HoleSpec::default(), 3., Some(2.)).unwrap();
            match build(&d, h) {
                Ok(body) if inside => assert!(body.exact, "{degrees} {r}"),
                Err(e) if !inside => assert_eq!(e, "Hole 2: Point 1 of Sketch 2 is not over the part: its axis misses it.", "{degrees} {r}"),
                other => panic!("{degrees} degrees, r {r}: {:?}", other.map(|b| b.volume)),
            }
        }
    }
}

#[test]
fn two_points_apart_stay_two_holes_far_from_the_origin_along_each_axis() {
    for (axis, far) in [(0usize, 1e6), (1, 1e7), (2, 1e8)] {
        let mut doc = Document::new();
        let near = doc.add(ShapeKind::Box);
        doc.set_shape(near, Shape::Box { width: 40., height: 40., depth: 40. });
        doc.set_position(near, [0.; 3]);
        let away = doc.add(ShapeKind::Box);
        doc.set_shape(away, Shape::Box { width: 40., height: 40., depth: 40. });
        let mut at = [0.; 3];
        at[axis] = far;
        doc.set_position(away, at);
        let part = doc.combine(CombineMode::Union, &[near, away]).unwrap();
        // A sketch on the far block's face square to this axis.
        let (plane, mut position) = match axis { 0 => (Plane::Yz, at), 1 => (Plane::Xz, at), _ => (Plane::Xy, at) };
        position[axis] += 20.;
        let s = doc.add_sketch_placed(plane, position, [0.; 3]).unwrap();
        doc.sketch_add_point(s, [0., 0.], &[]).unwrap();
        doc.sketch_add_point(s, [0.08, 0.], &[]).unwrap();
        doc.sketch_add_point(s, [0.08, 0.], &[]).unwrap();
        let h = doc.hole_at_sketch_points(part, s, HoleSpec::default(), 0.04, Some(2.)).unwrap();
        let body = build(&doc, h).unwrap_or_else(|e| panic!("axis {axis}: {e}"));
        assert_eq!(body.hole_row.map(|r| r.entries), Some(2), "axis {axis} at {far}: two places, two holes; the third point is on the second");
    }
}

#[test]
fn up_to_next_does_not_nick_a_spherical_wall_behind_the_first() {
    // The cut's case from review F, finding 2, for a round tool: a 2 mm plate, a post over
    // part of the drill that it must clear, and a ball whose silhouette overlaps the drill's
    // circle by 0.01 mm and is met before the post is cleared. The hole is refused, naming
    // the ball, and nothing is cut from it. With the ball 0.05 mm clear, the drill would
    // leave the part beside the post: no void, refused in its own words.
    for (delta, ball) in [(0.01, true), (-0.05, false)] {
        let mut doc = Document::new();
        let base = doc.add(ShapeKind::Box);
        doc.set_shape(base, Shape::Box { width: 100., height: 100., depth: 2. });
        doc.set_position(base, [0., 0., 1.]);
        let post = doc.add(ShapeKind::Box);
        doc.set_shape(post, Shape::Box { width: 10., height: 10., depth: 34. });
        doc.set_position(post, [-7., 0., 19.]);
        // A ball made as the designer makes one, by revolving a half circle.
        let half = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(half, solid_engine::Outline::Path { start: [0., -10.],
            segments: vec![solid_engine::Segment::Arc { through: [10., 0.], to: [0., 10.] }] }).unwrap();
        let sphere = doc.revolve(half, 360.).unwrap();
        let t = 13f64.to_radians();
        doc.set_position(sphere, [(15. - delta) * t.cos(), (15. - delta) * t.sin(), 18.]);
        let stock = doc.combine(CombineMode::Union, &[base, post, sphere]).unwrap();
        let datum = doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xy), offset: -3. }, vec![]).unwrap();
        let sketch = doc.add_sketch_on_plane(datum).unwrap();
        doc.sketch_add_point(sketch, [0., 0.], &[]).unwrap();
        let hole = doc.hole_at_sketch_points(stock, sketch, HoleSpec::default(), 10., None).unwrap();
        assert!(doc.set_hole_to_next(hole, true));
        // From below, the side of the part the plane is on (N-088; Reverse Direction until v0.32).
        // A preview can time out on the sphere. Check the Hole's final refusal, as shown on Open.
        use solid_engine::{DisplayWorker, Job};
        const GATE_WAIT: std::time::Duration =
            std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
        let (send, wake) = std::sync::mpsc::channel();
        let worker = DisplayWorker::new(move || { let _ = send.send(()); });
        worker.submit(Job { revision: 1, bodies: vec![(hole, doc.tagged_solid_of(hole).unwrap())] });
        let err = loop {
            if let Some((built, true)) = worker.poll() {
                let [(id, result)] = built.bodies.try_into().expect("one Hole result");
                assert_eq!(id, hole);
                break result.unwrap_err().message;
            }
            wake.recv_timeout(GATE_WAIT).expect("waiting for the final Hole result behind the first wall");
        };
        if ball {
            assert!(err.contains("Up to Next meets") && err.contains("curved face"), "{delta}: {err}");
        } else {
            assert!(err.contains("Up to Next finds no void"), "{delta}: {err}");
        }
    }
}

#[test]
fn files_of_versions_30_through_33_open_to_the_same_parts() {
    // Version 30: a Hole at sketch points. Version 31: an editable sketch Row.
    // Version 32: a Hole drilled from the other side, or Up to Next.
    // Version 33: a Hole that drills from the side where its plane lies.
    use solid_model::SketchRowDirection;
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 100., height: 10., depth: 60. });
    doc.set_position(plate, [0., 5., 0.]);
    let s = doc.add_sketch_placed(Plane::Xz, [0., 10., 0.], [0.; 3]).unwrap();
    doc.sketch_add_point(s, [10., 10.], &[]).unwrap();
    doc.sketch_add_point(s, [-20., 5.], &[]).unwrap();
    let hole = doc.hole_at_sketch_points(plate, s, HoleSpec::default(), 5., None).unwrap();
    // The same Hole as a file of version 30 wrote it, before a Hole kept its plane's side.
    let v30 = doc.to_json().replace("\"version\": 33", "\"version\": 30").replace(", \"from\": \"plane\"", "");
    assert!(v30.contains("\"version\": 30"), "{v30}");
    let expected = 60000. - 2. * PI * 6.25 * 10.;
    let opened = Document::from_json(&v30).unwrap();
    assert_eq!(opened.to_json(), v30);
    assert!(close(exact(&opened, hole).volume, expected, 1e-9));
    // An editable row of circles cut through the plate.
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 100., height: 10., depth: 60. });
    let s = doc.add_sketch_placed(Plane::Xz, [0., 5., 0.], [0.; 3]).unwrap();
    let outline = doc.try_sketch_add(s, solid_engine::Outline::Circle { center: [-30., 0.], radius: 2. }).unwrap();
    let seed = match &doc.item(s).unwrap().kind {
        solid_model::Kind::Sketch(k) => k.outlines.iter().find(|o| o.0 == outline).map(|o| o.1[0]).unwrap(),
        _ => unreachable!(),
    };
    doc.sketch_row(s, &[seed], 4, 12., SketchRowDirection::X).unwrap();
    let (cut, _) = doc.extrude_on_body(CombineMode::Cut, plate, s, -10.).unwrap();
    let v31 = doc.to_json();
    assert!(v31.contains("\"version\": 31"), "{v31}");
    let opened = Document::from_json(&v31).unwrap();
    assert_eq!(opened.to_json(), v31);
    assert!(close(exact(&opened, cut).volume, exact(&doc, cut).volume, 1e-12));
    assert!(exact(&opened, cut).volume < 60000. - PI * 4. * 10., "the row cuts more than its seed");

    for (reversed, to_next) in [(true, false), (false, true), (true, true)] {
        let r = 3.;
        let depth = 6.;
        let t = tube_under_plane(if reversed { -R - 10. } else { R + 10. }, &[[0., 0.]]);
        let mut doc = t.doc;
        let hole = doc.hole_at_sketch_points(t.tube, t.sketch, HoleSpec::default(), 2. * r, (!to_next).then_some(depth)).unwrap();
        if to_next { assert!(doc.set_hole_to_next(hole, true)); }
        let v33 = doc.to_json();
        let automatic = Document::from_json(&v33).unwrap();
        assert!(v33.contains("\"version\": 33") && v33.contains("\"from\": \"plane\""));
        assert_eq!(automatic.to_json(), v33);

        // The same direction in v32 required Reverse Direction for the plane below the tube.
        if reversed { assert!(doc.set_hole_reversed(hole, true)); }
        let v32 = doc.to_json().replace("\"version\": 33", "\"version\": 32").replace(", \"from\": \"plane\"", "");
        assert!(v32.contains("\"version\": 32"), "{v32}");
        let opened = Document::from_json(&v32).unwrap();
        assert_eq!(opened.to_json(), v32);
        assert_eq!(opened.hole_reversed(hole), Some(reversed));
        assert_eq!(opened.hole_to_next(hole), Some(to_next));
        let end = if to_next { steinmetz_half(RB, r) } else { PI * r * r * (R - depth) };
        let expected = tube_volume() - steinmetz_half(R, r) + end;
        let body = exact(&opened, hole);
        assert!(close(body.volume, expected, 1e-7));
        let current = exact(&automatic, hole);
        assert!(close(body.volume, current.volume, 1e-12));
        let entries = rims(&body, 2. * r);
        assert!(entries.iter().all(|c| (c[1] < 0.) == reversed));
        assert_eq!(entries, rims(&current, 2. * r));
        // An Up to Next hole can have no circular rim on either curved wall.
        // Both files still place the drill's cylindrical wall on just the chosen side.
        let y = if reversed { -17. } else { 17. };
        for mesh in [body, current] {
            assert!(mesh.face_at([r, y, 0.], [-1., 0., 0.]).is_some(), "missing hole wall at y={y}");
            assert!(mesh.face_at([r, -y, 0.], [-1., 0., 0.]).is_none(), "extra hole wall at y={}", -y);
        }
    }
}
