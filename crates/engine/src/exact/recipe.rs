use crate::mesh_engine::check_cancelled;
use crate::approximation::unsupported as explain;
use crate::{BoolMode, BuildError, Plane3, Solid, P3};
use makepad_csg_graph::{self as g, BrepOp as Op, Graph, NodeId};

pub(super) const CHORD: f64 = 0.05;

// Below one display chord the boundary cannot independently verify thin features.
pub(super) fn supported_length(x: f64) -> bool {
    (CHORD..=1e5).contains(&x)
}

pub(super) fn node(graph: &mut Graph, op: Op, inputs: &[NodeId]) -> Result<NodeId, BuildError> {
    crate::mesh_engine::push(
        graph,
        g::Op::Brep {
            op,
            inputs: inputs.to_vec(),
        },
    )
}

pub(super) fn owned_node(graph: &mut Graph, op: Op, inputs: &[NodeId], item: Option<u64>) -> Result<NodeId, BuildError> {
    let id = node(graph, op, inputs)?;
    if let Some(item) = item.filter(|_| inputs.is_empty()) {
        let key = &mut graph.nodes[id.0 as usize].key;
        key[8] ^= 0x80;
        for (octet, salt) in key.iter_mut().zip(item.to_le_bytes()) { *octet ^= salt; }
    }
    Ok(id)
}

/// A scale of +-1 on each axis that is a half turn (two axes negated) as that turn, about the
/// axis it keeps: the kernel measures and writes to STEP the faces it builds through any scale
/// wrong, even one that is a turn (by-hand session 8's bracket on the Right plane; review K).
/// None for the identity, a mirror or any other scale.
fn scale_as_turn(scale: P3) -> Option<P3> {
    match scale {
        [1., -1., -1.] => Some([180., 0., 0.]),
        [-1., 1., -1.] => Some([0., 180., 0.]),
        [-1., -1., 1.] => Some([0., 0., 180.]),
        _ => None,
    }
}

/// The one place a body is placed for the kernel: moved by `at`, turned by `rotate` (degrees
/// about x, y, z) and scaled first by `scale`. A scale that is a half turn is given to the
/// kernel as that turn, so that no caller can pass one; a mirror reaches it only through the
/// Mirror feature's own operation. Any other scale is refused: none is made today.
pub(super) fn placed(
    graph: &mut Graph,
    source: NodeId,
    at: P3,
    rotate: P3,
    scale: P3,
) -> Result<NodeId, BuildError> {
    if scale != [1.; 3] {
        let Some(turn) = scale_as_turn(scale) else {
            return Err(explain(format!("a placement scaled by {scale:?}, which the exact kernel does not measure true")));
        };
        let turned = placed(graph, source, [0.; 3], turn, [1.; 3])?;
        return placed(graph, turned, at, rotate, [1.; 3]);
    }
    if at == [0.; 3] && rotate == [0.; 3] {
        return Ok(source);
    }
    node(
        graph,
        Op::Place {
            at: at.map(|x| x + 0.),
            rotate: rotate.map(|x| x + 0.),
            scale,
        },
        &[source],
    )
}

// Subtract the combined cutters in one pass over the stock. A balanced tree
// keeps each intermediate union short for a large group of disjoint holes.
fn cut_tools(graph: &mut Graph, stock: NodeId, tools: &[NodeId]) -> Result<NodeId, BuildError> {
    if tools.is_empty() { return Ok(stock); }
    let group = unite(graph, tools)?;
    node(graph, Op::Boolean {mode: g::BoolMode::Difference}, &[stock, group])
}

// Disjoint parallel cutters of equal length are one extrusion of circles.
// Non-coplanar, intersecting and differently directed drills keep their own tools.
fn parallel_drills(graph: &mut Graph, drills: &[crate::hole_shape::RoundCutter], radius: f64) -> Result<Option<(NodeId, NodeId)>, BuildError> {
    if drills.len() < 2 { return Ok(None); }
    let (origin, normal, height) = (drills[0].center, drills[0].normal, drills[0].height);
    let rotation = align_y(normal);
    let matrix = crate::placement_matrix([0.;3], rotation);
    let u = matrix.map(|row| row[0]);
    let v = matrix.map(|row| -row[2]);
    let mut circles = Vec::new();
    for (i, part) in drills.iter().enumerate() {
        let (point, n, h) = (part.center, part.normal, part.height);
        let delta = crate::display::sub(point, origin);
        if n != normal || h != height || crate::display::dot(delta, n).abs() > crate::hole_copies::plane_tolerance(origin, point, n) ||
            drills[..i].iter().any(|previous| {
                let d = crate::display::sub(previous.center, point);
                crate::display::dot(d, d) <= (2.*radius + CHORD).powi(2)
            }) { return Ok(None); }
        let center = [crate::display::dot(delta,u), crate::display::dot(delta,v)];
        circles.push(crate::Outline::Circle {center,radius}.shape()?);
    }
    let cluster = node(graph, Op::Extrude {sketch:g::Sketch::new(circles), plane:g::Plane::Xz, height, both:true}, &[])?;
    Ok(Some((placed(graph, cluster, origin, rotation, [1.;3])?, cluster)))
}

/// The union of `tools` as a balanced tree.
fn unite(graph: &mut Graph, tools: &[NodeId]) -> Result<NodeId, BuildError> {
    match tools {
        [] => return Err(unsupported()),
        [only] => return Ok(*only),
        _ => {}
    }
    let (a, b) = tools.split_at(tools.len() / 2);
    let a = unite(graph, a)?;
    let b = unite(graph, b)?;
    node(graph, Op::Boolean {mode: g::BoolMode::Union}, &[a, b])
}

/// Outlines of one sketch that lie apart, each its own prism (a plate of vent holes).
const SEPARATE_OUTLINE_LIMIT: usize = 256;

fn unsupported() -> BuildError {
    BuildError::new("This recipe requires the mesh backend.")
}

pub(super) fn lower(
    graph: &mut Graph,
    worker: &makepad_csg_brep_model::engine::Engine,
    solid: &Solid,
    stop: &dyn Fn() -> bool,
    depth: usize,
    origins: &mut super::names::Origins,
) -> Result<NodeId, BuildError> {
    check_cancelled(stop)?;
    // Bound our own traversal on callers' stacks. The original history limit
    // and its deep-graph path still apply to a recipe beyond this fast path.
    if depth > super::MAX_DEPTH {
        return Err(explain(format!("more than {} modelling steps", super::MAX_DEPTH)));
    }
    let resolved = match solid {
        Solid::Extrude { profile, .. } | Solid::DraftedExtrude { profile, .. }
        | Solid::Revolve { profile, .. } | Solid::RevolveAbout { profile, .. } => profile.resolved_at(CHORD),
        Solid::Loft { sections } => sections.iter().all(|s| s.profile.resolved_at(CHORD)),
        _ => true,
    };
    if !resolved { return Err(explain("a sketch detail is smaller than the exact surface tolerance")); }
    // Geometry-identical generators in different items need distinct provenance
    // keys before any operation hashes its inputs or caches their face lineage.
    let drill_stock_query = origins.drill_stock_query;
    let owner = origins.current_item;
    let node = |graph: &mut Graph, op, inputs: &[NodeId]| owned_node(graph, op, inputs, owner);
    let mut child = |g: &mut Graph, s: &Solid| lower(g, worker, s, stop, depth + 1, origins);
    let valid = supported_length;
    match *solid {
        Solid::Embedded(ref source) => lower(graph, worker, &Solid::Imported(source.body().map_err(BuildError::new)?.clone()), stop, depth, origins),
        Solid::Imported(ref source) => {
            // The read-only graph supports Place. An inputless identity Place names a
            // registered exact source in our kernel facade.
            let identity = Op::Place { at: [0.; 3], rotate: [0.; 3], scale: [1.; 3] };
            let id = node(graph, identity, &[])?;
            graph.nodes[id.0 as usize].key = source.register(worker, owner);
            if let Some(owner) = owner { origins.imported.insert(owner); }
            Ok(id)
        }
        Solid::Tagged { solid: ref inner, ref tag } => {
            match unplaced(inner) {
                Solid::Loft { .. } => { origins.lofts.insert(tag.item); }
                Solid::Hole {..} | Solid::Holes {..} => {
                    origins.holes.insert(tag.item);
                    if !tag.hole_instances.is_empty() {
                        origins.hole_instances.insert(tag.item, tag.hole_instances.clone());
                    }
                }
                Solid::DraftedExtrude {..} => {origins.drafts.insert(tag.item);}
                _ => {}
            }
            let first = graph.len();
            let outer = origins.current_item.replace(tag.item);
            let result = lower(graph, worker, inner, stop, depth, origins);
            origins.current_item = outer;
            let result = result?;
            origins.claim(graph, first, tag);
            Ok(result)
        }
        Solid::Box { size } if size.into_iter().all(valid) => node(graph, Op::Box { size }, &[]),
        Solid::Cylinder {
            radius,
            top_radius,
            height,
        } if valid(radius) && valid(height) && valid(top_radius) => node(
            graph,
            Op::Cylinder {
                radius,
                top_radius,
                height,
            },
            &[],
        ),
        Solid::Placed {
            ref solid,
            position,
            rotation,
        } if position.iter().chain(&rotation).all(|x| x.is_finite()) => {
            let source = child(graph, solid)?;
            placed(graph, source, position, rotation, [1.; 3])
        }
        Solid::Boolean {
            mode,
            ref a,
            ref tools,
        } => {
            if tools.len() > crate::EXACT_GROUP_LIMIT {
                return Err(explain(format!("more than {} tools", crate::EXACT_GROUP_LIMIT)));
            }
            for input in std::iter::once(a.as_ref()).chain(tools) {
                let primitive = match unplaced(input) {
                    Solid::Sphere { .. } => "a ball",
                    Solid::Torus { .. } => "a torus",
                    Solid::Cylinder { top_radius: 0., .. } => "a pointed cone",
                    _ => continue,
                };
                return Err(explain(format!("{primitive} inside a combination is built from triangles")));
            }
            let mode = match mode {
                BoolMode::Union => g::BoolMode::Union,
                BoolMode::Difference => g::BoolMode::Difference,
                BoolMode::Intersection => g::BoolMode::Intersection,
            };
            let mut base = lower(graph, worker, a, stop, depth + 1, origins)?;
            let mut steps = vec![base];
            for tool in tools {
                // Difference and union distribute over a union of tool copies.
                // Intersection with their union must keep that union intact.
                let copies = if origins.separate_copies && mode != g::BoolMode::Intersection {
                    feature_copies(graph, worker, tool, stop, depth + 1, origins)?
                } else { None };
                for b in match copies {
                    Some(copies) => copies,
                    None => vec![lower(graph, worker, tool, stop, depth + 1, origins)?],
                } {
                    base = node(graph, Op::Boolean { mode }, &[base, b])?;
                }
                steps.push(base);
            }
            origins.combination_steps = steps;
            Ok(base)
        }
        Solid::Extrude {
            ref profile,
            plane,
            height,
            both,
        } if valid(height.abs()) => {
            // An extrusion downward (a negative height) is built upward and turned over: a half
            // turn about the plane's u axis, the profile mirrored in v so that it lands where it
            // was drawn. It was built mirrored through the plane, and the kernel integrates a
            // round face it has mirrored wrong (a circle of radius 10 extruded -10 held
            // 3,141.5905 mm3 for 3,141.5927, `tests/turned_extrusions.rs`).
            let turned = height < 0.;
            let mirrored;
            let profile = if turned {
                mirrored = profile.mirrored_in_v();
                &mirrored
            } else {
                profile
            };
            let op = |sketch| Op::Extrude {
                sketch,
                plane: plane.kernel(),
                height: height.abs(),
                both,
            };
            let source = if let Some((plate, hole)) = profile.edge_hole() {
                let a = node(graph, op(g::Sketch::new(vec![plate.shape()?])), &[])?;
                let b = node(graph, op(g::Sketch::new(vec![hole.shape()?])), &[])?;
                let outer = usize::from(&profile.outlines[0] != plate);
                origins.contours.insert(a.0 as usize,outer);
                origins.contours.insert(b.0 as usize,1-outer);
                node(
                    graph,
                    Op::Boolean {
                        mode: g::BoolMode::Difference,
                    },
                    &[a, b],
                )?
            } else {
                let simple = profile.simple_outlines(stop)?;
                if simple.outlines.len() == 1 {
                    node(graph, op(profile.sketch_cancellable(stop)?), &[])?
                } else {
                    if simple.outlines.len() > SEPARATE_OUTLINE_LIMIT {
                        return Err(explain(format!("more than {SEPARATE_OUTLINE_LIMIT} outlines in the sketch")));
                    }
                    if simple.outlines.len() != profile.outlines.len() {
                        return Err(explain("an outline crosses itself"));
                    }
                    let order = simple.separate_contours(stop)?.ok_or_else(|| explain("the sketch outlines touch or cross"))?;
                    let apart = order.len() > 1 && order.iter().all(|&(depth, _)| depth == 0);
                    if !apart && simple.outlines.len() > 1 + crate::EXACT_GROUP_LIMIT {
                        return Err(explain(format!("more than {} tools in the sketch", crate::EXACT_GROUP_LIMIT)));
                    }
                    if apart {
                        // Outlines side by side (a grid of holes): each prism is named as in
                        // a chain of unions, and a balanced tree joins them, so no union
                        // checks a body of more than half the prisms but the last.
                        let mut prisms = Vec::with_capacity(order.len());
                        for &(_, i) in &order {
                            let outline = crate::Profile { outlines: vec![simple.outlines[i].clone()] };
                            let prism = node(graph, op(outline.sketch_cancellable(stop)?), &[])?;
                            origins.contours.insert(prism.0 as usize, i);
                            prisms.push(prism);
                        }
                        unite(graph, &prisms)?
                    } else if order.first() == Some(&(0, 0)) && rectangle_bounds(&simple.outlines[0]).is_some() && order[1..].iter().all(|&(depth, i)|
                        depth == 1 && matches!(simple.outlines[i], crate::Outline::Circle { .. })) {
                        let id = node(graph, op(profile.sketch_cancellable(stop)?), &[])?;
                        origins.whole_profiles.insert(id.0 as usize);
                        id
                    } else {
                        let mut body = None;
                        for (depth, i) in order {
                            let outline = crate::Profile {
                                outlines: vec![simple.outlines[i].clone()],
                            };
                            let prism = node(graph, op(outline.sketch_cancellable(stop)?), &[])?;
                            origins.contours.insert(prism.0 as usize,i);
                            let mode = if depth % 2 == 0 {
                                g::BoolMode::Union
                            } else {
                                g::BoolMode::Difference
                            };
                            body = Some(match body {
                                Some(base) => node(graph, Op::Boolean { mode }, &[base, prism])?,
                                None => prism,
                            });
                        }
                        body.ok_or_else(unsupported)?
                    }
                }
            };
            // A half turn about u, as a turn: the kernel takes a scale of -1 as a mirror. The
            // plane's own frame (the Right plane's is a half turn about y) is turned by `placed`.
            let (u, _, _) = crate::plane_axes(plane);
            let turn = if turned { u.map(|c| if c != 0. { 180. } else { 0. }) } else { [0.; 3] };
            placed(graph, source, [0.; 3], turn, plane.kernel_frame_scale())
        }
        Solid::DraftedExtrude {
            ref profile,
            plane,
            height,
            both,
            draft,
        } if valid(height.abs()) => {
            let [crate::Outline::Circle { center, radius }] = profile.outlines.as_slice() else {
                return Err(explain("this draft needs a circular sketch for an exact build"));
            };
            let sketch = profile.sketch_cancellable(stop)?;
            crate::draft::validate(&sketch, height, draft, stop)?;
            let top_radius = radius - height.abs() * draft.to_radians().tan();
            if !valid(*radius) || !valid(top_radius) {
                return Err(explain("a dimension is outside the exact size range"));
            }
            let source = node(
                graph,
                Op::Cylinder {
                    radius: *radius,
                    top_radius,
                    height: height.abs(),
                },
                &[],
            )?;
            let (u, v, normal) = crate::plane_axes(plane);
            let n = normal.map(|v| v * height.signum());
            let at = std::array::from_fn(|i| {
                u[i] * center[0]
                    + v[i] * center[1]
                    + if both { 0. } else { n[i] * height.abs() / 2. }
            });
            placed(graph, source, at, align_y(n), [1.; 3])
        }
        Solid::Sweep {
            ref profile,
            ref path,
        } => {
            let [crate::Segment::Line { to }] = path.segments.as_slice() else {
                return Err(explain("this sweep needs a straight path for an exact build"));
            };
            if path.closed || !path.frame.valid() || !profile.frame.valid() {
                return Err(explain("the exact sweep needs an open path and valid sketch planes"));
            }
            let (u, v, _) = path.frame.axes();
            let start = crate::sections::along(path.frame.position, u, v, path.start);
            let end = crate::sections::along(path.frame.position, u, v, *to);
            let n = profile.frame.axes().2;
            let height = normal_span(crate::display::sub(end, start), n)?;
            let offset = crate::display::dot(crate::display::sub(start, profile.frame.position), n);
            let at = std::array::from_fn(|i| profile.frame.position[i] + offset * n[i]);
            let base = child(
                graph,
                &Solid::Extrude {
                    profile: profile.profile.clone(),
                    plane: profile.frame.plane,
                    height,
                    both: false,
                },
            )?;
            placed(graph, base, at, profile.frame.rotation, [1.; 3])
        }
        Solid::Loft { ref sections } => {
            let [a, b] = sections.as_slice() else {
                return Err(explain("an exact loft needs two sections"));
            };
            if a.frame.plane != b.frame.plane
                || a.frame.rotation != b.frame.rotation
                || a.profile.outlines.len() != 1
            {
                return Err(explain("the exact loft needs aligned sections with one outline"));
            }
            crate::validate_loft_sections(sections)?;
            let height = normal_span(
                crate::display::sub(b.frame.position, a.frame.position),
                a.frame.axes().2,
            )?;
            if a.profile != b.profile {
                // Each section as the kernel takes it, and which curve of the section's own
                // outline each of its curves stands for (a circle is its one curve).
                let section_sketch = |profile: &crate::Profile| {
                    match profile.outlines.as_slice() {
                        [crate::Outline::Circle { .. }] => Ok((profile.sketch_cancellable(stop)?, vec![Some(0)])),
                        [outline] => {
                            let (rect, sides) = loft_rectangle(outline).ok_or_else(|| explain("these loft sections need triangles"))?;
                            Ok((g::Sketch::new(vec![rect.shape()?]), sides))
                        }
                        _ => Err(unsupported()),
                    }
                };
                if matches!(a.profile.outlines[0], crate::Outline::Circle {..})
                    != matches!(b.profile.outlines.first(), Some(crate::Outline::Circle {..})) {
                    return Err(explain("a loft between a round and a straight-sided section uses triangles"));
                }
                if !valid(height.abs()) { return Err(unsupported()); }
                let plane = a.frame.plane;
                let (first, sides) = section_sketch(&a.profile)?;
                // The facade names a side by its curve of the first section as handed to it
                // here; the names translate that index by this list (N-334).
                if let Some(item) = owner { origins.loft_sides.insert(item, sides); }
                let sections = vec![
                    g::LoftSection {
                        sketch: first,
                        at: 0.,
                        frame: None,
                    },
                    g::LoftSection {
                        sketch: section_sketch(&b.profile)?.0,
                        at: height,
                        frame: None,
                    },
                ];
                let loft = node(
                    graph,
                    Op::Loft {
                        sections,
                        plane: plane.kernel(),
                    },
                    &[],
                )?;
                return placed(
                    graph,
                    loft,
                    a.frame.position,
                    a.frame.rotation,
                    plane.kernel_frame_scale(),
                );
            }
            let base = child(
                graph,
                &Solid::Extrude {
                    profile: a.profile.clone(),
                    plane: a.frame.plane,
                    height,
                    both: false,
                },
            )?;
            placed(graph, base, a.frame.position, a.frame.rotation, [1.; 3])
        }
        Solid::Revolve {
            ref profile,
            plane,
            angle,
        }
        | Solid::RevolveAbout {
            ref profile,
            plane,
            angle,
            ..
        } if angle > 0. && angle <= 360. => {
            if profile
                .outlines
                .iter()
                .any(|o| matches!(o, crate::Outline::Circle { .. }))
            {
                return Err(explain("revolving a circle uses triangles"));
            }
            let axis = match solid {
                Solid::RevolveAbout { axis, .. } => *axis,
                _ => [[0., 0.], [0., 1.]],
            };
            let (sketch, at, rotate, radial) = profile.revolve_sketch(plane, axis, stop)?;
            let [section] = radial.outlines.as_slice() else {
                return Err(explain("an exact revolve needs one outline"));
            };
            let source = node(graph, Op::Revolve { sketch, angle }, &[])?;
            if angle < 360. {
                let radius = section.bounds()[0][0];
                if radius > 0. && radius < makepad_csg_brep::Tolerances::default().zone_tol_3d {
                    return Err(explain("the profile is too close to the axis for an exact partial revolve"));
                }
                // Check the generator even when other features will trim its faces away.
                let body = worker.display_properties(g::eval::brep_steps(graph, source), stop)?;
                super::acceptance::partial_turn(section, angle, body.volume, body.faces.len(),
                    body.cylinders.values().map(|&(_, _, r)| r).collect())?;
            }
            placed(graph, source, at, rotate, [1.; 3])
        }
        Solid::Fillet {
            solid: ref body,
            radius: size,
            ref edges,
        }
        | Solid::Chamfer {
            solid: ref body,
            size,
            ref edges,
        } if valid(size) && edges.iter().flatten().all(|x| x.is_finite()) => {
            let source = child(graph, body)?;
            let input_steps = g::eval::brep_steps(graph, source);
            let composite = input_steps.iter().any(|step| matches!(step.op, Op::Boolean { .. }));
            let input = worker.mesh_diagnostic(input_steps.clone(), CHORD, Some(stop))?;
            let mut filters = Vec::new();
            let mut selected_edges = Vec::new();
            let mut picked_here = Vec::new();
            let every_edge = edges.is_empty();
            let mut length = 0.;
            if !edges.is_empty() || !matches!(unplaced(body), Solid::Box { .. }) {
                let picked = worker.finish_edges(input_steps.clone(), stop)?;
                let entities = picked.edges;
                let chains = super::chains::chains(&entities, stop)?;
                let mut chosen = vec![edges.is_empty(); chains.len()];
                let tolerance = crate::display::mesh_pick_tolerance(&input);
                for &point in edges {
                    let (i, chain) = chains.iter().enumerate().min_by(|(_,a),(_,b)| {
                        a.distance_squared(point).total_cmp(&b.distance_squared(point))
                    }).ok_or_else(unsupported)?;
                    if chain.distance_squared(point) > tolerance.powi(2) {
                        return Err(BuildError::stale_pick("The edge is no longer at the stored point. Pick it again."));
                    }
                    chosen[i] = true;
                    // The member of the chain the point was picked on: the others the finish
                    // reaches by running on round the tangent chain (smalls2 B). Kept in the
                    // order of the feature's picks, with the run each covers (N-324).
                    if let Some(id) = super::chains::nearest_member(&entities, &chain.ids, point) { picked_here.push((id, chain.ids.clone())); }
                }
                if chosen.iter().filter(|&&x| x).count() > makepad_csg_cad::edges::MAX_EDGES {
                    return Err(explain("too many edges to finish at once. Pick fewer edges"));
                }
                for (chain, _) in chains.iter().zip(chosen).filter(|(_, take)| *take) {
                    if chain.info.closed && size * std::f64::consts::TAU >= chain.info.length * (1. - 1e-9) {
                        return Err(explain("the finish is too large for this rim. Try a smaller size"));
                    }
                    selected_edges.extend_from_slice(&chain.ids);
                    length += chain.info.length;
                    if !edges.is_empty() {
                        filters.extend(chain.members.iter().map(|&p| g::edges::EdgeFilter { near: Some(p), ..Default::default() }));
                    }
                }
            } else if let Solid::Box { size: sides } = unplaced(body) {
                length = 4. * sides.iter().sum::<f64>();
            }
            // What the panel says of the row: the edges picked and the edges finished (item 8).
            if let Some(owner) = owner.filter(|_| !every_edge) {
                origins.finish_runs.retain(|r| r.owner != owner);
                origins.finish_runs.push(crate::FinishRun { owner, picked: edges.len(), edges: selected_edges.len(), length });
            }
            let edges = g::edges::EdgeSel {
                named: vec![],
                any: filters,
            };
            let op = if matches!(solid, Solid::Fillet { .. }) {
                Op::Fillet {
                    radius: size,
                    edges,
                    mode: g::FilletMode::Round,
                    tension: None,
                }
            } else {
                Op::Chamfer { size, edges }
            };
            let blend = node(graph, op, &[source])?;
            let result = match worker.mesh_diagnostic(g::eval::brep_steps(graph, blend), CHORD, Some(stop)) {
                Err(error) if error.kind == makepad_csg_brep_model::guard::DiagnosticKind::Finish => {
                    let round = matches!(solid, Solid::Fillet { .. });
                    let width = match super::finish_width::shortage(worker, input_steps, stop, &selected_edges, (!every_edge).then_some(&picked_here[..]), origins, size, round) {
                        Ok(width) => width,
                        Err(error) if stop() || error.kind == crate::BuildErrorKind::Cancelled => return Err(error),
                        Err(_) => None,
                    };
                    return Err(crate::finish_refusal::refusal(round, size, width, Some(&error.message)));
                }
                answer => answer?,
            };
            crate::finish::check_blend_bounds(
                &input,
                &result,
                size,
                matches!(solid, Solid::Fillet { .. }),
            )?;
            if composite {
                let before = worker.volume_cancellable(input_steps, stop)?;
                let after = worker.volume_cancellable(g::eval::brep_steps(graph, blend), stop)?;
                super::acceptance::finish_volume(before, after, size, length)?;
            }
            Ok(blend)
        }
        Solid::Shell { ref solid, thickness, ref open } => {
            if !valid(thickness) {
                return Err(explain(format!(
                    "the {thickness} mm shell wall is outside the verified range of {CHORD} to 100000 mm"
                )));
            }
            crate::shell::check_cavity(solid, thickness, open)?;
            let round = match unplaced(solid) {
                Solid::Sphere { .. } | Solid::Torus { .. } | Solid::Cylinder { top_radius: 0., .. } => {
                    super::round::Round::identify(solid)
                }
                _ => None,
            };
            let source = if let Some(primitive) = &round {
                let first = graph.len();
                let id = primitive.node(graph)?;
                if let Some(tag) = &primitive.tag {
                    origins.claim(graph, first, tag);
                }
                id
            } else {
                child(graph, solid)?
            };
            let steps = g::eval::brep_steps(graph, source);
            let mesh = if let Some(primitive) = round {
                let properties = worker.display_properties(steps.clone(), stop)?;
                std::sync::Arc::new(primitive.mesh(&properties.faces)?)
            } else {
                worker.mesh_diagnostic(steps.clone(), CHORD, Some(stop))?
            };
            let normals = open.iter().copied().map(crate::finish::normal).collect::<Result<Vec<_>, _>>()?;
            crate::shell::check_spans(&mesh, thickness, normals.iter().copied())?;
            let openings = if open.is_empty() {
                g::Open::Closed
            } else {
                let (_, faces) = worker.entities_cancellable(steps, Some(stop))?;
                let mut names = Vec::with_capacity(open.len());
                for (pick, n) in open.iter().zip(normals) {
                    check_cancelled(stop)?;
                    let (tri, _) = crate::finish::outer_face(&mesh, pick.point, n)?;
                    let face = faces.iter().find(|f| f.id == mesh.tag(tri)).ok_or_else(unsupported)?;
                    let name = face.names.iter().find(|name| {
                        faces.iter().filter(|f| f.names.contains(name)).count() == 1
                    }).ok_or_else(|| explain("the shell opening has no unique face on its input"))?;
                    if names.contains(name) {
                        return Err(BuildError::new("The same shell opening was picked twice."));
                    }
                    names.push(name.clone());
                }
                g::Open::Faces(names)
            };
            node(graph, Op::Shell { thickness, open: openings }, &[source])
        }
        Solid::Rib { solid: ref body, ref path, thickness, flipped, include_stock } => {
            let stock = child(graph, body)?;
            let steps = g::eval::brep_steps(graph, stock);
            let mesh = worker.mesh_diagnostic(steps.clone(), CHORD, Some(stop))?;
            let (edges, faces) = worker.entities_cancellable(steps.clone(), Some(stop))?;
            let planar = faces.iter().any(|f| f.normal.is_none()).then(||
                faces.iter().filter(|f| f.normal.is_some()).map(|f| f.id).collect());
            let tool = match crate::rib::tool(&mesh, path, thickness, flipped, planar.as_ref()) {
                Ok(tool) => tool,
                Err(reason) if matches!(reason.kind,
                    crate::BuildErrorKind::Refused(crate::approximation::Approximation::CurvedRibContact)
                    | crate::BuildErrorKind::InvalidFeature(crate::FeatureRefusal::RibWallsChange)) => {
                    let Some(blank) = crate::rib::blank::blank(&mesh, path, thickness, flipped) else {
                        return Err(reason);
                    };
                    let first = graph.len();
                    let prism = child(graph, &blank.solid)?;
                    let generator = graph.nodes[first..].iter().find(|n| {
                        matches!(n.op, g::Op::Brep { op: Op::Extrude { .. }, .. })
                    }).ok_or_else(unsupported)?.key;
                    let trimmed = node(graph, Op::Boolean { mode: g::BoolMode::Difference }, &[prism, stock])?;
                    let (edges, cut) = worker.entities_cancellable(g::eval::brep_steps(graph, trimmed), Some(stop))?;
                    if !super::rib_contact::trimmed(&edges, &cut, &faces, &blank.supports, generator, blank.slope) {
                        return Err(reason);
                    }
                    if owner.is_some() {
                        origins.name_rib_sides(graph, first, blank.sides, &faces);
                    }
                    return if include_stock {
                        node(graph, Op::Boolean { mode: g::BoolMode::Union }, &[stock, prism])
                    } else {
                        Ok(trimmed)
                    };
                }
                Err(e) => return Err(e),
            };
            if edges.iter().any(|edge| !crate::repeat::straight_edge(edge)) {
                super::rib_contact::verify(worker, steps, tool.contacts, stop)?;
            }
            let first = graph.len();
            let prism = child(graph, &tool.solid)?;
            if owner.is_some() {
                origins.name_rib_sides(graph, first, tool.sides, &faces);
            }
            if include_stock { node(graph, Op::Boolean {mode:g::BoolMode::Union}, &[stock, prism]) } else { Ok(prism) }
        }
        Solid::Hole { solid: ref body, shape, diameter, depth, .. }
        | Solid::Holes { solid: ref body, shape, diameter, depth, .. } if valid(diameter) && diameter / 2. >= CHORD && depth.is_none_or(valid) => {
            if let Solid::Holes { ref layout, .. } = solid {
                if let Some(passed) = &layout.passed_body { return child(graph, passed); }
            }
            let entries = match solid {
                Solid::Hole { at, .. } => std::slice::from_ref(at),
                // A row of more than EXACT_GROUP_LIMIT entries is cut in groups, one after another.
                Solid::Holes { picks, .. } if (1..=4096).contains(&picks.len()) => picks.as_slice(),
                Solid::Holes { .. } => return Err(explain("more than 4096 hole entries")),
                _ => return Err(unsupported()),
            };
            let source = child(graph, body)?;
            let layout = match solid { Solid::Holes { ref layout, .. } if layout.count.is_some() => Some(layout), _ => None };
            let tools = if let Some(layout) = layout { layout.cutters(shape, diameter)? } else if let [at] = entries {
                super::drill::cutters(worker, g::eval::brep_steps(graph, source), shape, diameter, depth, *at, drill_stock_query, stop)?
            } else { return Err(BuildError::new("The Hole row is waiting for its drill placements.")); };
            origins.hole_row = Some(tools.row);
            let paths = owner.and_then(|id| origins.hole_instances.get(&id)).cloned().unwrap_or_default();
            let make_cutter = |graph: &mut Graph,
                               origins: &mut super::names::Origins,
                               i: usize,
                               part: crate::hole_shape::RoundCutter,
                               recess: bool| -> Result<NodeId, BuildError> {
                let cylinder = Op::Cylinder { radius: part.bottom, top_radius: part.top, height: part.height };
                let cutter = node(graph, cylinder, &[])?;
                let mut tool = placed(graph, cutter, part.center, align_y(part.normal), [1.; 3])?;
                if recess {
                    for id in [cutter, tool] { origins.recesses.insert(graph.node(id).key, shape); }
                }
                let nominal = layout.map_or(i, |row| row.cuts[i].0);
                for &(item, slot) in paths.get(nominal).into_iter().flatten() {
                    let identity = Op::Place { at: [0.; 3], rotate: [0.; 3], scale: [1.; 3] };
                    tool = node(graph, identity, &[tool])?;
                    origins.instance(graph, tool, item, slot, worker);
                    if recess { origins.recesses.insert(graph.node(tool).key, shape); }
                }
                Ok(tool)
            };
            let grouped = entries.len() > crate::EXACT_GROUP_LIMIT;
            let mut source = source;
            let nominal_sides = |profile: &crate::hole_shape::parallel::ParallelProfile| {
                profile.sides.iter().map(|&i| layout.map_or(i, |row| row.cuts[i].0)).collect()
            };
            if let Some(profile) = crate::hole_shape::parallel::profile(&tools.heads, stop)? {
                let sides = nominal_sides(&profile);
                source = super::parallel::cut(graph,worker,origins,source,profile,sides,Some(shape),stop)?;
            } else {
                let mut heads = Vec::new();
                for (i, part) in tools.heads.iter().cloned().enumerate() {
                    heads.push(make_cutter(graph, origins, i, part, true)?);
                }
                let nominal = |i:usize| layout.map_or(i, |r| r.cuts[i].0);
                let heads = super::parallel::cone_tools(graph,worker,origins,&tools.heads,&heads,nominal,shape,stop)?;
                for group in heads.chunks(crate::EXACT_GROUP_LIMIT) {source=cut_tools(graph,source,group)?;}
            }
            // A grouped through cut names its walls by circle. Blind floors need
            // separate cutter origins so a pick can identify its particular copy.
            // Beyond one group, each group of circles is cut in turn and names its
            // walls from its first entry on.
            if let Some(profile) = crate::hole_shape::parallel::profile(&tools.shafts, stop)? {
                let sides = nominal_sides(&profile);
                return super::parallel::cut(graph, worker, origins, source, profile, sides, None, stop);
            }
            let mut shafts: Vec<_> = tools.shafts.into_iter().map(Some).collect();
            for (group, parts) in shafts.chunks_mut(crate::EXACT_GROUP_LIMIT).enumerate() {
                let first = group * crate::EXACT_GROUP_LIMIT;
                // Named copies within one group keep their own cutters: the kernel can lose
                // every face name of a part drilled by one extrusion of several circles.
                let consecutive = layout.is_none_or(|row| row.cuts[first..first + parts.len()]
                    .iter().enumerate().all(|(offset, (nominal, _))| *nominal == first + offset));
                if paths.is_empty() || (grouped && depth.is_none() && consecutive) {
                    let drills: Vec<_> = parts.iter().flatten().cloned().collect();
                    if let Some((tool, cluster)) = parallel_drills(graph, &drills, diameter/2.)? {
                        if grouped {
                            // The facade can name a moved face at its placement step.
                            for id in [cluster, tool] { origins.drill_offsets.insert(graph.node(id).key, first); }
                        }
                        source = node(graph, Op::Boolean { mode: g::BoolMode::Difference }, &[source, tool])?;
                        continue;
                    }
                }
                let mut cutters = Vec::new();
                for (i, part) in parts.iter_mut().enumerate() {
                    cutters.push(make_cutter(graph, origins, first + i, part.take().expect("each drill once"), false)?);
                }
                source = cut_tools(graph, source, &cutters)?;
            }
            Ok(source)
        }
        Solid::Mirror {
            ref solid,
            plane,
            offset,
            keep,
        } if offset.is_finite() => {
            let source = child(graph, solid)?;
            let (plane, center) = match plane {
                Plane3::Xy => (g::MirrorPlane::Xy, [0., 0., offset]),
                Plane3::Xz => (g::MirrorPlane::Xz, [0., offset, 0.]),
                Plane3::Yz => (g::MirrorPlane::Yz, [offset, 0., 0.]),
            };
            let image = node(
                graph,
                Op::Mirror {
                    plane,
                    center,
                    keep,
                },
                &[source],
            )?;
            if let Some(owner) = owner {
                origins.copy_counts.insert(owner, (2, None));
                origins.instance(graph,image,owner,1,worker);
            }
            Ok(image)
        }
        Solid::Pattern {
            ref solid,
            step,
            count,
        } if (2..=crate::EXACT_GROUP_LIMIT as u32).contains(&count) => {
            step.check_grid(count)?;
            let source = child(graph, solid)?;
            // Qualify the retained seed too. Older files did not distinguish which
            // survivor they selected; an unqualified pick must not bind to either.
            let mut base = source;
            if let Some(owner) = owner {
                origins.copy_counts.insert(owner, (count, Some(step)));
                base = node(graph, Op::Place { at:[0.;3],rotate:[0.;3],scale:[1.;3] }, &[source])?;
                origins.instance(graph,base,owner,0,worker);
            }
            for i in 1..count {
                check_cancelled(stop)?;
                let (at, rotate) = step.placement(i);
                let next = node(graph, Op::Place { at,rotate,scale:[1.;3] }, &[source])?;
                if let Some(owner) = owner { origins.instance(graph, next, owner, step.slot(i), worker); }
                base = node(
                    graph,
                    Op::Boolean {
                        mode: g::BoolMode::Union,
                    },
                    &[base, next],
                )?;
            }
            Ok(base)
        }
        Solid::Pattern { count, .. } if count as usize > crate::EXACT_GROUP_LIMIT =>
            Err(explain(format!("more than {} copies", crate::EXACT_GROUP_LIMIT))),
        Solid::Sphere { radius } if valid(radius) && drill_stock_query => node(graph, Op::Sphere {radius}, &[]),
        Solid::Sphere { radius } if valid(radius) => Err(explain("this feature on a ball uses triangles")),
        Solid::Torus { radius, tube } if valid(radius) && valid(tube) => Err(explain("this feature on a torus uses triangles")),
        Solid::Cylinder { top_radius: 0., radius, height } if valid(radius) && valid(height) && drill_stock_query =>
            node(graph, Op::Cylinder {radius,top_radius:0.,height}, &[]),
        Solid::Cylinder { top_radius: 0., radius, height } if valid(radius) && valid(height) =>
            Err(explain("this feature on a pointed cone uses triangles")),
        Solid::Box { .. } | Solid::Cylinder { .. } | Solid::Sphere { .. } | Solid::Torus { .. } =>
            Err(explain("a dimension is outside the exact size range")),
        _ => Err(unsupported()),
    }
}

/// The copies of a feature Mirror or Pattern as separate tools, each named as its copy is
/// in the fused tool. The kernel cannot always fuse copies that touch or barely overlap (a
/// through cut mirrored about the face it passes through); the part combined with each copy
/// in turn is the same body. `None` for any other tool.
fn feature_copies(
    graph: &mut Graph,
    worker: &makepad_csg_brep_model::engine::Engine,
    tool: &Solid,
    stop: &dyn Fn() -> bool,
    depth: usize,
    origins: &mut super::names::Origins,
) -> Result<Option<Vec<NodeId>>, BuildError> {
    if depth > super::MAX_DEPTH { return Err(explain(format!("more than {} modelling steps", super::MAX_DEPTH))); }
    if let Solid::Placed { solid, position, rotation } = tool {
        if let Some(mut copies) = feature_copies(graph, worker, solid, stop, depth + 1, origins)? {
            for copy in &mut copies {
                *copy = placed(graph, *copy, *position, *rotation, [1.; 3])?;
            }
            return Ok(Some(copies));
        }
        return Ok(None);
    }
    let Solid::Tagged { tag, solid } = tool else { return Ok(None) };
    if !tag.repeat_tool { return Ok(None); }
    let mut places = Vec::new();
    let mut core = solid.as_ref();
    while let Solid::Placed { solid, position, rotation } = core {
        if !position.iter().chain(rotation).all(|x| x.is_finite()) { return Ok(None); }
        places.push((*position, *rotation));
        core = solid;
    }
    let seed = match core {
        Solid::Mirror { solid, offset, .. } if offset.is_finite() => solid,
        Solid::Pattern { solid, count, .. } if (2..=crate::EXACT_GROUP_LIMIT as u32).contains(count) => solid,
        _ => return Ok(None),
    };
    let owner = tag.item;
    let first = graph.len();
    let outer = origins.current_item.replace(owner);
    let mut copies = (|| -> Result<Vec<NodeId>, BuildError> {
        let sources = match feature_copies(graph, worker, seed, stop, depth + 1, origins)? {
            Some(copies) => copies,
            None => vec![lower(graph, worker, seed, stop, depth + 1, origins)?],
        };
        let factor = match core {
            Solid::Pattern { count, .. } => *count as usize,
            Solid::Mirror { keep, .. } => 1 + usize::from(*keep),
            _ => unreachable!("checked above"),
        };
        if sources.len() > 4096 / factor { return Err(explain("more than 4096 feature copies")); }
        let identity = || Op::Place { at: [0.; 3], rotate: [0.; 3], scale: [1.; 3] };
        match core {
            Solid::Mirror { plane, offset, keep, .. } => {
                let (plane, center) = match plane {
                    Plane3::Xy => (g::MirrorPlane::Xy, [0., 0., *offset]),
                    Plane3::Xz => (g::MirrorPlane::Xz, [0., *offset, 0.]),
                    Plane3::Yz => (g::MirrorPlane::Yz, [*offset, 0., 0.]),
                };
                origins.copy_counts.insert(owner, (2, None));
                let mut copies = if *keep { sources.clone() } else { Vec::new() };
                for source in sources {
                    let image = node(graph, Op::Mirror { plane, center, keep: false }, &[source])?;
                    origins.instance(graph, image, owner, 1, worker);
                    copies.push(image);
                }
                Ok(copies)
            }
            Solid::Pattern { step, count, .. } => {
                step.check_grid(*count)?;
                origins.copy_counts.insert(owner, (*count, Some(*step)));
                let mut copies = Vec::new();
                for i in 0..*count {
                    check_cancelled(stop)?;
                    let op = if i == 0 { identity() } else {
                        let (at, rotate) = step.placement(i);
                        Op::Place { at, rotate, scale: [1.; 3] }
                    };
                    for &source in &sources {
                        let copy = node(graph, op.clone(), &[source])?;
                        origins.instance(graph, copy, owner, step.slot(i), worker);
                        copies.push(copy);
                    }
                }
                Ok(copies)
            }
            _ => unreachable!("checked above"),
        }
    })();
    origins.current_item = outer;
    for &(position, rotation) in places.iter().rev() {
        for copy in copies.iter_mut().flatten() {
            *copy = placed(graph, *copy, position, rotation, [1.; 3])?;
        }
    }
    let copies = copies?;
    origins.claim(graph, first, tag);
    Ok(Some(copies))
}

impl crate::Profile {
    // Stored rectangles in a solved sketch can arrive as a closed line path.
    pub(crate) fn edge_hole(&self) -> Option<(&crate::Outline, &crate::Outline)> {
        use crate::Outline::*;
        let [first, second] = self.outlines.as_slice() else {
            return None;
        };
        let (plate, circle) = match first {
            Circle { .. } => (second, first),
            _ => (first, second),
        };
        let Circle { center, radius } = circle else {
            return None;
        };
        let [lo, hi] = rectangle_bounds(plate)?;
        if (0..2).any(|i| !(lo[i] < hi[i] && center[i].is_finite())) { return None; }
        let clearance = (0..2)
            .map(|i| (center[i] - lo[i]).min(hi[i] - center[i]))
            .fold(f64::INFINITY, f64::min);
        let nearest = std::array::from_fn::<_, 2, _>(|i| center[i] - center[i].clamp(lo[i], hi[i]));
        let far = std::array::from_fn::<_, 2, _>(|i| (center[i]-lo[i]).abs().max((hi[i]-center[i]).abs()));
        (clearance < *radius && nearest[0].hypot(nearest[1]) < *radius
            && far[0].hypot(far[1]) > *radius && radius.is_finite())
            .then_some((plate, circle))
    }
}

fn unplaced(mut solid: &Solid) -> &Solid {
    while let Solid::Placed { solid: inner, .. } | Solid::Tagged { solid: inner, .. } = solid {
        solid = inner;
    }
    solid
}

fn normal_span(delta: P3, normal: P3) -> Result<f64, BuildError> {
    let span = crate::display::dot(delta, normal);
    if span.abs() < 1e-8 || (0..3).any(|i| (delta[i] - span * normal[i]).abs() > 1e-10) {
        return Err(explain("the path between sections is not perpendicular to the sketch"));
    }
    Ok(span)
}

fn align_y(n: P3) -> P3 {
    [
        n[2].atan2(n[0].hypot(n[1])).to_degrees(),
        0.,
        (-n[0]).atan2(n[1]).to_degrees(),
    ]
}

/// The rectangle a Loft's section is rebuilt as where its two sections differ (the kernel's
/// skin takes rectangles), and, for each side of that rectangle in the order its curves are
/// handed to the kernel, which curve of the section's own outline lies on it (N-334): the index,
/// in the outline's order (a path's segments, then its closing line), of the one straight curve
/// whose two ends lie on that side; none where no single curve does. The facade names a Loft's
/// side by its index in the rectangle; this is the one place that says which curve of the
/// document that index stands for, and the names read it ([`super::names::Origins::translate`]).
pub(crate) fn loft_rectangle(outline: &crate::Outline) -> Option<(crate::Outline, Vec<Option<usize>>)> {
    let [lo, hi] = rectangle_bounds(outline)?;
    let rect = crate::Outline::Rect {
        center: std::array::from_fn(|i| (lo[i] + hi[i]) / 2.),
        size: std::array::from_fn(|i| hi[i] - lo[i]),
    };
    // The kernel's rectangle: bottom, right, top, left, from its low corner (each side as the
    // coordinate it holds and its value).
    let sides = [(1, lo[1]), (0, hi[0]), (1, hi[1]), (0, lo[0])];
    let curves: Vec<[crate::P2; 2]> = match outline {
        crate::Outline::Rect { .. } => {
            let corners = [lo, [hi[0], lo[1]], hi, [lo[0], hi[1]]];
            (0..4).map(|k| [corners[k], corners[(k + 1) % 4]]).collect()
        }
        crate::Outline::Path { start, segments } => {
            let mut points = vec![*start];
            for segment in segments {
                let crate::Segment::Line { to } = segment else { return None };
                points.push(*to);
            }
            let mut curves: Vec<_> = points.windows(2).map(|w| [w[0], w[1]]).collect();
            if points.last() != Some(start) { curves.push([*points.last()?, *start]); }
            curves
        }
        _ => return None,
    };
    let on = sides.map(|(axis, value)| {
        let mut lying = (0..curves.len()).filter(|&k| curves[k][0] != curves[k][1] && curves[k].iter().all(|p| p[axis] == value));
        match (lying.next(), lying.next()) { (Some(k), None) => Some(k), _ => None }
    });
    Some((rect, on.to_vec()))
}

fn rectangle_bounds(outline: &crate::Outline) -> Option<[crate::P2; 2]> {
    let [lo, hi] = outline.bounds();
    match outline {
        crate::Outline::Rect { .. } => {}
        crate::Outline::Path { start, segments } => {
            let mut points = vec![*start];
            for segment in segments {
                let crate::Segment::Line { to } = segment else {
                    return None;
                };
                points.push(*to);
            }
            if points.last() == points.first() {
                points.pop();
            }
            if points.len() != 4 {
                return None;
            }
            for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
                if (a[0] != lo[0] && a[0] != hi[0])
                    || (a[1] != lo[1] && a[1] != hi[1])
                    || ((a[0] == b[0]) == (a[1] == b[1]))
                {
                    return None;
                }
            }
            for i in 0..4 {
                if points[..i].contains(&points[i]) {
                    return None;
                }
            }
        }
        _ => return None,
    }
    Some([lo, hi])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review BE's second read (`ambiguous.rs`, N-341 4): a rectangle of no width has no
    /// horizontal line and two vertical ones on top of each other; no side is put on a line.
    #[test]
    fn be_collapsed_rectangle_has_no_unique_line() {
        let rect = crate::Outline::Rect { center: [0., 0.], size: [0., 10.] };
        if let Some((_, roles)) = loft_rectangle(&rect) {
            assert_eq!(roles, vec![None; 4]);
        }
    }
}
