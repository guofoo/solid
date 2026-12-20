//! A part that can be exact stays exact (decision N-081): a dimensioned profile resized
//! through its dimensions, and a Revolve whose profile touches its axis. The fixtures are
//! the fourth by-hand session's own saved parts, kept under tools/gate/parts.
#[path = "support/display_final.rs"]
mod display_final;
use display_final::FinalSession;
#[path = "support/trim_check.rs"]
mod trim_check;
#[allow(unused_imports)]
use trim_check::Checked;
#[path = "support/temp_place.rs"]
mod temp_place;
use solid_engine::{Constraint::*, Mesh, Outline, Plane, Segment};
use solid_model::{Document, ItemId};
use std::f64::consts::PI;
use std::sync::Arc;

fn open(name: &str) -> Document {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/gate/parts").join(name);
    Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap()
}
fn named(d: &Document, name: &str) -> ItemId {
    d.items().iter().find(|i| i.name == name).unwrap().id
}
fn exact(e: &mut FinalSession, d: &Document, id: ItemId, what: &str) -> Arc<Mesh> {
    let mesh = e.build(d.tagged_solid_of(id).unwrap(), what).unwrap_or_else(|err| panic!("{what}: {err:?}"));
    assert!(mesh.exact, "{what}: about {} ({:?})", mesh.volume, mesh.approximation_reason());
    mesh
}
// Volumes by formula agree to 1e-3 mm3; a hand value is given to three decimals.
fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-3, "{what}: {a} against {b}");
}

// The pillow block's profile: a base `length` long and 12 high, a pedestal 60 wide whose
// half-round top (R30) is centred `boss` above the base's bottom, a bore of `bore` diameter
// at that centre; extruded 50.
fn pillow_extrusion(length: f64, boss: f64, bore: f64) -> f64 {
    50. * (length * 12. + 60. * (boss - 12.) + PI * 900. / 2. - PI * bore * bore / 4.)
}

// The pillow block's dimensions: the base's length, its right end from the vertical axis,
// and the bore centre's height above the base.
const BASE: u32 = 13;
const RIGHT_END: u32 = 19;
const BOSS: u32 = 16;

/// What each feature after the extrusion adds, measured on the exact part as the tester left it.
struct Steps { extrusion: f64, before_oil_hole: f64, chamfers: f64 }
fn steps(e: &mut FinalSession, d: &Document, what: &str) -> Steps {
    let items = ["Extrude 1", "Mirror 2", "Cut 2", "Chamfer 1"]
        .into_iter()
        .map(|part| (format!("{what} {part}"), d.tagged_solid_of(named(d, part)).unwrap()))
        .collect();
    let built: Vec<f64> = e
        .build_batch(items)
        .into_iter()
        .zip(["Extrude 1", "Mirror 2", "Cut 2", "Chamfer 1"])
        .map(|(res, part)| {
            let mesh = res.unwrap_or_else(|err| panic!("{what} {part}: {err:?}"));
            assert!(mesh.exact, "{what} {part}: about {} ({:?})", mesh.volume, mesh.approximation_reason());
            mesh.volume
        })
        .collect();
    let [extrusion, before_oil_hole, cut, chamfers] = [built[0], built[1], built[2], built[3]];
    Steps { extrusion, before_oil_hole: before_oil_hole - extrusion, chamfers: chamfers - cut }
}

#[test]
fn the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them() {
    let mut e = FinalSession::new();
    // By hand: 191,555.398 as built; the 160 base adds 40 x 12 x 50; the boss at 60 with a
    // 40 bore leaves the oil hole in the bore and its chamfers at R20.
    let v1 = open("pillow-v1.solid");
    near(exact(&mut e, &v1, named(&v1, "Chamfer 1"), "v1").volume, 191555.398, "v1");
    let reference = steps(&mut e, &v1, "v1");
    near(reference.extrusion, pillow_extrusion(120., 45., 35.), "v1 extrusion");
    near(reference.chamfers, -2. * PI * (17.5 + 1. / 3.), "v1 chamfers");
    let wide = open("pillow-160-approx.solid");
    near(exact(&mut e, &wide, named(&wide, "Chamfer 1"), "160").volume, 191555.398 + 24000., "160");
    let tall = open("pillow-h60-approx.solid");
    let tall_steps = steps(&mut e, &tall, "h60");
    near(tall_steps.extrusion, pillow_extrusion(120., 60., 40.), "h60 extrusion");
    near(tall_steps.before_oil_hole, reference.before_oil_hole, "h60 fillets, ribs and slots");
    near(tall_steps.chamfers, -2. * PI * (20. + 1. / 3.), "h60 chamfers");
}

#[test]
fn the_pillow_block_base_resized_every_10_mm_centred_and_off_centre_stays_exact() {
    let mut e = FinalSession::new();
    let v1 = open("pillow-v1.solid");
    let reference = steps(&mut e, &v1, "v1");
    let sketch = named(&v1, "Sketch 1");
    for centred in [true, false] {
        for length in (100..=200).step_by(10).map(f64::from) {
            let what = format!("base {length} {}", if centred { "centred" } else { "off centre" });
            let mut d = Document::from_json(&v1.to_json()).unwrap();
            d.sketch_set_dimension(sketch, BASE, length).unwrap();
            // Off centre: the right end stays at 60 and the base grows to the left.
            if centred { d.sketch_set_dimension(sketch, RIGHT_END, length / 2.).unwrap(); }
            near(exact(&mut e, &d, named(&d, "Extrude 1"), &what).volume, pillow_extrusion(length, 45., 35.), &what);
            // Where the base still holds the slots (a base end 60 or more from the middle),
            // every feature after the extrusion adds what it added at 120. Below that the slot
            // sketch loses the face it stands on and says so (not a question of exactness).
            if centred && length >= 120. || length >= 180. {
                let resized = steps(&mut e, &d, &what);
                near(resized.before_oil_hole, reference.before_oil_hole, &what);
                near(resized.chamfers, reference.chamfers, &what);
            } else {
                match e.build(d.tagged_solid_of(named(&d, "Chamfer 1")).unwrap(), &what) {
                    Ok(mesh) => assert!(mesh.exact, "{what}: about {} ({:?})", mesh.volume, mesh.approximation_reason()),
                    Err(err) => assert!(err.message.starts_with("Sketch 3: could not verify the side of Extrude 1"), "{what}: {}", err.message),
                }
            }
        }
    }
}

#[test]
fn the_pillow_block_boss_raised_from_45_to_80_stays_exact_and_survives_undo_and_redo() {
    let mut e = FinalSession::new();
    let v1 = open("pillow-v1.solid");
    let reference = steps(&mut e, &v1, "v1");
    let sketch = named(&v1, "Sketch 1");
    for boss in (45..=80).step_by(5).map(f64::from) {
        let what = format!("boss {boss}");
        let mut d = Document::from_json(&v1.to_json()).unwrap();
        d.sketch_set_dimension(sketch, BOSS, boss).unwrap();
        let resized = steps(&mut e, &d, &what);
        near(resized.extrusion, pillow_extrusion(120., boss, 35.), &what);
        near(resized.before_oil_hole, reference.before_oil_hole, &what);
        near(resized.chamfers, reference.chamfers, &what);
    }
    // The tester's own edit: 120 to 160 and 60 to 80, then Undo and Redo of both.
    let mut d = Document::from_json(&v1.to_json()).unwrap();
    d.sketch_set_dimension(sketch, BASE, 160.).unwrap();
    d.sketch_set_dimension(sketch, RIGHT_END, 80.).unwrap();
    let root = named(&d, "Chamfer 1");
    near(exact(&mut e, &d, root, "160").volume, 215555.398, "160");
    assert!(d.undo() && d.undo());
    near(exact(&mut e, &d, root, "undone").volume, 191555.398, "undone");
    assert!(d.redo() && d.redo());
    near(exact(&mut e, &d, root, "redone").volume, 215555.398, "redone");
    let reopened = Document::from_json(&d.to_json()).unwrap();
    near(exact(&mut e, &reopened, root, "reopened").volume, 215555.398, "reopened");
}

#[test]
fn an_older_file_opened_and_resized_stays_exact() {
    // samples/plate.solid is file version 9: a plate 100 x 50 with a rounded corner, a
    // slot of two arcs and two holes, its length dimensioned from a fixed corner.
    let mut e = FinalSession::new();
    let plate = Document::from_json(include_str!("../../../samples/plate.solid")).unwrap();
    let extrusion = named(&plate, "Extrude 1");
    let sketch = named(&plate, "Sketch 1");
    let before = exact(&mut e, &plate, extrusion, "plate").volume;
    for length in (60..=200).step_by(10).map(f64::from) {
        let mut d = Document::from_json(&plate.to_json()).unwrap();
        d.sketch_set_dimension(sketch, 20, length).unwrap();
        let what = format!("plate {length}");
        near(exact(&mut e, &d, extrusion, &what).volume, before + (length - 100.) * 50. * 8., &what);
    }
}

fn new_sketch() -> (Document, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    (d, s)
}
fn edges(d: &Document, s: ItemId, outline: u64) -> Vec<u32> {
    let solid_model::Kind::Sketch(sketch) = &d.item(s).unwrap().kind else { panic!() };
    sketch.outlines.iter().find(|(k, _)| *k == outline).unwrap().1.clone()
}
fn curve(d: &Document, s: ItemId, id: u32) -> solid_engine::Curve {
    d.sketch_geometry(s).unwrap().curves.into_iter().find(|(k, _)| *k == id).unwrap().1
}

#[test]
fn a_slot_a_trimmed_keyhole_and_a_filleted_plate_resized_through_a_dimension_stay_exact() {
    let mut e = FinalSession::new();
    // A slot 40 between centres and 10 wide, its length and radius dimensioned.
    let (mut d, s) = new_sketch();
    let slot = d.sketch_slot(s, [-20., 3.], [20., 3.], 10.).unwrap();
    let straight = edges(&d, s, slot).into_iter().find(|&c| matches!(curve(&d, s, c), solid_engine::Curve::Line { .. })).unwrap();
    let round = edges(&d, s, slot).into_iter().find(|&c| matches!(curve(&d, s, c), solid_engine::Curve::Arc { .. })).unwrap();
    let length = d.sketch_constrain(s, Length(straight, 40.)).unwrap();
    let radius = d.sketch_constrain(s, Radius(round, 5.)).unwrap();
    let f = d.extrude(s, 10.).unwrap();
    for (l, r) in [(40., 5.), (55., 5.), (73.3, 5.), (73.3, 7.25), (12., 2.)] {
        d.sketch_set_dimension(s, length, l).unwrap();
        d.sketch_set_dimension(s, radius, r).unwrap();
        near(exact(&mut e, &d, f, "slot").volume, 10. * (2. * r * l + PI * r * r), &format!("slot {l} R{r}"));
    }

    // A keyhole: a circle R10 and a rectangle 12 x 24 beside it, trimmed into one outline;
    // then the rectangle's width (to 20 and 31) through a dimension.
    let (mut d, s) = new_sketch();
    let c = d.try_sketch_add(s, Outline::Circle { center: [0., 0.], radius: 10. }).unwrap();
    let c = edges(&d, s, c)[0];
    let rect = d.try_sketch_add(s, Outline::Rect { center: [14., 0.], size: [12., 24.] }).unwrap();
    let rect = edges(&d, s, rect);
    d.trim_checked(s, c, [10., 0.]).unwrap();
    d.trim_checked(s, rect[3], [8., 0.]).unwrap();
    let bottom = rect.iter().copied().find(|&k| match curve(&d, s, k) {
        solid_engine::Curve::Line { a, b } => {
            let g = d.sketch_geometry(s).unwrap();
            let at = |p| g.points.iter().find(|(k, _)| *k == p).unwrap().1;
            (at(a)[1] + 12.).abs() < 1e-9 && (at(b)[1] + 12.).abs() < 1e-9
        }
        _ => false,
    }).unwrap();
    // The circle's centre and radius and the rectangle's left corners stay; its width is driven.
    let g = d.sketch_geometry(s).unwrap();
    let corner = |x: f64, y: f64| g.points.iter().find(|(_, p)| (p[0] - x).abs() < 1e-9 && (p[1] - y).abs() < 1e-9).unwrap().0;
    d.sketch_constrain_many(s, &[Fix(corner(0., 0.)), Fix(corner(8., -12.)), Fix(corner(8., 12.)), Radius(c, 10.)]).unwrap();
    let width = d.sketch_constrain(s, Length(bottom, 12.)).unwrap();
    let f = d.extrude(s, 10.).unwrap();
    let lens = 100. * 0.8_f64.acos() - 48.;
    for w in [12., 20., 31.] {
        d.sketch_set_dimension(s, width, w).unwrap();
        near(exact(&mut e, &d, f, "keyhole").volume, 10. * (100. * PI + 24. * (w + 8.) - 192. - lens), &format!("keyhole {w}"));
    }

    // A plate 60 x 40 with all four corners filleted R6 in the sketch, its width resized.
    let (mut d, s) = new_sketch();
    let path = Outline::Path { start: [-30., -20.], segments: [[30., -20.], [30., 20.], [-30., 20.]].map(|to| Segment::Line { to }).to_vec() };
    let plate = d.try_sketch_add(s, path).unwrap();
    let sides = edges(&d, s, plate);
    let g = d.sketch_geometry(s).unwrap();
    let corners: Vec<u32> = g.points.iter().map(|(k, _)| *k).collect();
    d.sketch_fillet_corners(s, &corners, 6.).unwrap();
    d.sketch_constrain_many(s, &[Horizontal(sides[0]), Vertical(sides[1]), Horizontal(sides[2]), Vertical(sides[3])]).unwrap();
    let width = d.sketch_constrain(s, Length(sides[0], 60.)).unwrap();
    let height = d.sketch_constrain(s, Length(sides[1], 40.)).unwrap();
    let f = d.extrude(s, 5.).unwrap();
    for (w, h) in [(60., 40.), (100., 40.), (150., 33.), (77.7, 61.1)] {
        // A side's dimension of a filleted corner runs to the corner's virtual sharp.
        d.sketch_set_dimension(s, width, w).unwrap();
        d.sketch_set_dimension(s, height, h).unwrap();
        near(exact(&mut e, &d, f, "filleted plate").volume, 5. * (w * h - (4. - PI) * 36.), &format!("plate {w} x {h}"));
    }
}

// F2: a Revolve whose profile touches its axis.

fn turned(points: &[[f64; 2]]) -> Outline {
    Outline::Path { start: points[0], segments: points[1..].iter().map(|&to| Segment::Line { to }).collect() }
}
fn revolve(outline: Outline, angle: f64) -> solid_engine::Solid {
    solid_engine::Solid::Revolve { profile: solid_engine::Profile { outlines: vec![outline] }, plane: Plane::Xy, angle }
}

#[test]
fn the_testers_knob_revolves_exactly_and_takes_a_fillet_and_a_hole_down_its_axis() {
    let mut e = FinalSession::new();
    let mut d = open("knob-revolve-approx.solid");
    let knob = named(&d, "Revolve 1");
    // By hand: a neck R12.5 x 6 under a head R20 x 18.
    let turned = PI * (12.5 * 12.5 * 6. + 400. * 18.);
    near(exact(&mut e, &d, knob, "knob").volume, turned, "knob");
    near(turned, 25564.710, "knob by hand");
    // Fillet 4 on the head's top edge: the tester's hand value 25,152.503.
    let round = d.fillet(knob, 4., vec![[20., 24., 0.]]).unwrap();
    let spandrel = (1. - PI / 4.) * 16.;
    let centroid = 20. - 4. * (10. - 3. * PI) / (3. * (4. - PI));
    let rounded = turned - 2. * PI * centroid * spandrel;
    near(exact(&mut e, &d, round, "fillet").volume, rounded, "fillet");
    // A flat-bottomed hole 6 across and 10 deep, down the axis from the top.
    let hole = d.hole(round, 6., Some(10.), solid_engine::FacePick { point: [0., 24., 0.], normal: [0., 1., 0.] }).unwrap();
    let drilled = exact(&mut e, &d, hole, "hole").volume;
    near(drilled, rounded - PI * 9. * 10., "hole");
    let reopened = Document::from_json(&d.to_json()).unwrap();
    near(exact(&mut e, &reopened, hole, "reopened").volume, drilled, "reopened");
}

#[test]
fn turned_profiles_that_touch_the_axis_are_exact_even_a_hair_off_it() {
    let mut e = FinalSession::new();
    // A residue such as a solver leaves (the tester's knob had 2e-9), on either side.
    for hair in [0., 2e-9, -2e-9, 4e-7, -9e-7] {
        let cases: Vec<(&str, Outline, f64)> = vec![
            ("one step", turned(&[[hair, 0.], [10., 0.], [10., 20.], [-hair, 20.]]), PI * 100. * 20.),
            ("three steps", turned(&[[hair, 0.], [15., 0.], [15., 5.], [10., 5.], [10., 12.], [6., 12.], [6., 30.], [hair, 30.]]),
                PI * (225. * 5. + 100. * 7. + 36. * 18.)),
            ("a taper", turned(&[[hair, 0.], [12., 0.], [5., 20.], [hair, 20.]]), PI * 20. / 3. * (144. + 60. + 25.)),
            ("a cone's tip", turned(&[[hair, 0.], [10., 0.], [hair, 20.]]), PI * 100. * 20. / 3.),
            ("a ball", Outline::Path { start: [hair, -10.], segments: vec![Segment::Arc { through: [10., 0.], to: [-hair, 10.] }] },
                4. / 3. * PI * 1000.),
            // A stepped shaft with a fillet arc R3 in the inside corner of its step.
            ("a fillet arc", Outline::Path { start: [hair, 0.], segments: vec![
                Segment::Line { to: [15., 0.] }, Segment::Line { to: [15., 10.] }, Segment::Line { to: [13., 10.] },
                Segment::Arc { through: [10. + 3. - 3. * 0.5_f64.sqrt(), 13. - 3. * 0.5_f64.sqrt()], to: [10., 13.] },
                Segment::Line { to: [10., 30.] }, Segment::Line { to: [-hair, 30.] }] },
                // The corner's spandrel (1 - pi/4) 9 has its centroid 3 (10 - 3 pi) / (3 (4 - pi)) out of the corner.
                PI * (225. * 10. + 100. * 20.) + 2. * PI * (10. + 3. * (10. - 3. * PI) / (3. * (4. - PI))) * (1. - PI / 4.) * 9.),
        ];
        let mut batch = Vec::new();
        let mut checks: Vec<(String, Option<f64>)> = Vec::new();
        for (what, outline, volume) in cases {
            for angle in [360., 180., 90.] {
                let shape = what;
                let what = format!("{what} {hair} {angle}");
                let expected = if shape == "a cone's tip" && angle == 180. { None } else { Some(volume * angle / 360.) };
                batch.push((what.clone(), revolve(outline.clone(), angle)));
                checks.push((what, expected));
            }
        }
        // About a centreline 7 to the left of the profile, which lies on it.
        let about = solid_engine::Solid::RevolveAbout {
            profile: solid_engine::Profile { outlines: vec![turned(&[[-7. + hair, 0.], [3., 0.], [3., 20.], [-7. - hair, 20.]])] },
            plane: Plane::Xy, axis: [[-7., -5.], [-7., 30.]], angle: 360.,
        };
        batch.push((format!("about a centreline {hair}"), about));
        checks.push((format!("about a centreline {hair}"), Some(PI * 100. * 20.)));
        for (res, (what, expected)) in e.build_batch(batch).into_iter().zip(checks) {
            let mesh = res.unwrap_or_else(|err| panic!("{what}: {err:?}"));
            match expected {
                // Known: half a pointed cone is built exactly, but the kernel's triangles leave a
                // sliver of no area at its tip, so it stays "about" and says why.
                None => assert!(!mesh.exact && mesh.approximation_reason() == Some("the exact surface failed its triangle check"), "{what}"),
                Some(volume) => {
                    assert!(mesh.exact, "{what}: about {} ({:?})", mesh.volume, mesh.approximation_reason());
                    near(mesh.volume, volume, &what);
                }
            }
        }
    }
}

#[test]
fn a_profile_that_crosses_its_axis_is_refused_in_words() {
    let mut e = FinalSession::new();
    for hair in [1e-5, 0.5] {
        let crossing = revolve(turned(&[[-hair, 0.], [10., 0.], [10., 20.], [-hair, 20.]]), 360.);
        let err = e.build(crossing, &format!("crossing {hair}")).map(|m| m.exact).unwrap_err();
        assert!(err.message.contains("one side of the axis"), "{hair}: {}", err.message);
    }
}

/// Write the parts to one STEP file and have the independent reader of
/// crates/engine/tests/step_readback agree on each one's volume and area.
fn step_round_trip(name: &str, parts: Vec<(&str, solid_engine::Solid, f64)>) {
    let mut file = solid_engine::StepFile::default();
    let mut trace = String::new();
    for (label, solid, volume) in parts {
        let (v, a) = file.add(label, &solid, [0.; 3], [0.; 3]).unwrap_or_else(|err| panic!("{label}: {err}"));
        near(v, volume, label);
        trace.push_str(&format!("[solid-step] {label:?} volume={v:.15} area={a:.15}\n"));
    }
    let dir = crate::temp_place::TempPlace::new(&format!("exact-profiles-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let (step, oracle) = (dir.join("part.step"), dir.join("expected.log"));
    std::fs::write(&step, file.finish().unwrap()).unwrap();
    std::fs::write(&oracle, trace).unwrap();
    let reader = concat!(env!("CARGO_MANIFEST_DIR"), "/../engine/tests/step_readback/check.py");
    let result = std::process::Command::new("python3").args(["-B", reader]).arg(&step).arg("--trace").arg(&oracle).output().unwrap();
    assert!(result.status.success(), "{name}: {}\n{}", String::from_utf8_lossy(&result.stderr), String::from_utf8_lossy(&result.stdout));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_repaired_parts_export_to_step_and_read_back_to_the_same_volume() {
    let root = |d: &Document, name| d.tagged_solid_of(named(d, name)).unwrap();
    let wide = open("pillow-160-approx.solid");
    let tall = open("pillow-h60-approx.solid");
    let mut knob = open("knob-revolve-approx.solid");
    let turned = named(&knob, "Revolve 1");
    let round = knob.fillet(turned, 4., vec![[20., 24., 0.]]).unwrap();
    let hole = knob.hole(round, 6., Some(10.), solid_engine::FacePick { point: [0., 24., 0.], normal: [0., 1., 0.] }).unwrap();
    let spandrel = (1. - PI / 4.) * 16.;
    let centroid = 20. - 4. * (10. - 3. * PI) / (3. * (4. - PI));
    step_round_trip("parts", vec![
        ("pillow 160", root(&wide, "Chamfer 1"), 215555.398),
        // The tester's steps by hand, each to three decimals: 222,167.668.
        ("pillow boss 60", root(&tall, "Chamfer 1"), exact(&mut FinalSession::new(), &tall, named(&tall, "Chamfer 1"), "boss 60").volume),
        ("knob", knob.tagged_solid_of(turned).unwrap(), PI * (12.5 * 12.5 * 6. + 400. * 18.)),
        ("knob with its fillet and hole", knob.tagged_solid_of(hole).unwrap(),
            PI * (12.5 * 12.5 * 6. + 400. * 18.) - 2. * PI * centroid * spandrel - PI * 90.),
    ]);
}
