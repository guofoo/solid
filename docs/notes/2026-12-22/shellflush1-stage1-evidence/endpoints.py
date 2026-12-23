import os
from pathlib import Path
D=Path(os.environ['D'])
p=D/'planes.py'
s=p.read_text().replace(" if kind not in ('bare','cylinder','pocket'):",''' if kind=='pocket':
  for Y in [-l/2-t,l/2+t]:
   seam.extend([(x+(k-s)*t,Y,40-t),(x+t,Y,40-(s+1)*t/k)])
 if kind=='cylinder':
  dy=sqrt((s-k)*t*(l-(s-k)*t))
  seam=[(x+(k-s)*t,Y,40-t) for Y in [-dy,dy]]+[(x-t/s,0,40-t*k/s)]
 if kind not in ('bare','cylinder','pocket'):''')
p.write_text(s)
from planes import cases
with (D/'targets.tsv').open('w') as f:
 for name,(v,a,pts) in cases.items():
  print(name,v,a,pts,sep='\t',file=f)
p=D/'matrix.rs'
s=p.read_text()
s=s.replace(' if std::env::var_os("SMALL").is_some()!=row.starts_with("minimum"){continue;}','')
s=s.replace('let mut ends=std::collections::BTreeSet::new();','''
 let targets=fs::read_to_string(std::path::Path::new(&std::env::var("D").unwrap()).join("targets.tsv")).unwrap();
 let mut line=targets.lines().find(|r|r.split_whitespace().next()==Some(name)).unwrap().split_whitespace().skip(1);
 let [hv,ha]=std::array::from_fn(|_|line.next().unwrap().parse::<f64>().unwrap());
 let goals:Vec<[f64;3]>=line.map(|p|{let mut xyz=p.split(',');std::array::from_fn(|_|xyz.next().unwrap().parse::<f64>().unwrap())}).collect();
 let mut nearest=vec![(f64::INFINITY,[0.;3]);goals.len()];
 ''')
a=s.index(' for [a,b,c] in [a,b,c]')
b=s.index(' let (v,a)=(mesh',a)
s=s[:a]+'''
 for p in [a,b,c]{
  for (target,best) in goals.iter().zip(&mut nearest) {
   let d2=(0..3).map(|i|(p[i]-target[i]).powi(2)).sum::<f64>();
   if d2<best.0 { *best=(d2,p); }
  }
 }
 }
 let ends:Vec<_>=nearest.iter().map(|(_, [a,b,c])|format!("{a:.9},{b:.9},{c:.9}")).collect();
 if matches!(name,"minimum"|"loft0.05"|"loft3.95"|"wedge0.05"|"wedge3.95") {
 let pass=mesh.exact && (mesh.volume-hv).abs()<1e-6 && (mesh.area-ha).abs()<1e-6 && (tv-hv).abs()<1e-6 && (ta-ha).abs()<1e-6 && nearest.iter().all(|x|x.0<1e-12);
 eprintln!("CHECKEND\\t{name}\\t{pass}");
 }
'''+s[b:]
s=s.replace('use solid_model::{CombineMode, Document, ItemId, Kind, Shape, ShapeKind};','use solid_model::{CombineMode, Document, ItemId, Kind};')
(D/'ends.rs').write_text(s)
