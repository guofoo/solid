use solid_engine::{rounded_within, shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, Profile, Segment, Solid};
use solid_model::{Document, Shape, ShapeKind};
use std::io::Write;
use std::time::Duration;

fn out(line: &str) {
    let path = std::env::var("DE_OUT").unwrap();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    writeln!(f, "{line}").unwrap();
    f.flush().unwrap();
}

fn fmt(m: &Mesh, miss: f64) -> String {
    let v = m.shown_volume(miss);
    let a = m.shown_area(miss);
    let (c, ce) = m.shown_centre(miss);
    let sz = m.shown_size(miss);
    format!(
        "exact={} V={:?} Ve={:?} Vw={:?} Vs={:?} A={:?} Ae={:?} Aw={:?} As={:?} C={:?},{:?},{:?} Ce={:?} Cw={:?},{:?},{:?} Cs={:?} Sw={:?},{:?},{:?} Ss={:?},{:?},{:?}",
        m.exact,
        v.value, v.error, rounded_within(v.value, v.error), shown_step(v.error),
        a.value, a.error, rounded_within(a.value, a.error), shown_step(a.error),
        c[0], c[1], c[2], ce,
        rounded_within(c[0], ce), rounded_within(c[1], ce), rounded_within(c[2], ce), shown_step(ce),
        rounded_within(sz[0].value, sz[0].error), rounded_within(sz[1].value, sz[1].error), rounded_within(sz[2].value, sz[2].error),
        shown_step(sz[0].error), shown_step(sz[1].error), shown_step(sz[2].error),
    )
}

#[test]
fn de_near_and_l12km() {
    // Part A: Item 5 — ordinary parts at 0, 100mm, 1m, 10m, 100m, 1km, 10km (+ intermediate distances)
    // Both sketched there and moved there (Solid::Placed, as Combine/Mirror/Pattern produce)
    let dists: &[f64] = &[
        0., 100., 1e3, 1e4, 1e5, 2e5, 5e5, 1e6, 2e6, 3e6, 5e6, 1e7, 3e7, 1e8,
    ];
    for &dist in dists {
        for mode in ["sketched", "moved"] {
            if dist == 0. && mode != "sketched" { continue; }
            if dist > 1e7 && mode == "sketched" { continue; }
            for kind in ["Box", "Draft", "Fillet", "Shell005", "Shell1"] {
                let mut d = Document::new();
                let c = if mode == "sketched" { [dist, dist] } else { [0., 0.] };
                let id = match kind {
                    "Box" => {
                        if mode == "sketched" {
                            let s = d.add_sketch(Plane::Xy);
                            d.try_sketch_add(s, Outline::Rect { center: c, size: [200., 240.] }).unwrap();
                            d.extrude(s, 120.).unwrap()
                        } else {
                            let b = d.add(ShapeKind::Box);
                            d.set_shape(b, Shape::Box { width: 200., height: 240., depth: 120. });
                            d.set_position(b, [0.; 3]);
                            b
                        }
                    }
                    "Draft" => {
                        let s = d.add_sketch(Plane::Xy);
                        d.try_sketch_add(s, Outline::Rect { center: c, size: [80., 60.] }).unwrap();
                        let e = d.extrude(s, 40.).unwrap();
                        d.set_extrude_draft(e, 10.).unwrap();
                        e
                    }
                    "Fillet" => {
                        if mode == "sketched" {
                            let s = d.add_sketch(Plane::Xy);
                            d.try_sketch_add(s, Outline::Rect { center: c, size: [80., 60.] }).unwrap();
                            let e = d.extrude(s, 40.).unwrap();
                            d.fillet(e, 2., vec![[c[0] + 40., c[1] + 30., 20.]]).unwrap()
                        } else {
                            let b = d.add(ShapeKind::Box);
                            d.set_shape(b, Shape::Box { width: 80., height: 60., depth: 40. });
                            d.set_position(b, [0.; 3]);
                            d.fillet(b, 2., vec![[40., 30., 0.]]).unwrap()
                        }
                    }
                    "Shell005" | "Shell1" => {
                        let t = if kind == "Shell005" { 0.05 } else { 1.0 };
                        if mode == "sketched" {
                            let s = d.add_sketch(Plane::Xy);
                            d.try_sketch_add(s, Outline::Rect { center: c, size: [200., 240.] }).unwrap();
                            let e = d.extrude(s, 120.).unwrap();
                            let faces = vec![
                                FacePick { point: [c[0] + 20., c[1] + 120., 60.], normal: [0., 1., 0.] },
                                FacePick { point: [c[0] + 20., c[1] - 120., 60.], normal: [0., -1., 0.] },
                            ];
                            d.shell_faces(e, t, faces).unwrap()
                        } else {
                            let b = d.add(ShapeKind::Box);
                            d.set_shape(b, Shape::Box { width: 200., height: 240., depth: 120. });
                            d.set_position(b, [0.; 3]);
                            let faces = vec![
                                FacePick { point: [20., 120., 20.], normal: [0., 1., 0.] },
                                FacePick { point: [20., -120., 20.], normal: [0., -1., 0.] },
                            ];
                            d.shell_faces(b, t, faces).unwrap()
                        }
                    }
                    _ => unreachable!(),
                };
                let saved = Document::from_json(&d.to_json()).unwrap();
                let mut solid = saved.tagged_solid_of(id).unwrap();
                if mode == "moved" {
                    solid = Solid::Placed { solid: Box::new(solid), position: [dist, dist, dist], rotation: [0.; 3] };
                }
                let miss = saved.sketch_miss(id);
                for (en, mut engine) in [("new", MeshEngine::new()), ("mesh", MeshEngine::mesh_only())] {
                    let res = match engine.build_within(&solid, Duration::from_secs(120)) {
                        Ok(m) => format!("built {}", fmt(&m, miss)),
                        Err(e) => format!("refused msg={:?}", e.message),
                    };
                    out(&format!("NEAR kind={kind} dist={dist} mode={mode} en={en} {res}"));
                }
            }
        }
    }

    // Part B: Item 3 — the 12 km L (12345.678, -2345.6, 777.7), wall 0.057, scale 1 and 100
    let place = [12345.678, -2345.6, 777.7];
    for g in [1., 10., 100.] {
        let (x, y, c, h) = (40. * g, 30. * g, 20. * g, 20. * g);
        let pts = [[-x, -y], [x, -y], [x, -y + c], [0., -y + c], [0., y], [-x, y]];
        let prof = Profile {
            outlines: vec![Outline::Path {
                start: pts[0],
                segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
            }],
        };
        let base = Solid::Extrude { profile: prof, plane: Plane::Xy, height: 2. * h, both: true };
        let placed = Solid::Placed { solid: Box::new(base), position: place, rotation: [0.; 3] };
        let open = vec![FacePick { point: [-x / 2. + place[0], place[1], h + place[2]], normal: [0., 0., 1.] }];
        let s = Solid::Shell { solid: Box::new(placed), thickness: 0.057, open };
        for (en, mut engine) in [("new", MeshEngine::new()), ("mesh", MeshEngine::mesh_only())] {
            let res = match engine.build_within(&s, Duration::from_secs(120)) {
                Ok(m) => format!("built {}", fmt(&m, 0.)),
                Err(e) => format!("refused msg={:?}", e.message),
            };
            out(&format!("L12KM g={g} en={en} {res}"));
        }
    }
}
