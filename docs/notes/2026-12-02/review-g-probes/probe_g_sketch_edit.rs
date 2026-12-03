//! Review G probe: a dimension set on a worker's snapshot and committed must leave the
//! document exactly as setting it in place does, with the same undo. Throw-away.
use solid_model::{Document, Kind};
use std::path::{Path, PathBuf};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if !["target", ".git", ".worktrees", "vendor"].contains(&name.as_str()) { walk(&path, out); }
        } else if path.extension().is_some_and(|e| e == "solid") {
            out.push(path);
        }
    }
}

#[test]
#[ignore]
fn probe_g_worker_dimension_edit_equals_the_in_place_edit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    walk(&root, &mut files);
    let (mut compared, mut differ) = (0, Vec::new());
    for file in &files {
        let Ok(doc) = Document::open(file) else { continue };
        let sketches: Vec<(u64, Vec<_>)> = doc.items().iter().filter_map(|i| match &i.kind {
            Kind::Sketch(s) => Some((i.id, s.constraints.iter().map(|(k, _)| *k).take(6).collect())),
            _ => None,
        }).collect();
        for (sketch, ids) in sketches {
            for k in ids {
                let mut a = Document::open(file).unwrap();
                let mut b = Document::open(file).unwrap();
                let ra = a.sketch_set_dimension(sketch, k, 7.25);
                let (rb, edit) = b.file_snapshot().edit_sketch(sketch, |d| d.sketch_set_dimension(sketch, k, 7.25));
                let committed = edit.map(|e| b.commit_sketch_edit(e));
                compared += 1;
                let same = a.to_json() == b.to_json() && ra == rb && a.undo_description() == b.undo_description();
                let undo = (a.undo(), b.undo());
                let after_undo = a.to_json() == b.to_json();
                if !same || undo.0 != undo.1 || !after_undo {
                    differ.push(format!("{} sketch {sketch} dim {k}: result {ra:?}/{rb:?} committed {committed:?} same {same} undo {undo:?} same after undo {after_undo} names {:?}/{:?}",
                        file.display(), a.undo_description(), b.undo_description()));
                }
            }
        }
    }
    eprintln!("{compared} edits compared, {} differ", differ.len());
    for d in differ.iter().take(20) { eprintln!("DIFF {d}"); }
    assert!(differ.is_empty());
}
