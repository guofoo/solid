#![allow(unused)]
use solid_engine::*;
use solid_model::{CombineMode,Document,ItemId,LooseCurve,Shape,ShapeKind,SketchPoint::At};
use std::time::Duration;
#[path="../../engine/tests/shell_flat/stocks.rs"]
mod stocks;
fn probe(key:String,solid:Solid,mesh:bool){
 eprintln!("CASE\t{key}");
 let mut e=if mesh {MeshEngine::mesh_only()}else{MeshEngine::new()};
 match e.build_within(&solid,Duration::from_secs(120)){
 Ok(m)=>eprintln!("OUT\t{} {}",if m.exact{"exact"}else{"tri"},m.volume),
 Err(e)=>eprintln!("OUT\t{}",e.message)
 }
}
fn stock(d: &mut Document, s: Solid) -> Option<ItemId> {
    let draft = if let Solid::DraftedExtrude { draft, .. } = &s {
        Some(*draft)
    } else {
        None
    };
    let item = match s {
        Solid::Box {
            size: [width, height, depth],
        } => {
            let b = d.add(ShapeKind::Box);
            d.set_shape(
                b,
                Shape::Box {
                    width,
                    height,
                    depth,
                },
            );
            d.set_position(b, [0.; 3]);
            b
        }
        Solid::Extrude {
            profile,
            plane,
            height,
            both,
        }
        | Solid::DraftedExtrude {
            profile,
            plane,
            height,
            both,
            ..
        } => {
            let sk = d.add_sketch(plane);
            for outline in profile.outlines {
                match outline {
                    Outline::Rect { center, size } => {
                        d.sketch_centre_rectangle(sk, center, size, None, false, &[])
                            .ok()?;
                    }
                    Outline::Path { start, segments } if height == 1e9 => {
                        // New points are limited to ±1e8. Open an older document
                        // with the actual 1e9-wide triangle or L instead. Their
                        // only sketch coordinates are 0 and ±half the span.
                        let scaled = |p: [f64; 2]| {
                            p.map(|x| {
                                assert!(x == 0. || x.abs() == height / 2.);
                                x / 10.
                            })
                        };
                        let segments = segments
                            .into_iter()
                            .map(|s| {
                                let Segment::Line { to } = s else {
                                    unreachable!()
                                };
                                Segment::Line { to: scaled(to) }
                            })
                            .collect();
                        d.sketch_add(
                            sk,
                            Outline::Path {
                                start: scaled(start),
                                segments,
                            },
                        )?;
                        let text = d.to_json();
                        assert!(text.contains("50000000.0"));
                        *d = Document::from_json(&text.replace("50000000.0", "500000000.0"))
                            .unwrap();
                    }
                    _ => {
                        d.sketch_add(sk, outline)?;
                    }
                }
            }
            let ex = d.extrude(sk, height)?;
            if both {
                d.set_extrude(ex, height, true);
            }
            if let Some(draft) = draft {
                d.set_extrude_draft(ex, draft).ok()?;
            }
            ex
        }
        Solid::Boolean {
            mode: BoolMode::Difference,
            a,
            tools,
        } => {
            let first = stock(d, *a)?;
            let mut v = vec![first];
            for solid in tools {
                v.push(stock(d, solid)?);
            }
            d.combine(CombineMode::Cut, &v)?
        }
        Solid::Shell {
            solid,
            open,
            thickness,
        } => {
            let child = stock(d, *solid)?;
            d.shell_faces(child, thickness, open)?
        }
        Solid::Chamfer { solid, edges, size } => {
            let child = stock(d, *solid)?;
            d.chamfer(child, size, edges)?
        }
        Solid::Fillet {
            solid,
            edges,
            radius,
        } => {
            let child = stock(d, *solid)?;
            d.fillet(child, radius, edges)?
        }
        _ => panic!("unexpected flat stock"),
    };
    Some(item)
}

fn try_input(recipe: Solid) -> Option<Solid> {
    let mut doc = Document::new();
    let root = stock(&mut doc, recipe)?;
    doc.tagged_solid_of(root)
}

fn face(point: P3, i: usize, s: f64) -> FacePick {
    let mut normal = [0.; 3];
    normal[i] = s;
    FacePick { point, normal }
}

fn recipe(k: &str, o: &str, t: f64, x: f64, y: f64) -> Option<(Document, ItemId, Vec<FacePick>)> {
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xy);
    let (w, h, z) = match k {
        "small" => (20., 24., 12.),
        "big" => (96., 128., 64.),
        "L" => (40., 40., 20.),
        "lip" => (8., 6., 4.),
        "post" => (24., 24., 20.),
        "turn" => (20., 24., 20.),
        "box" | "hole" => (48., 56., 32.),
        _ => unreachable!(),
    };
    let outline = match k {
        "post" => Outline::Circle {
            center: [x, y],
            radius: 12.,
        },
        "L" => Outline::Path {
            start: [x - 20., y - 20.],
            segments: [
                [x + 20., y - 20.],
                [x + 20., y - 17.],
                [x, y - 17.],
                [x, y + 20.],
                [x - 20., y + 20.],
            ]
            .map(|to| Segment::Line { to })
            .to_vec(),
        },
        "turn" => Outline::Rect {
            center: [x + 5., y + 12.],
            size: [10., 24.],
        },
        _ => Outline::Rect {
            center: [x, y],
            size: [w, h],
        },
    };
    d.sketch_add(sk, outline)?;
    let id = if k == "turn" {
        let a = d
            .sketch_add_curve(
                sk,
                LooseCurve::Line {
                    a: At([x, y - 2.]),
                    b: At([x, y + 26.]),
                },
            )
            .ok()?;
        d.revolve_about(sk, a, 360.).ok()?
    } else {
        d.extrude(sk, z)?
    };
    let id = match k {
        "post" => d.chamfer(id, 1.5, vec![[x + 12., y, 20.]])?,
        "small" => d.fillet(id, 2., vec![[x - 10., y, 12.]])?,
        "big" => d.fillet(id, 16., vec![[x, y - 64., 64.]])?,
        "lip" => d.chamfer(
            id,
            1.2,
            vec![
                [x + 4., y - 3., 2.],
                [x, y - 3., 0.],
                [x - 4., y - 3., 2.],
                [x, y - 3., 4.],
            ],
        )?,
        "hole" => d.hole(id, 8., None, face([x, y, z], 2, 1.))?,
        _ => id,
    };
    let u = match k {
        "hole" => x + 14.,
        "L" => x - 10.,
        _ => x,
    };
    let (a, b) = match k {
        "turn" => (
            face([x + 0.8, y, 0.], 1, -1.),
            face([x + 0.8, y + 24., 0.], 1, 1.),
        ),
        "small" | "lip" => (
            face([x, y - h / 2., z / 2.], 1, -1.),
            face([x, y + h / 2., z / 2.], 1, 1.),
        ),
        "big" => (
            face([x - w / 2., y, z / 2.], 0, -1.),
            face([x + w / 2., y, z / 2.], 0, 1.),
        ),
        _ => (face([u, y, 0.], 2, -1.), face([u, y, z], 2, 1.)),
    };
    let open = match o {
        "lo" => vec![a],
        "hi" => vec![b],
        "both" => vec![a, b],
        "side" => vec![face(
            [x + w / 2., if k == "L" { y - 18.5 } else { y }, z / 2.],
            0,
            1.,
        )],
        _ => panic!(),
    };
    let root = d.shell_faces(id, t, open.clone())?;
    Some((Document::from_json(&d.to_json()).ok()?, root, open))
}

fn check(k: &str, o: &str, t: f64, x: f64, y: f64) {
    let case = format!("{k} {o} wall {t} at ({x},{y})");
    let (d, id, open) = recipe(k, o, t, x, y)
        .or_else(|| {
            // Sketch point creation stops at 1e8. Reopen legacy coordinates
            // at the limit, as in shell_documents::stock. Only the L and the
            // Revolve need this. The large numbers are sketch points and picks.
            if !matches!(k, "L" | "turn") || x.abs().max(y.abs()) != 1e8 {
                return None;
            }
            let (d, id, mut open) = recipe(k, o, t, x / 2., y / 2.)?;
            let mut text = d.to_json();
            for sign in [-1., 1.] {
                for delta in [
                    -20., -18.5, -17., -10., -2., 0., 0.8, 5., 10., 12., 20., 24., 26.,
                ] {
                    let p = sign * 5e7 + delta;
                    text = text.replace(&format!("{p:?}"), &format!("{:?}", p + sign * 5e7));
                }
            }
            for f in &mut open {
                f.point[0] += x / 2.;
                f.point[1] += y / 2.;
            }
            Some((Document::from_json(&text).ok()?, id, open))
        })
        .unwrap_or_else(|| panic!("{case}"));
    probe(format!("grid {case}"),d.tagged_solid_of(id).unwrap(),false);
}
fn flat_stock_cell(kind: &str, scale: f64, t: f64, c: f64, n: usize) -> (Solid, Solid, Vec<FacePick>) {
    let (x, y, z) = (40. * scale, 30. * scale, 20. * scale);
    let (stock, open) = if kind == "lip" {
        let bx = Solid::Box { size: [2. * x, 2. * y, 2. * z] };
        let edges = vec![[x, -y, 0.], [0., -y, -z], [-x, -y, 0.], [0., -y, z]];
        let st = Solid::Chamfer { solid: Box::new(bx), size: c, edges };
        let op = vec![
            FacePick { point: [0., -y, 0.], normal: [0., -1., 0.] },
            FacePick { point: [0., y, 0.], normal: [0., 1., 0.] },
        ];
        (st, op[..n].to_vec())
    } else {
        let st = Solid::DraftedExtrude {
            profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [2. * x, 2. * y] }] },
            plane: Plane::Xy,
            height: 2. * z,
            both: false,
            draft: (c / (2. * z)).atan().to_degrees(),
        };
        let op = vec![
            FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] },
            FacePick { point: [0., 0., 2. * z], normal: [0., 0., 1.] },
        ];
        (st, op[..n].to_vec())
    };
    let shelled = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: open.clone() };
    (stock, shelled, open)
}
const SHAPES: [&str; 13] = [
    "one", "adj", "opp", "three", "four", "vert", "lip", "cut", "six", "eight", "draft", "L", "T",
];
const RATIOS: [f64; 14] = [
    0.2, 0.4, 0.5, 0.55, 0.58, 0.59, 0.6, 0.7, 0.8, 1., 1.2, 1.5, 2., 3.,
];
const WALLS: [f64; 4] = [0.5, 1., 2., 5.];

#[test] fn replay(){
check("L","side",2f64,0f64,0f64);
check("L","side",2f64,100000f64,0f64);
check("L","side",2f64,0f64,100000f64);
check("L","side",2f64,100000f64,100000f64);
check("L","side",2f64,-100000f64,0f64);
check("L","side",2f64,0f64,-100000f64);
check("L","side",2f64,-100000f64,-100000f64);
check("L","side",2f64,1000000f64,0f64);
check("L","side",2f64,0f64,1000000f64);
check("L","side",2f64,1000000f64,1000000f64);
check("L","side",2f64,-1000000f64,0f64);
check("L","side",2f64,0f64,-1000000f64);
check("L","side",2f64,-1000000f64,-1000000f64);
check("L","side",2f64,3500000f64,0f64);
check("L","side",2f64,0f64,3500000f64);
check("L","side",2f64,3500000f64,3500000f64);
check("L","side",2f64,-3500000f64,0f64);
check("L","side",2f64,0f64,-3500000f64);
check("L","side",2f64,-3500000f64,-3500000f64);
check("L","side",2f64,3582578.5f64,0f64);
check("L","side",2f64,0f64,3582578.5f64);
check("L","side",2f64,3582578.5f64,3582578.5f64);
check("L","side",2f64,-3582578.5f64,0f64);
check("L","side",2f64,0f64,-3582578.5f64);
check("L","side",2f64,-3582578.5f64,-3582578.5f64);
check("L","side",2f64,3582579f64,0f64);
check("L","side",2f64,0f64,3582579f64);
check("L","side",2f64,3582579f64,3582579f64);
check("L","side",2f64,-3582579f64,0f64);
check("L","side",2f64,0f64,-3582579f64);
check("L","side",2f64,-3582579f64,-3582579f64);
check("L","side",2f64,10000000f64,0f64);
check("L","side",2f64,0f64,10000000f64);
check("L","side",2f64,10000000f64,10000000f64);
check("L","side",2f64,-10000000f64,0f64);
check("L","side",2f64,0f64,-10000000f64);
check("L","side",2f64,-10000000f64,-10000000f64);
check("L","side",2f64,17000000f64,0f64);
check("L","side",2f64,0f64,17000000f64);
check("L","side",2f64,17000000f64,17000000f64);
check("L","side",2f64,-17000000f64,0f64);
check("L","side",2f64,0f64,-17000000f64);
check("L","side",2f64,-17000000f64,-17000000f64);
check("L","side",2f64,20000000f64,0f64);
check("L","side",2f64,0f64,20000000f64);
check("L","side",2f64,20000000f64,20000000f64);
check("L","side",2f64,-20000000f64,0f64);
check("L","side",2f64,0f64,-20000000f64);
check("L","side",2f64,-20000000f64,-20000000f64);
check("L","side",2f64,50000000f64,0f64);
check("L","side",2f64,0f64,50000000f64);
check("L","side",2f64,50000000f64,50000000f64);
check("L","side",2f64,-50000000f64,0f64);
check("L","side",2f64,0f64,-50000000f64);
check("L","side",2f64,-50000000f64,-50000000f64);
check("L","side",2f64,100000000f64,0f64);
check("L","side",2f64,0f64,100000000f64);
check("L","side",2f64,100000000f64,100000000f64);
check("L","side",2f64,-100000000f64,0f64);
check("L","side",2f64,0f64,-100000000f64);
check("L","side",2f64,-100000000f64,-100000000f64);
check("lip","lo",1f64,0f64,0f64);
check("lip","lo",1f64,100000f64,0f64);
check("lip","lo",1f64,0f64,100000f64);
check("lip","lo",1f64,100000f64,100000f64);
check("lip","lo",1f64,-100000f64,0f64);
check("lip","lo",1f64,0f64,-100000f64);
check("lip","lo",1f64,-100000f64,-100000f64);
check("lip","lo",1f64,1000000f64,0f64);
check("lip","lo",1f64,0f64,1000000f64);
check("lip","lo",1f64,1000000f64,1000000f64);
check("lip","lo",1f64,-1000000f64,0f64);
check("lip","lo",1f64,0f64,-1000000f64);
check("lip","lo",1f64,-1000000f64,-1000000f64);
check("lip","lo",1f64,3500000f64,0f64);
check("lip","lo",1f64,0f64,3500000f64);
check("lip","lo",1f64,3500000f64,3500000f64);
check("lip","lo",1f64,-3500000f64,0f64);
check("lip","lo",1f64,0f64,-3500000f64);
check("lip","lo",1f64,-3500000f64,-3500000f64);
check("lip","lo",1f64,3582578.5f64,0f64);
check("lip","lo",1f64,0f64,3582578.5f64);
check("lip","lo",1f64,3582578.5f64,3582578.5f64);
check("lip","lo",1f64,-3582578.5f64,0f64);
check("lip","lo",1f64,0f64,-3582578.5f64);
check("lip","lo",1f64,-3582578.5f64,-3582578.5f64);
check("lip","lo",1f64,3582579f64,0f64);
check("lip","lo",1f64,0f64,3582579f64);
check("lip","lo",1f64,3582579f64,3582579f64);
check("lip","lo",1f64,-3582579f64,0f64);
check("lip","lo",1f64,0f64,-3582579f64);
check("lip","lo",1f64,-3582579f64,-3582579f64);
check("lip","lo",1f64,10000000f64,0f64);
check("lip","lo",1f64,0f64,10000000f64);
check("lip","lo",1f64,10000000f64,10000000f64);
check("lip","lo",1f64,-10000000f64,0f64);
check("lip","lo",1f64,0f64,-10000000f64);
check("lip","lo",1f64,-10000000f64,-10000000f64);
check("lip","lo",1f64,17000000f64,0f64);
check("lip","lo",1f64,0f64,17000000f64);
check("lip","lo",1f64,17000000f64,17000000f64);
check("lip","lo",1f64,-17000000f64,0f64);
check("lip","lo",1f64,0f64,-17000000f64);
check("lip","lo",1f64,-17000000f64,-17000000f64);
check("lip","lo",1f64,20000000f64,0f64);
check("lip","lo",1f64,0f64,20000000f64);
check("lip","lo",1f64,20000000f64,20000000f64);
check("lip","lo",1f64,-20000000f64,0f64);
check("lip","lo",1f64,0f64,-20000000f64);
check("lip","lo",1f64,-20000000f64,-20000000f64);
check("lip","lo",1f64,50000000f64,0f64);
check("lip","lo",1f64,0f64,50000000f64);
check("lip","lo",1f64,50000000f64,50000000f64);
check("lip","lo",1f64,-50000000f64,0f64);
check("lip","lo",1f64,0f64,-50000000f64);
check("lip","lo",1f64,-50000000f64,-50000000f64);
check("lip","lo",1f64,100000000f64,0f64);
check("lip","lo",1f64,0f64,100000000f64);
check("lip","lo",1f64,100000000f64,100000000f64);
check("lip","lo",1f64,-100000000f64,0f64);
check("lip","lo",1f64,0f64,-100000000f64);
check("lip","lo",1f64,-100000000f64,-100000000f64);
check("L","side",8f64,0f64,0f64);
check("L","side",8f64,10000000f64,0f64);
check("lip","both",1f64,0f64,0f64);
check("lip","both",1f64,10000000f64,0f64);
for (source,id) in [("generated",2126),("generated",2127),("generated",2154),("generated",2155),("generated",2166),("generated",2167),("generated",2168),("generated",2169),("generated",2170),("generated",2171),("generated",2172),("generated",2173),("generated",2174),("generated",2175),("generated",2176),("generated",2177),("generated",2178),("generated",2179),("generated",3525),("generated",3533),("generated",3535),("generated",3537),("generated",3539),("generated",3541),("generated",3543),("generated",3545),("generated",3547),("generated",3549),("fallback",2170),("fallback",2171),("fallback",2126),("fallback",2127),("fallback",2154),("fallback",2155),("fallback",2166),("fallback",2167),("fallback",2168),("fallback",2169),("fallback",2172),("fallback",2173),("fallback",2174),("fallback",2175),("fallback",2178),("fallback",2179)] {
let t=WALLS[(id/28)%4];let c=t*RATIOS[(id/2)%14];let n=1+id%2;
 let g=[1.,0.1,10.][(id/112)%3];let k=SHAPES[id/336];
 let solid=stocks::make(k,t,c,n,g);
probe(format!("shell_flat {source} {id} {k} g{g} t{t} c{c} n{n}"),solid,true);}
for (source,id) in [("generated",2126),("generated",2127),("generated",2154),("generated",2155),("generated",2166),("generated",2167),("generated",2168),("generated",2169),("generated",2170),("generated",2171),("generated",2172),("generated",2173),("generated",2174),("generated",2175),("generated",2176),("generated",2177),("generated",2178),("generated",2179),("generated",3495),("generated",3503),("generated",3505),("generated",3507),("generated",3509),("generated",3511),("generated",3513),("generated",3515),("generated",3517),("generated",3519),("fallback",2170),("fallback",2171),("fallback",2126),("fallback",2127),("fallback",2154),("fallback",2155),("fallback",2166),("fallback",2167),("fallback",2168),("fallback",2169),("fallback",2172),("fallback",2173),("fallback",2174),("fallback",2175),("fallback",2178),("fallback",2179)] {
let t=WALLS[(id/28)%4];let c=t*RATIOS[(id/2)%14];let n=1+id%2;
 let g=[1.,0.1,10.][(id/112)%3];let k=SHAPES[id/336];
 let solid=stocks::make(k,t,c,n,g);
let solid=try_input(solid).unwrap();
probe(format!("shell_documents {source} {id} {k} g{g} t{t} c{c} n{n}"),solid,true);}
    let cells12 = [
        (2176, "lip", 0.1, 1.0, 1.2, 1),
        (2177, "lip", 0.1, 1.0, 1.2, 2),
        (3525, "draft", 0.1, 1.0, 2.0, 2),
        (3533, "draft", 0.1, 2.0, 1.0, 2),
        (3535, "draft", 0.1, 2.0, 1.1, 2),
        (3537, "draft", 0.1, 2.0, 1.16, 2),
        (3539, "draft", 0.1, 2.0, 1.18, 2),
        (3541, "draft", 0.1, 2.0, 1.2, 2),
        (3543, "draft", 0.1, 2.0, 1.4, 2),
        (3545, "draft", 0.1, 2.0, 1.6, 2),
        (3547, "draft", 0.1, 2.0, 2.0, 2),
        (3549, "draft", 0.1, 2.0, 2.4, 2),
    ];
    for (cid, kind, scale, t, c, n) in cells12 {
        let (stock_s, shell_s, open) = flat_stock_cell(kind, scale, t, c, n);
for mesh in [true,false]{probe(format!("DQ cell_{cid} mesh={mesh}"),shell_s.clone(),mesh);}}

    {
        let outer = Solid::Placed {
            solid: Box::new(Solid::Box { size: [40., 40., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let cut = Solid::Placed {
            solid: Box::new(Solid::Box { size: [32., 32., 12.] }),
            position: [0., 0., 16.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(outer), tools: vec![cut] };
        let pick = face([18., 0., 20.], 2, 1.);
        for t in [1.0_f64, 1.8, 1.95, 2.05, 2.5, 3.0] {
if t<2. {continue;}
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
probe(format!("DQ pocket_rim4 {t}"),sh,false);}}

    {
        let outer = Solid::Placed {
            solid: Box::new(Solid::Box { size: [40., 40., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let cut = Solid::Placed {
            solid: Box::new(Solid::Box { size: [22., 32., 18.] }),
            position: [11., 0., 13.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(outer), tools: vec![cut] };
        let pick = face([20., 0., 2.], 0, 1.);
        for t in [1.0_f64, 1.8, 1.95, 2.05, 2.5, 3.0] {
if t<2. {continue;}
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
probe(format!("DQ pocket_floor4 {t}"),sh,false);}}

    {
        let main_b = Solid::Placed {
            solid: Box::new(Solid::Box { size: [30., 30., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let lip_b = Solid::Placed {
            solid: Box::new(Solid::Box { size: [10., 30., 4.] }),
            position: [20., 0., 2.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(main_b), tools: vec![lip_b] };
        let pick = face([25., 0., 2.], 0, 1.);
        for t in [1.0_f64, 1.8, 1.95, 2.05, 2.2, 3.0] {
if t<2. {continue;}
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
probe(format!("DQ thin_lip4 {t}"),sh,false);}}

    {
        let base_b = Solid::Placed {
            solid: Box::new(Solid::Box { size: [30., 30., 20.] }),
            position: [0., 0., 10.],
            rotation: [0.; 3],
        };
        let boss_b = Solid::Placed {
            solid: Box::new(Solid::Box { size: [6., 6., 8.] }),
            position: [0., 0., 24.],
            rotation: [0.; 3],
        };
        let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(base_b), tools: vec![boss_b] };
        let pick = face([0., 0., 28.], 2, 1.);
        for t in [1.0_f64, 2.5, 2.9, 3.1, 3.5] {
if t<3. {continue;}
            let sh = Solid::Shell { solid: Box::new(stock.clone()), thickness: t, open: vec![pick] };
probe(format!("DQ narrow_boss6 {t}"),sh,false);}}
    let t = 2.0_f64;
    let r_out = 14.0_f64;
    let h_out = 24.0_f64;
    let c_out = 2.0_f64;
    let base_cyl = Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: r_out }] },
        plane: Plane::Xy,
        height: h_out,
        both: false,
    };
    let base_chamf = Solid::Chamfer { solid: Box::new(base_cyl), size: c_out, edges: vec![[r_out, 0., h_out]] };

for (dname,dir) in [("diagPPP",[1.,1.,1.]),("diagNPN",[-1.,1.,-1.])]{
 let d=1e6;
            let at = [dir[0] * d, dir[1] * d, dir[2] * d];
            let placed_stock = Solid::Placed { solid: Box::new(base_chamf.clone()), position: at, rotation: [0.; 3] };
            let pick = face(at, 2, -1.);
            let shell_s = Solid::Shell { solid: Box::new(placed_stock.clone()), thickness: t, open: vec![pick] };
            let label = format!("cyl_{dname}_{d:e}");
probe(format!("DQ {label}"),shell_s,false);}}
