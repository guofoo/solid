//! Named support retained on an approximate additive Rib. The complete
//! displayed mesh still supplies hit testing, occlusion, mass and export.
use crate::display::{dot, sub, unit};
use crate::part_reference::SpatialCurve;
use crate::{Mesh, SketchFrame, Solid, P3};
use std::{borrow::Cow, collections::HashMap};

const TOL: f64 = 1e-7;

/// Keep the exact stock and the swept slab in the approximate body's coordinates.
/// Finished features wrap their input in its document placement, even at the origin.
pub(crate) fn stock(source: &Solid) -> Option<(Cow<'_, Solid>, SketchFrame, f64)> {
    match source {
        Solid::Tagged { solid, .. } => stock(solid),
        Solid::Placed {
            solid,
            position,
            rotation,
        } => {
            let (parent, frame, thickness) = stock(solid)?;
            if *position == [0.; 3] && *rotation == [0.; 3] {
                return Some((parent, frame, thickness));
            }
            let placed = Solid::Placed {
                solid: Box::new(parent.into_owned()),
                position: *position,
                rotation: *rotation,
            };
            Some((
                Cow::Owned(placed),
                frame.in_frame((*position, *rotation)),
                thickness,
            ))
        }
        Solid::Rib {
            solid,
            path,
            thickness,
            include_stock: true,
            ..
        } if solid.any_node(|s| matches!(s, Solid::Tagged { .. })) => {
            Some((Cow::Borrowed(solid), path.frame, *thickness))
        }
        _ => None,
    }
}

// Use unrounded model points for comparisons. A display coordinate shared by
// genuinely different model vertices cannot certify which edge was picked.
fn edge_segments(mesh: &Mesh) -> Vec<Vec<[P3; 2]>> {
    let mut vertices = HashMap::new();
    let key = |p: [f32; 3]| p.map(|v| (0. + v).to_bits());
    for (&p, &q) in mesh.positions.iter().zip(&mesh.source_positions) {
        vertices
            .entry(key(p))
            .and_modify(|at: &mut Option<P3>| {
                if *at != Some(q) {
                    *at = None;
                }
            })
            .or_insert(Some(q));
    }
    let mut groups = vec![Vec::new(); mesh.edge_info.len()];
    for (points, &i) in mesh.edges.iter().zip(&mesh.edge_of) {
        let ends = points.map(|p| {
            vertices
                .get(&key(p))
                .copied()
                .flatten()
                .unwrap_or([f64::NAN; 3])
        });
        groups[i as usize].push(ends);
    }
    groups
}

/// Whether a display edge carries the straight edge a-b: its segments on that
/// line tile a-b exactly, and nothing else of it reaches inside the span. `Some(true)`
/// when the display edge is that line alone. The mesh joins tangent edges, so the
/// edge along a fillet's flat neighbour is one piece of a longer chain.
fn covers(segments: &[[P3; 2]], a: P3, b: P3) -> Option<bool> {
    let direction = unit(sub(b, a))?;
    let length = dot(sub(b, a), direction);
    let mut spans = Vec::new();
    let mut alone = true;
    for segment in segments {
        let mut span = [0.; 2];
        let mut on_line = true;
        for (i, &p) in segment.iter().enumerate() {
            let d = sub(p, a);
            span[i] = dot(d, direction);
            let off = std::array::from_fn(|j| d[j] - direction[j] * span[i]);
            on_line &= dot(off, off) <= TOL * TOL;
        }
        span.sort_by(f64::total_cmp);
        let inside = span[1] > TOL && span[0] < length - TOL;
        if on_line && span[0] >= -TOL && span[1] <= length + TOL {
            spans.push(span);
        } else if on_line && inside || !on_line && segment.iter().any(|&p| {
            let t = dot(sub(p, a), direction);
            let d = sub(p, a);
            let off: P3 = std::array::from_fn(|j| d[j] - direction[j] * t);
            t > TOL && t < length - TOL && dot(off, off) <= TOL * TOL
        }) {
            return None; // Something else meets the span: the edge is not the same.
        } else {
            alone = false;
        }
    }
    spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut end = 0.;
    for [lo, hi] in spans {
        if (lo - end).abs() > TOL {
            return None;
        }
        end = hi;
    }
    ((end - length).abs() <= TOL).then_some(alone)
}

pub(crate) fn inherit(
    mesh: &mut Mesh,
    parent: &Mesh,
    frame: SketchFrame,
    thickness: f64,
    stop: &dyn Fn() -> bool,
) {
    let mut polygons = vec![Vec::new(); mesh.face_info.len()];
    for (f, tri) in mesh.face_triangles() {
        polygons[f as usize].extend(tri);
    }
    let mut parent_count = vec![0_usize; mesh.face_info.len()];
    let mut children = vec![Vec::new(); parent.face_info.len()];
    for (&source, region) in &parent.measure_trims {
        if stop() {
            return;
        }
        if parent.face_name(source as usize).is_none() {
            continue;
        };
        let Some(limits) = region.convex_limits() else {
            continue;
        };
        let face = &parent.face_info[source as usize];
        let Some(normal) = face.normal else { continue };
        for (i, child) in mesh.face_info.iter().enumerate() {
            if !child.normal.is_some_and(|n| dot(n, normal) > 1. - 1e-10) {
                continue;
            }
            if polygons[i].iter().all(|&p| {
                dot(sub(p, face.middle), normal).abs() <= TOL
                    && limits.iter().all(|&(a, n)| dot(sub(p, a), n) >= -TOL)
            }) {
                children[source as usize].push(i);
                // Coincident or ambiguous source faces cannot give a lasting identity.
                parent_count[i] += 1;
            }
        }
    }
    let unique = |id: u32| match &children[id as usize][..] {
        [i] if parent_count[*i] == 1 => Some(*i as u32),
        _ => None,
    };
    let mut faces = vec![None; parent_count.len()];
    for i in 0..children.len() {
        if let Some(id) = unique(i as u32) {
            faces[id as usize] = parent.face_name(i).cloned();
        }
    }
    if faces.iter().all(Option::is_none) {
        return;
    }
    let segments = edge_segments(mesh);
    let mut names = vec![None; segments.len()];
    let mut edges = Vec::new();
    let normal = frame.axes().2;
    for edge in &parent.part_edges {
        if stop() {
            return;
        }
        let SpatialCurve::Line(a, b) = edge.shape else {
            continue;
        };
        if !edge.unique {
            continue;
        }
        let sides = edge.faces.map(unique);
        if sides == [None, None] {
            continue;
        }
        if sides.contains(&None) {
            // With only one certified incident face, the *entire* edge must lie
            // outside the swept slab, where an additive Rib cannot change it.
            let z = [a, b].map(|p| dot(sub(p, frame.position), normal));
            let half = thickness * 0.5 + TOL;
            if !(z.iter().all(|&x| x > half) || z.iter().all(|&x| x < -half)) {
                continue;
            }
        }
        let mut matches = segments
            .iter()
            .enumerate()
            .filter_map(|(i, s)| Some((i, covers(s, a, b)?)));
        let Some((i, alone)) = matches.next() else {
            continue;
        };
        if matches.next().is_some() {
            continue;
        }
        let mut kept = edge.clone();
        kept.faces = sides.map(|f| f.unwrap_or(u32::MAX));
        kept.display_edge = Some(i);
        // A chain's name would claim its other pieces; a pick there is resolved by
        // its point against this edge alone.
        if alone {
            names[i] = Some(kept.name.clone());
        }
        edges.push(kept);
    }
    mesh.face_names = faces;
    mesh.edge_names = names;
    mesh.part_edges = edges;
    mesh.item_frames = parent.item_frames.clone();
    // Convert Face must not silently skip new or unsupported boundary edges.
    mesh.incomplete_reference_faces
        .extend(0..mesh.face_info.len() as u32);
}
