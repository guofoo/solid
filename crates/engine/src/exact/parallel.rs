//! Extrude the union of parallel drill sections before cutting the stock.
//! Keep both ends of even a short exposed arc distinct throughout the Boolean.
use super::{
    names::Origins,
    recipe::{node, placed},
};
use crate::{hole_shape::parallel::ParallelProfile, BuildError};
use makepad_csg_brep::{
    geom::tol,
    math::Vec3,
    primitive::primitive_creation::p1::PrimitiveCreation,
    topology::{
        brep::{p1, p3},
        face,
    },
};
use makepad_csg_brep_model::{
    engine::{BodySource, Engine},
    names, ops,
    profile::{sketch_curves, Frame},
};
use makepad_csg_graph::{self as g, BrepOp as Op, Graph, Key, NodeId};
use std::sync::{Arc, Mutex};

fn source(
    graph: &mut Graph,
    worker: &Engine,
    parent: NodeId,
    purpose: &[u8],
    tolerance: f64,
    make: BodySource,
) -> Result<NodeId, BuildError> {
    let mut hash = makepad_core_util::sha256::Sha256::new();
    hash.update(b"Solid/precise-drill-surface/1");
    hash.update(purpose);
    hash.update(&graph.node(parent).key);
    hash.update(&tolerance.to_le_bytes());
    let key = hash.finish();
    let id = node(graph, Op::Place { at: [0.; 3], rotate: [0.; 3], scale: [1.; 3] }, &[])?;
    graph.nodes[id.0 as usize].key = key;
    worker.register_source(key, make);
    Ok(id)
}

fn stock_with_distinct_crossings(
    graph: &mut Graph,
    worker: &Engine,
    origins: &mut Origins,
    stock: NodeId,
    tolerance: f64,
    stop: &dyn Fn() -> bool,
) -> Result<NodeId, BuildError> {
    let steps = g::eval::brep_steps(graph, stock);
    let face_names = if origins.current_item.is_some() {
        worker.entities_cancellable(steps.clone(), Some(stop))?.1.into_iter().map(|f| f.names).collect()
    } else {
        Vec::new()
    };
    // read_body supplies an isolated copy in the original face order. Keep the
    // tolerances on fitted surfaces, trimming edges and vertices. Only analytic
    // planes need distinguish the two crossings through their interiors.
    let copy = worker.read_body_cancellable(steps, Some(stop), move |_, b| {
        b.set_tolerance(b.tolerance().min(tolerance));
        for f in p1::faces(b, None)? {
            let record = b.face(f)?;
            if record.tolerance > tolerance
                && record
                    .surface
                    .as_ref()
                    .is_some_and(|s| matches!(s.kind(), makepad_csg_brep::surface::surface::SurfaceKind::Plane(_)))
            {
                face::p3::set_tolerance(b, f, tolerance, false, false)?;
            }
        }
        Ok(std::mem::take(b))
    })?;
    let copy = Mutex::new(copy);
    let duplicate = source(
        graph,
        worker,
        stock,
        b"stock planes",
        tolerance,
        Arc::new(move |k| ops::copy_body(k, &copy.lock().unwrap(), 1)),
    )?;
    origins.source_names.insert(graph.node(duplicate).key, face_names);
    Ok(duplicate)
}

pub(super) fn cut(
    graph: &mut Graph,
    worker: &Engine,
    origins: &mut Origins,
    mut stock: NodeId,
    profile: ParallelProfile,
    sides: Vec<usize>,
    parts_count: usize,
    recess: Option<crate::HoleShape>,
    stop: &dyn Fn() -> bool,
) -> Result<NodeId, BuildError> {
    let single_merged_loop = profile.sketch.shapes.len() == 1;
    let ParallelProfile { sketch, center, rotation, height, shortest_edge, .. } = profile;
    // Where every nominal drill of a repeat merged into one single connected floor face,
    // record that merged floor for N-472 R(b) without changing how `parallel::cut` names it.
    if single_merged_loop {
        if let Some(hole_id) = origins.current_item {
            if let Some(paths) = origins.hole_instances.get(&hole_id).cloned() {
                if paths.len() == parts_count && paths.len() > 1 {
                    let mut repeats: Vec<u64> = paths
                        .iter()
                        .flatten()
                        .map(|&(r, _)| r)
                        .collect();
                    repeats.sort_unstable();
                    repeats.dedup();
                    let merged: Vec<u64> = repeats
                        .into_iter()
                        .filter(|&r| {
                            paths.iter().all(|p| p.iter().any(|&(id, _)| id == r))
                                && paths.iter().any(|p| p.contains(&(r, 0)))
                                && paths.iter().any(|p| p.iter().any(|&(id, slot)| id == r && slot > 0))
                        })
                        .collect();
                    let role = if recess.is_some() { "counterbore floor" } else { "floor" };
                    let mut base = crate::SurfaceName {
                        item: hole_id,
                        role: role.into(),
                        curve: None,
                        parents: merged
                            .iter()
                            .map(|&r| crate::SurfaceName {
                                item: r,
                                role: "instance 0".into(),
                                curve: None,
                                parents: vec![],
                            })
                            .collect(),
                    };
                    base.parents.sort();
                    for &r in &merged {
                        base.parents.retain(|p| !(p.item == r && p.is_original_instance()));
                        origins.merged_originals.insert((base.clone(), r));
                    }
                }
            }
        }
    }
    let op = Op::Extrude { sketch: sketch.clone(), plane: g::Plane::Xz, height, both: true };
    let authored = super::recipe::owned_node(graph, op.clone(), &[], origins.current_item)?;
    let mut prism = authored;
    // A native vertex's default neighbourhood can consume an entire exposed
    // arc. Leave room for two endpoint and two intersection neighbourhoods.
    if shortest_edge < 4. * tol::ZONE_TOL_3D {
        let tolerance = shortest_edge / 1024.;
        stock = stock_with_distinct_crossings(graph, worker, origins, stock, tolerance, stop)?;
        prism = source(
            graph,
            worker,
            authored,
            b"arc extrusion",
            tolerance,
            Arc::new(move |k| {
                let frame = Frame { origin: [0., -height / 2., 0.], u: [1., 0., 0.], v: [0., 0., -1.] };
                let curves = sketch_curves(k, &sketch, &frame)?.into_iter().flatten().collect();
                let mut body = p3::new_brep(k, tol::USE_DEFAULT, tol::USE_DEFAULT)?;
                body.set_tolerance(tolerance);
                let mut sweep = PrimitiveCreation::new(body.infinite_region(), 0, true);
                body.set_editing_enabled(true);
                sweep.create_linear_sweep(k, &mut body, curves, Vec3::new(0., 1., 0.), height, true)?;
                body.refresh_cached_topology();
                Ok(body)
            }),
        )?;
        let key: Key = graph.node(authored).key;
        if origins.current_item.is_some() {
            let names =
                worker.read_body_cancellable(g::eval::brep_steps(graph, prism), Some(stop), move |k, b| {
                    Ok(names::classify(k, b, key, &op)?.into_iter().map(|set| set.into_iter().collect()).collect())
                })?;
            origins.source_names.insert(graph.node(prism).key, names);
        }
    }
    let tool = placed(graph, prism, center, rotation, [1.; 3])?;
    if let Some(shape) = recess {
        for id in [authored, tool] {
            origins.recesses.insert(graph.node(id).key, shape);
        }
    }
    origins.drill_walls.insert(graph.node(authored).key, sides.clone());
    // A rigid placement also creates aliases for its generator's own roles.
    if prism == authored {
        origins.drill_walls.insert(graph.node(tool).key, sides);
    } else if let Some(names) = origins.source_names.get(&graph.node(prism).key).cloned() {
        origins.source_names.insert(graph.node(tool).key, names);
    }
    let result = node(graph, Op::Boolean { mode: g::BoolMode::Difference }, &[stock, tool])?;
    if prism == authored || origins.current_item.is_none() {
        return Ok(result);
    }
    inherit_faces(graph, worker, origins, result, [stock, tool], shortest_edge / 1024., stop)
}

/// A modeller may be able to draw the finished body even when the kernel's
/// separate tessellation for face names cannot resolve a short edge. A Boolean
/// difference has only faces inherited from its two operands. Name a surviving
/// plane or cylinder only when its supporting surface identifies one contributor.
fn inherit_faces(
    graph: &mut Graph,
    worker: &Engine,
    origins: &mut Origins,
    result: NodeId,
    operands: [NodeId; 2],
    tolerance: f64,
    stop: &dyn Fn() -> bool,
) -> Result<NodeId, BuildError> {
    use crate::display::{cross, dot, sub};
    let steps = g::eval::brep_steps(graph, result);
    let faces = worker.entities_cancellable(steps.clone(), Some(stop))?.1;
    if faces.iter().any(|f| !f.names.is_empty()) {
        return Ok(result);
    }
    let properties = worker.display_properties(steps.clone(), stop)?;
    let mut input = Vec::new();
    for id in operands {
        let steps = g::eval::brep_steps(graph, id);
        let names = worker.entities_cancellable(steps.clone(), Some(stop))?.1;
        let cylinders = worker.display_properties(steps, stop)?.cylinders;
        input.push((names, cylinders));
    }
    let mut names = Vec::with_capacity(faces.len());
    for f in faces {
        let mut found = Vec::new();
        for (i, (faces, cylinders)) in input.iter().enumerate() {
            for prior in faces {
                let same = if let (Some(normal), Some(prior_normal)) = (f.normal, prior.normal) {
                    let carried = if i == 0 { prior_normal } else { prior_normal.map(|x| -x) };
                    crate::hole_copies::on_seed_face(
                        crate::FacePick { point: prior.at, normal: carried },
                        crate::FacePick { point: f.at, normal },
                    )
                } else if let (Some(&(a, n, r)), Some(&(b, m, s))) =
                    (properties.cylinders.get(&f.id), cylinders.get(&prior.id))
                {
                    let tilt = cross(n, m);
                    let shift = cross(sub(a, b), n);
                    (r - s).abs() <= tolerance
                        && dot(tilt, tilt) <= (64. * f64::EPSILON).powi(2)
                        && dot(shift, shift) <= tolerance.powi(2)
                } else {
                    false
                };
                if same {
                    found.push(prior);
                }
            }
        }
        names.push(match found.as_slice() {
            [only] => only.names.clone(),
            _ => Vec::new(),
        });
    }
    let body = Mutex::new(worker.read_body_cancellable(steps, Some(stop), |_, b| Ok(std::mem::take(b)))?);
    let out = source(
        graph,
        worker,
        result,
        b"face names",
        tolerance,
        Arc::new(move |k| ops::copy_body(k, &body.lock().unwrap(), 1)),
    )?;
    origins.source_names.insert(graph.node(out).key, names);
    Ok(out)
}

/// Equal parallel frusta have congruent disks at every level. In an overlap
/// the nearest axis owns the material. Build just those exposed surfaces and
/// stitch them, since a union may merge the two cones onto one supporting axis.
pub(super) fn cone_tools(
    graph: &mut Graph,
    worker: &Engine,
    origins: &mut Origins,
    parts: &[crate::hole_shape::RoundCutter],
    nodes: &[NodeId],
    nominal: impl Fn(usize) -> usize,
    shape: crate::HoleShape,
    stop: &dyn Fn() -> bool,
) -> Result<Vec<NodeId>, BuildError> {
    use crate::display::{dot, sub};
    if !matches!(shape, crate::HoleShape::Countersink { .. }) {
        return Ok(nodes.to_vec());
    }
    let mut heads = nodes.to_vec();
    let mut neighbours = vec![Vec::new(); parts.len()];
    for (i, a) in parts.iter().enumerate() {
        crate::mesh_engine::check_cancelled(stop)?;
        for (j, b) in parts.iter().enumerate().skip(i + 1) {
            if a.top != b.top || a.bottom != b.bottom || a.height != b.height || a.normal != b.normal {
                continue;
            }
            let delta = sub(b.center, a.center);
            let d = dot(delta, delta).sqrt();
            if d == 0. || d >= 2. * a.top || dot(delta, a.normal) != 0. {
                continue;
            }
            neighbours[i].push((j, d));
            neighbours[j].push((i, d));
            let midpoint = std::array::from_fn::<_, 3, _>(|k| a.center[k] + delta[k] / 2.);
            let axis = delta.map(|v| v / d);
            let reach = a.height + 2. * a.top + d;
            let block = node(graph, Op::Box { size: [2. * reach; 3] }, &[])?;
            let rotation = crate::hole_shape::RoundCutter { normal: axis, ..a.clone() }.rotation();
            for (index, side) in [(i, -1.), (j, 1.)] {
                let center = std::array::from_fn(|k| midpoint[k] + side * reach * axis[k]);
                let half = placed(graph, block, center, rotation, [1.; 3])?;
                heads[index] =
                    node(graph, Op::Boolean { mode: g::BoolMode::Intersection }, &[heads[index], half])?;
            }
        }
    }
    let mut seen = vec![false; heads.len()];
    let mut tools = Vec::new();
    for i in 0..heads.len() {
        if seen[i] {
            continue;
        }
        let mut group = Vec::new();
        let mut pending = vec![i];
        let mut least = f64::INFINITY;
        while let Some(j) = pending.pop() {
            if std::mem::replace(&mut seen[j], true) {
                continue;
            }
            group.push(j);
            for &(other, d) in &neighbours[j] {
                least = least.min(d);
                pending.push(other);
            }
        }
        if group.len() == 1 {
            tools.push(heads[i]);
            continue;
        }
        let ids: Vec<_> = group.iter().map(|&j| heads[j]).collect();
        let tolerance = (least / 1024.).min(tol::ZONE_TOL_3D);
        let (id, donor) = sew_heads(graph, worker, &ids, parts[i].normal, tolerance, stop)?;
        if origins.current_item.is_some() {
            let axes: Vec<_> = group.iter().map(|&j| (nominal(j), parts[j].center)).collect();
            let n = parts[i].normal;
            let names =
                worker.read_body_cancellable(g::eval::brep_steps(graph, id), Some(stop), move |_, body| {
                    p1::faces(body, None)?
                        .into_iter()
                        .map(|f| {
                            let mut names = Vec::new();
                            if let Some(makepad_csg_brep::surface::surface::SurfaceKind::Cone(c)) =
                                body.face(f)?.surface.as_ref().map(|s| s.kind())
                            {
                                let at = c.rev().position().origin().to_array();
                                let mut hits = axes.iter().filter(|(_, p)| {
                                    let offset = crate::display::cross(sub(at, *p), n);
                                    dot(offset, offset) <= tolerance * tolerance
                                });
                                if let Some(&(index, _)) = hits.next().filter(|_| hits.next().is_none()) {
                                    names.push(g::edges::FaceName {
                                        origin: donor,
                                        role: g::edges::Role::Side(index as u32),
                                    });
                                }
                            }
                            Ok(names)
                        })
                        .collect::<Result<Vec<_>, makepad_csg_brep_model::BrepError>>()
                })?;
            origins.source_names.insert(graph.node(id).key, names);
            origins.recesses.insert(donor, shape);
        }
        tools.push(id);
    }
    Ok(tools)
}

fn sew_heads(
    graph: &mut Graph,
    worker: &Engine,
    heads: &[NodeId],
    axis: crate::P3,
    tolerance: f64,
    stop: &dyn Fn() -> bool,
) -> Result<(NodeId, Key), BuildError> {
    use makepad_csg_brep::topology::brep::{p2, p5, p7};
    let mut parts = Vec::new();
    let mut template = heads[0];
    for (i, &id) in heads.iter().enumerate() {
        if i > 0 {
            template = node(graph, Op::Boolean { mode: g::BoolMode::Union }, &[template, id])?;
        }
        parts.push(Mutex::new(worker.read_body_cancellable(
            g::eval::brep_steps(graph, id),
            Some(stop),
            move |_, b| Ok(std::mem::take(b)),
        )?));
    }
    let id = source(
        graph,
        worker,
        template,
        b"sewn heads",
        tolerance,
        Arc::new(move |k| {
            let mut out = p3::new_brep(k, tol::USE_DEFAULT, tol::USE_DEFAULT)?;
            out.set_tolerance(tolerance);
            let mut state = p2::ArenaNotifyState::new(&out);
            let mut env = state.env(None);
            for (i, part) in parts.iter().enumerate() {
                let mut b = ops::copy_body(k, &part.lock().unwrap(), i as u64 + 1)?;
                b.set_tolerance(tolerance);
                let faces = p1::faces(&b, None)?;
                let mut exterior = Vec::new();
                for f in faces {
                    let (_, normal) = makepad_csg_brep_model::tess::face_kind(k, &mut b, f)?;
                    if normal.is_none_or(|n| crate::display::dot(n, axis).abs() > 0.5) {
                        exterior.push(f);
                    }
                }
                let (copied, ok) = p7::copy_faces(
                    k,
                    &mut b,
                    &exterior,
                    &mut out,
                    false,
                    &|f| p3::topology_ref(i as u64 + 1, makepad_csg_brep::error::EntityRef::Face(f)),
                    &mut env,
                )?;
                if !ok || copied.len() != exterior.len() {
                    return Err(makepad_csg_brep_model::BrepError::Kernel(
                        "could not copy the exposed seats".into(),
                    ));
                }
            }
            p5::stitch_and_orient(
                k,
                &mut out,
                &p5::StitchAndOrientOptions { stitch_tolerance: tolerance, ..Default::default() },
            )?;
            out.refresh_cached_topology();
            ops::check_solid(&out, "sewn seats")?;
            Ok(out)
        }),
    )?;
    Ok((id, graph.node(template).key))
}
