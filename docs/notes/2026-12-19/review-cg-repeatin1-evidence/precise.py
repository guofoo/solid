from pathlib import Path
f=Path('probe.rs')
s=f.read_text()
a=s.index('let hit=|t:P3|')
b=s.index('\n            }',a)
s=s[:a]+'''let mut distances=Vec::new();
                for off in [-1.,0.,1.]{
                    let mut tip=q;tip[along]+=off;
                    let mut best=f64::INFINITY;
                    for (_,tri) in m.face_triangles(){
                        let mut cross=vec![];
                        for j in 0..3{
                            let (a,b)=(tri[j],tri[(j+1)%3]);let y=tip[along];
                            if (a[along]<=y && b[along]>y)||(a[along]>y && b[along]<=y){
                                let t=(y-a[along])/(b[along]-a[along]);
                                cross.push([axis,2].map(|i|a[i]+t*(b[i]-a[i])-tip[i]));
                            }
                        }
                        if let [a,b]=cross.as_slice(){
                            let (dx,dy)=(b[0]-a[0],b[1]-a[1]);
                            let t=(-(a[0]*dx+a[1]*dy)/(dx*dx+dy*dy).max(1e-25)).clamp(0.,1.);
                            best=best.min((a[0]+dx*t).hypot(a[1]+dy*t));
                        }
                    }
                    distances.push(best);
                }
                let target=radius*if k=="Chamfer"{1./2f64.sqrt()}else{2f64.sqrt()-1.};
                detail=format!("{distances:.6?}");
                distances.iter().all(|x|(x-target).abs()<0.052)'''+s[b:]
s=s.replace('if mode=="isolated"{','''if mode=="negative"{
 for (i,j) in [(12.,8.),(12.,22.),(23.,8.),(23.,22.)] {
  let mut d=reset();let r=later(&mut d,b,&m,"HoleFace",p,q);
  let a=insert(&mut d,b,linear(i,2),false).unwrap();
  let y=K::Linear{axis:Axis::Y,spacing:j,count:2};let w=insert(&mut d,a,y,false).unwrap();
  let mm=mesh(&d,w,e);
  for which in [a,w]{
    let mut n=d.item(r).unwrap().pick_names[0].clone().unwrap();
    let f=&mut n.faces[0];let z=f.parents.iter_mut().find(|t|t.item==which).unwrap();
    z.role="instance 1".into();f.parents.sort();
    let loc=mm.named_face_index(&n).ok();
    let expect=if which==a{if i==12.{None}else{mm.face_at([p[0]+i,p[1],p[2]],Z)}}else{if j==8.{None}else{mm.face_at([p[0],p[1]+j,p[2]],Z)}};
    println!("NEG {i} {j} {which} {loc:?} {expect:?}");
  }
 }
 let mut d=reset();let r=later(&mut d,b,&m,k,p,q);
 let t=d.to_json();let refused=d.wrap_body(b,|d|{let _=d.pattern(b,linear(21.,2))?;None});
 assert!(refused.is_none()&&d.to_json()==t);println!("STAGED refused unchanged");
 let no=d.wrap_body(b,|d|d.pattern(b,linear(25.,201)));assert!(no.is_none()&&d.to_json()==t);
 let a=insert(&mut d,b,linear(23.,2),false).unwrap();d.set_suppressed(a,true);
 check("off",&d,r,e,k,p,q,100767.);
 }
 if mode=="isolated"{''')
f.write_text(s)
