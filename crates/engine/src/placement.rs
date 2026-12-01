use crate::{
    display::{cross, dot, unit},
    placement_matrix, plane_axes, FacePick, Plane, P3,
};

/// Recover a placement from its rigid matrix. At gimbal lock choose X = 0.
pub fn placement_from_matrix(m: [[f64; 4]; 3]) -> (P3, P3) {
    let cy = m[0][0].hypot(m[1][0]);
    let y = (-m[2][0]).atan2(cy);
    let (x, z) = if cy > 1e-14 {
        (m[2][1].atan2(m[2][2]), m[1][0].atan2(m[0][0]))
    } else {
        (0., (-m[0][1]).atan2(m[1][1]))
    };
    (m.map(|row| row[3]), [x, y, z].map(f64::to_degrees))
}

/// Compose two (position, rotation) pairs, applying the outer placement last.
pub fn compose_placements(outer: (P3, P3), inner: (P3, P3)) -> (P3, P3) {
    let a = placement_matrix(outer.0, outer.1);
    let b = placement_matrix(inner.0, inner.1);
    placement_from_matrix(std::array::from_fn(|i| {
        std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum::<f64>() + if j == 3 { a[i][3] } else { 0. })
    }))
}

/// Sketch frame in body coordinates. Use the nearest (unoriented) base plane
/// and the projection of world up for v. At the poles retain the Top grid.
pub fn sketch_placement_on_face(pick: FacePick) -> (Plane, P3, P3) {
    let n = unit(pick.normal).unwrap_or([0., 1., 0.]);
    let [x, y, z] = n.map(f64::abs);
    let plane = if y >= x && y >= z {
        Plane::Xz
    } else if x > z {
        Plane::Yz
    } else {
        Plane::Xy
    };
    let (bu, bv, bn) = plane_axes(plane);
    let u = unit(cross([0., 1., 0.], n)).unwrap_or([1., 0., 0.]);
    let v = cross(n, u);
    let h = dot(n, pick.point);
    let m = std::array::from_fn(|i| {
        [0, 1, 2, 3].map(|j| if j == 3 { h * n[i] } else { u[i] * bu[j] + v[i] * bv[j] + n[i] * bn[j] })
    });
    let (p, r) = placement_from_matrix(m);
    (plane, p, r)
}
