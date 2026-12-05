//! Explain a failed fillet at the circular foot of a boss using its actual wall and cap.
use crate::display::{dot, sub};
use crate::{BuildError, FeatureRefusal, approximation::Approximation};
use makepad_csg_brep_model::engine::{DisplayProperties, Engine};
use makepad_csg_graph::{BrepEntity, BrepStep};
use std::collections::HashSet;

fn height(body: &DisplayProperties, root: &BrepEntity, closed: &HashSet<usize>) -> Option<f64> {
    if root.convex || root.smooth || root.kind != "circle" {
        return None;
    }
    let (&wall, &base) = root
        .faces
        .iter()
        .find(|id| body.cylinders.contains_key(id))
        .zip(
            root.faces
                .iter()
                .find(|id| !body.cylinders.contains_key(id)),
        )?;
    let (_, axis, _) = body.cylinders[&wall];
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
        .filter_map(|edge| height(&body, edge, &closed))
        .min_by(f64::total_cmp))
}

pub(super) fn refusal(height: Option<f64>, radius: f64, detail: &str) -> BuildError {
    let mut message = String::new();
    if let Some(h) = height {
        let number = format!("{h:.6}");
        let mm = number.trim_end_matches('0').trim_end_matches('.');
        message = format!("The boss stands {mm} mm above the adjoining face. ");
        if h < radius - 64. * f64::EPSILON * radius.max(1.) {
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
