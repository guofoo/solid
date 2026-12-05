use solid_engine::{DisplayWorker,Job,Solid};
use solid_model::Document;
use std::{collections::BTreeMap,path::PathBuf,fs,time::Duration,sync::{mpsc,Mutex}};
struct Group{solid:Solid,files:Vec<(usize,u64)>}
#[test]fn all_visible_volumes(){
    let inputs=PathBuf::from(std::env::var("REVIEW_INPUTS").unwrap());
    let dest=PathBuf::from(std::env::var("REVIEW_GROUPS").unwrap());
    let running=PathBuf::from(std::env::var("REVIEW_RESULTS").unwrap());
    let mut groups=BTreeMap::new();
    let manifest=fs::read_to_string(inputs.join("files")).unwrap();
    let mut proof=String::new();
    for (i,name) in manifest.lines().enumerate(){
        let d=Document::open(&inputs.join(name)).unwrap();
        let mut count=0;
        for item in d.roots().into_iter().filter(|i|i.visible&&i.is_body()){
            let solid=d.tagged_solid_of(item.id).unwrap_or_else(||Solid::Invalid(item.name.clone()));
            // Full recipe, including every parameter, identity and nested input.
            let key=format!("{solid:?}");let group=groups.entry(key).or_insert_with(||Group{solid,files:vec![]});group.files.push((i,item.id));count+=1;
        }
        proof+=&format!("{i} {count} {name}\n");
    }
    fs::write(dest.join("manifest"),proof).unwrap();
    let mut tasks=groups.into_values().collect::<Vec<_>>();
    // The independent serial sweep starts with the fixtures. Take the other end first.
    tasks.sort_by_key(|g|g.files.iter().map(|a|a.0).min().unwrap());
    let dump=tasks.iter().map(|g|format!("{:?}",g.files)).collect::<Vec<_>>().join("\n");
    fs::write(dest.join("groups"),dump).unwrap();
    let tasks=Mutex::new(tasks);
    std::thread::scope(|scope|{
        for _ in 0..3{scope.spawn(||{
            loop{
                let Some(group)=tasks.lock().unwrap().pop()else{break};
                let prior=group.files.iter().find_map(|(i,id)|{
                    fs::read_to_string(running.join(format!("{i:03}.txt"))).ok()?.lines().find_map(|line|{
                        let mut f=line.splitn(3,' ');let tag=f.next()?;if !matches!(tag,"V"|"VERROR")||f.next()?.parse::<u64>().ok()?!=*id{return None;}Some(format!("{tag} {}",f.next()?))
                    })
                });
                let value=prior.unwrap_or_else(||{
                    let id=group.files[0].1;
                    let(tx,rx)=mpsc::channel();
                    let worker=DisplayWorker::new(move||{let _=tx.send(());});
                    worker.submit(Job{revision:1,bodies:vec![(id,group.solid)]});
                    let hang=Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap());
                    loop{
                        while let Some(_)=worker.poll_retry(){}
                        if let Some((built,last))=worker.poll(){
                            if last{if let Some((_,mesh))=built.bodies.into_iter().find(|r|r.0==id){
                                break match mesh{Ok(m)=>format!("V {:.17e} {} {:?}",m.volume,m.exact,m.approximation_reason()),Err(e)=>format!("VERROR {}",e.message)};
                            }}continue;
                        }
                        assert!(worker.take_failure().is_none());rx.recv_timeout(hang).unwrap_or_else(|_|panic!("waiting for final display of {:?}",group.files));
                    }
                });
                for (i,id) in &group.files{fs::write(dest.join(format!("{i:03}-{id}.txt")),&value).unwrap();}
                eprintln!("FINAL {:?} {value}",group.files);
            }
        });}
    });
}
