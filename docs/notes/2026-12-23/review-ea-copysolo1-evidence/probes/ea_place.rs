//! Review EA: the place of the material a feature takes or adds, between two items of a saved file.
//! Args: <file> <before-id> <after-id> [<before-id> <after-id> ...]
use solid_engine::{MeshEngine, LAST_ALLOWANCE};
use solid_model::Document;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = Document::open(std::path::Path::new(&a[1])).unwrap();
    for w in a[2..].chunks(2) {
        let (x, y): (u64, u64) = (w[0].parse().unwrap(), w[1].parse().unwrap());
        let b = |id| d.tagged_solid_of(id).ok_or("no solid".to_string()).and_then(|s| MeshEngine::new().build_within(&s, LAST_ALLOWANCE).map_err(|e| e.message));
        match (b(x), b(y)) {
            (Ok(m0), Ok(m1)) => {
                let dv = m1.volume - m0.volume;
                let p: Vec<f64> = (0..3).map(|k| (m1.volume * m1.centre[k] - m0.volume * m0.centre[k]) / dv).collect();
                println!("{x}->{y}\tdv={dv:.9}\tat=({:.9},{:.9},{:.9})\texact={}", p[0], p[1], p[2], m1.exact);
            }
            (r0, r1) => println!("{x}->{y}\t{:?}\t{:?}", r0.err(), r1.err()),
        }
    }
    for it in d.items() { println!("item {} {}", it.id, it.name); }
}
