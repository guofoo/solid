from pathlib import Path
f=Path('probe.rs')
s=f.read_text()
a=s.index('if mode=="split"')
s=s[:a]+'''if mode=="wholewin"{
 let mut d=Document::new();let s=d.add_sketch(Plane::Xy);d.try_sketch_add(s,Outline::Rect{center:[0.,0.],size:[32.,20.]}).unwrap();let t=d.extrude(s,10.).unwrap();
 let mm=mesh(&d,t,e);let ch=later(&mut d,t,&mm,k,[0.,0.,10.],[-16.,0.,10.]);
 file(&d,"pre-whole");let a=insert(&mut d,t,linear(42.,3),true).unwrap();println!("WHOLE {a}");check("wholewin",&d,ch,e,k,[0.,0.,10.],[-16.,0.,10.],19197.5);
 let mut d=reset();let ch=later(&mut d,b,&m,k,p,q);let mm=mesh(&d,ch,e);let ext=later(&mut d,ch,&mm,"Plane",p,q);let a=insert(&mut d,b,linear(23.,2),false).unwrap();
 let m2=mesh(&d,ch,e);let nm=m2.face_name(m2.face_at(p,Z).unwrap() as usize).unwrap();
 let plane=d.items().iter().find(|x|matches!(x.kind,Kind::Plane(_))).unwrap();
 assert_eq!(plane.pick_names[0].as_ref().unwrap().faces,nm.faces);
 println!("PLANE {a} {:?}",nm.faces);
 check("indirect-plane",&d,ext,e,"Plane",p,q,12.*PI);
 }
 '''+s[a:]
f.write_text(s)
