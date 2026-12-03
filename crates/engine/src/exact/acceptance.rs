//! Check the surface the caller actually receives, after conversion to f32.
use crate::{
    display::{cross, dot, sub},
    approximation::Approximation, BuildError, Mesh,
};
use std::collections::{hash_map::Entry, HashMap};

pub(super) fn surface(mesh: &Mesh, volume: f64, area: f64, chord: f64) -> Result<(), BuildError> {
    let mut points = HashMap::new();
    let vertices: Vec<_> = mesh
        .positions
        .iter()
        .map(|p| {
            let next = points.len() as u32;
            *points.entry(p.map(|x| (x + 0.).to_bits())).or_insert(next)
        })
        .collect();
    let origin = mesh.min.map(f64::from);
    let mut edges = HashMap::new();
    let mut six_volume = 0.;
    let invalid = || BuildError::refused("The exact triangles do not form a closed, oriented surface.", Approximation::Triangles);
    for t in mesh.indices.chunks_exact(3) {
        let [a, b, c] =
            [t[0], t[1], t[2]].map(|i| sub(mesh.positions[i as usize].map(f64::from), origin));
        let normal = cross(sub(b, a), sub(c, a));
        if normal == [0.; 3] {
            return Err(invalid());
        }
        six_volume += dot(a, normal);
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (vertices[a as usize], vertices[b as usize]);
            let direction = if a < b { 1 } else { -1 };
            match edges.entry((a.min(b), a.max(b))) {
                Entry::Vacant(e) => {
                    e.insert(direction);
                }
                Entry::Occupied(mut e) if *e.get() == -direction => {
                    e.insert(0);
                }
                _ => return Err(invalid()),
            }
        }
    }
    if edges.values().any(|&v| v != 0) {
        return Err(invalid());
    }
    // A surface patch of area A displaced normally by a chord error d sweeps
    // approximately A*d. Budget that full layer over the entire exact boundary.
    let enclosed = six_volume / 6.;
    if !(enclosed > 0. && (enclosed - volume).abs() <= area * chord) {
        return Err(BuildError::refused(
            "The exact triangles disagree with the body's volume.", Approximation::Triangles,
        ));
    }
    Ok(())
}

/// Check the built B-rep against the radial sketch, independently of its triangulation.
/// Consume each expected cylinder separately, including an inner wall at a tiny radius.
pub(super) fn partial_turn(section: &crate::Outline, angle: f64, actual_volume: f64,
    actual_faces: usize, mut cylinders: Vec<f64>) -> Result<(), BuildError> {
    let (volume, faces, radii) = section.partial_turn(angle);
    if actual_faces < faces || !radii.iter().all(|r| {
        let Some(i) = cylinders.iter().position(|built| (built - r).abs() <= r * 1e-9) else { return false };
        cylinders.swap_remove(i);
        true
    }) {
        return Err(crate::approximation::unsupported("the partial revolve did not preserve every face of the section"));
    }
    if !(volume > 0. && (actual_volume - volume).abs() <= volume * 1e-9) {
        return Err(crate::approximation::unsupported("the partial revolve's volume disagrees with its section"));
    }
    Ok(())
}

/// Allow one square of side s per unit of selected edge. A right-angle round
/// changes (1-pi/4)*s², a bevel s²/2. Larger changes (including acute corners
/// that cannot be verified by this envelope) stay on the mesh path.
pub(super) fn finish_volume(before: f64, after: f64, size: f64, length: f64) -> Result<(), BuildError> {
    let delta = (after - before).abs();
    let slack = before.abs().max(after.abs()) * 1e-9;
    if !(delta > 0. && delta <= size * size * length + slack) {
        return Err(BuildError::refused("The finish changed more material than its edges allow, or changed none.", Approximation::Finish));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, MeshEngine, Solid};

    #[test]
    fn a_partial_turn_is_checked_against_the_drawn_section() {
        let section = crate::Outline::Rect { center: [5.000001, 200.], size: [9.999998, 400.] };
        let expected = std::f64::consts::PI * (100. - 4e-12) * 200.;
        let radii = vec![2e-6, 10.];
        assert!(partial_turn(&section, 180., expected, 6, radii.clone()).is_ok());
        assert!(partial_turn(&section, 180., expected, 5, radii.clone()).is_err());
        assert!(partial_turn(&section, 180., expected, 6, vec![10., 10.]).is_err());
        assert!(partial_turn(&section, 180., expected - 0.008, 6, radii).is_err());
    }

    #[test]
    fn a_finish_cannot_consume_or_add_more_volume_than_its_selected_length_allows() {
        for sign in [-1., 1.] {
            assert!(finish_volume(1000., 1000. + sign * 20., 1., 20.).is_ok());
            assert!(finish_volume(1000., 1000. + sign * 21., 1., 20.).is_err());
        }
        assert!(finish_volume(1000., 1000., 1., 20.).is_err());
    }

    #[test]
    fn a_missing_reversed_or_repeated_facet_cannot_pass_as_an_exact_body() {
        let mesh = MeshEngine::mesh_only()
            .build(&Solid::Box { size: [2.; 3] })
            .unwrap();
        assert!(surface(&mesh, 8., 24., 0.05).is_ok());
        assert!(surface(&mesh, 16., 24., 0.05).is_err());
        let mut damaged = (*mesh).clone();
        damaged.indices.swap(0, 1);
        assert!(surface(&damaged, 8., 24., 0.05).is_err());
        damaged.indices.drain(..3);
        assert!(surface(&damaged, 8., 24., 0.05).is_err());
        damaged.indices = mesh.indices.repeat(2);
        assert!(surface(&damaged, 8., 24., 0.05).is_err());
    }
}
