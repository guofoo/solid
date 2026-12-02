//! A driving radius and EqualRadius rows form a scalar component unless a
//! contact couples one of those radii to a point. Keep its numerical solve,
//! including its damping, independent of unrelated held point coordinates.
use super::{cad, cartesian::Classes};

pub(super) fn try_size(
    s: &mut cad::System,
    seed: cad::CircleId,
    options: &cad::Options,
) -> Option<cad::Report> {
    use cad::Constraint::*;
    let mut groups = Classes::new(s.circles.len());
    for &c in &s.constraints {
        if let EqualRadius(a, b) = c {
            groups.join(a.0, b.0);
        }
    }
    let seed = groups.root(seed.0);
    let member: Vec<_> = (0..s.circles.len())
        .map(|i| groups.root(i) == seed)
        .collect();
    if s.constraints.iter().any(|c| match *c {
        Tangent(_, r) | TangentAt(_, r, _) | PointOnCircle(_, r) => member[r.0],
        TangentCircles(r, t) => member[r.0] || member[t.0],
        _ => false,
    }) {
        return None;
    }

    // Keep the native damping scale from every row. Dropping unrelated rows
    // can change the final radii by nanometres even for an independent circle.
    let mut trial = s.clone();
    let initial = s.x.clone();
    let solved = trial.solve(options);
    if !solved.converged {
        return None;
    }
    let mut radii = vec![false; initial.len()];
    for (i, &keep) in member.iter().enumerate() {
        radii[s.circles[i].r] = keep;
    }
    if trial
        .x
        .iter()
        .zip(&initial)
        .zip(&radii)
        .all(|((&a, &b), &radius)| radius || a == b)
    {
        s.x = trial.x;
        return Some(solved);
    }
    for (i, x) in trial.x.iter_mut().enumerate() {
        if !radii[i] {
            *x = initial[i];
        }
    }
    let report = trial.solve(&cad::Options {
        max_iterations: 0,
        ..*options
    });
    if !report.converged {
        return None;
    }
    s.x = trial.x;
    Some(report)
}
