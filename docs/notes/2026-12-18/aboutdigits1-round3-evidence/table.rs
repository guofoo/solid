use solid_engine::{shown_step, Engine, FacePick, MeshEngine, Outline, Plane, Bounded};
use solid_model::{Document,ItemId,Shape,ShapeKind};
use std::time::Duration;
fn loft([x, y, z]: [f64; 3], circle: bool) -> (Document, ItemId) {
    let mut d = Document::new();
    let ids = [0., y / 2., y].map(|h| {
        let i = d.add_sketch_placed(Plane::Xz, [0., h, 0.], [0.; 3]).unwrap();
        d.sketch_add(
            i,
            if circle {
                Outline::Circle {
                    center: [0.; 2],
                    radius: x / 2.,
                }
            } else {
                Outline::Rect {
                    center: [0.; 2],
                    size: [x, z],
                }
            },
        )
        .unwrap();
        i
    });
    let i = d.loft(&ids).unwrap();
    (d, i)
}
fn main(){
 let budget=Duration::from_secs(std::fs::read_to_string("tools/gate/hang-seconds").unwrap().trim().parse().unwrap());
 for k in [0.01_f64,1.,100.]{
 for ratio in [5e-10,1e-9,2e-9,5e-9,1e-8,2e-8,5e-8,1e-7,1e-6,1e-5,1e-4,1e-3]{
 for primitive in [true,false]{
 for n in (if primitive{1}else{2})..=3{
 let p=|x,y,z|[x*k,y*k,z*k];
 let wall=24.*ratio;
                    let (mut d, i) = if primitive {
                        let mut d = Document::new();
                        let i = d.add(ShapeKind::Box);
                        d.set_shape(
                            i,
                            Shape::Box {
                                width: 20. * k,
                                height: 24. * k,
                                depth: 12. * k,
                            },
                        );
                        d.set_position(i, p(0., 12., 0.));
                        (d, i)
                    } else {
                        loft(p(20., 24., 12.), false)
                    };
                    let offset = if primitive {12.} else {0.};
                    let faces = vec![
                        FacePick {
                            point: p(2., 24.-offset, 2.),
                            normal: [0., 1., 0.],
                        },
                        FacePick {
                            point: p(2., -offset, 2.),
                            normal: [0., -1., 0.],
                        },
                        FacePick {
                            point: p(10., 11.-offset, 2.),
                            normal: [1., 0., 0.],
                        },
                    ];
                    let id = d.shell_faces(i, k * wall, faces[..n].to_vec()).unwrap();
 let name=format!("{}-{n}-{k}-{ratio:e}",if primitive{"Box"}else{"Loft"});
 std::fs::write(format!("{}/parts/{name}.solid",std::env::var("PROBE").unwrap()),d.to_json()).unwrap();
 for mesh in [false,true]{
 let mut e=if mesh{MeshEngine::mesh_only()}else{MeshEngine::new()};
 let s=d.tagged_solid_of(id).unwrap();
 match e.build_within(&s,budget){
 Err(e)=>println!("{name}\t{mesh}\tERR\t{}",e.message),
 Ok(m)=>{
 let v=m.shown_volume(0.);let a=m.shown_area(0.);let (mut c,error)=m.shown_centre(0.);if primitive{c[1]+=12.*k}
 print!("{name}\t{mesh}\t{}",if m.exact{"E"}else{"A"});
 for (x,span) in [(v,None),(a,None),(Bounded{value:c[0],error},Some(20.*k)),(Bounded{value:c[1],error},Some(24.*k)),(Bounded{value:c[2],error},Some(12.*k))]{
 let r=if span.is_some() && v.readable(None).is_none(){None}else{x.readable(span)};
 print!("\t{}\t{}\t{}",x.value,shown_step(x.error),r.map_or("-".to_owned(),|val|format!("{val:.3}")));
 }
 println!();
 }
 }
 }
 }}}}}
