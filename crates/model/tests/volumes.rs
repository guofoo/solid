//! The table of volumes (decision N-085): every sample, every `tests/fixtures` part and every
//! designer's part under `tools/gate/parts/` is opened and built as the app builds it, by a
//! `DisplayWorker` taken to its final answer (exact, with the app's 5, 10 and 15 s CPU
//! allowances), and compared line for line with `tools/gate/volumes.txt`.
//!
//! `SOLID_VOLUMES_WRITE=1` writes the table anew from this build. Nothing else writes it.
//!
//! The allowances are the app's own, in CPU time: 5 s, then 10 s, then 15 s (the engine's
//! `FIRST_ALLOWANCE` and the display worker's retries; this test cannot change them). How much
//! CPU a build takes depends on the core it runs on (the exact pass runs at background QoS, on
//! the efficiency cores), so a body that needs the last allowance finishes on one run and not on
//! the next. Such a body, one that ran out of time or needed the 15 s attempt, is recorded as
//! `approximate (ran out of time)` without numbers and never compared: it is listed at the end.
use solid_engine::{DisplayWorker, Job};
use solid_model::Document;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

const TABLE: &str = "tools/gate/volumes.txt";
const WRITE: &str = "SOLID_VOLUMES_WRITE";
const TIMEOUT: &str = "the exact build timed out";
const RAN_OUT: &str = "approximate (ran out of time)";
const HEADER: &str = "# The table of volumes (decision N-085). Written by SOLID_VOLUMES_WRITE=1 tools/gate/volumes.sh; never by hand.\n\
# file | body #id | exact or approximate (why) | volume mm3 | area mm2 | faces | sharp edges. An approximate body gives its \"about\" volume.\n\
# \"ran out of time\": the exact build ran out of the app's CPU allowances (5, 10, 15 s), or needed the 15 s one. Never compared.\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn hang() -> Duration {
    let text = std::fs::read_to_string(root().join("tools/gate/hang-seconds")).unwrap();
    Duration::from_secs(text.trim().parse().unwrap())
}

fn solid_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            solid_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "solid") {
            out.push(path);
        }
    }
}

fn fixture_folders(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy();
        if !path.is_dir() || name.starts_with('.') || ["target", "vendor", "docs"].contains(&&*name) {
            continue;
        }
        if name == "fixtures" && path.parent().unwrap().ends_with("tests") {
            out.push(path);
        } else {
            fixture_folders(&path, out);
        }
    }
}

/// Every part in the table, relative to the repository root.
fn parts() -> Vec<String> {
    let root = root();
    let mut folders = vec![root.join("samples"), root.join("tools/gate/parts")];
    fixture_folders(&root, &mut folders);
    let mut files = Vec::new();
    for folder in folders {
        solid_files(&folder, &mut files);
    }
    let mut names: Vec<String> =
        files.iter().map(|f| f.strip_prefix(&root).unwrap().to_string_lossy().into_owned()).collect();
    names.sort();
    names.dedup();
    names
}

/// The lines of one file: its bodies built as the app's display worker builds them on Open.
/// Also, for each body that needed more than the first allowance, how many retries it took.
fn lines_of(file: &str) -> (Vec<String>, Vec<String>) {
    let doc = match Document::open(&root().join(file)) {
        Ok(doc) => doc,
        Err(why) => return (vec![format!("{file} | - | does not open: {why}")], vec![]),
    };
    let mut lines: Vec<String> =
        doc.open_notes().iter().map(|note| format!("{file} | - | opened with a note: {note}")).collect();
    let bodies: Vec<_> = doc
        .roots()
        .into_iter()
        .filter(|item| item.is_body())
        .map(|item| {
            let solid = doc.tagged_solid_of(item.id).unwrap_or_else(|| {
                solid_engine::Solid::Invalid(format!("{} has no solid", item.name))
            });
            (item.id, solid)
        })
        .collect();
    let names: BTreeMap<u64, String> =
        doc.roots().iter().map(|item| (item.id, format!("{} #{}", item.name, item.id))).collect();
    let (send, wake) = mpsc::channel();
    let worker = DisplayWorker::new(move || {
        let _ = send.send(());
    });
    let mut pending: Vec<u64> = bodies.iter().map(|(id, _)| *id).collect();
    worker.submit(Job { revision: 1, bodies });
    let hang = hang();
    let mut retries = BTreeMap::<u64, usize>::new();
    while !pending.is_empty() {
        while let Some((_, id)) = worker.poll_retry() {
            *retries.entry(id).or_default() += 1;
        }
        if let Some((built, last)) = worker.poll() {
            if !last {
                continue;
            }
            for (id, result) in built.bodies {
                let Some(at) = pending.iter().position(|p| *p == id) else { continue };
                pending.remove(at);
                let body = &names[&id];
                let tries = retries.get(&id).copied().unwrap_or(0);
                if tries >= 2 {
                    lines.push(format!("{file} | {body} | {RAN_OUT}"));
                    continue;
                }
                lines.push(match result {
                    Err(e) if e.message.contains("timed out") => format!("{file} | {body} | {RAN_OUT}"),
                    Err(e) => format!("{file} | {body} | failed: {}", e.message),
                    Ok(mesh) if mesh.exact => format!(
                        "{file} | {body} | exact | {:.6} mm3 | {:.4} mm2 | {} faces | {} edges",
                        mesh.volume,
                        mesh.area,
                        mesh.face_info.len(),
                        mesh.edge_info.len()
                    ),
                    Ok(mesh) => match mesh.approximation_reason() {
                        Some(TIMEOUT) => format!("{file} | {body} | {RAN_OUT}"),
                        why => format!(
                            "{file} | {body} | approximate ({}) | about {:.6} mm3 | {:.4} mm2",
                            why.unwrap_or("no reason given"),
                            mesh.volume,
                            mesh.area
                        ),
                    },
                });
            }
            continue;
        }
        if let Some(failure) = worker.take_failure() {
            panic!("{file}: the display worker stopped: {failure}");
        }
        if wake.recv_timeout(hang).is_err() {
            let waiting: Vec<_> = pending.iter().map(|id| names[id].as_str()).collect();
            panic!("{file}: waited {} s for the final build of {waiting:?}", hang.as_secs());
        }
    }
    let slow = retries
        .iter()
        .map(|(id, n)| format!("  {file} | {}: {} s attempt", names[id], 5 * (n + 1)))
        .collect();
    (lines, slow)
}

/// The table's lines, sorted, and the bodies that needed more than the first allowance.
fn table() -> (Vec<String>, Vec<String>) {
    let files = parts();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 4).clamp(1, 4);
    let (mut lines, mut slow): (Vec<String>, Vec<String>) = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let (mut lines, mut slow) = (Vec::new(), Vec::new());
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(file) = files.get(i) else { break };
                        let (l, s) = lines_of(file);
                        lines.extend(l);
                        slow.extend(s);
                    }
                    (lines, slow)
                })
            })
            .collect();
        let (mut lines, mut slow) = (Vec::new(), Vec::new());
        for w in workers {
            let (l, s) = w.join().unwrap();
            lines.extend(l);
            slow.extend(s);
        }
        (lines, slow)
    });
    lines.sort();
    slow.sort();
    (lines, slow)
}

/// The numbers of a line, by their place in it.
fn numbers(line: &str) -> Vec<f64> {
    line.split(" | ")
        .skip(2)
        .filter_map(|field| field.split_whitespace().find_map(|w| w.parse::<f64>().ok()))
        .collect()
}

fn relative(old: f64, new: f64) -> String {
    if old == new {
        return "same".into();
    }
    let scale = old.abs().max(new.abs());
    format!("{:+.3e}", (new - old) / scale)
}

fn key(line: &str) -> String {
    line.splitn(3, " | ").take(2).collect::<Vec<_>>().join(" | ")
}

#[test]
fn every_part_builds_to_the_recorded_table_of_volumes() {
    assert_ne!(
        std::env::var_os("SOLID_ENGINE").as_deref(),
        Some(std::ffi::OsStr::new("mesh")),
        "the table is of exact builds"
    );
    let (built, slow) = table();
    let path = root().join(TABLE);
    if std::env::var_os(WRITE).is_some_and(|v| v == "1") {
        std::fs::write(&path, format!("{HEADER}{}\n", built.join("\n"))).unwrap();
        println!("volumes: wrote {} lines to {TABLE}", built.len());
        if !slow.is_empty() {
            println!("volumes: needed more than the first 5 s of CPU (the last attempt each began):\n{}", slow.join("\n"));
        }
        return;
    }
    let recorded = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{TABLE}: {e}. Write it with {WRITE}=1."));
    let old: BTreeMap<String, &str> = recorded
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| (key(l), l))
        .collect();
    let new: BTreeMap<String, &str> = built.iter().map(|l| (key(l), l.as_str())).collect();
    let mut differences = Vec::new();
    let mut not_compared = Vec::new();
    let keys: std::collections::BTreeSet<_> = old.keys().chain(new.keys()).collect();
    for k in keys {
        let (was, is) = (old.get(k).copied(), new.get(k).copied());
        if was == is {
            if is.is_some_and(|l| l.ends_with(RAN_OUT)) {
                not_compared.push(format!("  {k}: ran out of time, as recorded"));
            }
            continue;
        }
        if was.is_some_and(|l| l.ends_with(RAN_OUT)) || is.is_some_and(|l| l.ends_with(RAN_OUT)) {
            not_compared.push(format!(
                "  {k}: ran out of time on one side\n    recorded: {}\n    now:      {}",
                was.unwrap_or("(no line)"),
                is.unwrap_or("(no line)")
            ));
            continue;
        }
        let mut text = format!(
            "  recorded: {}\n  now:      {}",
            was.unwrap_or("(no line)"),
            is.unwrap_or("(no line)")
        );
        if let (Some(was), Some(is)) = (was, is) {
            let (a, b) = (numbers(was), numbers(is));
            if a.len() == b.len() && !a.is_empty() {
                let rel: Vec<_> = a.iter().zip(&b).map(|(x, y)| relative(*x, *y)).collect();
                text.push_str(&format!("\n  relative: {}", rel.join(" | ")));
            }
        }
        differences.push(text);
    }
    let bodies = built.iter().filter(|l| !l.contains(" | - | ")).count();
    let mut tail = String::new();
    if !not_compared.is_empty() {
        tail += &format!(
            "\nvolumes: not compared (ran out of the CPU allowances, or needed the last one):\n{}",
            not_compared.join("\n")
        );
    }
    if !slow.is_empty() {
        tail += &format!(
            "\nvolumes: needed more than the first 5 s of CPU (this run; the last attempt each began):\n{}",
            slow.join("\n")
        );
    }
    if differences.is_empty() {
        println!("volumes: {bodies} bodies, all as recorded{tail}");
    } else {
        panic!(
            "volumes: {} of {} lines differ from {TABLE}:\n{}{tail}",
            differences.len(),
            built.len(),
            differences.join("\n")
        );
    }
}
