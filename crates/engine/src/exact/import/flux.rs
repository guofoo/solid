//! Integrate the source face before it becomes kernel topology. Green's theorem reduces
//! the surface integral of (P - origin) · (Su × Sv) / 3 to its oriented STEP edge loops.
//! Compare this flux with the mass integrator on the finished solid. Distances are mm.
use super::{
    geometry::{Explain, Frame, Geometry},
    part21::*,
};
use makepad_csg_brep::{
    curve::curve::CurveKind,
    kernel::Kernel,
    math::{Vec2, Vec3},
    surface::surface::Surface,
    topology::brep_data::BrepData,
};
use std::{
    collections::HashMap,
    f64::consts::{PI, TAU},
};

// Positive abscissae and weights for the 12-point Gauss-Legendre rule on [-1,1].
const GAUSS: [(f64, f64); 6] = [
    (0.1252334085114692, 0.2491470458134028),
    (0.3678314989981802, 0.2334925365383548),
    (0.5873179542866175, 0.2031674267230659),
    (0.7699026741943047, 0.1600783285433462),
    (0.9041172563704749, 0.1069393259953184),
    (0.9815606342467192, 0.0471753363865118),
];
fn quadrature(a: f64, b: f64) -> impl Iterator<Item = (f64, f64)> {
    (0..12).map(move |i| {
        let (t, w) = GAUSS[if i < 6 { 5 - i } else { i - 6 }];
        let t = if i < 6 { -t } else { t };
        ((a + b + (b - a) * t) * 0.5, (b - a) * w * 0.5)
    })
}

pub(super) enum Support<'a> {
    Plane(Frame),
    Cone(Frame, f64, f64),
    Sphere(Frame, f64),
    Torus(Frame, f64, f64),
    Spline {
        surface: &'a Surface,
        u: Vec<f64>,
        v: Vec<f64>,
        periodic_v: bool,
        seeds: Vec<(Vec2, Vec3)>,
    },
}
impl<'a> Support<'a> {
    pub(super) fn new(k: &Kernel, g: &Geometry<'_>, id: Id, s: &'a Surface) -> R<Self> {
        if let makepad_csg_brep::surface::surface::SurfaceKind::BSpline(net) = s.kind() {
            let c = net.canonical().msg()?;
            let (u, v) = (c.u_knots, c.v_knots);
            let dom = s.natural_uv_domain_with_nurb(k).msg()?;
            let grid = |knots: &[f64], lo: f64, hi: f64| {
                let mut out = vec![lo];
                for w in knots.windows(2) {
                    for i in 0..4 {
                        let t = w[0] + (w[1] - w[0]) * (i as f64 / 4.);
                        if lo < t && t < hi {
                            out.push(t)
                        }
                    }
                }
                out.push(hi);
                out
            };
            let ug = grid(&u, dom.min().x, dom.max().x);
            let vg = grid(&v, dom.min().y, dom.max().y);
            let mut seeds = vec![];
            let mut periodic_v = true;
            for x in ug {
                let mut row = vec![];
                for &y in &vg {
                    let uv = Vec2::new(x, y);
                    row.push((uv, s.evaluate_point(k, uv).msg()?));
                }
                periodic_v &= row[0].1.distance(row.last().unwrap().1) <= g.tol;
                seeds.extend(row)
            }
            return Ok(Self::Spline {
                surface: s,
                u,
                v,
                periodic_v,
                seeds,
            });
        }
        Self::analytic(g, id)
    }
    pub(super) fn analytic(g: &Geometry, id: Id) -> R<Self> {
        let kind = g.file.kind(id)?;
        let a = g.file.fields(id, kind)?;
        let f = g.frame(a.at(1)?.id()?)?;
        let len = |i: usize| -> R<f64> { Ok(a.at(i)?.num()? * g.mm) };
        match kind {
            "PLANE" => Ok(Self::Plane(f)),
            "CYLINDRICAL_SURFACE" => Ok(Self::Cone(f, len(2)?, 0.)),
            "CONICAL_SURFACE" => Ok(Self::Cone(f, len(2)?, (a.at(3)?.num()? * g.angle).tan())),
            "SPHERICAL_SURFACE" => Ok(Self::Sphere(f, len(2)?)),
            "TOROIDAL_SURFACE" => Ok(Self::Torus(f, len(2)?, len(3)?)),
            _ => Err(format!("unsupported surface {kind}")),
        }
    }
    fn frame(&self) -> Option<&Frame> {
        match self {
            Self::Plane(f) | Self::Cone(f, ..) | Self::Sphere(f, ..) | Self::Torus(f, ..) => {
                Some(f)
            }
            _ => None,
        }
    }
    pub(super) fn at(&self, k: &Kernel, uv: Vec2) -> R<(Vec3, Vec3, Vec3)> {
        let (u, v) = (uv.x, uv.y);
        if let Self::Spline { surface, .. } = self {
            return surface.evaluate_1st_derivatives(k, uv, false, false).msg();
        }
        let f = self.frame().unwrap();
        let h = f.x * u.cos() + f.y * u.sin();
        let d = f.z.cross(h);
        let (rho, z, dr, dz) = match self {
            Self::Plane(_) => return Ok((f.o + f.x * u + f.y * v, f.x, f.y)),
            Self::Cone(_, r, m) => (r + v * m, v, *m, 1.),
            Self::Sphere(_, r) => (r * v.cos(), r * v.sin(), -r * v.sin(), r * v.cos()),
            Self::Torus(_, r, t) => (r + t * v.cos(), t * v.sin(), -t * v.sin(), t * v.cos()),
            _ => unreachable!(),
        };
        Ok((f.o + h * rho + f.z * z, d * rho, h * dr + f.z * dz))
    }
    pub(super) fn uv(&self, k: &Kernel, p: Vec3, tol: f64) -> R<Vec2> {
        if let Self::Spline { surface, seeds, .. } = self {
            let dom = surface.natural_uv_domain_with_nurb(k).msg()?;
            let mut near = seeds
                .iter()
                .map(|(uv, q)| ((p - *q).dot(p - *q), *uv))
                .collect::<Vec<_>>();
            near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let mut best = (f64::INFINITY, dom.min());
            for (_, mut uv) in near {
                for _ in 0..18 {
                    let (q, du, dv) = self.at(k, uv)?;
                    let d = p - q;
                    let dist = d.length();
                    if dist < best.0 {
                        best = (dist, uv)
                    }
                    if dist <= tol.min(1e-10) {
                        return Ok(uv);
                    }
                    let n = du.cross(dv);
                    let nn = n.dot(n);
                    if nn <= 1e-24 {
                        break;
                    }
                    let next = Vec2::new(
                        (uv.x + d.cross(dv).dot(n) / nn).clamp(dom.min().x, dom.max().x),
                        (uv.y + du.cross(d).dot(n) / nn).clamp(dom.min().y, dom.max().y),
                    );
                    if next == uv {
                        break;
                    }
                    uv = next;
                }
                if best.0 <= tol * 0.01 {
                    break;
                }
            }
            return Ok(best.1);
        }
        let f = self.frame().unwrap();
        let d = p - f.o;
        let (x, y, z) = (d.dot(f.x), d.dot(f.y), d.dot(f.z));
        Ok(match self {
            Self::Plane(_) => Vec2::new(x, y),
            Self::Sphere(..) => Vec2::new(y.atan2(x), z.atan2(x.hypot(y))),
            Self::Torus(_, r, _) => Vec2::new(y.atan2(x), z.atan2(x.hypot(y) - r)),
            _ => Vec2::new(y.atan2(x), z),
        })
    }
    fn primitive(&self, k: &Kernel, uv: Vec2, origin: Vec3) -> R<(f64, f64)> {
        if let Self::Plane(f) = self {
            return Ok((uv.y, uv.y * (f.o - origin).dot(f.z) / 3.));
        }
        let (base, end, knots, along_u) = match self {
            Self::Spline {
                u,
                periodic_v: true,
                ..
            } => (u[0], uv.x, u.as_slice(), true),
            Self::Spline { v, .. } => (v[0], uv.y, v.as_slice(), false),
            Self::Cone(_, r, m) if *m != 0. => (-r / m, uv.y, &[][..], false),
            _ => (0., uv.y, &[][..], false),
        };
        let mut stops = vec![base];
        stops.extend(
            knots
                .iter()
                .copied()
                .filter(|t| *t > base.min(end) && *t < base.max(end)),
        );
        stops.push(end);
        if base > end {
            stops[1..].sort_by(|a, b| b.total_cmp(a))
        }
        let (mut area, mut flux) = (0., 0.);
        for ab in stops.windows(2) {
            for (t, w) in quadrature(ab[0], ab[1]) {
                let (p, du, dv) = self.at(
                    k,
                    if along_u {
                        Vec2::new(t, uv.y)
                    } else {
                        Vec2::new(uv.x, t)
                    },
                )?;
                let n = du.cross(dv);
                area += w * n.length();
                flux += w * (p - origin).dot(n) / 3.;
            }
        }
        Ok((area, flux))
    }
}

pub(super) fn face(
    k: &Kernel,
    g: &Geometry<'_>,
    surface_id: Id,
    surface: &Surface,
    d: &BrepData,
    start: usize,
    sense: bool,
    origin: Vec3,
) -> R<(f64, f64)> {
    let s = Support::new(k, g, surface_id, surface)?;
    let loops = &d.loops[start..];
    let mut counts = HashMap::new();
    let mut directions = vec![];
    for l in loops {
        if l.loop_type == 1 {
            let p = d.vertices[l.vertex as usize].point;
            let uv = s.uv(k, p, g.tol)?;
            if s.at(k, uv)?.0.distance(p) > g.tol {
                return Err("a vertex loop lies off its surface".into());
            }
            continue;
        }
        for eu in &d.edgeuses[l.start_eu as usize..(l.start_eu + l.num_eu) as usize] {
            *counts.entry(eu.edge).or_insert(0) += 1;
            if let Support::Sphere(f, r) = &s {
                let e = &d.edges[eu.edge as usize];
                let c = &d.curves_3d[e.curve as usize].object;
                for i in 0..9 {
                    let t =
                        e.interval.min() + (e.interval.max() - e.interval.min()) * i as f64 / 8.;
                    directions.push((c.evaluate_point(k, t).msg()? - f.o) * (1. / r));
                }
            }
        }
    }
    let whole =
        counts.values().all(|&n| n == 2) && loops.iter().filter(|l| l.loop_type == 0).count() <= 1;
    let sign = if sense { 1. } else { -1. };
    let (mut area, mut volume, mut angle) = (0., 0., 0.);
    let mut vector_area = Vec3::new(0., 0., 0.);
    let mut pole = Vec3::new(1., 0., 0.);
    if !directions.is_empty() {
        let mut best = f64::NEG_INFINITY;
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    if (x, y, z) == (0, 0, 0) {
                        continue;
                    }
                    let n = Vec3::new(x as f64, y as f64, z as f64);
                    let n = n * (1. / n.length());
                    let score = directions
                        .iter()
                        .map(|h| h.dot(n))
                        .fold(f64::INFINITY, f64::min);
                    if score > best {
                        best = score;
                        pole = n;
                    }
                }
            }
        }
    }
    for l in loops.iter().filter(|l| l.loop_type == 0) {
        let mut last_v = None::<f64>;
        let mut edges = d.edgeuses[l.start_eu as usize..(l.start_eu + l.num_eu) as usize]
            .iter()
            .collect::<Vec<_>>();
        if !sense {
            edges.reverse()
        }
        for eu in edges {
            let e = &d.edges[eu.edge as usize];
            let c = &d.curves_3d[e.curve as usize].object;
            let (lo, hi) = (e.interval.min(), e.interval.max());
            let mut spans = vec![lo];
            match c.kind() {
                CurveKind::BSpline(b) => {
                    spans.extend(b.knots(None).msg()?.0.iter().filter(|&&t| t > lo && t < hi))
                }
                CurveKind::Ellipse(e) => {
                    // A clipped conic keeps the rational curve's original knot spans.
                    spans.extend(e.base().knots(None).msg()?.0.iter().filter(|&&t| t > lo && t < hi))
                }
                _ => {}
            }
            spans.push(hi);
            if (eu.orientation != 0) != sense {
                spans.reverse()
            }
            for &t in &spans {
                let p = c.evaluate_point(k, t).msg()?;
                let uv = s.uv(k, p, g.tol)?;
                if s.at(k, uv)?.0.distance(p) > g.tol {
                    return Err("an edge endpoint lies off its surface".into());
                }
            }
            for ab in spans.windows(2) {
                for (t, w) in quadrature(ab[0], ab[1]) {
                    let vals = c.evaluate(k, t, 1, false, true).msg()?;
                    let (p, tangent) = (vals[0], vals[1]);
                    let mut uv = s.uv(k, p, g.tol)?;
                    if matches!(s, Support::Torus(..)) {
                        if let Some(last) = last_v {
                            uv.y += TAU * ((last - uv.y) / TAU).round()
                        }
                        last_v = Some(uv.y)
                    }
                    let (q, du, dv) = s.at(k, uv)?;
                    if q.distance(p) > g.tol {
                        return Err("a boundary edge lies off its surface".into());
                    }
                    if let Support::Sphere(f, r) = &s {
                        if whole {
                            continue;
                        }
                        let h = (p - f.o) * (1. / r);
                        angle += w * pole.cross(h).dot(tangent) / (r * (1. + pole.dot(h)));
                        vector_area = vector_area + (p - f.o).cross(tangent) * (w * 0.5);
                        continue;
                    }
                    if whole && matches!(s, Support::Torus(..)) {
                        continue;
                    }
                    let n = du.cross(dv);
                    let nn = n.dot(n);
                    if nn <= 0. {
                        return Err("singular boundary on the support surface".into());
                    }
                    let rate = if matches!(
                        s,
                        Support::Spline {
                            periodic_v: true,
                            ..
                        }
                    ) {
                        du.cross(tangent).dot(n) / nn
                    } else {
                        -tangent.cross(dv).dot(n) / nn
                    };
                    let (a, v) = s.primitive(k, uv, origin)?;
                    area += w * rate * a;
                    volume += w * rate * v;
                }
            }
        }
    }
    if let Support::Sphere(f, r) = s {
        if whole {
            // A doubled meridian closes the complete spherical parameter patch only
            // when it reaches both poles. A vertex loop can also mark its singularity.
            let poles = [f.o + f.z * r, f.o - f.z * r];
            if counts.is_empty() {
                if loops.len() != 1
                    || !poles
                        .iter()
                        .any(|p| p.distance(d.vertices[loops[0].vertex as usize].point) <= g.tol)
                {
                    return Err("the spherical vertex loop misses its pole".into());
                }
            } else {
                let reached = poles.map(|pole| {
                    counts.keys().any(|&i| {
                        let e = &d.edges[i as usize];
                        [e.start_vertex, e.end_vertex]
                            .iter()
                            .any(|&v| pole.distance(d.vertices[v as usize].point) <= g.tol)
                    })
                });
                if reached != [true, true] {
                    return Err("the spherical seam does not reach both poles".into());
                }
            }
            return Ok((sign * 4. * PI * r.powi(3) / 3., 4. * PI * r * r));
        }
        let a = (sign * angle).rem_euclid(4. * PI) * r * r;
        return Ok((((f.o - origin).dot(vector_area) + sign * r * a) / 3., a));
    }
    if let Support::Torus(_, r, t) = s {
        if whole {
            if counts.len() != 2 {
                return Err("the torus needs two independent closed seams".into());
            }
            // Follow the two oriented curves on the periodic surface. Their lattice
            // determinant is one when their chart covers the torus exactly once.
            let mut winding = Vec::new();
            for &index in counts.keys() {
                let e = &d.edges[index as usize];
                let c = &d.curves_3d[e.curve as usize].object;
                if e.start_vertex != e.end_vertex {
                    return Err("a torus seam is open".into());
                }
                let mut w = [0., 0.];
                let mut last = None::<Vec2>;
                for j in 0..=64 {
                    let p = c
                        .evaluate_point(
                            k,
                            e.interval.min()
                                + (e.interval.max() - e.interval.min()) * j as f64 / 64.,
                        )
                        .msg()?;
                    let uv = s.uv(k, p, g.tol)?;
                    if let Some(old) = last {
                        for (a, b) in w.iter_mut().zip([uv.x - old.x, uv.y - old.y]) {
                            *a += b - TAU * (b / TAU).round();
                        }
                    }
                    last = Some(uv);
                }
                winding.push(w.map(|n| (n / TAU).round() as i64));
            }
            let ([a, b], [c, d]) = (winding[0], winding[1]);
            if (a * d - b * c).abs() != 1 {
                return Err("the torus seams do not go around both directions once".into());
            }
            return Ok((sign * 2. * PI * PI * r * t * t, 4. * PI * PI * r * t));
        }
    }
    if !area.is_finite() || sign * area <= 0. {
        return Err("the face boundary runs the wrong way or encloses no area".into());
    }
    Ok((volume, sign * area))
}
