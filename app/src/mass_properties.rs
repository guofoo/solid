//! The properties panel keeps its existing size and volume prefix.
use crate::show_number;
use solid_engine::{Mesh, P3};
use solid_viewport::math::{apply, M34};

#[derive(Clone, Copy)]
pub(super) struct BodyMeasures {
    size: P3,
    volume: f64,
    area: f64,
    centre: P3,
}

impl BodyMeasures {
    pub(super) fn from_mesh(mesh: &Mesh) -> Self {
        Self {
            size: std::array::from_fn(|i| f64::from(mesh.max[i]) - f64::from(mesh.min[i])),
            volume: mesh.volume,
            area: mesh.area,
            centre: mesh.centre,
        }
    }

    pub(super) fn size_and_volume(self, exact: Option<f64>) -> String {
        let [x, y, z] = self.size.map(show_number);
        match exact {
            Some(volume) => format!("{x} x {y} x {z} mm, volume {} mm3", show_number(volume)),
            None => format!(
                "{x} x {y} x {z} mm, about {} mm3",
                show_number(self.volume.round())
            ),
        }
    }

    pub(super) fn with_area_and_centre(self, prefix: String, world: &M34) -> String {
        let area = show_number(self.area.round());
        let [x, y, z] = apply(world, self.centre).map(show_number);
        format!("{prefix}, area {area} mm2, centre ({x}, {y}, {z})")
    }
}

#[cfg(test)]
mod tests {
    use crate::*;
    use solid_engine::Engine;

    fn build(state: &mut State, id: ItemId) {
        let mesh = MeshEngine::new().build(&state.doc.solid_of(id).unwrap());
        assert_eq!(state.accept_body(id, mesh), None);
    }

    #[test]
    fn a_translated_box_keeps_the_primitive_volume_prefix_and_adds_world_mass_properties() {
        let mut state = State::default();
        let id = state.doc.add(ShapeKind::Box);
        state.doc.set_position(id, [12.25, 3., -5.125]);
        let measure = |s: &State| s.measure(s.doc.item(id).unwrap());
        assert_eq!(measure(&state), "40 x 20 x 30 mm, volume 24000 mm3");
        build(&mut state, id);
        let expected =
            "40 x 20 x 30 mm, volume 24000 mm3, area 5200 mm2, centre (12.25, 3, -5.125)";
        assert_eq!(measure(&state), expected);
        state.toggle_section();
        assert_eq!(measure(&state), expected);
    }

    #[test]
    fn rotating_a_built_body_applies_its_placement_to_the_local_centre_and_keeps_the_approximate_prefix(
    ) {
        let mut state = State::default();
        let a = state.doc.add(ShapeKind::Box);
        let b = state.doc.add(ShapeKind::Box);
        for id in [a, b] {
            state.doc.set_position(id, [10., 10., 30.]);
        }
        let root = state.doc.combine(CombineMode::Intersect, &[a, b]).unwrap();
        build(&mut state, root);
        state.doc.set_position(root, [12., -3., 5.]);
        state.doc.set_rotation(root, [0., 0., 90.]);
        assert_eq!(
            state.measure(state.doc.item(root).unwrap()),
            "40 x 20 x 30 mm, about 24000 mm3, area 5200 mm2, centre (2, 7, 35)"
        );
    }

    #[test]
    fn selecting_a_nested_primitive_builds_its_area_and_uses_its_ancestors_current_placement() {
        let mut state = State::default();
        let a = state.doc.add(ShapeKind::Box);
        let b = state.doc.add(ShapeKind::Box);
        state.doc.set_position(a, [12., 10., -5.]);
        let root = state.doc.combine(CombineMode::Union, &[a, b]).unwrap();
        let measure = |s: &State| s.measure(s.doc.item(a).unwrap());
        assert!(state.nested_job().unwrap().bodies.is_empty());
        state.selection.push(a);
        let job = state
            .nested_job()
            .expect("the selected input needs a mesh for its area");
        assert_eq!(job.bodies.len(), 1);
        assert_eq!(job.bodies[0].0, a);
        assert_eq!(
            state.accept_measure(a, MeshEngine::new().build(&job.bodies[0].1)),
            None
        );
        state.doc.set_position(root, [10., 20., 30.]);
        state.doc.set_rotation(root, [0., 0., 90.]);
        assert!(state.nested_job().is_none());
        assert_eq!(
            measure(&state),
            "40 x 20 x 30 mm, volume 24000 mm3, area 5200 mm2, centre (0, 32, 25)"
        );
    }
}
