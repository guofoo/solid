//! Review J: a boss and a cut from a "(fixed)" sketch, then the part moved and turned by its placement.
use solid_engine::{Engine, MeshEngine, Outline, Plane};
use solid_model::{CombineMode, Document, FixedFace};
use std::f64::consts::PI;
fn plate() -> (Document, u64) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xz);
    d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [60., 40.] }).unwrap();
    let plate = d.extrude(s, 10.).unwrap();
    (d, plate)
}
#[test]
fn review_j_fixed_sketch_part_moved() {
    let mut e = MeshEngine::new();
    for mode in [CombineMode::Union, CombineMode::Cut] {
        let (mut d, stock) = plate();
        let s = d.add_face_sketch_placed(Plane::Xz, [0., 10., 0.], [0.; 3], Some((FixedFace::Triangles, stock))).unwrap();
        d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
        let depth = if matches!(mode, CombineMode::Union) { 3. } else { -4. };
        let (root, tool) = d.extrude_on_body(mode, stock, s, depth).unwrap();
        let m = e.build(&d.tagged_solid_of(root).unwrap()).unwrap();
        let want = if matches!(mode, CombineMode::Union) { 24000. + 27. * PI } else { 24000. - 36. * PI };
        println!("FIXED {mode:?}: root {root} tool {tool} sketch parent {:?} volume {:.6} want {:.6}", d.parent_of(s), m.volume, want);
        // Where the boss top (or the pocket floor) is found: probe a vertical ray at x=8.
        let y_top = if matches!(mode, CombineMode::Union) { 13. } else { 6. };
        println!("    feature face at (8,{y_top},0): {:?}", m.face_at([8., y_top, 0.], [0., 1., 0.]).and_then(|f| m.face_description(f as usize)));
        // Move and turn the whole part by its placement.
        d.set_position(root, [100., 0., 0.]);
        d.set_rotation(root, [0., 90., 0.]);
        let m = e.build(&d.tagged_solid_of(root).unwrap()).unwrap();
        // Rotation 90 about Y maps local (8, y, 0) to (0, y, -8) (or +8), then +100 in x.
        let a = m.face_at([100., y_top, -8.], [0., 1., 0.]).and_then(|f| m.face_description(f as usize));
        let b = m.face_at([100., y_top, 8.], [0., 1., 0.]).and_then(|f| m.face_description(f as usize));
        let c = m.face_at([8., y_top, 0.], [0., 1., 0.]).and_then(|f| m.face_description(f as usize));
        println!("    after move+turn volume {:.6}; feature face at (100,{y_top},-8) {a:?}, at (100,{y_top},8) {b:?}, at the old place (8,{y_top},0) {c:?}", m.volume);
        // Where the fixed sketch now is.
        let item = d.item(s).unwrap();
        println!("    sketch item position {:?} rotation {:?} parent {:?}", item.position, item.rotation, d.parent_of(s));
        // Move the inner stock instead (the plate's own placement).
        d.set_position(root, [0.; 3]);
        d.set_rotation(root, [0.; 3]);
        d.set_position(stock, [0., 0., 50.]);
        let m = e.build(&d.tagged_solid_of(root).unwrap()).unwrap();
        println!("    plate moved +50 z inside the part: volume {:.6} (separate boss would give {:.6})", m.volume, 24000. + if matches!(mode, CombineMode::Union) { 27. * PI } else { 0. });
        // Round trip.
        let text = d.to_json();
        let back = Document::from_json(&text).unwrap();
        println!("    round trip same bytes {} version {:?}", back.to_json() == text, text.split("\"version\":").nth(1).map(|s| s.chars().take(4).collect::<String>()));
    }
}

#[test]
fn review_j_write_v37_v40() {
    let dir = std::env::var("REVIEWJ_OUT_DIR").unwrap();
    let (mut d, stock) = plate();
    let sk = d.add_face_sketch_placed(Plane::Xz, [0., 10., 0.], [0.; 3], Some((FixedFace::Triangles, stock))).unwrap();
    d.sketch_add(sk, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    let _boss = d.extrude(sk, 3.).unwrap();
    let v40 = d.to_json();
    std::fs::write(format!("{dir}/v40.solid"), &v40).unwrap();
    let old = v40.replace("\"version\": 40", "\"version\": 37")
        .replace(&format!("\"fixed_stock\": {{\"body\": {stock}, \"separate\": false}}, "), "");
    std::fs::write(format!("{dir}/v37.solid"), &old).unwrap();
    // A plain document: which version does it write?
    let (d, _) = plate();
    let plain = d.to_json();
    println!("PLAIN writes {:?}", plain.split("\"version\":").nth(1).map(|x| x.chars().take(4).collect::<String>()));
    std::fs::write(format!("{dir}/plain.solid"), &plain).unwrap();
}

#[test]
fn review_j_fixed_replace_to_other_part() {
    use solid_model::{Shape, ShapeKind};
    let mut e = MeshEngine::new();
    let (mut d, stock) = plate();
    let other = d.add(ShapeKind::Box);
    d.set_shape(other, Shape::Box { width: 20., height: 20., depth: 20. });
    d.set_position(other, [100., 10., 0.]);
    let s = d.add_face_sketch_placed(Plane::Xz, [0., 10., 0.], [0.; 3], Some((FixedFace::Triangles, stock))).unwrap();
    d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    let (root, _tool) = d.extrude_on_body(CombineMode::Union, stock, s, 3.).unwrap();
    let m = e.build(&d.tagged_solid_of(root).unwrap()).unwrap();
    println!("FIXEDREP before: part volume {:.6} boss top at (8,13,0): {:?}", m.volume, m.face_at([8., 13., 0.], [0., 1., 0.]).and_then(|f| m.face_description(f as usize)));
    // Replace Reference: attach the sketch to the top of the other box (y = 20).
    let om = e.build(&d.tagged_solid_of(other).unwrap()).unwrap();
    let face = om.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = om.sketch_support(face).unwrap();
    let frame = om.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let r = d.attach_sketch(s, other, name, grid, plane, (frame.position, frame.rotation));
    println!("FIXEDREP attach to another part: {r:?}; sketch stock now {:?}; parent of other {:?}; roots {:?}", d.sketch_stock(s), d.parent_of(other), d.roots().iter().filter(|i| i.is_body()).map(|i| (i.id, i.name.clone())).collect::<Vec<_>>());
    for id in d.roots().iter().filter(|i| i.is_body()).map(|i| i.id).collect::<Vec<_>>() {
        match e.build(&d.tagged_solid_of(id).unwrap()) {
            Ok(m) => println!("FIXEDREP   root {id}: volume {:.6} boss on other top (108,23,0)? {:?} boss at old place (8,13,0)? {:?} min {:?} max {:?}", m.volume,
                m.face_at([108., 23., 0.], [0., 1., 0.]).and_then(|f| m.face_description(f as usize)),
                m.face_at([8., 13., 0.], [0., 1., 0.]).and_then(|f| m.face_description(f as usize)), m.min, m.max),
            Err(err) => println!("FIXEDREP   root {id}: ERR {}", err.message),
        }
    }
}

#[test]
fn review_j_attached_replace_to_other_part() {
    use solid_model::{Shape, ShapeKind};
    let mut e = MeshEngine::new();
    let (mut d, stock) = plate();
    let other = d.add(ShapeKind::Box);
    d.set_shape(other, Shape::Box { width: 20., height: 20., depth: 20. });
    d.set_position(other, [100., 10., 0.]);
    let pm = e.build(&d.tagged_solid_of(stock).unwrap()).unwrap();
    let face = pm.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = pm.sketch_support(face).unwrap();
    let frame = pm.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let s = d.add_sketch(plane);
    d.attach_sketch(s, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    d.sketch_add(s, Outline::Circle { center: [8., 0.], radius: 3. }).unwrap();
    let (root, _tool) = d.extrude_on_body(CombineMode::Union, stock, s, 3.).unwrap();
    let m = e.build(&d.tagged_solid_of(root).unwrap()).unwrap();
    println!("ATTREP before: part volume {:.6} max {:?}", m.volume, m.max);
    let om = e.build(&d.tagged_solid_of(other).unwrap()).unwrap();
    let face = om.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = om.sketch_support(face).unwrap();
    let frame = om.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let r = d.attach_sketch(s, other, name, grid, plane, (frame.position, frame.rotation));
    println!("ATTREP attach to another part: {r:?}");
    for id in d.roots().iter().filter(|i| i.is_body()).map(|i| i.id).collect::<Vec<_>>() {
        match e.build(&d.tagged_solid_of(id).unwrap()) {
            Ok(m) => println!("ATTREP   root {id}: volume {:.6} min {:?} max {:?}", m.volume, m.min, m.max),
            Err(err) => println!("ATTREP   root {id}: ERR {}", err.message),
        }
    }
}

#[test]
fn review_j_fixed_on_approximate_part() {
    use solid_engine::Segment;
    use solid_model::HoleSpec;
    let mut e = MeshEngine::new();
    for what in ["hole", "boss", "boss separate", "cut"] {
        let mut d = Document::new();
        let s0 = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s0, Outline::Path { start: [0., 0.], segments: vec![
            Segment::Line { to: [10., 0.] }, Segment::Line { to: [10., 20.] }, Segment::Line { to: [5., 20.] }] }).unwrap();
        let rev = d.revolve(s0, 360.).unwrap();
        let stock_mesh = e.build(&d.tagged_solid_of(rev).unwrap()).unwrap();
        let base = stock_mesh.volume;
        // The top ring at y = 20 (radius 5 to 10) is flat; the body is approximate (the cone).
        let s = d.add_face_sketch_placed(Plane::Xz, [0., 20., 0.], [0.; 3], Some((FixedFace::Triangles, rev))).unwrap();
        let (root, want) = match what {
            "hole" => {
                d.sketch_add_point(s, [7.5, 0.], &[]).unwrap();
                let (body, _) = d.sketch_stock(s).unwrap();
                (d.hole_at_sketch_points(body, s, HoleSpec::default(), 2., Some(5.)).unwrap(), base - PI * 5.)
            }
            "boss" | "boss separate" => {
                d.sketch_add(s, Outline::Circle { center: [7.5, 0.], radius: 1. }).unwrap();
                if what == "boss separate" { d.set_separate_body(s, true); }
                let r = if what == "boss" { d.extrude_on_body(CombineMode::Union, rev, s, 3.).map(|x| x.0) } else { d.extrude(s, 3.).ok_or_else(|| "no extrude".to_string()) };
                (r.unwrap(), base + PI * 3.)
            }
            _ => {
                d.sketch_add(s, Outline::Circle { center: [7.5, 0.], radius: 1. }).unwrap();
                (d.extrude_on_body(CombineMode::Cut, rev, s, -4.).unwrap().0, base - PI * 4.)
            }
        };
        let m = e.build(&d.tagged_solid_of(root).unwrap());
        let roots: Vec<_> = d.roots().iter().filter(|i| i.is_body()).map(|i| i.name.clone()).collect();
        println!("FIXEDAPPROX {what}: stock {base:.3} exact {}; result {:?} want about {want:.3}; parts {roots:?}", stock_mesh.exact, m.map(|m| (format!("{:.3}", m.volume), m.exact)).map_err(|x| x.message));
    }
}

#[test]
fn review_j_write_fixed_joined() {
    let dir = std::env::var("REVIEWJ_OUT_DIR").unwrap();
    let (mut d, stock) = plate();
    let s = d.add_face_sketch_placed(Plane::Xz, [0., 10., 0.], [0.; 3], Some((FixedFace::Triangles, stock))).unwrap();
    d.sketch_add(s, Outline::Circle { center: [20., 0.], radius: 5. }).unwrap();
    d.extrude_on_body(CombineMode::Union, stock, s, 15.).unwrap();
    d.save(std::path::Path::new(&format!("{dir}/fixed-joined.solid"))).unwrap();
}
