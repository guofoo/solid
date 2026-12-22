use solid_engine::*;
use solid_model::Document;
fn case(name:&str,x:f64,y:f64){
 let key=format!("{name}_{x}_{y}");eprintln!("BEGIN {key}");
 let mut d=Document::new(); let sk=d.add_sketch(Plane::Xy);
 let (outline,h,point,normal,t)=match name{
 "box4"|"box8"|"limit"=>(Outline::Rect{center:[x,y],size:[128.,96.]},64.,[x,y,64.],[0.,0.,1.],if name=="box4"{4.}else{8.}),
 "fil"=>(Outline::Rect{center:[x,y],size:[96.,128.]},64.,[x+48.,y,32.],[1.,0.,0.],8.),
 "turn"|"turnM"|"ring"=>(Outline::Path{start:[x,y],segments:[[x+10.,y],[x+10.,y+24.],[x,y+24.]].into_iter().map(|to|Segment::Line{to}).collect()},0.,[x+2.,y+24.,0.],[0.,1.,0.],2.),
 _=>(Outline::Circle{center:[x,y],radius:12.},20.,[x,y,0.],[0.,0.,-1.],2.)};
 let open=FacePick{point,normal};
 let s=if name.ends_with("M")||name=="ring"{
 if d.sketch_add(sk,outline).is_none(){eprintln!("REJECT\t{key}\tsketch");return;}
 let Some(mut id)=(if h==0.{d.revolve(sk,360.)}else{d.extrude(sk,h)})else{eprintln!("REJECT\t{key}\tstock");return;};
 if h>0.{id=d.chamfer(id,1.5,vec![[x+12.,y,20.]]).unwrap();}
 let root=d.shell(id,t,Some(open)).unwrap();d.tagged_solid_of(root).unwrap()
 }else{
 let profile=Profile{outlines:vec![outline]};let plane=Plane::Xy;
 let mut a=if h==0.{Solid::Revolve{profile,plane,angle:360.}}else{Solid::Extrude{profile,plane,height:h,both:false}};
 if h==20.{a=Solid::Chamfer{solid:Box::new(a),size:1.5,edges:vec![[x+12.,y,20.]]};}
 if name=="fil"{a=Solid::Fillet{solid:Box::new(a),radius:16.,edges:vec![[x,y-64.,64.]]};}
 Solid::Shell{solid:Box::new(a),thickness:t,open:vec![open]}};
 match MeshEngine::new().build_within(&s,std::time::Duration::from_secs(120)){
 Ok(m)=>{let b=m.shown_volume(0.);let a=m.shown_area(0.);eprintln!("VALUES\t{key}\t{}\t{}\t{}\t{}",b.value,b.error,a.value,a.error);
 eprintln!("ROW\t{key}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{:?}",m.exact,m.volume,m.area,m.centre,b.error,a.error,shown_step(b.error),shown_step(a.error),b.readable(None),a.readable(None),m.approximation_reason());}
 Err(e)=>eprintln!("REJECT\t{key}\t{}",e.message)}
}
#[test]fn generators(){
 for p in [1e5,1e6,1e7,5e7]{case("post",p,0.);case("post",0.,p);case("turn",0.,p);}
 for p in [-5e7,5e7]{case("fil",0.,p);case("fil",-5e7,p);}

// MOVES
case("postM",250000.,0.);
case("postM",0.,200000.);
case("postM",0.,225000.);
case("postM",0.,262144.);
case("postM",0.,262160.);
case("postM",0.,500000.);
case("postM",130000.,130000.);
}
