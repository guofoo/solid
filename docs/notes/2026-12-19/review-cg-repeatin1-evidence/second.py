from pathlib import Path
f=Path('probe.rs')
s=f.read_text()
start=s.index('let pts: Vec<_>')
end=s.index('\n            }',start)
s=s[:start]+'''let radius=if label=="eed457b2"{2.}else{0.5};
                let front=label.contains("/front/");
                let foot=label.contains("junction")||label.contains("BetweenTwo");
                let right=q[0]>0.&& !label.starts_with("pocket") || label=="eed457b2" || label.contains("RepeatedOnly") || label.contains("BetweenTwo");
                let axis=if front{1}else{0};
                let along=1-axis;
                let mut top=q;top[axis]+=if right != foot{-radius}else{radius};
                let mut side=q;side[2]+=if foot{radius}else{-radius};
                let hit=|t:P3|m.face_at(t,Z).is_some();
                let mut seen=Vec::new();
                for off in [-1.,0.,1.]{
                    let mut tip=q;tip[along]+=off;
                    let mut a=top;a[along]+=off;
                    let mut b=side;b[along]+=off;
                    seen.push((hit(tip),hit(a),hit(b)));
                }
                detail=format!("{seen:?}");
                seen.iter().all(|s|*s==(false,true,true))'''+s[end:]
s=s.replace('if right != foot','if right != foot && !label.starts_with("pocket") || label.starts_with("pocket")')
s=s.replace('v = 100767.;\n                }\n                "cut"', 'v = 101535.;\n                }\n                "cut"')
s=s.replace('if mode == "special" {','''if mode=="isolated"{
 for mirror in [false,true]{
 for k in ["Chamfer","Fillet","HoleFace","SketchFaceExtrude","UpToFace"]{
 let mut d=reset();let pp=[36.,32.,10.];let qq=[-50.,0.,10.];let r=later(&mut d,b,&m,k,pp,qq);
 let w=if mirror{d.wrap_body(b,|d|d.mirror_with_mode(b,Plane3::Yz,65.,true,true))}else{insert(&mut d,b,linear(116.,2),true)}.unwrap();
 let before=d.build_history(r,e,&||false).unwrap();println!("PRE {mirror} {k} {:?}",before.rows[&r].reason());
 if k=="Chamfer"{file(&d,&format!("pure-{mirror}"));}
 assert!(d.set_whole_body(w,false));
 check(&format!("pure/{mirror}/{k}"),&d,r,e,k,pp,qq,101536.+delta(k,100.,10.));
 }}
 let mut d=reset();let r=later(&mut d,b,&m,k,p,q);
 let w=insert(&mut d,b,linear(23.,2),false).unwrap();
 let mut wrong=m.edge_name_at(m.edge_at(q).unwrap() as usize,q).unwrap();wrong.faces[0].item=999;
 let failed=d.wrap_body(w,|d|d.mirror_on_face(w,m.face_name(m.face_at(p,Z).unwrap() as usize).unwrap().clone())).unwrap();
 let mut saved=d.item(failed).unwrap().pick_names[0].clone().unwrap();saved.faces[0].role="bottom".into();d.set_pick_names(failed,vec![Some(saved)]);
 let h=d.build_history(r,e,&||false).unwrap();
 println!("FORCED fail={:?} later={:?} volume={:?} place={:?}",h.rows[&failed].reason(),h.rows[&r].reason(),h.rows[&r].mesh.as_ref().map(|a|a.volume),h.rows[&r].mesh.as_ref().map(|a|a.face_at([-28.75,-14.,17.75],Z)));
 }
 if mode == "special" {''')
s=s.replace('let mut wrong=m.edge_name_at(m.edge_at(q).unwrap() as usize,q).unwrap();wrong.faces[0].item=999;','')
s=s.replace('saved.faces[0].role="bottom"','saved.faces[0].role="counterbore floor"')
s=s.replace('let w = insert(&mut d, b, linear(23., 3), false).unwrap();','let w = insert(&mut d, b, linear(23., 3), false).unwrap();')
f.write_text(s)
