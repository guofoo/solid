//! Review EA, item 6: open documents saved by either tree, build every root they name, print the
//! bits (volume, area, centre) or the sentence, and save each again to compare the bytes.
//! Args: <tag> <ids.tsv (name stock feat)> <files-dir> <tmp-parent> <out.tsv>
#[path = "../tests/support/temp_place.rs"]
mod temp_place;

use solid_engine::{MeshEngine, LAST_ALLOWANCE};
use solid_model::{Document, ItemId};
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let tag = &a[1];
    let ids = std::fs::read_to_string(&a[2]).unwrap();
    let dir = std::path::PathBuf::from(&a[3]);
    let tmp = std::path::PathBuf::from(&a[4]);
    let mut out = std::fs::File::create(&a[5]).unwrap();
    let place = temp_place::TempPlace::inside(&tmp, "ea-open");
    for line in ids.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 3 { continue; }
        let (name, stock, feat): (&str, ItemId, ItemId) = (f[0], f[1].parse().unwrap(), f[2].parse().unwrap());
        for st in ["apart", "joined"] {
            let path = dir.join(format!("{name}-{st}.solid.unchecked"));
            if !path.exists() { writeln!(out, "{tag}\t{name}\t{st}\tNO_FILE").unwrap(); continue; }
            let d = match Document::open(&path) {
                Ok(d) => d,
                Err(e) => { writeln!(out, "{tag}\t{name}\t{st}\tOPEN_FAIL\t{}", e.replace(['\n', '\t'], " ")).unwrap(); continue; }
            };
            for (role, id) in [("stock", stock), ("feat", feat)] {
                let r = d.tagged_solid_of(id).ok_or("no solid".to_string())
                    .and_then(|s| MeshEngine::new().build_within(&s, LAST_ALLOWANCE).map_err(|e| e.message));
                match r {
                    Ok(m) => writeln!(out, "{tag}\t{name}\t{st}\t{role}\tOK\tv={:016x}\ta={:016x}\tc={:016x},{:016x},{:016x}\texact={}\tvol={:.9}",
                        m.volume.to_bits(), m.area.to_bits(), m.centre[0].to_bits(), m.centre[1].to_bits(), m.centre[2].to_bits(), m.exact, m.volume).unwrap(),
                    Err(e) => writeln!(out, "{tag}\t{name}\t{st}\t{role}\tFAIL\t{}", e.replace(['\n', '\t'], " ")).unwrap(),
                }
            }
            let mut d = d;
            let p2 = place.join("again.solid");
            let same = d.save(&p2).ok().map(|_| std::fs::read(&p2).unwrap() == std::fs::read(&path).unwrap());
            writeln!(out, "{tag}\t{name}\t{st}\tresave_bytes_same={same:?}").unwrap();
        }
        out.flush().unwrap();
    }
}
