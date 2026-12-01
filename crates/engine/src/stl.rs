//! Binary STL export of placed display meshes.

use crate::display::{cross, dot, sub, unit};
use crate::Mesh;
use std::io::{self, Write};

/// Writes bodies as one binary STL (millimetres). Each mesh is placed by its 3x4 matrix.
pub fn write_stl<W: Write>(bodies: &[(&Mesh, [[f64; 4]; 3])], out: &mut W) -> io::Result<()> {
    // Count first so the header is correct even for writers that cannot seek.
    let mut count = 0u32;
    for_each_facet(bodies, |_| {
        count = count
            .checked_add(1)
            .ok_or_else(|| invalid("Too many triangles for binary STL."))?;
        Ok(())
    })?;

    let mut header = [0; 80];
    let label = b"Binary STL by Solid";
    header[..label.len()].copy_from_slice(label);
    out.write_all(&header)?;
    out.write_all(&count.to_le_bytes())?;

    for_each_facet(bodies, |facet| {
        let mut record = [0; 50];
        for (field, value) in record[..48]
            .chunks_exact_mut(4)
            .zip(facet.into_iter().flatten())
        {
            field.copy_from_slice(&value.to_le_bytes());
        }
        out.write_all(&record)
    })
}

fn for_each_facet(
    bodies: &[(&Mesh, [[f64; 4]; 3])],
    mut visit: impl FnMut([[f32; 3]; 4]) -> io::Result<()>,
) -> io::Result<()> {
    let precision = || invalid("The model is too far from the origin for STL.");
    for (mesh, matrix) in bodies {
        if mesh.lost_display_facets { return Err(precision()); }
        let mut exact_min = [f64::INFINITY; 3];
        let mut exact_max = [f64::NEG_INFINITY; 3];
        let mut rounded_min = exact_min;
        let mut rounded_max = exact_max;
        let mut six_volume = 0.;
        let mut origin = None;
        let mut emitted = false;
        let triangles = mesh.indices.chunks_exact(3);
        if !triangles.remainder().is_empty() {
            return Err(invalid("The mesh has an incomplete triangle."));
        }
        for triangle in triangles {
            let mut points = [[0.0; 3]; 3];
            for (point, &index) in points.iter_mut().zip(triangle) {
                let &[x, y, z] = mesh.positions.get(index as usize).ok_or_else(|| {
                    invalid("A mesh triangle names a vertex that does not exist.")
                })?;
                let local = matrix.map(|[a, b, c, _]| a * f64::from(x) + b * f64::from(y) + c * f64::from(z));
                *point = std::array::from_fn(|i| (local[i] + matrix[i][3]) as f32);
                for i in 0..3 {
                    exact_min[i] = exact_min[i].min(local[i]);
                    exact_max[i] = exact_max[i].max(local[i]);
                    rounded_min[i] = rounded_min[i].min(f64::from(point[i]));
                    rounded_max[i] = rounded_max[i].max(f64::from(point[i]));
                }
                if !point.iter().all(|c| c.is_finite()) {
                    return Err(precision());
                }
            }
            // Calculate the normal from the coordinates the file will actually contain.
            let [a, b, c] = points.map(|point| point.map(f64::from));
            if let Some(normal) = unit(cross(sub(b, a), sub(c, a))) {
                visit([normal.map(|n| n as f32), points[0], points[1], points[2]])?;
                let origin = *origin.get_or_insert(a);
                six_volume += dot(sub(a, origin), cross(sub(b, a), sub(c, a)));
                emitted = true;
            } else {
                let [a, b, c] = [triangle[0], triangle[1], triangle[2]].map(|i| mesh.positions[i as usize].map(f64::from));
                if cross(sub(b, a), sub(c, a)) != [0.; 3] { return Err(precision()); }
            }
        }
        let [u, v, w] = matrix.map(|[x, y, z, _]| [x, y, z]);
        if !emitted || distorted(mesh.tessellated_volume.unwrap_or(mesh.volume) * dot(u, cross(v, w)), six_volume / 6.)
            || (0..3).any(|i| distorted(exact_max[i] - exact_min[i], rounded_max[i] - rounded_min[i])) {
            return Err(precision());
        }
    }
    Ok(())
}

// One part in a thousand, including precision lost when generating display vertices.
pub(crate) fn distorted(before: f64, after: f64) -> bool {
    (after - before).abs() > 0.001 * before.abs()
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
