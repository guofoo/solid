//! Measure a strip between opposite trims of the same face. A strip has a
//! common perpendicular: parallel lines on a plane, or coaxial circular trims
//! on a plane, cylinder or cone. Incident tangent ends have no strip between them.
use super::names::Origins;
use crate::display::{cross, dot, sub, unit};
use crate::{BuildError, P3, finish_refusal::Width};
use makepad_csg_brep::{
    kernel::Kernel,
    math::Point3,
    surface::surface::{SurfaceKind, p4::NoObject},
    topology::{FaceId, brep, edge},
};
use makepad_csg_brep_model::{Body, BrepError, engine::Engine, query, tess};
use makepad_csg_graph::{BrepEntity, BrepStep};

const TOL: f64 = 1e-8;
/// How far the closed-form section may be from the facade's least distance for both
/// to describe one strip: well over the facade's 1e-9, well under a figure's 1e-6.
const SAME_WIDTH: f64 = 1e-7;
fn len(p: P3) -> f64 {
    dot(p, p).sqrt()
}
fn scale(p: P3, x: f64) -> P3 {
    p.map(|v| v * x)
}

mod sections;
use sections::Trim;

// Invert the actual section endpoint onto each exact incident surface. The
// surface parameter need not share the parameterization of a split edge.
fn normal_at(k: &Kernel, b: &Body, face: FaceId, at: P3) -> Option<P3> {
    let face_data = b.face(face).ok()?;
    let surface = face_data.surface.as_ref()?;
    let uv = surface
        .drop_point::<NoObject>(
            k,
            Point3::new(at[0], at[1], at[2]),
            &face_data.uv_domain,
            &Default::default(),
        )
        .ok()?;
    if !uv.success
        || len(sub(
            surface.evaluate_point(k, uv.result_uv).ok()?.to_array(),
            at,
        )) > 1e-7
    {
        return None;
    }
    unit(
        tess::oriented_normal(k, b, face, uv.result_uv)
            .ok()?
            .to_array(),
    )
}

fn setback(
    k: &Kernel,
    b: &Body,
    face: FaceId,
    other: FaceId,
    at: P3,
    run: P3,
    convex: bool,
    size: f64,
    round: bool,
) -> Option<f64> {
    let n = normal_at(k, b, face, at)?;
    let adjacent = normal_at(k, b, other, at)?;
    let sign = if convex { -1. } else { 1. };
    if dot(run, n).abs() > TOL * len(run).max(1.) || sign * dot(run, adjacent) <= TOL {
        return None;
    }
    let cos = dot(n, adjacent).clamp(-1., 1.);
    let need = if round {
        size * ((1. - cos) / (1. + cos)).sqrt()
    } else {
        size
    };
    need.is_finite().then_some(need)
}

struct Strip {
    face: usize,
    /// The edge the strip is beside: its index among the body's edges.
    edge: usize,
    /// Whether the edge the strip is beside was picked (or is a piece of a picked curve).
    beside_picked: bool,
    opposite: usize,
    width: f64,
    need: f64,
    wall: bool,
    height: bool,
    both: bool,
}

fn strips(
    k: &Kernel,
    b: &mut Body,
    picked: &[usize],
    here: Option<&[usize]>,
    size: f64,
    round: bool,
) -> Result<Vec<Strip>, BrepError> {
    let edges = query::edges(k, b)?;
    let faces = brep::p1::faces(b, None)?;
    let trims: Vec<_> = edges.iter().map(|e| Trim::read(k, b, e)).collect();
    let borders: Vec<_> = edges
        .iter()
        .map(|e| edge::faces(b, e.id, None))
        .collect::<Result<_, _>>()?;
    let mut result = Vec::new();
    for &i in picked {
        let Some(root) = trims.get(i).and_then(Option::as_ref) else {
            continue;
        };
        let [a, z] = borders[i].as_slice() else {
            continue;
        };
        for (face, adjacent) in [(a, z), (z, a)] {
            let flat = tess::face_kind(k, b, *face)?.1.is_some();
            let Some(surface) = b.face(*face)?.surface.as_ref() else {
                continue;
            };
            if !flat
                && !matches!(
                    surface.kind(),
                    SurfaceKind::Cone(_) | SurfaceKind::SurfOfExtrusion(_)
                )
            {
                continue;
            }
            for (j, other) in trims.iter().enumerate() {
                if i == j || !borders[j].contains(face) {
                    continue;
                }
                let Some(other) = other.as_ref() else {
                    continue;
                };
                for section in root.sections(other) {
                    let run = sub(section.end, section.start);
                    // The section is a straight common normal of the two trims across
                    // this face. It says where the strip is and which way it runs; its
                    // length is checked against the facade's measure below.
                    let length = len(run);
                    if length <= TOL {
                        continue;
                    }
                    let Some(mut need) = setback(
                        k,
                        b,
                        *face,
                        *adjacent,
                        section.start,
                        run,
                        edges[i].convex,
                        size,
                        round,
                    ) else {
                        continue;
                    };
                    let mut both = false;
                    if let Some(opposite_face) = borders[j]
                        .iter()
                        .find(|f| *f != face)
                        .filter(|_| picked.contains(&j))
                    {
                        if let Some(other) = setback(
                            k,
                            b,
                            *face,
                            *opposite_face,
                            section.end,
                            scale(run, -1.),
                            edges[j].convex,
                            size,
                            round,
                        ) {
                            need += other;
                            both = true;
                        }
                    }
                    if length + TOL >= need {
                        continue;
                    }
                    if !section.on_face(k, b, *face) {
                        continue;
                    }
                    // One measure of a face's width (N-117): the facade's least distance
                    // between the two exact curves. Where the section is not that least
                    // distance, the strip is narrowest somewhere this engine cannot square
                    // to the edge (a tapering end), and no figure is given.
                    let Some(width) = query::least_distance(k, b, edges[i].id, edges[j].id)?
                    else {
                        continue;
                    };
                    if (width - length).abs() > SAME_WIDTH || width + TOL >= need {
                        continue;
                    }
                    let Some(face) = faces.iter().position(|f| f == face) else {
                        continue;
                    };
                    let height =
                        matches!(root, Trim::Ring(r) if (dot(r.axis,run).abs()-width).abs() < TOL);
                    // Beside the picked edge, or a piece of its curve; else beside an edge
                    // the finish reached by running on (smalls2 B).
                    let beside_picked = here.is_none_or(|here| here.iter().any(|&p| p == i
                        || trims.get(p).and_then(Option::as_ref).is_some_and(|t| t.same_curve(root))));
                    result.push(Strip {
                        face,
                        edge: i,
                        beside_picked,
                        opposite: j,
                        width,
                        need,
                        wall: !flat || height,
                        height,
                        both,
                    });
                    break;
                }
            }
        }
    }
    Ok(result)
}

pub(super) fn shortage(
    worker: &Engine,
    steps: Vec<BrepStep>,
    stop: &dyn Fn() -> bool,
    picked: &[u32],
    picked_here: Option<&[u32]>,
    origins: &Origins,
    size: f64,
    round: bool,
) -> Result<Option<Width>, BuildError> {
    let (edges, faces) = worker.entities_cancellable(steps.clone(), Some(stop))?;
    let selected: Vec<_> = edges
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.smooth && (picked.is_empty() || picked.contains(&e.id)))
        .map(|(i, _)| i)
        .collect();
    let here: Option<Vec<usize>> = picked_here.map(|ids| edges.iter().enumerate()
        .filter(|(_, e)| ids.contains(&e.id)).map(|(i, _)| i).collect());
    let strips = worker.read_body_cancellable(steps, Some(stop), move |k, b| {
        strips(k, b, &selected, here.as_deref(), size, round)
    })?;
    let Some(s) = strips.into_iter().min_by(|a, b| {
        (a.width / a.need)
            .total_cmp(&(b.width / b.need))
            .then(b.wall.cmp(&a.wall))
    }) else {
        return Ok(None);
    };
    let names = origins.face_origins(&faces);
    let face = &faces[s.face];
    let owners =
        |f: &BrepEntity| -> Vec<u64> { names[&f.id].iter().map(|n| n.faces[0].item).collect() };
    let ids = owners(face);
    // A flush union shares its wall with the web. The cap that stops the strip
    // identifies which of those generators actually supplied the boss.
    let owner = if ids.len() == 1 {
        ids.first().copied()
    } else {
        let mut common = edges[s.opposite]
            .faces
            .iter()
            .filter(|&&f| f != face.id)
            .flat_map(|f| names[f].iter().map(|n| n.faces[0].item))
            .filter(|id| ids.contains(id));
        let id = common.next();
        id.filter(|first| common.all(|v| v == *first))
    };
    let kind = if s.wall { "wall" } else { "face" };
    let label = owner
        .and_then(|id| origins.tags.iter().find(|t| t.item == id))
        .map(|t| format!(" of {}", t.label))
        .unwrap_or_default();
    // "This edge" is said only of an edge that was picked; one the finish reaches by running on
    // round the tangent chain is said as such (smalls2 B: a fillet picked on the link's near
    // edge failed "beside this edge" of the far one). Either is named by its lasting name, for
    // the model to word from the body the finish is made on, as the Edges panel words a pick.
    let lasting = origins.lasting_faces(&faces, &names);
    let beside = &edges[s.edge];
    let edge = match beside.faces.as_slice() {
        &[a, b] if a != b && beside.points.len() >= 2 => {
            let (first, last) = (beside.points[0], beside.points[beside.points.len() - 1]);
            let closed = dot(sub(first, last), sub(first, last)) < 1e-18;
            super::names::EdgeOrigins::new(&edges, &lasting, &names)
                .edge([a, b], &beside.points, closed).map(|(name, _, _)| name)
        }
        _ => None,
    };
    Ok(Some(Width {
        face: format!("The {kind}{label}"),
        edge,
        picked: s.beside_picked,
        both: s.both,
        width: s.width,
        need: s.need,
        direction: if s.height { "high" } else { "wide" },
    }))
}

#[cfg(test)]
mod tests {
    //! One measure of a face's width (N-117). For each shape at the root of a finish
    //! (ruling A's seven) and each step, the engine's figure is the facade's
    //! `query::face_width_beside` of the same picked edges to 1e-9 mm, and both are
    //! the drawing's figure to 1e-9 mm. Real bodies, built by the facade.
    use super::*;
    use makepad_csg_brep_model::ops::{self, BoolMode};
    use makepad_csg_brep_model::{CancelToken, guarded, new_kernel, stack_size};

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Root {
        Open,
        Closed,
        Rounded,
        Chamfered,
        Cone,
        Square,
        Pocket,
    }
    use Root::*;
    const ROOTS: [Root; 7] = [Open, Closed, Rounded, Chamfered, Cone, Square, Pocket];
    const STEPS: [f64; 4] = [0.5, 1., 2., 3.];
    const BOSS: f64 = 8.;
    const RIM: f64 = 1.5;
    const SLOPE: f64 = -0.125;

    /// The plate is 10 thick with its top at y = 5; the boss stands `step` of straight
    /// wall above it (a pocket goes `step` below it). The picked root and the drawing's
    /// narrowest width beside it.
    fn cell(k: &mut Kernel, root: Root, step: f64) -> Result<(Body, Vec<usize>, f64), BrepError> {
        let h = if matches!(root, Rounded | Chamfered) { step + RIM } else { step };
        let plate = match root {
            Closed => ops::make_cylinder(k, BOSS + 1., 10.)?,
            Square => ops::make_box(k, [2. * BOSS, 10., 50.])?,
            // A web as wide as the boss, ending at its axis: the junction is an open arc
            // whose ends are tangent to the web's sides, as on the lever.
            Open => {
                let mut web = ops::make_box(k, [50., 10., 2. * BOSS])?;
                ops::place(k, &mut web, [25., 0., 0.], [0.; 3])?;
                web
            }
            _ => ops::make_box(k, [50., 10., 50.])?,
        };
        // One millimetre of overlap keeps the tool's cap off the plate's face.
        let (tall, centre) = match root {
            Open => (10. + 2. * h, 0.),
            Pocket => (h + 1., 5. + (1. - h) / 2.),
            _ => (h + 1., 5. + (h - 1.) / 2.),
        };
        let mut tool = match root {
            Square => ops::make_box(k, [2. * BOSS, tall, 2. * BOSS])?,
            Cone => ops::make_cone(k, BOSS - SLOPE, BOSS + SLOPE * h, tall)?,
            _ => ops::make_cylinder(k, BOSS, tall)?,
        };
        if matches!(root, Rounded | Chamfered) {
            let rim: Vec<_> = query::edges(k, &mut tool)?
                .into_iter()
                .filter(|e| (e.mid[1] - tall / 2.).abs() < 1e-7)
                .map(|e| e.id)
                .collect();
            if root == Rounded {
                ops::fillet(k, &mut tool, &rim, RIM)?;
            } else {
                ops::chamfer(k, &mut tool, &rim, RIM)?;
            }
        }
        ops::place(k, &mut tool, [0., centre, 0.], [0.; 3])?;
        let mode = if root == Pocket { BoolMode::Difference } else { BoolMode::Union };
        let mut body = ops::boolean(k, mode, plate, tool)?;
        let y = if root == Pocket { 5. - h } else { 5. };
        let picked = query::edges(k, &mut body)?
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                (e.mid[1] - y).abs() < 1e-7
                    && if root == Square {
                        (e.mid[2] - BOSS).abs() < 1e-7
                    } else {
                        (e.mid[0].hypot(e.mid[2]) - BOSS).abs() < 1e-6 && (root != Open || e.mid[0] > 0.)
                    }
            })
            .map(|(i, _)| i)
            .collect();
        let width = match root {
            Closed => step.min(1.),
            Cone => step * 1_f64.hypot(SLOPE),
            _ => step,
        };
        Ok((body, picked, width))
    }

    #[test]
    fn the_engines_figure_is_the_facades_for_every_shape_of_root() {
        let worker = std::thread::Builder::new().stack_size(stack_size());
        let wrong = worker
            .spawn(|| {
                guarded(stack_size(), &CancelToken::new(), None, || {
                    let mut wrong = Vec::new();
                    for root in ROOTS {
                        for step in STEPS {
                            let name = format!("{root:?} step {step}");
                            let mut k = new_kernel();
                            let (mut b, picked, width) = cell(&mut k, root, step)?;
                            if picked.is_empty() {
                                wrong.push(format!("{name}: no root edge"));
                                continue;
                            }
                            let listed = query::edges(&k, &mut b)?;
                            let ids: Vec<_> = picked.iter().map(|&i| listed[i].id).collect();
                            let facade = query::face_width_beside(&k, &b, &ids)?;
                            // A chamfer twice the width: every narrower strip is short.
                            let engine = strips(&k, &mut b, &picked, None, 2. * width, false)?
                                .into_iter()
                                .min_by(|a, c| (a.width / a.need).total_cmp(&(c.width / c.need)))
                                .map(|s| s.width);
                            match (engine, facade) {
                                (Some(e), Some(f)) if (e - f).abs() <= 1e-9 && (e - width).abs() <= 1e-9 => {}
                                other => wrong.push(format!("{name}: (engine, facade) {other:?}, drawing {width}")),
                            }
                        }
                    }
                    Ok(wrong)
                })
                .unwrap()
            })
            .unwrap()
            .join()
            .unwrap();
        assert!(wrong.is_empty(), "{} of {} cells:\n{}", wrong.len(), ROOTS.len() * STEPS.len(), wrong.join("\n"));
    }
}
