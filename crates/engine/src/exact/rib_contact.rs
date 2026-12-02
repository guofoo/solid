//! A curved trim can enter the corner of a contact strip between its display chords.
//! Exclude the true boundary from the open strip before accepting the exact union.
use crate::display::{cross, dot, sub};
use crate::rib::Contact;
use crate::{BuildError, FeatureRefusal, P3};
use makepad_csg_brep::{
    curve::curve::{Curve, CurveKind},
    geom::extent1d::Extent1d,
    kernel::Kernel,
    topology::{brep, edge},
};
use makepad_csg_brep_model::{Body, BrepError};
use std::collections::HashMap;

pub(super) fn verify(
    worker: &makepad_csg_brep_model::engine::Engine,
    steps: Vec<makepad_csg_graph::BrepStep>,
    contacts: Vec<Contact>,
    stop: &dyn Fn() -> bool,
) -> Result<(), BuildError> {
    let clear = worker
        .read_body_cancellable(steps, Some(stop), move |k, b| strips_clear(k, b, &contacts))?;
    if clear {
        Ok(())
    } else {
        Err(FeatureRefusal::RibWallsChange.into())
    }
}

fn strips_clear(k: &Kernel, b: &mut Body, contacts: &[Contact]) -> Result<bool, BrepError> {
    let mut planes = HashMap::new();
    for f in brep::p1::faces(b, None)? {
        if let Some(normal) = makepad_csg_brep_model::tess::face_kind(k, b, f)?.1 {
            let face = b.face(f)?;
            let point = face
                .surface
                .as_ref()
                .unwrap()
                .evaluate_point(k, face.uv_domain.mid())?
                .to_array();
            planes.insert(f, (point, normal));
        }
    }
    for id in brep::p1::edges(b, None)? {
        let data = b.edge(id)?;
        let Some(curve) = data.curve.as_ref() else {
            continue;
        };
        if matches!(curve.kind(), CurveKind::Line(_)) {
            continue;
        }
        let adjacent = edge::faces(b, id, None)?;
        for contact in contacts {
            let normal = cross(contact.axes[0], contact.axes[1]);
            let borders = adjacent
                .iter()
                .filter_map(|f| planes.get(f))
                .filter(|(p, n)| {
                    dot(*n, normal) > 1. - 1e-10
                        && dot(sub(*p, contact.origin), normal).abs() < 1e-7
                })
                .count();
            // An edge between two coplanar patches only divides the face names.
            if borders == 1 && crosses(k, curve, data.interval, contact)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn crosses(
    k: &Kernel,
    curve: &Curve,
    range: Extent1d,
    contact: &Contact,
) -> Result<bool, BrepError> {
    let uv = |p: P3| contact.axes.map(|v| dot(sub(p, contact.origin), v));
    let mut intervals = vec![range];
    let mut visits = 0;
    while let Some(span) = intervals.pop() {
        makepad_csg_brep::limits::probe();
        let bounds = curve.calculate_tight_bounding_box(k, &span)?;
        let corners = bounds.corners().map(|p| uv(p.to_array()));
        let tol = 1e-7;
        if (0..2).any(|i| {
            corners.iter().all(|p| p[i] <= tol)
                || corners.iter().all(|p| p[i] >= contact.size[i] - tol)
        }) {
            continue;
        }
        let mid = span.mid();
        let p = uv(curve.evaluate_point(k, mid)?.to_array());
        if (0..2).all(|i| p[i] > tol && p[i] < contact.size[i] - tol) {
            return Ok(true);
        }
        // Bounds certify clear intervals; an unresolved interval cannot certify support.
        if mid == span.min() || mid == span.max() || visits >= 1024 {
            return Ok(true);
        }
        visits += 1;
        intervals.push(Extent1d::from_min_max(span.min(), mid));
        intervals.push(Extent1d::from_min_max(mid, span.max()));
    }
    Ok(false)
}

/// The blank minus the *exact* stock must consist of just the two caps, the
/// sketch slope and the requested stock contacts. Every side must reach both
/// caps. A notch anywhere across the width leaves additional faces or edges.
pub(super) fn trimmed(
    edges: &[makepad_csg_graph::BrepEntity],
    result: &[makepad_csg_graph::BrepEntity],
    stock: &[makepad_csg_graph::BrepEntity],
    contacts: &std::collections::BTreeSet<u32>,
    blank: makepad_csg_graph::Key,
    slope: u32,
) -> bool {
    use makepad_csg_graph::edges::{Face, Role};
    let mut caps = [None, None];
    let mut seen = std::collections::BTreeSet::new();
    let mut slope_faces = 0;
    let mut sides: HashMap<Option<u32>, Vec<u32>> = HashMap::new();
    for f in result {
        let generated = f.names.iter().find(|n| n.origin == blank);
        match generated.map(|n| &n.role) {
            Some(Role::Named(cap @ (Face::Top | Face::Bottom))) => {
                let slot = usize::from(*cap == Face::Top);
                if caps[slot].replace(f.id).is_some() {
                    return false;
                }
            }
            Some(Role::Side(i)) if *i == slope => {
                slope_faces += 1;
                sides.entry(None).or_default().push(f.id);
            }
            Some(_) => return false,
            None => {
                let mut parents = stock
                    .iter()
                    .filter(|s| s.names.iter().any(|n| f.names.contains(n)));
                let Some(parent) = parents.next() else {
                    return false;
                };
                if parents.next().is_some() || !contacts.contains(&parent.id) {
                    return false;
                }
                seen.insert(parent.id);
                sides.entry(Some(parent.id)).or_default().push(f.id);
            }
        }
    }
    let [Some(bottom), Some(top)] = caps else {
        return false;
    };
    if slope_faces != 1 || &seen != contacts {
        return false;
    }
    sides.values().all(|pieces| {
        // A periodic seam may divide one cylindrical contact in two. Its
        // pieces must form a connected strip between the flat end caps.
        let mut connected = vec![pieces[0]];
        let mut i = 0;
        while i < connected.len() {
            let current = connected[i];
            for edge in edges.iter().filter(|e| e.faces.contains(&current)) {
                for id in &edge.faces {
                    if pieces.contains(id) && !connected.contains(id) {
                        connected.push(*id);
                    }
                }
            }
            i += 1;
        }
        connected.len() == pieces.len()
            && [bottom, top].iter().all(|cap| {
                edges
                    .iter()
                    .any(|e| e.faces.contains(cap) && e.faces.iter().any(|f| pieces.contains(f)))
            })
    })
}
