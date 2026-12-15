//! The projected edge must follow the support on screen and in the saved file.
//! The first seven rows come from port1 on v0.34.3. The last
//! two are review AQ's fifth read, with the edited support already saved on the tag.
//! The exact release bytes also catch translations that leave volume unchanged.
#[path = "support/tag_body.rs"]
mod tag_body;
use solid_engine::{Engine, MeshEngine};
use solid_model::{Document, ItemId, Shape};

struct Row {
    name: &'static str,
    file: &'static str,
    sketch: ItemId,
    release: Option<Release>,
}

struct Release {
    // Widen Box 1 to 50 before release, or use the support as saved and check
    // the tag's final volume (review AQ, bounds-tag and tops-tag).
    support: Support,
    root: ItemId,
    point: (solid_engine::PointId, [f64; 2]),
    curve: solid_engine::CurveId,
    top_z: f64,
    top_x: [f64; 2],
    released: &'static str,
}

enum Support {
    Widen,
    AsSaved(f64),
}

fn table() -> Vec<Row> {
    vec![
        Row { name: "ref: the tab from the projected lower-left corner", sketch: 2,
            file: include_str!("shown-as-tag/ref.solid"),
            release: Some(Release { support: Support::Widen, root: 4, point: (3, [-25., -10.]), curve: 1, top_z: 25., top_x: [-25., -10.],
                released: include_str!("shown-as-tag/rel-edge.solid") }) },
        Row { name: "refmove: ref with the Box widened to 50, saved on the tag", sketch: 2,
            file: include_str!("shown-as-tag/refmove.solid"),
            release: Some(Release { support: Support::Widen, root: 4, point: (3, [-25., -10.]), curve: 1, top_z: 25., top_x: [-25., -10.],
                released: include_str!("shown-as-tag/rel-edge.solid") }) },
        Row { name: "ref2: the tab from a point partway up the projected side", sketch: 2,
            file: include_str!("shown-as-tag/ref2.solid"),
            release: Some(Release { support: Support::Widen, root: 4, point: (3, [-25., 0.9999999998749995]), curve: 1, top_z: 25., top_x: [-25., -10.],
                released: include_str!("follows-as-tag/ref2-widened-to-50-centreline-released.solid") }) },
        Row { name: "tied: a first side 5e-10 long from the projected corner", sketch: 2,
            file: include_str!("shown-as-tag/tied.solid"),
            release: Some(Release { support: Support::Widen, root: 4, point: (3, [-25., -10.]), curve: 1, top_z: 25., top_x: [-25., -14.999999999500002],
                released: include_str!("follows-as-tag/tied-widened-to-50-centreline-released.solid") }) },
        Row { name: "B6's third try: the step's far end 5 from the right edge, the first corner fixed", sketch: 2,
            file: include_str!("follows-as-tag/distance-to-the-right-edge-built-by-hand.solid"),
            release: Some(Release { support: Support::Widen, root: 4, point: (6, [20., -8.]), curve: 10, top_z: 25., top_x: [-10., 20.],
                released: include_str!("follows-as-tag/distance-to-the-right-edge-widened-to-50-released.solid") }) },
        Row { name: "ledge: an attached sketch whose live projected side is under the zero", sketch: 3,
            file: include_str!("shown-as-tag/ledge1010_456_edit.solid"), release: None },
        Row { name: "a plane sketch whose live projected side is under the zero", sketch: 2,
            file: include_str!("shown-as-tag/pr615_395_ex.solid"), release: None },
        Row { name: "Box narrowed to 30.000000001, tab 5 from the right", sketch: 2,
            file: include_str!("follows-as-tag/box-from-tag.solid"),
            release: Some(Release { support: Support::AsSaved(18500.0000006125), root: 4,
                point: (3, [10.0000000005, 0.]), curve: 6, top_z: 25., top_x: [0., 10.0000000005],
                released: include_str!("follows-as-tag/box-tag-release.solid") }) },
        Row { name: "Slot diameter raised to 24, tab tangent to Arc 1", sketch: 3,
            file: include_str!("follows-as-tag/arc-from-tag.solid"),
            release: Some(Release { support: Support::AsSaved(9818.153704098915), root: 5,
                point: (1, [22., -2.000000000125002]), curve: 9, top_z: 20., top_x: [7., 22.],
                released: include_str!("follows-as-tag/arc-tag-release.solid") }) },
    ]
}

#[test]
fn a_sketch_the_tag_made_on_a_part_is_resolved_shown_and_released_as_the_tag_does() {
    let rows = table();
    assert_eq!(rows.len(), 9);
    let failures: Vec<String> = rows.iter().filter_map(|row| check(row).err().map(|e| format!("{}: {e}", row.name))).collect();
    assert!(failures.is_empty(), "{} of {} rows:\n{}", failures.len(), rows.len(), failures.join("\n"));
}

fn check(row: &Row) -> Result<(), String> {
    let mut d = Document::from_json(row.file)?;
    if d.to_json() != row.file { return Err("not saved to the tag's own bytes".into()); }
    // Check the history before any change to the support.
    rows_as_the_tag(&d, "at open")?;
    let Some(w) = &row.release else {
        draw_route(&d, row.sketch)?;
        return Ok(());
    };
    if let Support::Widen = w.support {
        let Some(&Shape::Box { height, depth, .. }) = d.item(1).and_then(|i| i.shape()) else { return Err("no Box".into()) };
        d.set_shape(1, Shape::Box { width: 50., height, depth });
        rows_as_the_tag(&d, "with the Box 50 wide")?;
    }
    let pose = draw_route(&d, row.sketch)?;
    let (id, want) = w.point;
    let p = pose.points.iter().find(|r| r.0 == id).ok_or("no such point")?.1;
    if (p[0] - want[0]).abs() > 1e-6 || (p[1] - want[1]).abs() > 1e-6 {
        return Err(format!("the editor's Point {id} at {p:?}, the tag's {want:?}"));
    }
    check_body(&d, w)?;
    // Release Reference on the projected curve, from the pose on screen, as the window does.
    d.edit_on_part(row.sketch, Some(&pose), |d| d.release_part_edge(row.sketch, w.curve))?;
    let saved = d.save_snapshot().into_document().to_json();
    if saved != w.released {
        let at = saved.bytes().zip(w.released.bytes()).position(|(a, b)| a != b).unwrap_or(saved.len().min(w.released.len()));
        return Err(format!("the released file differs from the tag at byte {at}"));
    }
    if let Support::AsSaved(_) = w.support {
        let released = Document::from_json(&saved)?;
        rows_as_the_tag(&released, "after release")?;
        check_body(&released, w)?;
    }
    Ok(())
}

/// The draw route of the sketch (what the editor shows and edits): its resolved pose.
fn draw_route(d: &Document, sketch: ItemId) -> Result<solid_engine::SketchGeometry, String> {
    let query = d.sketch_plane_query(sketch).ok_or("no drawing plane")?;
    let m = MeshEngine::new().build(&query).map_err(|e| e.message)?;
    if let Some(e) = &m.sketch_error { return Err(format!("the draw route refused: {}", e.message)); }
    m.sketch_geometry.as_deref().cloned().ok_or_else(|| "the draw route kept no pose".into())
}

/// No failed or waiting rows in these histories on the tag.
fn rows_as_the_tag(d: &Document, when: &str) -> Result<(), String> {
    let mut engine = MeshEngine::new();
    for root in d.roots().into_iter().filter(|i| i.is_body()) {
        let history = d.build_history(root.id, &mut engine, &|| false).ok_or("no history")?;
        for item in d.items() {
            if let Some(failure) = history.rows.get(&item.id).and_then(|r| r.failure.as_ref()) {
                return Err(format!("{when}: {} failed: {}", item.name, failure.message));
            }
        }
    }
    Ok(())
}

fn check_body(d: &Document, w: &Release) -> Result<(), String> {
    let m = tag_body::final_body(d, w.root)?;
    if let Support::AsSaved(volume) = w.support {
        if m.exact || (m.volume * 1e6).round() != (volume * 1e6).round() {
            return Err(format!("built {} mm3 (exact {}), tag about {volume} mm3", m.volume, m.exact));
        }
    }
    let top = m.positions.iter().map(|p| p[2] as f64).fold(f64::NEG_INFINITY, f64::max);
    if (top - w.top_z).abs() > 1e-4 {
        return Err(format!("the body's top at z {top}, expected {}", w.top_z));
    }
    let xs = m.positions.iter().filter(|p| (p[2] as f64 - top).abs() < 1e-4).map(|p| p[0] as f64);
    let range = xs.fold([f64::INFINITY, f64::NEG_INFINITY], |[lo, hi], x| [lo.min(x), hi.max(x)]);
    if range.iter().zip(w.top_x).any(|(a, b)| (a - b).abs() > 1e-4) {
        return Err(format!("the boss's top face spans {range:?}, the tag's {:?}", w.top_x));
    }
    Ok(())
}
