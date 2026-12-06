//! seedoff, ruling 2: a feature repeat with nothing to repeat (its seed, or a row below it, is
//! switched off) reads its bare name in the tree, and no status after the Suppress claims a cut,
//! an addition or a count it did not make. The status begins with the receipt (N-116).
//! Unsuppress gives back the rows' words and the saved file's bytes. On `main` the reviewer's
//! enclosure read "Mirror 2 (2 of 2 cut)" and "Hole 1 suppressed. Mirror 2: 2 of 2 holes cut".
use super::*;
use solid_engine::FacePick;
use solid_model::{Axis, CombineMode, PatternKind, Plane3, Shape, ShapeKind};

const ENCLOSURE: &str = include_str!("../../../../crates/model/tests/seed_off/enclosure-utn.solid");

/// A block with a Hole and its Linear Pattern under the seed (so a repeat that took the top of
/// its stock would have something to take), the seed, and two Mirrors of it.
fn block(seed: &str) -> (String, [ItemId; 3]) {
    let mut doc = Document::default();
    let block = doc.add(ShapeKind::Box);
    doc.set_shape(block, Shape::Box { width: 80., height: 20., depth: 40. });
    doc.set_position(block, [0.; 3]);
    let under = doc.hole(block, 6., Some(5.), FacePick { point: [-30., 10., -12.], normal: [0., 1., 0.] }).unwrap();
    let under = doc.pattern(under, PatternKind::Linear { axis: Axis::X, spacing: 8., count: 2 }).unwrap();
    let tool = |doc: &mut Document, y: f64| {
        let tool = doc.add(ShapeKind::Box);
        doc.set_shape(tool, Shape::Box { width: 10., height: 8., depth: 10. });
        doc.set_position(tool, [20., y, 10.]);
        tool
    };
    let seed = match seed {
        "Cut" => { let t = tool(&mut doc, 6.); doc.combine(CombineMode::Cut, &[under, t]).unwrap() }
        "Union" => { let t = tool(&mut doc, 14.); doc.combine(CombineMode::Union, &[under, t]).unwrap() }
        _ => doc.hole(under, 4., Some(6.), FacePick { point: [20., 10., 10.], normal: [0., 1., 0.] }).unwrap(),
    };
    let first = doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false).unwrap();
    let second = doc.mirror_with_mode(first, Plane3::Xy, 0., true, false).unwrap();
    (doc.to_json(), [seed, first, second])
}

fn row<'a>(rows: &'a [String], name: &str) -> &'a str {
    rows.iter().find(|r| r.split(" (").next() == Some(name)).unwrap_or_else(|| panic!("no row {name}: {rows:?}"))
}

/// Suppress one row of the chain and back: what the window says each time.
fn suppress_and_back(file: &str, chain: [ItemId; 3], off: usize, made_here: bool) {
    let (mut cx, mut app) = opened(file);
    // The first edit of a document made without lasting picks gives its Holes theirs; make it
    // first, so that the bytes compared are the bytes this edit leaves.
    if made_here {
        app.s.doc.set_suppressed(chain[off], true);
        app.document_changed(&mut cx);
        round(&mut app, &mut cx);
        app.s.doc.set_suppressed(chain[off], false);
        app.document_changed(&mut cx);
        round(&mut app, &mut cx);
    }
    let names: Vec<String> = chain.iter().map(|&id| app.s.doc.item(id).unwrap().name.clone()).collect();
    let before: Vec<String> = app.s.tree_rows().into_iter().map(|r| r.name).collect();
    let saved = app.s.doc.to_json();
    app.pick(&mut cx, Some(chain[off]), false);
    app.command(&mut cx, Command::Suppress(true));
    let seen = round(&mut app, &mut cx);
    let what = format!("{} off", names[off]);
    // Nothing is said of a repeat that repeats nothing, and no copies are said to add or remove
    // no material. (A live row under the seed may still have its own true count said.)
    for (status, _) in &seen {
        let mut claims: Vec<String> = names[off + 1..].iter().map(|name| format!("{name}:")).collect();
        claims.extend(["no additional material".into(), "A copy".into()]);
        for claim in claims {
            assert!(!status.contains(&claim), "{what}: the status says \"{claim}\": {status}\n{seen:#?}");
        }
    }
    let (status, rows) = seen.last().unwrap();
    assert!(status.starts_with(&format!("{} suppressed", names[off])), "{what}: {status}");
    assert_eq!(row(rows, &names[off]), format!("{} (suppressed)", names[off]), "{what}");
    for name in &names[off + 1..] {
        assert_eq!(row(rows, name), name.as_str(), "{what}: {name} has nothing to repeat\n{seen:#?}");
    }
    app.pick(&mut cx, Some(chain[off]), false);
    app.command(&mut cx, Command::Suppress(false));
    let seen = round(&mut app, &mut cx);
    let after: Vec<String> = seen.last().unwrap().1.clone();
    assert_eq!(after, before, "{what}, and back on");
    assert_eq!(app.s.doc.to_json(), saved, "{what}, and back on: the file");
}

#[test]
fn a_repeat_with_nothing_to_repeat_reads_its_bare_name_and_claims_no_cut() {
    for off in [0, 1] { suppress_and_back(ENCLOSURE, [8, 9, 10], off, false); }
    for seed in ["Hole", "Cut", "Union"] {
        let (file, chain) = block(seed);
        for off in [0, 1] { suppress_and_back(&file, chain, off, true); }
    }
}
