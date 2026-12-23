from pathlib import Path
p=Path(__file__).parent
f=p/'probe.rs'
t=f.read_text().replace('let root=PathBuf','let mut seen:Vec<(Solid,f64,String)>=Vec::new();\n let root=PathBuf').replace('record(&format!("{f}#{}",item.id),&d.tagged_solid_of(item.id).unwrap(),d.sketch_miss(item.id),"");','''let s=d.tagged_solid_of(item.id).unwrap();
 let miss=d.sketch_miss(item.id);
 let id=format!("{f}#{}",item.id);
 if let Some((_,_,old))=seen.iter().find(|(x,m,_)|x==&s&&*m==miss){println!("REUSE\\t{id}\\t{old}");}
 else{record(&id,&s,miss,"");seen.push((s,miss,id));}''')
t=t.replace('let mut e=if mode', 'let mut e=if mode')
f.write_text(t)
