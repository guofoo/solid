//! N-103, update 3, and review W's rulings (decision N-110): the engine's own measure of an
//! exact body refines the kernel's figure and never replaces it. The table of real bodies, each
//! with its reference: the closed forms below (each row again placed a million millimetres out,
//! and frusta nearly cylinders), and review W's 208 documents with the reviewer's independent
//! figures (its report's section 2, read from the notes). On every row: (i) what the window
//! writes holds the reference; (ii) it is what the kernel's figure with the kernel's bound
//! writes, character for character, or has more decimals (and holds the reference). Where the
//! measure is offered (it checked itself), its own bound holds the reference.
//!
//! Closed forms are written here, independent of the code, each worked twice where it is not a
//! textbook figure: the crossed bores by the elliptic integrals K and E and again by Simpson over
//! the drill's disc; the slit chamfer in polar and Cartesian coordinates (`clamp_digits.rs`); the
//! bracket step by step (`bracket_digits.rs`). The sheave's are the designer's hand figures, to
//! the four decimals the designer wrote (`by-hand-8-on-v0.34.md`): held to 0.0001 more.
#[path = "/Users/edwardtan/git/solid-new/.worktrees/v018/crates/engine/tests/common/facet_cases.rs"]
mod facet_cases;
use solid_engine::*;
use solid_model::Document;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

/// K(k) and E(k), the complete elliptic integrals of modulus k, by the arithmetic-geometric mean.
fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let (mut sum, mut power) = (k * k / 2., 1.);
    for _ in 0..40 {
        let c = (a - b) / 2.;
        (a, b) = ((a + b) / 2., (a * b).sqrt());
        power *= 2.;
        sum += power * c * c / 2.;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}

fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    let mut s = f(a) + f(b);
    for i in 1..n {
        s += if i % 2 == 1 { 4. } else { 2. } * f(a + i as f64 * h);
    }
    s * h / 3.
}

/// The volume common to a cylinder of radius r1 and one of radius r2 <= r1 crossing it square,
/// their axes `d` apart: over the second's disc, the first's chord. Centred, by K and E as well
/// (twice the half Steinmetz solid, 4R/3 ((R^2 + r^2) E - (R^2 - r^2) K)), which must agree.
fn common(r1: f64, r2: f64, d: f64) -> f64 {
    let by_disc = simpson(|t| {
        let z = d + r2 * t.sin();
        4. * r2 * r2 * t.cos() * t.cos() * (r1 * r1 - z * z).max(0.).sqrt()
    }, -PI / 2., PI / 2., 200000);
    if d == 0. {
        // Equal radii: K diverges where its factor vanishes; the Steinmetz solid, 16 r^3 / 3.
        let closed = if r1 == r2 { 16. * r1.powi(3) / 3. } else {
            let (k, e) = elliptic(r2 / r1);
            8. * r1 / 3. * ((r1 * r1 + r2 * r2) * e - (r1 * r1 - r2 * r2) * k)
        };
        assert!((closed - by_disc).abs() < 1e-9 * closed.max(1.) + 1e-7, "{r1} {r2}: {closed} by K and E, {by_disc} by the disc");
        return closed;
    }
    by_disc
}

fn parts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes/2026-12-03/by-hand-8/parts")
}

fn cyl(r: f64, h: f64, at: [f64; 3], rotation: [f64; 3]) -> Solid {
    Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r, top_radius: r, height: h }), position: at, rotation }
}

fn less(a: Solid, tools: Vec<Solid>) -> Solid {
    Solid::Boolean { mode: BoolMode::Difference, a: Box::new(a), tools }
}

fn rectangle(lo: [f64; 2], hi: [f64; 2]) -> Profile {
    Profile { outlines: vec![Outline::Path { start: lo, segments: vec![Segment::Line { to: [hi[0], lo[1]] }, Segment::Line { to: hi }, Segment::Line { to: [lo[0], hi[1]] }] }] }
}

fn circle(at: [f64; 2], r: f64) -> Profile {
    Profile { outlines: vec![Outline::Circle { center: at, radius: r }] }
}

/// A row: what it is, the body, its closed form (mm3), and how far the closed form itself can be
/// off (a hand figure's rounding; else 0).
type Row = (String, Solid, f64, f64);

/// The rows of the brief's list, then the bodies of the facets' tables at their own size.
fn rows() -> Vec<Row> {
    let frustum = |r1: f64, r2: f64, h: f64| PI * h / 3. * (r1 * r1 + r1 * r2 + r2 * r2);
    let block = || Solid::Box { size: [40., 20., 30.] };
    let mut rows: Vec<Row> = Vec::new();
    let mut add = |what: &str, solid: Solid, truth: f64| rows.push((what.into(), solid, truth, 0.));
    add("a box", Solid::Box { size: [10., 20., 30.] }, 6000.);
    add("a cylinder", cyl(10., 40., [0.; 3], [0.; 3]), PI * 100. * 40.);
    add("a cone (frustum 6/2, 15)", Solid::Cylinder { radius: 6., top_radius: 2., height: 15. }, frustum(6., 2., 15.));
    add("a ball r 10", Solid::Sphere { radius: 10. }, 4. / 3. * PI * 1000.);
    // A whole circle revolved is built from triangles; a D (half a disc of 5, its flat side 20
    // from the axis, bulging out) revolves into half a torus and a cylinder: by Pappus, its area
    // 25 pi / 2 times the way its centroid goes, 2 pi (20 + 20 / (3 pi)).
    let d = Profile { outlines: vec![Outline::Path { start: [20., -5.], segments: vec![Segment::Arc { through: [25., 0.], to: [20., 5.] }] }] };
    add("a torus by a Revolve of a D (20/5)", Solid::Revolve { profile: d, plane: Plane::Xy, angle: 360. }, 25. * PI / 2. * 2. * PI * (20. + 20. / (3. * PI)));
    add("a box, one edge filleted 2", Solid::Fillet { solid: Box::new(block()), radius: 2., edges: vec![[0., 10., 15.]] }, 24000. - facet_cases::edge(2., 40.));
    add("a box, four edges filleted 5", Solid::Fillet { solid: Box::new(block()), radius: 5., edges: vec![[0., 10., 15.], [0., -10., 15.], [0., 10., -15.], [0., -10., -15.]] }, 24000. - 4. * facet_cases::edge(5., 40.));
    add("a box, one edge chamfered 3", Solid::Chamfer { solid: Box::new(block()), size: 3., edges: vec![[0., 10., 15.]] }, 24000. - 4.5 * 40.);
    let top = 10. - 20. * 5f64.to_radians().tan();
    add("a drafted Extrude up", Solid::DraftedExtrude { profile: circle([3., 4.], 10.), plane: Plane::Xy, height: 20., both: false, draft: 5. }, frustum(10., top, 20.));
    add("a drafted Extrude down", Solid::DraftedExtrude { profile: circle([3., 4.], 10.), plane: Plane::Xy, height: -20., both: false, draft: 5. }, frustum(10., top, 20.));
    // Bores of radius 3 through the block 40 x 20 x 30 along each axis; and at 45 degrees in the
    // x-y plane through its 20, where it meets each face in an ellipse of pi r^2 / cos 45.
    add("a bore along X through a block", less(block(), vec![cyl(3., 100., [0.; 3], [0., 0., 90.])]), 24000. - PI * 9. * 40.);
    add("a bore along Y through a block", less(block(), vec![cyl(3., 100., [0.; 3], [0.; 3])]), 24000. - PI * 9. * 20.);
    add("a bore along Z through a block", less(block(), vec![cyl(3., 100., [0.; 3], [90., 0., 0.])]), 24000. - PI * 9. * 30.);
    add("a bore at 45 degrees through a block", less(block(), vec![cyl(3., 100., [0.; 3], [0., 0., 45.])]), 24000. - PI * 9. * 20. * 2f64.sqrt());
    // The crossed bore: a cylinder of radius 10 by 40 (axis Y) less a drill of radius 2 through
    // its axis, along Z, along X and at 45 degrees (review J's smallest case).
    let stock = || cyl(10., 40., [0.; 3], [0.; 3]);
    for (axis, rotation) in [("Z", [90., 0., 0.]), ("X", [0., 0., 90.]), ("45 degrees", [90., 45., 0.])] {
        add(&format!("a cylinder r 10 drilled r 2 along {axis}"), less(stock(), vec![cyl(2., 40., [0., -10., 0.], rotation)]), PI * 100. * 40. - common(10., 2., 0.));
    }
    // Equal radii: the Steinmetz solid itself, and two equal bores crossing in a block (review I).
    add("two equal cylinders r 5 crossed (Steinmetz)", Solid::Boolean { mode: BoolMode::Intersection, a: Box::new(cyl(5., 20., [0.; 3], [0.; 3])), tools: vec![cyl(5., 20., [0.; 3], [0., 0., 90.])] }, 16. / 3. * 125.);
    for (r1, r2, d) in [(16., 16., 0.), (16., 12., 0.), (16., 8., 4.)] {
        let (lx, ly, lz) = (160., 80., 120.);
        let along_x = cyl(r1, 2. * lx, [0.; 3], [0., 0., 90.]);
        let along_y = cyl(r2, 2. * ly, [0., 0., d], [0.; 3]);
        add(&format!("bores {r1} and {r2} crossing in a block, {d} apart"), less(Solid::Box { size: [lx, ly, lz] }, vec![along_x, along_y]),
            lx * ly * lz - PI * r1 * r1 * lx - PI * r2 * r2 * ly + common(r1, r2, d));
    }
    // A 0.5 hole through a cylinder of radius 1000 (review I: written "about").
    add("a hole of 0.5 through a cylinder r 1000", less(cyl(1000., 100., [0.; 3], [0.; 3]), vec![cyl(0.25, 3000., [0.; 3], [90., 0., 0.])]), PI * 1e6 * 100. - common(1000., 0.25, 0.));
    // A round boss mirrored: the body as the Mirror's seed (kept), and a boss and a cut whose own
    // mirror images join and cut the block. The boss, r 4 and 10 long about y = 12, stands
    // wholly off the plate's face at y = 7.
    let boss = || cyl(4., 10., [12., 12., 0.], [0.; 3]);
    let plate = || Solid::Box { size: [40., 14., 30.] };
    add("a block with a round boss, mirrored and kept", Solid::Mirror { solid: Box::new(Solid::Boolean { mode: BoolMode::Union, a: Box::new(plate()), tools: vec![boss()] }), plane: Plane3::Xy, offset: 20., keep: true },
        2. * (16800. + PI * 16. * 10.));
    add("a round boss and its mirror image on a block", Solid::Boolean { mode: BoolMode::Union, a: Box::new(plate()), tools: vec![boss(), Solid::Mirror { solid: Box::new(boss()), plane: Plane3::Yz, offset: 0., keep: false }] },
        16800. + 2. * PI * 16. * 10.);
    add("a round cut and its mirror image in a block", less(plate(), vec![cyl(4., 30., [12., 0., 0.], [0.; 3]), Solid::Mirror { solid: Box::new(cyl(4., 30., [12., 0., 0.], [0.; 3])), plane: Plane3::Yz, offset: 0., keep: false }]),
        16800. - 2. * PI * 16. * 14.);
    // Holes drilled into a plate 40 x 30 x 12 from each side, on one axis: blind 5 each (apart),
    // and 7 each (meeting: one bore through).
    let plate12 = || Solid::Extrude { profile: rectangle([-20., -15.], [20., 15.]), plane: Plane::Xy, height: 12., both: false };
    for (depth, removed) in [(5., 10.), (7., 12.)] {
        let top = Solid::Hole { solid: Box::new(plate12()), shape: HoleShape::Straight, diameter: 6., depth: Some(depth), at: FacePick { point: [4., 3., 12.], normal: [0., 0., 1.] } };
        let both = Solid::Hole { solid: Box::new(top), shape: HoleShape::Straight, diameter: 6., depth: Some(depth), at: FacePick { point: [4., 3., 0.], normal: [0., 0., -1.] } };
        add(&format!("a hole {depth} deep from each side of a plate"), both, 14400. - PI * 9. * removed);
    }
    // A Shell, a Sweep and a Loft.
    add("a box shelled 2", Solid::Shell { solid: Box::new(block()), thickness: 2., open: vec![] }, 24000. - 36. * 16. * 26.);
    add("a cylinder shelled 2, its top open", Solid::Shell { solid: Box::new(cyl(10., 20., [0.; 3], [0.; 3])), thickness: 2., open: vec![FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }] }, PI * (100. * 20. - 64. * 18.));
    let frame = |offset: f64| SketchFrame { plane: Plane::Xy, position: [0., 0., offset], rotation: [0.; 3] };
    add("a Loft of two circles (10, 5, 20)", Solid::Loft { sections: vec![ProfileSection { frame: frame(0.), profile: circle([0., 0.], 10.) }, ProfileSection { frame: frame(20.), profile: circle([0., 0.], 5.) }] }, frustum(10., 5., 20.));
    let d = Profile { outlines: vec![Outline::Path { start: [5., 2.], segments: vec![Segment::Arc { through: [9., 6.], to: [5., 10.] }] }] };
    add("a Sweep of a D along 25", Solid::Sweep { profile: Box::new(ProfileSection { frame: frame(0.), profile: d }), path: Box::new(SweepPath { frame: SketchFrame { plane: Plane::Xz, position: [0.; 3], rotation: [0.; 3] }, start: [0., 0.], segments: vec![Segment::Line { to: [0., -25.] }], closed: false }) }, 8. * PI * 25.);
    // The designer's parts.
    let clamp = |file: &str, width: f64, height: f64, r: f64| -> Vec<(u64, &'static str, f64)> {
        let (t, w, c) = (30., 2., 1.);
        let bore = width * height * t - PI * r * r * t;
        let a = w / 2.;
        let slit = bore - t * (w * (height - 14.) - (a * (r * r - a * a).sqrt() + r * r * (a / r).asin()));
        let hole = slit - PI * (2.75f64.powi(2) * (width - w - 5.5) + 25. * 5.5);
        let polar = simpson(|p| (r + c - p) * p * 2. * (w / (2. * p)).asin(), r, r + c, 20000);
        let cartesian = simpson(|x| {
            let (y0, y1) = ((r * r - x * x).sqrt(), ((r + c).powi(2) - x * x).sqrt());
            simpson(|y| r + c - x.hypot(y), y0, y1, 400)
        }, -w / 2., w / 2., 400);
        assert!((polar - cartesian).abs() < 1e-9, "{file}: {polar} {cartesian}");
        let chamfer = hole - 2. * (PI * c * c * (r + c / 3.) - polar);
        vec![(5, "the bore", bore), (10, "the slit", slit), (11, "the cross hole", hole), (12, "the chamfer on the slit rims", chamfer)]
    };
    for (file, width, height, r) in [("clamp-built.solid", 50., 36., 10.), ("clamp.solid", 56., 40., 12.)] {
        let doc = Document::open(&parts().join(file)).unwrap();
        for (id, what, truth) in clamp(file, width, height, r) {
            rows.push((format!("{file}: {what}"), doc.tagged_solid_of(id).unwrap(), truth, 0.));
        }
    }
    let bracket = Document::open(&parts().join("bracket.solid")).unwrap();
    let holes = 98654. - 4. * PI * 3.3 * 3.3 * 10.;
    for (id, what, truth) in [(7u64, "the L and gussets", 94000. + 2. * 392. * 6.), (14, "the chamfer", 94000. + 4704. - 50.), (9, "the holes", holes),
        (12, "the slot", holes - (99. + PI * 4.5 * 4.5) * 8.), (13, "the fillet", holes - (99. + PI * 4.5 * 4.5) * 8. + 9. * (1. - PI / 4.) * 68.)] {
        rows.push((format!("bracket.solid: {what}"), bracket.tagged_solid_of(id).unwrap(), truth, 0.));
    }
    let sheave = Document::open(&parts().join("sheave-built.solid")).unwrap();
    rows.push(("sheave-built.solid: the Revolve".into(), sheave.tagged_solid_of(2).unwrap(), 19680. * PI, 0.));
    for (id, what, hand) in [(5u64, "the groove", 57009.4347), (10, "the keyway", 56779.8698), (12, "the lightening holes", 54065.5338),
        (13, "the first set screw (Up to Next into the bore)", 54004.1466), (14, "the second set screw", 53926.8742)] {
        rows.push((format!("sheave-built.solid: {what} (hand, 4 decimals)"), sheave.tagged_solid_of(id).unwrap(), hand, 5e-5));
    }
    // Review N, finding N3: a plate 6r x h x 6r with a through Hole of radius r along its h, and a
    // Linear Pattern of it, Count 2, a hair along X. The second bore removes the sliver between
    // two discs d apart, h (2 r^2 asin(d / 2r) + d sqrt(r^2 - d^2 / 4)), about 2 r h d.
    for (r, h) in [(5f64, 200f64), (50., 1000.)] {
        for d in [0.001f64, 0.0005, 0.0002, 0.0001, 0.00003, 0.00001, 0.0000011, 0.000001] {
            let text = format!(r#"{{"format": "solid-document", "version": 14, "units": "mm", "next_id": 4, "items": [
                {{"id": 1, "name": "Plate", "shape": {{"type": "box", "width": {w}, "height": {h}, "depth": {w}}}, "position": [0, 0, 0], "rotation": [0, 0, 0], "color": [204, 176, 136], "visible": true}},
                {{"id": 2, "name": "Hole 1", "hole": {{"source": 1, "diameter": {dia}, "depth": null, "at": {{"point": [0, {top}, 0], "normal": [0, 1, 0]}}}}, "suppressed": false, "position": [0, 0, 0], "rotation": [0, 0, 0], "color": [204, 176, 136], "visible": true}},
                {{"id": 3, "name": "Linear Pattern 1", "pattern": {{"source": 2, "whole_body": false, "type": "linear", "axis": "x", "spacing": {d:e}, "count": 2}}, "suppressed": false, "position": [0, 0, 0], "rotation": [0, 0, 0], "color": [204, 176, 136], "visible": true}}]}}"#,
                w = 6. * r, dia = 2. * r, top = h / 2.);
            let doc = Document::from_json(&text).unwrap();
            let sliver = h * (2. * r * r * (d / (2. * r)).asin() + d * (r * r - d * d / 4.).sqrt());
            rows.push((format!("N3: plate {}x{h}x{} bored {}, patterned {d:e} apart", 6. * r, 6. * r, 2. * r), doc.tagged_solid_of(3).unwrap(),
                36. * r * r * h - PI * r * r * h - sliver, 0.));
        }
    }
    // The facets' tables' bodies, at their own size, where they build exact.
    for (what, solid, truth) in facet_cases::at_size(1.).into_iter().chain(facet_cases::hollow_at_size(1.)) {
        rows.push((format!("(facets' table) {what}"), solid, truth, 0.));
    }
    rows
}


/// The window's characters for a figure (the app's `show_within`): rounded to its step, at most
/// three decimals, no trailing zeros.
fn chars(b: Bounded) -> String {
    let mut text = format!("{:.3}", rounded_within(b.value, b.error));
    while text.contains('.') && (text.ends_with('0') || text.ends_with('.')) {
        text.pop();
    }
    if text == "-0" {
        text = "0".into();
    }
    text
}


fn inspect(name:&str, solid:Solid, miss:f64, rho:f64, world:[[f64;4];3], truth:f64) {
 use std::{sync::mpsc,time::Duration};
 let timeout=Duration::from_secs(std::fs::read_to_string("tools/gate/hang-seconds").unwrap().trim().parse().unwrap());
 let (s,r)=mpsc::channel();let worker=DisplayWorker::new(move||{let _=s.send(());});
 worker.submit(Job{revision:1,bodies:vec![(1,solid)]});
 loop {
 if let Some((res,last))=worker.poll(){if !last{continue} for (_,m) in res.bodies {match m {
 Ok(m)=>{let v=m.shown_volume(miss);let a=m.shown_area(miss);let(c,e)=m.shown_centre(miss);
 let q=|key:&str,value:f64,error:f64| {
 println!("Q\t{name}\t{key}\t{value:.17e}\t{error:.17e}\t{}\t{:.8e}\t{}\t{truth:.16e}",chars(Bounded{value,error}),shown_step(error),m.exact);};
 q("v",v.value,v.error);q("area",a.value,a.error);
 let g=v.value/1000.*rho;let kg=g>1000.;let scale=if kg{1000.}else{1.};
 q(if kg{"mass-kg"}else{"mass-g"},g/scale,v.error/1000.*rho.abs()/scale);
 for (k,row) in ["x","y","z"].iter().zip(world.iter()){q(k,row[0]*c[0]+row[1]*c[1]+row[2]*c[2]+row[3],e);}
 for (ix,_) in m.face_info.iter().enumerate(){if let Some(b)=m.shown_face_area(ix as u32,miss){q(&format!("face{ix}"),b.value,b.error);}}
 },Err(e)=>println!("ERR\t{name}\t{}",e.message)}} break}
 if let Some(f)=worker.take_failure(){println!("ERR\t{name}\t{f}");break}
 if r.recv_timeout(timeout).is_err(){println!("ERR\t{name}\tfinal worker timeout");break}
 }
}
fn main(){let args:Vec<String>=std::env::args().collect();
 if args[1]=="author" {
 for (what,solid,v,_) in rows(){inspect(&format!("E/{what}"),solid.clone(),0.,1.,IDENTITY_PLACEMENT,v);
 inspect(&format!("E/{what}, a million out"),Solid::Placed{solid:Box::new(solid),position:[1e6,0.,0.],rotation:[0.;3]},0.,1.,IDENTITY_PLACEMENT,v);}
 for d in [1e-3,1e-5,1e-7]{let r=20.;let s=r+d;inspect(&format!("E/a frustum of radii 20 and 20 + {d:e}, 40 high"),Solid::Cylinder{radius:r,top_radius:s,height:40.},0.,1.,IDENTITY_PLACEMENT,PI*40./3.*(r*r+r*s+s*s));}
 }else{
 for rec in std::fs::read_to_string(&args[1]).unwrap().lines(){
 let f:Vec<_>=rec.split('\t').collect();let doc=Document::open(Path::new(f[1])).unwrap();
 let ids:Vec<u64>=if f[2]=="-" {doc.roots().into_iter().filter(|i|i.is_body()).map(|i|i.id).collect()}else{vec![f[2].parse().unwrap()]};let multi=ids.len()>1;
 for id in ids{let name=if multi{format!("{}#{id}",f[0])}else{f[0].to_string()};
 match doc.tagged_solid_of(id){Some(s)=>inspect(&name,s,doc.sketch_miss(id),doc.item(id).unwrap().density,doc.world_matrix(id),f[3].parse().unwrap_or(f64::NAN)),None=>println!("ERR\t{name}\tno recipe")}}
 }}
}
