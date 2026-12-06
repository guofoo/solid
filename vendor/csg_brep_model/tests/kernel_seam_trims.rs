//! step2: an edge lying a hair off a periodic surface's parametric seam gets the trims of a seam.
//!
//! A STEP file Solid wrote was refused by Solid's own reader: the boss's cylinder is closed by a
//! seam edge 8.7e-10 mm off the cylinder's parametric seam, the drop that builds an edge use's
//! UV trim found the seam's second side only within its point-solve tolerance (a hundredth of
//! the edge tolerance, 1e-11 mm for an imported edge), gave both uses of the seam the same
//! trim, and the face's loop folded over itself in the tessellation ("128 of 255 boundary edges
//! did not survive triangulation"). With `uv_trim_seam_within_zone_tol` an edge within the zone
//! tolerance of the seam is given both sides and the binormal picks each use's side, as the
//! drop's own two-curve answer is.
//!
//! The same situation made here without a file: a modelled solid's curved face has its surface
//! turned about its axis so that its parametric seam lies a distance `d` from the seam edge
//! (the surface as a set of points is unchanged), and every UV trim is deleted so that the
//! kernel rebuilds each from the 3D edge, as for an imported body. The table: the closed
//! surfaces with a straight seam (cylinder, cone) x `d` (0 to 1e-6 mm, under the zone tolerance of 1e-5).
//! Each cell: the body tessellates and its volume and area are the closed forms within 1e-6
//! relative.
use makepad_csg_brep::curve::{curve::{Curve, CurveKind}, line::Line};
use makepad_csg_brep::geom::axis2_placement::Axis2Placement;
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep::math::Vec3;
use makepad_csg_brep::surface::surface::SurfaceKind;
use makepad_csg_brep::topology::{brep::p1 as brep, edge, edgeuse::p1 as eu};
use makepad_csg_brep_model::ops::{self, Body, BoolMode};
use makepad_csg_brep_model::{guard, new_kernel, query, stack_size, tess, BrepError, CancelToken};
use std::f64::consts::PI;

fn run(f: impl FnOnce() -> Result<(), BrepError> + Send + 'static) {
    let worker = std::thread::Builder::new().stack_size(stack_size());
    worker.spawn(move || guard::guarded(stack_size(), &CancelToken::new(), None, f).unwrap()).unwrap().join().unwrap();
}

const SHAPES: [&str; 2] = ["cylinder", "cone"];
/// How far the parametric seam is turned from the seam edge, in mm at the surface.
const OFF: [f64; 6] = [0., 1e-11, 1e-10, 1e-9, 1e-7, 1e-6];

/// The body, the radius its seam turns on, and its closed-form volume and area.
fn shape(k: &mut Kernel, name: &str) -> Result<(Body, f64, f64, f64), BrepError> {
    Ok(match name {
        "cylinder" => (ops::make_cylinder(k, 10., 20.)?, 10., PI * 100. * 20., 2. * PI * 100. + 2. * PI * 10. * 20.),
        "cone" => {
            // a frustum of radii 10 and 5, height 20: slant sqrt(25 + 400)
            let slant = (25f64 + 400.).sqrt();
            (ops::make_cone(k, 10., 5., 20.)?, 10., PI * 20. / 3. * (100. + 50. + 25.), PI * (100. + 25.) + PI * 15. * slant)
        }
        _ => unreachable!(),
    })
}

/// Turns the surface of every curved face about the body's axis (Y through the origin) by
/// `angle`, gives every edge the tolerance the STEP reader gives it (1e-9 mm), and deletes
/// every UV trim, so that each is built again from its 3D edge, as for an imported body.
fn turn_seams(k: &Kernel, b: &mut Body, angle: f64) -> Result<(), BrepError> {
    let (c, s) = (angle.cos(), angle.sin());
    let mut axis = Axis2Placement::default();
    axis.set_canonical(Vec3::new(0., 0., 0.), Vec3::new(c, 0., -s), Vec3::new(0., 1., 0.))?;
    for f in brep::faces(b, None)? {
        let surface = b.face_mut(f)?.surface.as_mut().ok_or_else(|| BrepError::Kernel("a face without a surface".into()))?;
        if !matches!(surface.kind(), SurfaceKind::Plane(_)) {
            surface.transform(k, &axis, None)?;
        }
    }
    for e in brep::edges(b, None)? {
        // A modelled straight edge is a curve on the surface, whose UV line the trim copies; a
        // STEP edge is a plain line, which the trim drops onto the surface.
        let line = match b.edge(e)?.curve.as_ref() {
            Some(c) if matches!(c.kind(), CurveKind::CrvOnSurf(_)) => {
                let ivl = b.edge(e)?.interval;
                let (p, q) = (c.evaluate_point(k, ivl.min())?, c.evaluate_point(k, ivl.max())?);
                let m = c.evaluate_point(k, ivl.evaluate(0.5))?;
                let straight = m.distance((p + q) * 0.5) < 1e-9;
                (p.distance(q) > 1e-3 && straight).then(|| Curve::from(Line::from_points(p, q, 3)))
            }
            _ => None,
        };
        if let Some(line) = line {
            let edge = b.edge_mut(e)?;
            edge.interval = line.natural_interval();
            edge.curve = Some(line);
        }
        // the importer's working tolerance: the drop's point solve then works to 1e-11 mm
        edge::set_tolerance(b, e, 1e-9, false, false)?;
        for u in edge::edgeuses(b, e, None, None)? {
            if eu::uv_trim_curve(b, u)?.0.is_some() {
                eu::delete_uv_trim_curve(b, u)?;
            }
        }
    }
    Ok(())
}

fn cell(name: &str, off: f64) -> Result<(), String> {
    let mut k = new_kernel();
    let (mut b, radius, volume, area) = shape(&mut k, name).map_err(|e| format!("not built: {e}"))?;
    turn_seams(&k, &mut b, off / radius).map_err(|e| format!("not turned: {e}"))?;
    tess::tessellate(&k, &mut b, &tess::TessOptions::default()).map_err(|e| format!("not tessellated: {e}"))?;
    let (v, a) = query::volume_area(&k, &mut b, 1e-9).map_err(|e| format!("not measured: {e}"))?;
    if (v - volume).abs() > 1e-6 * volume || (a - area).abs() > 1e-6 * area {
        return Err(format!("{v:.6} mm3 {a:.6} mm2 against {volume:.6} mm3 {area:.6} mm2"));
    }
    Ok(())
}

#[test]
fn an_edge_a_hair_off_the_parametric_seam_is_a_seam_and_its_face_tessellates() {
    run(|| {
        let mut failed = Vec::new();
        for name in SHAPES {
            for off in OFF {
                let result = cell(name, off);
                println!("{name} | {off:e} mm | {}", result.as_ref().map_or_else(|e| e.as_str(), |_| "tessellated, volume and area as closed forms"));
                if let Err(e) = result {
                    failed.push(format!("{name}, seam {off:e} mm off: {e}"));
                }
            }
        }
        assert!(failed.is_empty(), "{} of {} cells failed:\n{}", failed.len(), SHAPES.len() * OFF.len(), failed.join("\n"));
        Ok(())
    });
}

/// An edge its face uses once, along the seam. The face: a sector of a cylinder or a cone,
/// spanning a part of a turn from the seam (the modelled surface's seam is at +X), on one side
/// of it or the other (the cutters mirrored), so that its straight edge at +X lies on the low
/// seam or the high one; the seam is then turned `d` from that edge, either way, and every trim
/// built again from its 3D edge, as for an imported body. Rule A: the edge takes, of the drop's
/// place and the seam a period over, the one in the face's own domain (a boolean narrows the
/// face's domain to the sector's span). The binormal's choice ties on a face of half a turn.
const SPANS: [(&str, f64); 4] = [("a half turn", 0.5), ("a third", 1. / 3.), ("a quarter", 0.25), ("three quarters", 0.75)];
const SIDES: [f64; 2] = [1., -1.];
const ONCE_OFF: [f64; 7] = [0., 1e-11, -1e-11, 1e-9, -1e-9, 1e-7, -1e-7];

/// The sector of `name` spanning `span` of a turn from +X towards +Z (`side` 1) or -Z (-1).
fn sector(k: &mut Kernel, name: &str, span: f64, side: f64) -> Result<(Body, f64), BrepError> {
    let (body, radius, _, _) = shape(k, name)?;
    let e = |a: f64| [a.cos(), 0., side * a.sin()];
    // a cube of 100 whose face lies on the plane through the axis at angle `a`, beyond it
    let half_space = |k: &mut Kernel, a: f64| -> Result<Body, BrepError> {
        let mut cube = ops::make_box(k, [100.; 3])?;
        let n = e(a + 0.5 * PI);
        ops::place_frame(k, &mut cube, n.map(|c| 50. * c), e(a), [0., 1., 0.])?;
        Ok(cube)
    };
    let theta = span * 2. * PI;
    let mut b = body;
    if span <= 0.5 {
        for a in [PI, theta] {
            let cut = half_space(k, a)?;
            b = ops::boolean(k, BoolMode::Difference, b, cut)?;
        }
    } else {
        // three quarters: the quadrant from 3/4 of a turn to the seam taken away
        let mut cube = ops::make_box(k, [100.; 3])?;
        let (x, z) = (e(0.), e(1.5 * PI));
        ops::place_frame(k, &mut cube, [50. * (x[0] + z[0]), 0., 50. * (x[2] + z[2])], [1., 0., 0.], [0., 1., 0.])?;
        b = ops::boolean(k, BoolMode::Difference, b, cube)?;
    }
    Ok((b, radius))
}

/// Every edge of the preview used by exactly two triangles, the vertices welded.
fn open_edges(mesh: &tess::TessMesh) -> usize {
    let mut m = mesh.mesh.clone();
    m.weld_vertices(1e-7);
    let mut count = std::collections::HashMap::<(u32, u32), i32>::new();
    for t in &m.triangles {
        for i in 0..3 {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            *count.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    count.values().filter(|c| **c != 2).count()
}

fn once_cell(name: &str, span: f64, side: f64, off: f64) -> Result<(), String> {
    let mut k = new_kernel();
    let (mut b, radius) = sector(&mut k, name, span, side).map_err(|e| format!("not built: {e}"))?;
    let (volume, _) = query::volume_area(&k, &mut b, 1e-9).map_err(|e| format!("not measured as modelled: {e}"))?;
    let (_, _, full, _) = shape(&mut k, name).map_err(|e| format!("{e}"))?;
    if (volume - span * full).abs() > 1e-6 * volume {
        return Err(format!("the sector as modelled measures {volume:.6} mm3, not {:.6}", span * full));
    }
    turn_seams(&k, &mut b, off / radius).map_err(|e| format!("not turned: {e}"))?;
    let mesh = tess::tessellate(&k, &mut b, &tess::TessOptions::default()).map_err(|e| format!("not tessellated: {e}"))?;
    let open = open_edges(&mesh);
    let (v, _) = query::volume_area(&k, &mut b, 1e-9).map_err(|e| format!("not measured: {e}"))?;
    if open > 0 {
        return Err(format!("the preview has {open} open edges"));
    }
    if (v - volume).abs() > 1e-6 * volume {
        return Err(format!("{v:.6} mm3 against {volume:.6} mm3 as modelled"));
    }
    Ok(())
}

#[test]
fn an_edge_its_face_uses_once_along_the_seam_takes_the_side_its_face_is_on() {
    run(|| {
        let mut failed = Vec::new();
        let mut cells = 0;
        for name in SHAPES {
            for (span_name, span) in SPANS {
                for side in SIDES {
                    for off in ONCE_OFF {
                        cells += 1;
                        let result = once_cell(name, span, side, off);
                        println!("{name} | {span_name} | side {side} | {off:e} mm | {}", result.as_ref().map_or_else(|e| e.as_str(), |_| "tessellated, closed, volume as modelled"));
                        if let Err(e) = result {
                            failed.push(format!("{name}, {span_name}, side {side}, seam {off:e} mm off: {e}"));
                        }
                    }
                }
            }
        }
        assert!(failed.is_empty(), "{} of {cells} cells failed:\n{}", failed.len(), failed.join("\n"));
        Ok(())
    });
}
