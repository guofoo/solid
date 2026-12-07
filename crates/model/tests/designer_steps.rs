//! step3 (decisions N-109, N-133): two designers' parts that could not be written to STEP. Each
//! has a fillet round the foot of a round boss, cut off by the web's flat side faces; the edge
//! where the fillet's torus meets the side face was fitted to four times the kernel's tolerance
//! and lay 2.3e-5 mm (the link) and 1.3e-5 mm (the lever) off the torus, and the export's own
//! read-back refused the file, which states 1e-5 mm ("a boundary edge lies off its surface").
//! Each document is written to STEP and read back by our importer: one body, whose volume is the
//! volume written to 1e-8 relative. The kernel's side of it is held by the facade's table,
//! `vendor/csg_brep_model/tests/kernel_fitted_edges.rs`.
use solid_engine::{import_step, StepFile};
use solid_model::Document;
use std::path::Path;

fn notes(path: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes").join(path)
}

/// The by-hand sessions' parts: the connecting link of session 10, session 9's changed lever.
const PARTS: [&str; 2] = ["2026-12-06/by-hand-10/parts/link.solid", "2026-12-04/by-hand-9/parts/lever-changed.solid"];

#[test]
fn the_link_and_the_changed_lever_are_written_to_step_and_read_back() {
    let mut wrong = Vec::new();
    for part in PARTS {
        let doc = Document::open(&notes(part)).unwrap();
        let roots: Vec<_> = doc.roots().into_iter().filter(|r| r.is_body()).collect();
        assert_eq!(roots.len(), 1, "{part}: {} bodies", roots.len());
        let root = &roots[0];
        let solid = doc.tagged_solid_of(root.id).unwrap();
        let mut file = StepFile::default();
        let written = match file.add(&root.name, &solid, root.position, root.rotation) {
            Ok((volume, _)) => volume,
            Err(e) => {
                wrong.push(format!("{part}: not written: {e:?}"));
                continue;
            }
        };
        let text = String::from_utf8(file.finish().unwrap()).unwrap();
        match import_step(&text) {
            Ok(back) if back.bodies.len() == 1 => {
                let read = back.bodies[0].1.volume();
                eprintln!("{part}: {written:.9} mm3 written, {read:.9} read back ({:+.2e} relative)", (read - written) / written);
                if ((read - written) / written).abs() > 1e-8 {
                    wrong.push(format!("{part}: {read} mm3 read back for {written} written"));
                }
            }
            Ok(back) => wrong.push(format!("{part}: {} bodies read back ({:?})", back.bodies.len(), back.omitted)),
            Err(e) => wrong.push(format!("{part}: refused at the read-back: {e}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
