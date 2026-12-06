//! step2, piece 4: every part of the table of volumes goes out to STEP and back. The parts are
//! the directory listings of `tools/gate/parts` and `samples` (not written out here), each body
//! of each part written by Solid's writer, as the export writes it, and the file read by Solid's
//! reader. A body written exactly reads back, as the solids of its name (a body may be several),
//! with the volume `tools/gate/volumes.txt` records for it within 1e-8 relative; an approximate
//! body is left out of the file with words that say so; a body the table records as failed is
//! left out with words too. Nothing waits on the clock: each build runs to its answer.
//!
//! Not to every digit recorded: the volume read back is the reader's own integration of the
//! body it builds from the file, and on main it differs from the table in the sixth decimal for
//! 12 of 21 bodies (at most 1.3e-4 mm3 on 22036 mm3, the knob's pattern: 6e-9 relative). The
//! export's own check holds it to 1e-6 relative; this table to the tightest decade all hold.
use solid_engine::{import_step, StepError, StepFile, StepOmission};
use solid_model::Document;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

/// The `.solid` files of a folder, by name.
fn listing(folder: &str) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(root().join(folder))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "solid"))
        .map(|p| format!("{folder}/{}", p.file_name().unwrap().to_string_lossy()))
        .collect();
    files.sort();
    files
}

/// The table's lines by "file | body #id": what it records after that.
fn table() -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(root().join("tools/gate/volumes.txt")).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut cells = l.splitn(3, " | ");
            Some((format!("{} | {}", cells.next()?, cells.next()?), cells.next()?.to_owned()))
        })
        .collect()
}

/// One part: each body written, the file read back. Returns the faults found.
fn part(file: &str, table: &BTreeMap<String, String>, report: &mut Vec<String>) -> Vec<String> {
    let mut faults = Vec::new();
    let doc = Document::open(&root().join(file)).unwrap();
    let mut step = StepFile::default();
    let mut written = BTreeMap::new();
    for item in doc.roots().into_iter().filter(|item| item.is_body()) {
        let body = format!("{} #{}", item.name, item.id);
        let key = format!("{file} | {body}");
        let Some(recorded) = table.get(&key) else {
            faults.push(format!("{key}: not in the table of volumes"));
            continue;
        };
        let Some(solid) = doc.tagged_solid_of(item.id) else {
            faults.push(format!("{key}: no solid"));
            continue;
        };
        // the solid's name in the file is the body's, so that what is read back is matched to it
        let result = step.add(&body, &solid, item.position, item.rotation);
        match (&result, recorded.split(" | ").next().unwrap_or("")) {
            (Ok(_), "exact") => {
                written.insert(body.clone(), recorded.clone());
            }
            (Err(StepError::Omitted(StepOmission::Approximate(why))), r) if r.starts_with("approximate") => {
                report.push(format!("{key} | left out, approximate: {why}"));
            }
            (Err(StepError::Omitted(StepOmission::Failed(why))), r) if r.starts_with("failed") => {
                report.push(format!("{key} | left out, failed: {why}"));
            }
            (result, r) => faults.push(format!(
                "{key}: recorded {r}, written {}",
                match result { Ok((v, _)) => format!("exactly ({v:.6} mm3)"), Err(e) => format!("not: {e}") }
            )),
        }
    }
    if written.is_empty() {
        return faults;
    }
    let text = String::from_utf8(step.finish().unwrap()).unwrap();
    let back = match import_step(&text) {
        Ok(back) => back,
        Err(e) => {
            faults.push(format!("{file}: the file is refused: {e}"));
            return faults;
        }
    };
    for why in &back.omitted {
        faults.push(format!("{file}: the reader left out {why}"));
    }
    // the solids of each name, summed: a body of two lumps is two solids of one name
    let mut read: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for (name, body) in &back.bodies {
        let entry = read.entry(name.clone()).or_default();
        entry.0 += body.volume();
        entry.1 += 1;
    }
    for (name, (volume, solids)) in read {
        let Some(recorded) = written.remove(&name) else {
            faults.push(format!("{file}: read solids {name:?} that were not written"));
            continue;
        };
        // "exact | 94200.398495 mm3 | ...": the volume recorded
        let figure = recorded.split(" | ").nth(1).unwrap().trim_end_matches(" mm3");
        let expected: f64 = figure.parse().unwrap();
        let line = format!("{file} | {name} | read back {volume:.6} mm3 in {solids} solid(s), recorded {figure} mm3");
        if (volume - expected).abs() > 1e-8 * expected {
            faults.push(line.clone());
        }
        report.push(line);
    }
    for name in written.keys() {
        faults.push(format!("{file} | {name}: written but not read back"));
    }
    faults
}

#[test]
fn every_part_of_the_table_of_volumes_reads_back_from_step_with_its_recorded_volume() {
    let table = table();
    let files: Vec<String> = [listing("tools/gate/parts"), listing("samples")].concat();
    assert!(files.len() >= 17 + 4, "{files:?}");
    let mut faults = Vec::new();
    let mut report = Vec::new();
    for file in &files {
        faults.extend(part(file, &table, &mut report));
    }
    for line in &report {
        println!("{line}");
    }
    let compared = report.iter().filter(|l| l.contains("read back")).count();
    println!("step parts: {} files, {compared} bodies read back, {} left out with words", files.len(), report.len() - compared);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
