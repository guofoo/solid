use solid_engine::{
    FacePick, Mesh, MeshEngine as E, MeshHit, MeshPart, Outline, Plane, Plane3, RepeatReference,
    RepeatReferenceKind, P3,
};
use solid_model::{
    Axis, CombineMode as C, Document, ExtrusionEnd, ItemId as Id, Kind, PatternDirection,
    PatternKind as K, PlaneFace, PlaneSupport, ReferencePlane,
};
use std::{env, f64::consts::PI, fs, sync::Arc, time::Duration};
const Z: P3 = [0., 0., 1.];
const T: Duration = Duration::from_secs(include!("8ad485e5/tools/gate/hang-seconds"));
fn file(d: &Document, n: &str) {
    fs::write(
        format!("{}/{}.solid.unchecked", env::var("OUT").unwrap(), n),
        d.to_json(),
    )
    .unwrap()
}
fn load(n: &str) -> Document {
    Document::from_json(&fs::read_to_string(n).unwrap()).unwrap()
}
fn mesh(d: &Document, b: Id, e: &mut E) -> Arc<Mesh> {
    let m = e.build_within(&d.tagged_solid_of(b).unwrap(), T).unwrap();
    assert!(m.exact);
    m
}
fn stock(e: &mut E, x: f64, y: f64, w: f64, l: f64, h: f64) -> (Document, Id) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(
        s,
        Outline::Rect {
            center: [0., 0.],
            size: [100., 100.],
        },
    )
    .unwrap();
    let p = d.extrude(s, 10.).unwrap();
    let m = mesh(&d, p, e);
    let (s, pt) = attach(&mut d, p, &m, [x, y, 10.], None);
    d.try_sketch_add(
        s,
        Outline::Rect {
            center: pt,
            size: [w, l],
        },
    )
    .unwrap();
    let b = d
        .extrude_on_body(if h > 0. { C::Union } else { C::Cut }, p, s, h)
        .unwrap()
        .0;
    (d, b)
}
fn attach(d: &mut Document, b: Id, m: &Mesh, p: P3, edge: Option<P3>) -> (Id, [f64; 2]) {
    let (n, g, pl) = m.sketch_support(m.face_at(p, Z).unwrap() as usize).unwrap();
    let f = m.resolve_sketch_plane(&n, &g, pl).unwrap();
    let (u, v, _) = f.axes();
    let s = d.add_sketch(pl);
    d.attach_sketch(s, b, n.clone(), g, pl, (f.position, f.rotation))
        .unwrap();
    if let Some(q) = edge {
        let en = m.edge_name_at(m.edge_at(q).unwrap() as usize, q).unwrap();
        let proj = m
            .project_edges(&n, f)
            .unwrap()
            .into_iter()
            .find(|k| k.unique && k.name.faces == en.faces && k.name.ends == en.ends)
            .unwrap();
        d.convert_edges(s, &[proj], true).unwrap();
    }
    let proj = |a: P3| (0..3).map(|i| a[i] * (p[i] - f.position[i])).sum::<f64>();
    (s, [proj(u), proj(v)])
}
fn later(d: &mut Document, b: Id, m: &Mesh, k: &str, p: P3, q: P3) -> Id {
    let n = m
        .face_name(m.face_at(p, Z).unwrap() as usize)
        .unwrap()
        .clone();
    match k {
        "Chamfer" | "Fillet" => {
            let en = m.edge_name_at(m.edge_at(q).unwrap() as usize, q).unwrap();
            let r = if k == "Chamfer" {
                d.chamfer(b, 0.5, vec![q])
            } else {
                d.fillet(b, 0.5, vec![q])
            }
            .unwrap();
            d.set_pick_names(r, vec![Some(en)]);
            r
        }
        "HoleFace" => {
            let at = FacePick {
                point: p,
                normal: Z,
            };
            let (at, n) = m.anchored_hole_entry(&n, at).unwrap_or((at, n));
            let r = d.hole(b, 3., Some(4.), at).unwrap();
            d.set_pick_names(r, vec![Some(n)]);
            r
        }
        "SketchFaceExtrude" | "Project" => {
            let (s, c) = attach(d, b, m, p, (k == "Project").then_some(q));
            d.try_sketch_add(
                s,
                Outline::Circle {
                    center: c,
                    radius: 1.5,
                },
            )
            .unwrap();
            d.extrude_on_body(C::Union, b, s, 3.).unwrap().0
        }
        "UpToFace" => {
            let s = d
                .add_sketch_placed(Plane::Xy, [0., 0., -2.], [0.; 3])
                .unwrap();
            d.try_sketch_add(
                s,
                Outline::Circle {
                    center: [p[0], p[1]],
                    radius: 1.5,
                },
            )
            .unwrap();
            let r = d.extrude_on_body(C::Cut, b, s, 5.).unwrap().0;
            d.set_extrusion_end(r, ExtrusionEnd::UpToFace, Some(n))
                .unwrap();
            r
        }
        "Shell" => {
            let r = d
                .shell(
                    b,
                    1.,
                    Some(FacePick {
                        point: p,
                        normal: Z,
                    }),
                )
                .unwrap();
            d.set_pick_names(r, vec![Some(n)]);
            r
        }
        "Plane" => {
            let (n, grid, plane) = m.sketch_support(m.face_at(p, Z).unwrap() as usize).unwrap();
            let r = d
                .add_reference_plane(
                    ReferencePlane {
                        support: PlaneSupport::Face(PlaneFace {
                            target: b,
                            grid,
                            plane,
                        }),
                        offset: 4.,
                    },
                    vec![n],
                )
                .unwrap();
            let s = d.add_sketch_on_plane(r).unwrap();
            d.try_sketch_add(
                s,
                Outline::Circle {
                    center: [0., 0.],
                    radius: 2.,
                },
            )
            .unwrap();
            d.extrude(s, 3.).unwrap()
        }
        _ => panic!(),
    }
}
fn linear(spacing: f64, count: u32) -> K {
    K::Linear {
        axis: Axis::X,
        spacing,
        count,
    }
}
fn insert(d: &mut Document, b: Id, k: K, w: bool) -> Option<Id> {
    d.wrap_body(b, |d| {
        let r = d.pattern(b, k)?;
        d.set_whole_body(r, w);
        Some(r)
    })
}
fn check(label: &str, d: &Document, r: Id, e: &mut E, k: &str, p: P3, q: P3, v: f64) {
    let h = d.build_history(r, e, &|| false).unwrap();
    let mut errs: Vec<_> = h
        .rows
        .iter()
        .filter_map(|(id, a)| a.reason().map(|s| format!("{id}:{s}")))
        .collect();
    errs.sort();
    let m = h.rows[&r].mesh.as_ref();
    if !errs.is_empty() && h.rows[&r].failure.is_none() {
        println!("SURVIVOR {label} {:.6?}", m.map(|a| a.volume));
    }
    let ok = errs.is_empty() && m.is_some_and(|m| m.exact);
    let mut detail = String::new();
    let place = ok
        && m.is_some_and(|m| match k {
            "Chamfer" | "Fillet" => {
                let radius = if label == "eed457b2" { 2. } else { 0.5 };
                let front = label.contains("/front/");
                let foot = label.contains("junction") || label.contains("BetweenTwo");
                let right = q[0] > 0. && !label.starts_with("pocket")
                    || label == "eed457b2"
                    || label.contains("RepeatedOnly")
                    || label.contains("BetweenTwo");
                let axis = if front { 1 } else { 0 };
                let along = 1 - axis;
                let mut top = q;
                top[axis] += if right != foot && !label.starts_with("pocket")
                    || label.starts_with("pocket")
                {
                    -radius
                } else {
                    radius
                };
                let mut side = q;
                side[2] += if foot { radius } else { -radius };
                let mut distances = Vec::new();
                for off in [-1., 0., 1.] {
                    let mut tip = q;
                    tip[along] += off;
                    let mut best = f64::INFINITY;
                    for (_, tri) in m.face_triangles() {
                        let mut cross = vec![];
                        for j in 0..3 {
                            let (a, b) = (tri[j], tri[(j + 1) % 3]);
                            let y = tip[along];
                            if (a[along] <= y && b[along] > y) || (a[along] > y && b[along] <= y) {
                                let t = (y - a[along]) / (b[along] - a[along]);
                                cross.push([axis, 2].map(|i| a[i] + t * (b[i] - a[i]) - tip[i]));
                            }
                        }
                        if let [a, b] = cross.as_slice() {
                            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                            let t = (-(a[0] * dx + a[1] * dy) / (dx * dx + dy * dy).max(1e-25))
                                .clamp(0., 1.);
                            best = best.min((a[0] + dx * t).hypot(a[1] + dy * t));
                        }
                    }
                    distances.push(best);
                }
                let target = radius
                    * if k == "Chamfer" {
                        1. / 2f64.sqrt()
                    } else {
                        2f64.sqrt() - 1.
                    };
                detail = format!("{distances:.6?}");
                distances.iter().all(|x| (x - target).abs() < 0.052)
            }
            "HoleFace" | "UpToFace" | "Project" | "SketchFaceExtrude" => {
                let z=match k{"HoleFace"=>p[2]-4.,"UpToFace"=>-1000.,_=>p[2]+3.};
                let heights=[-1.63,-1.35,0.04,1.35,1.63].map(|x|height(m,p[0]+x,p[1]+0.12));
                let vertical=[-1.63,-1.35,1.35,1.63].map(|y|height(m,p[0]+0.13,p[1]+y));
                if label.starts_with("only/") && matches!(k,"Project"|"SketchFaceExtrude"){
                let mut bounds=[[1e6_f64;2],[-1e6_f64;2]];
                for (_,tri) in m.face_triangles(){if tri.iter().all(|v|(v[2]-p[2]-3.).abs()<1e-5){for v in tri{for i in 0..2{bounds[0][i]=bounds[0][i].min(v[i]);bounds[1][i]=bounds[1][i].max(v[i]);}}}}
                println!("CAP {label} {bounds:.4?}");}
                detail=format!("{heights:.4?} {vertical:.4?}");
                heights.iter().chain(&vertical).zip([p[2],z,z,z,p[2],p[2],z,z,p[2]]).all(|(a,b)|(a-b).abs()<0.0001)
            },
            "Shell" => m.face_at([p[0], p[1], 1.], Z).is_some(),
            "Plane" => m
                .exact_bounds
                .is_some_and(|a| (a[0][2] - p[2] - 4.).abs() < 0.001),
            _ => false,
        });
    let got = m.map_or(-1., |m| m.volume);
    println!("CELL\t{label}\t{ok}\t{got:.6}\t{place}\t{v:.6}\t{detail}\t{errs:?}");
}
fn delta(k: &str, length: f64, z: f64) -> f64 {
    match k {
        "Chamfer" => -length / 8.,
        "Fillet" => -length * 0.25 * (1. - PI / 4.),
        "HoleFace" => -9. * PI,
        "UpToFace" => -2.25 * PI * z,
        _ => 6.75 * PI,
    }
}
fn toggle(e: &mut E) {
    for (i, s) in include_str!("toggle.tsv").lines().skip(1).enumerate() {
        let a: Vec<_> = s.split('\t').collect();
        let (dir, t, k, rep) = (a[0], a[2], a[3], a[4]);
        let whole = dir == "whole_on_to_off" || a[1].contains("true");
        let keep = dir != "keep_off_to_on";
        let (mut d, b) = stock(e, -20., -15., 10., 10., 10.);
        let m = mesh(&d, b, e);
        let (p, q, len) = match t {
            "RepeatedOnly" => ([-20., -15., 20.], [-15., -15., 20.], 10.),
            "RestOfBody" => ([35., 35., 10.], [50., 0., 10.], 100.),
            _ => ([35., 35., 10.], [-15., -15., 10.], -10.),
        };
        let r = later(&mut d, b, &m, k, p, q);
        let (pl, off) = if dir == "whole_off_to_on" || whole && dir.starts_with("keep") {
            (Plane3::Yz, 60.)
        } else {
            (Plane3::Xz, 0.)
        };
        let w = if rep == "Mirror" {
            d.wrap_body(b, |d| {
                d.mirror_with_mode(
                    b,
                    if whole { Plane3::Yz } else { Plane3::Xz },
                    if whole { 60. } else { 0. },
                    keep,
                    whole,
                )
            })
        } else {
            insert(&mut d, b, linear(if whole { 120. } else { 30. }, 2), whole)
        }
        .unwrap();
        let before = d
            .build_history(r, e, &|| false)
            .unwrap()
            .rows
            .values()
            .all(|a| a.failure.is_none());
        if dir.starts_with("whole") {
            assert!(d.set_whole_body(w, !whole));
            if rep == "Mirror" {
                assert!(d.set_mirror(w, pl, off, true))
            } else {
                assert!(d.set_pattern(w, linear(if whole { 30. } else { 120. }, 2)))
            }
        } else {
            assert!(d.set_mirror(w, pl, off, !keep))
        }
        let base = match dir {
            "whole_off_to_on" => 202000.,
            "keep_on_to_off" => 101000.,
            "keep_off_to_on" if whole => 202000.,
            _ => 102000.,
        };
        check(
            &format!("toggle/{}/{dir}/{}/{t}/{k}/{rep}", i + 1, a[1]),
            &d,
            r,
            e,
            k,
            p,
            q,
            base + delta(k, len, p[2]),
        );
        println!("BEFORE {} {}", i + 1, before);
        if dir == "whole_on_to_off" && t == "RestOfBody" && k == "Chamfer" {
            file(&d, rep)
        }
    }
}
fn sweep(e: &mut E) {
    let (orig, b) = stock(e, -23., -14., 12., 8., 8.);
    let m = mesh(&orig, b, e);
    let text = orig.to_json();
    for mode in [
        "X",
        "Y",
        "Circle",
        "Mirror",
        "Whole",
        "WholeMirror",
        "Join",
        "Grid",
        "Partial",
        "Inside",
    ] {
        let whole = mode.starts_with("Whole");
        let merged = mode == "Join" || mode == "Inside";
        let base = match mode {
            "Grid" | "Partial" => 103072.,
            "X" | "Y" => 102304.,
            "Whole" | "WholeMirror" => 201536.,
            "Inside" => 101280.,
            _ => 101536.,
        };
        for site in ["left", "front", "plate", "junction"] {
            let (p, q, len) = match site {
                "left" => ([-23., -14., 18.], [-29., -14., 18.], 8.),
                "front" => ([-23., -14., 18.], [-23., -18., 18.], 12.),
                "plate" => ([36., 32., 10.], [-50., 0., 10.], 100.),
                _ => ([36., 32., 10.], [-29., -14., 10.], -8.),
            };
            for k in [
                "Chamfer",
                "Fillet",
                "HoleFace",
                "SketchFaceExtrude",
                "UpToFace",
            ] {
                if (site == "front" || site == "junction") && !(k == "Chamfer" || k == "Fillet") {
                    continue;
                }
                let mut d = Document::from_json(&text).unwrap();
                let r = later(&mut d, b, &m, k, p, q);
                let label = format!("sweep/{mode}/{site}/{k}");
                if mode == "X" && site == "left" {
                    file(&d, &format!("before-{k}"));
                }
                let pre = d.build_history(r, e, &|| false).unwrap();
                assert!(pre.rows.values().all(|a| a.failure.is_none()), "{label}");
                let w = match mode {
                    "Mirror" | "WholeMirror" | "Inside" => d.wrap_body(b, |d| {
                        d.mirror_with_mode(
                            b,
                            Plane3::Yz,
                            if whole {
                                65.
                            } else if mode == "Inside" {
                                -19.
                            } else {
                                0.
                            },
                            true,
                            whole,
                        )
                    }),
                    _ => insert(
                        &mut d,
                        b,
                        match mode {
                            "X" => linear(23., 3),
                            "Y" => K::Linear {
                                axis: Axis::Y,
                                spacing: 19.,
                                count: 3,
                            },
                            "Circle" => K::Circular {
                                axis: Axis::Z,
                                center: [0.; 3],
                                angle: 180.,
                                count: 2,
                            },
                            "Grid" | "Partial" => K::LinearGrid {
                                axis: Some(Axis::X),
                                spacing: if mode == "Grid" { 25. } else { 12. },
                                count: 2,
                                second: PatternDirection {
                                    axis: Axis::Y,
                                    spacing: 21.,
                                    count: 2,
                                },
                            },
                            "Join" => linear(12., 2),
                            _ => linear(116., 2),
                        },
                        whole,
                    ),
                }
                .unwrap();
                let mut mid = q;
                let mut length = len;
                if site == "front" && merged {
                    length = if mode == "Join" { 24. } else { 20. };
                    mid[0] = -29. + length / 2.;
                }
                check(&label, &d, r, e, k, p, mid, base + delta(k, length, p[2]));
                if (site == "left" && matches!(mode, "X" | "Circle" | "WholeMirror"))
                    || site == "plate" && mode == "Whole"
                {
                    file(&d, &format!("{mode}-{site}-{k}"))
                }
                if site == "left" && k == "Chamfer" {
                    println!("MARK {label} {w} {:?}", d.item(r).unwrap().pick_names)
                }
            }
        }
    }
}
fn corpus(e: &mut E) {
    let jobs=std::sync::Mutex::new(include_str!("files2").lines());
    std::thread::scope(|scope|{for _ in 0..4 {scope.spawn(||{let e=&mut E::new();loop{let Some(path)=jobs.lock().unwrap().next() else{break};
        let text = fs::read_to_string(path).unwrap();
        let d = Document::from_json(&text).unwrap();
        if !d
            .items()
            .iter()
            .any(|i| matches!(i.kind, Kind::Pattern { .. } | Kind::Mirror { .. }))
        {
            continue;
        }
        println!("FILE {path}");
        for root in d.roots().into_iter().filter(|x| x.is_body()) {
            let Some(h) = d.build_history(root.id, e, &|| false) else {
                println!("NOHISTORY {path} {}", root.id);
                continue;
            };
            let mut rows: Vec<_> = h.rows.iter().collect();
            rows.sort_by_key(|a| a.0);
            for (i, row) in rows {
                println!(
                    "ROW {path} {} {i} {:?} {:?}",
                    root.id,
                    row.reason(),
                    row.mesh
                        .as_ref()
                        .map(|m| (m.exact, format!("{:.8}", m.volume)))
                )
            }
        }
    }
    });}});
}
fn doors(e: &mut E) {
    for typ in ["Fillet", "Hole", "Points", "Radial", "Repeat", "Refused"] {
        let (mut d, b) = stock(e, -23., -14., 12., 8., 8.);
        let m = mesh(&d, b, e);
        let mut seed = b;
        if typ == "Radial" {
            let s = d.add_sketch(Plane::Xy);
            d.try_sketch_add(
                s,
                Outline::Circle {
                    center: [0., 0.],
                    radius: 14.,
                },
            )
            .unwrap();
            seed = d.extrude(s, 30.).unwrap();
            d.fillet(seed, 1., vec![[14., 0., 30.]]).unwrap();
        } else {
            later(
                &mut d,
                b,
                &m,
                "Chamfer",
                [-23., -14., 18.],
                [-29., -14., 18.],
            );
        }
        let s = if typ == "Points" {
            let s = d
                .add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3])
                .unwrap();
            d.sketch_add_point(s, [26., 7.], &[]).unwrap();
            s
        } else {
            b
        };
        let before = d.to_json();
        let w = d.wrap_body(seed, |d| match typ {
            "Points" => d
                .hole_at_sketch_points(seed, s, Default::default(), 2., Some(4.))
                .ok(),
            "Radial" => {
                let mr = mesh(d, seed, e);
                let f = mr
                    .face_info
                    .iter()
                    .position(|a| a.normal.is_none())
                    .unwrap();
                let cp = mr
                    .cylinder_hole_pick(MeshHit {
                        part: MeshPart::Face(f as u32),
                        point: [14., 0., 15.],
                        normal: [1., 0., 0.],
                    })
                    .unwrap()
                    .unwrap();
                d.hole_on_cylinder(seed, cp, 2.)
            }
            "Fillet" => Some(later(d, b, &m, "Fillet", [32., 32., 10.], [50., 0., 10.])),
            "Hole" => Some(later(d, b, &m, "HoleFace", [32., 32., 10.], [50., 0., 10.])),
            "Refused" => {
                d.add_sketch(Plane::Xy);
                d.pattern(b, linear(12., 1))
            }
            _ => d.pattern(b, linear(25., 2)),
        });
        if typ == "Refused" {
            assert!(w.is_none() && before == d.to_json());
            println!("REFUSED byte-equal");
            continue;
        }
        let w = w.unwrap();
        file(&d, typ);
        let after = d.to_json();
        assert!(d.undo());
        let u = d.to_json();
        let norm = |s: &str| {
            s.lines()
                .filter(|l| !l.contains("\"next_id\""))
                .collect::<String>()
        };
        assert_eq!(norm(&before), norm(&u));
        let next = |s: &str| {
            s.lines()
                .find(|l| l.contains("\"next_id\""))
                .unwrap()
                .to_owned()
        };
        assert!(d.redo());
        assert_eq!(d.to_json(), after);
        assert!(d.undo());
        let a = d.add_sketch(Plane::Xz);
        assert!(a > w);
        assert!(!d.to_json().contains("instance 0"));
        println!("UNDO {typ} {w} {} {} new {a}", next(&before), next(&u));
    }
}
fn main() {
    let mut e = E::new();
    for mode in env::args().skip(1) {
        match mode.as_str() {
            "toggle" => toggle(&mut e),
            "corpus" => corpus(&mut e),
            "doors" => doors(&mut e),
            "sweep" => sweep(&mut e),
            "knobs"=>knobs(),"seedhole"=>seedhole(&mut e),"sidecheck"=>sidecheck(&mut e),"pause"=>pause(&mut e),"interrupted"=>interrupted(&mut e),"law" => law(&mut e),
            "piece" => piece::generate(),
            "track"=>tracked(&mut e),
            _ => extra(&mode, &mut e),
        }
    }
}
fn extra(mode: &str, e: &mut E) {
    let (base, b) = stock(e, -23., -14., 12., 8., 8.);
    let m = mesh(&base, b, e);
    let p = [-23., -14., 18.];
    let q = [-29., -14., 18.];
    let k = "Chamfer";
    let reset = || Document::from_json(&base.to_json()).unwrap();
    if mode=="wholewin"{
 let mut d=Document::new();let s=d.add_sketch(Plane::Xy);d.try_sketch_add(s,Outline::Rect{center:[0.,0.],size:[32.,20.]}).unwrap();let t=d.extrude(s,10.).unwrap();
 let mm=mesh(&d,t,e);let ch=later(&mut d,t,&mm,k,[0.,0.,10.],[-16.,0.,10.]);
 file(&d,"pre-whole");let a=insert(&mut d,t,linear(42.,3),true).unwrap();println!("WHOLE {a}");check("wholewin",&d,ch,e,k,[0.,0.,10.],[-16.,0.,10.],19197.5);
 let mut d=reset();let ch=later(&mut d,b,&m,k,p,q);let mm=mesh(&d,ch,e);let ext=later(&mut d,ch,&mm,"Plane",p,q);let a=insert(&mut d,b,linear(23.,2),false).unwrap();
 let m2=mesh(&d,ch,e);let nm=m2.face_name(m2.face_at(p,Z).unwrap() as usize).unwrap();
 let plane=d.items().iter().find(|x|matches!(x.kind,Kind::Plane(_))).unwrap();
 assert_eq!(plane.pick_names[0].as_ref().unwrap().faces,nm.faces);
 println!("PLANE {a} {:?}",nm.faces);
 check("indirect-plane",&d,ext,e,"Plane",p,q,12.*PI);
 }
 if mode=="split"{
 for x in [-28.,28.]{
 let (mut d,b)=stock(e,0.,-50.,12.,16.,-6.);
 let m=mesh(&d,b,e);let q=[x,-50.,10.];let p=[x,0.,10.];let r=later(&mut d,b,&m,k,p,q);
 let pick=d.item(r).unwrap().pick_names[0].as_ref().unwrap();assert_eq!(pick.ends.len(),2);
 let w=insert(&mut d,b,linear(120.,2),true).unwrap();let mm=mesh(&d,w,e);
 let now=mm.edge_name_at(mm.edge_at(q).unwrap() as usize,q).unwrap();
 let written=d.item(r).unwrap().pick_names[0].as_ref().unwrap();
 println!("SPLIT {x} faces={} ends={} beside={} {:?}",written.faces==now.faces,written.ends==now.ends,written.piece_beside==now.piece_beside,written.ends);
 file(&d,&format!("split-{x}"));
 check(&format!("split/front/{x}"),&d,r,e,k,p,q,198842.5);
 assert_eq!(written.ends,now.ends,"split edge at {x}, ends missing repeat 0");
 }
 }
 if mode == "negative" {
        for (i, j) in [(12., 8.), (12., 22.), (23., 8.), (23., 22.)] {
            let mut d = reset();
            let r = later(&mut d, b, &m, "HoleFace", p, q);
            let a = insert(&mut d, b, linear(i, 2), false).unwrap();
            let y = K::Linear {
                axis: Axis::Y,
                spacing: j,
                count: 2,
            };
            let w = insert(&mut d, a, y, false).unwrap();
            let mm = mesh(&d, w, e);
            for which in [a, w] {
                let mut n = d.item(r).unwrap().pick_names[0].clone().unwrap();
                let f = &mut n.faces[0];
                let z = f.parents.iter_mut().find(|t| t.item == which).unwrap();
                z.role = "instance 1".into();
                f.parents.sort();
                let loc = mm.named_face_index(&n).ok();
                let expect = if which == a {
                    if i == 12. {
                        None
                    } else {
                        mm.face_at([p[0] + i, p[1], p[2]], Z)
                    }
                } else {
                    if j == 8. {
                        None
                    } else {
                        mm.face_at([p[0], p[1] + j, p[2]], Z)
                    }
                };
                println!("NEG {i} {j} {which} {loc:?} {expect:?}");
            }
        }
        let mut d = reset();
        let r = later(&mut d, b, &m, k, p, q);
        let t = d.to_json();
        let refused = d.wrap_body(b, |d| {
            let _ = d.pattern(b, linear(21., 2))?;
            None
        });
        assert!(refused.is_none() && d.to_json() == t);
        println!("STAGED refused unchanged");
        let no = d.wrap_body(b, |d| d.pattern(b, linear(25., 201)));
        assert!(no.is_none() && d.to_json() == t);
        let a = insert(&mut d, b, linear(23., 2), false).unwrap();
        d.set_suppressed(a, true);
        check("off", &d, r, e, k, p, q, 100767.);
    }
    if mode == "isolated" {
        for mirror in [false, true] {
            for k in [
                "Chamfer",
                "Fillet",
                "HoleFace",
                "SketchFaceExtrude",
                "UpToFace",
            ] {
                let mut d = reset();
                let pp = [36., 32., 10.];
                let qq = [-50., 0., 10.];
                let r = later(&mut d, b, &m, k, pp, qq);
                let w = if mirror {
                    d.wrap_body(b, |d| d.mirror_with_mode(b, Plane3::Yz, 65., true, true))
                } else {
                    insert(&mut d, b, linear(116., 2), true)
                }
                .unwrap();
                let before = d.build_history(r, e, &|| false).unwrap();
                println!("PRE {mirror} {k} {:?}", before.rows[&r].reason());
                if k == "Chamfer" {
                    file(&d, &format!("pure-{mirror}"));
                }
                assert!(d.set_whole_body(w, false));
                check(
                    &format!("pure/{mirror}/{k}"),
                    &d,
                    r,
                    e,
                    k,
                    pp,
                    qq,
                    101536. + delta(k, 100., 10.),
                );
            }
        }
        let mut d = reset();
        let r = later(&mut d, b, &m, k, p, q);
        let w = insert(&mut d, b, linear(23., 2), false).unwrap();

        let failed = d
            .wrap_body(w, |d| {
                d.mirror_on_face(
                    w,
                    m.face_name(m.face_at(p, Z).unwrap() as usize)
                        .unwrap()
                        .clone(),
                )
            })
            .unwrap();
        let mut saved = d.item(failed).unwrap().pick_names[0].clone().unwrap();
        saved.faces[0].role = "counterbore floor".into();
        d.set_pick_names(failed, vec![Some(saved)]);
        let h = d.build_history(r, e, &|| false).unwrap();
        println!(
            "FORCED fail={:?} later={:?} volume={:?} place={:?}",
            h.rows[&failed].reason(),
            h.rows[&r].reason(),
            h.rows[&r].mesh.as_ref().map(|a| a.volume),
            h.rows[&r]
                .mesh
                .as_ref()
                .map(|a| a.face_at([-28.75, -14., 17.75], Z))
        );
    }
    if mode == "special" {
        for kind in ["Plane", "Project", "Shell"] {
            let mut d = reset();
            let r = later(&mut d, b, &m, kind, p, q);
            file(&d, &format!("before-{kind}"));
            let w = insert(&mut d, b, linear(23., 3), false).unwrap();
            file(&d, kind);
            let mm = mesh(&d, w, e);
            for a in d
                .items()
                .iter()
                .filter(|a| a.id > b && !a.pick_names.is_empty())
            {
                for (i, n) in a.pick_names.iter().enumerate() {
                    if let Some(n) = n {
                        let eng = if i == 0 {
                            mm.face_name(mm.face_at(p, Z).unwrap() as usize)
                                .unwrap()
                                .clone()
                        } else {
                            mm.edge_name_at(mm.edge_at(q).unwrap() as usize, q).unwrap()
                        };
                        println!(
                            "PICK {kind} {i} aligned={} {:?}",
                            n.faces == eng.faces && n.ends == eng.ends,
                            n.faces
                        );
                    }
                }
            }
            check(
                kind,
                &d,
                r,
                e,
                kind,
                p,
                q,
                match kind {
                    "Plane" => 12. * PI,
                    "Project" => 102304. + 6.75 * PI,
                    _ => 102304. - 98. * 98. * 8. - 10. * 6. * (9. + 8. + 8.),
                },
            );
        }
        for kind in ["edge", "mirror"] {
            let mut d = reset();
            let r = later(&mut d, b, &m, k, p, q);
            let w = if kind == "edge" {
                let t = [-23., -18., 18.];
                let hit = MeshHit {
                    part: MeshPart::Edge(m.edge_at(t).unwrap()),
                    point: t,
                    normal: [0.; 3],
                };
                let RepeatReference::AlongEdge { edge, .. } = RepeatReferenceKind::LinearDirection
                    .resolve(
                        &m,
                        &d.tagged_solid_of(b).unwrap(),
                        hit,
                        "seed",
                        None,
                        &|| false,
                    )
                    .unwrap()
                else {
                    panic!()
                };
                d.wrap_body(b, |d| d.pattern_on_edge(b, 18., 2, edge))
            } else {
                let n = m
                    .face_name(m.face_at([-17., -14., 14.], [1., 0., 0.]).unwrap() as usize)
                    .unwrap()
                    .clone();
                d.wrap_body(b, |d| d.mirror_on_face(b, n))
            }
            .unwrap();
            println!("SELF {kind} {w} {:?}", d.item(w).unwrap().pick_names);
            check(kind, &d, r, e, k, p, q, 101535.);
        }
        for (i, j) in [(12., 8.), (12., 22.), (23., 8.), (23., 22.)] {
            let mut d = reset();
            let r = later(&mut d, b, &m, "HoleFace", p, q);
            let a = insert(&mut d, b, linear(i, 2), false).unwrap();
            let y = K::Linear {
                axis: Axis::Y,
                spacing: j,
                count: 2,
            };
            let bef = d.to_json();
            assert!(insert(&mut d, b, y, false).is_none());
            assert_eq!(bef, d.to_json());
            let w = insert(&mut d, a, y, false).unwrap();
            check(
                &format!("nested/{i}/{j}"),
                &d,
                r,
                e,
                "HoleFace",
                p,
                q,
                103072. - 9. * PI,
            );
            let u = mesh(&d, w, e);
            let name = d.item(r).unwrap().pick_names[0].as_ref().unwrap();
            println!(
                "MERGE {i} {j} {:?} {:?} {:?}",
                name.faces,
                u.face_name(u.face_at(p, Z).unwrap() as usize)
                    .map(|a| &a.faces),
                u.named_face_index(name)
            );
        }
        for flip in [true, false] {
            let mut d = reset();
            let r = later(&mut d, b, &m, k, p, q);
            let outer = if flip {
                insert(&mut d, b, linear(120., 2), true)
            } else {
                d.wrap_body(b, |d| d.mirror(b, Plane3::Xz, 64., true))
            }
            .unwrap();
            let inner = if flip {
                d.wrap_body(b, |d| d.mirror_with_mode(b, Plane3::Xz, 0., true, false))
            } else {
                insert(&mut d, b, linear(21., 2), false)
            }
            .unwrap();
            let mm = mesh(&d, outer, e);
            let n = mm.edge_name_at(mm.edge_at(q).unwrap() as usize, q).unwrap();
            let save = d.item(r).unwrap().pick_names[0].as_ref().unwrap();
            println!(
                "ORDER {inner} {outer} {:?} {:?} ends={}",
                save.faces,
                n.faces,
                n.ends == save.ends
            );
            check(&format!("order/{flip}"), &d, r, e, k, p, q, 203071.);
        }
        for kind in [
            "suppress",
            "reopen",
            "count",
            "duplicate",
            "other",
            "fail",
            "cut",
            "swallow",
            "inneroff",
        ] {
            let mut d = reset();
            let mut target = b;
            if kind == "cut" || kind == "swallow" {
                let s = d
                    .add_sketch_placed(
                        Plane::Xy,
                        [0., 0., if kind == "cut" { 20. } else { 10. }],
                        [0.; 3],
                    )
                    .unwrap();
                d.try_sketch_add(
                    s,
                    Outline::Rect {
                        center: [0., -14.],
                        size: [16., 12.],
                    },
                )
                .unwrap();
                target = d
                    .extrude_on_body(
                        if kind == "cut" { C::Cut } else { C::Union },
                        b,
                        s,
                        if kind == "cut" { -20. } else { 10. },
                    )
                    .unwrap()
                    .0;
            }
            let tm = mesh(&d, target, e);
            let mut r = later(&mut d, target, &tm, k, p, q);
            let other = if kind == "other" {
                let s = d.add_sketch(Plane::Xy);
                d.try_sketch_add(
                    s,
                    Outline::Rect {
                        center: [0., 0.],
                        size: [20., 20.],
                    },
                )
                .unwrap();
                let t = d.extrude(s, 5.).unwrap();
                let othermesh = mesh(&d, t, e);
                let z = later(&mut d, t, &othermesh, k, [0., 0., 5.], [10., 0., 5.]);
                Some((z, d.item(z).unwrap().pick_names.clone()))
            } else {
                None
            };
            let a = insert(&mut d, b, linear(23., 2), false).unwrap();
            let mut v = 101535.;
            match kind {
                "other" => {
                    let (z, n) = other.unwrap();
                    assert_eq!(n, d.item(z).unwrap().pick_names);
                    check(
                        "other-body",
                        &d,
                        z,
                        e,
                        k,
                        [0., 0., 5.],
                        [10., 0., 5.],
                        1997.5,
                    );
                }
                "suppress" => {
                    d.set_suppressed(a, true);
                    v = 100767.;
                }
                "inneroff" => {
                    d.wrap_body(a, |d| d.mirror_with_mode(a, Plane3::Xz, 0., true, false))
                        .unwrap();
                    d.set_suppressed(a, true);
                    v = 100767.;
                }
                "duplicate" => {
                    let copies = d.duplicate(&[r]);
                    println!("COPIES {:?}", copies);
                    r = copies[0];
                }
                "reopen" => {
                    d = Document::from_json(&d.to_json()).unwrap();
                    d.delete_unasked(&[a], &Default::default()).unwrap();
                    check("removed", &d, r, e, k, p, q, 100767.);
                    d.wrap_body(b, |d| d.mirror_with_mode(b, Plane3::Xz, 0., true, false))
                        .unwrap();
                    println!("STALE {:?}", d.item(r).unwrap().pick_names);
                }
                "count" => {
                    assert!(d.set_pattern(a, linear(19., 3)));
                    v = 102303.;
                }
                "fail" => {
                    assert!(d.set_pattern(a, linear(140., 2)));
                    v = 101535.;
                }
                "cut" => {
                    v = 100767. - 1920.;
                }
                "swallow" => {
                    v = 100767. + 1920.;
                }
                _ => (),
            }
            check(kind, &d, r, e, k, p, q, v);
        }
    }
    if mode == "raw" {
        let seed = base.tagged_solid_of(b).unwrap();
        let one = solid_engine::Solid::Pattern {
            solid: Box::new(seed),
            step: solid_engine::PatternStep::Linear([29., 0., 0.]),
            count: 1,
        }
        .tagged(solid_engine::NodeTag::new(90, "one"));
        let mut saved = m
            .face_name(m.face_at(p, Z).unwrap() as usize)
            .unwrap()
            .clone();
        saved.faces[0].parents.push(solid_engine::SurfaceName {
            item: 90,
            role: "instance 0".into(),
            curve: None,
            parents: vec![],
        });
        saved.faces[0].parents.sort();
        match e.build_within(&one, T) {
            Ok(a) => println!(
                "COUNT1 {} {} {:?} {:?}",
                a.exact,
                a.volume,
                a.face_at(p, Z),
                a.named_face_index(&saved)
            ),
            Err(f) => println!("COUNT1 {}", f.message),
        }
    }
    if mode == "pockets" {
        for (x, step, count) in [(32., 12., 3), (32., 50., 2)] {
            let (mut d, t) = stock(e, x, 0., 12., 8., -5.);
            let u = mesh(&d, t, e);
            let pt = [x, 0., 5.];
            let at = [x - 6., 0., 10.];
            let r = later(&mut d, t, &u, k, pt, at);
            insert(&mut d, t, linear(step, count), false).unwrap();
            check(
                &format!("pocket/{step}"),
                &d,
                r,
                e,
                k,
                pt,
                at,
                99999. - 480. * if count == 3 { 2. } else { 1. },
            );
        }
        for spacing in [12., 7.] {
            let mut d = reset();
            let a = insert(&mut d, b, linear(25., 2), false).unwrap();
            let u = mesh(&d, a, e);
            let point = [2., -14., 18.];
            let r = later(&mut d, a, &u, "HoleFace", point, q);
            d.set_pattern(a, linear(spacing, 2));
            check(
                &format!("copy/{spacing}"),
                &d,
                r,
                e,
                "HoleFace",
                point,
                q,
                0.,
            );
        }
        for multi in [false, true] {
            let mut d = reset();
            let a = later(&mut d, b, &m, "HoleFace", [12., 19., 10.], q);
            assert!(d.set_hole(a, 10., Some(5.)));
            let u = mesh(&d, a, e);
            let at = [12., 19., 5.];
            let r = later(&mut d, a, &u, "HoleFace", at, q);
            insert(
                &mut d,
                a,
                if multi {
                    K::LinearGrid {
                        axis: Some(Axis::X),
                        spacing: 5.,
                        count: 2,
                        second: PatternDirection {
                            axis: Axis::Y,
                            spacing: 16.,
                            count: 2,
                        },
                    }
                } else {
                    linear(5., 2)
                },
                false,
            )
            .unwrap();
            let union = 50. * PI - 50. * (0.5f64).acos() + 2.5 * 75f64.sqrt();
            check(
                &format!("holes/{multi}"),
                &d,
                r,
                e,
                "HoleFace",
                at,
                q,
                100768. - 5. * union * if multi { 2. } else { 1. } - 9. * PI,
            );
        }
    }
    if mode == "replay" {
        for name in ["b963972b", "eed457b2"] {
            let d = load(&format!("../{name}-fillet.solid.unchecked"));
            let r = d.roots().into_iter().find(|a| a.is_body()).unwrap().id;
            check(
                name,
                &d,
                r,
                e,
                "Fillet",
                [-20., -15., 20.],
                [-15., -15., 20.],
                103000. - 10. * (4. - PI),
            );
        }
    }
}

mod piece {
use solid_engine::{
    Constraint, FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, PickName,
    Plane, Plane3, RepeatReference, RepeatReferenceKind, Segment, P3,
};
use solid_model::{
    Axis, CombineMode, Document, ExtrusionEnd, ItemId, Kind, PatternDirection, PatternKind,
    PlaneFace, PlaneSupport, ReferencePlane,
};
use std::collections::HashSet;
use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::sync::Arc;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("8ad485e5/tools/gate/hang-seconds"));

fn build_exact(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> Arc<Mesh> {
    let solid = doc.tagged_solid_of(id).expect("solid");
    let m = engine
        .build_within(&solid, CPU)
        .unwrap_or_else(|e| panic!("build {id}: {}", e.message));
    assert!(m.exact, "not exact for {id}");
    m
}
fn to_local(fr: solid_engine::SketchFrame, pt: P3) -> [f64; 2] {
    let (u, v, _) = fr.axes();
    let d = [pt[0] - fr.position[0], pt[1] - fr.position[1], pt[2] - fr.position[2]];
    [
        d[0] * u[0] + d[1] * u[1] + d[2] * u[2],
        d[0] * v[0] + d[1] * v[1] + d[2] * v[2],
    ]
}
fn make_plate(doc: &mut Document, h: f64) -> ItemId {
    let s = doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    doc.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [100., 100.] }).unwrap();
    doc.extrude(s, h).unwrap()
}
fn linear_x(doc: &mut Document, target: ItemId, spacing: f64, count: u32, whole: bool) -> ItemId {
    let p = doc.pattern(target, PatternKind::Linear { axis: Axis::X, spacing, count }).unwrap();
    if doc.item(p).unwrap().kind.whole_body() != Some(whole) {
        doc.set_whole_body(p, whole);
    }
    p
}
pub fn generate(){let mut engine=MeshEngine::new();let mut doc = Document::new();
        let plate = make_plate(&mut doc, 10.);
        let mp = build_exact(&mut engine, &doc, plate);
        let bot = mp.face_at([0., 0., 0.], [0., 0., -1.]).unwrap() as usize;
        let (bn, bg, bp) = mp.sketch_support(bot).unwrap();
        let bfr = mp.resolve_sketch_plane(&bn, &bg, bp).unwrap();

        // Cut1: y in [-10, 20], full x in [-50, 50], depth 2 upward into plate (z in [0, 2]).
        // Cut2: x in [-50, -20], y in [-50, -10], depth 2 upward into plate (z in [0, 2]).
        let sk1 = doc.add_sketch(bp);
        doc.attach_sketch(sk1, plate, bn.clone(), bg, bp, (bfr.position, bfr.rotation)).unwrap();
        doc.try_sketch_add(
            sk1,
            Outline::Rect {
                center: to_local(bfr, [0., 5., 0.]),
                size: [100., 30.],
            },
        )
        .unwrap();
        let (cut1, _) = doc.extrude_on_body(CombineMode::Cut, plate, sk1, -2.).unwrap();

        let mc1 = build_exact(&mut engine, &doc, cut1);
        let bot2 = mc1.face_at([0., -30., 0.], [0., 0., -1.]).unwrap() as usize;
        let (bn2, bg2, bp2) = mc1.sketch_support(bot2).unwrap();
        let bfr2 = mc1.resolve_sketch_plane(&bn2, &bg2, bp2).unwrap();
        let sk2 = doc.add_sketch(bp2);
        doc.attach_sketch(sk2, cut1, bn2, bg2, bp2, (bfr2.position, bfr2.rotation)).unwrap();
        doc.try_sketch_add(
            sk2,
            Outline::Rect {
                center: to_local(bfr2, [-35., -30., 0.]),
                size: [30., 40.],
            },
        )
        .unwrap();
        let (cut2, _) = doc.extrude_on_body(CombineMode::Cut, cut1, sk2, -2.).unwrap();

        // R1: whole-body touching Linear Pattern in +X (spacing 100, count 2).
        let r1 = linear_x(&mut doc, cut2, 100., 2, true);
        let mr1 = build_exact(&mut engine, &doc, r1);

        // Split x = 150 vertically with a slot y in [-35, -25], z in [0, 10], depth 5 inward.
        let right = mr1.face_at([150., 0., 5.], [1., 0., 0.]).unwrap() as usize;
        let (rn, rg, rp) = mr1.sketch_support(right).unwrap();
        let rfr = mr1.resolve_sketch_plane(&rn, &rg, rp).unwrap();
        let sk3 = doc.add_sketch(rp);
        doc.attach_sketch(sk3, r1, rn, rg, rp, (rfr.position, rfr.rotation)).unwrap();
        doc.try_sketch_add(
            sk3,
            Outline::Rect {
                center: to_local(rfr, [150., -30., 5.]),
                size: [10., 10.],
            },
        )
        .unwrap();
        let (slot, _) = doc.extrude_on_body(CombineMode::Cut, r1, sk3, -5.).unwrap();

        // Place a Hole on Piece A of x = 150 (y in [-25, 50], pick at [150, 30, 5]).
        super::file(&doc,"piece-pre");let ms = build_exact(&mut engine, &doc, slot);
        let piece_pt = [150., 30., 5.];
        let pf = ms.face_at(piece_pt, [1., 0., 0.]).unwrap() as usize;
        let pn = ms.face_name(pf).unwrap().clone();
        assert_eq!(pn.ends.len(), 1, "expected split face piece border");
        let idx_before = pn.piece_beside.expect("expected piece_beside on split piece");
        let target_before = pn.ends[0][idx_before].clone();
        assert_eq!(target_before.role, "bottom", "expected merged bottom as piece_beside, got {target_before:?}");
        assert!(
            target_before.slots().is_empty(),
            "expected merged bottom (no R1 slot), got {target_before:?}"
        );
        assert!(
            pn.ends[0].iter().any(|f| f.item == target_before.item && f.role == "bottom" && f.slots() == vec![(r1, 1)]),
            "expected unmerged R1 copy-1 bottom in same border: {:?}",
            pn.ends[0]
        );

        let at = FacePick { point: piece_pt, normal: [1., 0., 0.] };
        let (at, hn) = ms.anchored_hole_entry(&pn, at).unwrap_or((at, pn));
        let hole = doc.hole(slot, 3., Some(4.), at).unwrap();
        doc.set_pick_names(hole, vec![Some(hn)]);

        super::file(&doc,"piece-hole");}}
fn height(m:&Mesh,x:f64,y:f64)->f64{
 let mut z:f64=-1000.;
 for (_, [a,b,c]) in m.face_triangles(){
 let det=(b[0]-a[0])*(c[1]-a[1])-(c[0]-a[0])*(b[1]-a[1]);
 if det.abs()<1e-12 {continue}
 let u=((x-a[0])*(c[1]-a[1])-(y-a[1])*(c[0]-a[0]))/det;
 let v=((b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]))/det;
 if u>=-1e-9 && v>=-1e-9 && u+v<=1.+1e-9 {z=z.max(a[2]+u*(b[2]-a[2])+v*(c[2]-a[2]))}
 }
 z
}
fn tracked(e:&mut E){
 let mut d=load("crates/model/tests/fixtures/pattern-checkpoint.solid");
 let old=d.to_json();file(&d,"tracked-original");
 for (i,b) in [true,false].into_iter().enumerate(){
 let id=3;
 println!("TRACK initial {:?}",d.item(id).unwrap().kind.whole_body());
 println!("edit {}",d.set_whole_body(id,b));
 d=save_open(&d,&format!("tracked-{i}"));
 let h=d.build_history(id,e,&||false).unwrap();
 for (id,row) in &h.rows {println!("TRACK {i} {id} {:?} {:?}",row.reason(),row.mesh.as_ref().map(|m|m.volume));}
 }
 println!("track back {}",old==d.to_json());
}
fn save_open(d:&Document,n:&str)->Document{
 file(d,n);
 let a=load(&format!("{}/{}.solid.unchecked",env::var("OUT").unwrap(),n));
 assert_eq!(a.to_json(),d.to_json());a
}
fn create(d:&mut Document,b:Id,which:&str,whole:bool,keep:bool)->Id{
 match which{
 "mirror"=>d.wrap_body(b,|d|d.mirror_with_mode(b,Plane3::Yz,65.,keep,whole)),
 "circle"=>insert(d,b,K::Circular{axis:Axis::Z,center:[58.,0.,0.],angle:180.,count:2},whole),
 "grid"=>insert(d,b,K::LinearGrid{axis:Some(Axis::X),spacing:116.,count:2,second:PatternDirection{axis:Axis::Y,spacing:111.,count:2}},whole),
 _=>insert(d,b,linear(116.,2),whole)
 }.unwrap()
}
fn back(d:&mut Document,before:&str,label:&str){
 let after=d.to_json();assert!(d.undo());
 assert!(d.to_json()==before,"UNDO {label}");assert!(d.redo());assert!(d.to_json()==after,"REDO {label}");
}
fn picks(d:&Document)->String{format!("{:?}",d.items().iter().map(|i|&i.pick_names).collect::<Vec<_>>())}
fn law(e:&mut E){
 let (orig,b)=stock(e,-23.,-14.,12.,8.,8.);
 let m=mesh(&orig,b,e);
 for which in ["linear","mirror","circle","grid"]{
 let count=if which=="grid"{4.}else{2.};
 for site in ["left","front","plate","junction","copy","copyplate"]{
 let x=match which{"circle"=>139.,"mirror"=>153.,_=>93.};
 let y=if which=="circle"{14.}else{-14.};
 let (p,q,len)=match site{
 "left"=>([-23.,-14.,18.],[-29.,-14.,18.],8.),
 "front"=>([-23.,-14.,18.],[-23.,-18.,18.],12.),
 "plate"=>([36.,32.,10.],[-50.,0.,10.],100.),
 "copy"=>([x,y,18.],[x+6.,y,18.],8.),
 "copyplate"=>{let xc=if which=="mirror"{130.}else{116.};([xc,32.,10.],[xc+50.,0.,10.],100.)},
 _=>([36.,32.,10.],[-29.,-14.,10.],-8.)};
 for k in ["Chamfer","Fillet","HoleFace","SketchFaceExtrude","UpToFace","Project"]{
 if matches!(site,"front"|"junction") && !matches!(k,"Chamfer"|"Fillet"){continue}
 for start in [false,true]{
 for timing in ["earlier","later"]{
 if site.starts_with("copy") && timing=="earlier" || site=="copyplate" && !start || site=="junction" && !start && timing=="later"{continue}
 let label=format!("{timing}/{which}/{site}/{k}/{start}");
 let mut d=Document::from_json(&orig.to_json()).unwrap();
 let (r,w,fresh)=if timing=="earlier"{
 let r=later(&mut d,b,&m,k,p,q);
 let mut alt=Document::from_json(&d.to_json()).unwrap();
 create(&mut alt,b,which,!start,true);
 let w=create(&mut d,b,which,start,true);
 (r,w,Some(alt.to_json()))
 }else{
 let w=create(&mut d,b,which,start,true);
 let mw=mesh(&d,w,e);
 (later(&mut d,w,&mw,k,p,q),w,None)
 };
 let initial=d.to_json();let names=picks(&d);
 let cut=|whole:bool|delta(k,len,if site=="copy" && !whole {8.}else{p[2]});let expected=|whole| (if whole {count*100768.}else{100000.+count*768.})+cut(whole);
 check(&format!("{label}/start"),&d,r,e,k,p,q,expected(start));
 for step in 1..=2{
 let dest=if step==1{!start}else{start};let before=d.to_json();
 assert!(d.set_whole_body(w,dest));back(&mut d,&before,&label);
 if site.starts_with("copy"){assert!(names==picks(&d),"changed copy {label}")}
 if step==1{if let Some(ref fresh)=fresh{if d.to_json()!=*fresh{println!("DIFF {label}")}}}
 else if d.to_json()!=initial{println!("RETURN {label}")}
 let mut opened=save_open(&d,&format!("step-{step}-{}",label.replace('/',"-")));
 check(&format!("{label}/{step}"),&opened,r,e,k,p,q,expected(dest));
 opened.delete_unasked(&[w],&Default::default()).unwrap();
 check(&format!("{label}/remove{step}"),&opened,r,e,k,p,q,100768.+delta(k,len,p[2]));
 }
 if which=="mirror" && !site.starts_with("copy") && timing=="earlier"{
 let mut off=Document::from_json(&orig.to_json()).unwrap();
 let r0=later(&mut off,b,&m,k,p,q);
 let w0=create(&mut off,b,which,start,false);
 if k=="Chamfer" && site=="left"{file(&off,&format!("legacy-{start}"));}
 assert!(d.set_mirror(w,Plane3::Yz,65.,false));
 assert!(d.to_json()==off.to_json() && picks(&d)==names,"off {label}");
 back(&mut d,&initial,&label);
 check(&format!("keep/{label}/absent"),&off,r0,e,k,p,q,100768.+cut(start));
 assert!(off.set_mirror(w0,Plane3::Yz,65.,true));
 assert!(off.to_json()==initial);
 check(&format!("keep/{label}/restored"),&off,r0,e,k,p,q,expected(start));
 }
 if which=="mirror" && site.starts_with("copy"){
 let mut off=Document::from_json(&orig.to_json()).unwrap();
 let w0=create(&mut off,b,which,start,false);
 let mm=mesh(&off,w0,e);
 let r0=later(&mut off,w0,&mm,k,p,q);
 let ns=picks(&off);
 check(&format!("only/{label}/absent"),&off,r0,e,k,p,q,100768.+cut(start));
 assert!(off.set_mirror(w0,Plane3::Yz,65.,true));assert!(ns==picks(&off));
 check(&format!("only/{label}/restored"),&off,r0,e,k,p,q,expected(start));
 }
 println!("DONE {label}");
 }
 }
 }
 }
 }
}
fn interrupted(e:&mut E){
 let (orig,b)=stock(e,-23.,-14.,12.,8.,8.);
 for which in ["linear","mirror"]{
 for start in [true,false]{
 for site in ["left","plate","junction"]{
 for k in ["Chamfer","HoleFace","Project"]{
 if site=="junction" && (k!="Chamfer" || !start){continue}
 let (p,q,len)=match site{
 "left"=>([-23.,-14.,18.],[-29.,-14.,18.],8.),
 "plate"=>([36.,32.,10.],[-50.,0.,10.],100.),
 _=>([36.,32.,10.],[-29.,-14.,10.],-8.)};
 let mut d=Document::from_json(&orig.to_json()).unwrap();
 let w=create(&mut d,b,which,start,true);
 let mw=mesh(&d,w,e);
 let r=later(&mut d,w,&mw,k,p,q);
 let tag=format!("interrupt/{which}/{site}/{k}/{start}");
 let old=picks(&d);
 let expected=|whole| (if whole {201536.}else{101536.})+delta(k,len,p[2]);
 check(&format!("{tag}/before"),&d,r,e,k,p,q,expected(start));
 d.set_suppressed(b,true);
 let applied=d.set_whole_body(w,!start);
 d.set_suppressed(b,false);
 println!("REACH {tag} {applied} {} {} {:?}",old==picks(&d),d.item(w).unwrap().kind.whole_body().unwrap(),d.item(r).unwrap().pick_names);
 check(&format!("{tag}/resumed"),&d,r,e,k,p,q,expected(!start));
 if site=="left" && k=="Chamfer"{file(&d,&format!("interrupted-{which}-{start}"));}
 }
 }
 }
 }
}
fn pause(e:&mut E) {
 let (orig,b)=stock(e,-23.,-14.,12.,8.,8.);
 for which in ["line23","mirror0","circle","grid","mirror","linear"]{
 let mut base=Document::from_json(&orig.to_json()).unwrap();
 let w=match which{"line23"=>insert(&mut base,b,linear(23.,3),false).unwrap(),"mirror0"=>base.wrap_body(b,|d|d.mirror_with_mode(b,Plane3::Yz,0.,true,false)).unwrap(),_=>create(&mut base,b,which,false,true)};
 let mm=mesh(&base,w,e);
 for site in ["left","plate","junction","copy"]{
 let (x,y)=match which{"line23"=>(0.,-14.),"mirror0"=>(23.,-14.),"mirror"=>(153.,-14.),"circle"=>(139.,14.),_=>(93.,-14.)};
 let (p,q,len)=match site{
 "left"=>([-23.,-14.,18.],[-29.,-14.,18.],8.),
 "plate"=>([36.,32.,10.],[-50.,0.,10.],100.),
 "copy"=>([x,y,18.],[x+6.,y,18.],8.),
 _=>([36.,32.,10.],[-29.,-14.,10.],-8.)};
 for k in ["Chamfer","Fillet","HoleFace","SketchFaceExtrude","UpToFace","Project"]{
 if site=="junction" && !matches!(k,"Chamfer"|"Fillet") || site=="copy" && !matches!(k,"Chamfer"|"Fillet"){continue}
 let mut d=Document::from_json(&base.to_json()).unwrap();
 let r=later(&mut d,w,&mm,k,p,q);
 let tag=format!("pause/{which}/{site}/{k}");
 let old=d.to_json();
 let expected=100000.+768.*match which{"grid"=>4.,"line23"=>3.,_=>2.}+delta(k,len,p[2]);
 check(&format!("{tag}/before"),&d,r,e,k,p,q,expected);
 if site=="left" && k=="Chamfer"{file(&d,&format!("pause-pre-{which}"));}
 assert!(d.set_suppressed(b,true));
 for value in [true,false]{let was=d.to_json();assert!(d.set_whole_body(w,value));back(&mut d,&was,&tag);}
 assert!(d.set_suppressed(b,false));
 println!("RESUME {tag} {}",old==d.to_json());
 check(&format!("{tag}/after"),&d,r,e,k,p,q,expected);
 if site=="left" && k=="Chamfer"{file(&d,&format!("pause-post-{which}"));}
 }
 }
 }
}
fn seedhole(e:&mut E){
 let mut d=Document::new();let s=d.add_sketch(Plane::Xy);d.try_sketch_add(s,Outline::Rect{center:[0.,0.],size:[100.,100.]}).unwrap();let t=d.extrude(s,10.).unwrap();
 let m=mesh(&d,t,e);
 let at=FacePick{point:[-44.,-14.,10.],normal:Z};
 let n=m.face_name(m.face_at(at.point,Z).unwrap() as usize).unwrap().clone();
 let (at,n)=m.anchored_hole_entry(&n,at).unwrap_or((at,n));
 let b=d.hole(t,10.,Some(4.),at).unwrap();d.set_pick_names(b,vec![Some(n)]);
 let w=insert(&mut d,b,linear(88.,2),true).unwrap();
 let mm=mesh(&d,w,e);let p=[-44.,-14.,6.];
 let r=later(&mut d,w,&mm,"HoleFace",p,p);
 file(&d,"seedhole");
 check("seedhole-before",&d,r,e,"HoleFace",p,p,188000.-109.*PI);
 assert!(d.set_suppressed(b,true));assert!(d.set_whole_body(w,false));assert!(d.set_suppressed(b,false));
 file(&d,"seedhole-after");
 check("seedhole-after",&d,r,e,"HoleFace",p,p,100000.-209.*PI);
}
fn sidecheck(e:&mut E){
 for name in ["side-ready-before","side-ready","piece-70"]{
 let d=load(&format!("../{name}.solid.unchecked"));
 let m=mesh(&d,13,e);let mut floor=[0.;3];
 for (j,y) in [28.3,30.1,31.7].into_iter().enumerate(){
 for (_,tri) in m.face_triangles(){
 let [a,b,c]=tri.map(|v|[v[1],v[2],v[0]]);
 let z=5.09;
 let det=(b[0]-a[0])*(c[1]-a[1])-(c[0]-a[0])*(b[1]-a[1]);
 if det.abs()<1e-12{continue;}
 let u=((y-a[0])*(c[1]-a[1])-(z-a[1])*(c[0]-a[0]))/det;
 let v=((b[0]-a[0])*(z-a[1])-(b[1]-a[1])*(y-a[0]))/det;
 if u>=-1e-9 && v>=-1e-9 && u+v<=1.+1e-9{floor[j]=f64::max(floor[j],a[2]+u*(b[2]-a[2])+v*(c[2]-a[2]));}
 }
 }
 println!("SIDE {name} {:.7} {floor:?}",m.volume);
 }
}
fn knobs(){
 for path in include_str!("files2").lines().filter(|a|a.starts_with("docs/") && ["knob-probe.solid","knob-v1.solid","knob-n2.solid"].iter().any(|f|a.ends_with(f))){
 let d=load(path);
 let h=d.build_history(13,&mut E::new(),&||false).unwrap();
 for id in [10,13] {
 let row=&h.rows[&id];let m=row.mesh.as_ref().unwrap();
 let exact=mesh(&d,id,&mut E::new());
 println!("RECHECK {path} {id} {:?} {} {:.8} {} {:.8}",row.reason(),m.exact,m.volume,exact.exact,exact.volume);
 }
 }
}
