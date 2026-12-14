//! `loftnames1`, stage 1: which faces of a generated body carry no name, by generator. A table
//! of what IS, in the manner of `refsay.rs`: no line here is a promise, and a line that changes
//! is a change to be ruled.
//!
//! The kinds are the facade's generators (each `BrepOp` arm of `csg_brep_model::names::classify`:
//! Box, Cylinder, Sphere, Torus, Extrude, Revolve, Sweep, Loft) as a designer reaches them
//! through the document (a Shape, an Extrude with and without a draft, a Revolve, a Sweep, a
//! Loft), with the Loft and the Sweep in the forms the engine lowers differently
//! (`exact/recipe.rs`): a Loft of two equal sections is an Extrude tagged as the Loft, of two
//! rectangles or two circles a kernel loft, of three sections or of sections with different
//! counts of curves the triangles; a Sweep along a straight path is an Extrude tagged as the
//! Sweep, along a bent one the triangles.
//!
//! For each body, built alone with its tags as the display builds it: whether the exact kernel
//! built it, how many faces, how many carry a name (`Mesh::face_names`), the names, and each face
//! without one by where it lies (a plane's outward normal, or "curved", and its middle point).
use solid_engine::{Curve, Engine, FacePick, HolePlacement, Mesh, MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
use std::sync::Arc;

fn build(d: &Document, id: ItemId) -> Arc<Mesh> { MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap() }

fn rect(c: [f64; 2], w: f64, h: f64) -> Outline { Outline::Rect { center: c, size: [w, h] } }
fn circle(r: f64) -> Outline { Outline::Circle { center: [0.; 2], radius: r } }
fn triangle() -> Outline {
    Outline::Path { start: [-6., -5.], segments: vec![Segment::Line { to: [6., -5.] }, Segment::Line { to: [0., 6.] }] }
}

fn section(d: &mut Document, plane: Plane, at: [f64; 3], o: Outline) -> ItemId {
    let id = d.add_sketch_placed(plane, at, [0.; 3]).unwrap();
    d.try_sketch_add(id, o).unwrap();
    id
}

fn shape(d: &mut Document, kind: ShapeKind, s: Shape) -> ItemId {
    let id = d.add(kind);
    d.set_shape(id, s);
    id
}

/// A Sweep of `profile` (on the YZ plane at the origin) along a path on XY from the origin.
fn sweep(d: &mut Document, profile: Outline, segments: &[Segment]) -> ItemId {
    let p = section(d, Plane::Yz, [0.; 3], profile);
    let path = d.add_sketch(Plane::Xy);
    d.sketch_add_path(path, [0.; 2], segments, &[]).unwrap();
    d.sweep(p, path).unwrap()
}

/// A straight path 30 long; a bent one: 20 straight, then a quarter turn of radius 10.
fn straight() -> Vec<Segment> { vec![Segment::Line { to: [30., 0.] }] }
fn bent() -> Vec<Segment> {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    vec![Segment::Line { to: [20., 0.] }, Segment::Arc { through: [20. + 10. * s, 10. - 10. * s], to: [30., 10.] }]
}

fn loft(d: &mut Document, outlines: &[Outline]) -> ItemId {
    let ids: Vec<ItemId> = outlines.iter().enumerate().map(|(i, o)| section(d, Plane::Xy, [0., 0., 20. * i as f64], o.clone())).collect();
    d.loft(&ids).unwrap()
}

/// The bodies, one of each kind, by name.
fn bodies() -> Vec<(&'static str, Document, ItemId)> {
    let mut out = vec![];
    let mut add = |name: &'static str, f: &dyn Fn(&mut Document) -> ItemId| {
        let mut d = Document::new();
        let id = f(&mut d);
        out.push((name, d, id));
    };
    add("Box (Shape)", &|d| shape(d, ShapeKind::Box, Shape::Box { width: 10., height: 20., depth: 30. }));
    add("Cylinder (Shape)", &|d| shape(d, ShapeKind::Cylinder, Shape::Cylinder { radius: 5., height: 20. }));
    add("Cone (Shape)", &|d| shape(d, ShapeKind::Cone, Shape::Cone { radius: 5., top_radius: 2., height: 20. }));
    add("Sphere (Shape)", &|d| shape(d, ShapeKind::Sphere, Shape::Sphere { radius: 5. }));
    add("Torus (Shape)", &|d| shape(d, ShapeKind::Torus, Shape::Torus { radius: 10., tube: 2. }));
    add("Extrude, a rectangle", &|d| { let s = section(d, Plane::Xy, [0.; 3], rect([0.; 2], 20., 10.)); d.extrude(s, 5.).unwrap() });
    add("Extrude, a circle", &|d| { let s = section(d, Plane::Xy, [0.; 3], circle(5.)); d.extrude(s, 5.).unwrap() });
    add("Extrude with a 5 degree draft, a rectangle", &|d| {
        let s = section(d, Plane::Xy, [0.; 3], rect([0.; 2], 20., 10.));
        let e = d.extrude(s, 5.).unwrap();
        d.set_extrude_draft(e, 5.).unwrap();
        e
    });
    add("Revolve 360, a rectangle off the axis", &|d| { let s = section(d, Plane::Xy, [0.; 3], rect([15., 0.], 10., 20.)); d.revolve(s, 360.).unwrap() });
    add("Revolve 270, a rectangle off the axis", &|d| { let s = section(d, Plane::Xy, [0.; 3], rect([15., 0.], 10., 20.)); d.revolve(s, 270.).unwrap() });
    add("Sweep, a circle, straight path", &|d| sweep(d, circle(2.), &straight()));
    add("Sweep, a rectangle (four curves), straight path", &|d| sweep(d, rect([0.; 2], 4., 2.), &straight()));
    add("Sweep, a circle, bent path", &|d| sweep(d, circle(2.), &bent()));
    add("Sweep, a rectangle (four curves), bent path", &|d| sweep(d, rect([0.; 2], 4., 2.), &bent()));
    add("Loft of two equal squares", &|d| loft(d, &[rect([0.; 2], 10., 10.), rect([0.; 2], 10., 10.)]));
    add("Loft of two squares, 20 and 10", &|d| loft(d, &[rect([0.; 2], 20., 20.), rect([0.; 2], 10., 10.)]));
    add("Loft of two circles, r 8 and r 4", &|d| loft(d, &[circle(8.), circle(4.)]));
    add("Loft of a long rectangle 100 x 4 to a square 2 x 2", &|d| loft(d, &[rect([0.; 2], 100., 4.), rect([0.; 2], 2., 2.)]));
    add("Loft of a square 2 x 2 to a long rectangle 100 x 4", &|d| loft(d, &[rect([0.; 2], 2., 2.), rect([0.; 2], 100., 4.)]));
    add("Loft of three squares, 20, 14 and 10", &|d| loft(d, &[rect([0.; 2], 20., 20.), rect([0.; 2], 14., 14.), rect([0.; 2], 10., 10.)]));
    add("Loft of a square (four curves) and a circle (one)", &|d| loft(d, &[rect([0.; 2], 20., 20.), circle(6.)]));
    add("Loft of a square (four curves) and a triangle (three)", &|d| loft(d, &[rect([0.; 2], 20., 20.), triangle()]));
    out
}

fn mm(v: f64) -> String { format!("{:.3}", v + 0.) }

/// One body's line.
fn line(name: &str, m: &Mesh) -> String {
    let n = m.face_info.len();
    let named: Vec<String> = (0..n).filter_map(|i| m.face_names.get(i).cloned().flatten()).map(|p| {
        let f = &p.faces[0];
        match f.curve { Some(c) => format!("{} (curve {c})", f.role), None => f.role.clone() }
    }).collect();
    let mut kinds: Vec<String> = named.clone();
    kinds.sort();
    let mut counted: Vec<String> = vec![];
    for k in &kinds {
        let c = kinds.iter().filter(|x| *x == k).count();
        let s = if c > 1 { format!("{k} x{c}") } else { k.clone() };
        if !counted.contains(&s) { counted.push(s); }
    }
    let unnamed: Vec<String> = (0..n).filter(|i| m.face_names.get(*i).is_none_or(Option::is_none)).map(|i| {
        let f = &m.face_info[i];
        let at = f.middle.map(mm).join(", ");
        match f.normal { Some(nv) => format!("plane ({}) at ({at})", nv.map(|v| format!("{:.2}", v + 0.)).join(", ")), None => format!("curved at ({at})") }
    }).collect();
    format!("{name} | {} | faces {n} | named {} | names: {} | without: {}",
        if m.exact { "exact" } else { "triangles" }, named.len(),
        if counted.is_empty() { "none".into() } else { counted.join(", ") },
        if unnamed.is_empty() { "none".into() } else { unnamed.join("; ") })
}

/// The table, as built on this branch: `tests/loftnames/faces.txt`.
const TABLE: &str = include_str!("loftnames/faces.txt");

#[test]
fn every_generated_body_names_the_faces_the_table_records() {
    let mut lines = vec![];
    for (name, d, id) in bodies() {
        lines.push(line(name, &build(&d, id)));
    }
    let now = lines.join("\n");
    eprintln!("{now}");
    if let Ok(path) = std::env::var("LOFTNAMES_TABLE") { std::fs::write(path, format!("{now}\n")).unwrap(); }
    let expected: Vec<&str> = TABLE.lines().collect();
    let differ: Vec<_> = lines.iter().zip(&expected).filter(|(a, b)| a.as_str() != **b)
        .map(|(a, b)| format!("  built:    {a}\n  recorded: {b}")).collect();
    assert_eq!(lines.len(), expected.len(), "the table has {} lines, the record {}", lines.len(), expected.len());
    assert!(differ.is_empty(), "{} of {} lines differ from the record:\n{}", differ.len(), lines.len(), differ.join("\n"));
}

/// N-315 (1): a side of a Loft has the role of a curve of the first section only where it is
/// proved, never by nearness. Measured first, on the probe that named a side by the curve
/// nearest its inside point: a Loft from 100 x 4 to 2 x 2 named both short sides by the long
/// curves (2 of 4 wrong), and from 2 x 2 to 100 x 4 three of four wrong. Here every side of
/// every exact Loft of the table that has a name has the curve it rises from: the curve of the
/// first section whose line lies under the face's outward normal (the line's middle in the
/// direction of the normal's level part, the line across it).
#[test]
fn a_lofts_side_is_named_only_by_the_curve_it_rises_from() {
    let mut checked = 0;
    for (name, d, id) in bodies() {
        let Some(solid_model::Kind::Loft { sections }) = d.item(id).map(|i| i.kind.clone()) else { continue };
        let m = build(&d, id);
        if !m.exact { continue; }
        let g = d.sketch_geometry(sections[0]).unwrap();
        let pt = |p: u32| g.points.iter().find(|r| r.0 == p).unwrap().1;
        let at = d.item(sections[0]).unwrap().position;
        for (i, f) in m.face_info.iter().enumerate() {
            let Some(p) = m.face_names[i].as_ref() else { continue };
            let face = &p.faces[0];
            if face.role != "side" { continue; }
            let c = face.curve.unwrap_or_else(|| panic!("{name}: a side without a curve"));
            let curve = g.curves.iter().find(|r| r.0 == c).unwrap_or_else(|| panic!("{name}: no curve {c}")).1;
            match (curve, f.normal) {
                (Curve::Line { a, b }, Some(n)) => {
                    let (a, b) = (pt(a), pt(b));
                    let mid = [(a[0] + b[0]) / 2. + at[0], (a[1] + b[1]) / 2. + at[1]];
                    let level = [n[0], n[1]];
                    let along = [b[0] - a[0], b[1] - a[1]];
                    let across = (level[0] * along[0] + level[1] * along[1]).abs() / (level[0].hypot(level[1]) * along[0].hypot(along[1]));
                    assert!(level[0] * mid[0] + level[1] * mid[1] > 0. && across < 1e-6,
                        "{name}: face {i} (normal {n:?}) is named by curve {c} from {a:?} to {b:?}");
                }
                (Curve::Circle { .. }, None) => {}
                (curve, n) => panic!("{name}: face {i} (normal {n:?}) is named by {curve:?}"),
            }
            checked += 1;
        }
    }
    // Four sides of each of the four rectangle Lofts, one of the circles.
    assert_eq!(checked, 17, "named sides checked");
}

/// The bores of `m` of diameter `d`, by axis and centre (as `refsay.rs` reads them).
fn bores(m: &Mesh, d: f64) -> Vec<String> {
    let mut out: Vec<String> = (0..m.edge_info.len()).filter_map(|i| m.round_edge(i)).filter(|g| (g.diameter - d).abs() < 1e-6).map(|g| {
        let k = (0..3).max_by(|&a, &b| g.axis[a].abs().total_cmp(&g.axis[b].abs())).unwrap();
        let rest: Vec<String> = (0..3).filter(|&i| i != k).map(|i| mm(g.center[i])).collect();
        format!("{}({})", ["x", "y", "z"][k], rest.join(", "))
    }).collect();
    out.sort();
    out.dedup();
    out
}

/// N-315 (3): what a Loft's named sides make possible, each against a figure worked by hand. The
/// Loft: a square 20 x 20 at z 0 to 10 x 10 at z 20, a frustum of 20 / 3 (400 + 100 + 200) =
/// 4666.667 mm3; its sloping sides are trapezoids 20 and 10 wide and sqrt(20^2 + 5^2) high,
/// 15 sqrt(425) = 309.233 mm2 each. And the Loft of two equal squares 10 x 10, 20 high, for an
/// edge between two of its sides. Each was refused, or stored with no name, before the sides had
/// names (`loftnames1`, stage 1: a face without a name gives no sketch support, a Hole and a
/// pattern ask for a named straight edge, a Fillet's pick is stored as its point alone).
#[test]
fn a_lofts_named_sides_carry_a_sketch_a_hole_a_pattern_and_a_named_pick_by_the_hand_figures() {
    let near = |what: &str, v: f64, h: f64| assert!((v - h).abs() <= 1e-3, "{what}: {v}, by hand {h}");
    let mut lines = vec![];
    let taper = |d: &mut Document| loft(d, &[rect([0.; 2], 20., 20.), rect([0.; 2], 10., 10.)]);
    // The volume and the area of a sloping side (what Measure shows of a face: its area).
    let mut d = Document::new();
    let l = taper(&mut d);
    let m = build(&d, l);
    near("the tapered Loft's volume", m.volume, 20. / 3. * 700.);
    let front = m.face_info.iter().position(|f| f.normal.is_some_and(|n| n[1] < -0.9)).unwrap();
    near("a sloping side's area", m.face_info[front].area, 15. * 425f64.sqrt());
    let side = m.face_name(front).map(|p| format!("{} (curve {:?})", p.faces[0].role, p.faces[0].curve));
    assert_eq!(side.as_deref(), Some("side (curve Some(1))"));
    // Its words where a face is shown (selected, in Measure): the mesh's own description, and
    // the document's words for the stored pick.
    let pick = m.face_name(front).unwrap();
    assert_eq!(m.face_description(front), Some("the side of Loft 1 along Line 1"));
    assert_eq!(d.pick_description(pick), "the side of Loft 1 along Line 1");
    lines.push(format!("its words: selected \"{}\", the document's \"{}\"", m.face_description(front).unwrap(), d.pick_description(pick)));
    lines.push(format!("the tapered Loft: volume {} (by hand 4666.667), the front side's area {} (by hand 309.233), named {}", mm(m.volume), mm(m.face_info[front].area), side.unwrap()));
    // A sketch on the sloping front side: a 4 x 4 square about the face's middle, extruded 3: 48.
    let (name, grid, plane) = m.sketch_support(front).expect("a named planar side gives a sketch support");
    let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sk = d.add_sketch(plane);
    d.attach_sketch(sk, l, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    d.try_sketch_add(sk, rect([0.; 2], 4., 4.)).unwrap();
    let x = d.extrude(sk, 3.).unwrap();
    let ex = build(&d, x);
    near("the Extrude from the sloping side", ex.volume, 48.);
    lines.push(format!("a sketch on the sloping side, a 4 x 4 square extruded 3: {} (by hand 48.000)", mm(ex.volume)));
    // A Hole 2 across through the top, 3 from its front edge (y -5) and 2 from its left (x -5):
    // at (-3, -2).
    let mut d = Document::new();
    let l = taper(&mut d);
    let m = build(&d, l);
    let drill = FacePick { point: [0., 0., 20.], normal: [0., 0., 1.] };
    let top = m.face_name(m.face_at(drill.point, drill.normal).unwrap() as usize).cloned();
    let p = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), drill, top.as_ref()).unwrap();
    let (fe, le) = ([0., -5., 20.], [-5., 0., 20.]);
    let a = p.edge_at(m.edge_at(fe).unwrap() as usize, fe).expect("the top's front edge is a named straight edge");
    let b = p.edge_at(m.edge_at(le).unwrap() as usize, le).expect("the top's left edge is a named straight edge");
    let (_, names) = p.from_edges(&[a, b]).unwrap();
    let (at, names) = p.at_edge_distances(&names, [3., 2.]).unwrap();
    let h = d.hole(l, 2., None, at).unwrap();
    d.set_pick_names(h, names);
    let hb = bores(&build(&d, h), 2.);
    assert_eq!(hb, vec!["z(-3.000, -2.000)".to_string()]);
    lines.push(format!("a Hole 3 from the top's front edge and 2 from its left: {} (by hand z(-3.000, -2.000))", hb.join(" ")));
    // A Linear Pattern of a hole at (0, -2) along the top's front edge, 2 apart, three: x 0, 2,
    // 4 at y -2, or 0, -2, -4 by the edge's direction.
    let mut d = Document::new();
    let l = taper(&mut d);
    let seed = d.hole(l, 1., None, FacePick { point: [0., -2., 20.], normal: [0., 0., 1.] }).unwrap();
    let body = build(&d, seed);
    let edge = body.edge_at(fe).unwrap() as usize;
    let pat = d.pattern_on_edge(seed, 2., 3, body.straight_edge_name(edge).expect("the top's front edge gives a direction")).unwrap();
    let pb = bores(&build(&d, pat), 1.);
    let hand = |s: f64| (0..3).map(|i| format!("z({}, -2.000)", mm(s * 2. * i as f64))).collect::<Vec<_>>();
    let (mut up, mut down) = (hand(1.), hand(-1.));
    up.sort();
    down.sort();
    assert!(pb == up || pb == down, "{pb:?}");
    lines.push(format!("a Linear Pattern along the top's front edge, 2 apart: {} (by hand x 0, 2, 4 or 0, -2, -4 at y -2)", pb.join(" ")));
    // A Fillet and a Chamfer of 1 on the edge between two sides of the Loft of equal squares
    // (Line 2 / Line 3, at x 5, y 5), stored with names: 20 (1 - pi / 4) and 20 / 2.
    for chamfer in [false, true] {
        let mut d = Document::new();
        let l = loft(&mut d, &[rect([0.; 2], 10., 10.), rect([0.; 2], 10., 10.)]);
        let m = build(&d, l);
        let at = [5., 5., 10.];
        let name = m.edge_name(m.edge_at(at).unwrap() as usize).expect("the edge between two named sides has a name");
        let words = name.faces.iter().map(|f| format!("{} {:?}", f.role, f.curve)).collect::<Vec<_>>().join(" / ");
        let f = if chamfer { d.chamfer(l, 1., vec![at]) } else { d.fillet(l, 1., vec![at]) }.unwrap();
        d.set_pick_names(f, vec![Some(name)]);
        let took = 2000. - build(&d, f).volume;
        let hand = if chamfer { 10. } else { 20. * (1. - std::f64::consts::PI / 4.) };
        near(if chamfer { "the Chamfer" } else { "the Fillet" }, took, hand);
        lines.push(format!("a {} of 1 on the edge {words}, stored with its names: takes {} (by hand {})",
            if chamfer { "Chamfer" } else { "Fillet" }, mm(took), mm(hand)));
    }
    eprintln!("{}", lines.join("\n"));
}

/// N-315 (2): a Loft's `section cap` is a cap where the one rule asks which faces a side stops
/// at (N-151, N-158). A Loft of two equal squares 10 x 10 (z 0 to 20); a cut's slot (a box
/// x -1..1, y -8..-2, z 15..25) cuts its top front edge in two, so each piece is stored with its
/// ends. A Fillet of 1 on the left piece (x -5..-1), between a side and the section cap:
/// 2000 - 30 - 4 (1 - pi/4). The cut moved 5 back (y -3..3) no longer touches the edge, which
/// runs whole from side to side, the whole of what the side and the section cap have in common:
/// the Fillet rounds it whole and says the end it was picked at is elsewhere, 2000 - 60 -
/// 10 (1 - pi/4). Were the section cap not a cap, the edge would be "changed" and the Fillet
/// would fail.
#[test]
fn a_fillet_on_a_lofts_edge_between_a_side_and_its_section_cap_follows_the_whole_edge_and_says_so() {
    let mut d = Document::new();
    let l = loft(&mut d, &[rect([0.; 2], 10., 10.), rect([0.; 2], 10., 10.)]);
    let s = section(&mut d, Plane::Xy, [0., 0., 15.], rect([0., -5.], 2., 6.));
    let tool = d.extrude(s, 10.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[l, tool]).unwrap();
    let part = build(&d, cut);
    let at = [-3., -5., 20.];
    let name = part.edge_name(part.edge_at(at).unwrap() as usize).expect("the left piece of the Loft's top front edge has a name");
    let mut roles: Vec<&str> = name.faces.iter().map(|f| f.role.as_str()).collect();
    roles.sort();
    assert_eq!(roles, ["section cap", "side"], "{name:?}");
    assert_eq!(name.ends.len(), 2, "a piece is stored with its ends: {name:?}");
    let f = d.fillet(cut, 1., vec![at]).unwrap();
    d.set_pick_names(f, vec![Some(name)]);
    let row = |d: &Document| {
        let h = d.build_history(f, &mut MeshEngine::new(), &|| false).unwrap();
        let r = &h.rows[&f];
        (r.reason().map(str::to_owned), r.mesh.as_ref().map(|m| m.volume), r.mesh.as_ref().map_or(0, |m| m.unheld_ends.iter().filter(|u| u.owner == f).count()))
    };
    let fill = 1. - std::f64::consts::PI / 4.;
    let (why, v0, unheld) = row(&d);
    assert_eq!((why, unheld), (None, 0));
    assert!((v0.unwrap() - (2000. - 30. - 4. * fill)).abs() < 1e-3, "as picked: {v0:?}");
    d.set_position(tool, [0., 5., 0.]);
    let (why, v, unheld) = row(&d);
    assert_eq!(why, None, "the Fillet after the cut moved");
    assert!((v.unwrap() - (2000. - 60. - 10. * fill)).abs() < 1e-3, "after: {v:?}, by hand {}", 2000. - 60. - 10. * fill);
    assert_eq!(unheld, 1, "the end it was picked at is said to be elsewhere");
    eprintln!("a Fillet on a piece of a Loft's top front edge: {} as picked (by hand {}), {} after the cut moved off the edge (by hand {}), one end said elsewhere",
        mm(v0.unwrap()), mm(2000. - 30. - 4. * fill), mm(v.unwrap()), mm(2000. - 60. - 10. * fill));
}
