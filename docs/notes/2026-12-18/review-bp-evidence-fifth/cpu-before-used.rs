use solid_model::Document;
#[path = "support/temp_place.rs"]
mod temp_place;
unsafe extern "C" {fn clock() -> std::os::raw::c_ulong;}
#[test]
fn bp_review_cost(){
    let dir=temp_place::TempPlace::new("bp-save-cost");
    let path=dir.join("part.solid");
    let src=std::path::PathBuf::from(std::env::var_os("REVIEW").unwrap()).join("large.solid");
    let mut doc=Document::open(&src).unwrap();
    doc.save(&path).unwrap();
    let original=std::fs::read(&path).unwrap();
    let count=300;
    for fresh in [false,true] {
        let mut ticks=vec![];
        for _ in 0..5 {
            let mut d=Document::open(&path).unwrap();
            if fresh { d.rename_row(2,"Base plate").unwrap(); }
            let start=unsafe {clock()};
            for _ in 0..count {d.prepare_save(&path).unwrap().write().unwrap();}
            ticks.push(unsafe {clock()} - start);
            let result=Document::open(&path).unwrap();
            if fresh {assert_eq!(result.item(2).unwrap().name,"Base plate");}
            else {assert_eq!(std::fs::read(&path).unwrap(),original);}
            std::fs::write(&path,&original).unwrap();
        }
        ticks.sort();
        println!("CPU fresh={fresh} input={} canonical={} iterations={count} process_ticks={ticks:?} median={} per_write={:.3}",src.metadata().unwrap().len(),original.len(),ticks[2],ticks[2] as f64/count as f64);
    }
}
