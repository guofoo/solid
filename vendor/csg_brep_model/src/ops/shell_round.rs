//! Closed-form integrals for complete periodic skins. The shell still runs
//! the same topology, normal-offset, volume-bound and crossing checks.
use super::{Body, BrepError, Kernel};
use makepad_csg_brep::{surface::surface::SurfaceKind, topology::brep::p1};
use std::f64::consts::PI;

struct Skin {
    pub kind: &'static str,
    pub area: f64,
    pub centre: [f64; 3],
    pub signed_volume: f64,
}

fn skins(k: &Kernel, body: &Body) -> Result<Option<Vec<Skin>>, BrepError> {
    let ids = p1::faces(body, None)?;
    if ids.is_empty() || ids.len() > 2 {
        return Ok(None);
    }
    let mut skins = Vec::new();
    for id in ids {
        let face = body.face(id)?;
        let Some(surface) = &face.surface else {
            return Ok(None);
        };
        let (kind, frame, vol, area, major) = match surface.kind() {
            SurfaceKind::Sphere(s) => (
                "sphere",
                s.base().position(),
                4. * PI * s.radius().powi(3) / 3.,
                4. * PI * s.radius().powi(2),
                0.,
            ),
            SurfaceKind::Torus(t) if t.major_radius() > t.minor_radius() => (
                "torus",
                t.base().position(),
                2. * PI * PI * t.major_radius() * t.minor_radius().powi(2),
                4. * PI * PI * t.major_radius() * t.minor_radius(),
                t.major_radius(),
            ),
            _ => return Ok(None),
        };
        let (p, du, dv) =
            surface.evaluate_1st_derivatives(k, face.uv_domain.mid(), false, false)?;
        let o = frame.origin();
        let delta = p - o;
        let n = if major > 0. {
            let axis = frame.z_axis();
            let radial = delta - axis * delta.dot(axis);
            if radial.length() == 0. {
                return Ok(None);
            }
            delta - radial * (major / radial.length())
        } else {
            delta
        };
        let dot = n.dot(du.cross(dv));
        if dot == 0. {
            return Ok(None);
        }
        let outward = (dot > 0.) == crate::tess::material_use(body, id)?.1;
        skins.push(Skin {
            kind,
            area,
            centre: [o.x, o.y, o.z],
            signed_volume: if outward { vol } else { -vol },
        });
    }
    // A trimmed patch has an edge shared with another face. Each complete
    // skin has only its own doubled periodic seams and degenerate pole edges.
    for edge in p1::edges(body, None)? {
        if crate::names::edge_faces(body, edge)?.len() != 1 {
            return Ok(None);
        }
    }
    Ok(Some(skins))
}

pub(super) fn volume(k: &Kernel, b: &mut Body) -> Result<f64, BrepError> {
    match skins(k, b)? {
        Some(faces) => Ok(faces.iter().map(|f| f.signed_volume).sum()),
        None => Ok(crate::query::volume_centre(k, b)?.0),
    }
}

pub(crate) fn display(
    k: &Kernel,
    body: &mut Body,
    original: &Body,
) -> Result<Option<crate::engine::DisplayProperties>, BrepError> {
    use makepad_csg_graph::BrepEntity;
    let Some(skins) = skins(k, body)? else {
        return Ok(None);
    };
    let ids = p1::faces(original, None)?;
    if ids.len() != skins.len() {
        return Ok(None);
    }
    let volume: f64 = skins.iter().map(|f| f.signed_volume).sum();
    if volume <= 0. {
        return Ok(None);
    }
    let centre = std::array::from_fn(|i| {
        skins
            .iter()
            .map(|f| f.centre[i] * f.signed_volume)
            .sum::<f64>()
            / volume
    });
    let faces = ids
        .into_iter()
        .zip(skins)
        .map(|(id, f)| BrepEntity {
            id: id.index(),
            kind: f.kind,
            size: f.area,
            at: f.centre,
            normal: None,
            convex: false,
            smooth: false,
            radius: None,
            names: vec![],
            faces: vec![],
            points: vec![],
        })
        .collect();
    Ok(Some(crate::engine::DisplayProperties {
        volume,
        centre,
        bounds: crate::query::bounds(k, body)?,
        edges: vec![],
        faces,
        cylinders: Default::default(),
        non_plane_flat_faces: Default::default(),
        non_plane_flat_trim_gaps: Default::default(),
        chamfer_unmeasured: 0,
        chamfer_weld: Default::default(),
    }))
}

#[cfg(test)]
mod tests {
    use crate::{guard, new_kernel, ops, stack_size, CancelToken};

    #[test]
    fn a_closed_cavity_with_the_wrong_radius_or_centre_fails_the_face_check() {
        std::thread::Builder::new()
            .stack_size(stack_size())
            .spawn(|| {
                guard::guarded(stack_size(), &CancelToken::new(), None, || {
                    let mut k = new_kernel();
                    let mut ball = ops::make_sphere(&mut k, 12.)?;
                    let mut good = ops::shell(&mut k, &ball, 3., &[])?;
                    assert!(ops::shell_check::verify(&k, &mut ball, &[], &mut good, 3.)?.is_none());
                    // Both candidates remain closed and inside the loose volume bound.
                    for thickness in [2.9, 3.1] {
                        assert!(ops::shell_check::verify(
                            &k,
                            &mut ball,
                            &[],
                            &mut good,
                            thickness
                        )?
                        .is_some());
                    }
                    let mut off = ops::make_sphere(&mut k, 9.)?;
                    ops::place(&mut k, &mut off, [0.02, 0., 0.], [0.; 3])?;
                    let copy = ops::copy_body(&mut k, &ball, 1)?;
                    let mut shifted = ops::boolean(&mut k, ops::BoolMode::Difference, copy, off)?;
                    assert!(
                        ops::shell_check::verify(&k, &mut ball, &[], &mut shifted, 3.)?.is_some()
                    );
                    Ok(())
                })
            })
            .unwrap()
            .join()
            .unwrap()
            .unwrap();
    }
}
