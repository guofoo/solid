// Temporary probe (loftmatch1 round 4, table (d)): every tracked part's last row on the triangle route.
use solid_engine::{Engine as _, MeshEngine};
use solid_model::Document;

#[test]
fn zz_all() {
    let root = std::env::var("R4ROOT").unwrap();
    let list = std::fs::read_to_string(std::env::var("R4LIST").unwrap()).unwrap();
    for rel in list.lines() {
        let Ok(text) = std::fs::read_to_string(format!("{root}/{rel}")) else { println!("ALL\t{rel}\tUNREADABLE"); continue };
        let Ok(d) = Document::from_json(&text) else { println!("ALL\t{rel}\tNOT A DOCUMENT"); continue };
        let Some(last) = d.items().last() else { println!("ALL\t{rel}\tEMPTY"); continue };
        let Some(s) = d.tagged_solid_of(last.id) else { println!("ALL\t{rel}\tNO SOLID"); continue };
        eprintln!("PART\t{rel}");
        match MeshEngine::mesh_only().build(&s) {
            Ok(m) => { let v = m.shown_volume(0.); println!("ALL\t{rel}\tvolume={:.9}\tshown={:.9}\terr={:.9}\twritten={}\tstep={}", m.volume, v.value, v.error, solid_engine::rounded_within(v.value, v.error), solid_engine::shown_step(v.error)); }
            Err(e) => println!("ALL\t{rel}\tERROR\t{}", e.message),
        }
    }
}
