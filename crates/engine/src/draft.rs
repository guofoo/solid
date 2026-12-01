//! The offset kernel can pass straight through collapse and return a wound polygon
//! again. During its linear loft every first contact is a vertex meeting an edge.
use crate::{BuildError, P2};
use makepad_csg_cad::{region::offset_loop, Sketch};

const COLLAPSE: &str = "This draft closes or crosses an outline before the full height. Use a smaller angle or height.";
fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

#[derive(Copy, Clone)]
struct Vertex {
    base: P2,
    top: P2,
}
impl Vertex {
    fn at(self, t: f64) -> P2 {
        std::array::from_fn(|i| self.base[i] + (self.top[i] - self.base[i]) * t)
    }
}

// Times when p, a and b are collinear. The cross product is quadratic in
// height even when the kernel clamps the miter at a very acute corner.
fn contacts(p: Vertex, a: Vertex, b: Vertex) -> bool {
    if (0..2).any(|i| {
        let lo = a.base[i].min(a.top[i]).min(b.base[i]).min(b.top[i]);
        let hi = a.base[i].max(a.top[i]).max(b.base[i]).max(b.top[i]);
        p.base[i].max(p.top[i]) < lo || p.base[i].min(p.top[i]) > hi
    }) {
        return false;
    }
    let e = sub(b.base, a.base);
    let v = sub(p.base, a.base);
    let de = sub(sub(b.top, a.top), e);
    let dv = sub(sub(p.top, a.top), v);
    let (aa, bb, cc) = (cross(de, dv), cross(de, v) + cross(e, dv), cross(e, v));
    let hits = |t: f64| {
        if !(0. ..=1.).contains(&t) {
            return false;
        }
        let q = p.at(t);
        dot(sub(q, a.at(t)), sub(q, b.at(t))) <= 1e-14
    };
    if aa == 0. {
        if bb != 0. {
            return hits(-cc / bb);
        }
        if cc != 0. {
            return false;
        }
        // Always collinear. First contact must be with an endpoint.
        return hits(0.)
            || hits(1.)
            || [a, b].iter().any(|end| {
                let v = sub(p.base, end.base);
                let dv = sub(sub(p.top, end.top), v);
                let i = usize::from(dv[1].abs() > dv[0].abs());
                dv[i] != 0. && hits(-v[i] / dv[i])
            });
    }
    let disc = bb * bb - 4. * aa * cc;
    if disc < 0. {
        return false;
    }
    let q = -0.5 * (bb + disc.sqrt().copysign(bb));
    if q == 0. {
        hits(-bb / (2. * aa))
    } else {
        hits(q / aa) || hits(cc / q)
    }
}

pub(crate) fn validate(sketch: &Sketch, height: f64, degrees: f64, stop: &dyn Fn() -> bool) -> Result<(), BuildError> {
    if !degrees.is_finite() || degrees.abs() >= 80. {
        return Err(BuildError::new(
            "The draft angle must be between -80 and 80 degrees, excluding both limits.",
        ));
    }
    if degrees == 0. {
        return Ok(());
    }
    let offset = -height.abs() * degrees.to_radians().tan();
    if !offset.is_finite() {
        return Err(BuildError::new(COLLAPSE));
    }
    let mut vertices = Vec::new();
    let mut edges = Vec::new();
    for region in sketch.regions(&crate::sketch::tolerance()).map_err(BuildError::new)? {
        for ring in region.loops() {
            let top = offset_loop(ring, offset).ok_or_else(|| BuildError::new(COLLAPSE))?;
            let base = vertices.len();
            for (i, &p) in ring.iter().enumerate() {
                let j = (i + 1) % ring.len();
                if dot(sub(ring[j], p), sub(top[j], top[i])) <= 0. {
                    return Err(BuildError::new(COLLAPSE));
                }
                vertices.push(Vertex { base: p, top: top[i] });
                edges.push((base + i, base + j));
            }
        }
    }
    for (i, &p) in vertices.iter().enumerate() {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        if edges
            .iter()
            .any(|&(a, b)| i != a && i != b && contacts(p, vertices[a], vertices[b]))
        {
            return Err(BuildError::new(COLLAPSE));
        }
    }
    Ok(())
}
