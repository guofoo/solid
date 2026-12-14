// Round 5, A2 (a): every sketch of the body table's inputs (and the builds-as-tag fixtures and
// review AQ's tag-made parts) that has references to a part, resolved as the draw route resolves
// it (`sketch_plane_query`, built): the error the draw route gives and whether it keeps the pose.
// Run once as the head is (ReferenceSketch::profile) and once with ROUND5_BUILT=1 (built_profile);
// the two outputs are compared outside. Also, for every sketch, whether its inspection
// (Sketch::inspect: the endpoint test at the zero) fails, with the solver's words. Not committed.
use solid_engine::{Engine, MeshEngine};
use solid_model::{Document, Kind};
use std::path::PathBuf;

#[test]
fn draw_route_over_the_corpus() {
    let t = PathBuf::from(std::env::var("T").unwrap());
    let extra = PathBuf::from(std::env::var("X").unwrap());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let list = std::fs::read_to_string(t.join("list")).unwrap();
    let names: Vec<String> = list.lines().map(String::from).collect();
    let mut paths: Vec<(String, PathBuf)> = names.iter().map(|l| (format!("source {l}"), root.join(l))).collect();
    let mut tags: Vec<_> = std::fs::read_dir(t.join("tag")).unwrap().map(|e| e.unwrap().path()).collect();
    tags.sort();
    for p in tags {
        let i: usize = p.file_stem().unwrap().to_string_lossy().parse().unwrap();
        paths.push((format!("tag {:04} {}", i, names.get(i).cloned().unwrap_or(format!("made{}", i - names.len()))), p));
    }
    let mut more: Vec<_> = std::fs::read_dir(&extra).unwrap().map(|e| e.unwrap().path()).collect();
    more.sort();
    for p in more { paths.push((format!("extra {}", p.file_name().unwrap().to_string_lossy()), p)); }
    let mut engine = MeshEngine::new();
    let (mut files, mut sketches, mut referenced, mut refused, mut uninspected) = (0, 0, 0, 0, 0);
    for (label, path) in &paths {
        let Ok(doc) = Document::open(path) else { println!("NOOPEN {label}"); continue };
        files += 1;
        let ids: Vec<_> = doc.sketches().map(|i| (i.id, i.name.clone())).collect();
        for (id, name) in ids {
            sketches += 1;
            let Kind::Sketch(s) = &doc.item(id).unwrap().kind else { unreachable!() };
            if doc.sketch_state(id).is_none() {
                uninspected += 1;
                let why = doc.sketch_geometry(id).map(|g| g.inspect(None).err().map(|e| e.message));
                println!("UNINSPECTED {label} | {name}: {why:?}");
            }
            let has_refs = s.curves.iter().any(|(c, _)| s.is_part_curve(*c)) || doc.has_projected_part_references(id);
            if !has_refs { continue; }
            referenced += 1;
            let Some(query) = doc.sketch_plane_query(id) else { println!("REF {label} | {name}: no query"); continue };
            match engine.build(&query) {
                Ok(m) => {
                    if m.sketch_error.is_some() { refused += 1; }
                    let pose = m.sketch_geometry.as_ref().map(|g| {
                        g.points.iter().map(|(p, at)| format!("{p}:({:.9},{:.9})", at[0], at[1])).collect::<Vec<_>>().join(" ")
                    });
                    println!("REF {label} | {name}: error {:?} pose {}", m.sketch_error.as_ref().map(|e| e.message.clone()), pose.as_deref().unwrap_or("none"));
                }
                Err(e) => { refused += 1; println!("REF {label} | {name}: build error {}", e.message); }
            }
        }
    }
    println!("files {files} sketches {sketches} referenced {referenced} draw-route errors {refused} uninspected {uninspected}");
}
