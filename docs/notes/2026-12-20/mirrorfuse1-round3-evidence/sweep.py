from pathlib import Path
import os
E,S=[Path(os.environ[k]) for k in ['E','S']]
c=(E/'probe-src/main.rs').read_text()
s=(S/'both.rs').read_text().split('fn landing')[1].split('fn emit')[0]
s='fn landing'+s
s=s.replace(' if kind=="offset"', ''' if kind=="edges"{
 let hp=HolePlacement::new(&m,solid_engine::placement_matrix([0.;3],[0.;3]),hit,Some(&n)).unwrap();
 let a=if at[1]>20.{-45.}else{0.};
 let edges=[[5.,0.,0.],[0.,5.,0.]].map(|q|{let v=turn_z(q,a);let p=std::array::from_fn(|j|at[j]+v[j]);hp.edge_at(m.edge_at(p).unwrap() as usize,p).unwrap()});
 let (p,q)=hp.from_edges(&edges).unwrap();d.set_hole_pick(id,p);d.set_pick_names(id,q);return id;
 }
 if kind=="offset"''')
s+=c[c.index('#[derive(Clone, Copy, Debug)]\nenum RowKind'):c.index('fn make_stocks')]
s+=c[c.index('fn turn_z'):c.index('fn run_side_linear_nested')]
s+='''
fn states(label:&str,kind:&str,mut d:Document,r:u64,h:u64,from:P3,to:P3,edit:&dyn Fn(&mut Document)->bool){
 let made=d.to_json();
 let emit=|state:&str,d:&Document,p:P3|{
 let base=if kind=="Plane"||kind=="Sketch"{None}else{Some(r)};
 let a=measure_doc(d,base,h);
 println!("{label}\\tcopy\\t{kind}\\t{state}\\t{p:?}\\t{a}");
 };
 assert!(edit(&mut d));emit("edit",&d,to);
 let re=Document::from_json(&d.to_json()).unwrap();assert_eq!(d.to_json(),re.to_json());emit("reopen",&re,to);
 assert!(d.undo());assert_eq!(d.to_json(),made);emit("undo",&d,from);
 assert!(d.redo());emit("redo",&d,to);
}
fn main(){
 let check_case=|label:&str, seed:&Document,r:u64,from:P3,to:P3,normal:P3,edit:&dyn Fn(&mut Document)->bool|{
 let m=mesh_ok(seed,r);
 for k in ["anchor","centre","offset","edges","Sketch","Plane","Extrude","Cut","UpToFace"]{
 let mut d=Document::from_json(&seed.to_json()).unwrap();
 let h=if k=="UpToFace"{
 let name=m.face_name(m.face_at(from,UP).unwrap() as usize).unwrap().clone();
 let s=d.add_sketch_placed(Plane::Xy,[0.,0.,10.],[0.;3]).unwrap();
 d.try_sketch_add(s,Outline::Rect{center:[30.,35.],size:[1.,1.]}).unwrap();
 let id=d.extrude_on_body(CombineMode::Union,r,s,2.).unwrap().0;
 d.set_extrusion_end(id,ExtrusionEnd::UpToFace,Some(name)).unwrap(); id
 }else if let Some(row)=ROWS.iter().find(|v|format!("{v:?}")==k){
 row.make_on(&mut d,r,&m,from,normal)
 }else{landing(&mut d,r,from,k)};
 let adjust=|mut p:P3,edited:bool|{
 if k=="UpToFace"{return [30.,35.,15.]}
 p[2]+=match k{"Sketch"|"Extrude"=>1.,"Plane"=>4.,_=>-1.};
 if k=="offset"{
 let v=if label.starts_with("circ"){turn_z([1.,0.,0.],if edited{80.}else{90.})}
 else if label.contains("of_circ"){turn_z([1.,0.,0.],if edited{-22.5}else{-45.})}
 else if label.contains("mirror"){[-1.,0.,0.]}else{[1.,0.,0.]};
 for j in 0..2{p[j]+=v[j];}
 }
 p};
 states(label,k,d,r,h,adjust(from,false),adjust(to,true),edit);
 }
 };
'''
s+=c[c.index('    // 1. Linear 1D:'):c.index('    fs::write(out_path, lines.join',c.index('fn run_side_linear_nested'))]
s+='''
 for off in [-15.,-17.]{
 let (mut d,b,_)=plate_with_boss(false);
 let r=d.mirror_with_mode(b,Plane3::Yz,off,false,false).unwrap();
 let p=[20.+2.*off,-15.,20.];
 check_case(&format!("mirror{off}"),&d,r,p,p,UP,&|d|d.set_mirror(r,Plane3::Yz,off,true));
 }
 for picked in [false,true]{
 let (mut d,b,_)=plate_with_boss(true);
 let pat=|angle|if picked{PatternKind::CircularPick{angle,count:4}}else{PatternKind::Circular{axis:Axis::Z,center:[0.;3],angle,count:4}};
 let r=if picked{let m=mesh_ok(&d,b);let f=m.face_at([5.,0.,15.],[1.,0.,0.]).unwrap();d.pattern_about_pick(b,90.,4,m.face_name(f as usize).unwrap().clone()).unwrap()}else{d.pattern(b,pat(90.)).unwrap()};
 if d.item(r).unwrap().kind.whole_body()==Some(true){d.set_whole_body(r,false);}
 check_case(&format!("circ{picked}"),&d,r,[15.,-20.,20.],turn_z([-20.,-15.,20.],80.),UP,&|d|d.set_pattern(r,pat(80.)));
 }
 for spacing in [10.,8.]{for (n,i) in [(2,1),(3,1),(3,2)]{for upper in [false,true]{
 let(mut d,b)=cyl();let pat=|spacing|PatternKind::Linear{axis:Axis::Z,count:n,spacing};
 let r=d.pattern(b,pat(20.)).unwrap();let z=if upper{7.}else{5.};
 let h=radial(&mut d,r,20.*i as f64+z,upper,if upper{3.}else{5.});
 states(&format!("axial{n}-{i}-{spacing}"),if upper{"upper"}else{"lower"},d,r,h,[0.,0.,20.*i as f64+z],[0.,0.,spacing*i as f64+z],&|d|d.set_pattern(r,pat(spacing)));
 }}}
 for off in [10.,8.]{for upper in [false,true]{
 let(mut d,b)=cyl();let r=d.mirror_with_mode(b,Plane3::Xy,off,false,true).unwrap();
 let h=radial(&mut d,r,2.*off-5.,upper,3.);
 let p=[0.,0.,2.*off-if upper{7.}else{3.}];
 states(&format!("zmirror{off}"),if upper{"upper"}else{"lower"},d,r,h,p,p,&|d|d.set_mirror(r,Plane3::Xy,off,true));
 }}
}
'''
(S/'sweep.rs').write_text(s)
