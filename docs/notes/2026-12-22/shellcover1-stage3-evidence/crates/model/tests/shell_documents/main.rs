//! The same geometry as the engine table, rebuilt through document features.
use solid_engine::{BoolMode, Engine, MeshEngine, Outline, Plane, Plane3, Segment, Solid};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
mod chevrons;
mod moves;
mod round_trips;
mod steps;
#[path = "../../../engine/tests/shell_flat/table.rs"]
mod table;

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

#[test]
fn drafted_document_has_a_centred_cavity() {
    let input = try_input(table::stocks::make("draft", 1., 1.2, 2, 1.)).unwrap();
    for mut engine in [
        MeshEngine::new(),
        MeshEngine::for_command(),
        MeshEngine::mesh_only(),
    ] {
        let m = engine.record(&input).unwrap();
        table::check(
            &m,
            table::hand::figures("draft", 1., 1., 1.2, 2),
            "draft 3409",
        );
        let ([x, y, _], _) = m.shown_centre(0.);
        assert!(x.abs() < 1e-6 && y.abs() < 1e-6);
    }
}

#[test]
fn mirrored_chamfers_keep_their_insets() {
    let Solid::Shell {
        solid,
        open,
        thickness,
    } = table::stocks::make("four", 1., 1., 1, 1.)
    else {
        unreachable!()
    };
    let mut d = Document::new();
    let base = stock(&mut d, *solid).unwrap();
    let mirrored = d.mirror(base, Plane3::Yz, 0., false).unwrap();
    let shell = d.shell_faces(mirrored, thickness, open).unwrap();
    let recipe = d.tagged_solid_of(shell).unwrap();
    let mesh = MeshEngine::mesh_only().record(&recipe).unwrap();
    table::check(&mesh, table::hand::figures("four", 1., 1., 1., 1), "mirror");
}

#[test]
fn shell_of_a_drafted_tube() {
    let Solid::Shell { solid, open, .. } = table::stocks::make("draft", 1., 1.2, 2, 1.) else {
        unreachable!()
    };
    let mut doc = Document::new();
    let ex = stock(&mut doc, *solid).unwrap();
    let tube = doc.shell_faces(ex, 12., open).unwrap();
    // The second opening is in the bottom rim, outside the through hole.
    for t in [0.5, 1., 2., 5.] {
        let mut doc = Document::from_json(&doc.to_json()).unwrap();
        let mouth = solid_engine::FacePick {
            point: [34., 0., 0.],
            normal: [0., 0., -1.],
        };
        let sh = doc.shell_faces(tube, t, vec![mouth]).unwrap();
        let mesh = MeshEngine::mesh_only()
            .record(&doc.tagged_solid_of(sh).unwrap())
            .unwrap();
        // A section is the difference of two shrinking rectangles.
        // Its area is linear in z, so the mid-section integrates exactly.
        let layer = |u: f64| {
            let h = 40. - u;
            let s = 0.03_f64.hypot(1.);
            let rect = |offset: f64| {
                let r = 2. * s * offset + 0.03 * h;
                ((80. - r) * (60. - r), 2. * (140. - 2. * r))
            };
            let (a, p) = rect(u);
            let (b, q) = rect(12. - u);
            let bottom = (80. - 2. * s * u) * (60. - 2. * s * u)
                - (80. - 2. * s * (12. - u)) * (60. - 2. * s * (12. - u));
            ((a - b) * h, (p + q) * s * h + 2. * (a - b), bottom)
        };
        let (v, a, _) = layer(0.);
        let (iv, ia, mouth) = layer(t);
        table::check(
            &mesh,
            (v - iv, a + ia - 2. * mouth),
            &format!("nested draft t={t}"),
        );
    }
}

type Answer=Result<std::sync::Arc<solid_engine::Mesh>,solid_engine::BuildError>;
trait Record{
fn logged(&mut self,s:&solid_engine::Solid,_:std::time::Duration)->Answer;
fn record(&mut self,s:&solid_engine::Solid)->Answer{self.logged(s,std::time::Duration::from_secs(120))}
}
impl Record for solid_engine::MeshEngine{
fn logged(&mut self,s:&solid_engine::Solid,_:std::time::Duration)->Answer{
use solid_engine::shown_step;
let r=self.build_within(s,std::time::Duration::from_secs(120));
thread_local!{static NEXT:std::cell::Cell<usize>=std::cell::Cell::new(0);}
let key=format!("{}-{}",std::thread::current().name().unwrap_or(""),NEXT.with(|n|{n.set(n.get()+1);n.get()}));
match &r{Err(e)=>println!("REC\t{key}\tERR\t{}",e.message),Ok(m)=>{
let v=m.shown_volume(0.);let a=m.shown_area(0.);
if let Some([lo,hi])=m.exact_bounds {
 let reach=lo.iter().chain(&hi).fold(0_f64,|a,x| a.max(x.abs()));
 let half=0.5*(hi[2]-lo[2]).abs();
 let mid=0.5*(lo[2]+hi[2]);
 let (mut floor,mut ceil)=(0.,0.);
 for f in &m.face_info {
  match f.normal {
   None=>{floor+=half*f.area.abs();ceil+=half*f.area.abs();}
   Some([x,y,z]) if x==0. && y==0. =>{let q=(mid-f.middle[2]).abs()*f.area.abs()*z.abs();floor+=q;ceil+=q;}
   Some(n)=>ceil+=n[2].abs()*half*f.area.abs(),
  }
 }
 println!("[BOX]\t{key}\t{reach}\t{half}\t{floor}\t{ceil}");
}
println!("REC\t{key}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}",m.exact,m.volume,m.area,v.value,a.value,shown_step(v.error),shown_step(a.error),v.error,a.error,v.readable(None),a.readable(None));}}
r
}}
