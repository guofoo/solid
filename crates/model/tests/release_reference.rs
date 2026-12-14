//! N-323. A dimension on a part alone measures it. If its last hold goes,
//! the driving value must describe the pose the user saw.
#[path = "support/temp_place.rs"]
mod temp_place;
use solid_engine::{
    Constraint,
    Constraint::*,
    Mesh, MeshEngine, Outline, Plane, RoundDistance, RoundDistanceFrom as From, RoundMeasure,
    Segment::{self, Line},
    SketchGeometry, Solid,
};
use solid_model::{CurveRepair, Document, DrawRelation, ItemId, Kind, Sketch, SketchDatum};
use std::sync::Arc;

fn build(engine: &mut MeshEngine, recipe: Solid) -> Arc<Mesh> {
    let seconds = include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap();
    engine.build_within(&recipe, std::time::Duration::from_secs(seconds)).unwrap()
}

fn sketch(d: &Document, id: ItemId) -> &Sketch {
    let Kind::Sketch(s) = &d.item(id).unwrap().kind else { unreachable!() };
    s
}

fn stock(x: f64, r: f64) -> Outline {
    Outline::Path {
        start: [-20., -20.],
        segments: vec![
            Line { to: [x, -20.] },
            Line { to: [20. + r, 20.] },
            Line { to: [r, 20.] },
            Segment::Arc { through: [0., 20. - r], to: [-r, 20.] },
            Line { to: [-20., 20.] },
        ],
    }
}

fn bore(radius: f64) -> Outline {
    Outline::Circle { center: [0., 0.], radius }
}

struct Part {
    d: Document,
    base: ItemId,
    profile: u64,
    hole: u64,
    s: ItemId,
    body: ItemId,
    bottom: u32,
    right: u32,
    left: u32,
    rim: u32,
    notch: u32,
    corner: u32,
    top: u32,
    origin: u32,
}

fn part(engine: &mut MeshEngine) -> Part {
    let mut d = Document::new();
    let base = d.add_sketch(Plane::Xy);
    let profile = d.sketch_add(base, stock(25., 5.)).unwrap();
    let hole = d.sketch_add(base, bore(5.)).unwrap();
    let support = d.extrude(base, 10.).unwrap();
    let mesh = build(engine, d.tagged_solid_of(support).unwrap());
    let face = mesh.face_at([-10., 0., 10.], [0., 0., 1.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let s = d.add_sketch(plane);
    d.attach_sketch(s, support, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    d.sketch_add(s, Outline::Rect { center: [0., 0.], size: [45., 12.] }).unwrap();
    let edge =
        |i| edges.iter().find(|e| e.boundary && e.name.faces.iter().any(|f| f.curve == Some(i))).unwrap().clone();
    // Two visible edges share their corner. The three construction
    // curves have private points, just as in the reported sketch.
    let bottom = d.convert_edges(s, &[edge(1)], false).unwrap()[0];
    let right = d.convert_edges(s, &[edge(2)], false).unwrap()[0];
    let [left, rim, notch] = d.convert_edges(s, &[edge(6), edge(7), edge(4)], true).unwrap()[..] else {
        unreachable!()
    };
    let ends = |c| sketch(&d, s).curves.iter().find(|r| r.0 == c).unwrap().1.ends().unwrap();
    let (a, b) = ends(bottom);
    let (p, q) = ends(right);
    let corner = if [p, q].contains(&a) {
        a
    } else {
        assert!([p, q].contains(&b));
        b
    };
    let top = if p == corner { q } else { p };
    // A drawn extension at either free end keeps the endpoint alive after
    // Delete. Its point dimensions then drive it, just as after Release.
    for (id, at, to) in
        [(top, [25., 20.], [25., 30.]), (if a == corner { b } else { a }, [-20., -20.], [-30., -20.])]
    {
        d.sketch_add_path(s, at, &[Line { to }], &[DrawRelation::Shared(0, id)]).unwrap();
    }
    d.sketch_constrain_many(s, &[Equal(1, bottom), Length(2, 12.)]).unwrap();
    let origin = d.sketch_datum(s, SketchDatum::Origin).unwrap();
    let body = d.extrude(s, 3.).unwrap();
    Part { d, base, profile, hole, s, body, bottom, right, left, rim, notch, corner, top, origin }
}

impl Part {
    fn grow(&mut self) {
        assert!(self.d.sketch_set(self.base, self.profile, stock(80., 8.)));
        assert!(self.d.sketch_set(self.base, self.hole, bore(8.)));
    }

    fn pose(&self, engine: &mut MeshEngine) -> Arc<Mesh> {
        let mesh = build(engine, self.d.sketch_plane_query(self.s).unwrap());
        assert!(mesh.sketch_error.is_none(), "{:?}", mesh.sketch_error);
        mesh
    }

    // (row to add, curve to release, value after growth). The bottom
    // runs from x=-20 to x=80. The right side rises 40 and leans 52.
    fn dimensions(&self) -> Vec<(Constraint, u32, f64)> {
        let mut rows = vec![];
        let g = self.d.sketch_geometry(self.s).unwrap();
        let (a, b) = g.curves.iter().find(|r| r.0 == self.bottom).unwrap().1.ends().unwrap();
        for c in Sketch::relation_kinds().into_iter().filter(|c| c.dimension_value().is_some()) {
            let bottom = self.bottom;
            match c {
                Length(..) => rows.push((Length(bottom, 45.), bottom, 100.)),
                Distance(..) => {
                    rows.push((Distance(a, b, 45.), bottom, 100.));
                    rows.push((Distance(self.top, self.origin, 25f64.hypot(20.)), self.right, 28f64.hypot(20.)));
                }
                DistanceToLine(..) => rows.push((DistanceToLine(self.corner, self.left, 45.), self.left, 100.)),
                DiameterToLine(..) => rows.push((DiameterToLine(self.corner, self.left, 90.), self.left, 200.)),
                Angle(..) => rows.push((Angle(bottom, self.right, 90.), self.right, 40f64.atan2(52.).to_degrees())),
                Radius(..) => {
                    for curve in [self.rim, self.notch] {
                        rows.push((Radius(curve, 5.), curve, 8.));
                    }
                }
                Diameter(..) => {
                    for curve in [self.rim, self.notch] {
                        rows.push((Diameter(curve, 10.), curve, 16.));
                    }
                }
                DistanceToRound(..) => {
                    // Centre at (0,0). Perpendicular to the tilted line:
                    // twice the area of triangle (0,0),(80,-20),(28,20) / hypotenuse.
                    for (from, old, gap) in [
                        (From::Point(self.top), 25f64.hypot(20.), 28f64.hypot(20.)),
                        (From::Line(self.right), 25., 2160. / 40f64.hypot(52.)),
                    ] {
                        for measure in RoundMeasure::ALL {
                            let spec = RoundDistance { from, rim: self.rim, measure, inside: false };
                            let side = match measure {
                                RoundMeasure::Centre => 0.,
                                RoundMeasure::Nearest => -1.,
                                RoundMeasure::Farthest => 1.,
                            };
                            rows.push((DistanceToRound(spec, old + side * 5.), self.right, gap + side * 8.));
                        }
                    }
                }
                _ => panic!("no hand figure for {c:?}"),
            }
        }
        rows
    }
}

#[derive(Debug, Clone, Copy)]
enum Door {
    Repair(CurveRepair),
    Relation,
}

fn value(g: &SketchGeometry, key: u32) -> Option<f64> {
    g.constraints.iter().find(|r| r.0 == key)?.1.dimension_value()
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-6, "got {got}, expected {want}");
}

fn check(
    engine: &mut MeshEngine,
    d: &Document,
    p: &Part,
    before: &SketchGeometry,
    key: u32,
    row: Option<(f64, bool)>,
    removed: Option<u32>,
    width: f64,
) {
    let s = sketch(d, p.s);
    let query = build(engine, d.sketch_plane_query(p.s).unwrap());
    let g = query.sketch_geometry.as_ref().unwrap();
    if let Some((want, reference)) = row {
        close(value(g, key).unwrap(), want);
        let &(_, c) = s.constraints.iter().find(|r| r.0 == key).unwrap();
        assert_eq!(s.is_reference_dimension(c), reference);
        if !reference {
            close(c.dimension_value().unwrap(), want);
        }
    } else {
        assert_eq!(value(g, key), None);
    }
    for &(id, c) in &before.curves {
        let after = g.curves.iter().find(|r| r.0 == id);
        if Some(id) == removed {
            assert!(after.is_none());
            continue;
        }
        assert_eq!(after.unwrap().1, c);
    }
    for &(id, [x, y]) in &before.points {
        if let Some(&(_, [a, b])) = g.points.iter().find(|r| r.0 == id) {
            close(a, x);
            close(b, y);
        } else {
            assert!(removed.is_some() || id == p.origin);
        }
    }
    // Equal carries the front edge to a 12 mm high rectangle, extruded 3.
    // 45*12*3 = 1620, 100*12*3 = 3600. Areas 1422 and 3072.
    let m = build(engine, d.tagged_solid_of(p.body).unwrap());
    assert!(m.exact);
    let miss = d.sketch_miss(p.body);
    // The bound still counts any residual of the pose actually built.
    let mut held = (**g).clone();
    s.hold_part(&mut held);
    let spread = m.sketch_spread(miss).0;
    assert!((spread - held.miss() * m.area).abs() < 1e-13, "spread {spread}, solved miss {}", held.miss());
    for v in [m.volume, m.shown_volume(miss).shown()] {
        close(v, width * 12. * 3.);
    }
    for a in [m.area, m.shown_area(miss).shown()] {
        close(a, 2. * (width * 12. + width * 3. + 12. * 3.));
    }
}

fn cell(
    engine: &mut MeshEngine,
    mut p: Part,
    c: Constraint,
    curve: u32,
    grown: f64,
    moved: bool,
    door: Door,
) -> bool {
    let s = p.s;
    let key = p.d.sketch_constrain(s, c).unwrap();
    assert!(sketch(&p.d, s).is_reference_dimension(c));
    if moved {
        p.grow();
    }
    let query = p.pose(engine);
    let pose = query.sketch_geometry.as_deref().unwrap();
    let want = if moved { grown } else { c.dimension_value().unwrap() };
    close(value(pose, key).unwrap(), want);
    let width = if moved { 100. } else { 45. };
    let mut row = Some((want, false));
    let mut removed = None;
    let sk = sketch(&p.d, s);
    let slot = sk.part_curves.iter().position(|r| r.0 == curve).unwrap() + 1;
    let name = p.d.item(s).unwrap().pick_names[slot].as_ref().unwrap();
    let same = query.sketch_edges.iter().find(|e| e.name.faces == name.faces).unwrap();
    let link = sk.part_links(None, Some(key))[0].0;
    let unused = sk.is_construction(link);
    let mut d = p.d.build_snapshot();
    if matches!(c, DistanceToRound(..)) {
        // Releasing the rim itself is refused until its dimension goes.
        let err = d.edit_on_part(s, Some(pose), |d| d.release_part_edge(s, p.rim)).unwrap_err();
        assert!(err.contains("Release the dimension"), "{err}");
        assert_eq!(d.items(), p.d.items());
    }
    d.edit_on_part(s, Some(pose), |d| match door {
        Door::Repair(CurveRepair::Release) => d.release_part_edge(s, curve),
        Door::Repair(CurveRepair::Replace) => {
            row = Some((want, true));
            d.replace_part_edge(s, curve, &[], same, None, &query.sketch_edges).map(|_| ())
        }
        Door::Repair(CurveRepair::Delete) => {
            removed = Some(curve);
            if !matches!(c, Distance(..) | DistanceToRound(RoundDistance { from: From::Point(_), .. }, _)) {
                row = None;
            }
            d.sketch_remove_entities(s, &[], &[curve], &[])
        }
        Door::Relation => {
            row = None;
            if unused {
                removed = Some(link);
            }
            d.release_part_links(s, link, &[key])
        }
    })
    .unwrap();
    let verify = |engine: &mut MeshEngine, d: &Document| check(engine, d, &p, pose, key, row, removed, width);
    verify(engine, &d);
    // Repicking the very same edge can leave the document identical.
    let changed = d.undo();
    if changed {
        assert_eq!(d.items(), p.d.items());
        check(engine, &d, &p, pose, key, Some((want, true)), None, width);
        assert!(d.redo());
        verify(engine, &d);
    } else {
        assert!(matches!(door, Door::Repair(CurveRepair::Replace)));
        assert_eq!(d.items(), p.d.items());
    }
    let place = temp_place::TempPlace::new("release");
    let path = place.join("result.solid");
    d.save(&path).unwrap();
    verify(engine, &Document::open(&path).unwrap());
    changed
}

#[test]
fn dimensions_by_repair_and_movement() {
    let mut engine = MeshEngine::new();
    let seed = part(&mut engine);
    let mut doors: Vec<_> = seed.d.lost_curve_repairs(seed.s).into_iter().map(Door::Repair).collect();
    doors.push(Door::Relation);
    let mut failed = vec![];
    let mut count = 0;
    let mut changed = 0;
    for (c, curve, v) in seed.dimensions() {
        for &door in &doors {
            for moved in [false, true] {
                count += 1;
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let p = part(&mut engine);
                    cell(&mut engine, p, c, curve, v, moved, door)
                }));
                match result {
                    Ok(true) => changed += 1,
                    Ok(false) => {}
                    Err(_) => failed.push(format!("{c:?} {door:?} moved={moved}")),
                }
            }
        }
    }
    eprintln!("release table: {count} cells, {changed} checked through undo/redo, {} failed", failed.len());
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn the_released_45_by_12_by_3_body_reads_1620_not_zero() {
    let mut engine = MeshEngine::new();
    let mut p = part(&mut engine);
    p.d.sketch_constrain(p.s, Length(p.bottom, 45.)).unwrap();
    p.grow();
    let mut old = p.pose(&mut engine).sketch_geometry.as_deref().unwrap().clone();
    // Recreate the old release independently of the repair. The 100 mm
    // coordinates still carry the old 45 mm length. Another projection
    // remains so the feature solves the sketch again, to 45 mm.
    old.constraints = p.d.sketch_geometry(p.s).unwrap().constraints;
    p.d.edit_on_part(p.s, Some(&old), |d| d.release_part_edge(p.s, p.bottom)).unwrap();
    let m = build(&mut engine, p.d.tagged_solid_of(p.body).unwrap());
    assert!(m.exact);
    close(m.volume, 45. * 12. * 3.);
    let miss = p.d.sketch_miss(p.body);
    let v = m.shown_volume(miss);
    assert!((v.shown() - 1620.).abs() < 1e-6, "volume {} mm3, expected 1620, {v:?}", v.shown());
    close(m.shown_area(miss).shown(), 2. * (540. + 135. + 36.));
}

#[test]
fn the_lost_rim_uses_its_last_good_pose_until_repicked() {
    let mut engine = MeshEngine::new();
    for moved in [false, true] {
        let mut p = part(&mut engine);
        let s = p.s;
        let key = p.d.sketch_constrain(s, Diameter(p.rim, 10.)).unwrap();
        if moved {
            p.grow();
        }
        let good = p.pose(&mut engine);
        let pose = good.sketch_geometry.as_ref().unwrap();
        let diameter = if moved { 16. } else { 10. };
        let width = if moved { 100. } else { 45. };
        // Delete the bore and draw a new one. A different side face
        // means the old pick is lost, even though the centre is the same.
        assert!(p.d.sketch_remove(p.base, p.hole));
        p.d.sketch_add(p.base, bore(9.)).unwrap();
        let lost = build(&mut engine, p.d.sketch_plane_query(s).unwrap());
        assert!(lost.sketch_error.is_some());
        let new = lost
            .sketch_edges
            .iter()
            .find(|e| e.boundary && matches!(e.curve, Some(solid_engine::ProjectedCurve::Circle { .. })))
            .unwrap();
        for door in p.d.lost_curve_repairs(s) {
            let mut d = p.d.build_snapshot();
            d.edit_on_part(s, Some(pose), |d| match door {
                CurveRepair::Release => d.release_part_edge(s, p.rim),
                CurveRepair::Replace => {
                    d.replace_part_edge(s, p.rim, &[], new, None, &lost.sketch_edges).map(|_| ())
                }
                CurveRepair::Delete => d.sketch_remove_entities(s, &[], &[p.rim], &[]),
            })
            .unwrap();
            let verify = |engine: &mut MeshEngine, d: &Document| {
                let query = build(engine, d.sketch_plane_query(s).unwrap());
                let g = query.sketch_geometry.as_ref().unwrap();
                let stored = d.sketch_geometry(s).unwrap();
                match door {
                    CurveRepair::Delete => assert_eq!(value(g, key), None),
                    CurveRepair::Release | CurveRepair::Replace => {
                        let replacing = door == CurveRepair::Replace;
                        let want = if replacing { 18. } else { diameter };
                        assert_eq!(sketch(d, s).is_part_curve(p.rim), replacing);
                        close(value(g, key).unwrap(), want);
                        close(value(&stored, key).unwrap(), want);
                    }
                }
                let m = build(engine, d.tagged_solid_of(p.body).unwrap());
                assert!(m.exact);
                close(m.volume, width * 12. * 3.);
            };
            verify(&mut engine, &d);
            assert!(d.undo());
            assert_eq!(d.items(), p.d.items());
            assert!(build(&mut engine, d.sketch_plane_query(s).unwrap()).sketch_error.is_some());
            assert!(d.redo());
            verify(&mut engine, &d);
            let place = temp_place::TempPlace::new("lost-rim");
            let path = place.join("repaired.solid");
            d.save(&path).unwrap();
            verify(&mut engine, &Document::open(&path).unwrap());
        }
    }
}

#[test]
fn an_unreadable_face_uses_the_file_pose_when_its_links_are_cleared() {
    // The reader has no worker pose. The stored geometry has already
    // supplied the measures by the time the face name is checked.
    let mut engine = MeshEngine::new();
    for moved in [false, true] {
        let mut p = part(&mut engine);
        let key = p.d.sketch_constrain(p.s, Length(p.bottom, 45.)).unwrap();
        if moved {
            p.grow();
        }
        p.d.set_pick_names(p.s, vec![]);
        let d = Document::from_json(&p.d.to_json()).unwrap();
        assert!(d.open_notes().iter().any(|n| n.contains("uses its saved curves")));
        for doc in [&d, &Document::from_json(&d.to_json()).unwrap()] {
            assert!(sketch(doc, p.s).part_curves.is_empty());
            close(value(&doc.sketch_geometry(p.s).unwrap(), key).unwrap(), 45.);
            let m = build(&mut engine, doc.tagged_solid_of(p.body).unwrap());
            assert!(m.exact);
            close(m.volume, 45. * 12. * 3.);
        }
    }
}
