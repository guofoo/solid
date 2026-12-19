//! N-410. Start at a real rim, walk the command tree, and keep a separate
//! ledger of the names. No expected sentence comes from a pick or a recipe.
use super::*;
use solid_engine::{Plane, RepeatKind, RoundDistanceFrom, RoundMeasure};
use solid_model::{Document, HoleSpec, PatternDirection};
use std::collections::{HashMap, HashSet};

const NAMES: &[&str] = &[
    "Locating lugs",
    "Rails (owner removed) East",
    "(owner removed)",
    "Rails (removed) East",
    "(removed)",
    "Rails: East",
    "The \"East\" rail",
    "copy 3",
    "The long rail across the whole of the mounting channel beyond the second stop at the east end",
];

#[derive(Clone)]
struct Row {
    id: ItemId,
    name: String,
    left: bool,
    forgotten: bool,
    kind: &'static str,
    phrase: &'static str,
}

impl Row {
    fn label(&self) -> String {
        if self.left {
            format!("{} (removed)", self.name)
        } else {
            self.name.clone()
        }
    }
}

#[derive(Clone)]
struct Ledger {
    rows: Vec<Row>,
    whole: bool,
    at_pick: String,
}

impl Ledger {
    fn hole(&self) -> String {
        let mut hole = self.rows[1].label();
        if !self.rows[1].forgotten {
            hole.push_str(" at Point 4");
        }
        for row in self.rows[2..].iter().filter(|row| !row.forgotten) {
            hole.push_str(&format!(", {} {}", row.phrase, row.label()));
        }
        hole
    }

    fn edge(&self) -> String {
        let mut top = self.rows[0].label();
        if self.whole && !self.rows[2].forgotten {
            top.push_str(&format!(", copy 3 of {}", self.rows[2].label()));
        }
        format!("edge at {top} top / {} wall", self.hole())
    }

    // An older writer keeps the owners but loses every departed kind.
    // A subsequent removal here can supply a new record of its own.
    fn after_older_save(&self) -> Self {
        let mut book = self.clone();
        for row in &mut book.rows[1..] {
            row.forgotten = row.left;
        }
        book
    }

    fn rim(&self) -> String {
        if self.rows[1..].iter().any(|r| r.left && !r.forgotten) {
            self.edge()
        } else if self.rows[1].left {
            format!("the round rim at {}", self.edge())
        } else {
            format!("the rim of {}", self.hole())
        }
    }

    // The initial edge and its supporting face keep their pick-time
    // descriptions through every edit, including a second loss (N-512).
    fn stored(&self, holder: Holder, slot: usize) -> &str {
        match (holder, slot) {
            (Holder::Dimension(_, _), 0) => {
                assert!(self.whole);
                "the top of Box 1, copy 3 of Linear Pattern 1"
            }
            _ => &self.at_pick,
        }
    }

    fn support(&self) -> String {
        assert!(self.whole && self.rows[2].left);
        if self.rows[2].forgotten {
            return format!("the top of {}", self.rows[0].label());
        }
        format!(
            "the top of {}, copy 3 of {}",
            self.rows[0].label(),
            self.rows[2].label()
        )
    }

    fn failed(&self) -> bool {
        self.rows.iter().any(|r| r.left)
    }

    fn records(&self, repeats: bool, dimension: bool) -> String {
        // All names in this table have the same escaping in Rust debug and JSON.
        let records = |support: bool| {
            let records: Vec<_> = self
                .rows
                .iter()
                .enumerate()
                .filter(|(i, r)| r.left && (!repeats || *i != 0) && (!support || *i == 0 || (self.whole && *i == 2)))
                .map(|(_, r)| {
                    if repeats {
                        format!("[{},{:?},{:?}]", r.id, r.name, r.kind)
                    } else {
                        format!("[{},{:?}]", r.id, r.name)
                    }
                })
                .collect();
            (!records.is_empty()).then(|| format!("[{}]", records.join(",")))
        };
        // A dimension has a second pick, its support. On a whole-body copy
        // the pattern names both the supporting face and the projected rim.
        let support = if dimension { records(true) } else { None };
        support.into_iter().chain(records(false)).collect::<Vec<_>>().join("|")
    }
}

#[derive(Clone, Copy, Debug)]
enum Holder {
    Chamfer(ItemId),
    Dimension(ItemId, u32),
}

/// A 4 mm bore at x = -10. Mirror it about x = 0, step along z,
/// or turn it half a turn about y. The grid steps 18 along x too.
fn drawing(kinds: &[RepeatKind], whole: bool, dimension: bool) -> (Document, Holder, Ledger) {
    let mut d = Document::new();
    let stock = d.add(ShapeKind::Box);
    d.set_shape(
        stock,
        Shape::Box {
            width: 80.,
            height: 10.,
            depth: 60.,
        },
    );
    d.set_position(stock, [0.; 3]);
    let top = 5.;
    let sketch = d.add_sketch_placed(Plane::Xz, [0., top, 0.], [0.; 3]).unwrap();
    for x in [-25., -20., -15., -10.] {
        d.sketch_add_point(sketch, [x, 0.], &[]).unwrap();
    }
    d.sketch_remove_points(sketch, &[1, 2, 3]).unwrap();
    d.rename_row(sketch, "Rails East").unwrap();
    let mut root = d
        .hole_at_sketch_points(stock, sketch, HoleSpec::default(), 4., None)
        .unwrap();
    let row = |id, name: &str, kind, phrase| Row {
        id,
        name: name.into(),
        kind,
        phrase,
        left: false,
        forgotten: false,
    };
    let mut rows = vec![row(stock, "Box 1", "", ""), row(root, "Hole 1", "sketch_points", "")];
    assert_eq!(d.item(root).unwrap().kind.repeat_kind(), RepeatKind::SketchPoints);
    let (mut x, mut z) = (-10., 0.);
    let mut mirrors = 0;
    for &kind in kinds {
        let (name, key, phrase) = match kind {
            RepeatKind::LinearRow => {
                let spacing = if whole { 70. } else { 8. };
                root = d
                    .pattern(
                        root,
                        PatternKind::Linear {
                            axis: Axis::Z,
                            spacing,
                            count: 3,
                        },
                    )
                    .unwrap();
                if whole {
                    assert!(d.set_whole_body(root, true));
                }
                z += 2. * spacing;
                ("Linear Pattern 1", "linear_row", "copy 3 of")
            }
            RepeatKind::LinearGrid => {
                root = d
                    .pattern(
                        root,
                        PatternKind::LinearGrid {
                            axis: Some(Axis::X),
                            spacing: 18.,
                            count: 2,
                            second: PatternDirection {
                                axis: Axis::Z,
                                spacing: 8.,
                                count: 2,
                            },
                        },
                    )
                    .unwrap();
                x += 18.;
                z += 8.;
                ("Linear Pattern 1", "linear_grid", "the copy in row 2, column 2 of")
            }
            RepeatKind::Mirror => {
                mirrors += 1;
                if mirrors == 1 {
                    root = d.mirror_with_mode(root, Plane3::Yz, 0., true, false).unwrap();
                    x = -x;
                    ("Mirror 1", "mirror", "the copy of")
                } else {
                    root = d.mirror_with_mode(root, Plane3::Xy, -4., true, false).unwrap();
                    z = -8. - z;
                    ("Mirror 2", "mirror", "the copy of")
                }
            }
            RepeatKind::Circular => {
                root = d
                    .pattern(
                        root,
                        PatternKind::Circular {
                            axis: Axis::Y,
                            center: [0.; 3],
                            angle: 180.,
                            count: 2,
                        },
                    )
                    .unwrap();
                x = -x;
                ("Circular Pattern 1", "circular", "copy 2 of")
            }
            RepeatKind::Uncounted | RepeatKind::SketchPoints => unreachable!(),
        };
        assert_eq!(d.item(root).unwrap().kind.repeat_kind(), kind);
        rows.push(row(root, name, key, phrase));
    }
    let mut engine = MeshEngine::new();
    let body = engine.build(&d.tagged_solid_of(root).unwrap()).unwrap();
    let at = [x - 2., top, z];
    let edge = body
        .edge_name(body.edge_at(at).expect("the bore rim") as usize)
        .unwrap();
    let holder = if dimension {
        // Keep the support on the stock even for the second mirror at z = -24.
        let support_z = if z < 0. { 0. } else { z - 12. };
        let face = body.face_at([0., top, support_z], [0., 1., 0.]).unwrap();
        let (name, grid, plane) = body.sketch_support(face as usize).unwrap();
        let frame = body.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let id = d.add_sketch(plane);
        d.attach_sketch(id, root, name, grid, plane, (frame.position, frame.rotation))
            .unwrap();
        let mesh = engine.build(&d.sketch_plane_query(id).unwrap()).unwrap();
        let rim = mesh
            .sketch_edges
            .iter()
            .find(|e| e.boundary && e.name.faces == edge.faces)
            .expect("projected rim");
        let [u, v] = rim.curve.unwrap().center().unwrap();
        let p = d.sketch_add_point(id, [u + 9., v], &[]).unwrap();
        let label = d
            .edit_on_part(id, None, |doc| {
                let curve = doc.convert_edges(id, std::slice::from_ref(rim), true)?[0];
                let c = doc
                    .sketch_geometry(id)
                    .unwrap()
                    .dimension_to_round(RoundDistanceFrom::Point(p), curve, RoundMeasure::Centre)
                    .unwrap();
                doc.sketch_constrain_dimension(id, c, None)
            })
            .unwrap();
        Holder::Dimension(id, label)
    } else {
        let id = d.chamfer(root, 0.5, vec![at]).unwrap();
        d.set_pick_names(id, vec![Some(edge)]);
        Holder::Chamfer(id)
    };
    let mut book = Ledger {
        rows,
        whole,
        at_pick: String::new(),
    };
    book.at_pick = book.edge();
    (d, holder, book)
}

fn panel(doc: &Document, id: ItemId, engine: &mut MeshEngine) -> [String; 4] {
    let mut s = State::default();
    s.doc = doc.build_snapshot();
    let history = s.doc.build_history(id, engine, &|| false).unwrap();
    let view = history.rows[&id]
        .mesh
        .as_ref()
        .map(|m| std::sync::Arc::new(crate::replies::view_mesh(m)));
    s.install_history(crate::history::EvaluatedPart {
        document: 0,
        revision: s.doc.revision(),
        root: id,
        history,
        view,
    });
    let caption = s
        .tree_rows()
        .into_iter()
        .find(|r| r.id == id && !r.heading)
        .unwrap()
        .name;
    let edges = s.doc.finish_edges(id).unwrap();
    let input = s.finish_input_mesh(id, edges.input);
    [
        s.build_failure(id).map(|e| e.message).unwrap_or_default(),
        caption,
        s.failure_text(id).unwrap_or_default(),
        edges.stored_words(input.as_deref(), s.finish_answer(id)),
    ]
}

fn expected(book: &Ledger) -> [String; 4] {
    expected_edge(&book.edge(), book.failed())
}

fn expected_edge(edge: &str, failed: bool) -> [String; 4] {
    let line = format!("1 edge picked: {edge}");
    if !failed {
        return [String::new(), "Chamfer 1".into(), String::new(), line];
    }
    let why = format!("Chamfer 1: {edge} is gone. The saved pick needs a replacement.");
    let properties = format!(
        "{why} Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick"
    );
    [
        why,
        "Chamfer 1 (failed)".into(),
        properties,
        format!("{line}. How far Chamfer 1 runs on round the edges tangent to it is not known while Chamfer 1 fails"),
    ]
}

#[derive(Default)]
struct Table {
    cells: usize,
    wrong: usize,
    examples: Vec<String>,
    events: [usize; 4],
    cache: HashMap<String, [String; 4]>,
}

impl Table {
    fn compare(&mut self, at: &str, field: &str, got: &str, want: &str) {
        self.cells += 1;
        if got != want {
            self.wrong += 1;
            if self.examples.len() < 8 {
                self.examples.push(format!("{at} {field}: {got:?}, expected {want:?}"));
            }
        }
    }

    fn read(
        &mut self,
        d: &Document,
        holder: Holder,
        book: &Ledger,
        at: &str,
        engine: &mut MeshEngine,
        files: &mut Files,
    ) {
        let file = d.to_json();
        files.check(d, &file, holder, book, at, engine);
        // Compare the entire arrays of every pick on the drawing,
        // including the absence of a key before a loss.
        for (key, repeats) in [("removed_owners", false), ("removed_repeats", true)] {
            let found = file
                .split(&format!("\"{key}\":"))
                .skip(1)
                .map(|s| s.split_inclusive("]]").next().unwrap())
                .collect::<Vec<_>>()
                .join("|");
            self.compare(
                at,
                key,
                &found,
                &book.records(repeats, matches!(holder, Holder::Dimension(..))),
            );
        }
        let (id, slot) = match holder {
            Holder::Dimension(id, label) => {
                let rim = book.rim();
                self.compare(
                    at,
                    "dimension",
                    &d.sketch_constraint_name(id, label).unwrap_or_default(),
                    &format!("Distance Point 1 to the centre of {rim} = 9 mm"),
                );
                (id, 1)
            }
            Holder::Chamfer(id) => {
                // Reuse a build only for identical complete files. Still walk every
                // edit, Undo and Redo and actually reopen each file.
                let got = self.cache.entry(file).or_insert_with(|| panel(d, id, engine)).clone();
                for ((field, actual), want) in ["notice", "caption", "Properties", "picked edge"]
                    .into_iter()
                    .zip(got)
                    .zip(expected(book))
                {
                    self.compare(at, field, &actual, &want);
                }
                (id, 0)
            }
        };
        let pick = d.item(id).unwrap().pick_names[slot].as_ref().unwrap();
        self.compare(at, "stored", &pick.description, &book.at_pick);
        self.compare(at, "pick", &d.pick_description(pick), &book.edge());
    }

    fn walk(
        &mut self,
        doc: &Document,
        holder: Holder,
        book: &Ledger,
        name: &str,
        depth: usize,
        path: &str,
        engine: &mut MeshEngine,
        files: &mut Files,
    ) {
        if depth == 4 {
            return;
        }
        for (i, row) in book.rows.iter().enumerate().filter(|(_, r)| !r.left) {
            for action in ["rename", "release", "delete"] {
                let mut d = doc.build_snapshot();
                let mut next = book.clone();
                let change = &mut next.rows[i];
                match action {
                    "rename" => {
                        let new = if row.name == name || book.rows.iter().any(|r| !r.left && r.name == name) {
                            format!("{name} {i}-{depth}")
                        } else {
                            name.to_owned()
                        };
                        d.rename_row(row.id, &new).unwrap();
                        change.name = new;
                    }
                    _ => {
                        let accepted = if action == "release" {
                            d.release(row.id)
                        } else {
                            d.delete_rows(&[row.id], &HashSet::new()).is_ok()
                        };
                        if !accepted {
                            continue;
                        }
                        assert!(d.item(row.id).is_none());
                        change.left = true;
                    }
                }
                self.events[depth] += 1;
                let path = format!("{path} {action} {}", row.id);
                self.read(&d, holder, &next, &path, engine, files);
                assert!(d.undo());
                self.read(&d, holder, book, &format!("{path} Undo"), engine, files);
                assert!(d.redo());
                self.read(&d, holder, &next, &format!("{path} Redo"), engine, files);
                let file = d.to_json();
                let back = Document::from_json(&file).unwrap();
                files.prefixes += 1;
                files.bad_prefixes += usize::from(files.bad_files.contains(&file));
                self.read(&back, holder, &next, &format!("{path} reopened"), engine, files);
                self.walk(&d, holder, &next, name, depth + 1, &path, engine, files);
            }
        }
    }
}

#[test]
fn every_order_of_renames_and_losses_speaks_from_the_rows() {
    use RepeatKind::*;
    let mut cases: Vec<_> = RepeatKind::ALL
        .into_iter()
        .filter_map(|kind| match kind {
            Uncounted => None, // No repeat command.
            SketchPoints => Some((vec![], false)),
            LinearRow | LinearGrid | Circular | Mirror => Some((vec![kind], false)),
        })
        .collect();
    cases.extend([
        (vec![LinearRow, Mirror], false),
        (vec![Mirror, LinearRow], false),
        (vec![LinearRow], true),
    ]);
    let mut files = Files::new();
    let mut total = Table::default();
    for (kinds, whole) in cases {
        for dimension in [false, true] {
            let (doc, holder, book) = drawing(&kinds, whole, dimension);
            let mut engine = MeshEngine::new();
            for &name in NAMES {
                let path = format!("{kinds:?}, whole {whole}, {holder:?}, {name:?}");
                let mut t = Table::default();
                t.walk(&doc, holder, &book, name, 0, &path, &mut engine, &mut files);
                println!("{path}: {:?} events, {} of {} wrong", t.events, t.wrong, t.cells);
                assert!(t.events.iter().all(|&n| n > 0));
                if name == NAMES[0] && t.wrong > 0 {
                    println!("{}", t.examples.join("\n"));
                }
                total.cells += t.cells;
                total.wrong += t.wrong;
                total.examples.extend(t.examples);
            }
        }
    }
    files.finish();
    assert_eq!(
        total.wrong,
        0,
        "{} of {} cells wrong:\n{}",
        total.wrong,
        total.cells,
        total.examples.join("\n")
    );
}

// Every distinct state in the walk goes through the real disk writer twice.
// Compare the in-memory names separately: an unchanged file can reuse its
// original bytes even if a reader accidentally forgot part of a pick.
struct Files {
    dir: crate::tests::temp_place::TempPlace,
    seen: HashSet<String>,
    bad_files: HashSet<String>,
    prefixes: usize,
    bad_prefixes: usize,
    described: usize,
    written: Table,
    returned: Table,
    returns: usize,
}

impl Files {
    fn new() -> Self {
        Self {
            dir: crate::tests::temp_place::TempPlace::new("copy-records"),
            seen: HashSet::new(),
            bad_files: HashSet::new(),
            prefixes: 0,
            bad_prefixes: 0,
            described: 0,
            written: Table::default(),
            returned: Table::default(),
            returns: 0,
        }
    }

    fn check(&mut self, d: &Document, file: &str, holder: Holder, book: &Ledger, at: &str, engine: &mut MeshEngine) {
        if self.seen.contains(file) {
            return;
        }
        self.seen.insert(file.to_string());
        let before = self.written.wrong + self.returned.wrong;
        self.check_new(d, file, holder, book, at, engine);
        if self.written.wrong + self.returned.wrong != before {
            self.bad_files.insert(file.to_owned());
        }
    }

    fn check_new(
        &mut self,
        d: &Document,
        file: &str,
        holder: Holder,
        book: &Ledger,
        at: &str,
        engine: &mut MeshEngine,
    ) {
        let path = self.dir.join("state.solid");
        d.prepare_save(&path).unwrap().write().unwrap();
        let mut back = Document::open(&path).unwrap();
        self.written.compare(
            at,
            "opening",
            &format!("{:?} {:?}", back.open_notes(), back.unknown_fields()),
            "[] None",
        );
        let bytes = std::fs::read_to_string(&path).unwrap();
        self.written.compare(at, "first save", &bytes, file);
        let mut same = true;
        for item in d.items() {
            for (slot, name) in item.pick_names.iter().enumerate() {
                let Some(pick) = name else { continue };
                if pick.removed_repeats.is_empty() {
                    continue;
                }
                self.described += 1;
                let words = match (holder, slot) {
                    (Holder::Dimension(_, _), 0) => book.support(),
                    _ => book.edge(),
                };
                let shown = d.pick_description(pick);
                self.written.compare(at, "shown at Save", &shown, &words);
                let saved = back.item(item.id).unwrap().pick_names[slot].as_ref().unwrap();
                self.written
                    .compare(at, "description on disk", &saved.description, book.stored(holder, slot));
            }
            same &= back
                .item(item.id)
                .is_some_and(|other| item.pick_names == other.pick_names);
        }
        self.written
            .compare(at, "pick records", if same { "equal" } else { "changed" }, "equal");
        back.save(&path).unwrap();
        self.written
            .compare(at, "second save", &std::fs::read_to_string(&path).unwrap(), file);

        let records = book.records(true, matches!(holder, Holder::Dimension(..)));
        if records.is_empty() {
            return;
        }
        self.returns += 1;
        let mut old = bytes;
        for array in records.split('|') {
            old = old.replacen(&format!(",\"removed_repeats\":{array}"), "", 1);
        }
        assert!(!old.contains("\"removed_repeats\""));
        let returned = Document::from_json(&old).unwrap();
        self.returned.compare(at, "older Save", &returned.to_json(), &old);
        let older = book.after_older_save();
        for item in d.items() {
            for (slot, name) in item.pick_names.iter().enumerate() {
                let Some(pick) = name else { continue };
                if pick.removed_repeats.is_empty() {
                    continue;
                }
                let after = returned.item(item.id).unwrap().pick_names[slot].as_ref().unwrap();
                self.returned
                    .compare(at, "returned description", &after.description, book.stored(holder, slot));
                let expected = match (holder, slot) {
                    (Holder::Dimension(_, _), 0) => older.support(),
                    _ => older.edge(),
                };
                self.returned
                    .compare(at, "shown on return", &returned.pick_description(after), &expected);
            }
        }
        read_return(&mut self.returned, &returned, holder, &older, at, engine);
    }

    fn finish(&self) {
        println!(
            "{}/{} prefixes and {}/{} distinct files wrong, {} recorded picks",
            self.bad_prefixes,
            self.prefixes,
            self.bad_files.len(),
            self.seen.len(),
            self.described
        );
        println!(
            "{} distinct files, {} returns, written {}/{}, returned {}/{} wrong",
            self.seen.len(),
            self.returns,
            self.written.wrong,
            self.written.cells,
            self.returned.wrong,
            self.returned.cells
        );
        assert_eq!(
            self.written.wrong + self.returned.wrong,
            0,
            "{}\n{}",
            self.written.examples.join("\n"),
            self.returned.examples.join("\n")
        );
    }
}

fn read_return(t: &mut Table, d: &Document, holder: Holder, book: &Ledger, at: &str, engine: &mut MeshEngine) {
    let (id, slot) = match holder {
        Holder::Chamfer(id) => {
            // Rebuild the returned file. Never reuse the pre-return answer.
            for ((field, got), want) in ["notice", "caption", "Properties", "picked edge"]
                .into_iter()
                .zip(panel(d, id, engine))
                .zip(expected_edge(&book.edge(), true))
            {
                t.compare(at, field, &got, &want);
            }
            (id, 0)
        }
        Holder::Dimension(id, label) => {
            t.compare(
                at,
                "dimension",
                &d.sketch_constraint_name(id, label).unwrap_or_default(),
                &format!("Distance Point 1 to the centre of {} = 9 mm", book.rim()),
            );
            (id, 1)
        }
    };
    let pick = d.item(id).unwrap().pick_names[slot].as_ref().unwrap();
    t.compare(at, "raw description", &pick.description, &book.at_pick);
    t.compare(at, "returned pick", &d.pick_description(pick), &book.edge());
}

#[test]
fn an_older_save_drops_only_the_departed_kinds_through_a_rename_and_another_loss() {
    use RepeatKind::*;
    let mut t = Table::default();
    let mut engine = MeshEngine::new();
    for kinds in [&[LinearRow, Mirror][..], &[Mirror, LinearRow], &[LinearRow]] {
        let whole = kinds.len() == 1;
        for dimension in [false, true] {
            let (start, holder, initial) = drawing(kinds, whole, dimension);
            let first = if whole { 1 } else { 3 };
            for &label in NAMES {
                let mut book = initial.clone();
                let mut d = start.build_snapshot();
                let row = &mut book.rows[first];
                d.rename_row(row.id, label).unwrap();
                row.name = label.into();
                row.left = true;
                assert!(d.release(row.id));
                let mut old = d.to_json();
                for array in book.records(true, dimension).split('|') {
                    old = old.replacen(&format!(",\"removed_repeats\":{array}"), "", 1);
                }
                assert!(!old.contains("\"removed_repeats\""));
                let mut back = Document::from_json(&old).unwrap();
                let mut older = book.after_older_save();
                let id = book.rows[2].id;
                back.rename_row(id, "New row name").unwrap();
                older.rows[2].name = "New row name".into();
                read_return(&mut t, &back, holder, &older, "rename", &mut engine);
                assert!(back.release(id));
                older.rows[2].left = true;
                read_return(&mut t, &back, holder, &older, "later loss", &mut engine);
                let twice = Document::from_json(&back.to_json()).unwrap();
                read_return(&mut t, &twice, holder, &older, "reopened", &mut engine);
            }
        }
    }
    assert_eq!(t.cells, 3 * 9 * 3 * (6 + 3));
    assert_eq!(
        t.wrong,
        0,
        "{} of {} wrong\n{}",
        t.wrong,
        t.cells,
        t.examples.join("\n")
    );
}

#[test]
fn three_repeats_and_a_mirror_of_a_mirror() {
    use RepeatKind::*;
    let mut files = Files::new();
    let mut engine = MeshEngine::new();
    let mut t = Table::default();
    for kinds in [&[LinearRow, Mirror, Mirror][..], &[Mirror, Mirror]] {
        for dimension in [false, true] {
            let (mut d, holder, mut book) = drawing(kinds, false, dimension);
            for i in (2..book.rows.len()).rev() {
                let id = book.rows[i].id;
                let before = book.clone();
                assert!(d.release(id));
                book.rows[i].left = true;
                t.read(&d, holder, &book, "outer loss", &mut engine, &mut files);
                assert!(d.undo());
                t.read(&d, holder, &before, "Undo", &mut engine, &mut files);
                assert!(d.redo());
                t.read(&d, holder, &book, "Redo", &mut engine, &mut files);
                d = Document::from_json(&d.to_json()).unwrap();
                t.read(&d, holder, &book, "reopened", &mut engine, &mut files);
            }
        }
    }
    println!("{} of {} nested readings wrong", t.wrong, t.cells);
    files.finish();
    assert_eq!(
        t.wrong,
        0,
        "{} of {} wrong\n{}",
        t.wrong,
        t.cells,
        t.examples.join("\n")
    );
}

#[test]
fn an_original_and_a_copy_on_the_same_finish_keep_separate_records() {
    let (mut d, holder, book) = drawing(&[RepeatKind::LinearRow, RepeatKind::Mirror], false, false);
    let Holder::Chamfer(id) = holder else { unreachable!() };
    let mirror = book.rows[3].id;
    let row = book.rows[2].id;
    let body = MeshEngine::new().build(&d.tagged_solid_of(mirror).unwrap()).unwrap();
    let points = vec![[-12., 5., 16.], [8., 5., 16.]];
    let picks = points
        .iter()
        .map(|&p| body.edge_name(body.edge_at(p).unwrap() as usize))
        .collect();
    assert!(d.apply_repick(id, &solid_model::FinishPick::Edges(points), picks));
    let dir = crate::tests::temp_place::TempPlace::new("original-and-copy");
    let path = dir.join("pair.solid");
    for (index, target) in [mirror, row].into_iter().enumerate() {
        assert!(d.release(target));
        let linear = if index == 0 {
            "Linear Pattern 1"
        } else {
            "Linear Pattern 1 (removed)"
        };
        let first = format!("edge at Box 1 top / Hole 1 at Point 4, copy 3 of {linear} wall");
        let second =
            format!("edge at Box 1 top / Hole 1 at Point 4, copy 3 of {linear}, the copy of Mirror 1 (removed) wall");
        d.save(&path).unwrap();
        let before = d.to_json();
        d = Document::open(&path).unwrap();
        assert!(d.open_notes().is_empty());
        d.save(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
        let picks = &d.item(id).unwrap().pick_names;
        assert_eq!(picks.len(), 2);
        for (slot, want) in [first, second].into_iter().enumerate() {
            let pick = picks[slot].as_ref().unwrap();
            assert_eq!(d.pick_description(pick), want);
            assert_eq!(pick.removed_repeats.contains_key(&mirror), slot == 1);
            assert_eq!(pick.removed_repeats.contains_key(&row), index == 1);
        }
    }
}

// BP's two reflected supports. A mirror in the Top plane turns a
// generating bottom into the picked top, and the other way round.
#[test]
fn a_mirrored_sketch_keeps_the_picked_side_through_removal_and_an_older_save() {
    let dir = crate::tests::temp_place::TempPlace::new("mirror-side");
    let path = dir.join("support.solid");
    let mut t = Table::default();
    for (y, side, first, removed, returned) in [
        (
            50.,
            1.,
            "the top of Box 1, the copy of Mirror 1",
            "the top of Box 1, the copy of Mirror 1 (removed)",
            "the top of Box 1",
        ),
        (
            -50.,
            -1.,
            "the bottom of Box 1, the copy of Mirror 1",
            "the bottom of Box 1, the copy of Mirror 1 (removed)",
            "the bottom of Box 1",
        ),
    ] {
        let mut state = State::default();
        let d = &mut state.doc;
        let stock = d.add(ShapeKind::Box);
        d.set_position(stock, [0., -40. * side, 0.]);
        let mirror = d.mirror_with_mode(stock, Plane3::Xz, 0., true, true).unwrap();
        let mesh = MeshEngine::new().build(&d.tagged_solid_of(mirror).unwrap()).unwrap();
        let face = mesh.face_at([0., y, 0.], [0., side, 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let id = d.add_sketch(plane);
        d.attach_sketch(id, mirror, name, grid, plane, (frame.position, frame.rotation))
            .unwrap();
        d.try_sketch_add(
            id,
            solid_engine::Outline::Circle {
                center: [0.; 2],
                radius: 4.,
            },
        )
        .unwrap();
        for (stage, text, heading) in [
            ("picked", first, first),
            ("removed", first, removed),
            ("undo", first, first),
            ("redo", first, removed),
            ("returned", first, returned),
        ] {
            let d = &mut state.doc;
            match stage {
                "removed" => assert!(d.release(mirror)),
                "undo" => assert!(d.undo()),
                "redo" => assert!(d.redo()),
                "returned" => {
                    let key = r#","removed_repeats":[[2,"Mirror 1","mirror"]]"#;
                    let bytes = std::fs::read_to_string(&path).unwrap();
                    assert_eq!(bytes.matches(key).count(), 1);
                    *d = Document::from_json(&bytes.replace(key, "")).unwrap();
                }
                _ => (),
            }
            let at = format!("Y={y} {stage}");
            t.compare(
                &at,
                "stored",
                &d.item(id).unwrap().pick_names[0].as_ref().unwrap().description,
                text,
            );
            d.save(&path).unwrap();
            let bytes = std::fs::read_to_string(&path).unwrap();
            let mut back = Document::open(&path).unwrap();
            t.compare(
                &at,
                "file",
                &back.item(id).unwrap().pick_names[0].as_ref().unwrap().description,
                text,
            );
            back.save(&path).unwrap();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), bytes);
            t.compare(
                &at,
                "heading",
                &state.size_heading(state.doc.item(id).unwrap()),
                &format!("Sketch on {heading}"),
            );
        }
    }
    assert_eq!(t.cells, 30);
    assert_eq!(
        t.wrong,
        0,
        "{} of {} wrong\n{}",
        t.wrong,
        t.cells,
        t.examples.join("\n")
    );
}
