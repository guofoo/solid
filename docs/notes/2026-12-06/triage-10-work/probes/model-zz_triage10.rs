// PRIVATE PROBE (triage 10). Not to be committed.
use solid_engine::{DisplayWorker, Job};
use solid_model::Document;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn triage10_measure() {
    let Ok(files) = std::env::var("TRIAGE_FILES") else { return };
    for file in files.split(':') {
        let doc = Document::open(std::path::Path::new(file)).unwrap();
        let mut bodies: Vec<_> = doc.roots().into_iter().filter(|i| i.is_body())
            .map(|i| (i.id, doc.tagged_solid_of(i.id).unwrap())).collect();
        if let Ok(item) = std::env::var("TRIAGE_ITEM") { let id: u64 = item.parse().unwrap(); bodies = vec![(id, doc.tagged_solid_of(id).unwrap())]; }
        let ids: Vec<u64> = bodies.iter().map(|b| b.0).collect();
        if std::env::var("TRIAGE_RECIPE").is_ok() { for (id, s) in &bodies { println!("RECIPE #{id}: {s:#?}"); } }
        let (send, wake) = mpsc::channel();
        let worker = DisplayWorker::new(move || { let _ = send.send(()); });
        worker.submit(Job { revision: 1, bodies });
        let mut pending = ids.clone();
        while !pending.is_empty() {
            if let Some((built, last)) = worker.poll() {
                if !last { continue; }
                for (id, r) in built.bodies {
                    pending.retain(|p| *p != id);
                    match r {
                        Err(e) => println!("{file} #{id} failed {}", e.message),
                        Ok(m) => {
                            let miss = doc.sketch_miss(id);
                            let b = m.shown_volume(miss);
                            println!("{file} #{id} exact={} volume={:.12} volume_error={:?} sketch_miss={miss:e} shown_err={:e} shown={}", m.exact, m.volume, m.volume_error(), b.error, b.shown());
                            println!("  bounds={:?}", m.exact_bounds);
                            if std::env::var("TRIAGE_EDGES").is_ok() { for (k, e) in m.edge_info.iter().enumerate() { println!("  edge {k}: length={:.6} closed={} middle={:?}", e.length, e.closed, e.middle); } }
                            for (k, f) in m.face_info.iter().enumerate() {
                                println!("  face {k}: area={:.12} normal={:?} middle={:?}", f.area, f.normal, f.middle);
                            }
                        }
                    }
                }
                continue;
            }
            wake.recv_timeout(Duration::from_secs(600)).expect("waited for final build");
        }
    }
}

// Case 3: a line whose ends lie on two circles (Point on), drawn exactly tangent at its ends.
#[test]
fn triage10_tangent() {
    use solid_engine::{Constraint::*, Curve, Outline, Plane, P2};
    use solid_model::{LooseCurve, SketchPoint::At};
    let deg = |a: f64| a.to_radians();
    // (name, angle of the line's first end on circle 1 from +x, angle of its second end on circle 2, extra)
    let cases: &[(&str, f64, f64, bool)] = &[
        ("ends at both tops (tangent at its ends)", 90., 90., false),
        ("ends at both tops, no Point on (tangent, ends not tied)", 90., 90., true),
        ("first end 1 degree off the top", 91., 90., false),
        ("first end 10 degrees off the top", 100., 90., false),
    ];
    for &(name, a1, a2, loose) in cases {
        let mut d = solid_model::Document::new();
        let s = d.add_sketch(Plane::Xy);
        let o1 = d.sketch_add(s, Outline::Circle { center: [40., 0.], radius: 5. }).unwrap();
        let o2 = d.sketch_add(s, Outline::Circle { center: [70., 0.], radius: 5. }).unwrap();
        let curve_of = |d: &solid_model::Document, o| { let solid_model::Kind::Sketch(sk) = &d.item(s).unwrap().kind else { panic!() }; sk.outlines.iter().find(|(id, _)| *id == o).unwrap().1[0] };
        let (c1, c2) = (curve_of(&d, o1), curve_of(&d, o2));
        let p1: P2 = [40. + 5. * deg(a1).cos(), 5. * deg(a1).sin()];
        let p2: P2 = [70. + 5. * deg(a2).cos(), 5. * deg(a2).sin()];
        let l = d.sketch_add_curve(s, LooseCurve::Line { a: At(p1), b: At(p2) }).unwrap();
        let g = d.sketch_geometry(s).unwrap();
        let Some((_, Curve::Line { a: pa, b: pb, .. })) = g.curves.iter().find(|(id, _)| *id == l).cloned() else { panic!("no line") };
        if !loose {
            d.sketch_constrain(s, PointOn(pa, c1)).unwrap();
            d.sketch_constrain(s, PointOn(pb, c2)).unwrap();
        }
        let before = d.sketch_state(s).map(|st| st.freedom);
        let r = d.sketch_constrain(s, Tangent(l, c1));
        let after = d.sketch_state(s).map(|st| st.freedom);
        println!("TANGENT {name}: line then circle 1 -> {:?}; freedoms {:?} -> {:?}", r, before, after);
    }
}
