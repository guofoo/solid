//! Enclose the *stored* rational surface. A revolution can be read with
//! its own net, and a blend can edit that net without editing its generator.
//! Work in homogeneous coordinates relative to the cone origin from the
//! first operation. Dividing by W before translating loses the very bits
//! whose effect on the normal we need to bound.
use super::{Bern2, NurbSurface, Point3, Vec3, MAX_BERN_DEG, NOW};
use std::ops::{Add, Div, Mul, Sub};

// Closed intervals. Round each primitive out by one representable number.
// Invalid arithmetic poisons the enclosure and cannot certify a patch.
#[derive(Clone, Copy)]
struct I(f64, f64);

impl From<f64> for I {
    fn from(x: f64) -> Self {
        Self(x, x)
    }
}
impl I {
    fn out(lo: f64, hi: f64) -> Self {
        if lo.is_finite() && hi.is_finite() && lo <= hi {
            Self(lo.next_down(), hi.next_up())
        } else {
            Self(f64::NEG_INFINITY, f64::INFINITY)
        }
    }
    fn abs_max(self) -> f64 {
        self.0.abs().max(self.1.abs())
    }
    fn sqrt(self) -> Self {
        Self::out(self.0.sqrt(), self.1.sqrt())
    }
}
impl Add for I {
    type Output = Self;
    fn add(self, r: Self) -> Self {
        Self::out(self.0 + r.0, self.1 + r.1)
    }
}
impl Sub for I {
    type Output = Self;
    fn sub(self, r: Self) -> Self {
        Self::out(self.0 - r.1, self.1 - r.0)
    }
}
impl Mul for I {
    type Output = Self;
    fn mul(self, r: Self) -> Self {
        let [a, b, c, d] = [self.0 * r.0, self.0 * r.1, self.1 * r.0, self.1 * r.1];
        if [a, b, c, d].iter().any(|x| !x.is_finite()) {
            return Self(f64::NEG_INFINITY, f64::INFINITY);
        }
        Self::out(a.min(b).min(c).min(d), a.max(b).max(c).max(d))
    }
}
impl Div for I {
    type Output = Self;
    fn div(self, r: Self) -> Self {
        if r.0 <= 0. {
            return Self(f64::NEG_INFINITY, f64::INFINITY);
        }
        self * Self::out(1. / r.1, 1. / r.0)
    }
}

type Poly = Bern2<I>;
type Vector = [Poly; 3];
fn dot(a: &Vector, b: &Vector) -> Poly {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
}
fn cross(a: &Vector, b: &Vector) -> Vector {
    std::array::from_fn(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        a[j].mul(&b[k]).sub(&a[k].mul(&b[j]))
    })
}

// de Boor's algorithm with different arguments at successive levels
// (blossoming). On span i the jth Bernstein coefficient over [a,b] has
// p-j copies of a and j of b. This also clips partial end spans, without
// assuming a floating-point knot insertion preserved a derivative.
struct Span<'a> {
    knots: &'a [f64],
    i: usize,
    p: usize,
    a: f64,
    b: f64,
}
impl Span<'_> {
    fn extract(&self, values: &[I]) -> Vec<I> {
        let Self { knots, i, p, a, b } = *self;
        (0..=p)
            .map(|j| {
                let mut v = values.to_vec();
                for level in 1..=p {
                    let x = if level <= p - j { a } else { b };
                    for k in (level..=p).rev() {
                        let l = knots[i - p + k];
                        let h = knots[i + 1 + k - level];
                        if x == l {
                            v[k] = v[k - 1]
                        } else if x != h {
                            let t = (I::from(x) - I::from(l)) / (I::from(h) - I::from(l));
                            v[k] = (I::from(1.) - t) * v[k - 1] + t * v[k];
                        }
                    }
                }
                v[p]
            })
            .collect()
    }
}
fn spans(knots: &[f64], p: usize, n: usize, lo: f64, hi: f64) -> Option<Vec<Span<'_>>> {
    if !(p > 0
        && p <= MAX_BERN_DEG
        && n >= p
        && knots.len() == n + p + 2
        && knots.windows(2).all(|w| w[0].is_finite() && w[0] <= w[1])
        && knots[p] <= lo
        && lo < hi
        && hi <= knots[n + 1])
    {
        return None;
    }
    Some(
        (p..=n)
            .filter_map(|i| {
                let a = lo.max(knots[i]);
                let b = hi.min(knots[i + 1]);
                (b > a).then_some(Span { knots, i, p, a, b })
            })
            .collect(),
    )
}
fn extract(u: &Span, v: &Span, values: &[I]) -> Poly {
    let rows: Vec<_> = values
        .chunks_exact(v.p + 1)
        .map(|row| v.extract(row))
        .collect();
    let mut c = vec![I::from(0.); values.len()];
    for j in 0..=v.p {
        let column: Vec<_> = rows.iter().map(|row| row[j]).collect();
        for (i, x) in u.extract(&column).into_iter().enumerate() {
            c[i * (v.p + 1) + j] = x;
        }
    }
    Poly::new(u.p, v.p, c)
}

pub(super) struct ConeNet {
    pub origin: Point3,
    pub axis: Vec3,
    pub radius: f64,
    pub slope: f64,
    pub sign: f64,
    pub wall: f64,
    pub material: f64,
}

pub(super) struct Bound {
    pub distance: f64,
    pub angle: f64,
    pub spacing_angle: f64,
}

impl Bound {
    // Only the excess over the storage allowance spends the shared
    // angular budget. This is never a credit against generator error.
    pub fn charge(&self) -> f64 {
        (self.angle - self.spacing_angle).next_up().max(0.)
    }
}

impl ConeNet {
    pub fn bound(&self, net: &NurbSurface, domain: [f64; 4]) -> Option<Bound> {
        let (p, q) = net.degrees();
        let [u0, u1, v0, v1] = domain;
        let us = spans(net.u_knots(), p, net.n(), u0, u1)?;
        let vs = spans(net.v_knots(), q, net.m(), v0, v1)?;
        let mut d = 0f64;
        let mut a = 0f64;
        let mut place = 0f64;
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        let axis = [self.axis.x, self.axis.y, self.axis.z].map(I::from);
        let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        let axis = axis.map(|x| x / len);
        for u in &us {
            for v in &vs {
                let mut coords: [Vec<I>; 4] = Default::default();
                for i in u.i - p..=u.i {
                    for j in v.i - q..=v.i {
                        let c = net.cpt(i, j).ok()?;
                        let w = if net.is_rational() { c.w } else { 1. };
                        if !(w > 1e-12 && w.is_finite() && w != NOW) {
                            return None;
                        }
                        for (k, (x, o)) in [
                            (c.x, self.origin.x),
                            (c.y, self.origin.y),
                            (c.z, self.origin.z),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let h = (-o).mul_add(w, x);
                            coords[k].push(I::out(h, h));
                        }
                        coords[3].push(I::from(w));
                    }
                }
                let [x, y, z, w] = coords.map(|c| extract(u, v, &c));
                let h = [x, y, z];
                let axial = dot(&h, &axis.map(Poly::constant));
                // Positive weights put every height in the hull of the
                // dehomogenised heights. Take the full face, never just
                // the short knot span under test. For place use only real
                // points (corners of clipped patches), not control handles.
                for (i, &weight) in w.c.iter().enumerate() {
                    let height = axial.c[i] / weight;
                    low = low.min(height.0);
                    high = high.max(height.1);
                }
                for i in [0, p] {
                    for j in [0, q] {
                        for (coord, origin) in
                            h.iter().zip([self.origin.x, self.origin.y, self.origin.z])
                        {
                            let x = I::from(origin) + coord.get(i, j) / w.get(i, j);
                            place = place.max(x.0).max(-x.1);
                        }
                    }
                }
                let (pd, pa) = self.patch(h, w, axial, axis)?;
                d = d.max(pd);
                a = a.max(pa);
            }
        }
        // The larger of the cone's axial and radial legs is the width
        // (0.3284 mm on the 2 mm Shell). One spacing covers two rounded
        // endpoints. Round this allowance down, the width up.
        let width = ((high - low).next_up() * self.slope.abs().max(1.)).next_up();
        let spacing_angle = ((place.next_up() - place) / width).next_down();
        if !(width.is_finite() && width > 0. && (0.0..0.5).contains(&spacing_angle)) {
            return None;
        }
        Some(Bound {
            distance: d,
            angle: a,
            spacing_angle,
        })
    }

    fn patch(&self, h: Vector, w: Poly, z: Poly, axis: [I; 3]) -> Option<(f64, f64)> {
        let one = I::from(1.);
        let s = I::from(self.slope);
        let hyp = (one + s * s).sqrt();
        let r: Vector = std::array::from_fn(|i| h[i].sub(&z.scale(axis[i])));
        // L/W is the expected offset radius at this height. With rho=|R|
        // and L positive, |rho-L| <= |rho²-L²|/L.
        let l = w
            .scale(I::from(self.radius) - I::from(self.sign * self.wall) * hyp)
            .add(&z.scale(s));
        let r2 = dot(&r, &r);
        let l2 = l.mul(&l);
        let min = |p: &Poly| I::from(p.c.iter().map(|x| x.0).fold(f64::INFINITY, f64::min));
        let (wm, lm) = (min(&w), min(&l));
        let error = I::from(r2.sub(&l2).c.iter().map(|x| x.abs_max()).fold(0., f64::max)) / lm;
        let dist = error / (wm * hyp);
        if !(wm.0 > 0. && lm.0 > error.1 && dist.1.is_finite()) {
            return None;
        }

        // J = W³ (H/W)_u x (H/W)_v. Compare its oriented direction to
        // V = 2 L R - s (rho²+L²) axis, polynomial and within |s|(rho-L)²
        // of 2 L (R - s rho axis), the exact scaled cone normal.
        let hu = h.each_ref().map(Poly::deriv_u);
        let hv = h.each_ref().map(Poly::deriv_v);
        let (wu, wv) = (w.deriv_u(), w.deriv_v());
        let (a, b, c) = (cross(&hu, &hv), cross(&h, &hv), cross(&hu, &h));
        let sense = self.material * self.sign * if self.wall > 0. { -1. } else { 1. };
        let j: Vector = std::array::from_fn(|i| {
            a[i].mul(&w)
                .sub(&b[i].mul(&wu))
                .sub(&c[i].mul(&wv))
                .scale(I::from(sense))
        });
        let axial = r2.add(&l2).scale(s);
        let v: Vector =
            std::array::from_fn(|i| r[i].mul(&l).scale(I::from(2.)).sub(&axial.scale(axis[i])));
        let correction = I::from(self.slope.abs()) * error * error;
        let length = I::from(2.) * lm * (lm - error) * hyp;
        let turn = correction / (length - correction);
        // The four polynomials have identical degrees. If each dot
        // coefficient is positive and |cross_i| <= t dot_i then the
        // same holds at every parameter by convexity. atan(t) <= t.
        let [x, y, z] = cross(&j, &v);
        let angle = angle_ratio(&[x, y, z, dot(&j, &v)], 2)?;
        let bound = I::from(angle) + turn;
        bound.1.is_finite().then_some((dist.1, bound.1))
    }
}

// Near the limit a single coefficient can give a loose enclosure (e.g.
// the post at Y=4e6). Halve the residual polynomials, leaving the face
// width and all budgets unchanged. Two rounds mean at most 16 leaves.
fn angle_ratio(polys: &[Poly; 4], depth: usize) -> Option<f64> {
    let [x, y, z, d] = polys;
    let mut angle = 0f64;
    for (k, &denom) in d.c.iter().enumerate() {
        if !(denom.0 > 0.) {
            return None;
        }
        let [a, b, c] = [x, y, z].map(|p| I::from(p.c[k].abs_max()));
        let norm = (a * a + b * b + c * c).1.sqrt().next_up();
        angle = angle.max((I::from(norm) / denom).1);
    }
    if depth == 0 || angle <= super::ANGLE {
        return Some(angle);
    }
    let halves = polys.each_ref().map(|p| p.split_u(I::from(0.5)));
    let mut refined = 0f64;
    for right in [false, true] {
        let parts = halves.each_ref().map(|(a, b)| if right { b } else { a });
        let [(a, b), (c, d), (e, f), (g, h)] = parts.map(|p| p.split_v(I::from(0.5)));
        for child in [[a, c, e, g], [b, d, f, h]] {
            refined = refined.max(angle_ratio(&child, depth - 1)?);
        }
    }
    Some(refined.min(angle))
}
