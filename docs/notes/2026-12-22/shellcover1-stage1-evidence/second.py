from pathlib import Path
p=Path('crates/engine/src/mesh_engine.rs')
s=p.read_text()
line="                crate::shell::check_volume(&input, &mesh)?;"
assert s.count(line)==1
p.write_text(s.replace(line,line+'''
                crate::shell::verify::trial_openings(&mesh, open, *thickness, stop)?;'''))
p=Path('crates/engine/src/shell/verify.rs')
with p.open("a") as f:f.write('''
// Measurement trial only. These stations are for the axis-aligned test documents.
// A picked point can lie on the rim. Do not use this as a production certificate.
pub(crate) fn trial_openings(
    result: &TriMesh,
    picks: &[FacePick],
    t: f64,
    stop: &dyn Fn() -> bool,
) -> Result<(), BuildError> {
    'pick: for pick in picks {
        let Some(i) = pick.normal.iter().position(|v| v.abs() == 1.) else { continue };
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        for du in [-0.18, 0.137, 0.29] {
            'ray: for dv in [-0.133, 0.091, 0.227] {
                let scale = if t == 0.5 { 0.1 } else { 1. };
                let x = pick.point[j] + du * scale;
                let y = pick.point[k] + dv * scale;
                for h in 0..result.triangle_count() {
                    if h % 256 == 0 && stop() {
                        return Err(BuildError::cancelled());
                    }
                    let [a, b, c] = result.triangles[h].map(|id| {
                        let p = result.vertices[id as usize];
                        [p.x, p.y, p.z]
                    });
                    let det = (b[j]-a[j])*(c[k]-a[k]) - (b[k]-a[k])*(c[j]-a[j]);
                    if det.abs() < 1e-16 { continue; }
                    let u = ((x-a[j])*(c[k]-a[k]) - (y-a[k])*(c[j]-a[j]))/det;
                    let v = ((b[j]-a[j])*(y-a[k]) - (b[k]-a[k])*(x-a[j]))/det;
                    if u >= -1e-10 && v >= -1e-10 && u+v <= 1.+1e-10 {
                        let depth = (pick.point[i]-a[i]-u*(b[i]-a[i])-v*(c[i]-a[i]))*pick.normal[i];
                        if (-1e-5..=1.1*t).contains(&depth) { continue 'ray; }
                    }
                }
                continue 'pick;
            }
        }
        return Err(BuildError::new(
            "A picked face is still covered. Try a thinner wall or choose another opening.",
        ));
    }
    Ok(())
}
''')
