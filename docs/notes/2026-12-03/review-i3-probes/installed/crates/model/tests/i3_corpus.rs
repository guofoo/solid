#[path="support/temp_place.rs"] mod temp_place;
use solid_model::Document;
use std::{collections::BTreeSet,fs,path::{Path,PathBuf}};
fn collect(p:&Path,out:&mut Vec<PathBuf>){
 for file in fs::read_dir(p).unwrap().flatten(){let f=file.path();if f.is_dir(){collect(&f,out)}else if f.extension().is_some_and(|x|x=="solid"){out.push(f)}}
}
#[test]
fn all_selections(){
 let place=temp_place::TempPlace::new("delete-roundtrip");let file=place.join("case.solid");
 let mut paths=Vec::new();for root in ["../../docs/notes/2026-12-03","../../demos/fixtures"]{collect(Path::new(root),&mut paths);}
 let mut examples=BTreeSet::new();let mut cases=0;let mut seen=BTreeSet::new();
 for p in paths {let Ok(original)=Document::open(&p)else{continue};let json=original.to_json();if !seen.insert(json.clone()){continue}
 let ids:Vec<_>=original.items().iter().map(|i|i.id).collect();
 for (n,&a) in ids.iter().enumerate(){for b in std::iter::once(&a).chain(ids[n+1..].iter()){
 let selected=if a==*b{vec![a]}else{vec![a,*b]};let mut d=Document::from_json(&json).unwrap();let name=d.item(a).unwrap().name.clone();let q=d.delete_plan(&selected,&Default::default()).unwrap();
 let got=if q.asks(){d.delete_planned(&q).map(|s|s.1)}else{d.delete_unasked(&selected,&Default::default()).map(|s|s.1)};
 cases+=1;let expected:BTreeSet<_>=q.rows.iter().copied().collect();let gone:BTreeSet<_>=ids.iter().copied().filter(|&id|d.item(id).is_none()).collect();
 let extra:Vec<_>=gone.difference(&expected).collect();let kept:Vec<_>=expected.difference(&gone).collect();
 if (got.is_err()||!extra.is_empty()||!kept.is_empty())&&examples.insert(format!("{} {:?} {} {} {}",name.split(' ').next().unwrap(),d.item(*b).map(|i|i.name.split(' ').next().unwrap()),got.is_err(),extra.len(),kept.len())){
 println!("DIFF {p:?} ids={selected:?} asked={} q={} got={got:?} extra={extra:?} kept={kept:?}",q.asks(),q.question());}
 for row in d.items(){let missing:Vec<_>=d.references_of(row.id).into_iter().filter(|(_,id)|gone.contains(id)).collect();if !missing.is_empty()&&examples.insert(format!("lost {:?} {} {}",missing[0].0,row.name,name)){println!("DANGLING {p:?} ids={selected:?} row={} q={} got={got:?} missing={missing:?}",row.name,q.question());}}
 if a==*b {let survivors=d.items().iter().map(|i|i.name.as_str()).collect::<Vec<_>>();println!("SINGLE {p:?} {name} bar={} {} got={got:?} survivors={survivors:?}",q.asks(),q.question());}
 if got.is_ok(){assert!(d.undo()); d.save(&file).unwrap();assert_eq!(std::fs::read(&file).unwrap(),json.as_bytes());}
 }}
 }println!("TOTAL {cases} individual or paired selections over {} distinct documents",seen.len());
}
