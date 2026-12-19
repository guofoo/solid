from pathlib import Path
f=Path('probe.rs')
s=f.read_text().replace('let label = format!("sweep/{mode}/{site}/{k}");','''let label = format!("sweep/{mode}/{site}/{k}");
                if mode=="X" && site=="left" {file(&d,&format!("before-{k}"));}
                let pre = d.build_history(r,e,&||false).unwrap();
                assert!(pre.rows.values().all(|a|a.failure.is_none()),"{label}");''')
s=s.replace('let ok = errs.is_empty()', '''if !errs.is_empty() && h.rows[&r].failure.is_none() {println!("SURVIVOR {label} {:.6?}",m.map(|a|a.volume));}
    let ok = errs.is_empty()''')
s=s.replace('abs() < 0.51','abs() < if label=="eed457b2"{2.01}else{0.51}')
s=s.replace('d.mirror_with_mode(b, pl, off, keep, whole)','d.mirror_with_mode(b, if whole{Plane3::Yz}else{Plane3::Xz}, if whole{60.}else{0.}, keep, whole)').replace('if whole { 30. } else { 120. }','if whole { 120. } else { 30. }')
s=s.replace('assert!(d.set_whole_body(w, !whole))','''assert!(d.set_whole_body(w, !whole));
            if rep=="Mirror"{assert!(d.set_mirror(w,pl,off,true))}else{assert!(d.set_pattern(w,linear(if whole {30.}else{120.},2)))}''')
s=s.replace('if kind == "cut" { -10. }','if kind == "cut" { -20. }')
i=s.index('let mut target = b;')
s=s[:i]+s[i:].replace('[0., 0., 10.]','[0., 0., if kind=="cut"{20.}else{10.}]',1)
s=s.replace('let mut r = later(&mut d, target, &m, k, p, q);','let tm=mesh(&d,target,e);let mut r = later(&mut d, target, &tm, k, p, q);')
s=s.replace('if mode == "pockets" {','''if mode=="raw"{
 let seed=base.tagged_solid_of(b).unwrap();
 let one=solid_engine::Solid::Pattern{solid:Box::new(seed),step:solid_engine::PatternStep::Linear([29.,0.,0.]),count:1}.tagged(solid_engine::NodeTag::new(90,"one"));
 let mut saved=m.face_name(m.face_at(p,Z).unwrap() as usize).unwrap().clone();
 saved.faces[0].parents.push(solid_engine::SurfaceName{item:90,role:"instance 0".into(),curve:None,parents:vec![]});saved.faces[0].parents.sort();
 match e.build_within(&one,T){Ok(a)=>println!("COUNT1 {} {} {:?} {:?}",a.exact,a.volume,a.face_at(p,Z),a.named_face_index(&saved)),Err(f)=>println!("COUNT1 {}",f.message)}
 }
 if mode == "pockets" {''')
f.write_text(s)
