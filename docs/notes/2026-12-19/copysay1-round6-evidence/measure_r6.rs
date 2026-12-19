#[path="support/temp_place.rs"] mod temp_place;
use solid_model::{Document, ShapeKind, Axis, PatternKind, ReferencePlane, PlaneSupport, PlaneFace};
use solid_engine::{MeshEngine,Engine,Plane3,Outline};
#[test]
fn measure() {
    let dir = temp_place::TempPlace::new("mirror-round6");
    let path = dir.join("case.solid");
    for case in ["top","bottom","linear","plain","plane"] {
        let mut d = Document::new();
        let stock = d.add(ShapeKind::Box);
        let sign=if case=="bottom"{-1.}else{1.};
        let normal=[0.,sign,0.];
        let (body, point) = match case {
            "plain" => {d.set_position(stock,[0.;3]); (stock,[0.,10.,0.])},
            "linear" => {
                d.set_position(stock,[0.;3]);
                (d.pattern(stock,PatternKind::Linear{axis:Axis::X,spacing:60.,count:2}).unwrap(),[60.,10.,0.])
            }
            _ => {
                d.set_position(stock,[0.,-40.*sign,0.]);
                (d.mirror_with_mode(stock,Plane3::Xz,0.,true,true).unwrap(),[0.,50.*sign,0.])
            }
        };
        let mesh=MeshEngine::new().build(&d.tagged_solid_of(body).unwrap()).unwrap();
        let face=mesh.face_at(point,normal).expect(case) as usize;
        let (name,grid,plane)=mesh.sketch_support(face).unwrap();
        println!("FACE {case} {name:?} {grid:?}");
        let frame=mesh.resolve_sketch_plane(&name,&grid,plane).unwrap();
        let id=if case=="plane" {
            d.add_reference_plane(ReferencePlane{support:PlaneSupport::Face(PlaneFace{target:body,grid,plane}),offset:0.},vec![name]).unwrap()
        }else{
            let id=d.add_sketch(plane);
            d.attach_sketch(id,body,name,grid,plane,(frame.position,frame.rotation)).unwrap();
            d.try_sketch_add(id,Outline::Circle{center:[0.;2],radius:4.}).unwrap();
            id
        };
        for stage in ["pick","save","removed","resave","strip","reopen"] {
            match stage {
                "save"|"resave"=>d.save(&path).unwrap(),
                "removed" if body!=stock=>assert!(d.release(body)),
                "strip"=>{
                    let mut bytes=std::fs::read_to_string(&path).unwrap();
                    if let Some(a)=bytes.find(",\"removed_repeats\":") {
                        let b=a+bytes[a..].find("]]").unwrap()+2;
                        bytes.replace_range(a..b,"");
                    }
                    std::fs::write(&path,bytes).unwrap();
                }
                "reopen"=>d=Document::open(&path).unwrap(),
                _=>()
            }
            let stored=&d.item(id).unwrap().pick_names[0].as_ref().unwrap().description;
            let file=std::fs::read_to_string(&path).unwrap_or_default();
            println!("READ\t{case}\t{stage}\t{stored}\t{:?}",if stage=="pick"{""}else{&file});
        }
    }
}
