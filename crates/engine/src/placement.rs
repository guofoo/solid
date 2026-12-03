use crate::{
    display::{cross, dot, unit},
    placement_matrix, plane_axes, FacePick, Plane, P3,
};

pub type PlacementMatrix = [[f64; 4]; 3];

pub const IDENTITY_PLACEMENT: PlacementMatrix = [
    [1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.],
];

/// Recover a placement from its rigid matrix. At gimbal lock choose X = 0.
pub fn placement_from_matrix(m: PlacementMatrix) -> (P3, P3) {
    let rotation = m.map(|[x, y, z, _]| [x, y, z]);
    (m.map(|row| row[3]), crate::rotation::euler_angles(&rotation, crate::rotation::EulerUse::Placement))
}

/// Compose two rigid matrices, applying the outer placement last.
pub fn compose_placement_matrices(a: PlacementMatrix, b: PlacementMatrix) -> PlacementMatrix {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum::<f64>() + if j == 3 { a[i][3] } else { 0. })
    })
}

pub fn inverse_placement_matrix(m: PlacementMatrix) -> PlacementMatrix {
    std::array::from_fn(|i| std::array::from_fn(|j| if j < 3 { m[j][i] }
        else { -(0..3).map(|k| m[k][i] * m[k][3]).sum::<f64>() }))
}

/// Compose two (position, rotation) pairs, applying the outer placement last.
pub fn compose_placements(outer: (P3, P3), inner: (P3, P3)) -> (P3, P3) {
    placement_from_matrix(compose_placement_matrices(
        placement_matrix(outer.0, outer.1), placement_matrix(inner.0, inner.1),
    ))
}

/// Horizontal, vertical and normal axes of a sketch plane after a rigid placement.
pub fn placed_plane_axes(matrix: PlacementMatrix, plane: Plane) -> (P3, P3, P3) {
    let turn = |p: P3| matrix.map(|[x, y, z, _]| dot([x, y, z], p));
    let (u, v, n) = plane_axes(plane);
    (turn(u), turn(v), turn(n))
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
