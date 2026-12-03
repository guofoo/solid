//! A driving radius and EqualRadius rows form a scalar component unless a
//! contact couples one of those radii to a point. Keep its numerical solve,
//! including its damping, independent of unrelated held point coordinates.
use super::{cad, cartesian::Classes};

/// At an already satisfied pose, each distinct driving radius fixes exactly one
/// variable. The centres and undimensioned radii remain free.
pub(super) fn inspect_exact(s: &cad::System) -> Option<cad::Report> {
    let mut determined = vec![false; s.x.len()];
    let mut distinct = 0;
    let mut redundant = Vec::new();
    for (row, &constraint) in s.constraints.iter().enumerate() {
        let cad::Constraint::Radius(circle, target) = constraint else { return None };
        let variable = s.circles[circle.0].r;
        if s.x[variable] != target { return None; }
        if std::mem::replace(&mut determined[variable], true) {
            redundant.push(row);
        } else {
            distinct += 1;
        }
    }
    Some(cad::Report {
        converged: true,
        iterations: 0,
        residual: 0.0,
        dof: s.x.len() - distinct,
        determined,
        redundant,
        failing: Vec::new(),
    })
}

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
    // A second component also moved. Retry with the actual point holds so
    // the general solver makes the same choice of pose as any coupled edit.
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad::Constraint::*;

    #[test]
    fn exact_round_inspection_agrees_with_qr_for_free_and_duplicate_radii() {
        let mut s = cad::System::new();
        let a = s.point([0., 0.]);
        let b = s.point([10., 0.]);
        let r = s.circle(a, 2.);
        let _ = s.circle(b, 3.);
        s.constrain(Radius(r, 2.));
        s.constrain(Radius(r, 2.));
        assert_eq!(inspect_exact(&s), Some(s.solve(&cad::Options::default())));
        s.constrain(Radius(r, 3.));
        assert!(inspect_exact(&s).is_none());
        s.constraints.pop();
        s.constrain(Fix(a, [0., 0.]));
        assert!(inspect_exact(&s).is_none());
    }

    #[test]
    fn equal_radii_use_full_sketch_damping_and_leave_unrelated_points_still() {
        let mut s = cad::System::new();
        let center = s.point([1., 2.]);
        let other = s.point([10., 20.]);
        let r = s.circle(center, 5.);
        let copy = s.circle(other, 5.);
        s.constrain(EqualRadius(r, copy));
        s.constrain(Radius(r, 6.));
        // Angular rows on a distant, short line set the global damping scale.
        let a = s.point([800., 0.]);
        let b = s.point([801., 0.]);
        let c = s.point([800., 3.]);
        let l = s.line(a, b);
        let m = s.line(a, c);
        s.constrain(Perpendicular(l, m));
        let options = super::super::accuracy::options(&s);
        let mut held = s.clone();
        for p in [center, other, a, b, c] {
            held.constrain(Fix(p, held.at(p)));
        }
        assert!(held.solve(&options).converged);
        assert!(try_size(&mut s, r, &options).unwrap().converged);
        assert_eq!(s.x, held.x);
    }

    #[test]
    fn a_contact_on_an_equal_circle_or_another_moving_component_keeps_the_general_solve() {
        let mut s = cad::System::new();
        let a = s.point([0., 0.]);
        let b = s.point([10., 0.]);
        let r = s.circle(a, 5.);
        let copy = s.circle(b, 5.);
        s.constrain(EqualRadius(r, copy));
        s.constrain(Radius(r, 6.));
        let p = s.point([15., 0.]);
        s.constrain(PointOnCircle(p, copy));
        let seed = s.x.clone();
        let opts = cad::Options::default();
        assert!(try_size(&mut s, r, &opts).is_none());
        assert_eq!(s.x, seed);
        s.constraints.pop();
        s.constrain(DistanceX(a, p, 17.));
        assert!(try_size(&mut s, r, &opts).is_none());
        assert_eq!(s.x, seed);
    }

    #[test]
    #[ignore]
    fn probe_g_exact_inspection_against_qr_random() {
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut next = || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as usize };
        let (mut compared, mut differ) = (0, 0);
        for trial in 0..300 {
            let mut s = cad::System::new();
            let n = 1 + next() % 40;
            let mut circles = Vec::new();
            for i in 0..n {
                let c = s.point([5. * i as f64, (next() % 7) as f64]);
                let r = 0.5 + (next() % 9) as f64;
                circles.push((s.circle(c, r), r));
            }
            for &(c, r) in &circles {
                match next() % 4 { 0 => {}, 1 | 2 => { s.constrain(Radius(c, r)); } _ => { s.constrain(Radius(c, r)); s.constrain(Radius(c, r)); } }
            }
            if next() % 5 == 0 { let (c, r) = circles[next() % n]; let _ = s.constrain(Radius(c, r)); }
            let Some(fast) = inspect_exact(&s) else { continue };
            compared += 1;
            let qr = s.solve(&cad::Options::default());
            if fast != qr { differ += 1; if differ < 4 { eprintln!("trial {trial}: fast {:?} vs qr {:?}", (fast.dof, &fast.redundant, fast.determined.iter().filter(|d| **d).count()), (qr.dof, &qr.redundant, qr.determined.iter().filter(|d| **d).count())); } }
        }
        eprintln!("PROBE_G compared {compared}, differ {differ}");
        assert_eq!(differ, 0);
    }
}
