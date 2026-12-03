//! Review J: hand-edited files with the new fields out of range: refused in words, never a panic.
use solid_engine::{Engine, MeshEngine};
use solid_model::Document;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn try_file(label: &str, text: &str) {
    let r = catch_unwind(AssertUnwindSafe(|| {
        match Document::from_json(text) {
            Err(e) => format!("REFUSED {e}"),
            Ok(doc) => {
                let mut e = MeshEngine::new();
                let mut out = format!("OPENED modified {} notes {:?};", doc.is_modified(), doc.open_notes());
                let ids: Vec<_> = doc.roots().iter().map(|i| i.id).collect();
                for id in ids {
                    if let Some(s) = doc.tagged_solid_of(id) {
                        out += &format!(" root {id}: {:?};", e.build(&s).map(|m| format!("{:.3}", m.volume)).map_err(|x| x.message.clone()));
                    }
                }
                let sketches: Vec<_> = doc.sketches().map(|i| i.id).collect();
                for s in sketches {
                    if let Some(q) = doc.sketch_plane_query(s) {
                        out += &format!(" sketch {s}: {:?};", e.build(&q).map(|m| m.sketch_error.as_ref().map(|x| x.message.clone())).map_err(|x| x.message.clone()));
                    }
                }
                let again = doc.to_json();
                out += &format!(" reopen {:?}", Document::from_json(&again).map(|_| "ok").map_err(|x| x));
                out
            }
        }
    }));
    match r {
        Ok(s) => println!("HOSTILE {label}: {}", s.chars().take(500).collect::<String>()),
        Err(_) => println!("HOSTILE {label}: PANIC"),
    }
}

#[test]
fn review_j_hostile_files() {
    let dir = std::env::var("REVIEWJ_VERSIONS").unwrap();
    let read = |n: &str| std::fs::read_to_string(format!("{dir}/{n}")).unwrap();
    let v38 = read("v38.solid");
    for (label, from, to) in [
        ("v38 from_end -5", "\"from_end\": 20.0", "\"from_end\": -5.0"),
        ("v38 from_end 1e308", "\"from_end\": 20.0", "\"from_end\": 1e308"),
        ("v38 from_end 1e999", "\"from_end\": 20.0", "\"from_end\": 1e999"),
        ("v38 angle 1e300", "\"angle\": 0.0", "\"angle\": 1e300"),
        ("v38 angle string", "\"angle\": 0.0", "\"angle\": \"x\""),
        ("v38 upper 1", "\"upper\": false", "\"upper\": 1"),
        ("v38 cylinder missing angle", ", \"angle\": 0.0", ""),
        ("v38 at version 37", "\"version\": 38", "\"version\": 37"),
    ] { try_file(label, &v38.replacen(from, to, 1)); }
    let v40 = read("v40.solid");
    for (label, from, to) in [
        ("v40 fixed_stock body 99", "\"body\": 2,", "\"body\": 99,"),
        ("v40 fixed_stock body = its own sketch 3", "\"body\": 2,", "\"body\": 3,"),
        ("v40 fixed_stock body = its own boss 4", "\"body\": 2,", "\"body\": 4,"),
        ("v40 separate string", "\"separate\": false", "\"separate\": \"no\""),
    ] { try_file(label, &v40.replacen(from, to, 1)); }
    let v41 = read("v41.solid");
    for (label, from, to) in [
        ("v41 part curve source 99", "[[1,3,1],[2,5,2]]", "[[1,3,99],[2,5,2]]"),
        ("v41 part curve source = the sketch 3", "[[1,3,1],[2,5,2]]", "[[1,3,3],[2,5,2]]"),
        ("v41 part curve id 77", "[[1,3,1],[2,5,2]]", "[[77,3,1],[2,5,2]]"),
        ("v41 part curves duplicated", "[[1,3,1],[2,5,2]]", "[[1,3,1],[1,3,1]]"),
    ] { try_file(label, &v41.replacen(from, to, 1)); }
    let v39 = read("v39.solid");
    for (label, from, to) in [
        ("v39 measure sideways", "\"measure\": \"nearest_inside\"", "\"measure\": \"sideways\""),
        ("v39 rim 99", "\"rim\": 1,", "\"rim\": 99,"),
        ("v39 point 99", "\"point\": 1, \"rim\"", "\"point\": 99, \"rim\""),
        ("v39 value -3", "\"value\": 7.000000000000002", "\"value\": -3.0"),
    ] { try_file(label, &v39.replacen(from, to, 1)); }
}
