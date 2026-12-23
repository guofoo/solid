use solid_engine::{
    shown_step, BoolMode, Bounded, FacePick, MeshEngine, Outline, PatternStep, Plane, Plane3,
    Profile, Segment, Solid,
};
use solid_model::Document;
use std::{env, fs, io::Write, path::PathBuf, time::Duration};
fn measure(b: Bounded) -> String {
    let val = b
        .readable(None)
        .map(|x| format!("{x:.3}"))
        .unwrap_or("-".to_string());
    format!("{}\t{}\t{}\t{}", b.value, b.error, shown_step(b.error), val)
}
fn record(id: &str, s: &Solid, miss: f64, mode: &str) {
    println!("STARTROW {id}");
    std::io::stdout().flush().unwrap();
    let mut e = if mode == "mesh" {
        MeshEngine::mesh_only()
    } else {
        MeshEngine::new()
    };
    match e.build_within(s, Duration::from_secs(120)) {
        Err(err) => println!(
            "\nDATA\t{id}\trefused\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{}",
            err.message.replace(['\n', '\t'], " ")
        ),
        Ok(m) => {
            let why = m.approximation_reason().unwrap_or("-");
            let route = if m.exact {
                "exact"
            } else if why.contains("built as before") {
                "L3"
            } else if id.starts_with("C-cyl-") || why.contains("in triangles on the exact") || !m.finish_runs.is_empty() {
                "L2"
            } else {
                "mesh"
            };
            println!(
                "\nDATA\t{id}\t{route}\t{}\t{}\t{}\t{}\t{}",
                measure(m.shown_volume(miss)),
                measure(m.shown_area(miss)),
                m.volume,
                m.area,
                why.replace(['\n', '\t'], " ")
            );
            if mode == "mesh" || mode == "detail" {
                for t in m.indices.chunks_exact(3) {
                    let pts = [t[0], t[1], t[2]].map(|i| m.positions[i as usize]);
                    if pts.iter().any(|p| p[1] < 8.1 && p[2] > 2.) {
                        println!("TRI\t{id}\t{pts:?}");
                    }
                }
            }
        }
    }
}

static IDX: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
fn batch(){
 let p = PathBuf::from(env::var("FLARE").unwrap());
 let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
 let input=fs::read_to_string(p.join("tracked")).unwrap();
 let files:Vec<_>=input.lines().collect();
 for _ in 0..files.len(){
    let i=IDX.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    let Some(f)=files.get(i) else {break};
    let d=Document::open(&root.join(f)).unwrap();
    for item in d.roots().into_iter().filter(|item|item.is_body()){
     let s=d.tagged_solid_of(item.id).unwrap();
     record(&format!("{f}#{}",item.id),&s,d.sketch_miss(item.id),"");
    }
 }
}
#[test]fn a1(){batch()}
#[test]fn a2(){batch()}
#[test]fn a3(){batch()}
#[test]fn a4(){batch()}
