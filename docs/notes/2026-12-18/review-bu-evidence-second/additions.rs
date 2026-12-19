use solid_model::{Document,Shape,ShapeKind,Axis,PatternKind};
use solid_engine::{Outline,Plane,FacePick};
fn main(){
 let root=std::env::var("SECOND").unwrap();
 for k in [0.01,1.,100.] {
 let p=|x:f64,y:f64,z:f64|[x*k,y*k,z*k];
 let top=FacePick{point:p(2.,24.,2.),normal:[0.,1.,0.]};
 let bottom=FacePick{point:p(2.,0.,2.),normal:[0.,-1.,0.]};
 let side=FacePick{point:p(10.,11.,2.),normal:[1.,0.,0.]};
 for typ in ["Turn","Cone","Soft","Copies","NarrowWall"]{
 let mut d=Document::new();
 let body=match typ{
 "Turn"=>{let s=d.add_sketch(Plane::Xy);d.sketch_add(s,Outline::Rect{center:[5.*k,12.*k],size:[10.*k,24.*k]}).unwrap();d.revolve(s,360.).unwrap()},
 "Cone"=>{let i=d.add(ShapeKind::Cone);d.set_shape(i,Shape::Cone{radius:10.*k,top_radius:6.*k,height:24.*k});d.set_position(i,p(0.,12.,0.));i},
 _=>{let i=d.add(ShapeKind::Box);d.set_shape(i,Shape::Box{width:20.*k,height:24.*k,depth:12.*k});d.set_position(i,p(0.,12.,0.));
 if typ=="Soft"{d.fillet(i,k,vec![p(-10.,12.,6.)]).unwrap()}else if typ=="Copies"{let row=d.pattern(i,PatternKind::Linear{axis:Axis::X,spacing:32.*k,count:3}).unwrap();d.set_whole_body(row,true);row}else{i}}
 };
 let third=match typ{"Cone"=>FacePick{point:p(8.,12.,0.),normal:[6./37f64.sqrt(),1./37f64.sqrt(),0.]},"Turn"=>FacePick{point:p(10.,12.,0.),..side},_=>side};
 for n in 1..=3 {
 let mut faces=if typ=="Copies"{vec![top,FacePick{point:p(34.,24.,2.),..top},FacePick{point:p(66.,24.,2.),..top}]}else{vec![top,bottom,third]};faces.truncate(n);
 let mut a=Document::from_json(&d.to_json()).unwrap();
 let t=if typ=="NarrowWall"{k*6e-8}else{k};
 if let Some(id)=a.shell_faces(body,t,faces){
 let f=format!("{root}/parts/{typ}-{k}-{n}.solid");
 std::fs::write(&f,a.to_json()).unwrap();println!("{f}\t{id}");}
 }}}
}
