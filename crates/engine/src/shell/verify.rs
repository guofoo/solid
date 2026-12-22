//! V5. The fallback must excavate the body. A narrow kept face need
//! not have an inner partner, so use distances to all kept triangles.
use super::{direct, BuildError, FacePick, Solid, TriMesh};
use makepad_csg_math::{dvec3, Vec3d};
use makepad_csg_mesh::bvh::Bvh;

pub(super) fn failure() -> BuildError {
    BuildError::new(
        "The shell did not leave the requested walls and cavity. Try another thickness.",
    )
}

pub(crate) fn fallback(
    solid: &Solid,
    stock: &TriMesh,
    result: &TriMesh,
    t: f64,
    open: &[(usize, FacePick)],
    sampled: bool,
    stop: &dyn Fn() -> bool,
) -> Result<(), BuildError> {
    if !sampled {
        if !super::known_planar(solid) {
            return Ok(());
        }
        // A cap can disappear at the inset. Its closed reference still
        // gives the volume all the other shifted planes would enclose.
        if let Some(reference) = direct::reference(stock, t, open, stop) {
            let o = stock.bounding_box().min;
            let expected = super::volume(&reference, o);
            let allowance = 0.002_f64
                .max(1e-12 * super::volume(stock, o).abs())
                .max(1e-7 * expected.abs());
            if (expected - super::volume(result, o)).abs() > allowance {
                return Err(failure());
            }
            return Ok(());
        }
        if !direct::single_caps(stock, open) {
            return Ok(());
        }
    }
    let bb = stock.bounding_box();
    let eps = (bb.size().length() * 2e-14).max(1e-7).min(t * 0.01);
    let kept_face = |mesh: &TriMesh, i| !open.iter().any(|&(_, p)| direct::on_cap(mesh, i, p, eps));
    let mut kept = TriMesh::new();
    kept.vertices = stock.vertices.clone();
    kept.triangles = stock
        .triangles
        .iter()
        .enumerate()
        .filter(|&(i, _)| kept_face(stock, i))
        .map(|(_, tri)| *tri)
        .collect();
    if kept.triangles.is_empty() {
        return Ok(());
    }
    let walls = Bvh::build(&kept);
    if !sampled {
        for (j, tri) in result.triangles.iter().enumerate() {
            if j % 256 == 0 && stop() {
                return Err(BuildError::cancelled());
            }
            if !kept_face(result, j) {
                continue;
            }
            for &k in tri {
                if let Some((d, _, _)) = walls.closest(result.vertices[k as usize]) {
                    // Ignore vertices on the outer skin and the finish band.
                    if d > 0.002_f64.min(t / 10.) && d < t - 0.002 {
                        return Err(failure());
                    }
                }
            }
        }
    }
    let src = Bvh::build(stock);
    let dst = Bvh::build(result);
    let mut deep = false;
    let mut inspect = |p: Vec3d| -> Result<bool, BuildError> {
        if !src.inside(p) {
            return Ok(false);
        }
        let Some((d, _, _)) = walls.closest(p) else {
            return Ok(false);
        };
        if d > t + eps {
            if !dst.inside(p) {
                return Ok(sampled);
            }
            // At a re-entrant edge the mitre runs past the triangles.
            // It stays in the strip swept by at least one extended face
            // plane as it moves inward. Only reject material clear of
            // every such strip. A degenerate normal proves nothing.
            if !deep {
                for i in 0..kept.triangle_count() {
                    if i % 256 == 0 && stop() {
                        return Err(BuildError::cancelled());
                    }
                    let (a, _, _) = kept.triangle_vertices(i);
                    let n = kept.triangle_normal(i);
                    if !n.is_finite() || (p - a).dot(n).abs() <= t + eps {
                        return Ok(false);
                    }
                }
                if !sampled {
                    return Err(failure());
                }
                deep = true;
            }
        } else if !sampled && d > eps && d < t * 0.8 && !dst.inside(p) {
            return Err(failure());
        }
        Ok(false)
    };
    // For a sampled wall only reject when every deep probe is material.
    // One witness of air is enough to finish that check.
    let d = bb.size();
    const GRID: [f64; 3] = [0.21, 0.5, 0.79];
    for x in GRID {
        for y in GRID {
            for z in GRID {
                if inspect(bb.min + dvec3(d.x * x, d.y * y, d.z * z))? {
                    return Ok(());
                }
            }
        }
    }
    for i in 0..kept.triangle_count() {
        if stop() {
            return Err(BuildError::cancelled());
        }
        let (a, b, c) = kept.triangle_vertices(i);
        let n = kept.triangle_normal(i);
        if !n.is_finite() {
            continue;
        }
        for k in [0.5, 1.9, 3.] {
            if inspect((a + b + c) / 3. - n * (k * t))? {
                return Ok(());
            }
        }
    }
    if sampled && deep {
        return Err(failure());
    }
    Ok(())
}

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
