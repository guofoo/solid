use solid_engine::MeshEngine;
use solid_model::Document;
use std::{fs,path::PathBuf};
#[test]
fn every_available_visible_fallback(){
    let out=PathBuf::from(std::env::var("REVIEW_OUT").unwrap());
    let which=std::env::var("REVIEW_TREE").unwrap();
    let dest=out.join(format!("{which}-recovered"));
    let inputs=out.join("inputs");
    let names=fs::read_to_string(inputs.join("files")).unwrap();
    for (i,name) in names.lines().collect::<Vec<_>>().into_iter().enumerate().rev() {
        let d=Document::open(&inputs.join(name)).unwrap();
        for item in d.roots().into_iter().filter(|i|i.visible && i.is_body()){
            let id=item.id;
            let file=format!("{i:03}-{id}.txt");
            if dest.join(&file).exists(){continue;}
            let status=fs::read_to_string(out.join(format!("{which}-bodies")).join(&file)).unwrap_or_default();
            let serial=fs::read_to_string(out.join(format!("{which}-results/{i:03}.txt"))).unwrap_or_default();
            if !status.starts_with("VERROR") && !serial.lines().any(|s|s.starts_with(&format!("VERROR {id} "))){continue;}
            let mut engine=MeshEngine::new();
            let h=d.build_history(id,&mut engine,&||false).unwrap();
            let mut omitted=h.omitted.iter().copied().collect::<Vec<_>>();omitted.sort();
            let root=&h.rows[&id];
            let v=match &root.mesh{
                Some(m)=>format!("V {:.17e} {} {:?} omitted {omitted:?}",m.volume,m.exact,m.approximation_reason()),
                None=>format!("NO_BODY {:?} omitted {omitted:?}",root.reason())
            };
            eprintln!("{file} {v}");
            fs::write(dest.join(file),v).unwrap();
        }
    }
}
