use solid_model::{Document,Shape,ShapeKind,Axis,PatternKind,CombineMode,Plane3,ItemId};
use solid_engine::{Outline,Segment,Plane,FacePick};
fn main(){
 let root=std::env::var("REVIEW").unwrap();
 let save=|d:&Document,n:String| std::fs::write(format!("{root}/parts/{n}.solid"),d.to_json()).unwrap();
 for k in [1.,2.,0.01,100.,0.05] {
 let p=|x:f64,y:f64,z:f64|[x*k,y*k,z*k];
 let top=FacePick{point:p(2.,24.,2.),normal:[0.,1.,0.]};
 let bottom=FacePick{point:p(2.,0.,2.),normal:[0.,-1.,0.]};
 let side=FacePick{point:p(10.,11.,2.),normal:[1.,0.,0.]};
 let brick=|d:&mut Document,x,y,z,c|{let i=d.add(ShapeKind::Box);d.set_shape(i,Shape::Box{width:x*k,height:y*k,depth:z*k});d.set_position(i,c);i};
 for typ in ["flat","round","sweep","sweepR","revolve","box","bar","drilled","slot","twin","twinR","30","150"]{
 let mut d=Document::new();
 let round=matches!(typ,"round"|"sweepR"|"revolve"|"bar"|"twinR");
 let section=||if round{Outline::Circle{center:[0.;2],radius:8.*k}}else{Outline::Rect{center:[0.;2],size:[20.*k,12.*k]}};
 let body=match typ{
 "bar"=>{let i=d.add(ShapeKind::Cylinder);d.set_shape(i,Shape::Cylinder{radius:8.*k,height:24.*k});d.set_position(i,p(0.,12.,0.));i},
 "box"|"drilled"|"slot"=>{let i=brick(&mut d,20.,24.,12.,p(0.,12.,0.));match typ{
 "drilled"=>d.hole(i,3.*k,None,FacePick{point:p(0.,24.,0.),..top}).unwrap(),
 "slot"=>{let t=brick(&mut d,3.,30.,3.,p(0.,12.,0.));d.combine(CombineMode::Cut,&[i,t]).unwrap()},_=>i}},
 "sweep"|"sweepR"=>{let s=d.add_sketch(Plane::Xz);d.sketch_add(s,section()).unwrap();let path=d.add_sketch(Plane::Xy);d.sketch_add_path(path,[0.;2],&[Segment::Line{to:[0.,24.*k]}],&[]).unwrap();d.sweep(s,path).unwrap()},
 "revolve"=>{let s=d.add_sketch(Plane::Xy);d.sketch_add(s,Outline::Rect{center:[4.*k,12.*k],size:[8.*k,24.*k]}).unwrap();d.revolve(s,360.).unwrap()},
 _=>{let mut secs=vec![];for y in [0.,12.,24.]{if typ.starts_with("twin")&&y==12.{continue}
 let s=d.add_sketch_placed(Plane::Xz,p(0.,y,0.),[0.;3]).unwrap();
 let outline=if typ=="30"||typ=="150"{let half=if typ=="30"{10.+y*3f64.sqrt()}else{10.+(24.-y)*3f64.sqrt()};Outline::Rect{center:[0.;2],size:[2.*half*k,12.*k]}}else{section()};
 d.sketch_add(s,outline).unwrap();secs.push(s)}
 d.loft(&secs).unwrap()}};
 let write=|d:&Document,s:&str|save(d,format!("{typ}-{k}-{s}"));
 if typ=="30"||typ=="150" {let mut a=Document::from_json(&d.to_json()).unwrap(); let x=if typ=="30"{10.+24.*3f64.sqrt()}else{10.};a.chamfer(body,k,vec![p(x,24.,0.)]).unwrap();write(&a,"angle");continue}
 if k!=0.05 && (k==1.||k==2.||matches!(typ,"box"|"flat"|"bar")){
 for t in [0.1,1.,5.8] {for n in 1..=if round{2}else{3}{
 let mut a=Document::from_json(&d.to_json()).unwrap();let mut faces=vec![top,bottom,side];faces.truncate(n);
 if a.shell_faces(body,k*t,faces).is_some(){write(&a,&format!("shell-{n}-{t}"))}
 }}}
 if !matches!(typ,"flat"|"round"|"sweep"|"sweepR"|"revolve"|"box"|"twin"|"twinR"){continue}
 if k==0.01||k==100.{continue}
 let end=if round{8.}else{6.};
 let edge=|x|p(x,24.,end);
 let pattern=|a:&mut Document,i:ItemId,c,axis|{let row=a.pattern(i,PatternKind::Linear{axis,spacing:32.*k,count:c}).unwrap();a.set_whole_body(row,true);row};
 let circular=|a:&mut Document,i|{let row=a.pattern(i,PatternKind::Circular{axis:Axis::Y,center:p(32.,0.,0.),angle:360.,count:4}).unwrap();a.set_whole_body(row,true);row};
 let fil=|a:&mut Document,i|a.fillet(i,k*1.5,vec![edge(0.)]).unwrap();
 let bore=|a:&mut Document,i|a.hole(i,4.*k,None,FacePick{point:p(0.,24.,0.),..top}).unwrap();
 for op in ["stock","fil","tiny","big","ch","hole","cut","lin","circ","mir","second","filhole","trip","turned","far","lin40","lin3","mirkeep","mirmove","filcirc","pattern2","copy","tool","union","turnedlin","filcut","filunion","chlin"]{
 if k==0.05&&!matches!(op,"stock"|"fil"|"ch"|"big"){continue}
 if matches!(typ,"box"|"sweep"|"sweepR"|"revolve")&&!matches!(op,"stock"|"fil"|"ch"|"filhole"|"filcirc"|"second"){continue}
 let mut a=Document::from_json(&d.to_json()).unwrap();let i=body; match op{
 "stock"=>{},"fil"=>{fil(&mut a,i);},"tiny"|"big"|"ch"=>{let r=match op{"tiny"=>0.02,"big"=>if round{7.5}else{11.5},_=>1.};a.chamfer(i,k*r,vec![edge(0.)]).unwrap();},
 "hole"=>{bore(&mut a,i);},"lin"=>{pattern(&mut a,i,3,Axis::X);},"circ"=>{circular(&mut a,i);},
 "mir"|"mirkeep"|"mirmove"=>{let j=if op=="mir"{i}else{fil(&mut a,i)};a.mirror_with_mode(j,Plane3::Yz,16.*k,op!="mirmove",true).unwrap();},
 "copy"|"pattern2"=>{let j=pattern(&mut a,i,3,Axis::X);if op=="copy"{a.fillet(j,1.5*k,vec![edge(32.)]).unwrap();}else{pattern(&mut a,j,2,Axis::Y);}},
 "cut"|"union"|"filcut"|"filunion"=>{let j=if op.starts_with("fil"){fil(&mut a,i)}else{i};let t=brick(&mut a,4.,30.,4.,p(0.,12.,0.));a.combine(if op.ends_with("cut"){CombineMode::Cut}else{CombineMode::Union},&[j,t]).unwrap();},
 "tool"=>{let j=fil(&mut a,i);let t=brick(&mut a,30.,30.,30.,p(0.,12.,0.));a.combine(CombineMode::Cut,&[t,j]).unwrap();},
 "chlin"=>{let j=a.chamfer(i,k,vec![edge(0.)]).unwrap();pattern(&mut a,j,3,Axis::X);},
 _=>{let j=fil(&mut a,i);match op{
 "second"=>{a.fillet(j,1.5*k,vec![p(0.,0.,-end)]).unwrap();},
 "filhole"|"trip"=>{let b=bore(&mut a,j);if op=="trip"{pattern(&mut a,b,3,Axis::X);}},
 "lin3"|"lin40"=>{pattern(&mut a,j,if op=="lin3"{3}else{40},Axis::X);},
 "filcirc"=>{circular(&mut a,j);},
 _=>{a.set_position(j,[10000.,0.,0.]);if op!="far"{a.set_rotation(j,[0.,37.,0.]);}if op=="turnedlin"{pattern(&mut a,j,3,Axis::X);}}
 }}}
 write(&a,op);
 }
 }}
}
