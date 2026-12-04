//! Replace Reference never leaves a feature standing on another part (review J, findings 3).
//! A sketch whose feature is joined to, cut from or drilled into a part stays on that part; a
//! sketch with nothing built from it, or whose feature is a body of its own, may move to any
//! part, and is then that part's wholly.
#[path = "support/temp_place.rs"]
mod temp_place;

use solid_engine::{Engine, MeshEngine, Outline, Plane};
use solid_model::{Axis, CombineMode, Document, FixedFace, HoleSpec, PatternKind, Shape, ShapeKind};
use std::f64::consts::PI;

const BOSS: f64 = 27. * PI; // a circle of radius 3, 3 high

/// A plate 60 x 10 x 40 (Part 1) and a box 20 x 20 x 20 at x = 100 (Part 2).
fn scene() -> (Document, u64, u64) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xz);
    d.sketch_add(s, Outline::Rect { center: [0.; 2], size: [60., 40.] }).unwrap();
    let plate = d.extrude(s, 10.).unwrap();
    let other = d.add(ShapeKind::Box);
    d.set_shape(other, Shape::Box { width: 20., height: 20., depth: 20. });
    d.set_position(other, [100., 10., 0.]);
    (d, plate, other)
}

/// The face of `body` under `at` (in the body's own frame) as Replace Reference takes it.
fn attach(d: &mut Document, e: &mut MeshEngine, sketch: u64, body: u64, at: [f64; 3]) -> Result<String, String> {
    let m = e.build(&d.tagged_solid_of(body).unwrap()).unwrap();
    let face = m.face_at(at, [0., 1., 0.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(face).unwrap();
    let frame = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    d.attach_sketch(sketch, body, name, grid, plane, (frame.position, frame.rotation))
}

fn sketch_on_plate(d: &mut Document, e: &mut MeshEngine, plate: u64, fixed: bool) -> u64 {
    if fixed {
        return d.add_face_sketch_placed(Plane::Xz, [0., 10., 0.], [0.; 3], Some((FixedFace::Triangles, plate))).unwrap();
    }
    let s = d.add_sketch(Plane::Xz);
    attach(d, e, s, plate, [0., 10., 0.]).unwrap();
    s
}

/// Every part as (name, volume, lowest x, highest x) in the world.
fn parts(d: &Document, e: &mut MeshEngine) -> Vec<(String, f64, f64, f64)> {
    let roots: Vec<_> = d.roots().iter().filter(|i| i.is_body()).map(|i| i.id).collect();
    roots.into_iter().map(|id| {
        let m = e.build(&d.tagged_solid_of(id).unwrap()).unwrap();
        let x = d.item(id).unwrap().position[0];
        (d.part_name(id).unwrap(), m.volume, m.min[0] as f64 + x, m.max[0] as f64 + x)
    }).collect()
}

fn near(a: f64, b: f64) -> bool { (a - b).abs() < 1e-3 }

/// A refusal changes nothing: no item, no undo step, no revision.
fn refused(d: &mut Document, e: &mut MeshEngine, sketch: u64, body: u64, at: [f64; 3]) -> String {
    let (items, json, undo, revision) = (d.items().to_vec(), d.to_json(), d.undo_description(), d.revision());
    let why = attach(d, e, sketch, body, at).unwrap_err();
    assert_eq!(d.items(), items);
    assert_eq!(d.to_json(), json);
    assert_eq!(d.undo_description(), undo);
    assert_eq!(d.revision(), revision);
    assert!(d.check_sketch_move(sketch, body).is_err());
    why
}


#[test]
fn different_branch_of_the_same_boolean_and_a_real_cycle(){
 let mut e=MeshEngine::new();let (mut d,plate,other)=scene();let sk=sketch_on_plate(&mut d,&mut e,plate,false);
 d.sketch_add(sk,Outline::Circle{center:[8.,0.],radius:3.}).unwrap();
 let(cut,_)=d.extrude_on_body(CombineMode::Cut,plate,sk,-4.).unwrap();
 let sum=d.combine(CombineMode::Union,&[cut,other]).unwrap();
 let v=|e:&mut MeshEngine,d:&Document,id|e.build(&d.tagged_solid_of(id).unwrap()).unwrap().volume;
 let before=v(&mut e,&d,sum);assert!((before-(32000.-36.*PI)).abs()<0.001);
 let original=d.to_json();
 let cycle=attach(&mut d,&mut e,sk,cut,[-5.,10.,0.]);
 println!("TRUE CYCLE {cycle:?} unchanged={}",d.to_json()==original);assert!(cycle.is_err());assert_eq!(original,d.to_json());
 let reason=d.check_sketch_move(sk,other);let result=attach(&mut d,&mut e,sk,other,[0.,10.,0.]);let after=v(&mut e,&d,sum);
 println!("LATER TOOL root={sum} part_of_stock={:?} part_of_other={:?} check={reason:?} result={result:?} before={before} after={after} stock={:?}",d.part_of(plate),d.part_of(other),d.sketch_stock(sk));
 if result.is_ok(){let t=temp_place::TempPlace::new("move-branches");let path=t.join("part.solid");d.save(&path).unwrap();let reopened=Document::open(&path).unwrap();let restored=v(&mut e,&reopened,sum);
 println!("LATER TOOL reopened={restored}");assert!(d.undo());assert_eq!(d.to_json(),original);assert!(d.redo());}
}
#[test]
fn rib_cross_part(){
 use solid_engine::Segment;
 let mut d=Document::new();let mut e=MeshEngine::new();let path=d.add_sketch(Plane::Xy);let line=|to|Segment::Line{to};
 d.sketch_add_path(path,[0.,0.],&[[60.,0.],[60.,6.],[6.,6.],[6.,60.],[0.,60.],[0.,0.]].map(line),&[]).unwrap();
 let stock=d.extrude(path,80.).unwrap();d.set_extrude(stock,80.,true);
 let tab=d.add(ShapeKind::Box);d.set_shape(tab,Shape::Box{width:4.,height:2.,depth:12.});d.set_position(tab,[-2.,20.,6.]);
 let part=d.combine(CombineMode::Union,&[stock,tab]).unwrap();let other=d.add(ShapeKind::Box);d.set_position(other,[100.,0.,0.]);
 let m=e.build(&d.tagged_solid_of(part).unwrap()).unwrap();let face=m.face_at([-2.,20.,12.],[0.,0.,1.]).unwrap() as usize;
 let(n,g,p)=m.sketch_support(face).unwrap();let f=m.resolve_sketch_plane(&n,&g,p).unwrap();let sk=d.add_sketch(p);d.attach_sketch(sk,part,n,g,p,(f.position,f.rotation)).unwrap();
 let uv=|pt:[f64;3]|{let(a,b,_)=f.axes();[a,b].map(|u|(0..3).map(|k|u[k]*(pt[k]-f.position[k])).sum())};
 d.sketch_add_path(sk,uv([6.,36.,12.]),&[line(uv([36.,6.,12.]))],&[]).unwrap();let rib=d.commit_built_section(d.revision(),&solid_model::Kind::Rib{source:part,sketch:sk,thickness:6.,flipped:false}).unwrap();
 let m=e.build(&d.tagged_solid_of(rib).unwrap()).unwrap();let before=d.to_json();let r=attach(&mut d,&mut e,sk,other,[0.,10.,0.]);
 println!("RIB MOVE {r:?} volume={} hand=57516",m.volume);assert!((m.volume-57516.).abs()<0.001);assert!(r.unwrap_err().contains("a rib of Part"));assert_eq!(before,d.to_json());
}
