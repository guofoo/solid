import os
p=os.environ['D']+'/probe.rs'
s=open(p).read().replace('for (i,t) in m.indices.chunks_exact(3).enumerate(){','for (face,t) in m.face_triangles(){').replace('m.face_of[i]','face').replace('for &j in t{for x in m.positions[j as usize]','for j in t{for x in j')
s=s.replace(' _=>panic!()', ''' "join"|"rib"|"slot"=>{
 let (x,z)=if case=="slot"{(-1.,1.)}else{(12.,0.5)};
 let tool=box_at(&mut d,x,1.,z,18.-x,4.,22.);
 let cut=d.combine(CombineMode::Cut,&[base,tool]).unwrap();
 match case{
 "join"=>{let floor=box_at(&mut d,11.,0.75,0.25,8.,4.5,0.75);d.combine(CombineMode::Union,&[cut,floor]).unwrap()},
 "rib"=>{let sketch=d.add_sketch(Plane::Yz); d.set_position(sketch,[15.,0.,0.]);
 d.sketch_add_path(sketch,[-1.,1.],&[solid_engine::Segment::Line{to:[-1.,5.]}],&[]).unwrap();
 d.commit_built_section(d.revision(),&Kind::Rib{source:cut,sketch,thickness:6.,flipped:false}).unwrap()},
 _=>cut
 }},
 "shell"=>d.shell(base,1.,None).unwrap(),
 "front"=>d.hole(base,2.,None,FacePick{point:[15.,0.,3.],normal:[0.,-1.,0.]}).unwrap(),
 "axial"=>d.hole(base,2.*2f64.sqrt(),None,FacePick{point:[0.,2.,2.],normal:[-1.,0.,0.]}).unwrap(),
 name=>{
 let mut spec=solid_model::HoleSpec::default();
 let shaft=matches!(name,"Simple"|"Tapped");
 let (diam,depth,at)=if shaft{(2.,19.,FacePick{point:[15.,2.,20.],normal:[0.,0.,1.]})}else{
 spec.shape=match name{
 "Countersink"=>solid_model::HoleShape::Countersink{diameter:2.*2f64.sqrt(),angle:90.},
 "Counterbore"=>solid_model::HoleShape::Counterbore{diameter:2.*2f64.sqrt(),depth:2.},
 _=>panic!()};
 (1.,8.,FacePick{point:[0.,2.,2.],normal:[-1.,0.,0.]})};
 spec.tapped=name=="Tapped";
 let h=d.hole(base,diam,Some(depth),at).unwrap();
 d.set_hole_spec(h,spec,diam,Some(depth));h
 }''')
s=s.replace('let ix=src.edge_at', '''if g_diag(){eprintln!("{case} input {} V={} A={} C={:?}",src.exact,src.volume,src.area,src.centre);}
 let ix=src.edge_at''')
s=s.replace('fn main(){','''fn g_diag()->bool{std::env::var("DIAG").is_ok()}
fn tracked(){
 println!("file\\tid\\ttype\\troute\\trawV\\tV\\tdV\\tstepV\\twriteV\\treason\\tcpu_us");
 for file in include_str!("parts.txt").lines(){
 let d=match Document::open(std::path::Path::new(file)){Ok(x)=>x,Err(e)=>{eprintln!("{file} open: {e}"); continue}};
 let cham=d.items().iter().any(|i|matches!(i.kind,Kind::Chamfer{..}));
 let fil=d.items().iter().any(|i|matches!(i.kind,Kind::Fillet{..}));
 if !cham&&!fil{continue}
 for item in d.roots().into_iter().filter(|i|i.is_body()){
 let solid=d.tagged_solid_of(item.id).unwrap();
 let (res,t)=exact_cost(||MeshEngine::new().build_within(&solid,Duration::from_secs(120)));
 print!("{file}\\t{}\\t{}\\t",item.id,if cham&&fil{"both"}else if cham{"C"}else{"F"});
 match res{
 Ok(m)=>println!("{}\\t{}\\t{}\\t{}\\t{}",if m.exact{"exact"}else{"about"},m.volume,measure(&m,d.sketch_miss(item.id)).split('\\t').take(4).collect::<Vec<_>>().join("\\t"),m.approximation_reason().unwrap_or("-").replace(['\\n','\\t']," "),t.cpu.as_micros()),
 Err(e)=>println!("refused\\t-\\t-\\t-\\t-\\t-\\t{}\\t{}",e.to_string().replace(['\\n','\\t']," "),t.cpu.as_micros())
 }
 }
 }
}
fn main(){
 let mode=std::env::args().nth(1).unwrap();
 if mode=="tracked"||mode=="bench"{return tracked()}
''')
s=s.replace(' for g in [-0.1',''' if mode=="class"||mode=="front"{
 let mut cases=vec!["pocket","axial","slot","shell","join","rib"];
 cases.extend(solid_model::HoleKind::ALL.map(|k|k.label()));
 if mode=="front"{cases=vec!["front"];}
 for case in cases{for round in [false,true]{
 let reach=if round&&case!="front"{2.+2f64.sqrt()}else{2.};
 for &g in if mode=="front"{&[-0.00001,0.,0.00001,0.001,0.1,1.][..]}else{&[0.,0.001,0.1,1.][..]}{
 eprintln!("{case} {round} {g}");
 one(case,round,g,reach+g,false);
 }
 }} return
 }
 for g in [-0.1''')
open(p,'w').write(s)
