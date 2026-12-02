//! Horizontal/vertical lengths on their current branch, coincidences and fixed
//! coordinates have constant two-entry Jacobian rows. Such a system has one
//! translation per unanchored coordinate class. Keep the general solver for
//! curved, redundant, singular, wide-band or branch-changing systems.
use super::{accuracy, cad};
mod band;
use band::normal_step;

pub(super) struct Classes(Vec<usize>);
impl Classes {
    pub(super) fn new(n: usize) -> Self {
        Self((0..n).collect())
    }
    pub(super) fn root(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }
    pub(super) fn join(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.root(a), self.root(b));
        self.0[b] = a;
        a != b
    }
}

// A failed preference can be very expensive. If fixed/held coordinates
// already force both ends of a length elsewhere, even reversing it cannot help.
pub(super) fn impossible_hold(s: &cad::System, held: &[cad::PointId]) -> bool {
    use cad::Constraint::*;
    let mut groups = Classes::new(s.x.len());
    for &c in &s.constraints {
        match c {
            Horizontal(l) | Vertical(l) => {
                let (l, k) = (s.lines[l.0], usize::from(matches!(c, Horizontal(_))));
                groups.join(s.points[l.a.0] + k, s.points[l.b.0] + k);
            }
            Coincident(a, b) => {
                for k in 0..2 {
                    groups.join(s.points[a.0] + k, s.points[b.0] + k);
                }
            }
            _ => {}
        }
    }
    let slack = (s.constraints.len() + 1) as f64 * 4e-6;
    let mut known = vec![None::<f64>; s.x.len()];
    let fixed = s.constraints.iter().filter_map(|c| {
        if let Fix(p, at) = *c {
            Some((p, at))
        } else {
            None
        }
    });
    for (p, at) in fixed.chain(held.iter().map(|&p| (p, s.at(p)))) {
        for k in 0..2 {
            let slot = &mut known[groups.root(s.points[p.0] + k)];
            if slot.is_some_and(|v| (v - at[k]).abs() > slack) {
                return true;
            }
            *slot = Some(at[k]);
        }
    }
    let mut at = |p: cad::PointId| {
        Some([
            known[groups.root(s.points[p.0])]?,
            known[groups.root(s.points[p.0] + 1)]?,
        ])
    };
    s.constraints.iter().any(|c| {
        let Length(l, length) = *c else { return false };
        let l = s.lines[l.0];
        let (Some(a), Some(b)) = (at(l.a), at(l.b)) else {
            return false;
        };
        ((a[0] - b[0]).hypot(a[1] - b[1]) - length).abs() > slack
    })
}

// One scalar equation x[plus] - x[minus] = value. Index n is the fixed zero.
struct Row {
    plus: usize,
    minus: usize,
    value: f64,
    slope: f64,
}

pub(super) fn solve(s: &mut cad::System, opts: &cad::Options) -> Option<cad::Report> {
    use cad::Constraint::*;
    if !s.circles.is_empty() {
        return None;
    }
    let n = s.x.len();
    let mut axis = vec![None; s.lines.len()];
    for &c in &s.constraints {
        match c {
            Horizontal(l) => axis[l.0] = Some(0),
            Vertical(l) => axis[l.0] = Some(1),
            _ => {}
        }
    }
    let mut groups = Classes::new(n + 1);
    let mut rows = Vec::new();
    let mut lengths = Vec::new();
    let mut equation = |plus, minus, value| {
        if !groups.join(plus, minus) {
            return None;
        }
        rows.push(Row {
            plus,
            minus,
            value,
            slope: 1.,
        });
        Some(rows.len() - 1)
    };
    for &c in &s.constraints {
        match c {
            Fix(p, at) => {
                for k in 0..2 {
                    equation(s.points[p.0] + k, n, at[k])?;
                }
            }
            Coincident(p, q) => {
                for k in 0..2 {
                    equation(s.points[p.0] + k, s.points[q.0] + k, 0.)?;
                }
            }
            Horizontal(l) | Vertical(l) => {
                let (l, k) = (s.lines[l.0], usize::from(matches!(c, Horizontal(_))));
                equation(s.points[l.b.0] + k, s.points[l.a.0] + k, 0.)?;
            }
            DistanceX(a, b, d) | DistanceY(a, b, d) => {
                let k = usize::from(matches!(c, DistanceY(..)));
                equation(s.points[b.0] + k, s.points[a.0] + k, d)?;
            }
            Length(l, d) => {
                let (k, l) = (axis[l.0]?, s.lines[l.0]);
                let (a, b) = (s.points[l.a.0], s.points[l.b.0]);
                if s.x[a + 1 - k] != s.x[b + 1 - k] || s.x[a + k] == s.x[b + k] {
                    return None;
                }
                let (plus, minus) = if s.x[b + k] > s.x[a + k] {
                    (b + k, a + k)
                } else {
                    (a + k, b + k)
                };
                let row = equation(plus, minus, d)?;
                lengths.push((row, a + 1 - k, b + 1 - k));
            }
            _ => return None,
        }
    }
    let tol = opts.tolerance * accuracy::scale(s);
    let mut x = s.x.clone();
    x.push(0.);
    let mut iterations = 0;
    let mut lambda: f64 = 1e-9;
    let mut previous_cost = f64::INFINITY;
    let residual = loop {
        // If another edit takes an endpoint off this axis, the nonlinear
        // length Jacobian changes. Restart from the untouched seed in CAD.
        let mut r: Vec<_> = rows
            .iter()
            .map(|e| (x[e.plus] - x[e.minus]) - e.value)
            .collect();
        for &(index, u, v) in &lengths {
            let row = &mut rows[index];
            let delta = x[row.plus] - x[row.minus];
            let square = delta * delta;
            if x[u] != x[v] || delta <= 0. || !square.is_finite() || square <= 1e-300 {
                return None;
            }
            // Match the native square root and its derivative at this pose,
            // including rounding on long edges far from the origin.
            let length = square.sqrt();
            r[index] = length - row.value;
            row.slope = (delta + delta) * (0.5 / length);
        }
        let cost: f64 = r.iter().map(|v| v * v).sum();
        if cost >= previous_cost || !cost.is_finite() {
            return None;
        }
        previous_cost = cost;
        let residual = r.iter().fold(0_f64, |m, v| m.max(v.abs()));
        if residual <= tol {
            break residual;
        }
        if iterations >= opts.max_iterations.min(4) {
            return None;
        }
        let y = normal_step(&rows, n, &r, lambda)?;
        let mut step = vec![0.; n + 1];
        for (e, y) in rows.iter().zip(y) {
            step[e.plus] += e.slope * y;
            step[e.minus] -= e.slope * y;
        }
        for (x, d) in x[..n].iter_mut().zip(step) {
            *x -= d;
        }
        lambda = (lambda * 0.1).max(1e-12);
        iterations += 1;
    };
    let fixed = groups.root(n);
    let determined = (0..n).map(|i| groups.root(i) == fixed).collect();
    s.x.copy_from_slice(&x[..n]);
    Some(cad::Report {
        converged: true,
        iterations,
        residual,
        dof: n - rows.len(),
        determined,
        redundant: vec![],
        failing: vec![],
    })
}

#[cfg(test)]
mod tests;
