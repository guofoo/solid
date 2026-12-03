use solid_model::{Document, Kind};
use std::path::{Path, PathBuf};

fn fixtures() -> Vec<PathBuf> {
    fn find(folder: &Path, files: &mut Vec<PathBuf>) {
        for path in std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
        {
            if path.is_dir() {
                find(&path, files);
            } else if path.extension().is_some_and(|ext| ext == "solid") {
                files.push(path);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for folder in [
        "samples",
        "tools/gate/parts",
        "crates/model/tests",
        "app/tests/data",
        "demos/fixtures",
    ] {
        find(&root.join(folder), &mut files);
    }
    assert!(files.len() >= 30);
    files.sort();
    files
}

#[test]
fn save_snapshot_writes_the_live_documents_bytes() {
    for path in fixtures() {
        let mut doc = Document::open(&path).unwrap();
        for round in 0..2 {
            let snapshot = doc.save_snapshot().into_document();
            assert_eq!(
                snapshot.to_json(),
                doc.to_json(),
                "{} round {round}",
                path.display()
            );
            assert_eq!(
                snapshot.prepare_save(&path).is_ok(),
                doc.prepare_save(&path).is_ok(),
                "{} round {round}",
                path.display()
            );
            let Some(id) = doc.items().first().map(|item| item.id) else {
                break;
            };
            doc.rename(id, "Renamed for Save");
        }
    }
}

#[test]
fn dimension_worker_matches_in_place_edits_and_undo() {
    let mut compared = 0;
    for path in fixtures() {
        let original = Document::open(&path).unwrap();
        let sketches = original.items().iter().filter_map(|item| match &item.kind {
            Kind::Sketch(sketch) => Some((item.id, sketch.constraints.iter().take(6))),
            _ => None,
        });
        for (sketch, constraints) in sketches {
            for &(id, _) in constraints {
                compared += 1;
                let mut inline = original.file_snapshot().into_document();
                let mut worker = original.file_snapshot().into_document();
                let expected = inline.sketch_set_dimension(sketch, id, 7.25);
                let (result, edit) = worker
                    .file_snapshot()
                    .edit_sketch(sketch, |doc| doc.sketch_set_dimension(sketch, id, 7.25));
                if let Some(edit) = edit {
                    assert!(worker.commit_sketch_edit(edit));
                }
                let at = || format!("{} sketch {sketch} dimension {id}", path.display());
                assert_eq!(result, expected, "{}", at());
                assert_eq!(worker.to_json(), inline.to_json(), "{}", at());
                assert_eq!(
                    worker.undo_description(),
                    inline.undo_description(),
                    "{}",
                    at()
                );
                assert_eq!(worker.undo(), inline.undo(), "{}", at());
                assert_eq!(worker.to_json(), inline.to_json(), "{} after Undo", at());
            }
        }
    }
    assert!(compared >= 400);
}
