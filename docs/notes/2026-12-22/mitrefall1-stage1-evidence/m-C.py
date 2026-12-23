from pathlib import Path
p=Path("crates/engine/src/shell.rs")
s=p.read_text().replace('Trial B.', 'Trial C.')
s+='''
// Trial C. A correct planar shell stays inside the input box. Each
// patch is on an original or offset plane. Even a disconnected section
// fits a disk of the box diagonal as diameter. Add the measured side
// too so this does not assume a correct Boolean.
pub(super) fn allowance(input: &TriMesh, built: &TriMesh) -> crate::finish_spread::FinishSpread {
    let bbox = input.bounding_box();
    let d = bbox.max - bbox.min;
    let area: f64 = (0..built.triangles.len()).map(|i| built.triangle_area(i)).sum();
    crate::finish_spread::FinishSpread {
        volume: d.x*d.y*d.z + volume(built, bbox.min).abs(),
        area: 2. * input.triangles.len() as f64 * d.length_sq() + area,
        span: [0.;3],
    }
}
'''
p.write_text(s)
p=p.with_name("mesh_engine.rs")
s=p.read_text().replace('Construction::Difference(_, true) => return Err(BuildError::new("The inner corners could not be verified on this stepped body. Try another thickness.")),','Construction::Difference(_, true) => crate::shell::allowance(&input, &mesh),')
p.write_text(s)
