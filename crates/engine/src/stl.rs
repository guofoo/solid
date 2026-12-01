//! Binary STL export of placed display meshes.

use crate::display::{cross, dot, sub, unit};
use crate::{Mesh, P3};
use std::collections::HashMap;
use std::io::{self, Write};

const DISTANT: &str =
    "The model is too far from the origin for STL. Move it closer to the origin and export again.";
const LARGE: &str = "The model is too large for STL. Scale it down and export again.";

/// Writes bodies as one binary STL (millimetres). Each mesh is placed by its 3x4 matrix.
pub fn write_stl<W: Write>(bodies: &[(&Mesh, [[f64; 4]; 3])], out: &mut W) -> io::Result<()> {
    // Validate every body before writing even the header of a non-seekable stream.
    let mut count = 0u32;
    let mut surfaces = Vec::with_capacity(bodies.len());
    for &(mesh, matrix) in bodies {
        let (surface, facets) = prepare(mesh, matrix)?;
        count = count
            .checked_add(facets)
            .ok_or_else(|| invalid("Too many triangles for binary STL."))?;
        surfaces.push(surface);
    }

    let mut header = [0; 80];
    let label = b"Binary STL by Solid";
    header[..label.len()].copy_from_slice(label);
    out.write_all(&header)?;
    out.write_all(&count.to_le_bytes())?;
    for surface in surfaces {
        for triangle in surface.triangles {
            let [a, b, c] = corners(&surface.points, triangle);
            let Some(normal) = unit(normal(a, b, c)) else {
                continue;
            };
            let mut record = [0; 50];
            for (field, value) in record[..48]
                .chunks_exact_mut(4)
                .zip([normal, a, b, c].into_iter().flatten())
            {
                field.copy_from_slice(&(value as f32).to_le_bytes());
            }
            out.write_all(&record)?;
        }
    }
    Ok(())
}

struct Surface {
    points: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
}

fn corners(points: &[[f32; 3]], tri: [u32; 3]) -> [P3; 3] {
    tri.map(|i| points[i as usize].map(f64::from))
}

fn normal(a: P3, b: P3, c: P3) -> P3 {
    cross(sub(b, a), sub(c, a))
}

struct Bounds {
    min: P3,
    max: P3,
}

impl Bounds {
    fn empty() -> Self {
        Self {
            min: [f64::INFINITY; 3],
            max: [f64::NEG_INFINITY; 3],
        }
    }
    fn include(&mut self, p: P3) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(p[i]);
            self.max[i] = self.max[i].max(p[i]);
        }
    }
    fn span(&self, i: usize) -> f64 {
        self.max[i] - self.min[i]
    }
}

fn prepare(mesh: &Mesh, matrix: [[f64; 4]; 3]) -> io::Result<(Surface, u32)> {
    if mesh.indices.is_empty() {
        return Err(invalid("The body has no triangles. Check that it has a solid surface and is not too far from the origin for STL."));
    }
    if mesh.indices.len() % 3 != 0 {
        return Err(invalid("The mesh has an incomplete triangle."));
    }

    let linear = matrix.map(|[a, b, c, _]| [a, b, c]);
    let translation = matrix.map(|row| row[3]);
    let local: Vec<_> = mesh
        .positions
        .iter()
        .enumerate()
        .map(|(i, &display)| {
            let source = mesh
                .source_positions
                .get(i)
                .copied()
                .filter(|p| p.map(|v| v as f32) == display)
                .unwrap_or_else(|| display.map(f64::from));
            linear.map(|row| dot(row, source))
        })
        .collect();
    let mut bounds = Bounds::empty();
    let mut triangles = Vec::with_capacity(mesh.indices.len() / 3);
    for triangle in mesh.indices.chunks_exact(3) {
        let ids = [triangle[0], triangle[1], triangle[2]];
        if ids.iter().any(|&i| i as usize >= local.len()) {
            return Err(invalid(
                "A mesh triangle names a vertex that does not exist.",
            ));
        }
        let [a, b, c] = ids.map(|i| local[i as usize]);
        if ![a, b, c].into_iter().flatten().all(f64::is_finite) {
            return Err(invalid(LARGE));
        }
        // Lines in the source have no surface and must not enlarge the reference bounds.
        if normal(a, b, c) == [0.; 3] {
            continue;
        }
        for p in [a, b, c] {
            bounds.include(p);
        }
        triangles.push(ids);
    }
    if (0..3).any(|i| bounds.span(i) > 2. * f64::from(f32::MAX)) {
        return Err(invalid(LARGE));
    }
    let volume = mesh.tessellated_volume.unwrap_or(mesh.volume)
        * dot(linear[0], cross(linear[1], linear[2]));
    if volume == 0. || triangles.is_empty() {
        return Err(invalid("The body has no enclosed volume. Check its dimensions and placement, then export again."));
    }
    let rounded = |offset: P3| {
        local
            .iter()
            .map(|p| std::array::from_fn(|i| (p[i] + offset[i]) as f32))
            .collect::<Vec<_>>()
    };
    let points = rounded(translation);
    match check_surface(&points, &triangles, &bounds, volume) {
        Ok(count) => Ok((Surface { points, triangles }, count)),
        Err(reason) => {
            // Only recommend moving the body if that same tessellation passes near the origin.
            let centre = std::array::from_fn(|i| -0.5 * bounds.min[i] - 0.5 * bounds.max[i]);
            if centre == translation {
                return Err(invalid(reason));
            }
            match check_surface(&rounded(centre), &triangles, &bounds, volume) {
                Ok(_) => Err(invalid(DISTANT)),
                Err(centred_reason) if reason == LARGE => Err(invalid(centred_reason)),
                Err(_) => Err(invalid(reason)),
            }
        }
    }
}

fn check_surface(
    points: &[[f32; 3]],
    triangles: &[[u32; 3]],
    bounds: &Bounds,
    volume: f64,
) -> Result<u32, &'static str> {
    let mut emitted = Bounds::empty();
    let mut edges = HashMap::new();
    let mut count = 0u32;
    let mut six_volume = 0.;
    let mut origin = None;
    for &triangle in triangles {
        let [a, b, c] = corners(points, triangle);
        if ![a, b, c].into_iter().flatten().all(f64::is_finite) {
            return Err(LARGE);
        }
        let n = normal(a, b, c);
        if n == [0.; 3] {
            continue;
        }
        count = count
            .checked_add(1)
            .ok_or("Too many triangles for binary STL.")?;
        for p in [a, b, c] {
            emitted.include(p);
        }
        six_volume += dot(sub(a, *origin.get_or_insert(a)), n);
        // Match the exact serialized coordinates, including seams between shading normals.
        // Opposite signs of zero denote the same STL vertex. Separate closed
        // regions may share a contact edge, with one opposite pair per sheet.
        let [a, b, c] = [a, b, c].map(|p| p.map(|v| ((v as f32) + 0.).to_bits()));
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let (edge, direction) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *edges.entry(edge).or_insert(0_i64) += direction;
        }
    }
    if count == 0
        || (0..3).any(|i| distorted(bounds.span(i), emitted.span(i)))
        || distorted(volume, six_volume / 6.)
    {
        return Err("A feature is too fine for STL to preserve the body's size or volume. Enlarge or simplify the feature and export again.");
    }
    if edges.values().any(|&balance| balance != 0) {
        return Err("A feature is too fine for STL to keep the surface closed. Enlarge or simplify the feature and export again.");
    }
    Ok(count)
}

// One part in a thousand relative to each unrounded axis extent and tessellated volume.
pub(crate) fn distorted(before: f64, after: f64) -> bool {
    !before.is_finite() || !after.is_finite() || (after - before).abs() > 0.001 * before.abs()
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
