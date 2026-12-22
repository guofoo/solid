//! Review CU probe 3: every Chamfer item of every tracked part in a list, built exact.
use solid_engine::MeshEngine;
use solid_model::{Document, Kind};
use std::{io::Write, time::Duration};

#[test]
fn review_cu_parts() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    let list = std::fs::read_to_string(std::env::var("REVIEW_CU_LIST").unwrap()).unwrap();
    for rel in list.lines() {
        let Ok(text) = std::fs::read_to_string(format!("{root}{rel}")) else {
            println!("PART {rel} unreadable");
            continue;
        };
        let d = match Document::from_json(&text) {
            Ok(d) => d,
            Err(e) => {
                println!("PART {rel} does-not-open {}", e.chars().take(80).collect::<String>());
                continue;
            }
        };
        let ids: Vec<_> = d
            .items()
            .iter()
            .filter(|i| matches!(i.kind, Kind::Chamfer { .. }))
            .map(|i| i.id)
            .collect();
        for id in ids {
            println!("BEGIN {rel} #{id}");
            std::io::stdout().flush().unwrap();
            let Some(solid) = d.tagged_solid_of(id) else {
                println!("CH {rel} #{id} no-solid");
                continue;
            };
            match MeshEngine::new().build_within(&solid, Duration::from_secs(60)) {
                Ok(m) => println!(
                    "CH {rel} #{id} exact={} V={:.6} A={:.6} reason={:?}",
                    m.exact,
                    m.volume,
                    m.area,
                    m.approximation_reason()
                ),
                Err(e) => println!("CH {rel} #{id} ERR {}", e.message.chars().take(120).collect::<String>()),
            }
            std::io::stdout().flush().unwrap();
        }
    }
}
