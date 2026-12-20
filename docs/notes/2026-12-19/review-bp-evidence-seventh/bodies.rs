use solid_engine::MeshEngine;
use solid_model::Document;
use std::fs;

#[test]
fn compare_opened_parts() {
    for path in fs::read_to_string(std::env::var("VOLUME_LIST").unwrap()).unwrap().lines() {
        let d = match Document::from_json(&fs::read_to_string(path).unwrap()){Ok(d)=>d,Err(e)=>{println!("VOLUME {path} REFUSED {e}");continue}};
        let mut results = vec![];
        for root in d.items().iter().filter(|i| i.is_body() && d.parent_of(i.id).is_none()) {
            let h = d.build_history(root.id, &mut MeshEngine::new(), &|| false).unwrap();
            let mut rows: Vec<_> = h.rows.iter().map(|(i, v)| (*i, v.failure.is_some(),v.waiting_for,
                v.mesh.as_ref().map(|m| (m.exact, format!("{:.7}",m.volume))))).collect();
            rows.sort();
            results.push((root.id, rows));
        }
        let mut picks=vec![]; for i in d.items(){ for (slot,n) in i.pick_names.iter().enumerate(){ picks.push((i.id,slot,n.as_ref().map(|p| (d.pick_description(p),p.description.clone(),p.faces.clone(),p.ends.clone())))); }}
        println!("PICKS {path} {picks:?}");
        println!("VOLUME {path} {:?}", results);
    }
}
