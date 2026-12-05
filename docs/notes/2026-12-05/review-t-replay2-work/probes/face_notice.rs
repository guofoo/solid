include!("replay_edges_helpers.inc");
use solid_engine::{Engine,MeshEngine};
#[test]fn face_notice(){
 let mut d=Document::open(&out().join("replace-80-before.solid")).unwrap();let s=2;
 l(&mut d,s,[-8.,17.],[0.,10.]);let circle=circ(&mut d,s,[0.,0.],10.);
 let top=l(&mut d,s,[0.,10.],[12.,10.]);let p=cv(&d,s,top).ends().unwrap().0;
 d.sketch_constrain_many(s,&[PointOn(p,circle),TangentAt(top,circle,p)]).unwrap();
 let victim=l(&mut d,s,[0.,10.],[3.,14.]);save(&mut d,"face-joint-before");let mesh=MeshEngine::new().build(&d.sketch_plane_query(s).unwrap()).unwrap();let pose=mesh.sketch_geometry.as_ref().unwrap();
 let result=d.edit_on_part(s,Some(pose),|doc|doc.sketch_trim(s,victim,[1.5,12.]));
 eprintln!("FACE receipt={result:?} published={:?} {}",d.take_name_notes(),state(&d,s));save(&mut d,"face-joint-after");}
