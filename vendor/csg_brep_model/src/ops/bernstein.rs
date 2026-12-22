//! Exact 1D and 2D Bernstein polynomial arithmetic on `[0, 1]` and `[0, 1]^2`
//! for whole-face Law V offset bounds in [`super`].

use makepad_csg_brep::math::Vec3;

/// Maximum NURB degree accepted by the Law V Bernstein proofs.
/// Products in `check_cylinder_bezier_patch` reach degree `3 * MAX_BERN_DEG = 24`,
/// and `C(24, 12) = 2_704_156 < 2^53`, keeping every binomial coefficient exact in `f64`.
/// Surfaces of higher degree are refused (Law V, v2).
pub(super) const MAX_BERN_DEG: usize = 8;

/// Exact through n=40 (the cone net reaches 5*8-1). Even 40*C(40,20) < 2^53.
pub(super) fn binom(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    let k = k.min(n - k);
    let mut num = 1u64;
    for i in 0..k {
        num = num * (n - i) as u64 / (i + 1) as u64;
    }
    num as f64
}

/// Scalar 2D Bernstein polynomial of degree `(p, q)` on `[0, 1]^2`.
#[derive(Clone)]
pub(super) struct Bern2<T = f64> {
    pub(super) p: usize,
    pub(super) q: usize,
    pub(super) c: Vec<T>,
}

// The cone proof encloses every coefficient in an interval, including the
// Bernstein product weights. The plane and cylinder proofs use f64.
impl<T> Bern2<T>
where
    T: Copy
        + From<f64>
        + std::ops::Add<Output = T>
        + std::ops::Sub<Output = T>
        + std::ops::Mul<Output = T>
        + std::ops::Div<Output = T>,
{
    pub(super) fn new(p: usize, q: usize, c: Vec<T>) -> Self {
        debug_assert_eq!(c.len(), (p + 1) * (q + 1));
        Self { p, q, c }
    }

    pub(super) fn constant(v: T) -> Self {
        Self {
            p: 0,
            q: 0,
            c: vec![v],
        }
    }

    #[inline]
    pub(super) fn get(&self, i: usize, j: usize) -> T {
        self.c[i * (self.q + 1) + j]
    }

    pub(super) fn scale(&self, s: T) -> Self {
        Self {
            p: self.p,
            q: self.q,
            c: self.c.iter().map(|&v| v * s).collect(),
        }
    }

    pub(super) fn add(&self, other: &Self) -> Self {
        debug_assert_eq!(self.p, other.p);
        debug_assert_eq!(self.q, other.q);
        Self {
            p: self.p,
            q: self.q,
            c: self.c.iter().zip(&other.c).map(|(&a, &b)| a + b).collect(),
        }
    }

    pub(super) fn sub(&self, other: &Self) -> Self {
        debug_assert_eq!(self.p, other.p);
        debug_assert_eq!(self.q, other.q);
        Self {
            p: self.p,
            q: self.q,
            c: self.c.iter().zip(&other.c).map(|(&a, &b)| a - b).collect(),
        }
    }

    pub(super) fn mul(&self, other: &Self) -> Self {
        let p = self.p + other.p;
        let q = self.q + other.q;
        let mut out = vec![T::from(0.0); (p + 1) * (q + 1)];
        let bp: Vec<T> = (0..=p).map(|m| T::from(binom(p, m))).collect();
        let bq: Vec<T> = (0..=q).map(|n| T::from(binom(q, n))).collect();
        let bp1: Vec<T> = (0..=self.p).map(|i| T::from(binom(self.p, i))).collect();
        let bp2: Vec<T> = (0..=other.p).map(|k| T::from(binom(other.p, k))).collect();
        let bq1: Vec<T> = (0..=self.q).map(|j| T::from(binom(self.q, j))).collect();
        let bq2: Vec<T> = (0..=other.q).map(|l| T::from(binom(other.q, l))).collect();
        for i in 0..=self.p {
            for k in 0..=other.p {
                let wu = bp1[i] * bp2[k] / bp[i + k];
                let row = (i + k) * (q + 1);
                for j in 0..=self.q {
                    let a = self.get(i, j) * wu * bq1[j];
                    for l in 0..=other.q {
                        out[row + j + l] =
                            out[row + j + l] + a * other.get(k, l) * bq2[l] / bq[j + l];
                    }
                }
            }
        }
        Self { p, q, c: out }
    }

    pub(super) fn deriv_u(&self) -> Self {
        if self.p == 0 {
            return Self {
                p: 0,
                q: self.q,
                c: vec![T::from(0.0); self.q + 1],
            };
        }
        let p = self.p - 1;
        let mut c = Vec::with_capacity((p + 1) * (self.q + 1));
        let scale = T::from(self.p as f64);
        for i in 0..=p {
            for j in 0..=self.q {
                c.push(scale * (self.get(i + 1, j) - self.get(i, j)));
            }
        }
        Self { p, q: self.q, c }
    }

    pub(super) fn deriv_v(&self) -> Self {
        if self.q == 0 {
            return Self {
                p: self.p,
                q: 0,
                c: vec![T::from(0.0); self.p + 1],
            };
        }
        let q = self.q - 1;
        let mut c = Vec::with_capacity((self.p + 1) * (q + 1));
        let scale = T::from(self.q as f64);
        for i in 0..=self.p {
            for j in 0..=q {
                c.push(scale * (self.get(i, j + 1) - self.get(i, j)));
            }
        }
        Self { p: self.p, q, c }
    }
    pub(super) fn split_u(&self, s: T) -> (Self, Self) {
        let mut left = vec![T::from(0.0); self.c.len()];
        let mut right = vec![T::from(0.0); self.c.len()];
        let mut col = vec![T::from(0.0); self.p + 1];
        for j in 0..=self.q {
            for i in 0..=self.p {
                col[i] = self.get(i, j);
            }
            left[j] = col[0];
            right[self.p * (self.q + 1) + j] = col[self.p];
            for r in 1..=self.p {
                for i in 0..=(self.p - r) {
                    col[i] = (T::from(1.0) - s) * col[i] + s * col[i + 1];
                }
                left[r * (self.q + 1) + j] = col[0];
                right[(self.p - r) * (self.q + 1) + j] = col[self.p - r];
            }
        }
        (
            Self { p: self.p, q: self.q, c: left },
            Self { p: self.p, q: self.q, c: right },
        )
    }

    pub(super) fn split_v(&self, t: T) -> (Self, Self) {
        let mut left = vec![T::from(0.0); self.c.len()];
        let mut right = vec![T::from(0.0); self.c.len()];
        let mut row = vec![T::from(0.0); self.q + 1];
        for i in 0..=self.p {
            let base = i * (self.q + 1);
            for j in 0..=self.q {
                row[j] = self.c[base + j];
            }
            left[base] = row[0];
            right[base + self.q] = row[self.q];
            for r in 1..=self.q {
                for j in 0..=(self.q - r) {
                    row[j] = (T::from(1.0) - t) * row[j] + t * row[j + 1];
                }
                left[base + r] = row[0];
                right[base + self.q - r] = row[self.q - r];
            }
        }
        (
            Self { p: self.p, q: self.q, c: left },
            Self { p: self.p, q: self.q, c: right },
        )
    }

}

impl Bern2 {
    pub(super) fn max_abs(&self) -> f64 {
        self.c.iter().fold(0.0_f64, |acc, &v| acc.max(v.abs()))
    }

    pub(super) fn min_val(&self) -> f64 {
        self.c.iter().fold(f64::INFINITY, |acc, &v| acc.min(v))
    }

    pub(super) fn max_val(&self) -> f64 {
        self.c.iter().fold(f64::NEG_INFINITY, |acc, &v| acc.max(v))
    }

    pub(super) fn clip(&self, s0: f64, s1: f64, t0: f64, t1: f64) -> Self {
        let u_clipped = if s0 <= 0.0 && s1 >= 1.0 {
            self.clone()
        } else {
            let right = if s0 > 0.0 { self.split_u(s0).1 } else { self.clone() };
            let frac = ((s1 - s0) / (1.0 - s0)).clamp(0.0, 1.0);
            if frac < 1.0 { right.split_u(frac).0 } else { right }
        };
        if t0 <= 0.0 && t1 >= 1.0 {
            u_clipped
        } else {
            let right = if t0 > 0.0 { u_clipped.split_v(t0).1 } else { u_clipped };
            let frac = ((t1 - t0) / (1.0 - t0)).clamp(0.0, 1.0);
            if frac < 1.0 { right.split_v(frac).0 } else { right }
        }
    }

    pub(super) fn eval(&self, s: f64, t: f64) -> f64 {
        let mut col = vec![0.0; self.p + 1];
        let mut row = vec![0.0; self.q + 1];
        for i in 0..=self.p {
            let base = i * (self.q + 1);
            row.copy_from_slice(&self.c[base..base + self.q + 1]);
            for r in 1..=self.q {
                for j in 0..=(self.q - r) {
                    row[j] = (1.0 - t) * row[j] + t * row[j + 1];
                }
            }
            col[i] = row[0];
        }
        for r in 1..=self.p {
            for i in 0..=(self.p - r) {
                col[i] = (1.0 - s) * col[i] + s * col[i + 1];
            }
        }
        col[0]
    }
}

/// 3D vector 2D Bernstein polynomial on `[0, 1]^2`.
#[derive(Clone)]
pub(super) struct VecBern2 {
    pub(super) x: Bern2,
    pub(super) y: Bern2,
    pub(super) z: Bern2,
}

impl VecBern2 {
    pub(super) fn dot_const(&self, v: Vec3) -> Bern2 {
        self.x
            .scale(v.x)
            .add(&self.y.scale(v.y))
            .add(&self.z.scale(v.z))
    }

    pub(super) fn dot(&self, other: &Self) -> Bern2 {
        self.x
            .mul(&other.x)
            .add(&self.y.mul(&other.y))
            .add(&self.z.mul(&other.z))
    }

    pub(super) fn norm_sq(&self) -> Bern2 {
        self.dot(self)
    }

    pub(super) fn deriv_u(&self) -> Self {
        Self {
            x: self.x.deriv_u(),
            y: self.y.deriv_u(),
            z: self.z.deriv_u(),
        }
    }

    pub(super) fn deriv_v(&self) -> Self {
        Self {
            x: self.x.deriv_v(),
            y: self.y.deriv_v(),
            z: self.z.deriv_v(),
        }
    }

    pub(super) fn scale_bern(&self, s: &Bern2) -> Self {
        Self {
            x: self.x.mul(s),
            y: self.y.mul(s),
            z: self.z.mul(s),
        }
    }

    pub(super) fn sub(&self, other: &Self) -> Self {
        Self {
            x: self.x.sub(&other.x),
            y: self.y.sub(&other.y),
            z: self.z.sub(&other.z),
        }
    }

    pub(super) fn split_u(&self, s: f64) -> (Self, Self) {
        let (xl, xr) = self.x.split_u(s);
        let (yl, yr) = self.y.split_u(s);
        let (zl, zr) = self.z.split_u(s);
        (Self { x: xl, y: yl, z: zl }, Self { x: xr, y: yr, z: zr })
    }

    pub(super) fn split_v(&self, t: f64) -> (Self, Self) {
        let (xl, xr) = self.x.split_v(t);
        let (yl, yr) = self.y.split_v(t);
        let (zl, zr) = self.z.split_v(t);
        (Self { x: xl, y: yl, z: zl }, Self { x: xr, y: yr, z: zr })
    }

    pub(super) fn clip(&self, s0: f64, s1: f64, t0: f64, t1: f64) -> Self {
        Self {
            x: self.x.clip(s0, s1, t0, t1),
            y: self.y.clip(s0, s1, t0, t1),
            z: self.z.clip(s0, s1, t0, t1),
        }
    }

    pub(super) fn eval(&self, s: f64, t: f64) -> Vec3 {
        Vec3::new(self.x.eval(s, t), self.y.eval(s, t), self.z.eval(s, t))
    }

    pub(super) fn max_norm(&self) -> f64 {
        let mut m = 0.0_f64;
        for idx in 0..self.x.c.len() {
            let n = Vec3::new(self.x.c[idx], self.y.c[idx], self.z.c[idx]).length();
            m = m.max(n);
        }
        m
    }

    pub(super) fn max_dist_from(&self, center: Vec3) -> f64 {
        let mut m = 0.0_f64;
        for idx in 0..self.x.c.len() {
            let d = (Vec3::new(self.x.c[idx], self.y.c[idx], self.z.c[idx]) - center).length();
            m = m.max(d);
        }
        m
    }
}

/// Exact 1D de Casteljau split on `[0, 1]` at `t`.
pub(super) fn bern1_split(pts: &[f64], t: f64) -> (Vec<f64>, Vec<f64>) {
    let p = pts.len() - 1;
    let mut work = pts.to_vec();
    let mut left = vec![0.0; p + 1];
    let mut right = vec![0.0; p + 1];
    left[0] = work[0];
    right[p] = work[p];
    for r in 1..=p {
        for i in 0..=(p - r) {
            work[i] = (1.0 - t) * work[i] + t * work[i + 1];
        }
        left[r] = work[0];
        right[p - r] = work[p - r];
    }
    (left, right)
}

/// Exact 1D de Casteljau clip of `[0, 1]` to `[a, b]`.
pub(super) fn bern1_clip(pts: &[f64], a: f64, b: f64) -> Vec<f64> {
    if a <= 0.0 && b >= 1.0 {
        return pts.to_vec();
    }
    let right = if a > 0.0 { bern1_split(pts, a).1 } else { pts.to_vec() };
    let frac = ((b - a) / (1.0 - a)).clamp(0.0, 1.0);
    if frac < 1.0 { bern1_split(&right, frac).0 } else { right }
}

/// Exact 1D Bernstein derivative.
pub(super) fn bern1_deriv(pts: &[f64]) -> Vec<f64> {
    let p = pts.len() - 1;
    if p == 0 {
        return vec![0.0];
    }
    let scale = p as f64;
    (0..p).map(|i| scale * (pts[i + 1] - pts[i])).collect()
}

/// Exact 1D Bernstein product.
pub(super) fn bern1_mul(a: &[f64], b: &[f64]) -> Vec<f64> {
    let pa = a.len() - 1;
    let pb = b.len() - 1;
    let p = pa + pb;
    let mut out = vec![0.0; p + 1];
    for i in 0..=pa {
        for j in 0..=pb {
            out[i + j] += a[i] * b[j] * binom(pa, i) * binom(pb, j) / binom(p, i + j);
        }
    }
    out
}

/// Exact 1D de Casteljau evaluation at `t`.
pub(super) fn bern1_eval(pts: &[f64], t: f64) -> f64 {
    let mut work = pts.to_vec();
    let p = work.len() - 1;
    for r in 1..=p {
        for i in 0..=(p - r) {
            work[i] = (1.0 - t) * work[i] + t * work[i + 1];
        }
    }
    work[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binom_exact_up_to_40() {
        assert_eq!(binom(0, 0), 1.0);
        assert_eq!(binom(6, 3), 20.0);
        assert_eq!(binom(24, 12), 2_704_156.0);
        assert_eq!(binom(40, 20), 137_846_528_820.0);
        assert_eq!(binom(24, 0), 1.0);
        assert_eq!(binom(24, 24), 1.0);
        assert_eq!(binom(5, 6), 0.0);
    }

    #[test]
    fn bern2_mul_deriv_split_and_clip_match_pointwise() {
        // a(s, t) = (1 + 2s - s^2) * (3 - t)  -> degree (2, 1)
        // In Bernstein on [0,1]: 1 + 2s - s^2 has coeffs [1, 2, 2]; 3 - t has [3, 2].
        let a = Bern2::new(2, 1, vec![3.0, 2.0, 6.0, 4.0, 6.0, 4.0]);
        // b(s, t) = (s^2) * (1 + t^2) -> s^2: [0, 0, 1]; 1 + t^2: [1, 1, 2].
        let b = Bern2::new(2, 2, vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 2.0]);
        let prod = a.mul(&b);
        assert_eq!((prod.p, prod.q), (4, 3));

        let da_u = a.deriv_u();
        let da_v = a.deriv_v();
        let (al, ar) = a.split_u(0.3);
        let clipped = prod.clip(0.2, 0.7, 0.1, 0.8);

        for iu in 0..=5 {
            let s = iu as f64 / 5.0;
            for iv in 0..=5 {
                let t = iv as f64 / 5.0;
                let va = (1.0 + 2.0 * s - s * s) * (3.0 - t);
                let vb = (s * s) * (1.0 + t * t);
                assert!((a.eval(s, t) - va).abs() < 1e-13);
                assert!((b.eval(s, t) - vb).abs() < 1e-13);
                assert!((prod.eval(s, t) - va * vb).abs() < 1e-12);
                assert!((da_u.eval(s, t) - (2.0 - 2.0 * s) * (3.0 - t)).abs() < 1e-12);
                assert!((da_v.eval(s, t) - -(1.0 + 2.0 * s - s * s)).abs() < 1e-12);
                assert!((al.eval(s, t) - a.eval(0.3 * s, t)).abs() < 1e-12);
                assert!((ar.eval(s, t) - a.eval(0.3 + 0.7 * s, t)).abs() < 1e-12);
                assert!(
                    (clipped.eval(s, t) - prod.eval(0.2 + 0.5 * s, 0.1 + 0.7 * t)).abs() < 1e-12
                );
            }
        }
    }

    #[test]
    fn bern1_helpers_match_analytic_polynomials() {
        // p(t) = 1 + 3t - 2t^2 -> Bernstein coeffs [1, 2.5, 2]
        // q(t) = 2 - t -> Bernstein coeffs [2, 1]
        let p = [1.0, 2.5, 2.0];
        let q = [2.0, 1.0];
        let pq = bern1_mul(&p, &q);
        let dp = bern1_deriv(&p);
        let clip = bern1_clip(&pq, 0.25, 0.75);
        for k in 0..=10 {
            let t = k as f64 / 10.0;
            let vp = 1.0 + 3.0 * t - 2.0 * t * t;
            let vq = 2.0 - t;
            assert!((bern1_eval(&p, t) - vp).abs() < 1e-13);
            assert!((bern1_eval(&pq, t) - vp * vq).abs() < 1e-12);
            assert!((bern1_eval(&dp, t) - (3.0 - 4.0 * t)).abs() < 1e-12);
            let tc = 0.25 + 0.5 * t;
            let vpc = (1.0 + 3.0 * tc - 2.0 * tc * tc) * (2.0 - tc);
            assert!((bern1_eval(&clip, t) - vpc).abs() < 1e-12);
        }
    }
}
