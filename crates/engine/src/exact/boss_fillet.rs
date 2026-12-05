//! Explain a failed fillet at the circular foot of a boss using its actual wall and cap.
use crate::display::{dot, sub};
use crate::{BuildError, FeatureRefusal, approximation::Approximation};
use makepad_csg_brep_model::engine::{DisplayProperties, Engine};
use makepad_csg_graph::{BrepEntity, BrepStep, TriMesh};
use std::collections::HashSet;

fn height(
    body: &DisplayProperties,
    mesh: &TriMesh,
    root: &BrepEntity,
    closed: &HashSet<usize>,
) -> Option<f64> {
    if root.convex || root.smooth || root.kind != "circle" {
        return None;
    }
    let &wall = root
        .faces
        .iter()
        .find(|id| body.cylinders.contains_key(id))?;
    let &base = root.faces.iter().find(|&&id| id != wall)?;
    let (center, axis, _) = body.cylinders[&wall];
    // A pocket floor has a concave rim too. Only an outward-facing cylinder
    // is a boss. The face tag supplies the orientation, not the measured height.
    let tri = mesh.tags.iter().position(|&tag| tag == wall)?;
    let p = mesh.triangle_vertices(tri).0;
    let n = mesh.triangle_normal(tri);
    let from_axis = sub([p.x, p.y, p.z], center);
    let axial = dot(from_axis, axis);
    let radial = sub(from_axis, axis.map(|v| v * axial));
    if dot(radial, [n.x, n.y, n.z]) <= 0. {
        return None;
    }
    let normal = |id| body.faces.iter().find(|face| face.id == id)?.normal;
    let up = normal(base)?;
    if dot(axis, up).abs() < 1. - 1e-10 {
        return None;
    }
    // A complete cap rim on this very cylinder spans every azimuth of the root.
    // A partial ledge on a different part of that wall proves no such limit.
    body.edges
        .iter()
        .enumerate()
        .filter(|(i, e)| {
            closed.contains(i) && e.kind == "circle" && e.convex && e.faces.contains(&wall)
        })
        .filter_map(|(_, e)| {
            let &cap = e.faces.iter().find(|&&id| id != wall)?;
            let h = dot(sub(e.at, root.at), up);
            (dot(normal(cap)?, up) > 1. - 1e-10 && h > 0.).then_some(h)
        })
        .min_by(f64::total_cmp)
}

pub(super) fn selected_height(
    worker: &Engine,
    steps: Vec<BrepStep>,
    stop: &dyn Fn() -> bool,
    mesh: &TriMesh,
    picked: &[u32],
) -> Result<Option<f64>, BuildError> {
    let body = worker.display_properties(steps.clone(), stop)?;
    let closed = worker.read_body_cancellable(steps, Some(stop), |k, b| {
        let mut closed = HashSet::new();
        for (i, e) in makepad_csg_brep_model::query::edges(k, b)?
            .iter()
            .enumerate()
        {
            let [a, z] = b.edge(e.id)?.vertices;
            if a == z {
                closed.insert(i);
            }
        }
        Ok(closed)
    })?;
    Ok(body
        .edges
        .iter()
        .filter(|e| picked.contains(&e.id))
        .filter_map(|edge| height(&body, mesh, edge, &closed))
        .min_by(f64::total_cmp))
}

pub(super) fn refusal(height: Option<f64>, radius: f64, detail: &str) -> BuildError {
    let mut message = String::new();
    if let Some(h) = height {
        let too_short = h < radius - 64. * f64::EPSILON * radius.max(1.);
        let rounded = (h * 1e6).round() / 1e6;
        let number = if rounded == 0. || (too_short && rounded >= radius) {
            h.to_string()
        } else {
            format!("{h:.6}")
        };
        let mm = number.trim_end_matches('0').trim_end_matches('.');
        message = format!("The boss stands {mm} mm above the adjoining face. ");
        if too_short {
            message.push_str(&format!("A {radius} mm fillet needs {radius} mm."));
            return BuildError {
                message,
                ..FeatureRefusal::BossFilletHeight.into()
            };
        }
    }
    // The facade includes its engineering status in parentheses after the designer's reason.
    let reason = detail.strip_prefix("fillet: ").unwrap_or(detail);
    let reason = reason.split_once(" (").map_or(reason, |(words, _)| words);
    message.push_str(&format!("The exact kernel reports that {reason}."));
    BuildError::refused(message.clone(), Approximation::FinishDetail(message.into()))
}
