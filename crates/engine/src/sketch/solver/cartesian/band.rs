//! Damped normal step in constraint order. Factor only the populated band
//! of J Jᵀ. Cholesky cannot produce fill outside that band.
use super::Row;

pub(super) fn normal_step(
    rows: &[Row],
    n: usize,
    residual: &[f64],
    lambda: f64,
) -> Option<Vec<f64>> {
    let mut incidence = vec![Vec::new(); n];
    let mut bandwidth = 1;
    for (i, row) in rows.iter().enumerate() {
        for (v, sign) in [(row.plus, row.slope), (row.minus, -row.slope)] {
            if v == n {
                continue;
            }
            if let Some(&(first, _)) = incidence[v].first() {
                bandwidth = bandwidth.max(i - first + 1);
            }
            incidence[v].push((i, sign));
        }
    }
    if bandwidth > 64 {
        return None;
    }
    let m = rows.len();
    let at = |i: usize, j: usize| i * bandwidth + (i - j);
    let mut a = vec![0_f64; m * bandwidth];
    for column in incidence {
        for (index, &(i, d)) in column.iter().enumerate() {
            for &(j, e) in &column[..=index] {
                a[at(i, j)] += d * e;
            }
        }
    }
    let max_diag = (0..m).map(|i| a[at(i, i)]).fold(0_f64, f64::max);
    for j in 0..m {
        let first = (j + 1).saturating_sub(bandwidth);
        let mut d = a[at(j, j)] + (lambda * max_diag + 1e-14 * max_diag);
        for k in first..j {
            d -= a[at(j, k)] * a[at(j, k)];
        }
        if !(d > 0.) {
            return None;
        }
        let diag = d.sqrt();
        a[at(j, j)] = diag;
        for i in j + 1..m.min(j + bandwidth) {
            let mut v = a[at(i, j)];
            for k in (i + 1).saturating_sub(bandwidth)..j {
                v -= a[at(i, k)] * a[at(j, k)];
            }
            a[at(i, j)] = v / diag;
        }
    }
    let mut y = residual.to_vec();
    for i in 0..m {
        for j in (i + 1).saturating_sub(bandwidth)..i {
            y[i] -= a[at(i, j)] * y[j];
        }
        y[i] /= a[at(i, i)];
    }
    for i in (0..m).rev() {
        for j in i + 1..m.min(i + bandwidth) {
            y[i] -= a[at(j, i)] * y[j];
        }
        y[i] /= a[at(i, i)];
    }
    Some(y)
}
