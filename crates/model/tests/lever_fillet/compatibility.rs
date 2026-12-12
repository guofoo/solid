//! The frozen reader's input is identified by the bytes it opened. Each B row
//! records those bytes, its refusal or selection, its displayed volume and row
//! text. The C rows are its actual picks after each prefix of each edit order.
use super::*;

pub(super) fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

pub(super) fn naming_files(mut visit: impl FnMut(String, String, bool)) {
    let doc = Document::from_json(BUILT).unwrap();
    let stock = build(&doc, 13).unwrap();
    for side in [-1., 1.] {
        for half in [-1., 0., 1.] {
            let angle = 0.5 * (5_f64 / 80.).acos();
            let point = if half == 0. {
                [70., side * 5., 0.]
            } else {
                [15. * angle.cos(), side * 5., half * 15. * angle.sin()]
            };
            let edge = stock.edge_at(point).unwrap();
            let (point, name) = stock.finish_edge(edge, point, ([0.; 3], [0.; 3])).unwrap();
            assert!(name.is_some());
            for d in [80., 100.] {
                for r in [15., 18.] {
                    for t in [10., 8.] {
                        let mut file = Document::from_json(BUILT).unwrap();
                        assert!(file.apply_repick(
                            14,
                            &FinishPick::Edges(vec![point]),
                            vec![name.clone()]
                        ));
                        resize(&mut file, d, r, t);
                        visit(
                            format!("B-{d}-{r}-{t}-{side}-{half}"),
                            file.to_json(),
                            half != 0.,
                        );
                    }
                }
            }
        }
    }
}

pub(super) fn orders(mut visit: impl FnMut(String, &Document)) {
    let original = Document::from_json(BUILT).unwrap();
    // Opening the real file asks the display worker to observe its legacy points.
    // The first authored edit adopts those names in exactly the window's edit path.
    let _ = build(&original, 14);
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                if a == b || a == c || c == b {
                    continue;
                }
                let mut file = original.build_snapshot();
                let order = [a, b, c, 6 - a - b - c];
                for (i, &edit) in order.iter().enumerate() {
                    match edit {
                        0 => {
                            file.sketch_set_dimension(1, 18, 100.).unwrap();
                        }
                        1 => {
                            file.sketch_set_dimension(1, 3, 18.).unwrap();
                        }
                        2 => {
                            file.sketch_set_dimension(3, 4, 36.).unwrap();
                        }
                        3 => {
                            assert!(file.set_extrude(2, 8., true));
                        }
                        _ => unreachable!(),
                    }
                    visit(
                        format!(
                            "C-{}{}{}{}-{}",
                            order[0],
                            order[1],
                            order[2],
                            order[3],
                            i + 1
                        ),
                        &file,
                    );
                }
            }
        }
    }
}

pub(super) fn mask(doc: &Document, stock: &Mesh) -> String {
    stock
        .stored_edges(
            &points(doc),
            &doc.item(14).unwrap().pick_names,
            ([0.; 3], [0.; 3]),
        )
        .iter()
        .map(|e| if e.lit().is_some() { '1' } else { '0' })
        .collect()
}

/// The save of `key` against `main`'s save of it, which the frozen reader opened: the same but for
/// sketch pose numbers within 0.000001 mm and edge picks within 0.00001 mm. Returns the largest
/// move of a pose number.
fn same_but_for_the_pose(key: &str, text: &str, frozen: &str) -> Result<f64, String> {
    let line = include_str!("main-bytes.tsv").lines().find(|l| l.split('\t').next() == Some(key)).ok_or("not in main-bytes.tsv")?;
    let f: Vec<&str> = line.split('\t').collect();
    if f[1] != frozen { return Err("main's save is not the file the frozen reader opened".into()); }
    let (masked, pose) = crate::old_files::split_picks(text, true);
    if format!("{:016x}", crate::old_files::hash(&masked)) != f[2] { return Err("differs from main's save other than in its pose".into()); }
    let mut main = crate::old_files::Pose::new();
    for entry in f[3].split(',').filter(|e| !e.is_empty()) {
        let (k, v) = entry.split_once('=').unwrap();
        let k: Vec<&str> = k.split('/').collect();
        main.insert((k[0].parse().unwrap(), k[1].chars().next().unwrap(), k[2].parse().unwrap(), k[3].parse().unwrap()), v.parse().unwrap());
    }
    if pose.keys().ne(main.keys()) { return Err("its pose numbers are not main's".into()); }
    let moves = |picks: bool| pose.iter().filter(|(k, _)| (k.1 == 'e') == picks).map(|(k, v)| (v - main[k]).abs()).fold(0., f64::max);
    let (moved, picked) = (moves(false), moves(true));
    if moved >= 1e-6 { return Err(format!("a pose number moved by {moved:e}")); }
    if picked >= 1e-5 { return Err(format!("an edge pick moved by {picked:e}")); }
    if picked > 0. { println!("{key}: edge pick moved {picked:e}"); }
    Ok(moved)
}

fn record() -> std::collections::HashMap<&'static str, &'static str> {
    let table: std::collections::HashMap<_, _> = include_str!("main-reader.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split_once('\t').unwrap())
        .collect();
    assert_eq!(table.len(), 48 + 96);
    table
}

#[test]
fn an_edit_upgrades_older_unmarked_junction_names_and_undo_restores_the_bytes() {
    let mut fixture = Document::from_json(BUILT).unwrap();
    let stock = build(&fixture, 13).unwrap();
    let points = points(&fixture);
    let names = points.iter().map(|p| {
        let mut name = stock.edge_name(stock.edge_at(*p).unwrap() as usize).unwrap();
        name.split_junction = false; // The first-round writer had only faces and ends.
        Some(name)
    }).collect();
    assert!(fixture.apply_repick(14, &FinishPick::Edges(points), names));
    let text = fixture.to_json();
    assert!(text.contains("\"version\": 41,"));
    let mut doc = Document::from_json(&text).unwrap();
    let _ = build(&doc, 14);
    assert_eq!(doc.to_json(), text);
    assert!(doc.set_extrude(2, 8., true));
    let upgraded = doc.to_json();
    assert_eq!(upgraded.matches("\"split_junction\":true").count(), 2);
    assert!(upgraded.contains("\"version\": 44,"));
    let reopened = Document::from_json(&upgraded).unwrap();
    assert_eq!(mask(&reopened, &build(&reopened, 13).unwrap()), "111");
    assert!(doc.undo());
    assert_eq!(doc.to_json(), text);
    assert!(doc.redo());
    assert_eq!(doc.to_json(), upgraded);
}

#[test]
fn branch_saved_picks_against_the_frozen_reader() {
    let table = record();
    let mut mismatches = Vec::new();
    let mut display = DisplayBuild::new();
    let mut largest = 0f64;
    naming_files(|key, text, split| {
        let columns: Vec<_> = table[key.as_str()].split('\t').collect();
        if format!("{:016x}", fingerprint(&text)) != columns[0] {
            // N-119: these saves settle the lever's sketches, so their bytes are not those the
            // frozen reader opened. They are those bytes but for sketch pose numbers that moved
            // by less than the tolerance, and the fillet's edge picks measured on the body they
            // build: `main-bytes.tsv` holds, for each file `main` saved (whose fingerprint is
            // the record's), its hash with those numbers masked and the numbers themselves.
            match same_but_for_the_pose(&key, &text, columns[0]) {
                Ok(moved) => largest = largest.max(moved),
                Err(why) => { mismatches.push(format!("{key}: {why}")); return; }
            }
        }
        let doc = Document::from_json(&text).unwrap();
        assert_eq!(doc.to_json(), text);
        if split {
            assert!(text.contains("\"version\": 44,"));
            assert!(
                columns[1]
                    .contains("file version 44; this version of Solid reads up to version 42")
            );
        } else {
            assert_eq!(columns.len(), 4);
            assert!(!columns[3].is_empty());
            assert!(!text.contains("\"version\": 44,"));
            let stock = display.row(&doc, 13).unwrap();
            assert_eq!(mask(&doc, &stock), columns[1]);
            let displayed = display.row(&doc, 14).unwrap_or(stock);
            assert!(
                (displayed.volume - columns[2].parse::<f64>().unwrap()).abs() < 1e-6,
                "{key}"
            );
        }
    });
    println!("the 48 saves against the frozen reader's: largest pose move {largest:e}");
    assert!(
        mismatches.is_empty(),
        "{} of 48 saved files differ from those the frozen reader opened: {mismatches:?}",
        mismatches.len()
    );
}

#[test]
fn every_edit_order_keeps_the_frozen_readers_picks() {
    let table = record();
    let mut observed = std::collections::HashMap::new();
    let mut display = DisplayBuild::new();
    let mut regressions = Vec::new();
    orders(|key, doc| {
        let row: Vec<_> = table[key.as_str()].split('\t').collect();
        let (current, volume, error) = observed.entry(doc.to_json()).or_insert_with(|| {
            let stock = display.row(doc, 13).unwrap();
            (mask(doc, &stock), stock.volume, display.row(doc, 14).err())
        });
        let lost = error.as_ref().is_some_and(|e| {
            // "has changed its ends": an edge whose end faces speak against it (N-135).
            e.contains("is gone") || e.contains("stored point") || e.contains("split") || e.contains("has changed its ends")
        });
        if current.len() != 3
            || row[0].len() != 3
            || !current
                .bytes()
                .zip(row[0].bytes())
                .all(|(new, old)| new >= old)
            || lost != current.contains('0')
            || (key.ends_with("-4")
                && (current != "111" || (*volume - stock_volume(100., 18., 8.)).abs() >= 0.001))
        {
            regressions.push(format!("{key}: {current} vs {}, row {error:?}", row[0]));
        }
    });
    assert!(
        regressions.is_empty(),
        "{} of 96 edit steps failed:\n{}",
        regressions.len(),
        regressions.join("\n")
    );
}
