//! Review J: open each listed file; print whether this build reads it, its words, and whether it saves to the same bytes.
#[test]
fn review_j_versions() {
    let list = std::env::var("REVIEWJ_FILES").unwrap();
    for path in std::fs::read_to_string(list).unwrap().lines() {
        let text = std::fs::read_to_string(path).unwrap();
        let version = text.split("\"version\":").nth(1).map(|s| s.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect::<String>()).unwrap_or_default();
        match solid_model::Document::from_json(&text) {
            Ok(d) => println!("VERSIONS {path} v{version}: OK same-bytes {} writes v{}", d.to_json() == text, d.to_json().split("\"version\":").nth(1).map(|s| s.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect::<String>()).unwrap_or_default()),
            Err(e) => println!("VERSIONS {path} v{version}: REFUSED {e}"),
        }
    }
}
