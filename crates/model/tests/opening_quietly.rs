//! Opening a file never marks it changed and never says it was adjusted unless a stored number
//! had to move by more than the absolute tolerance (N-119; review Z, finding 1: a version-7 sketch
//! inside its tolerance opened changed, "moved by at most 0.000001 mm"). Held by every sketch
//! version the reader branches on, by a pose at the floor, 1e-9 off (inside the tolerance) and 1e-3
//! off (outside it), by a coincident pair, an angle and a typed length; against what the frozen
//! `main` (f0bb8662) did with the same files (`opening_quietly-main.tsv`).
#[path = "support/opening_table.rs"]
mod opening_table;
#[path = "old_files/mod.rs"]
mod old_files;
use std::collections::BTreeMap;

#[test]
fn a_stored_sketch_inside_its_tolerance_opens_unchanged_and_silent_at_every_version() {
    let main: BTreeMap<&str, &str> = include_str!("opening_quietly-main.tsv").lines()
        .filter(|l| !l.starts_with('#')).map(|l| l.split_once('\t').unwrap()).collect();
    let cells = opening_table::cells();
    let mut failures = Vec::new();
    let (mut quiet, mut told, mut refused, mut told_otherwise) = (0, 0, 0, Vec::new());
    for (key, text) in &cells {
        let (got, doc) = opening_table::opened(text);
        let was = main.get(key.as_str()).copied().unwrap_or("not in the record");
        if std::env::var_os("OPENING_REPORT").is_some() { println!("{key}\t{got}\t(main: {was})"); }
        let Some(doc) = doc else {
            refused += 1;
            if got != was { failures.push(format!("{key}: {got} (main: {was})")); }
            continue;
        };
        if key.contains(" outside ") {
            // Outside the tolerance: what `main` does, in the same words; the movement told may
            // differ by the settling's own (under 0.000001 mm), so by at most one in its last digit.
            if doc.is_modified() { told += 1; }
            let words = |t: &str| t.split(' ').map(|w| if w.parse::<f64>().is_ok() { "#" } else { w }).collect::<Vec<_>>().join(" ");
            let number = |t: &str| t.split(' ').find_map(|w| w.parse::<f64>().ok());
            let near = match (number(&got), number(was)) { (Some(a), Some(b)) => (a - b).abs() <= 1.0000001e-6, (None, None) => true, _ => false };
            if words(&got) != words(was) || !near { failures.push(format!("{key}: {got} (main: {was})")); }
            if got != was { told_otherwise.push(format!("{key}: {got} (main: {was})")); }
            continue;
        }
        quiet += 1;
        // At the floor or inside the tolerance: unchanged and silent, as on `main`, and a save
        // writes the pose within the tolerance of what was stored.
        if got != "modified false notes []" || was != got { failures.push(format!("{key}: {got} (main: {was})")); }
        let ((saved, pose), (stored, before)) = (old_files::split(&doc.to_json()), old_files::split(text));
        let moved = pose.iter().map(|(k, v)| before.get(k).map_or(f64::INFINITY, |b| (v - b).abs())).fold(0., f64::max);
        if moved >= 1e-6 { failures.push(format!("{key}: a save moves a stored number by {moved:e}")); }
        let _ = (saved, stored);
    }
    println!("{} versions, {} cells: {quiet} quiet, {told} told, {refused} refused, all as on main; {} told a movement one digit from main's", opening_table::versions().len(), cells.len(), told_otherwise.len());
    assert!(failures.is_empty(), "{} of {} cells:\n{}", failures.len(), cells.len(), failures.join("\n"));
}
