//! A saved pick keeps its original description across edits, loss and reopening.
use super::*;
use std::path::Path;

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
    let doc = Document::from_json(bad).unwrap();
    assert_eq!(
        doc.unknown_fields(),
        Some("1 unrecognised field (removed_repeats). Save will not keep it")
    );
    let back = save_again(&doc, &dir.join("bore.solid")).unwrap();
    for d in [&doc, &back] {
        assert_eq!(bodies(d), rows);
        assert_eq!(d.item(5).unwrap().pick_names, base.item(5).unwrap().pick_names);
        assert_eq!(shown(d, 5).as_deref(), Some(words));
        assert_eq!(notices(d), failure(Holder::Chamfer, words, false));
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
    let said = "the end of Extrude 1, the piece beside the end of Extrude 1";
    assert_eq!(shown(&d, id).as_deref(), Some(said));
    let picked = picked_words(Repeat::Grid, Holder::Shell, Saved::RenamedSince);
    assert_eq!(stored(&d, id), Some(picked.clone()));
    let back = Document::from_json(&d.to_json()).unwrap();
    assert_eq!(stored(&back, id), Some(picked));
    assert_eq!(shown(&back, id).as_deref(), Some(said));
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
        let (mut d, holder, rename, was, now) = if mirror {
            let mut d = Document::from_json(include_str!("mirror-before.solid.unchecked")).unwrap();
            assert!(d.release(5));
            (
                d,
                6,
                (4, "Live rails"),
                "Hole 1 at Point 4, copy 3 of Linear Pattern 1",
                "Hole 1 at Point 4, copy 3 of Live rails",
            )
        } else {
            let mut d = Document::from_json(RENAME).unwrap();
            d.rename_row(4, "Locating lugs").unwrap();
            assert!(d.release(4));
            (d, 5, (3, "Ports"), "Hole 1 at Point 4", "Ports at Point 4")
        };
        let saved = if mirror {
            "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1, the copy of Mirror 1 wall"
        } else {
            PICKED_RIM
        };
        let mut previous = format!("edge at Box 1 top / {was} wall");
        for ((row, name), detail) in [((2, "Base plate"), was), (rename, now), ((1, "Box 1"), now)] {
            let current = format!("edge at Base plate top / {detail} wall");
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
                table.eq(
                    &at,
                    "saved again",
                    Some(back.to_json()),
                    &std::fs::read_to_string(&path).unwrap(),
                );
            }
            previous = current;
        }
    }
    println!("{} of {} rename readings wrong", table.faults.len(), table.cells);
    table.end(2 * 3 * 3 * 4);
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
        let words = removed_words(holder, Way::RemoveFeature);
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
                pick.removed_owners.contains_key(&mirror),
                matches!(step, "removed" | "redo")
            );
        }
    }
    t.end(24);
}

// BP's seventh read. Once the Hole fails there is no body on which to
// recover the mirrored rim. The failure reason uses the captured edge.
#[test]
fn a_failed_hole_keeps_the_picked_side_in_the_chamfer_reason() {
    for (sign, side) in [(1., "top"), (-1., "bottom")] {
        let mut d = Document::new();
        let stock = d.add(solid_model::ShapeKind::Box);
        let face = FacePick {
            point: [0., 10., 0.],
            normal: [0., 1., 0.],
        };
        let hole = d.hole(stock, 5., None, face).unwrap();
        d.set_position(hole, [0., -40. * sign, 0.]);
        let mirror = d.mirror_with_mode(hole, Plane3::Xz, 0., true, true).unwrap();
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&d.tagged_solid_of(mirror).unwrap()).unwrap();
        let point = [-2.5, 50. * sign, 0.];
        let rim = mesh.edge_name(mesh.edge_at(point).unwrap() as usize).unwrap();
        let picked = format!("edge at Box 1, the copy of Mirror 1 {side} / Hole 1, the copy of Mirror 1 wall");
        assert_eq!(rim.description, picked);
        let chamfer = d.chamfer(mirror, 1., vec![point]).unwrap();
        d.set_pick_names(chamfer, vec![Some(rim)]);
        assert!(d.release(mirror));
        assert!(d.set_hole(hole, 100., None));
        let expected = format!("Chamfer 1: {picked} is not there because Hole 1 failed");
        for doc in [&d, &Document::from_json(&d.to_json()).unwrap()] {
            let history = doc.build_history(chamfer, &mut engine, &|| false).unwrap();
            assert_eq!(history.rows[&chamfer].reason().as_deref(), Some(expected.as_str()));
        }
    }
}
