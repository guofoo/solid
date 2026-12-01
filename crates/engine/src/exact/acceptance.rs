//! Check the surface the caller actually receives, after conversion to f32.
use crate::{
    display::{cross, dot, sub},
    BuildError, Mesh,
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
    let invalid = || BuildError::new("The exact triangles do not form a closed, oriented surface.");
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
        return Err(BuildError::new(
            "The exact triangles disagree with the body's volume.",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, MeshEngine, Solid};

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
