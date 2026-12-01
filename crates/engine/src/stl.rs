//! Binary STL export of placed display meshes.

use crate::display::{cross, sub, unit};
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
                *point = matrix.map(|[a, b, c, t]| {
                    (a * f64::from(x) + b * f64::from(y) + c * f64::from(z) + t) as f32
                });
                if !point.iter().all(|c| c.is_finite()) {
                    return Err(precision());
                }
            }
            // Calculate the normal from the coordinates the file will actually contain.
            let [a, b, c] = points.map(|point| point.map(f64::from));
            if let Some(normal) = unit(cross(sub(b, a), sub(c, a))) {
                visit([normal.map(|n| n as f32), points[0], points[1], points[2]])?;
                emitted = true;
            } else {
                let [a, b, c] = [triangle[0], triangle[1], triangle[2]].map(|i| mesh.positions[i as usize].map(f64::from));
                if cross(sub(b, a), sub(c, a)) != [0.; 3] { return Err(precision()); }
            }
        }
        if !emitted { return Err(precision()); }
    }
    Ok(())
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
