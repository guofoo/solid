from pathlib import Path
import os
D=Path(os.environ['D'])
s=(D/'replay.rs').read_text()
s=s[:s.index('fn add_draft_rect')]+s[s.index('fn add_boss_or_pocket'):s.index('fn frustum_va')]+s[s.index('#[test]\nfn one()'):]
s=s.replace('fn one()', 'fn one_split_corner()').replace('[60.,0.],[20.,8.]','[-5.,35.],[150.,70.]').replace('use std::fs;', '').replace(', Kind, Shape, ShapeKind','')
s=s.replace(' eprintln!("ONE {} {} {}",m.exact,m.volume,m.area);','''
 let mut count=[0,0];
 let mut tv=0.;
 let (s,t)=(1.0_f64.hypot(0.25),0.05);
 let bottom=[70.-(s-0.25)*t,t,40.-t];
 let top=[70.-t,t,40.-(s-1.)*t/0.25];
 for (_, [a,b,c]) in m.face_triangles() {
     let u:[f64;3]=std::array::from_fn(|i| b[i]-a[i]);
     let v:[f64;3]=std::array::from_fn(|i| c[i]-a[i]);
     let n=[0,1,2].map(|i|u[(i+1)%3]*v[(i+2)%3]-v[(i+1)%3]*u[(i+2)%3]);
     tv+=(0..3).map(|i|a[i]*n[i]).sum::<f64>()/6.;
     for p in [a,b,c] {
         for (j,q) in [bottom,top].iter().enumerate() {
             if (0..3).all(|i|(p[i]-q[i]).abs()<1e-6) {count[j]+=1;}
         }
     }
 }
 eprintln!("MIN {} {} {} {tv} {count:?}",m.exact,m.volume,m.area);
 assert!(m.exact);
 assert!(count.iter().all(|x| *x>0),"both ends of the new edge are required");
 assert!((m.volume-2500.657896599).abs()<1e-6);
 assert!((tv-m.volume).abs()<1e-6);
 assert!((m.area-100056.531154391).abs()<1e-6);
''')
(D/'pin.rs').write_text(s)
