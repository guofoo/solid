//! The same geometry as the engine table, rebuilt through document features.
use solid_engine::{BoolMode, FacePick, Engine, MeshEngine, Outline, Plane, Profile, Segment, Solid};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};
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
#[path="/Users/edwardtan/git/solid-new/.worktrees/new/reviewR/crates/engine/tests/shell_flat/stocks.rs"] mod stocks;
const RATIOS: [f64; 14] = [
    0.2, 0.4, 0.5, 0.55, 0.58, 0.59, 0.6, 0.7, 0.8, 1., 1.2, 1.5, 2., 3.,
];
const WALLS: [f64; 4] = [0.5, 1., 2., 5.];
fn main(){
 for tagged in [false,true]{
 for (shape,base) in [("lip",2128),("draft",3472)] {
 let mut e=MeshEngine::mesh_only();
 let mut i=base;let mut n_ok=0;
 for t in [0.5,1.,2.,5.] {for ratio in RATIOS {for n in [1,2]{
 let s=stocks::make(shape,t,ratio*t,n,0.1);
 let s=if tagged {try_input(s).unwrap()}else{s};
 e.begin_batch();
 let ans=e.build_within(&s,std::time::Duration::from_secs(120));
 if ans.is_ok(){n_ok+=1;}
 match ans{
 Ok(m)=>{
 let c=ratio*t;
 for j in 0..n{
 let (axis,level,outer)=if shape=="lip"{(1,if j==0{-3.}else{3.},if j==0{(8.-2.*c)*(4.-2.*c)}else{32.})}else{(2,4.*j as f64,if j==0{48.}else{(8.-2.*c)*(6.-2.*c)})};
 let a=(axis+1)%3;let b=(axis+2)%3;
 let area=m.face_triangles().filter(|(_,tri)|tri.iter().all(|p|(p[axis]-level).abs()<1e-6)).map(|(_,[p,q,r])|0.5*((q[a]-p[a])*(r[b]-p[b])-(q[b]-p[b])*(r[a]-p[a])).abs()).sum::<f64>();
 println!("{shape} {tagged} {i} {t} {c} {n} {j} {}",outer-area);
 }
 },
 Err(e)=>println!("ERR {shape} {tagged} {i} {t} {} {n} {}",t*ratio,e.message),
 }
 i+=1;
 }}}
 println!("TOTAL {shape} {tagged} {n_ok}");
 }}}
