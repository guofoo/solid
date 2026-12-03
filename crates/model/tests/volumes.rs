//! The table of volumes (decision N-085): every sample, every `tests/fixtures` part and every
//! designer's part under `tools/gate/parts/` is opened and built as the app builds it, by a
//! `DisplayWorker` taken to its final answer (exact, with the app's CPU allowance), and
//! compared line for line with `tools/gate/volumes.txt`.
//!
//! `SOLID_VOLUMES_WRITE=1` writes the table anew from this build. Nothing else writes it.
//!
//! The allowance is the app's own, in CPU time: one build of up to 120 s, which tells the
//! window when it has used the first 5 s and goes on (N-081; this test cannot change it). A
//! body that runs out of it is recorded as `approximate (ran out of time)` without numbers. One
//! that still runs out is the only body not compared: it is listed at the end. Every other
//! change is a difference, a body recorded as exact that is not exact now above all (review F,
//! finding 10). Those that needed more than 5 s are listed too.
use solid_engine::{DisplayWorker, Job};
use solid_model::Document;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

const TABLE: &str = "tools/gate/volumes.txt";
const WRITE: &str = "SOLID_VOLUMES_WRITE";
const TIMEOUT: &str = "the exact build timed out";
const STUCK: &str = "the exact build did not finish";
const RAN_OUT: &str = "approximate (ran out of time)";
const HEADER: &str = "# The table of volumes (decision N-085). Written by SOLID_VOLUMES_WRITE=1 tools/gate/volumes.sh; never by hand.\n\
# file | body #id | exact or approximate (why) | volume mm3 | area mm2 | faces | sharp edges. An approximate body gives its \"about\" volume.\n\
# \"ran out of time\": the exact build ran out of the app's CPU allowance (120 s). Not compared while it still does.\n";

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
                lines.push(match result {
                    Err(e) if e.message.contains("timed out") || e.message.contains(STUCK) => format!("{file} | {body} | {RAN_OUT}"),
                    Err(e) => format!("{file} | {body} | failed: {}", e.message),
                    Ok(mesh) if mesh.exact => format!(
                        "{file} | {body} | exact | {:.6} mm3 | {:.4} mm2 | {} faces | {} edges",
                        mesh.volume,
                        mesh.area,
                        mesh.face_info.len(),
                        mesh.edge_info.len()
                    ),
                    Ok(mesh) => match mesh.approximation_reason() {
                        Some(why) if why == TIMEOUT || why.starts_with(STUCK) => format!("{file} | {body} | {RAN_OUT}"),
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
        .map(|(id, _)| format!("  {file} | {}", names[id]))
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

/// What a comparison of the recorded table with this build found.
struct Comparison {
    /// Each line that differs, recorded and now.
    differences: Vec<String>,
    /// How many bodies were compared (a line on either side that is not a file's note).
    compared: usize,
    /// The bodies left out of the comparison: only those that ran out of time, as recorded.
    not_compared: Vec<String>,
}

/// Compares the recorded table (the file's text) with the lines of this build. Every line that
/// is not the same is a difference: a body that was exact and is not now (out of time,
/// approximate, failed or gone), a body that ran out of time and now finishes, a body added. A
/// body that ran out of time on both sides is the only one left out.
fn compare(recorded: &str, built: &[String]) -> Comparison {
    let old: BTreeMap<String, &str> = recorded
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| (key(l), l))
        .collect();
    let new: BTreeMap<String, &str> = built.iter().map(|l| (key(l), l.as_str())).collect();
    let mut differences = Vec::new();
    let mut not_compared = Vec::new();
    let mut compared = 0;
    let keys: std::collections::BTreeSet<_> = old.keys().chain(new.keys()).collect();
    for k in keys {
        let (was, is) = (old.get(k).copied(), new.get(k).copied());
        let ran_out = |line: Option<&str>| line.is_some_and(|l| l.ends_with(RAN_OUT));
        if was == is && ran_out(is) {
            not_compared.push(format!("  {k}: ran out of time, as recorded"));
            continue;
        }
        if !k.ends_with(" | -") {
            compared += 1;
        }
        if was == is {
            continue;
        }
        let exact = |line: Option<&str>| line.is_some_and(|l| l.split(" | ").nth(2) == Some("exact"));
        let what = match (was, is) {
            (None, _) => "a body added",
            (_, None) if exact(was) => "an exact body is gone",
            (_, None) => "a body gone",
            _ if exact(was) && !exact(is) => "an exact body is no longer exact",
            _ if ran_out(was) => "a body that ran out of time now finishes (an improvement to accept)",
            _ => "changed",
        };
        let mut text = format!(
            "  {k}: {what}\n    recorded: {}\n    now:      {}",
            was.unwrap_or("(no line)"),
            is.unwrap_or("(no line)")
        );
        if let (Some(was), Some(is)) = (was, is) {
            let (a, b) = (numbers(was), numbers(is));
            if a.len() == b.len() && !a.is_empty() {
                let rel: Vec<_> = a.iter().zip(&b).map(|(x, y)| relative(*x, *y)).collect();
                text.push_str(&format!("\n    relative: {}", rel.join(" | ")));
            }
        }
        differences.push(text);
    }
    Comparison { differences, compared, not_compared }
}

/// The comparison's report, and whether the build is as recorded. Its first line is the
/// summary: how many bodies were compared and how many were not.
fn report(c: &Comparison, slow: &[String]) -> (bool, String) {
    let counts = format!("{} bodies compared, {} not compared", c.compared, c.not_compared.len());
    let mut text = if c.differences.is_empty() {
        format!("volumes: {counts}, all as recorded")
    } else {
        format!("volumes: {counts}; {} differ from {TABLE}:\n{}", c.differences.len(), c.differences.join("\n"))
    };
    if !c.not_compared.is_empty() {
        text += &format!(
            "\nvolumes: not compared (ran out of the CPU allowance, as recorded):\n{}",
            c.not_compared.join("\n")
        );
    }
    if !slow.is_empty() {
        text += &format!("\nvolumes: needed more than the first 5 s of CPU (this run):\n{}", slow.join("\n"));
    }
    (c.differences.is_empty(), text)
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
            println!("volumes: needed more than the first 5 s of CPU:\n{}", slow.join("\n"));
        }
        return;
    }
    let recorded = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{TABLE}: {e}. Write it with {WRITE}=1."));
    let (same, text) = report(&compare(&recorded, &built), &slow);
    if same {
        println!("{text}");
    } else {
        panic!("{text}");
    }
}

/// The comparator alone, on small made-up tables (review F, finding 10): a body recorded as
/// exact that is not exact now is a difference whatever it became, and only a body that ran
/// out of time on both sides is left out.
mod comparator {
    use super::*;

    const EXACT: &str = "a.solid | Box 1 #1 | exact | 1000.000000 mm3 | 600.0000 mm2 | 6 faces | 12 edges";
    const OTHER: &str = "b.solid | Box 1 #1 | exact | 8.000000 mm3 | 24.0000 mm2 | 6 faces | 12 edges";

    fn run(recorded: &[&str], now: &[&str]) -> Comparison {
        let table = format!("{HEADER}{}\n", recorded.join("\n"));
        compare(&table, &now.iter().map(|l| l.to_string()).collect::<Vec<_>>())
    }

    /// The one difference found, which must show the recorded line and the new one.
    fn one_difference(c: &Comparison, was: &str, is: &str) -> String {
        assert_eq!(c.differences.len(), 1, "{:?}", c.differences);
        let text = c.differences[0].clone();
        assert!(text.contains(was) && text.contains(is), "{text}");
        text
    }

    #[test]
    fn the_same_table_is_all_as_recorded() {
        let c = run(&[EXACT, OTHER], &[EXACT, OTHER]);
        assert!(c.differences.is_empty() && c.not_compared.is_empty());
        let (same, text) = report(&c, &[]);
        assert!(same, "{text}");
        assert_eq!(text, "volumes: 2 bodies compared, 0 not compared, all as recorded");
    }

    #[test]
    fn the_summary_of_a_lost_exact_body_is_a_difference_and_counts_both() {
        let out = format!("b.solid | Box 1 #1 | {RAN_OUT}");
        let was = format!("c.solid | Box 1 #1 | {RAN_OUT}");
        let c = run(&[EXACT, OTHER, &was], &[EXACT, &out, &was]);
        let (same, text) = report(&c, &[]);
        assert!(!same, "{text}");
        assert!(!text.contains("all as recorded"), "{text}");
        assert!(text.starts_with("volumes: 2 bodies compared, 1 not compared; 1 differ from"), "{text}");
        assert!(text.contains("b.solid | Box 1 #1: an exact body is no longer exact"), "{text}");
        assert!(text.contains(&format!("recorded: {OTHER}")) && text.contains(&format!("now:      {out}")), "{text}");
    }

    #[test]
    fn a_note_on_opening_is_compared_but_not_counted_as_a_body() {
        let note = "a.solid | - | opened with a note: Sketch 1 was adjusted to meet its dimensions";
        let c = run(&[note, EXACT], &[note, EXACT]);
        assert_eq!((c.compared, c.differences.len()), (1, 0));
        one_difference(&run(&[note, EXACT], &[EXACT]), note, "(no line)");
    }

    #[test]
    fn an_exact_body_with_another_digit_differs_and_says_by_how_much() {
        let now = EXACT.replace("1000.000000", "1000.000001");
        let text = one_difference(&run(&[EXACT, OTHER], &[&now, OTHER]), EXACT, &now);
        assert!(text.contains("relative: +1.000e-9 | same | same | same"), "{text}");
    }

    #[test]
    fn an_exact_body_that_runs_out_of_time_differs() {
        let now = format!("a.solid | Box 1 #1 | {RAN_OUT}");
        let c = run(&[EXACT, OTHER], &[&now, OTHER]);
        one_difference(&c, EXACT, &now);
        assert!(c.not_compared.is_empty(), "{:?}", c.not_compared);
    }

    #[test]
    fn an_exact_body_that_becomes_approximate_differs() {
        let now = "a.solid | Box 1 #1 | approximate (the exact kernel could not verify this shape) | about 1000.100000 mm3 | 600.0000 mm2";
        one_difference(&run(&[EXACT, OTHER], &[now, OTHER]), EXACT, now);
    }

    #[test]
    fn an_exact_body_that_fails_differs() {
        let now = "a.solid | Box 1 #1 | failed: Box 1: the size must be positive";
        one_difference(&run(&[EXACT, OTHER], &[now, OTHER]), EXACT, now);
    }

    #[test]
    fn a_body_that_ran_out_of_time_and_now_finishes_differs() {
        let was = format!("a.solid | Box 1 #1 | {RAN_OUT}");
        let c = run(&[&was, OTHER], &[EXACT, OTHER]);
        one_difference(&c, &was, EXACT);
        assert!(c.not_compared.is_empty(), "{:?}", c.not_compared);
    }

    #[test]
    fn a_body_that_still_runs_out_of_time_is_the_only_one_not_compared() {
        let out = format!("a.solid | Box 1 #1 | {RAN_OUT}");
        let c = run(&[&out, OTHER], &[&out, OTHER]);
        assert!(c.differences.is_empty(), "{:?}", c.differences);
        assert_eq!(c.not_compared.len(), 1, "{:?}", c.not_compared);
    }

    #[test]
    fn an_approximate_body_that_runs_out_of_time_differs() {
        let was = "a.solid | Box 1 #1 | approximate (no reason given) | about 1000.100000 mm3 | 600.0000 mm2";
        let now = format!("a.solid | Box 1 #1 | {RAN_OUT}");
        one_difference(&run(&[was, OTHER], &[&now, OTHER]), was, &now);
    }

    #[test]
    fn a_body_added_differs_whether_it_finishes_or_not() {
        one_difference(&run(&[OTHER], &[EXACT, OTHER]), "(no line)", EXACT);
        let out = format!("a.solid | Box 1 #1 | {RAN_OUT}");
        one_difference(&run(&[OTHER], &[&out, OTHER]), "(no line)", &out);
    }

    #[test]
    fn a_body_gone_differs_whether_it_finished_or_not() {
        one_difference(&run(&[EXACT, OTHER], &[OTHER]), EXACT, "(no line)");
        let out = format!("a.solid | Box 1 #1 | {RAN_OUT}");
        one_difference(&run(&[&out, OTHER], &[OTHER]), &out, "(no line)");
    }
}
