//! Review J: every tracked file opened and written with no edit: the same bytes?
#[test]
fn review_j_same_bytes() {
    let list = std::env::var("REVIEWJ_LIST").unwrap();
    let (mut same, mut differ) = (0, 0);
    for path in std::fs::read_to_string(list).unwrap().lines() {
        let text = std::fs::read_to_string(path).unwrap();
        let version = |t: &str| t.split("\"version\":").nth(1).map(|s| s.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect::<String>()).unwrap_or_default();
        match solid_model::Document::from_json(&text) {
            Ok(d) => {
                let out = d.to_json();
                if out == text { same += 1; } else {
                    differ += 1;
                    let first = out.bytes().zip(text.bytes()).position(|(a, b)| a != b).unwrap_or(out.len().min(text.len()));
                    println!("BYTES differ {} v{} -> v{} modified {} notes {:?} at byte {first}: file {:?} written {:?}", path.rsplit('/').next().unwrap(), version(&text), version(&out), d.is_modified(), d.open_notes(),
                        &text[first.saturating_sub(20)..(first + 40).min(text.len())], &out[first.saturating_sub(20)..(first + 40).min(out.len())]);
                }
            }
            Err(e) => println!("BYTES refused {path}: {e}"),
        }
    }
    println!("BYTES same {same} differ {differ}");
}
