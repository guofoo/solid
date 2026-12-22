mod rib;
use solid_engine::*;
use solid_model::{Document, Shape, ShapeKind,ItemId};
mod chev;
fn run(name:&str,s:&Solid,h:(f64,f64),routes:&str){
 for (i,mut e) in [MeshEngine::new(),MeshEngine::for_command(),MeshEngine::mesh_only()].into_iter().enumerate(){
 if !routes.contains(&i.to_string()){continue}
 let tag=format!("{name}\t{i}\t{}\t{}",h.0,h.1);
 solid_engine::trial9();
 let mut m=e.build(s);
 if i==0&&m.as_ref().map(|m|m.exact_given_up().is_some()).unwrap_or_else(|b|b.gave_up_for_time()){m=e.build_within(s,std::time::Duration::from_secs(std::fs::read_to_string("tools/gate/hang-seconds").unwrap().trim().parse().unwrap()));}
 let via=solid_engine::trial9();
 match m{
 Err(b)=>println!("{tag}\t{via}\tfail\t{}",b.message),
 Ok(m)=>{let v=m.shown_volume(0.);let a=m.shown_area(0.);
 println!("{tag}\t{via}\t{}\t-\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{}",if m.exact{"exact"}else{"tri"},v.value,a.value,v.shown(),a.shown(),shown_step(v.error),shown_step(a.error),m.shown_centre(0.).0,m.shown_size(0.).map(|m|m.shown()),cover(s,&m));}
 }
 }
}
mod stocks; mod hand;mod docs;mod cover;use cover::cover;mod cr;
fn main(){
let arg=std::env::args().nth(1).unwrap();
match arg.as_str(){
"rib"=>return rib::probe(),
"cr"=>return cr::sweep(),
"wrap"=>return wrappers(),
"later"=>return later(),
"flat"|"draft"=>return flat(&arg),
_=>()
}

 for deg in (20..=170).step_by(10).chain([1,2]){
 let angles=match deg{1=>vec![40,110],2=>vec![120,60],_=>vec![deg]};
 for scale in [1.,100.,10000.] {for wall in [0.5,2.,4.,0.] {for n in [1,2] {
 let (s,h,t)=chev::chevron(&angles,scale,wall,n);
 run(&format!("chev:{angles:?}:{scale}:{wall}:{n}:{t}"),&s,h,"012")
 }}}
 }
}

fn wrappers(){
 for wrap in ["tag","placed","pattern","mirror","chamfer","shell","boolean"]{
 for kind in ["box","straight","draft"]{
 for t in [0.5,1.,2.,5.]{
 for n in [1,2]{
 let (s,h)=docs::wrapped(kind,wrap,t,n);
 run(&format!("wrap:{wrap}:{kind}:{t}:{n}"),&s,h,"012");
 }}}}
 let Solid::Shell{solid,open,thickness}=stocks::make("four",1.,1.,1,1.)else{unreachable!()};
 let mut d=Document::new(); let b=docs::stock(&mut d,*solid).unwrap();let m=d.mirror(b,Plane3::Yz,0.,false).unwrap();
 let sh=d.shell_faces(m,thickness,open).unwrap();
 run("mirror4",&d.tagged_solid_of(sh).unwrap(),hand::figures("four",1.,1.,1.,1),"012");
}
fn flat(arg:&str){
 let mut id=0;
 for k in ["one","adj","opp","three","four","vert","lip","cut","six","eight","draft","L","T","edge","top","oct","wedge","lipR"]{
 for scale in [1.,0.1,10.]{
 for t in [0.5,1.,2.,5.]{
 for r in [0.2,0.4,0.5,0.55,0.58,0.59,0.6,0.7,0.8,1.,1.2,1.5,2.,3.]{
 for n in [1,2]{
 let name=format!("{arg}:{id}:{k}:{scale}:{t}:{r}:{n}");id+=1;
 if (arg=="draft")!=(k=="draft")||matches!(k,"edge"|"top"|"oct"|"wedge")&&scale!=1.||k=="lipR"&&!(scale==10.&&t==0.5&&r==1.5&&n==1){continue}
 let c=t*r;
 let Some(s)=docs::document(stocks::make(k,t,c,n,scale))else{println!("{name}\t-\t0\t0\t-\tinvalid\tdocument");continue};
 let h=if k=="lipR"{(878842.454934895,3516568.486406347)}else{hand::figures(match k{"top"=>"four","oct"=>"eight",_=>k},scale,t,c,n)};
 run(&name,&s,h,"012");
 }}}}}
}
fn later(){
 let dir=format!("{}/notes/review-cr-later30",std::env::var("P").unwrap());
 for l in std::fs::read_to_string(format!("{dir}/manifest.tsv")).unwrap().lines(){
 let f:Vec<_>=l.split_whitespace().collect();
 let json=std::fs::read_to_string(format!("{dir}/{}.solid.unchecked",f[0])).unwrap();
 let d=Document::from_json(&json).unwrap();
 assert_eq!(d.save_snapshot().into_document().to_json(),json);
 for j in [1,2]{run(&format!("later:{}:{j}",f[0]),&d.tagged_solid_of(f[j].parse().unwrap()).unwrap(),(0.,0.),"012")}
 }
}
