//! Round five of trim2. Ruling 1: a Trim writes and rewrites only what its cut made; every
//! relation that names no piece of the curve cut and no new end is what it was, field for
//! field. Ruling 2: a new end is tied to one thing, the curve it was cut against, and a curve
//! that was not cut keeps its freedoms. Both are asserted by `checked_trim` on every Trim; the
//! tables here add the cells no table had.
use super::*;
use solid_engine::{Engine, MeshEngine, ProjectedCurve};
use solid_model::{DrawRelation, LooseCurve, ShapeKind, Shape, Sketch, SketchPoint::At};

fn parts(name: &str) -> Document {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/trim_meetings/parts").join(format!("{name}.solid"));
    Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn sketch_id(d: &Document) -> ItemId {
    d.items().iter().find(|i| d.sketch_geometry(i.id).is_some()).unwrap().id
}

/// Where the person's relation stands, against the cut scene (a base line from (-20, 0) to
/// (25, 0) between cutters at x = -5 and x = 5 that run from y = -3 to y = 6).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Near {
    /// Its first line starts at the right cutter's top end, the same point.
    SharedEnd,
    /// Its first line starts on the right cutter, between its ends.
    TouchesNeighbour,
    /// Far away.
    Far,
}

/// Kinds that this table cannot stand elsewhere in a plain sketch, and why. No catch-all: a new
/// kind does not compile here until it is placed.
fn not_here(c: Constraint) -> Option<&'static str> {
    match c {
        PointOn(..) | Midpoint(..) | DistanceToLine(..) | Symmetric(..) | Perpendicular(..) | Tangent(..)
        | TangentAt(..) | Angle(..) | Horizontal(..) | Vertical(..) | Length(..) | Equal(..) | Parallel(..)
        | Diameter(..) | Radius(..) | Fix(..) | Coincident(..) | Distance(..) | HorizontalPoints(..)
        | VerticalPoints(..) | TranslationX(..) | TranslationY(..) => None,
        FilletCorner(..) => Some("Sketch Fillet's corner, made by the fillet command"),
        ArcContact(..) => Some("a converted edge's contact, made by Convert"),
        DistanceToRound(..) => Some("a distance to a part's rim, made against a converted rim"),
        DiameterToLine(..) => Some("a revolve axis dimension, made by Revolve"),
        OffsetRadius(..) => Some("an offset's radius, made by Offset"),
    }
}

/// The person's relation of `kind`, on a gadget anchored at `a`: a line L1 from a to a+(10,0),
/// an arc R from its end, tangent there, a parallel line L2 above, a vertical line L3, a
/// slanted line L4 through a, a circle C, and points P, Q.
fn gadget(d: &mut Document, s: ItemId, kind: Constraint, near: Near, cutter_top: u32) -> Result<u32, String> {
    let a = match near {
        Near::SharedEnd => [5., 6.],
        Near::TouchesNeighbour => [5., 4.],
        Near::Far => [100., 100.],
    };
    let at = |dx: f64, dy: f64| [a[0] + dx, a[1] + dy];
    let shared: Vec<DrawRelation> = if near == Near::SharedEnd { vec![DrawRelation::Shared(0, cutter_top)] } else { vec![] };
    let path = d.sketch_add_path(
        s,
        a,
        &[Segment::Line { to: at(10., 0.) }, Segment::Arc { through: at(10. + 5. * 0.5_f64.sqrt(), 5. - 5. * 0.5_f64.sqrt()), to: at(15., 5.) }],
        &shared,
    )?;
    let (l1, r) = (path[0], path[1]);
    let b = curve(d, s, l1).unwrap().ends().unwrap().1;
    let l2 = line(d, s, at(0., 12.), at(10., 12.));
    let l3 = line(d, s, at(30., -3.), at(30., 3.));
    let l4 = line(d, s, at(-3., -3.), at(3., 3.));
    let c = circle(d, s, at(40., 0.), 3.);
    let p = d.sketch_add_point(s, at(3., 16.), &[])?;
    let q = d.sketch_add_point(s, at(6., 16.), &[])?;
    let point = |d: &mut Document, dx: f64, dy: f64| d.sketch_add_point(s, at(dx, dy), &[]);
    let relation = match kind {
        PointOn(..) => PointOn(point(d, 4., 0.)?, l1),
        Midpoint(..) => Midpoint(point(d, 5., 0.)?, l1),
        DistanceToLine(..) => DistanceToLine(p, l1, 16.),
        Symmetric(..) => Symmetric(point(d, 3., 2.)?, point(d, 3., -2.)?, l1),
        Perpendicular(..) => Perpendicular(l1, l3),
        Tangent(..) => Tangent(l1, r),
        TangentAt(..) => TangentAt(l1, r, b),
        Angle(..) => Angle(l1, l4, 45.),
        Horizontal(..) => Horizontal(l1),
        Vertical(..) => Vertical(l3),
        Length(..) => Length(l1, 10.),
        Equal(..) => Equal(l1, l2),
        Parallel(..) => Parallel(l1, l2),
        Diameter(..) => Diameter(c, 6.),
        Radius(..) => Radius(c, 3.),
        Fix(..) => Fix(p),
        Coincident(..) => Coincident(p, point(d, 3., 16.)?),
        Distance(..) => Distance(p, q, 3.),
        HorizontalPoints(..) => HorizontalPoints(p, q),
        VerticalPoints(..) => VerticalPoints(p, point(d, 3., 19.)?),
        TranslationX(..) => TranslationX(p, q, 3.),
        TranslationY(..) => TranslationY(p, point(d, 3., 19.)?, 3.),
        FilletCorner(..) | ArcContact(..) | DistanceToRound(..) | DiameterToLine(..) | OffsetRadius(..) => {
            return Err(format!("placed elsewhere: {}", not_here(kind).unwrap()))
        }
    };
    d.sketch_constrain(s, relation)
}

fn bystander(kind: Constraint, near: Near) -> Result<(), String> {
    let (mut d, s) = part();
    let base = line(&mut d, s, [-20., 0.], [25., 0.]);
    line(&mut d, s, [-5., -3.], [-5., 6.]);
    let right = line(&mut d, s, [5., -3.], [5., 6.]);
    let top = ends(&d, s, right).1;
    let k = gadget(&mut d, s, kind, near, top)?;
    let was = geometry(&d, s).constraints.into_iter().find(|r| r.0 == k).unwrap();
    let saved = Document::from_json(&d.to_json()).unwrap().to_json();
    let receipt = checked_trim(&mut d, s, base, [-2.5, 0.])?;
    let is = geometry(&Document::from_json(&d.to_json()).unwrap(), s).constraints.into_iter().find(|r| r.0 == k);
    if is != Some(was) {
        return Err(format!("{was:?} is now {is:?}: {receipt}"));
    }
    // As saved: the relation's own text is the same text.
    let text = |json: &str| -> Option<String> {
        let v: serde_like::Value = serde_like::parse(json)?;
        v.relation(k)
    };
    if text(&saved) != text(&d.to_json()) {
        return Err(format!("relation {k} saved as {:?}, was {:?}", text(&d.to_json()), text(&saved)));
    }
    if !receipt.contains("Every relation and dimension stays") {
        return Err(format!("the receipt names a change: {receipt}"));
    }
    Ok(())
}

/// The saved text of one relation, read from the file without a JSON library: the object in
/// the sketch's "constraints" list whose "id" is the one asked for.
mod serde_like {
    pub struct Value(String);
    pub fn parse(json: &str) -> Option<Value> {
        Some(Value(json.to_owned()))
    }
    impl Value {
        pub fn relation(&self, id: u32) -> Option<String> {
            let list = &self.0[self.0.find("\"constraints\": [")?..];
            let list = &list[..list.find(']')?];
            list.split('{').map(|o| o.trim().trim_end_matches(',').trim().trim_end_matches('}').to_owned())
                .find(|o| o.starts_with(&format!("\"id\": {id},")))
        }
    }
}

#[test]
fn a_relation_the_person_made_elsewhere_is_what_it_was_after_an_unrelated_trim() {
    let mut failed = Vec::new();
    let mut count = 0;
    for kind in Sketch::relation_kinds() {
        if not_here(kind).is_some() {
            continue;
        }
        for near in [Near::SharedEnd, Near::TouchesNeighbour, Near::Far] {
            count += 1;
            if let Err(why) = bystander(kind, near) {
                failed.push(format!("{kind:?} {near:?}: {why}"));
            }
        }
    }
    eprintln!("bystander table: {count} cells");
    assert!(count >= 66, "{count}");
    assert!(failed.is_empty(), "{} of {count} cells failed:\n{}", failed.len(), failed.join("\n"));
}

/// Review Y, finding 1: a Tangent at a point made by the person at the joint of a line and an
/// arc, then a Trim of an unrelated line, kept its kind, its point and the file's version.
#[test]
fn a_tangent_at_a_point_made_elsewhere_stays_one_after_an_unrelated_trim() {
    let mut d = parts("shared-w-tangent");
    let s = sketch_id(&d);
    let before = geometry(&d, s).constraints;
    assert_eq!(before, vec![(1, TangentAt(1, 2, 2))]);
    let receipt = checked_trim(&mut d, s, 3, [40., 5.]).unwrap();
    assert_eq!(receipt, "Trimmed Line 2 between Line 3 and its end. Every relation and dimension stays.");
    let text = d.to_json();
    assert!(text.contains(r#""version": 45"#) && text.contains(r#""type": "tangent_at""#), "{text}");
    // The person's relation, field for field, and the new end's one tie onto Line 3.
    assert_eq!(geometry(&Document::from_json(&text).unwrap(), s).constraints, vec![before[0], (2, PointOn(10, 4))]);
}

/// What passes through the cut place besides the curve cut.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Through {
    Lines,
    LineAndArcs,
    Circles,
    ConstructionAmong,
    ReferenceAmong,
}

const P0: P2 = [40., 0.];

/// A sketch on the top face of an 80 by 60 box, whose edge x = 40 passes through the cut place.
fn on_box() -> (Document, ItemId, solid_engine::ProjectedEdge) {
    let mut d = Document::new();
    let plate = d.add(ShapeKind::Box);
    d.set_shape(plate, Shape::Box { width: 80., height: 10., depth: 60. });
    let mesh = MeshEngine::new().build(&d.tagged_solid_of(plate).unwrap()).unwrap();
    let f = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(f as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let s = d.add_sketch(plane);
    d.attach_sketch(s, plate, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    let edge = edges
        .into_iter()
        .find(|e| e.boundary && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if a[0] == 40. && b[0] == 40.))
        .unwrap();
    (d, s, edge)
}

fn dir(deg: f64) -> P2 {
    [deg.to_radians().cos(), deg.to_radians().sin()]
}

/// Adds the `i`th curve through the cut place.
fn through(d: &mut Document, s: ItemId, kind: Through, i: usize, edge: &solid_engine::ProjectedEdge) -> u32 {
    let angles = [90., 60., 120., 45.];
    let along = |d: &mut Document, deg: f64| {
        let u = dir(deg);
        line(d, s, [P0[0] - 6. * u[0], P0[1] - 6. * u[1]], [P0[0] + 6. * u[0], P0[1] + 6. * u[1]])
    };
    match (kind, i) {
        (Through::ConstructionAmong, 0) => {
            d.sketch_add_curve(s, LooseCurve::Line { a: At([P0[0], -6.]), b: At([P0[0], 6.]) }).unwrap()
        }
        (Through::ReferenceAmong, 0) => d.convert_edges(s, std::slice::from_ref(edge), false).unwrap()[0],
        (Through::LineAndArcs, i) if i > 0 => {
            // An arc of radius 4 about a centre off the place, spanning 40 degrees each side of it.
            let c = [P0[0] + 4. * dir(angles[i])[0], P0[1] + 4. * dir(angles[i])[1]];
            let to_place = angles[i] + 180.;
            let on = |deg: f64| [c[0] + 4. * dir(deg)[0], c[1] + 4. * dir(deg)[1]];
            d.sketch_add_path(s, on(to_place - 40.), &[Segment::Arc { through: P0, to: on(to_place + 40.) }], &[]).unwrap()[0]
        }
        (Through::Circles, i) => {
            let deg = [60., 120., 45., 135.][i];
            circle(d, s, [P0[0] + 3. * dir(deg)[0], P0[1] + 3. * dir(deg)[1]], 3.)
        }
        (_, i) => along(d, angles[i]),
    }
}

fn place_cell(kind: Through, n: usize, left: bool) -> Result<(), String> {
    let (mut d, s, edge) = on_box();
    let base = line(&mut d, s, [20., 0.], [60., 0.]);
    let others: Vec<u32> = (0..n).map(|i| through(&mut d, s, kind, i, &edge)).collect();
    let click = [if left { 39.4 } else { 40.6 }, 0.];
    let receipt = checked_trim(&mut d, s, base, click)?;
    let g = geometry(&d, s);
    // The new end at the place, and what ties it.
    let at_place = |p: u32| g.points.iter().find(|r| r.0 == p).is_some_and(|r| (r.1[0] - P0[0]).hypot(r.1[1] - P0[1]) < 1e-6);
    let pieces: Vec<u32> = g.curves.iter().filter(|r| r.0 == base || !others.contains(&r.0) && r.0 > base).map(|r| r.0).collect();
    let end = g.curves.iter().filter(|r| pieces.contains(&r.0)).filter_map(|r| r.1.ends()).flat_map(|(a, b)| [a, b]).find(|&p| at_place(p))
        .ok_or_else(|| format!("no new end at the place: {receipt}"))?;
    let ties: Vec<Constraint> = g.constraints.iter().map(|r| r.1).filter(|c| match *c {
        PointOn(p, on) | ArcContact(p, on) => p == end && others.contains(&on),
        TangentAt(a, b, p) => p == end && (others.contains(&a) || others.contains(&b)),
        _ => false,
    }).collect();
    let cutter = *others.iter().min().unwrap();
    let names_cutter = |c: &Constraint| matches!(*c, PointOn(_, on) | ArcContact(_, on) if on == cutter)
        || matches!(*c, TangentAt(a, b, _) if a == cutter || b == cutter);
    if ties.len() != 1 || !names_cutter(&ties[0]) {
        return Err(format!("the new end is tied by {ties:?}, not once to Curve {cutter}: {receipt}"));
    }
    if n > 1 {
        let name = d.sketch_curve_name(s, cutter).unwrap();
        if !receipt.contains(&format!("is held on {name} only.")) {
            return Err(format!("the receipt does not name {name}: {receipt}"));
        }
    }
    // The reviewer's drag: an end of each uncut drawn line through the place, other than the
    // one the new end is held on, moved; its other end stays where it was. (On the cutter the
    // drag goes and the new end rides along; the least movement then shares the motion between
    // the new end and the cutter's other end, as for any point held on a line.)
    for &k in others.iter().filter(|&&k| k != cutter) {
        let Some(Curve::Line { a, b }) = curve(&d, s, k) else { continue };
        let solid_model::Kind::Sketch(sk) = &d.item(s).unwrap().kind else { unreachable!() };
        if sk.is_part_point(a) {
            continue;
        }
        let mut moved = Document::from_json(&d.to_json()).unwrap();
        let (pa, pb) = (xy(&moved, s, a), xy(&moved, s, b));
        moved.sketch_move_point(s, a, [pa[0] + 1., pa[1] + 2.]).map_err(|e| format!("drag of Curve {k}: {e}"))?;
        let qb = xy(&moved, s, b);
        if (qb[0] - pb[0]).hypot(qb[1] - pb[1]) > 1e-9 {
            return Err(format!("dragging an end of Curve {k} moved its other end from {pb:?} to {qb:?}"));
        }
    }
    Ok(())
}

#[test]
fn a_new_end_is_tied_once_to_the_curve_it_was_cut_against_and_the_others_stay_free() {
    let mut failed = Vec::new();
    let mut count = 0;
    for kind in [Through::Lines, Through::LineAndArcs, Through::Circles, Through::ConstructionAmong, Through::ReferenceAmong] {
        for n in 1..=4 {
            for left in [true, false] {
                count += 1;
                if let Err(why) = place_cell(kind, n, left) {
                    failed.push(format!("{kind:?} x{n} {}: {why}", if left { "left" } else { "right" }));
                }
            }
        }
    }
    eprintln!("cut-place table: {count} cells");
    assert!(failed.is_empty(), "{} of {count} cells failed:\n{}", failed.len(), failed.join("\n"));
}

/// Review Y, finding 2: three lines that cross Line 1 and each other at (5, 0); Line 1 trimmed
/// right of the crossing. The new end is held on Line 2 only: 16 freedoms become 15, and a
/// drag of Line 4's end leaves its other end where it was.
#[test]
fn three_lines_crossing_at_the_cut_stay_three_free_lines() {
    let mut d = parts("three-crossing");
    let s = sketch_id(&d);
    assert_eq!(freedom(&d, s), 16);
    let receipt = checked_trim(&mut d, s, 1, [12., 0.]).unwrap();
    assert_eq!(receipt, "Trimmed Line 1 between Line 2 and Line 3 and Line 4 and its end. Its new end where Line 2 and Line 3 and Line 4 meet is held on Line 2 only. Every relation and dimension stays.");
    assert_eq!(freedom(&d, s), 15);
    let (a, b) = ends(&d, s, 4);
    let far = xy(&d, s, b);
    d.sketch_move_point(s, a, [0., 7.]).unwrap();
    assert!((xy(&d, s, b)[0] - far[0]).hypot(xy(&d, s, b)[1] - far[1]) < 1e-9);
}

/// Review Y, finding 6: a relation the receipt lists as removed is not in the sketch after the
/// cut. A T drawn with its end on the line (Point on), the line cut between the T and a
/// crossing and then again right of the T: the Point on that ties the right piece to the left
/// is the person's relation written again, under its own id, and is not listed as removed.
#[test]
fn a_relation_the_receipt_lists_as_removed_is_gone() {
    let (mut d, s) = part();
    let l = line(&mut d, s, [-20., 0.], [20., 0.]);
    d.sketch_add_path(s, [5., 0.], &[Segment::Line { to: [5., 15.] }], &[DrawRelation::PointOn(0, l)]).unwrap();
    line(&mut d, s, [-5., -10.], [-5., 10.]);
    let mut receipts = Vec::new();
    for at in [[0., 0.], [15., 0.]] {
        // The curve under the click: Line 1 first, then the piece right of the T.
        let k = geometry(&d, s).curves.iter().find(|&&(_, c)| match c {
            Curve::Line { a, b } => {
                let (p, q) = (xy(&d, s, a), xy(&d, s, b));
                p[1].abs() < 1e-9 && q[1].abs() < 1e-9 && p[0].min(q[0]) < at[0] && at[0] < p[0].max(q[0])
            }
            _ => false,
        }).unwrap().0;
        let receipt = checked_trim(&mut d, s, k, at).unwrap();
        let removed = receipt.split_once("Removed ").map(|r| r.1.to_owned()).unwrap_or_default();
        for (k, _) in geometry(&d, s).constraints {
            let name = d.sketch_constraint_name(s, k).unwrap();
            assert!(!removed.contains(&format!("{name} (")) && !removed.contains(&format!("{name};")), "{name} is listed as removed and is there: {receipt}");
        }
        receipts.push(receipt);
    }
    eprintln!("finding 6 receipts: {receipts:?}");
}
