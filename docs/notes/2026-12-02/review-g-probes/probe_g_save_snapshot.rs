//! Review G probe: Save now serialises a snapshot on the file worker. Its bytes must be the
//! bytes the live document wrote before. Throw-away.
use solid_model::Document;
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
fn probe_g_snapshot_save_writes_the_live_documents_bytes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    walk(&root, &mut files);
    walk(Path::new("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewG/fixtures"), &mut files);
    let (mut same, mut differ, mut unopened) = (0, Vec::new(), 0);
    for file in &files {
        let Ok(mut doc) = Document::open(file) else { unopened += 1; continue };
        for round in 0..2 {
            let live = doc.to_json();
            let snap = doc.save_snapshot().into_document().to_json();
            let live_ok = doc.prepare_save(file).is_ok();
            let snap_ok = doc.save_snapshot().into_document().prepare_save(file).is_ok();
            if live == snap && live_ok == snap_ok { same += 1 } else {
                let at = live.bytes().zip(snap.bytes()).position(|(a, b)| a != b).unwrap_or(live.len().min(snap.len()));
                differ.push(format!("{} round {round}: first difference at byte {at}: live {:?} snapshot {:?}; ok {live_ok}/{snap_ok}",
                    file.display(), &live[at.saturating_sub(40)..(at + 60).min(live.len())], &snap[at.saturating_sub(40)..(at + 60).min(snap.len())]));
            }
            // Second round: the same file once edited.
            let Some(id) = doc.items().first().map(|i| i.id) else { break };
            doc.rename(id, "Probe G");
        }
    }
    eprintln!("{} files, {same} identical, {} differ, {unopened} did not open", files.len(), differ.len());
    for d in &differ { eprintln!("DIFF {d}"); }
    assert!(differ.is_empty());
}
