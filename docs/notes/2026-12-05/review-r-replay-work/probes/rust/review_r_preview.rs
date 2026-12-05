//! Review R (throw-away, scratch copy only): does the display's preview decide the same copies as the exact build?
use solid_engine::{Engine, MeshEngine};
use solid_model::Document;
#[test]
fn preview_and_exact_agree_on_the_copies_cut() {
    let dir = std::env::var("REVIEW_R_WORK").unwrap();
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "solid") && !p.to_string_lossy().contains("reopen") && !p.to_string_lossy().contains("imported")).collect();
    names.sort();
    for path in names {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let Ok(doc) = Document::from_json(&text) else { continue };
        let Some(root) = doc.items().last().map(|i| i.id) else { continue };
        let Some(recipe) = doc.tagged_solid_of(root) else { continue };
        let says = |r: Result<std::sync::Arc<solid_engine::Mesh>, solid_engine::BuildError>| match r {
            Ok(m) => format!("{} {:.3} {:?}", if m.exact { "exact" } else { "approx" }, m.volume, m.hole_counts.iter().map(|c| (c.owner, c.cut, c.of)).collect::<Vec<_>>()),
            Err(e) => format!("failed {:?} {}", e.hole_failure.as_ref().map(|f| (f.0.cut, f.0.of)), e.message.chars().take(90).collect::<String>()),
        };
        let exact = says(MeshEngine::new().build_within(&recipe, std::time::Duration::from_secs(120)));
        let preview = says(MeshEngine::mesh_only().build(&recipe));
        println!("PREVIEW {} | exact: {exact} | preview: {preview}", path.file_name().unwrap().to_string_lossy());
    }
}
