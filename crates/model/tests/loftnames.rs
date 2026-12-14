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
use solid_engine::{Engine, Mesh, MeshEngine, Outline, Plane, Segment};
use solid_model::{Document, ItemId, Shape, ShapeKind};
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
