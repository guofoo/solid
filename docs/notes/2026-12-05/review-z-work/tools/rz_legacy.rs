//! Reviewer Z: a file before version 8 (directed angles read the old way) whose sketch meets its
//! tolerance and is not at the floor.
use solid_model::Document;
#[test]
fn rz_legacy() {
    for (tag, version) in [("v7", 7), ("v9", 9)] {
        let text = format!(r#"{{"format":"solid-document","version":{version},"items":[{{"id":1,"name":"Profile","position":[0,0,0],"rotation":[0,0,0],"visible":true,"color":[1,2,3],"sketch":{{"plane":"xy","points":[{{"id":1,"at":[0,0]}},{{"id":2,"at":[10,0]}},{{"id":3,"at":[10.000000001,0.000000001]}},{{"id":4,"at":[7,6]}}],"curves":[{{"id":1,"type":"line","a":1,"b":2}},{{"id":2,"type":"line","a":3,"b":4}}],"constraints":[{{"id":1,"type":"fix","point":1}},{{"id":2,"type":"coincident","a":2,"b":3}}],"outlines":[]}}}}]}}"#);
        match Document::from_json(&text) {
            Ok(d) => println!("LEGACY {tag}: modified {} notes {:?}\n  saved {}", d.is_modified(), d.open_notes(), d.to_json().lines().filter(|l| l.contains("points")).collect::<Vec<_>>().join(" ")),
            Err(e) => println!("LEGACY {tag}: refused {e}"),
        }
    }
}
