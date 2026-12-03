//! Review G probe: build parts as the app does and dump their display meshes for the
//! viewport's differential pick test. Throw-away.
use solid_engine::{DisplayWorker, Job};
use solid_model::Document;
use std::io::Write;
use std::path::Path;
use std::sync::mpsc;

const OUT: &str = "/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewG/meshes";

fn dump(name: &str, mesh: &solid_engine::Mesh) {
    let mut out = Vec::new();
    let w32 = |out: &mut Vec<u8>, v: u32| out.extend(v.to_le_bytes());
    let wf = |out: &mut Vec<u8>, v: f32| out.extend(v.to_le_bytes());
    w32(&mut out, mesh.positions.len() as u32);
    for p in &mesh.positions { for v in p { wf(&mut out, *v); } }
    w32(&mut out, mesh.normals.len() as u32);
    for p in &mesh.normals { for v in p { wf(&mut out, *v); } }
    w32(&mut out, mesh.indices.len() as u32);
    for i in &mesh.indices { w32(&mut out, *i); }
    w32(&mut out, mesh.edges.len() as u32);
    for e in &mesh.edges { for p in e { for v in p { wf(&mut out, *v); } } }
    w32(&mut out, mesh.edge_of.len() as u32);
    for i in &mesh.edge_of { w32(&mut out, *i); }
    w32(&mut out, mesh.face_of.len() as u32);
    for i in &mesh.face_of { w32(&mut out, *i); }
    for v in mesh.min { wf(&mut out, v); }
    for v in mesh.max { wf(&mut out, v); }
    std::fs::File::create(Path::new(OUT).join(name)).unwrap().write_all(&out).unwrap();
}

#[test]
#[ignore]
fn probe_g_dump_meshes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = [
        root.join("tools/gate/parts/enclosure.solid"),
        root.join("tools/gate/parts/flange.solid"),
        root.join("tools/gate/parts/bracket.solid"),
        root.join("tools/gate/parts/knob.solid"),
        root.join("samples/plate.solid"),
        root.join("samples/handle-and-funnel.solid"),
        Path::new(OUT).join("../fixtures/pattern-grid.solid"),
    ];
    for file in files {
        let doc = Document::open(&file).unwrap();
        let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
        let bodies: Vec<_> = doc.roots().into_iter().filter(|i| i.is_body())
            .filter_map(|i| Some((i.id, doc.tagged_solid_of(i.id)?))).collect();
        let (send, wake) = mpsc::channel();
        let worker = DisplayWorker::new(move || { let _ = send.send(()); });
        let mut pending: Vec<u64> = bodies.iter().map(|(id, _)| *id).collect();
        worker.submit(Job { revision: 1, bodies });
        while !pending.is_empty() {
            while worker.poll_retry().is_some() {}
            if let Some((built, last)) = worker.poll() {
                if !last { continue; }
                for (id, result) in built.bodies {
                    pending.retain(|p| *p != id);
                    if let Ok(mesh) = result {
                        eprintln!("{stem}-{id}: {} triangles, {} segments, exact {}", mesh.indices.len() / 3, mesh.edges.len(), mesh.exact);
                        dump(&format!("{stem}-{id}.mesh"), &mesh);
                    }
                }
            } else {
                let _ = wake.recv_timeout(std::time::Duration::from_secs(600));
            }
        }
    }
}
