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
const T: Duration = Duration::from_secs(include!("../../../../eed457b2/tools/gate/hang-seconds"));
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
            "HoleFace" => m.face_at([p[0], p[1], p[2] - 4.], Z).is_some(),
            "UpToFace" => m
                .face_at([p[0] + 1.5, p[1], p[2] - 2.], [-1., 0., 0.])
                .is_some(),
            "Project" | "SketchFaceExtrude" => m.face_at([p[0], p[1], p[2] + 3.], Z).is_some(),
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
    for (i, s) in include_str!("../../../../toggle.tsv").lines().skip(1).enumerate() {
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
    let mut n = 0;
    for path in include_str!("../../../../files").lines() {
        let text = fs::read_to_string(path).unwrap();
        let d = Document::from_json(&text).unwrap();
        if !d
            .items()
            .iter()
            .any(|i| matches!(i.kind, Kind::Pattern { .. } | Kind::Mirror { .. }))
        {
            continue;
        }
        n += 1;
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
    println!("FILES {n}");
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
