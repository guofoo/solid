use solid_engine::*;
fn outline(w:f64,h:f64,d:f64,t:f64,s:f64,n:usize)->Solid{
 let shape=Outline::Path{start:[0.,0.],segments:vec![Segment::Line{to:[w,0.]},Segment::Line{to:[w,h]},Segment::Arc{through:[w/2.,h+s],to:[0.,h]}]};
 let stock=Solid::Extrude{profile:Profile{outlines:vec![shape]},plane:Plane::Xy,height:d,both:false};
 let open=vec![FacePick{point:[w/4.,h/4.,d],normal:[0.,0.,1.]},FacePick{point:[w/4.,h/4.,0.],normal:[0.,0.,-1.]},FacePick{point:[w,h/4.,d/2.],normal:[1.,0.,0.]}];
 Solid::Shell{solid:Box::new(stock),thickness:t,open:open[..n].to_vec()}
}
#[test]
fn matrix(){
 let more=std::env::var_os("EXTRA").is_some();
 for (w,h,d,t,start) in [(5.,5.,5.,0.5,1e-5),(20.,10.,10.,1.,1e-5),(40.,20.,10.,2.,1e-5),(200.,100.,50.,5.,1e-4)]{
 let bows=if more{vec![1e-6,2e-6,3e-6,4e-6,5e-6,7e-6,9e-6,1.1e-5,1.5e-5,2e-5,3e-5,5e-5,7e-5]}else{vec![start,start*10.,start*100.]};
 for mag in bows{
 for s in [mag,-mag]{
 for n in 1..=3{
   eprintln!("CELL\t{w}\t{s:.2e}\t{n}");
   let mut eng=MeshEngine::new();
   match eng.build_within(&outline(w,h,d,t,s,n),std::time::Duration::from_secs(120)){
   Ok(m)=>eprintln!("ARC\t{w}\t{s:e}\t{n}\t{}\t{:.12}\t{}\t{:?}",if m.exact{"exact"}else{"triangles"},m.volume,m.shown_volume(0.).shown(),m.approximation_reason()),
   Err(e)=>eprintln!("ARC\t{w}\t{s:e}\t{n}\terror\t-\t-\t{}",e.message)
   }
 }}}}}
