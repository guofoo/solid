//! Replace Reference never leaves a feature standing on another part (review J, findings 3).
//! A sketch whose feature is joined to, cut from or drilled into a part stays on that part; a
//! sketch with nothing built from it, or whose feature is a body of its own, may move to any
//! part, and is then that part's wholly.
#[path = "support/temp_place.rs"]
mod temp_place;

use solid_engine::{Engine, MeshEngine, Outline, Plane};
use solid_model::{Axis, CombineMode, Document, FixedFace, HoleSpec, PatternKind, Shape, ShapeKind};
use std::f64::consts::PI;

const BOSS: f64 = 27. * PI; // a circle of radius 3, 3 high

/// A plate 60 x 10 x 40 (Part 1) and a box 20 x 20 x 20 at x = 100 (Part 2).
fn scene() -> (Document, u64, u64) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xz);
    d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [60., 40.] }).unwrap();
    let plate = d.extrude(s, 10.).unwrap();
    let other = d.add(ShapeKind::Box);
    d.set_shape(other, Shape::Box { width: 20., height: 20., depth: 20. });
    d.set_position(other, [100., 10., 0.]);
    (d, plate, other)
}

/// The face of `body` under `at` (in the body's own frame) as Replace Reference takes it.
fn attach(d: &mut Document, e: &mut MeshEngine, sketch: u64, body: u64, at: [f64; 3]) -> Result<String, String> {
    let m = e.build(&d.tagged_solid_of(body).unwrap()).unwrap();
    let face = m.face_at(at, [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(face).unwrap();
    let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    d.attach_sketch(sketch, body, name, grid, plane, (frame.position, frame.rotation))
}

fn sketch_on_plate(d: &mut Document, e: &mut MeshEngine, plate: u64, fixed: bool) -> u64 {
    if fixed {
        return d.add_face_sketch_placed(Plane::Xz, [0., 10., 0.], [0.; 3], Some((FixedFace::Triangles, plate))).unwrap();
    }
    let s = d.add_sketch(Plane::Xz);
    attach(d, e, s, plate, [0., 10., 0.]).unwrap();
    s
}

/// Every part as (name, volume, lowest x, highest x) in the world.
fn parts(d: &Document, e: &mut MeshEngine) -> Vec<(String, f64, f64, f64)> {
    let roots: Vec<_> = d.roots().iter().filter(|i| i.is_body()).map(|i| i.id).collect();
    roots.into_iter().map(|id| {
        let m = e.build(&d.tagged_solid_of(id).unwrap()).unwrap();
        let x = d.item(id).unwrap().position[0];
        (d.part_name(id).unwrap(), m.volume, m.min[0] as f64 + x, m.max[0] as f64 + x)
    }).collect()
}

fn near(a: f64, b: f64) -> bool { (a - b).abs() < 1e-3 }

/// A refusal changes nothing: no item, no undo step, no revision.
fn refused(d: &mut Document, e: &mut MeshEngine, sketch: u64, body: u64, at: [f64; 3]) -> String {
    let (items, json, undo, revision) = (d.items().to_vec(), d.to_json(), d.undo_description(), d.revision());
    let why = attach(d, e, sketch, body, at).unwrap_err();
    assert_eq!(d.items(), items);
    assert_eq!(d.to_json(), json);
    assert_eq!(d.undo_description(), undo);
    assert_eq!(d.revision(), revision);
    assert!(d.check_sketch_move(sketch, body).is_err());
    why
}

#[test]
fn a_joined_boss_keeps_its_sketch_on_its_part_attached_or_fixed() {
    for fixed in [false, true] {
        let mut e = MeshEngine::new();
        let (mut d, plate, other) = scene();
        let s = sketch_on_plate(&mut d, &mut e, plate, fixed);
        d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
        d.extrude_on_body(CombineMode::Union, plate, s, 3.).unwrap();
        let before = parts(&d, &mut e);
        let why = refused(&mut d, &mut e, s, other, [0., 10., 0.]);
        assert_eq!(why, "Extrude 2 is a boss of Extrude 1, in Part 1. Pick a flat face of Extrude 1.", "fixed {fixed}");
        assert_eq!(parts(&d, &mut e), before);
        assert_eq!(d.sketch_stock(s), Some((plate, false)));
        // On the same part it still moves, and the boss with it.
        attach(&mut d, &mut e, s, plate, [-20., 10., 10.]).unwrap();
        let after = parts(&d, &mut e);
        assert!(near(after[1].1, 24000. + BOSS) && near(after[1].3, 30.), "{after:?}");
        assert!(after.iter().any(|p| p.0 == "Part 2" && near(p.1, 8000.) && near(p.2, 90.)), "{after:?}");
    }
}

#[test]
fn a_cut_and_a_hole_at_the_sketch_points_keep_their_sketch_on_their_part() {
    for (what, words) in [("cut", "Extrude 2 is a cut in Extrude 1, in Part 1."), ("hole", "Hole 1 is a hole in Extrude 1, in Part 1.")] {
        let mut e = MeshEngine::new();
        let (mut d, plate, other) = scene();
        let s = sketch_on_plate(&mut d, &mut e, plate, false);
        if what == "cut" {
            d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
            d.extrude_on_body(CombineMode::Cut, plate, s, -4.).unwrap();
        } else {
            d.sketch_add_point(s, [8., 0.], &[]).unwrap();
            d.hole_at_sketch_points(plate, s, HoleSpec::default(), 2., Some(5.)).unwrap();
        }
        let before = parts(&d, &mut e);
        let why = refused(&mut d, &mut e, s, other, [0., 10., 0.]);
        assert_eq!(why, format!("{words} Pick a flat face of Extrude 1."));
        assert_eq!(parts(&d, &mut e), before);
    }
}

#[test]
fn a_part_made_by_duplicate_is_another_part() {
    let mut e = MeshEngine::new();
    let (mut d, plate, _) = scene();
    let s = sketch_on_plate(&mut d, &mut e, plate, false);
    d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    let (root, _) = d.extrude_on_body(CombineMode::Union, plate, s, 3.).unwrap();
    let copy = d.duplicate(&[root])[0];
    let copied_plate = d.inputs_of(copy)[0].id;
    let why = refused(&mut d, &mut e, s, copied_plate, [-20., 10., 0.]);
    assert_eq!(why, "Extrude 2 is a boss of Extrude 1, in Part 1. Pick a flat face of Extrude 1.");
}

#[test]
fn a_face_of_a_patterns_copy_is_the_same_part() {
    // Two plates stacked 30 apart by a Linear Pattern: the copy's top is at y = 40.
    let mut e = MeshEngine::new();
    let (mut d, plate, _) = scene();
    let row = d.pattern(plate, PatternKind::Linear { axis: Axis::Y, spacing: 30., count: 2 }).unwrap();
    let s = d.add_sketch(Plane::Xz);
    attach(&mut d, &mut e, s, row, [0., 10., 0.]).unwrap();
    d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    let (root, _) = d.extrude_on_body(CombineMode::Union, row, s, 3.).unwrap();
    d.check_sketch_move(s, row).unwrap();
    let status = attach(&mut d, &mut e, s, row, [0., 40., 0.]).unwrap();
    assert_eq!(status, "Updated Sketch 2. It moved from the top of Extrude 1 to the top of Extrude 1, copy 2 of Linear Pattern 1.");
    let m = e.build(&d.tagged_solid_of(root).unwrap()).unwrap();
    assert!(near(m.volume, 48000. + BOSS), "{}", m.volume);
    assert!(m.face_at([8., 43., 0.], [0., 1., 0.]).is_some() && near(m.max[1] as f64, 43.));
}

#[test]
fn a_sketch_with_nothing_built_moves_to_another_part_wholly() {
    let mut e = MeshEngine::new();
    let (mut d, plate, other) = scene();
    let s = sketch_on_plate(&mut d, &mut e, plate, false);
    d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    d.sketch_add_point(s, [-5., 0.], &[]).unwrap();
    let status = attach(&mut d, &mut e, s, other, [0., 10., 0.]).unwrap();
    assert_eq!(status, "Updated Sketch 2. It moved from the top of Extrude 1 to the top of Box 1. It now belongs to Part 2: a boss, a cut or a Hole made from it goes into Part 2.");
    // Its stock, what a boss joins and what a Hole drills: all Part 2.
    assert_eq!(d.sketch_stock(s), Some((other, false)));
    assert_eq!(d.extrusion_inputs(CombineMode::Union, &[s], None).unwrap(), Some((s, other)));
    let mut hole = Document::from_json(&d.to_json()).unwrap();
    let h = hole.hole_at_sketch_points(other, s, HoleSpec::default(), 2., Some(5.)).unwrap();
    let m = e.build(&hole.tagged_solid_of(h).unwrap()).unwrap();
    assert!(near(m.volume, 8000. - 5. * PI), "{}", m.volume);
    let (root, _) = d.extrude_on_body(CombineMode::Union, other, s, 3.).unwrap();
    let after = parts(&d, &mut e);
    assert_eq!(after.len(), 2);
    assert!(near(after[0].1, 24000.) && near(after[0].3, 30.), "{after:?}");
    assert!(near(after[1].1, 8000. + BOSS) && near(after[1].3, 111.), "{after:?}");
    assert_eq!(d.part_name(root).unwrap(), "Part 2");
}

#[test]
fn a_separate_body_moves_with_its_sketch_and_stays_separate() {
    let mut e = MeshEngine::new();
    let (mut d, plate, other) = scene();
    let s = sketch_on_plate(&mut d, &mut e, plate, false);
    d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    d.set_separate_body(s, true);
    d.extrude(s, 3.).unwrap();
    let status = attach(&mut d, &mut e, s, other, [0., 10., 0.]).unwrap();
    assert!(status.ends_with("Extrude 2 stays a separate body, now on Part 2."), "{status}");
    assert_eq!(d.sketch_stock(s), Some((other, true)));
    let after = parts(&d, &mut e);
    assert!(after.iter().any(|p| near(p.1, BOSS) && near(p.2, 105.) && near(p.3, 111.)), "{after:?}");
    assert!(after.iter().any(|p| near(p.1, 24000.)) && after.iter().any(|p| near(p.1, 8000.)));
}

#[test]
fn the_first_sketch_of_a_part_carries_the_whole_part_and_it_stays_its_own() {
    // The plate's sketch is used by Extrude 1, and a boss is joined to Extrude 1: moving the
    // plate's sketch takes the whole of Part 1 with it, still a part of its own.
    let mut e = MeshEngine::new();
    let (mut d, plate, other) = scene();
    let base = d.inputs_of(plate)[0].id;
    let s = sketch_on_plate(&mut d, &mut e, plate, false);
    d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    d.extrude_on_body(CombineMode::Union, plate, s, 3.).unwrap();
    let status = attach(&mut d, &mut e, base, other, [0., 10., 0.]).unwrap();
    assert!(status.ends_with("Part 1 stays a part of its own, now on Part 2."), "{status}");
    assert_eq!(d.sketch_stock(base), Some((other, true)));
    let after = parts(&d, &mut e);
    assert!(after.iter().any(|p| near(p.1, 24000. + BOSS) && near(p.2, 70.)), "{after:?}");
}

#[test]
fn undo_and_redo_of_a_move_to_another_part_and_files_after_each() {
    let mut e = MeshEngine::new();
    let place = temp_place::TempPlace::new("replace-reference-parts");
    let (mut d, plate, other) = scene();
    let joined = sketch_on_plate(&mut d, &mut e, plate, false);
    d.sketch_add(joined, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    d.extrude_on_body(CombineMode::Union, plate, joined, 3.).unwrap();
    let free = d.add_sketch(Plane::Xz);
    attach(&mut d, &mut e, free, plate, [0., 10., 0.]).unwrap();
    d.sketch_add(free, Outline::Circle { center: [-8., 0.], radius: 2. }).unwrap();
    // Refused, then saved: the file is what it was.
    let path = place.join("refused.solid");
    d.save(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    refused(&mut d, &mut e, joined, other, [0., 10., 0.]);
    d.save(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    // Allowed, undone, redone, saved and opened again.
    let before = (d.items().to_vec(), parts(&d, &mut e));
    attach(&mut d, &mut e, free, other, [0., 10., 0.]).unwrap();
    let moved = (d.items().to_vec(), d.sketch_stock(free));
    assert_eq!(moved.1, Some((other, false)));
    assert!(d.undo());
    assert_eq!((d.items().to_vec(), parts(&d, &mut e)), before);
    assert_eq!(d.sketch_stock(free), Some((plate, false)));
    assert!(d.redo());
    assert_eq!((d.items().to_vec(), d.sketch_stock(free)), moved);
    let path = place.join("allowed.solid");
    d.save(&path).unwrap();
    let back = Document::open(&path).unwrap();
    assert_eq!(back.sketch_stock(free), Some((other, false)));
    assert_eq!(parts(&back, &mut e), parts(&d, &mut e));
    assert_eq!(back.check_sketch_move(joined, other).unwrap_err(), "Extrude 2 is a boss of Extrude 1, in Part 1. Pick a flat face of Extrude 1.");
}

// Review I2, finding 6: "the same part" is the body the feature works on, where it works on
// it. A later Union, Cut or Intersect with another body, either operand, does not widen it.

/// The reviewer's L bracket with a tab, and a rib drawn on the tab's side: (rib, sketch, stock).
fn ribbed(d: &mut Document, e: &mut MeshEngine) -> (u64, u64, u64) {
    use solid_engine::Segment;
    let line = |to| Segment::Line { to };
    let path = d.add_sketch(Plane::Xy);
    d.sketch_add_path(path, [0., 0.], &[[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.], [0., 0.]].map(line), &[]).unwrap();
    let stock = d.extrude(path, 80.).unwrap();
    d.set_extrude(stock, 80., true);
    let tab = d.add(ShapeKind::Box);
    d.set_shape(tab, Shape::Box { width: 4., height: 2., depth: 12. });
    d.set_position(tab, [-2., 20., 6.]);
    let part = d.combine(CombineMode::Union, &[stock, tab]).unwrap();
    let m = e.build(&d.tagged_solid_of(part).unwrap()).unwrap();
    let face = m.face_at([-2., 20., 12.], [0., 0., 1.]).unwrap() as usize;
    let (n, g, p) = m.sketch_support(face).unwrap();
    let f = m.resolve_sketch_plane(&n, &g, p).unwrap();
    let sk = d.add_sketch(p);
    d.attach_sketch(sk, part, n, g, p, (f.position, f.rotation)).unwrap();
    let uv = |pt: [f64; 3]| { let (a, b, _) = f.axes(); [a, b].map(|u| (0..3).map(|k| u[k] * (pt[k] - f.position[k])).sum()) };
    d.sketch_add_path(sk, uv([6., 36., 12.]), &[line(uv([36., 6., 12.]))], &[]).unwrap();
    let rib = d.commit_built_section(d.revision(), &solid_model::Kind::Rib { source: part, sketch: sk, thickness: 6., flipped: false }).unwrap();
    (rib, sk, part)
}

/// A box 20 x 20 x 20 at x = 100, a part of its own.
fn far_box(d: &mut Document) -> u64 {
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, Shape::Box { width: 20., height: 20., depth: 20. });
    d.set_position(b, [100., 10., 0.]);
    b
}

/// One case of the table: the document, the sketch, the face given to it (body, point in the
/// body's frame) and what must happen.
struct Case { doc: Document, sketch: u64, body: u64, at: [f64; 3], want: Result<&'static str, String> }

fn case(name: &str, e: &mut MeshEngine) -> Case {
    let (mut d, plate, other) = scene();
    let feature = |d: &mut Document, e: &mut MeshEngine, what: &str| -> (u64, u64) {
        let s = sketch_on_plate(d, e, plate, what == "fixed boss");
        match what {
            "hole" => {
                d.sketch_add_point(s, [8., 0.], &[]).unwrap();
                (d.hole_at_sketch_points(plate, s, HoleSpec::default(), 2., Some(5.)).unwrap(), s)
            }
            "nothing" => { d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap(); (plate, s) }
            "separate" => {
                d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
                d.set_separate_body(s, true);
                d.extrude(s, 3.).unwrap();
                (plate, s)
            }
            _ => {
                d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
                let mode = if what == "cut" { CombineMode::Cut } else { CombineMode::Union };
                (d.extrude_on_body(mode, plate, s, if what == "cut" { -4. } else { 3. }).unwrap().0, s)
            }
        }
    };
    let refused = |words: &str| Err(words.to_string());
    let boss_words = "Extrude 2 is a boss of Extrude 1, in Part 1. Pick a flat face of Extrude 1.";
    let cut_words = "Extrude 2 is a cut in Extrude 1, in Part 1. Pick a flat face of Extrude 1.";
    let top = [0., 10., 0.];
    let (sketch, body, at, want) = match name {
        "joined boss, another part" => { let (_, s) = feature(&mut d, e, "boss"); (s, other, top, refused(boss_words)) }
        "fixed joined boss, another part" => { let (_, s) = feature(&mut d, e, "fixed boss"); (s, other, top, refused(boss_words)) }
        "cut, another part" => { let (_, s) = feature(&mut d, e, "cut"); (s, other, top, refused(cut_words)) }
        "Hole at its points, another part" => {
            let (_, s) = feature(&mut d, e, "hole");
            (s, other, top, refused("Hole 1 is a hole in Extrude 1, in Part 1. Pick a flat face of Extrude 1."))
        }
        "rib, another part" => {
            d = Document::new();
            let (_, s, _) = ribbed(&mut d, e);
            let far = far_box(&mut d);
            (s, far, top, refused("Rib 1 is a rib of Union 1, in Part 1. Pick a flat face of Union 1."))
        }
        "joined boss, its own stock" => { let (_, s) = feature(&mut d, e, "boss"); (s, plate, [-20., 10., 10.], Ok("Updated Sketch 2")) }
        "joined boss, the face its own feature made" => {
            let (root, s) = feature(&mut d, e, "boss");
            (s, root, [-20., 10., 0.], refused("A sketch cannot follow a face that depends on that sketch. Pick a face below its feature."))
        }
        "nothing built, another part" => { let (_, s) = feature(&mut d, e, "nothing"); (s, other, top, Ok("It now belongs to Part 2")) }
        "separate body, another part" => { let (_, s) = feature(&mut d, e, "separate"); (s, other, top, Ok("Extrude 2 stays a separate body, now on Part 2.")) }
        "first sketch of a part, another part" => {
            feature(&mut d, e, "boss");
            let base = d.inputs_of(plate)[0].id;
            (base, other, top, Ok("Part 1 stays a part of its own, now on Part 2."))
        }
        "joined boss, a Duplicate of its part" => {
            let (root, s) = feature(&mut d, e, "boss");
            let copy = d.duplicate(&[root])[0];
            let copied = d.inputs_of(copy)[0].id;
            (s, copied, [-20., 10., 0.], refused(boss_words))
        }
        "joined boss, a Pattern copy of its stock" => {
            let row = d.pattern(plate, PatternKind::Linear { axis: Axis::Y, spacing: 30., count: 2 }).unwrap();
            let s = d.add_sketch(Plane::Xz);
            attach(&mut d, e, s, row, top).unwrap();
            d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
            d.extrude_on_body(CombineMode::Union, row, s, 3.).unwrap();
            (s, row, [0., 40., 0.], Ok("copy 2 of Linear Pattern 1"))
        }
        // The new lines (review I2): another operand of a later two-body feature.
        _ => {
            let (what, outer, first) = later(name);
            let (root, s) = if what == "rib" {
                d = Document::new();
                let (rib, s, _) = ribbed(&mut d, e);
                (rib, s)
            } else { feature(&mut d, e, what) };
            let mut body = if what == "rib" { far_box(&mut d) } else { other };
            if name.contains("pattern") {
                body = d.pattern(body, PatternKind::Linear { axis: Axis::Y, spacing: 30., count: 2 }).unwrap();
            }
            let inputs = if first { [root, body] } else { [body, root] };
            let joined = d.combine(outer, &inputs).unwrap();
            if name.contains("suppressed") { d.set_suppressed(joined, true); }
            // The top of the pattern's copy: the highest flat face of the row, in its frame.
            let at = if name.contains("pattern") {
                let m = e.build(&d.tagged_solid_of(body).unwrap()).unwrap();
                [(m.min[0] + m.max[0]) as f64 / 2., m.max[1] as f64, (m.min[2] + m.max[2]) as f64 / 2.]
            } else { top };
            // The joined part is named after its first body: Part 2 when the other comes first.
            let part = d.part_name(joined).unwrap();
            let words = match what {
                "boss" => boss_words.to_string(),
                "cut" => cut_words.to_string(),
                "hole" => "Hole 1 is a hole in Extrude 1, in Part 1. Pick a flat face of Extrude 1.".into(),
                _ => "Rib 1 is a rib of Union 1, in Part 1. Pick a flat face of Union 1.".into(),
            }.replace("Part 1", &part);
            (s, body, at, Err(words))
        }
    };
    Case { doc: d, sketch, body, at, want: want.map_err(|w| w.to_string()) }
}

/// "boss/cut/hole/rib in a Union/Cut/Intersect, first/second [, suppressed][, pattern]".
fn later(name: &str) -> (&str, CombineMode, bool) {
    let what = name.split(' ').next().unwrap();
    let outer = if name.contains("in a Union") { CombineMode::Union } else if name.contains("in a Cut") { CombineMode::Cut } else { CombineMode::Intersect };
    (what, outer, name.contains(", first"))
}

#[test]
fn the_table_of_replace_reference_holds_line_by_line() {
    let place = temp_place::TempPlace::new("replace-reference-table");
    let mut lines: Vec<String> = [
        "joined boss, another part", "fixed joined boss, another part", "cut, another part",
        "Hole at its points, another part", "rib, another part", "joined boss, its own stock",
        "joined boss, the face its own feature made", "nothing built, another part",
        "separate body, another part", "first sketch of a part, another part",
        "joined boss, a Duplicate of its part", "joined boss, a Pattern copy of its stock",
    ].map(String::from).to_vec();
    for what in ["boss", "cut", "hole", "rib"] {
        for outer in ["Union", "Cut", "Intersect"] {
            for order in ["first", "second"] {
                lines.push(format!("{what} in a {outer}, {order}: the other operand"));
            }
        }
    }
    lines.push("cut in a Union, first: the other operand, suppressed".into());
    lines.push("cut in a Union, second: the other operand, a pattern copy in it".into());
    let mut e = MeshEngine::new();
    let mut failures = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        let Case { mut doc, sketch, body, at, want } = case(line, &mut e);
        let path = place.join(&format!("{n}.solid"));
        doc.save(&path).unwrap();
        let before = std::fs::read(&path).unwrap();
        let undo = doc.undo_description();
        let got = attach(&mut doc, &mut e, sketch, body, at);
        let wrong = match (&want, &got) {
            (Err(words), Err(why)) if why != words => Some(format!("refused in other words: {why}")),
            (Err(_), Err(_)) => {
                doc.save(&path).unwrap();
                (std::fs::read(&path).unwrap() != before || doc.undo_description() != undo)
                    .then(|| "the file or the history changed after a refusal".to_string())
            }
            (Ok(words), Ok(status)) if !status.contains(words) => Some(format!("moved with other words: {status}")),
            // The same face again changes nothing, and leaves nothing to undo.
            (Ok(_), Ok(_)) if doc.undo_description() == undo => None,
            (Ok(_), Ok(_)) => {
                let undone = doc.undo() && { doc.save(&path).unwrap(); std::fs::read(&path).unwrap() == before };
                (!undone || !doc.redo()).then(|| "Undo is not the file before, or Redo failed".to_string())
            }
            _ => Some(format!("wanted {want:?}, got {got:?}")),
        };
        if let Some(wrong) = wrong { failures.push(format!("{line}: {wrong}")); }
        println!("TABLE {line}: {}", match &got { Ok(s) => format!("moved: {s}"), Err(w) => format!("refused: {w}") });
    }
    assert!(failures.is_empty(), "{} of {} lines do not hold:\n{}", failures.len(), lines.len(), failures.join("\n"));
}
