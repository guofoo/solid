//! Binary STL export of placed display meshes.

mod contact;

use crate::display::{cross, dot, sub, unit};
use crate::{Mesh, P3};
use std::collections::HashMap;
use std::io::{self, Write};

const DISTANT: &str =
    "The model is too far from the origin for STL. Move it closer to the origin and export again.";
const TOO_MANY: &str = "Too many triangles for binary STL.";
const LARGE: &str = "The model is too large for STL. Scale it down and export again.";

/// Writes bodies as one binary STL (millimetres). Each mesh is placed by its 3x4 matrix.
pub fn write_stl<W: Write>(bodies: &[(&Mesh, [[f64; 4]; 3])], out: &mut W) -> io::Result<()> {
    // Validate every body before writing even the header of a non-seekable stream.
    let surfaces = bodies
        .iter()
        .map(|&(mesh, matrix)| prepare(mesh, matrix))
        .collect::<io::Result<Vec<_>>>()?;
    let (points, count) = round_export(&surfaces, false).map_err(|(body, reason)| {
        // Diagnose a change to one body's shape by centring that body, and a
        // contact between sheets by translating the whole export together.
        if reason == TOO_MANY {
            return invalid(reason);
        }
        let affected = body.map_or(surfaces.as_slice(), |i| std::slice::from_ref(&surfaces[i]));
        match round_export(affected, true) {
            Ok(_) => invalid(DISTANT),
            Err((_, centred_reason)) if reason == LARGE => invalid(centred_reason),
            Err(_) => invalid(reason),
        }
    })?;

    let mut header = [0; 80];
    let label = b"Binary STL by Solid";
    header[..label.len()].copy_from_slice(label);
    out.write_all(&header)?;
    out.write_all(&count.to_le_bytes())?;
    for (surface, points) in surfaces.into_iter().zip(points) {
        for triangle in surface.triangles {
            let [a, b, c] = corners(&points, triangle);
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
    local: Vec<P3>,
    roundoff: Vec<P3>,
    translation: P3,
    bounds: Bounds,
    volume: f64,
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

fn prepare(mesh: &Mesh, matrix: [[f64; 4]; 3]) -> io::Result<Surface> {
    if mesh.indices.is_empty() {
        return Err(invalid("The body has no triangles. Check that it has a solid surface and is not too far from the origin for STL."));
    }
    if mesh.indices.len() % 3 != 0 {
        return Err(invalid("The mesh has an incomplete triangle."));
    }

    let linear = matrix.map(|[a, b, c, _]| [a, b, c]);
    let translation = matrix.map(|row| row[3]);
    // Bound the uncertainty separately for each row of the linear transform.
    // A near-zero sine can carry rotation error from a long input dimension,
    // but an independent axis (an exact zero coefficient) cannot.
    let weights = linear.map(|row| {
        let scale = 4. * f64::EPSILON * row.into_iter().map(f64::abs).fold(0., f64::max);
        row.map(|a| if a == 0. { 0. } else { scale })
    });
    let (local, roundoff): (Vec<_>, Vec<_>) = mesh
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
            (
                linear.map(|row| dot(row, source)),
                weights.map(|row| dot(row, source.map(f64::abs))),
            )
        })
        .unzip();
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
    Ok(Surface {
        local,
        roundoff,
        translation,
        bounds,
        volume,
        triangles,
    })
}

type EdgeUses = HashMap<([u32; 3], [u32; 3]), [u64; 2]>;
type RoundingFailure = (Option<usize>, &'static str);

fn add(a: P3, b: P3) -> P3 {
    std::array::from_fn(|i| a[i] + b[i])
}

fn round_export(
    surfaces: &[Surface],
    centred: bool,
) -> Result<(Vec<Vec<[f32; 3]>>, u32), RoundingFailure> {
    let anchor = surfaces.first().map_or([0.; 3], |s| s.translation);
    let mut centre = [0.; 3];
    if centred {
        let mut bounds = Bounds::empty();
        for s in surfaces {
            let offset = sub(s.translation, anchor);
            bounds.include(add(s.bounds.min, offset));
            bounds.include(add(s.bounds.max, offset));
        }
        centre = std::array::from_fn(|i| 0.5 * bounds.min[i] + 0.5 * bounds.max[i]);
    }

    let mut edges = EdgeUses::new();
    let mut rounded = Vec::with_capacity(surfaces.len());
    let mut count = 0u32;
    for (i, s) in surfaces.iter().enumerate() {
        let offset = if centred {
            sub(sub(s.translation, anchor), centre)
        } else {
            s.translation
        };
        let points: Vec<_> = s
            .local
            .iter()
            .map(|&p| add(p, offset).map(|v| v as f32))
            .collect();
        let facets = check_surface(&points, &s.triangles, &s.bounds, s.volume, &mut edges)
            .map_err(|reason| (Some(i), reason))?;
        count = count.checked_add(facets).ok_or((None, TOO_MANY))?;
        rounded.push(points);
    }

    let mut contacts = HashMap::new();
    for ((a, b), [forward, reverse]) in edges {
        if forward > 1 {
            contacts.insert((a, b), forward);
            contacts.insert((b, a), reverse);
        }
    }
    if (!contacts.is_empty() && !contacts_match_source(contacts, surfaces, &rounded))
        || contact::new_intersection(surfaces, &rounded)
    {
        return Err((None, "A feature is too fine for STL to keep separate surfaces apart. Increase the gap and export again."));
    }
    Ok((rounded, count))
}

fn check_surface(
    points: &[[f32; 3]],
    triangles: &[[u32; 3]],
    bounds: &Bounds,
    volume: f64,
    edges: &mut EdgeUses,
) -> Result<u32, &'static str> {
    let mut emitted = Bounds::empty();
    let mut open_edges = 0usize;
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
        count = count.checked_add(1).ok_or(TOO_MANY)?;
        for p in [a, b, c] {
            emitted.include(p);
        }
        six_volume += dot(sub(a, *origin.get_or_insert(a)), n);
        // Match the exact serialized coordinates, including seams between shading normals.
        // Opposite signs of zero denote the same STL vertex. Separate closed
        // regions may share a contact edge, with one opposite pair per sheet.
        let [a, b, c] = triangle.map(|i| vertex_key(points[i as usize]));
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let edge = (u.min(v), u.max(v));
            // All earlier bodies were closed. Track this body's unmatched edges
            // while retaining the use counts across body boundaries in the STL.
            let uses = edges.entry(edge).or_default();
            if uses[0] == uses[1] {
                open_edges += 1;
            }
            uses[usize::from(u > v)] += 1;
            if uses[0] == uses[1] {
                open_edges -= 1;
            }
        }
    }
    if count == 0
        || (0..3).any(|i| distorted(bounds.span(i), emitted.span(i)))
        || distorted(volume, six_volume / 6.)
    {
        return Err("A feature is too fine for STL to preserve the body's size or volume. Enlarge or simplify the feature and export again.");
    }
    if open_edges != 0 {
        return Err("A feature is too fine for STL to keep the surface closed. Enlarge or simplify the feature and export again.");
    }
    Ok(count)
}

fn vertex_key(p: [f32; 3]) -> [u32; 3] {
    p.map(|v| (v + 0.).to_bits())
}

#[derive(Clone, Copy)]
struct SourcePoint {
    sum: P3,
    residual: P3,
    tolerance: P3,
}

impl Surface {
    fn source_point(&self, index: usize) -> SourcePoint {
        let local = self.local[index];
        let translation = self.translation;
        // TwoSum retains the low bits even when a gap is smaller than one
        // f64 step at the placement. Translation adds no uncertainty here.
        let sum = add(local, translation);
        let part = sub(sum, local);
        let residual = add(sub(local, sub(sum, part)), sub(translation, part));
        SourcePoint {
            sum,
            residual,
            tolerance: self.roundoff[index],
        }
    }
}

impl SourcePoint {
    fn relative_to(self, origin: Self) -> P3 {
        add(
            sub(self.sum, origin.sum),
            sub(self.residual, origin.residual),
        )
    }

    fn coincides(self, other: Self) -> bool {
        let delta = self.relative_to(other);
        (0..3).all(|i| delta[i].abs() <= self.tolerance[i] + other.tolerance[i])
    }
}

fn contacts_match_source(
    mut contacts: HashMap<([u32; 3], [u32; 3]), u64>,
    surfaces: &[Surface],
    rounded_points: &[Vec<[f32; 3]>],
) -> bool {
    // Each repeated directed STL edge needs one corresponding directed source
    // edge with at least as many uses. Never pool distinct edges across a gap.
    let mut source_uses = HashMap::new();
    for (surface, points) in surfaces.iter().zip(rounded_points) {
        for &[a, b, c] in &surface.triangles {
            for (i, j) in [(a, b), (b, c), (c, a)] {
                let (i, j) = (i as usize, j as usize);
                let rounded = (vertex_key(points[i]), vertex_key(points[j]));
                if let Some(&needed) = contacts.get(&rounded) {
                    let (from, to) = (surface.source_point(i), surface.source_point(j));
                    let groups = source_uses
                        .entry(rounded)
                        .or_insert_with(Vec::<(SourcePoint, SourcePoint, u64)>::new);
                    // Compare both endpoints to one source edge. Chaining nearby
                    // points would let individually small offsets span a real gap.
                    let Some((_, _, uses)) = groups
                        .iter_mut()
                        .find(|(p, q, _)| from.coincides(*p) && to.coincides(*q))
                    else {
                        groups.push((from, to, 1));
                        continue;
                    };
                    *uses += 1;
                    if *uses == needed {
                        contacts.remove(&rounded);
                        if contacts.is_empty() {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

// One part in a thousand relative to each unrounded axis extent and tessellated volume.
pub(crate) fn distorted(before: f64, after: f64) -> bool {
    !before.is_finite() || !after.is_finite() || (after - before).abs() > 0.001 * before.abs()
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
