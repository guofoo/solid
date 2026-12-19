//! N-421. The optional words must not decide which body is built. Compare
//! the whole history to that of the same part with just this key absent.
use super::*;
use std::path::Path;

fn note(name: &str) -> String {
    format!("{name} has a removed repeat record that could not be used. Save will leave it out")
}

#[derive(Debug, PartialEq)]
struct Body {
    root: ItemId,
    row: ItemId,
    failed: bool,
    waiting: Option<ItemId>,
    mesh: Option<(bool, String)>,
}

fn bodies(d: &Document) -> Vec<Body> {
    let mut rows = Vec::new();
    for root in d.items().iter().filter(|i| i.is_body() && d.parent_of(i.id).is_none()) {
        let history = d.build_history(root.id, &mut MeshEngine::new(), &|| false).unwrap();
        for (row, built) in history.rows {
            rows.push(Body {
                root: root.id,
                row,
                failed: built.failure.is_some(),
                waiting: built.waiting_for,
                mesh: built.mesh.map(|m| (m.exact, format!("{:.7}", m.volume))),
            });
        }
    }
    rows.sort_by_key(|r| (r.root, r.row));
    rows
}

fn save_again(d: &Document, path: &Path) -> Result<Document, String> {
    d.prepare_save(path)?.write()?;
    let mut back = Document::open(path)?;
    let first = std::fs::read(path).unwrap();
    if !back.open_notes().is_empty() || back.unknown_fields().is_some() {
        return Err(format!("reopen: {:?} {:?}", back.open_notes(), back.unknown_fields()));
    }
    back.save(path)?;
    if std::fs::read(path).unwrap() != first {
        return Err("bytes changed after reopen".into());
    }
    Ok(back)
}

fn check<T: std::fmt::Debug + PartialEq>(cell: &str, got: T, want: T, faults: &mut Vec<String>) {
    if got != want {
        faults.push(format!("{cell}: {got:?}, expected {want:?}"));
    }
}

// A cell is a complete open, save and reopen, including all readings.
// An unreadable part is a failed cell too. Continue to count the other cells.
fn read_cell(
    holder: Holder,
    id: ItemId,
    raw: &str,
    control: &str,
    expected: &Document,
    words: &str,
    path: &Path,
) -> Result<(), String> {
    let base = Document::from_json(control)?;
    let before = bodies(&base);
    let d = Document::from_json(raw)?;
    let mut faults = vec![];
    let name = &base.item(id).unwrap().name;
    check("opening", d.open_notes(), &[note(name)], &mut faults);
    check("unknown", d.unknown_fields(), None::<&str>, &mut faults);
    let mut read = |stage: &str, doc: &Document| {
        let got = &doc.item(id).unwrap().pick_names;
        let want = &expected.item(id).unwrap().pick_names;
        if got != want {
            faults.push(format!("{stage} changed the pick: {got:?}, expected {want:?}"));
        }
        check("bodies", &bodies(doc), &before, &mut faults);
        check("Properties", shown(doc, id).as_deref(), Some(words), &mut faults);
        check("notice", notices(doc), failure(holder, words, false), &mut faults);
    };
    read("opened", &d);
    match save_again(&d, path) {
        Ok(back) => read("saved", &back),
        Err(e) => faults.push(e),
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(faults.join("\n"))
    }
}

#[test]
fn bad_entries_leave_the_named_pick_and_every_body_alone() {
    let dir = temp_place::TempPlace::new("repeat-records");
    let path = dir.join("copy.solid");
    let mut cells = 0;
    let mut wrong = vec![];
    for &holder in Holder::ALL {
        let (mut d, repeat, id) = made(Repeat::Grid, holder, Saved::RenamedSince);
        assert_eq!(repeat, 3);
        assert!(d.release(repeat));
        let words = removed_words(Repeat::Grid, holder, "Locating lugs", Way::RemoveFeature);
        let picked = picked_words(Repeat::Grid, holder, Saved::RenamedSince);
        let text = d.to_json();
        assert!(text.contains(&picked));
        let valid = r#"[3,"Locating lugs","linear_grid"]"#;
        let key = format!(r#","removed_repeats":[{valid}]"#);
        assert_eq!(text.matches(&key).count(), 1);
        let bare = text.replace(&key, "");
        let owner = r#","removed_owners":[[3,"Locating lugs"]]"#;
        assert_eq!(bare.matches(owner).count(), 1);
        let extra = r#","removed_owners":[[3,"Locating lugs"],[99,"Stray"]]"#;
        let live = r#","removed_owners":[[3,"Locating lugs"],[2,"Extrude 1"]]"#;
        let stray = r#"[99,"Stray","mirror"]"#;
        // For the mixed lists the stale description proves the good
        // record, wherever it stands, is doing the talking.
        let mut variants = vec![
            ("unknown", owner, r#"[[3,"Locating lugs","spiral"]]"#.into(), false),
            ("name", owner, r#"[[3,"Different","linear_grid"]]"#.into(), false),
            ("unlisted", owner, r#"[[99,"Stray","mirror"]]"#.into(), false),
            ("no owner", "", format!("[{valid}]"), false),
            ("duplicate", owner, format!("[{valid},{valid}]"), false),
            ("short", owner, r#"[[3,"Locating lugs"]]"#.into(), false),
            ("long", owner, r#"[[3,"Locating lugs","linear_grid",0]]"#.into(), false),
            ("string", owner, r#""none""#.into(), false),
            ("live", live, r#"[[2,"Extrude 1","mirror"]]"#.into(), false),
            ("not a slot", extra, format!("[{stray}]"), false),
            ("bad then good", extra, format!("[{stray},{valid}]"), true),
            ("good then bad", extra, format!("[{valid},{stray}]"), true),
            ("broken neighbour", owner, format!("[null,{valid}]"), true),
        ];
        // A readable ID disqualifies the other entry even when the
        // malformed neighbour could never supply a kind (N-435).
        for triple in [valid, r#"[3,"Locating lugs","sketch_points"]"#] {
            for broken in [
                r#"[3,"Locating lugs"]"#,
                r#"[3,"Locating lugs","linear_grid",0]"#,
                "3",
                "[3]",
            ] {
                for (first, second) in [(triple, broken), (broken, triple)] {
                    variants.push(("mixed duplicate", owner, format!("[{first},{second}]"), false));
                }
            }
        }
        for (case, owners, bad, keep) in variants {
            let mut control = bare.replace(owner, owners);
            if keep {
                control = control.replace(&picked, "stale sentence");
            }
            let insert =
                |value: &str| control.replacen(r#""faces":"#, &format!(r#""removed_repeats":{value},"faces":"#), 1);
            let raw = insert(&bad);
            let good = if keep {
                insert(&format!("[{valid}]"))
            } else {
                control.clone()
            };
            let expected = Document::from_json(&good).unwrap();
            let said = if keep {
                words.as_str()
            } else if holder.edge() {
                "Extrude 1 edge (Line 2 / end)"
            } else {
                "the end of Extrude 1"
            };
            cells += 1;
            if let Err(e) = read_cell(holder, id, &raw, &control, &expected, said, &path) {
                wrong.push(format!("{holder:?} {case} {bad}: {e}"));
            }
        }
    }
    assert_eq!(cells, Holder::ALL.len() * (13 + 2 * 4 * 2));
    println!("{} of {cells} drawings wrong", wrong.len());
    assert!(
        wrong.is_empty(),
        "{} of {cells} drawings wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_bad_kind_cannot_move_a_chamfer_to_the_other_bore() {
    let dir = temp_place::TempPlace::new("bore-record");
    let bare = include_str!("hit-head-absent-in.solid.unchecked");
    let bad = include_str!("hit-head-bogus-in.solid.unchecked");
    let base = Document::from_json(bare).unwrap();
    let rows = bodies(&base);
    let chamfer = rows.iter().find(|row| row.row == 5).unwrap();
    assert!(chamfer.failed);
    let volume = chamfer.mesh.as_ref().unwrap();
    assert!(volume.0);
    assert_eq!(format!("{:.3}", volume.1.parse::<f64>().unwrap()), "47849.204");
    let words = "edge at Box 1 top / Hole 1 at Point 4 wall";
    read_cell(Holder::Chamfer, 5, bad, bare, &base, words, &dir.join("bore.solid")).unwrap();
}

const STALE: [(Holder, &str, &str); 2] = [
    (
        Holder::Sketch,
        include_str!("drawings__Sketch-extra.solid.unchecked"),
        include_str!("drawings__Sketch-extra-out.solid.unchecked"),
    ),
    (
        Holder::Plane,
        include_str!("drawings__Plane-extra.solid.unchecked"),
        include_str!("drawings__Plane-extra-out.solid.unchecked"),
    ),
];

#[test]
fn a_stale_pair_cannot_detach_the_sketch_or_lose_the_plane() {
    let dir = temp_place::TempPlace::new("stale-pair");
    let path = dir.join("part.solid");
    let mut failures = vec![];
    for (holder, raw, previous_save) in STALE {
        let mut d = Document::from_json(raw).unwrap();
        let name = d.item(4).unwrap().name.clone();
        let note = [note(&name)];
        check("stale on open", d.open_notes(), &note, &mut failures);
        d.rename_row(2, "Raised").unwrap();
        let before = d.to_json();
        leave(&mut d, Way::DeletePart, 3).unwrap();
        assert!(d.undo());
        check("Undo", d.to_json(), before, &mut failures);
        assert!(d.redo());
        let words = "the top of Raised (removed), the copy in row 2, column 2 of Locating lugs (removed)";
        let why = failure(holder, words, true);
        let wanted = bodies(&d);
        assert!(wanted.iter().any(|row| row.waiting.is_some() && row.mesh.is_none()));
        for (stage, result) in [
            ("after deletion", save_again(&d, &path)),
            ("BP's damaged save", Document::from_json(previous_save)),
        ] {
            let mut errors = vec![];
            match result {
                Err(e) => errors.push(e),
                Ok(doc) => {
                    if stage == "BP's damaged save" {
                        check("opening", doc.open_notes(), &note, &mut errors);
                    }
                    check("bodies", &bodies(&doc), &wanted, &mut errors);
                    check("failure", &notices(&doc), &why, &mut errors);
                    check("support", shown(&doc, 4).as_deref(), Some(words), &mut errors);
                    if let Err(e) = save_again(&doc, &path) {
                        errors.push(e);
                    }
                }
            }
            if !errors.is_empty() {
                failures.push(format!("{holder:?} {stage}: {}", errors.join("\n")));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_loss_replaces_stale_records_in_memory_even_before_save() {
    for (holder, raw, _) in STALE {
        let mut d = Document::from_json(raw).unwrap();
        // Seed a stale pair independently of what the reader now accepts.
        let mut names = d.item(4).unwrap().pick_names.clone();
        let p = names[0].as_mut().unwrap();
        p.removed_owners.insert(2, "Extrude 1".into());
        for id in [2, 3] {
            p.removed_repeats.insert(
                id,
                solid_engine::RepeatName {
                    label: "Extrude 1".into(),
                    kind: solid_engine::RepeatKind::Mirror,
                },
            );
        }
        d.set_pick_names(4, names);
        d.rename_row(2, "Raised").unwrap();
        leave(&mut d, Way::DeletePart, 3).unwrap();
        let p = d.item(4).unwrap().pick_names[0].as_ref().unwrap();
        assert_eq!(p.removed_owners[&2], "Raised");
        assert_eq!(
            p.removed_repeats.keys().copied().collect::<Vec<_>>(),
            [3],
            "{holder:?} repeats"
        );
        assert_eq!(p.removed_repeats[&3].label, "Locating lugs");
        assert_eq!(p.removed_repeats[&3].kind, solid_engine::RepeatKind::LinearGrid);
    }
}

#[test]
fn an_older_save_keeps_the_literal_name_only_in_the_stored_sentence() {
    // BP's four old-{main,tag}-{collision,entire} saves. The two
    // readers produced byte-identical files for each of the two names.
    let mut table = Table {
        cells: 0,
        faults: vec![],
    };
    for (label, file) in [
        (
            "Rails (owner removed) East",
            include_str!("returned-collision.solid.unchecked"),
        ),
        ("(owner removed)", include_str!("returned-entire.solid.unchecked")),
    ] {
        let d = Document::from_json(file).unwrap();
        let saved = format!("edge at Box 1 top / Hole 1 at Point 4, copy 3 of {label} (removed) wall");
        let words = "edge at Box 1 top / Hole 1 at Point 4 wall";
        table.eq(label, "pick", shown(&d, 5), words);
        table.eq(label, "saved", stored(&d, 5), &saved);
        table.eq(
            label,
            "notice",
            Some(notices(&d)),
            &format!("Edge break: {words} is gone. The saved pick needs a replacement."),
        );
        let line = d
            .finish_edges(5)
            .unwrap()
            .stored_words(None, solid_model::FinishAnswer::Failed);
        table.eq(label, "edge", Some(line), &format!("1 edge picked: {words}. How far Edge break runs on round the edges tangent to it is not known while Edge break fails"));
    }
    table.end(8);
}

#[test]
fn a_live_slot_has_no_removed_repeat_but_an_edge_end_can_have_one() {
    let (mut d, row, id) = made(Repeat::Grid, Holder::Chamfer, Saved::Current);
    let mut names = d.item(id).unwrap().pick_names.clone();
    let pick = names[0].as_mut().unwrap();
    let label = "Linear Pattern 1".to_owned();
    pick.removed_owners.insert(row, label.clone());
    d.set_pick_names(id, names);
    let text = d.to_json();
    let stale = text.replace(
        r#""faces":"#,
        r#""removed_repeats":[[3,"Linear Pattern 1","mirror"]],"faces":"#,
    );
    let mut live = Document::from_json(&stale).unwrap();
    let mut problems = vec![];
    check("live repeat", live.open_notes(), &[note("Chamfer 1")], &mut problems);
    check(
        "live pick",
        shown(&live, id),
        Some(words(Repeat::Grid, true, &label)),
        &mut problems,
    );
    check("discarded on Save", live.to_json(), text, &mut problems);
    live.rename_row(row, "Moved").unwrap();
    assert!(live.release(row));
    let dir = temp_place::TempPlace::new("slot-check");
    let path = dir.join("part.solid");
    let back = save_again(&live, &path).unwrap();
    check(
        "fresh loss",
        shown(&back, id),
        Some(words(Repeat::Grid, true, "Moved (removed)")),
        &mut problems,
    );

    // BP's Grooves occurs only on the second end of the edge.
    let end = Document::from_json(include_str!("drawings__end-after.solid.unchecked")).unwrap();
    assert!(end.open_notes().is_empty());
    let back = save_again(&end, &path).unwrap();
    let name = back.item(6).unwrap().pick_names[0].as_ref().unwrap();
    assert_eq!(name.removed_repeats[&4].label, "Grooves");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_returned_piece_names_the_border_without_the_lost_kind() {
    // Exercise the file's single-face "piece" form. Only the bordering
    // face carries the slot. The face remains known after the kind is lost.
    let (mut d, row, id) = made(Repeat::Grid, Holder::Shell, Saved::RenamedSince);
    let mut names = d.item(id).unwrap().pick_names.clone();
    let p = names[0].as_mut().unwrap();
    p.ends = vec![p.faces.clone()];
    p.faces[0].parents.retain(|f| f.item != row);
    d.set_pick_names(id, names);
    assert!(d.release(row));
    let said = "the end of Extrude 1, the piece beside the end of Extrude 1, the copy in row 2, column 2 of Locating lugs (removed)";
    assert_eq!(shown(&d, id).as_deref(), Some(said));
    let picked = picked_words(Repeat::Grid, Holder::Shell, Saved::RenamedSince);
    assert_eq!(stored(&d, id), Some(picked.clone()));
    let old = d
        .to_json()
        .replace(r#","removed_repeats":[[3,"Locating lugs","linear_grid"]]"#, "");
    assert!(!old.contains("removed_repeats"));
    let back = Document::from_json(&old).unwrap();
    assert_eq!(stored(&back, id), Some(picked));
    assert_eq!(
        shown(&back, id).as_deref(),
        Some("the end of Extrude 1, the piece beside the end of Extrude 1")
    );
}

// BP's fourth read. Rename the stock and a live row in the sentence,
// then give the old stock name to a different row.
#[test]
fn a_save_after_renaming_preserves_the_stored_sentence_and_live_names_on_return() {
    let dir = temp_place::TempPlace::new("copy-renames");
    let path = dir.join("copy.solid");
    let mut table = Table {
        cells: 0,
        faults: vec![],
    };
    for mirror in [false, true] {
        let (mut d, holder, rename, record, was, now) = if mirror {
            let mut d = Document::from_json(include_str!("mirror-before.solid.unchecked")).unwrap();
            assert!(d.release(5));
            (
                d,
                6,
                (4, "Live rails"),
                r#","removed_repeats":[[5,"Mirror 1","mirror"]]"#,
                "Hole 1 at Point 4, copy 3 of Linear Pattern 1, the copy of Mirror 1 (removed)",
                "Hole 1 at Point 4, copy 3 of Live rails, the copy of Mirror 1 (removed)",
            )
        } else {
            let mut d = Document::from_json(RENAME).unwrap();
            d.rename_row(4, "Locating lugs").unwrap();
            assert!(d.release(4));
            (
                d,
                5,
                (3, "Ports"),
                r#","removed_repeats":[[4,"Locating lugs","linear_row"]]"#,
                "Hole 1 at Point 4, copy 3 of Locating lugs (removed)",
                "Ports at Point 4, copy 3 of Locating lugs (removed)",
            )
        };
        let saved = if mirror {
            "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1, the copy of Mirror 1 wall"
        } else {
            PICKED_RIM
        };
        let mut previous = format!("edge at Box 1 top / {was} wall");
        let returned_words = |stock: &str, renamed: bool| {
            let detail = match (mirror, renamed) {
                (true, true) => "Hole 1 at Point 4, copy 3 of Live rails",
                (true, false) => "Hole 1 at Point 4, copy 3 of Linear Pattern 1",
                (false, true) => "Ports at Point 4",
                (false, false) => "Hole 1 at Point 4",
            };
            format!("edge at {stock} top / {detail} wall")
        };
        let mut previous_return = returned_words("Box 1", false);
        for ((row, name), detail) in [((2, "Base plate"), was), (rename, now), ((1, "Box 1"), now)] {
            let current = format!("edge at Base plate top / {detail} wall");
            let current_return = returned_words("Base plate", row != 2);
            d.rename_row(row, name).unwrap();
            for (stage, words) in [("rename", &current), ("undo", &previous), ("redo", &current)] {
                match stage {
                    "undo" => assert!(d.undo()),
                    "redo" => assert!(d.redo()),
                    _ => (),
                }
                let at = format!("holder {holder}, {name} {stage}");
                table.eq(&at, "shown", shown(&d, holder), words);
                let back = save_again(&d, &path).unwrap();
                table.eq(&at, "on disk", stored(&back, holder), saved);
                table.eq(&at, "reopened", shown(&back, holder), words);
                let file = std::fs::read_to_string(&path).unwrap();
                assert_eq!(file.matches(record).count(), 1);
                let older = file.replace(record, "");
                let returned = Document::from_json(&older).unwrap();
                let want = if stage == "undo" {
                    &previous_return
                } else {
                    &current_return
                };
                table.eq(&at, "returned", shown(&returned, holder), want);
                table.eq(&at, "saved again", Some(returned.to_json()), &older);
            }
            previous = current;
            previous_return = current_return;
        }
    }
    println!("{} of {} rename readings wrong", table.faults.len(), table.cells);
    table.end(2 * 3 * 3 * 5);
}

// An untouched file can reuse all its bytes. A v13 offset Hole can also
// reuse just its row. Both preserve the stored description.
#[test]
fn an_untouched_file_keeps_its_original_description_and_bytes() {
    let dir = temp_place::TempPlace::new("copy-original");
    let path = dir.join("fresh.solid");
    let mut table = Table {
        cells: 0,
        faults: vec![],
    };
    for holder in [Holder::Chamfer, Holder::Hole] {
        let (mut d, row, id) = made(Repeat::Grid, holder, Saved::RenamedSince);
        if holder == Holder::Hole {
            let mut names = d.item(id).unwrap().pick_names.clone();
            names[0].as_mut().unwrap().set_offset([1., 2.]);
            d.set_pick_names(id, names);
        }
        assert!(d.release(row));
        let words = removed_words(Repeat::Grid, holder, "Locating lugs", Way::RemoveFeature);
        let current = d.to_json();
        assert!(current.contains(r#""version": 13"#));
        let stale = current.replace(
            &picked_words(Repeat::Grid, holder, Saved::RenamedSince),
            "stale sentence",
        );
        let opened = Document::from_json(&stale).unwrap();
        assert!(!opened.is_modified());
        let at = format!("{holder:?}");
        table.eq(&at, "original", stored(&opened, id), "stale sentence");
        table.eq(&at, "shown", shown(&opened, id), &words);
        let snapshot = opened.save_snapshot().into_document();
        let back = save_again(&snapshot, &path).unwrap();
        table.eq(&at, "saved", stored(&back, id), "stale sentence");
        table.eq(&at, "original bytes", Some(back.to_json()), &stale);
    }
    table.end(8);
}

#[test]
fn a_plane_keeps_the_side_of_its_mirrored_support() {
    let mut t = Table {
        cells: 0,
        faults: vec![],
    };
    for (y, sign, words) in [
        (50., 1., "the top of Box 1, the copy of Mirror 1"),
        (-50., -1., "the bottom of Box 1, the copy of Mirror 1"),
    ] {
        let mut d = Document::new();
        let stock = d.add(solid_model::ShapeKind::Box);
        d.set_position(stock, [0., -40. * sign, 0.]);
        let mirror = d.mirror_with_mode(stock, Plane3::Xz, 0., true, true).unwrap();
        let mesh = MeshEngine::new().build(&d.tagged_solid_of(mirror).unwrap()).unwrap();
        let face = mesh.face_at([0., y, 0.], [0., sign, 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
        let support = PlaneSupport::Face(PlaneFace {
            target: mirror,
            grid,
            plane,
        });
        let id = d
            .add_reference_plane(ReferencePlane { support, offset: 0. }, vec![name])
            .unwrap();
        assert!(d.release(mirror));
        let at = format!("Y={y}");
        t.eq(&at, "stored", stored(&d, id), words);
        let back = Document::from_json(&d.to_json()).unwrap();
        t.eq(&at, "file", stored(&back, id), words);
    }
    t.end(4);
}

// BP's sixth read. The stored sketch pose and the resolved face frame
// disagree after the two turns. Neither gets to rename a saved pick.
#[test]
fn two_turns_and_a_mirror_removal_preserve_the_picked_side_on_disk() {
    let dir = temp_place::TempPlace::new("two-turns");
    let path = dir.join("turned.solid");
    let mut t = Table {
        cells: 0,
        faults: vec![],
    };
    for (y, sign, words) in [
        (50., 1., "the top of Box 1, the copy of Mirror 1"),
        (-50., -1., "the bottom of Box 1, the copy of Mirror 1"),
    ] {
        let mut d = Document::new();
        let stock = d.add(solid_model::ShapeKind::Box);
        d.set_position(stock, [0., -40. * sign, 0.]);
        let mirror = d.mirror_with_mode(stock, Plane3::Xz, 0., true, true).unwrap();
        let mesh = MeshEngine::new().build(&d.tagged_solid_of(mirror).unwrap()).unwrap();
        let face = mesh.face_at([0., y, 0.], [0., sign, 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let id = d.add_sketch(plane);
        d.attach_sketch(id, mirror, name, grid, plane, (frame.position, frame.rotation))
            .unwrap();
        d.try_sketch_add(
            id,
            Outline::Circle {
                center: [0.; 2],
                radius: 4.,
            },
        )
        .unwrap();
        let boss = d.extrude(id, 10.).unwrap();
        let union = d.combine(CombineMode::Union, &[mirror, boss]).unwrap();
        for step in ["extrude", "stock turn", "union turn", "removed", "undo", "redo"] {
            match step {
                "extrude" => (),
                "stock turn" => d.set_rotation(stock, [180., 0., 0.]),
                "union turn" => d.set_rotation(union, [180., 0., 0.]),
                "removed" => assert!(d.release(mirror)),
                "undo" => assert!(d.undo()),
                "redo" => assert!(d.redo()),
                _ => unreachable!(),
            }
            let at = format!("Y={y} {step}");
            t.eq(&at, "stored", stored(&d, id), words);
            let back = save_again(&d, &path).unwrap();
            t.eq(&at, "file", stored(&back, id), words);
            let pick = back.item(id).unwrap().pick_names[0].as_ref().unwrap();
            assert_eq!(
                pick.removed_repeats.contains_key(&mirror),
                matches!(step, "removed" | "redo")
            );
        }
    }
    t.end(24);
}
