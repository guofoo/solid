#[path="support/temp_place.rs"] mod temp_place;
use solid_model::Document;
use solid_engine::{DisplayWorker,Job,Solid};
use std::{fs,path::PathBuf,sync::mpsc,time::Duration,fmt::Write};

#[test]
fn review_corpus(){
    let inputs=PathBuf::from(std::env::var("REVIEW_INPUTS").unwrap());
    let output=PathBuf::from(std::env::var("REVIEW_RESULTS").unwrap());
    let list=fs::read_to_string(inputs.join("files")).unwrap();
    let place=temp_place::TempPlace::new("review-t-corpus");
    let hang=Duration::from_secs(include_str!("../../../tools/gate/hang-seconds").trim().parse().unwrap());
    for (i,file) in list.lines().enumerate(){
        let prefix=format!("{i:03}");
        let mut log=String::new();
        let Ok(mut d)=Document::open(&inputs.join(file)) else {
            let e=Document::open(&inputs.join(file)).err().unwrap();
            fs::write(output.join(prefix+".txt"),format!("OPEN ERROR {e}")).unwrap();
            continue;
        };
        writeln!(log,"NOTES {:?}",d.open_notes()).unwrap();
        for it in d.items(){
            if !matches!(&it.kind,solid_model::Kind::Sketch(_)){continue;}
            if let Some(s)=d.sketch_state(it.id) {
                writeln!(log,"STATE {} {} {:?}",it.id,s.freedom,s.redundant).unwrap();
                for &(p,xy) in &s.points {writeln!(log,"P {} {} {:.17e} {:.17e}",it.id,p,xy[0],xy[1]).unwrap();}
                for &(c,r) in &s.radii {writeln!(log,"R {} {} {:.17e}",it.id,c,r).unwrap();}
            }else{writeln!(log,"STATE {} unavailable",it.id).unwrap();}
        }
        let save=place.join("saved.solid");
        match d.save(&save){
            Ok(())=>{fs::copy(save,output.join(format!("{prefix}.solid"))).unwrap();},
            Err(e)=>{writeln!(log,"SAVE ERROR {e}").unwrap();}
        }
        let bodies:Vec<_>=d.roots().into_iter().filter(|i|i.visible && i.is_body()).map(|i|(i.id,d.tagged_solid_of(i.id).unwrap_or_else(||Solid::Invalid(i.name.clone())))).collect();
        let mut pending:Vec<_>=bodies.iter().map(|(id,_)|*id).collect();
        let (tx,rx)=mpsc::channel();
        let worker=DisplayWorker::new(move || {let _=tx.send(());});
        worker.submit(Job{revision:1,bodies});
        let mut volumes=vec![];
        while !pending.is_empty(){
            if let Some((result,last))=worker.poll(){
                if last {
                    for (id,mesh) in result.bodies {
                        if !pending.contains(&id){continue;}
                        pending.retain(|&wanted|wanted!=id);
                        volumes.push(match mesh{
                            Ok(m)=>format!("V {} {:.17e} {} {:?}",id,m.volume,m.exact,m.approximation_reason()),
                            Err(e)=>format!("VERROR {id} {}",e.message)
                        });
                    }
                }
                continue;
            }
            assert!(worker.take_failure().is_none(),"{file}: worker failure");
            rx.recv_timeout(hang).unwrap_or_else(|_|panic!("{file}: waiting for final bodies {pending:?}"));
        }
        volumes.sort();
        for row in volumes{writeln!(log,"{row}").unwrap();}
        fs::write(output.join(format!("{prefix}.txt")),log).unwrap();
        eprintln!("COMPARED {i} {file}");
    }
}
