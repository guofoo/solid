//! copysay1, piece (2): a pattern or a mirror removed alone (Delete's "only" answer) leaves the
//! finish whose pick was on one of its copies failing, and the notice and Properties name that
//! pick as it was named while the repeat stood, with the repeat said to be removed. The table: a
//! Linear Pattern and a Mirror, each repeating as a feature a Hole at a sketch's points 1 and 4
//! (2 and 3 made and deleted first) on a plate 100 x 100 x 20, by a Fillet and a Chamfer on the
//! rim of the copy's bore at point 4, by the readings (the row's notice, the words Properties is
//! fed, both again after Save and reopen, and the description stored in the file), 28 cells. Before the
//! removal the same readings say the words typed here, so the table holds what is kept, not
//! what is made after.
use solid_engine::{Engine, Mesh, MeshEngine, Outline, PickName, Plane, Plane3};
use solid_model::{Axis, Document, HoleSpec, ItemId, PatternKind};
use std::collections::HashSet;

fn plate_with_holes() -> (Document, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100., 100.] }).unwrap();
    let stock = d.extrude(s, 20.).unwrap();
    let k = d.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
    let ids: Vec<u32> = [[-10., 0.], [0., 5.], [5., 5.], [10., 0.]].iter().map(|&at| d.sketch_add_point(k, at, &[]).unwrap()).collect();
    assert_eq!(ids, [1, 2, 3, 4]);
    d.sketch_remove_points(k, &[2, 3]).unwrap();
    let hole = d.hole_at_sketch_points(stock, k, HoleSpec::default(), 4., None).unwrap();
    (d, hole)
}

fn reasons(d: &Document, root: ItemId) -> Vec<String> {
    let h = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
    h.rows.iter().filter_map(|(id, r)| r.reason().map(|s| { assert_eq!(*id, root); s.to_owned() })).collect()
}

fn rim(m: &Mesh, at: [f64; 3]) -> PickName {
    m.edge_name(m.edge_at(at).expect("the rim") as usize).expect("a named rim")
}

/// The repeats, as a person makes them: the repeat, the rim of its copy's bore at point 4, and
/// the words typed for that rim while the repeat stands.
const REPEATS: [&str; 2] = ["Linear Pattern", "Mirror"];
const FINISHES: [&str; 2] = ["Fillet", "Chamfer"];

#[test]
fn a_repeat_removed_alone_leaves_its_copys_pick_named_as_it_stood() {
    let mut cells = 0;
    let mut faults = vec![];
    let mut check = |cell: &str, reading: &str, got: Option<&str>, want: &str| {
        cells += 1;
        let ok = got == Some(want);
        if !ok { faults.push(format!("{cell}, {reading}: {got:?}, typed {want:?}")); }
    };
    for repeat in REPEATS {
        for finish in FINISHES {
            let (mut d, hole) = plate_with_holes();
            let (row, at, words) = match repeat {
                "Linear Pattern" => (d.pattern(hole, PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 2 }).unwrap(),
                    [12., 20., 20.], "edge at Extrude 1 end / Hole 1 at Point 4, copy 2 of Linear Pattern 1 wall"),
                _ => (d.mirror_with_mode(hole, Plane3::Xz, -15., true, false).unwrap(),
                    [12., -30., 20.], "edge at Extrude 1 end / Hole 1 at Point 4, the copy of Mirror 1 wall"),
            };
            let m = MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
            let name = rim(&m, at);
            let f = match finish { "Fillet" => d.fillet(row, 0.5, vec![at]), _ => d.chamfer(row, 0.5, vec![at]) }.unwrap();
            d.set_pick_names(f, vec![Some(name)]);
            let cell = format!("{repeat}, {finish}");
            // While the repeat stands.
            check(&cell, "Properties, standing", d.finish_edges(f).unwrap().names[0].as_ref().map(|n| n.description.as_str()), words);
            let why = reasons(&d, f);
            check(&cell, "the notice, standing", Some(&why.join(" | ")), "");
            // The repeat removed alone.
            d.delete_rows(&[row], &HashSet::new()).unwrap();
            assert!(d.item(row).is_none() && d.item(f).is_some(), "{cell}: the repeat alone is removed");
            let removed = match repeat {
                "Linear Pattern" => "edge at Extrude 1 end / Hole 1 at Point 4, copy 2 of Linear Pattern 1 (removed) wall",
                _ => "edge at Extrude 1 end / Hole 1 at Point 4, the copy of Mirror 1 (removed) wall",
            };
            let back = Document::from_json(&d.to_json()).unwrap();
            for (doc, again) in [(&d, ""), (&back, ", read back")] {
                let notice = reasons(doc, f).join(" | ");
                check(&cell, &format!("the notice{again}"), Some(&notice), &format!("{finish} 1: {removed} is gone. The saved pick needs a replacement."));
                let shown = doc.finish_edges(f).unwrap();
                let pick = shown.names[0].as_ref();
                check(&cell, &format!("Properties{again}"), pick.map(|n| doc.pick_description(n)).as_deref(), &removed);
            }
            let stored = back.item(f).unwrap().pick_names[0].as_ref().map(|n| n.description.clone());
            check(&cell, "stored", stored.as_deref(), removed);
        }
    }
    assert_eq!(cells, 2 * 2 * 7, "the table's size");
    assert!(faults.is_empty(), "{} of {cells} cells say otherwise:\n{}", faults.len(), faults.join("\n"));
}
