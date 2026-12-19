//! Verify that the completed cut did not leave a new planar floor at its stop.
use super::Sweep;
use crate::{
    display::{dot, sub},
    footprint::subtract,
    sketch::footprint::Footprint,
    BuildError, Mesh, P3,
};

pub(super) struct EndCap {
    origin: P3,
    axes: [P3; 3],
    tool: Footprint,
    depth: f64,
}

impl EndCap {
    pub(super) fn new(sweep: &Sweep<'_>) -> Self {
        let (u, v, _) = sweep.frame.axes();
        Self {
            origin: sweep.frame.position,
            axes: [u, v, sweep.direction()],
            tool: Footprint::new(sweep.profile),
            depth: sweep.signed_height.abs(),
        }
    }

    fn floors(&self, mesh: &Mesh, stop: &dyn Fn() -> bool) -> Result<Vec<(usize, [P3; 3])>, BuildError> {
        let coplanar: Vec<_> = mesh
            .face_info
            .iter()
            .map(|f| {
                f.normal.is_some_and(|n| dot(n, self.axes[2]) < -1. + 1e-12)
                    && (dot(sub(f.middle, self.origin), self.axes[2]) - self.depth).abs() <= 1e-8
            })
            .collect();
        let mut floors = Vec::new();
        if coplanar.contains(&true) {
            for (tri, &id) in mesh.indices.chunks_exact(3).zip(&mesh.face_of) {
                crate::mesh_engine::check_cancelled(stop)?;
                if !coplanar[id as usize] {
                    continue;
                }
                let poly = [tri[0], tri[1], tri[2]]
                    .map(|i| self.axes.map(|axis| dot(sub(mesh.source_positions[i as usize], self.origin), axis)));
                if poly.iter().all(|p| (p[2] - self.depth).abs() <= 1e-8) {
                    floors.push((id as usize, poly));
                }
            }
        }
        Ok(floors)
    }

    pub(super) fn check(&self, stock: &Mesh, result: &Mesh, stop: &dyn Fn() -> bool) -> Result<(), BuildError> {
        let mut original = None;
        for (id, tri) in self.floors(result, stop)? {
            if self.tool.range(&tri, [0.; 2], |_| 0.).is_none() {
                continue;
            }
            if original.is_none() {
                original = Some(self.floors(stock, stop)?);
            }
            let mut new_floor = vec![tri.to_vec()];
            // When one outline's exit coincides with another's next entry, the
            // untouched, already exposed face of the second wall is legitimate.
            for (_, old) in original.as_ref().unwrap() {
                crate::mesh_engine::check_cancelled(stop)?;
                new_floor = subtract(new_floor, old, 1e-8, |_| true);
                if new_floor.is_empty() {
                    break;
                }
            }
            if new_floor.iter().any(|p| self.tool.range(p, [0.; 2], |_| 0.).is_some()) {
                let name =
                    result.face_description(id).map(str::to_owned).unwrap_or_else(|| format!("face {}", id + 1));
                return Err(BuildError::new(format!(
                    "Up to Next would leave a floor at {name}. Choose Blind or Up to Face."
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BoolMode, Engine, MeshEngine, Outline, Plane, Profile, Solid};
    #[test]
    fn the_exact_cut_cannot_leave_a_floor_inside_the_tool_at_its_proposed_stop() {
        let profile = Profile { outlines: vec![Outline::Circle { center: [0.; 2], radius: 2. }] };
        let stock = Solid::Box { size: [20.; 3] };
        let tool = Solid::Extrude { plane: Plane::Xy, profile: profile.clone(), height: 5., both: false };
        let input = MeshEngine::new().build(&stock).unwrap();
        let result = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(stock), tools: vec![tool] };
        let mesh = MeshEngine::new().build(&result).unwrap();
        assert!(mesh.exact);
        let mut cap = EndCap {
            origin: [0.; 3],
            axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
            tool: Footprint::new(&profile),
            depth: 5.,
        };
        assert!(cap.check(&input, &mesh, &|| false).unwrap_err().message.contains("would leave a floor"));
        cap.origin[0] = 6.;
        assert!(cap.check(&input, &mesh, &|| false).is_ok());
    }
}

#[cfg(test)]
#[test]
fn a_through_nick_in_a_sphere_fails_the_result_check_even_without_a_floor_at_the_stop() {
    use crate::mesh_engine::LAST_ALLOWANCE;
    use crate::{BoolMode, ExtrusionLimit, MeshEngine, Outline, Plane, Profile, Segment, Solid};
    let at = |solid, position| Solid::Placed { solid: Box::new(solid), position, rotation: [0.; 3] };
    let plate = at(Solid::Box { size: [100., 100., 2.] }, [0., 0., 1.]);
    let angle = 13_f64.to_radians();
    let sphere = at(
        Solid::Revolve {
            profile: Profile {
                outlines: vec![Outline::Path {
                    start: [0., -10.],
                    segments: vec![Segment::Arc { through: [10., 0.], to: [0., 10.] }],
                }],
            },
            plane: Plane::Xy,
            angle: 360.,
        },
        [14.99 * angle.cos(), 14.99 * angle.sin(), 18.],
    );
    let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(plate), tools: vec![sphere] };
    let tool = |height| {
        at(
            Solid::Extrude {
                plane: Plane::Xy,
                both: false,
                height,
                profile: Profile { outlines: vec![Outline::Circle { center: [0.; 2], radius: 5. }] },
            },
            [0., 0., -3.],
        )
    };
    let mut engine = MeshEngine::new();
    let input = engine.build_within(&stock, LAST_ALLOWANCE).unwrap();
    // Deliberately supply the verified Boolean from the wrong depth. The entire
    // nick is on the far sphere: there is no new planar floor to give it away.
    let wrong = engine
        .build_within(
            &Solid::Boolean { mode: BoolMode::Difference, a: Box::new(stock.clone()), tools: vec![tool(39.)] },
            LAST_ALLOWANCE,
        )
        .unwrap();
    assert!(input.exact && wrong.exact);
    let nick = input.volume - 50. * std::f64::consts::PI - wrong.volume;
    assert!((nick - 0.0018133).abs() < 0.00001, "{nick}");
    let reason = super::resolve(
        Box::new(stock),
        tool(1.),
        BoolMode::Difference,
        &ExtrusionLimit::Next,
        &input,
        &|| false,
        |_| Ok(Some(wrong.clone())),
    )
    .unwrap_err();
    assert!(reason.message.contains("beyond the first wall"), "{reason}");
}
