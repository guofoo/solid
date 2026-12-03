//! Review H throw-away: every tracked .solid opens, saves, reopens to the same bytes, tree and volumes.
use solid_engine::{Engine, MeshEngine};
use solid_model::Document;

#[test]
fn review_h_every_file_round_trips() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let list = std::process::Command::new("git").arg("-C").arg(&root).args(["ls-files", "*.solid"]).output().unwrap();
    let mut failures = Vec::new();
    let build_volumes = std::env::var("REVIEW_H_VOLUMES").is_ok();
    for path in String::from_utf8(list.stdout).unwrap().lines() {
        let text = std::fs::read_to_string(root.join(path)).unwrap();
        let version = text.split("\"version\":").nth(1).and_then(|s| s.trim_start().split(|c: char| !c.is_ascii_digit()).next()).unwrap_or("?").to_string();
        let doc = match Document::from_json(&text) { Ok(d) => d, Err(e) => { failures.push(format!("{path} v{version}: open: {e}")); continue; } };
        let saved = doc.to_json();
        let again = match Document::from_json(&saved) { Ok(d) => d, Err(e) => { failures.push(format!("{path} v{version}: reopen: {e}")); continue; } };
        if again.to_json() != saved { failures.push(format!("{path} v{version}: second save differs")); }
        let names = |d: &Document| d.items().iter().map(|i| (i.id, i.name.clone(), d.parent_of(i.id))).collect::<Vec<_>>();
        if names(&doc) != names(&again) { failures.push(format!("{path} v{version}: tree differs")); }
        if build_volumes && version.parse::<u32>().is_ok_and(|v| v >= 29) {
            for r in doc.roots() {
                let a = doc.tagged_solid_of(r.id).map(|s| MeshEngine::new().build(&s).map(|m| (m.exact, m.volume)));
                let b = again.tagged_solid_of(r.id).map(|s| MeshEngine::new().build(&s).map(|m| (m.exact, m.volume)));
                let same = match (&a, &b) {
                    (Some(Ok(x)), Some(Ok(y))) => x.0 == y.0 && (x.1 - y.1).abs() < 1e-9,
                    (Some(Err(x)), Some(Err(y))) => x.message == y.message,
                    (None, None) => true,
                    _ => false,
                };
                if !same { failures.push(format!("{path} v{version} {}: {:?} vs {:?}", r.name, a.map(|x| x.map(|m| m).map_err(|e| e.message)), b.map(|x| x.map_err(|e| e.message)))); }
            }
            eprintln!("built {path} v{version}");
        }
    }
    eprintln!("FAILURES:\n{}", failures.join("\n"));
    assert!(failures.is_empty());
}

#[test]
fn review_h_channel_diff() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("docs/notes/2026-12-02/by-hand-5/channel.solid")).unwrap();
    let a = Document::from_json(&text).unwrap().to_json();
    let b = Document::from_json(&a).unwrap().to_json();
    let c = Document::from_json(&b).unwrap().to_json();
    eprintln!("third == second: {}", c == b);
    let out = "/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewH/out";
    std::fs::write(format!("{out}/channel-save1.solid"), &a).unwrap();
    std::fs::write(format!("{out}/channel-save2.solid"), &b).unwrap();
}
