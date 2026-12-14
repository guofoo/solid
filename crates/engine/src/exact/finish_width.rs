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
/// What the facade's least distance holds to (N-117): strips whose widths are as short as the
/// narrowest's to within this are equally narrow, and an order that lasts names one (N-324).
const MEASURE: f64 = 1e-9;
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
    /// The place of the edge among the feature's picks, as the document holds them (N-332): the
    /// pick of this very edge; else the first pick whose run holds it, and how many edges along
    /// that run from the edge picked; else the first pick of whose curve it is a piece.
    /// `(MAX, MAX)` where no picks are held (every edge).
    order: (usize, usize),
    opposite: usize,
    width: f64,
    need: f64,
    wall: bool,
    height: bool,
    both: bool,
}

/// One of a finish's picks, in the order the document holds them: the edge picked (its index
/// among the body's edges) and the edges of the run it covers, each with how many edges along
/// the run it is from the edge picked.
struct Pick {
    edge: usize,
    run: Vec<(usize, usize)>,
}

/// The run of the pick at `picked`, outward from it: an edge is one further along than the
/// edge it touches at an end (as `chains` joins them).
fn along(edges: &[BrepEntity], picked: usize, run: &[u32]) -> Vec<(usize, usize)> {
    let ends = |i: usize| {
        let p = &edges[i].points;
        [p[0], p[p.len() - 1]]
    };
    let touch = |a: usize, b: usize| {
        ends(a).iter().any(|p| ends(b).iter().any(|q| dot(sub(*p, *q), sub(*p, *q)) < 1e-12))
    };
    let mut out = vec![(picked, 0)];
    if edges[picked].points.len() < 2 {
        return out;
    }
    let members: Vec<usize> = (0..edges.len())
        .filter(|&i| i != picked && run.contains(&edges[i].id) && edges[i].points.len() >= 2)
        .collect();
    let mut frontier = vec![picked];
    while !frontier.is_empty() {
        let steps = out[out.len() - 1].1 + 1;
        let next: Vec<usize> = members
            .iter()
            .copied()
            .filter(|&m| !out.iter().any(|o| o.0 == m) && frontier.iter().any(|&f| touch(f, m)))
            .collect();
        out.extend(next.iter().map(|&m| (m, steps)));
        frontier = next;
    }
    out
}

/// The strip a failure names (N-324). Of the strips as short as the narrowest to within the
/// measure, a picked edge before one the finish runs on to, then the order of the feature's
/// picks, then the order along a pick's run from the edge picked; then a wall before a face,
/// then the figures. What a strip's figures are is not changed.
fn named(strips: Vec<Strip>) -> Option<Strip> {
    let ratio = |s: &Strip| s.width / s.need;
    let least = strips.iter().map(ratio).min_by(f64::total_cmp)?;
    strips
        .into_iter()
        .filter(|s| s.width - s.need * least <= MEASURE)
        .min_by(|a, b| {
            b.beside_picked
                .cmp(&a.beside_picked)
                .then(a.order.cmp(&b.order))
                .then(b.wall.cmp(&a.wall))
                .then(ratio(a).total_cmp(&ratio(b)))
        })
}

fn strips(
    k: &Kernel,
    b: &mut Body,
    picked: &[usize],
    picks: Option<&[Pick]>,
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
                    let piece_of = |p: &Pick| trims.get(p.edge).and_then(Option::as_ref).is_some_and(|t| t.same_curve(root));
                    let beside_picked = picks.is_none_or(|picks| picks.iter().any(|p| p.edge == i || piece_of(p)));
                    // The strip's place among the picks (N-332): the pick whose own edge it is
                    // beside; failing that, the first pick whose run holds its edge, with the steps
                    // along the run; failing that, the first pick of whose curve its edge is a
                    // piece. A pick never gives its place to an edge another pick picked.
                    let order = picks
                        .and_then(|picks| {
                            picks.iter().position(|p| p.edge == i).map(|n| (n, 0))
                                .or_else(|| picks.iter().enumerate().find_map(|(n, p)| {
                                    p.run.iter().find(|r| r.0 == i).map(|r| (n, r.1))
                                }))
                                .or_else(|| picks.iter().position(piece_of).map(|n| (n, 0)))
                        })
                        .unwrap_or((usize::MAX, usize::MAX));
                    result.push(Strip {
                        face,
                        edge: i,
                        beside_picked,
                        order,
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
    picked_here: Option<&[(u32, Vec<u32>)]>,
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
    // The feature's picks in the document's order, each with its run (N-324).
    let picks: Option<Vec<Pick>> = picked_here.map(|picks| {
        picks
            .iter()
            .filter_map(|(id, run)| {
                let edge = edges.iter().position(|e| e.id == *id)?;
                Some(Pick { edge, run: along(&edges, edge, run) })
            })
            .collect()
    });
    let strips = worker.read_body_cancellable(steps, Some(stop), move |k, b| {
        strips(k, b, &selected, picks.as_deref(), size, round)
    })?;
    let Some(s) = named(strips) else {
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

    /// The plate of `cell` with two round bosses on its top, at x = -12 and x = 12, standing
    /// `steps` of wall above it. The two rims on the plate's top, by index among the body's edges.
    fn two_bosses(k: &mut Kernel, steps: [f64; 2]) -> Result<(Body, [usize; 2]), BrepError> {
        const AT: [f64; 2] = [-12., 12.];
        let mut body = ops::make_box(k, [50., 10., 50.])?;
        for (x, h) in AT.into_iter().zip(steps) {
            let mut tool = ops::make_cylinder(k, 4., h + 1.)?;
            ops::place(k, &mut tool, [x, 5. + (h - 1.) / 2., 0.], [0.; 3])?;
            body = ops::boolean(k, BoolMode::Union, body, tool)?;
        }
        let listed = query::edges(k, &mut body)?;
        let rim = |x: f64| {
            listed.iter().position(|e| (e.mid[1] - 5.).abs() < 1e-7 && ((e.mid[0] - x).hypot(e.mid[2]) - 4.).abs() < 1e-6)
        };
        match (rim(AT[0]), rim(AT[1])) {
            (Some(a), Some(b)) => Ok((body, [a, b])),
            _ => panic!("the rims are not found among {} edges", listed.len()),
        }
    }

    /// Which edge a failure names when two picked edges are equally narrow beside (N-324): the
    /// first pick's, whatever the order of the picks and whichever way the last bits of a
    /// figure fall; and where the widths truly differ, the narrower's, whatever the order.
    #[test]
    fn of_equally_narrow_strips_the_first_picks_is_named() {
        let worker = std::thread::Builder::new().stack_size(stack_size());
        let wrong = worker
            .spawn(|| {
                guarded(stack_size(), &CancelToken::new(), None, || {
                    let mut wrong = Vec::new();
                    // A 2 mm chamfer on two rims, each with 1 mm of wall beside it; the picks
                    // in each order; the second pick's width nudged 1e-12 either way.
                    let mut k = new_kernel();
                    let (mut b, rims) = two_bosses(&mut k, [1., 1.])?;
                    for order in [[0, 1], [1, 0]] {
                        let picks: Vec<Pick> =
                            order.iter().map(|&n| Pick { edge: rims[n], run: vec![(rims[n], 0)] }).collect();
                        let (first, second) = (rims[order[0]], rims[order[1]]);
                        for nudge in [1e-12, -1e-12] {
                            let mut found = strips(&k, &mut b, &rims, Some(&picks), 2., false)?;
                            let width = found.iter().find(|s| s.edge == first).map(|s| s.width);
                            let Some(width) = width else {
                                wrong.push(format!("picks {order:?}: no strip beside the first pick"));
                                continue;
                            };
                            for s in found.iter_mut().filter(|s| s.edge == second) {
                                s.width = width + nudge;
                            }
                            if found.iter().filter(|s| s.edge == second).count() == 0 {
                                wrong.push(format!("picks {order:?}: no strip beside the second pick"));
                            }
                            let named = named(found).map(|s| (s.edge, s.width));
                            if named.map(|n| n.0) != Some(first) {
                                wrong.push(format!(
                                    "picks {order:?}, second nudged {nudge:e}: named {named:?}, the first pick is edge {first}"
                                ));
                            }
                        }
                    }
                    // Widths that differ by 1e-6 mm, a thousand times the measure: the narrower
                    // boss's rim is named, in either order of the picks.
                    for (steps, narrower) in [([1., 1. + 1e-6], 0), ([1. + 1e-6, 1.], 1)] {
                        let mut k = new_kernel();
                        let (mut b, rims) = two_bosses(&mut k, steps)?;
                        for order in [[0, 1], [1, 0]] {
                            let picks: Vec<Pick> =
                                order.iter().map(|&n| Pick { edge: rims[n], run: vec![(rims[n], 0)] }).collect();
                            let found = strips(&k, &mut b, &rims, Some(&picks), 2., false)?;
                            let widths: Vec<_> = found.iter().map(|s| (s.edge, s.width)).collect();
                            let named = named(found).map(|s| s.edge);
                            if named != Some(rims[narrower]) {
                                wrong.push(format!(
                                    "steps {steps:?}, picks {order:?}: named {named:?}, the narrower is edge {} ({widths:?})",
                                    rims[narrower]
                                ));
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
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Clause (c) (review BD's second read): a box 80 x 15 x 50 with a slot cut through its edge
    /// at z = -25, so that edge stands in two pieces of one line, and three holes, 6 mm from the
    /// left piece, 5 mm from the right one and 5 mm from the edge at z = 25. The left piece and
    /// the back edge picked, each run only itself: the right piece is on no run and is no pick's
    /// own edge, and takes the place of the pick of whose curve it is a piece. Picked first, the
    /// left piece's place goes to the right piece, which beats the back edge; picked second, the
    /// back edge is named.
    #[test]
    fn a_piece_of_a_picked_curve_on_no_run_takes_that_picks_place() {
        let worker = std::thread::Builder::new().stack_size(stack_size());
        let wrong = worker
            .spawn(|| {
                guarded(stack_size(), &CancelToken::new(), None, || {
                    let mut wrong = Vec::new();
                    let mut k = new_kernel();
                    let stock = ops::make_box(&mut k, [80., 15., 50.])?;
                    let mut slot = ops::make_box(&mut k, [10., 20., 20.])?;
                    ops::place(&mut k, &mut slot, [0., 0., -25.], [0.; 3])?;
                    let mut b = ops::boolean(&mut k, BoolMode::Difference, stock, slot)?;
                    for (x, z) in [(-20., -15.), (20., -16.), (0., 16.)] {
                        let mut drill = ops::make_cylinder(&mut k, 4., 20.)?;
                        ops::place(&mut k, &mut drill, [x, 0., z], [0.; 3])?;
                        b = ops::boolean(&mut k, BoolMode::Difference, b, drill)?;
                    }
                    let edges = query::edges(&k, &mut b)?;
                    let at = |x: f64, z: f64| edges.iter().position(|e| len(sub(e.mid, [x, 7.5, z])) < 1e-7);
                    let (Some(left), Some(right), Some(back)) = (at(-22.5, -25.), at(22.5, -25.), at(0., 25.)) else {
                        panic!("the two pieces and the back edge are not found among {} edges", edges.len());
                    };
                    for later_first in [false, true] {
                        let alone = |edge| Pick { edge, run: vec![(edge, 0)] };
                        let mut picks = [alone(left), alone(back)];
                        if later_first {
                            picks.reverse();
                        }
                        let found = strips(&k, &mut b, &[left, back, right], Some(&picks), 7., false)?;
                        let place = usize::from(later_first);
                        for (edge, expect, gap) in [(left, place, 6.), (right, place, 5.), (back, 1 - place, 5.)] {
                            match found.iter().find(|s| s.edge == edge) {
                                Some(s) if s.beside_picked && (s.width - gap).abs() < MEASURE && s.order == (expect, 0) => {}
                                Some(s) => wrong.push(format!(
                                    "back first {later_first}: edge {edge} picked {} width {} order {:?}, not ({expect}, 0) at {gap}",
                                    s.beside_picked, s.width, s.order
                                )),
                                None => wrong.push(format!("back first {later_first}: no strip beside edge {edge}")),
                            }
                        }
                        let named = named(found).map(|s| s.edge);
                        let expect = if later_first { back } else { right };
                        if named != Some(expect) {
                            wrong.push(format!("back first {later_first}: named {named:?}, not edge {expect}"));
                        }
                    }
                    Ok(wrong)
                })
                .unwrap()
            })
            .unwrap()
            .join()
            .unwrap();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
