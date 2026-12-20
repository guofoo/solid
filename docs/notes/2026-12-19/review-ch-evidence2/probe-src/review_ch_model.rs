//! Review CH (reviewer's own probe, not for the branch): the walk-up document by the
//! reviewer's steps against hand figures, written out for the windows, and a scan of
//! every tracked part's rows. Run with REVIEW_CH_OUT set to the reviewer's folder.
use solid_engine::{Constraint, Engine, MeshEngine, Outline, Plane, ProjectedCurve};
use solid_model::{Document, ItemId, Shape, ShapeKind};
use std::collections::{BTreeMap, HashSet};
use std::io::Write;
use std::path::PathBuf;

fn out_dir() -> PathBuf {
    PathBuf::from(std::env::var("REVIEW_CH_OUT").expect("REVIEW_CH_OUT"))
}

/// Box 40 x 20 x 30 at the origin; a sketch on XY at z = 30 that follows the line x = 20 of
/// the Box's outline; a 10 x 10 rectangle whose top-right corner is on that line (so it spans
/// x 10..20, y -5..5); an Extrude of 3 if `used`; the Box set to `width`; a Fillet of 200 on
/// all its edges (fails: the Box is 20 deep).
pub fn walkup(width: f64, used: bool) -> (Document, ItemId, ItemId, Option<ItemId>, ItemId, u32) {
    let mut doc = Document::new();
    let mut engine = MeshEngine::new();
    let b = doc.add(ShapeKind::Box);
    doc.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
    let sk = doc.add_sketch_placed(Plane::Xy, [0., 0., 30.], [0., 0., 0.]).unwrap();
    let query = doc.sketch_projection_query(sk, &[b], &HashSet::new(), &HashSet::new()).unwrap();
    let mesh = engine.build(&query).unwrap();
    let edge = mesh.sketch_edges.iter()
        .find(|e| e.unique && e.source == Some(b) && matches!(e.curve,
            Some(ProjectedCurve::Line { a, b: z }) if (a[0] - 20.).abs() < 1e-6 && (z[0] - 20.).abs() < 1e-6))
        .expect("the outline's line at x = 20");
    let curve = doc.convert_edges(sk, std::slice::from_ref(edge), true).unwrap()[0];
    doc.sketch_add(sk, Outline::Rect { center: [15., 0.], size: [10., 10.] }).unwrap();
    let geometry = doc.sketch_geometry(sk).unwrap();
    let corner = geometry.points.iter()
        .find(|(_, p)| (p[0] - 20.).abs() < 1e-6 && (p[1] - 5.).abs() < 1e-6)
        .map(|(id, _)| *id).expect("corner (20, 5)");
    let sides: Vec<u32> = geometry.curves.iter().map(|(id, _)| *id)
        .filter(|id| *id != curve).collect();
    doc.sketch_constrain(sk, Constraint::PointOn(corner, curve)).unwrap();
    let mut fixed = 0;
    for side in sides {
        if fixed == 2 { break; }
        if doc.sketch_constrain(sk, Constraint::Length(side, 10.)).is_ok() { fixed += 1; }
    }
    let ext = used.then(|| doc.extrude(sk, 3.).unwrap());
    if width != 40. { doc.set_shape(b, Shape::Box { width, height: 20., depth: 30. }); }
    let fillet = doc.fillet(b, 200., vec![]).unwrap();
    (Document::from_json(&doc.to_json()).unwrap(), b, sk, ext, fillet, curve)
}

#[test]
fn ch_walkup_hand_figures_and_files() {
    let mut engine = MeshEngine::new();
    let mut lines = Vec::new();
    for width in [40., 60.] {
        for used in [true, false] {
            let (doc, b, sk, ext, fillet, _) = walkup(width, used);
            let name = format!("walkup-w{}-{}.solid", width as i32, if used { "used" } else { "free" });
            std::fs::write(out_dir().join(&name), doc.to_json()).unwrap();
            let h1 = doc.build_history(fillet, &mut engine, &|| false).unwrap();
            let box_vol = h1.rows[&b].mesh.as_ref().map(|m| m.volume);
            lines.push(format!("{name}\tpart1\tomitted={:?}\tbox_vol={box_vol:?}\tfillet={:?}",
                h1.omitted.iter().collect::<Vec<_>>(), h1.rows[&fillet].reason()));
            if let Some(ext) = ext {
                let h2 = doc.build_history(ext, &mut engine, &|| false).unwrap();
                let row = &h2.rows[&ext];
                let mesh = row.mesh.as_ref();
                lines.push(format!("{name}\tpart2\tomitted={:?}\tsketch_row={:?}\text_vol={:?}\text_bounds={:?}\text_reason={:?}\thand_vol=300\thand_x={}..{}",
                    h2.omitted.iter().collect::<Vec<_>>(),
                    h2.rows.get(&sk).and_then(|r| r.reason()),
                    mesh.map(|m| m.volume), mesh.and_then(|m| m.exact_bounds), row.reason(),
                    width / 2. - 10., width / 2.));
            } else {
                // A free sketch has no history row: its drawing plane with the followed part's
                // left-out set, as the window asks for it once the history is known.
                let plane = doc.drawing_plane_in_history(sk, &h1.omitted).unwrap();
                let built = engine.build(&plane);
                lines.push(format!("{name}\tfree\tsketch_error={:?}",
                    built.as_ref().map(|m| m.sketch_error.as_ref().map(|e| e.message.clone())).map_err(|e| e.message.clone())));
            }
        }
    }
    for line in &lines { eprintln!("CH {line}"); }
    std::fs::write(out_dir().join("model-walkup.tsv"), lines.join("\n") + "\n").unwrap();
}

/// Every tracked part's rows: every root's history with no deadline (the engine's own
/// allowances only), the files listed in SCAN_LIST (paths relative to the copy's root).
#[test]
#[ignore]
fn ch_scan_tracked() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let list = std::fs::read_to_string(std::env::var("SCAN_LIST").expect("SCAN_LIST")).unwrap();
    let paths: Vec<String> = list.lines().filter(|l| !l.is_empty()).map(str::to_owned).collect();
    let out = std::env::var("SCAN_OUT").expect("SCAN_OUT");
    let threads = 4;
    let chunk = paths.len().div_ceil(threads);
    let maps: Vec<BTreeMap<String, Vec<String>>> = std::thread::scope(|s| {
        let handles: Vec<_> = paths.chunks(chunk).map(|part| {
            let root = root.clone();
            s.spawn(move || {
                let mut engine = MeshEngine::new();
                let mut map = BTreeMap::new();
                for rel in part {
                    let text = match std::fs::read_to_string(root.join(rel)) {
                        Ok(t) => t,
                        Err(e) => { map.insert(rel.clone(), vec![format!("{rel}\tread_err\t{e}")]); continue; }
                    };
                    let doc = match Document::from_json(&text) {
                        Ok(d) => d,
                        Err(e) => { map.insert(rel.clone(), vec![format!("{rel}\tparse_err\t{}", e.replace(['\t', '\n'], " "))]); continue; }
                    };
                    let mut rows = Vec::new();
                    for r in doc.roots().into_iter().filter(|r| r.is_body()).map(|r| r.id).collect::<Vec<_>>() {
                        let Some(h) = doc.build_history(r, &mut engine, &|| false) else {
                            rows.push(format!("{rel}\t{r}\tnone")); continue;
                        };
                        let mut ids: Vec<_> = h.rows.keys().copied().collect();
                        ids.sort_unstable();
                        let mut omitted: Vec<_> = h.omitted.iter().copied().collect();
                        omitted.sort_unstable();
                        rows.push(format!("{rel}\t{r}\tomitted\t{omitted:?}"));
                        for id in ids {
                            let row = &h.rows[&id];
                            let status = if row.waiting_for.is_some() { "waiting" }
                                else if row.failure.is_some() { if row.mesh.is_some() { "failed_passed" } else { "failed" } }
                                else if row.mesh.is_some() { "built" } else { "empty" };
                            let vol = row.mesh.as_ref().map(|m| format!("{:.6}", m.volume)).unwrap_or_else(|| "-".into());
                            let reason = row.reason().unwrap_or("").replace(['\t', '\n'], " ");
                            rows.push(format!("{rel}\t{r}\t{id}\t{status}\t{:?}\t{vol}\t{reason}", row.waiting_for));
                        }
                    }
                    map.insert(rel.clone(), rows);
                }
                map
            })
        }).collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut file = std::fs::File::create(&out).unwrap();
    let mut n = 0;
    for map in maps { for (_, rows) in map { for row in rows { writeln!(file, "{row}").unwrap(); n += 1; } } }
    eprintln!("CH scan {} files {n} lines -> {out}", paths.len());
}
