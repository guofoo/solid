//! Reviewer Z's probe (private copy only): open each listed file, save, open the save, save again.
use solid_model::Document;
use std::io::Write;
use std::path::Path;

fn lists(doc: &Document) -> Vec<String> {
    let mut out = Vec::new();
    for item in doc.items() {
        let Some(g) = doc.sketch_geometry(item.id) else { continue };
        let s = match doc.sketch_state(item.id) {
            Some(s) => format!("{:?}\t{}\t{:?}\t{:?}\t{:?}", s.state, s.freedom, s.free_points, s.free_radii, s.redundant),
            None => match g.inspect(None) {
                Ok(_) => "refused-in-doc\tbut-detached-solves".into(),
                Err(e) => format!("refused\t{:?}\t{}", e.failing, e.message),
            },
        };
        out.push(format!("{}\t{}", item.id, s));
    }
    out
}

#[test]
fn rz_probe() {
    let list = std::env::var("RZ_LIST").unwrap();
    let root = std::env::var("RZ_ROOT").unwrap();
    let out = std::env::var("RZ_OUT").unwrap();
    let mut table = std::fs::File::create(Path::new(&out).join("lists.tsv")).unwrap();
    for file in std::fs::read_to_string(&list).unwrap().lines() {
        let text = std::fs::read_to_string(Path::new(&root).join(file)).unwrap();
        let safe = file.replace('/', "__");
        match Document::from_json(&text) {
            Err(e) => { writeln!(table, "{file}\tOPEN-ERROR\t{e}").unwrap(); }
            Ok(first) => {
                let s1 = first.to_json();
                std::fs::write(Path::new(&out).join(format!("{safe}.1")), &s1).unwrap();
                for l in lists(&first) { writeln!(table, "{file}\topened\t{}\t{}", first.is_modified(), l).unwrap(); }
                writeln!(table, "{file}\tnotes\t{:?}", first.open_notes()).unwrap();
                match Document::from_json(&s1) {
                    Err(e) => { writeln!(table, "{file}\tREOPEN-ERROR\t{e}").unwrap(); }
                    Ok(second) => {
                        let s2 = second.to_json();
                        std::fs::write(Path::new(&out).join(format!("{safe}.2")), &s2).unwrap();
                        for l in lists(&second) { writeln!(table, "{file}\treopened\t{}\t{}", second.is_modified(), l).unwrap(); }
                    }
                }
            }
        }
    }
}
