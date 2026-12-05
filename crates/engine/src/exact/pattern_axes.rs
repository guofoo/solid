//! Lines of revolution for picked faces. Keep these separate from cylindrical walls
//! used to support radial holes: a cone or torus has an axis but no constant bore radius.
use super::*;
use crate::P3;
use makepad_csg_brep::{kernel::Kernel, nurbs::b_spline_surface::BSplineSurface,
    surface::{cone::Cone, sphere::Sphere, surface::{Surface, SurfaceKind}, torus::Torus}};

pub(super) fn recognise(k: &Kernel, net: &BSplineSurface) -> Option<Surface> {
    Cone::is_nurb_surface_cone(k, net, 1.)
        .ok()
        .flatten()
        .map(Surface::from)
        .or_else(|| {
            Sphere::is_nurb_surface_sphere(k, net, 1.)
                .ok()
                .flatten()
                .map(Surface::from)
        })
        .or_else(|| {
            Torus::is_nurb_surface_torus(k, net, 1.)
                .ok()
                .flatten()
                .map(Surface::from)
        })
}

fn axis(k: &Kernel, mut surface: &Surface) -> Option<(P3, P3)> {
    while let SurfaceKind::OffsetSurface(offset) = surface.kind() { surface = offset.base_surface(); }
    let recognised;
    let kind = match surface.kind() {
        SurfaceKind::BSpline(_) | SurfaceKind::SurfOfRevolution(_) | SurfaceKind::SurfOfExtrusion(_) => {
            let net = match surface.kind_with_nurb(k).ok()? {
                SurfaceKind::BSpline(net) => net,
                SurfaceKind::SurfOfRevolution(r) => r.base(),
                SurfaceKind::SurfOfExtrusion(e) => e.base(),
                _ => return None,
            };
            recognised = recognise(k, net);
            recognised.as_ref().map_or(surface.kind(), Surface::kind)
        }
        kind => kind,
    };
    let frame = match kind {
        SurfaceKind::Cone(c) => c.rev().position(),
        SurfaceKind::Torus(t) => t.base().position(),
        SurfaceKind::SurfOfRevolution(r) => r.position(),
        _ => return None,
    };
    Some((frame.origin().to_array(), frame.z_axis().to_array()))
}

pub(super) fn read(worker: &makepad_csg_brep_model::engine::Engine, steps: &[graph::BrepStep],
    faces: &[graph::BrepEntity], cylinders: &std::collections::HashMap<u32, (P3, P3, f64)>, stop: &dyn Fn() -> bool)
    -> Result<HashMap<usize, (P3, P3)>, BuildError> {
    let wanted: Vec<_> = faces.iter().map(|f| f.normal.is_none() && f.kind != "sphere" && !cylinders.contains_key(&f.id)).collect();
    if !wanted.contains(&true) { return Ok(HashMap::new()); }
    Ok(worker.read_body_cancellable(steps.to_vec(), Some(stop), move |k, body| {
        let ordered = makepad_csg_brep::topology::brep::p1::faces(body, None)?;
        if ordered.len() != wanted.len() {
            return Err(makepad_csg_brep_model::BrepError::Kernel("Pattern axis face order changed".into()));
        }
        Ok(ordered.into_iter().zip(&wanted).enumerate().filter_map(|(i, (id, wanted))| {
            if !wanted { return None }
            makepad_csg_brep::limits::probe();
            Some((i, axis(k, body.face(id).ok()?.surface.as_ref()?)?))
        }).collect())
    })?)
}
