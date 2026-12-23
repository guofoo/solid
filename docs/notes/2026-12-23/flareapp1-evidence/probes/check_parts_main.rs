use solid_engine::MeshEngine;
use solid_model::Document;
use std::time::Duration;

const FINAL: Duration = Duration::from_secs(120);

#[test]
fn check_new_parts_open_on_main() {
    for path in [
        "/Users/edwardtan/git/solid-new/.worktrees/new/agyD/app/src/finish/reach_parts/flared-arc.solid",
        "/Users/edwardtan/git/solid-new/.worktrees/new/agyD/app/src/refresh/tests/bar_answers/triangle-fillet.solid",
    ] {
        let doc = Document::open(std::path::Path::new(path)).unwrap();
        let root = doc.roots().last().unwrap().id;
        let m = MeshEngine::new().build_within(&doc.tagged_solid_of(root).unwrap(), FINAL).unwrap();
        println!("main opened {path}: root={root} exact={} V={:.3}", m.exact, m.volume);
    }
}
