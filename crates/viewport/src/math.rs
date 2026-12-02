//! Small f64 vector helpers for the camera, picking and the handles.

pub type V3 = [f64; 3];
/// A rigid placement as the rows of a 3x4 matrix (rotation, then translation in the last column).
pub type M34 = [[f64; 4]; 3];

pub const IDENTITY: M34 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn length(a: V3) -> f64 {
    dot(a, a).sqrt()
}

pub fn normalize(a: V3) -> V3 {
    let l = length(a);
    if l > 1e-300 {
        scale(a, 1.0 / l)
    } else {
        [0.0, 0.0, 0.0]
    }
}

/// The unit axis with this index: 0 is X, 1 is Y, 2 is Z.
pub fn axis(i: usize) -> V3 {
    let mut a = [0.0; 3];
    a[i] = 1.0;
    a
}

/// Two unit vectors that with `n` make a right-handed frame (u x v = n).
pub fn plane_basis(n: V3) -> (V3, V3) {
    let helper = if n[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let u = normalize(cross(helper, n));
    let v = cross(n, u);
    (u, v)
}

/// A point moved by the placement.
pub fn apply(m: &M34, p: V3) -> V3 {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}

/// The placement's translation.
pub fn origin(m: &M34) -> V3 {
    [m[0][3], m[1][3], m[2][3]]
}

/// A world point in the placement's local frame. The placement is rigid, so its inverse rotation
/// is its transpose.
pub fn to_local_point(m: &M34, p: V3) -> V3 {
    to_local_dir(m, sub(p, origin(m)))
}

/// A world direction in the placement's local frame.
pub fn to_local_dir(m: &M34, d: V3) -> V3 {
    [
        m[0][0] * d[0] + m[1][0] * d[1] + m[2][0] * d[2],
        m[0][1] * d[0] + m[1][1] * d[1] + m[2][1] * d[2],
        m[0][2] * d[0] + m[1][2] * d[1] + m[2][2] * d[2],
    ]
}

/// Where a ray enters an axis-aligned box, if it does (the distance along the ray, never negative).
pub fn ray_box(o: V3, d: V3, min: V3, max: V3) -> Option<f64> {
    let mut t0 = 0.0f64;
    let mut t1 = f64::INFINITY;
    for i in 0..3 {
        if d[i].abs() < 1e-300 {
            if o[i] < min[i] || o[i] > max[i] {
                return None;
            }
        } else {
            let a = (min[i] - o[i]) / d[i];
            let b = (max[i] - o[i]) / d[i];
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
            if t0 > t1 {
                return None;
            }
        }
    }
    Some(t0)
}

/// The distance along a ray to a triangle, seen from the front (Moller-Trumbore).
pub fn ray_triangle(o: V3, d: V3, a: V3, b: V3, c: V3) -> Option<f64> {
    ray_triangle_sided(o,d,a,b,c,false)
}

pub(crate) fn ray_triangle_sided(o: V3, d: V3, a: V3, b: V3, c: V3, both_sides: bool) -> Option<f64> {
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-14 || (!both_sides && det < 0.) {
        return None;
    }
    let inv = 1.0 / det;
    let s = sub(o, a);
    let u = dot(s, p) * inv;
    let eps = 1e-12;
    if !(-eps..=1.0 + eps).contains(&u) {
        return None;
    }
    let q = cross(s, e1);
    let v = dot(d, q) * inv;
    if v < -eps || u + v > 1.0 + eps {
        return None;
    }
    let t = dot(e2, q) * inv;
    (t > 1e-9).then_some(t)
}

/// Where a ray meets the plane through `p0` with normal `n`: the distance along the ray.
pub fn ray_plane(o: V3, d: V3, p0: V3, n: V3) -> Option<f64> {
    let denom = dot(d, n);
    if denom.abs() < 1e-9 {
        return None;
    }
    let t = dot(sub(p0, o), n) / denom;
    (t > 0.0).then_some(t)
}

/// The parameter along the line `p0 + s * a` (a is a unit vector) of its point nearest a ray.
pub fn line_param_nearest_ray(p0: V3, a: V3, o: V3, d: V3) -> Option<f64> {
    let w = sub(p0, o);
    let b = dot(a, d);
    let denom = 1.0 - b * b;
    if denom < 1e-6 {
        return None;
    }
    Some((b * dot(d, w) - dot(a, w)) / denom)
}

/// The distance in the plane from point `p` to the segment a-b.
pub fn dist_point_segment_2d(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let ap = [p[0] - a[0], p[1] - a[1]];
    let len2 = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if len2 > 1e-12 { ((ap[0] * ab[0] + ap[1] * ab[1]) / len2).clamp(0.0, 1.0) } else { 0.0 };
    let q = [a[0] + ab[0] * t - p[0], a[1] + ab[1] * t - p[1]];
    (q[0] * q[0] + q[1] * q[1]).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_hits_a_triangle_in_front_of_it_and_misses_one_beside_it() {
        let (a, b, c) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let t = ray_triangle([0.2, 0.2, 5.0], [0.0, 0.0, -1.0], a, b, c).unwrap();
        assert!((t - 5.0).abs() < 1e-12);
        assert!(ray_triangle([2.0, 2.0, 5.0], [0.0, 0.0, -1.0], a, b, c).is_none());
        // Behind the ray's start.
        assert!(ray_triangle([0.2, 0.2, -5.0], [0.0, 0.0, -1.0], a, b, c).is_none());
    }

    #[test]
    fn a_ray_enters_a_box_at_its_near_face() {
        let t = ray_box([0.0, 0.0, 10.0], [0.0, 0.0, -1.0], [-1.0; 3], [1.0; 3]).unwrap();
        assert!((t - 9.0).abs() < 1e-12);
        assert!(ray_box([5.0, 0.0, 10.0], [0.0, 0.0, -1.0], [-1.0; 3], [1.0; 3]).is_none());
    }

    #[test]
    fn local_and_world_points_round_trip_through_a_placement() {
        // A quarter turn about Y, then a move.
        let m: M34 = [[0.0, 0.0, 1.0, 5.0], [0.0, 1.0, 0.0, 6.0], [-1.0, 0.0, 0.0, 7.0]];
        let p = [1.0, 2.0, 3.0];
        let w = apply(&m, p);
        let back = to_local_point(&m, w);
        for i in 0..3 {
            assert!((back[i] - p[i]).abs() < 1e-12);
        }
    }

    #[test]
    fn the_nearest_point_of_an_axis_to_a_ray_is_where_they_cross() {
        // The X axis and a ray that crosses it at x = 3.
        let s = line_param_nearest_ray([0.0; 3], [1.0, 0.0, 0.0], [3.0, 5.0, 0.0], [0.0, -1.0, 0.0]).unwrap();
        assert!((s - 3.0).abs() < 1e-12);
    }

    #[test]
    fn a_plane_basis_is_right_handed_and_unit() {
        for n in [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]] {
            let (u, v) = plane_basis(n);
            let c = cross(u, v);
            for i in 0..3 {
                assert!((c[i] - n[i]).abs() < 1e-12);
            }
            assert!((length(u) - 1.0).abs() < 1e-12 && (length(v) - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn the_back_of_a_triangle_cannot_win_a_pick() {
        let (a, b, c) = ([0.0; 3], axis(0), axis(1));
        assert!(ray_triangle([0.2, 0.2, -1.0], axis(2), a, b, c).is_none());
    }
}
