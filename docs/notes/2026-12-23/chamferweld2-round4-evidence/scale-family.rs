use makepad_csg_brep_model::engine::Engine;
use makepad_csg_cad::{Shape,Sketch,Seg};
use makepad_csg_graph::edges::{EdgeFilter,EdgeSel};
use makepad_csg_graph::{BoolMode,BrepOp,BrepStep,Plane};
use std::io::Write;
#[test]
fn family(){
 let dir=std::path::PathBuf::from(std::env::var("W").unwrap());
 let rows=std::fs::read_to_string(dir.join("all-weld.tsv")).unwrap();
 let mut out=std::fs::File::create(dir.join("scales.tsv")).unwrap();
 writeln!(out,"stock\tskin\tscale\tref\tV_hand\tV\tV_err\tV_limit\tA_hand\tA\tA_err\tA_limit\tC_hand\tC\tC_err\tC_limit\theld").unwrap();
 let mut misses=vec![];
 for kind in ["Upright","V","Square","Trap","Slant","ArcDip","Bore","Rim"]{
 for skin in [false,true]{
 let curved=matches!(kind,"ArcDip"|"Bore"|"Rim");
 if skin&&curved{continue;}
 let name=if curved{kind.to_string()}else{format!("Xy {kind} {skin}")};
 let which=format!("{name} 0 0 0 0 single built");
 let r:Vec<_>=rows.lines().take(9000).find(|l|l.starts_with(&which)).unwrap().split('\t').collect();
 let val=|i:usize|r[i].parse::<f64>().unwrap();
 let hv=8.*val(2);let ha=4.*val(5);
 let hc:Vec<f64>=r[8].trim_matches(&['[',']'][..]).split(", ").map(|x|2.*x.parse::<f64>().unwrap()).collect();
 let h=if kind=="Upright"{200.}else{20.};
 let s=if kind=="Upright"{1.49999}else if curved{1.99999}else{1.999955};
 let mut steps=vec![];
 let points=match kind{
 "Upright"=>vec![[0.,0.],[20.,0.],[20.,1.5],[16.,10.],[0.,10.]],
 "V"=>vec![[0.,0.],[30.,0.],[30.,6.],[15.,2.],[0.,6.]],
 "Square"=>vec![[0.,0.],[30.,0.],[30.,6.],[18.,6.],[18.,2.],[12.,2.],[12.,6.],[0.,6.]],
 "Trap"=>vec![[0.,0.],[30.,0.],[30.,6.],[20.,6.],[17.,2.],[13.,2.],[10.,6.],[0.,6.]],
 "Slant"=>vec![[0.,0.],[30.,0.],[30.,6.],[2./15_f64.to_radians().tan(),2.]],
 _=>vec![[0.,0.],[30.,0.],[30.,10.],[0.,10.]],
 };
 let mut shapes=match kind{
 "ArcDip"=>vec![Shape::Path{start:[0.,0.],segs:vec![Seg::Line([30.,0.]),Seg::Line([30.,6.]),Seg::ArcThrough{through:[15.,2.],to:[0.,6.]},Seg::Line([0.,0.])]}],
 "Rim"=>vec![Shape::Circle{center:[0.,0.],r:10.}],
 _=>vec![Shape::Polygon{points,fillet:0.}],
 };
 if skin{shapes.push(Shape::Circle{center:[if kind=="Slant"{26.}else{4.},3.5],r:0.5});}
 if kind=="Bore"{shapes.push(Shape::Circle{center:[15.,4.],r:2.});}
 let rim=kind=="Rim";
 steps.push(BrepStep{key:[1;32],op:BrepOp::Extrude{sketch:Sketch::new(shapes),plane:if rim{Plane::Xz}else{Plane::Xy},height:h,both:rim},inputs:vec![]});
 if rim{
 steps.push(BrepStep{key:[2;32],op:BrepOp::Extrude{sketch:Sketch::new(vec![Shape::Circle{center:[0.,4.],r:4.}]),plane:Plane::Yz,height:30.,both:true},inputs:vec![]});
 steps.push(BrepStep{key:[3;32],op:BrepOp::Boolean{mode:BoolMode::Difference},inputs:vec![[1;32],[2;32]]});
 }
 let p=if rim{[0.,10.,10.]}else if kind=="Upright"{[20.,0.,100.]}else{[15.,0.,0.]};
 steps.push(BrepStep{key:[4;32],op:BrepOp::Chamfer{size:s,edges:EdgeSel{any:vec![EdgeFilter{near:Some(p),..Default::default()}],named:vec![]}},inputs:vec![if rim{[3;32]}else{[1;32]}]});
 let engine=Engine::default();
 for uniform in [true,false]{
 let mut graph=steps.clone();
 graph.push(BrepStep{key:[if uniform{5}else{6};32],op:BrepOp::Place{at:[0.;3],rotate:[0.;3],scale:if uniform{[2.;3]}else{[2.,1.,1.]}},inputs:vec![[4;32]]});
 let result=engine.display_properties(graph,&||false);
 if !uniform{assert!(result.is_err());writeln!(out,"{kind}\t{skin}\t2x1x1\trefused").unwrap();continue;}
 let props=result.unwrap();let weld=props.chamfer_weld;
 let va=props.volume;
 let aa=props.faces.iter().map(|x|x.size).sum::<f64>();
 let ca=props.centre;
 let dv=(hv-va).abs();let da=(ha-aa).abs();let dc=(0..3).map(|i|(ca[i]-hc[i]).abs()).fold(0.,f64::max);
 let label=match weld.local {Some(p) if p.needs_skin=>"skin",Some(_)=>"planes",_=>"no contact"};
 let (lo,hi)=props.bounds;let diag=(0..3).map(|i|(hi[i]-lo[i]).powi(2)).sum::<f64>().sqrt();
 // Use the final frame comparison as in exact.rs. Exclude fitted and
 // position terms on a welded shape, so this is a stricter check.
 // No blend displacement: compare to scaled model tolerance only.
 let (ev,ea,ec)=if let Some(p)=weld.local{
 let skin=if p.needs_skin{weld.volume.max(weld.distance*aa)}else{0.};
 let ev=(p.volume-va).abs()+p.volume_rounding+skin;
 let ea=(p.area-aa).abs().max(p.face_bound)+p.area_rounding+aa*1e-9+if p.needs_skin{weld.area}else{0.};
 let ec=(0..3).map(|i|ca[i]-p.moment[i]/p.volume).fold(0.,f64::hypot)+2.*diag*(p.volume_rounding/p.volume+skin/va);
 (ev,ea,ec)
 }else{(8.*val(4),4.*val(7),2.*val(10))};
 let ok=dv<=ev&&da<=ea&&dc<=ec;
 writeln!(out,"{kind}\t{skin}\t2\t{label}\t{hv}\t{va}\t{dv}\t{}\t{ha}\t{aa}\t{da}\t{}\t{hc:?}\t{ca:?}\t{dc}\t{}\t{ok}",ev,ea,ec).unwrap();
 if !ok{misses.push(name.clone());}
 }
 }}
 assert!(misses.is_empty(),"{misses:?}");
}
