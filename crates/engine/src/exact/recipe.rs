use crate::mesh_engine::check_cancelled;
use crate::{BoolMode, BuildError, Plane3, Solid, P3};
use makepad_csg_graph::{self as g, BrepEngine, BrepOp as Op, Graph, NodeId};

pub(super) const CHORD: f64 = 0.05;

pub(super) fn node(graph: &mut Graph, op: Op, inputs: &[NodeId]) -> Result<NodeId, BuildError> {
    crate::mesh_engine::push(
        graph,
        g::Op::Brep {
            op,
            inputs: inputs.to_vec(),
        },
    )
}

pub(super) fn placed(
    graph: &mut Graph,
    source: NodeId,
    at: P3,
    rotate: P3,
    scale: P3,
) -> Result<NodeId, BuildError> {
    if at == [0.; 3] && rotate == [0.; 3] && scale == [1.; 3] {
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
    tag: Option<&crate::NodeTag>,
) -> Result<NodeId, BuildError> {
    check_cancelled(stop)?;
    // Bound our own traversal on callers' stacks. The original history limit
    // and its deep-graph path still apply to a recipe beyond this fast path.
    if depth > 64 {
        return Err(unsupported());
    }
    let mut child = |g: &mut Graph, s: &Solid| lower(g, worker, s, stop, depth + 1, origins, None);
    let valid = |x: f64| (1e-7..=1e5).contains(&x);
    match *solid {
        Solid::Tagged { solid: ref inner, ref tag } => {
            let first = graph.len();
            let result = lower(graph, worker, inner, stop, depth, origins, Some(tag))?;
            origins.claim(graph, first, tag);
            Ok(result)
        }
        Solid::Box { size } if size.into_iter().all(valid) => node(graph, Op::Box { size }, &[]),
        Solid::Cylinder {
            radius,
            top_radius,
            height,
        } if valid(radius) && valid(height) && top_radius.is_finite() && top_radius > 0. => node(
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
            if tools.len() > 8 {
                return Err(unsupported());
            }
            let mode = match mode {
                BoolMode::Union => g::BoolMode::Union,
                BoolMode::Difference => g::BoolMode::Difference,
                BoolMode::Intersection => g::BoolMode::Intersection,
            };
            let mut base = child(graph, a)?;
            for tool in tools {
                let b = child(graph, tool)?;
                base = node(graph, Op::Boolean { mode }, &[base, b])?;
            }
            Ok(base)
        }
        Solid::Extrude {
            ref profile,
            plane,
            height,
            both,
        } if valid(height.abs()) => {
            let op = |sketch| Op::Extrude {
                sketch,
                plane: plane.kernel(),
                height: height.abs(),
                both,
            };
            let source = if let Some((plate, hole)) = profile.edge_hole() {
                let a = node(graph, op(g::Sketch::new(vec![plate.shape()?])), &[])?;
                let b = node(graph, op(g::Sketch::new(vec![hole.shape()?])), &[])?;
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
                    if simple.outlines.len() != profile.outlines.len() || simple.outlines.len() > 8
                    {
                        return Err(unsupported());
                    }
                    let order = simple.separate_contours(stop)?.ok_or_else(unsupported)?;
                    let mut body = None;
                    for (depth, i) in order {
                        let outline = crate::Profile {
                            outlines: vec![simple.outlines[i].clone()],
                        };
                        let prism = node(graph, op(outline.sketch_cancellable(stop)?), &[])?;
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
            };
            let mut scale = plane.kernel_frame_scale();
            for (s, n) in scale.iter_mut().zip(crate::plane_axes(plane).2) {
                if n != 0. && height < 0. {
                    *s = -*s;
                }
            }
            placed(graph, source, [0.; 3], [0.; 3], scale)
        }
        Solid::DraftedExtrude {
            ref profile,
            plane,
            height,
            both,
            draft,
        } if valid(height.abs()) => {
            let [crate::Outline::Circle { center, radius }] = profile.outlines.as_slice() else {
                return Err(unsupported());
            };
            let sketch = profile.sketch_cancellable(stop)?;
            crate::draft::validate(&sketch, height, draft, stop)?;
            let top_radius = radius - height.abs() * draft.to_radians().tan();
            if !valid(*radius) || !valid(top_radius) {
                return Err(unsupported());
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
                return Err(unsupported());
            };
            if path.closed || !path.frame.valid() || !profile.frame.valid() {
                return Err(unsupported());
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
                return Err(unsupported());
            };
            if a.frame.plane != b.frame.plane
                || a.frame.rotation != b.frame.rotation
                || a.profile.outlines.len() != 1
            {
                return Err(unsupported());
            }
            crate::validate_loft_sections(sections)?;
            let height = normal_span(
                crate::display::sub(b.frame.position, a.frame.position),
                a.frame.axes().2,
            )?;
            if a.profile != b.profile {
                use crate::Outline::{Circle, Rect};
                if !matches!(
                    (a.profile.outlines.as_slice(), b.profile.outlines.as_slice()),
                    ([Rect { .. }], [Rect { .. }]) | ([Circle { .. }], [Circle { .. }])
                ) {
                    return Err(unsupported());
                }
                let plane = a.frame.plane;
                let sections = vec![
                    g::LoftSection {
                        sketch: a.profile.sketch_cancellable(stop)?,
                        at: 0.,
                    },
                    g::LoftSection {
                        sketch: b.profile.sketch_cancellable(stop)?,
                        at: height,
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
        } if valid(angle) && angle <= 360. => {
            if profile.simple_outlines(stop)?.outlines.len() != 1 {
                return Err(unsupported());
            }
            if profile
                .outlines
                .iter()
                .any(|o| matches!(o, crate::Outline::Circle { .. }))
            {
                return Err(unsupported());
            }
            let axis = match solid {
                Solid::RevolveAbout { axis, .. } => *axis,
                _ => [[0., 0.], [0., 1.]],
            };
            let (sketch, at, rotate) = profile.revolve_sketch(plane, axis, stop)?;
            let source = node(graph, Op::Revolve { sketch, angle }, &[])?;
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
            // On a re-entrant boss root the kernel can accept a setback through
            // the plate floor. Keep the existing material-clearance check there.
            if matches!(
                unplaced(body),
                Solid::Boolean {
                    mode: BoolMode::Union,
                    ..
                }
            ) {
                return Err(unsupported());
            }
            let source = child(graph, body)?;
            let mut filters = Vec::new();
            if !edges.is_empty() || !matches!(unplaced(body), Solid::Box { .. }) {
                let (entities, faces) =
                    worker.entities_cancellable(g::eval::brep_steps(graph, source), Some(stop))?;
                let chains = super::chains::chains(&entities, stop)?;
                if edges.is_empty() && chains.len() > makepad_csg_cad::edges::MAX_EDGES {
                    return Err(unsupported());
                }
                let face_names = origins.faces(&faces);
                let names: Vec<_> = chains.iter().map(|c| super::names::Origins::edge(c, &face_names)).collect();
                for (i, &point) in edges.iter().enumerate() {
                    let saved = tag.and_then(|t| Some((t, t.picks.get(i)?.as_ref()?)));
                    let chain = if let Some((t, name)) = saved {
                        super::names::unique(name, t, chains.iter().zip(names.iter().map(Option::as_ref)))?
                    } else { chains
                        .iter()
                        .min_by(|a, b| {
                            a.distance_squared(point)
                                .total_cmp(&b.distance_squared(point))
                        })
                        .ok_or_else(unsupported)? };
                    if tag.is_some_and(|t| t.capture) {
                        origins.captured.push(super::names::Origins::edge(chain, &face_names));
                    }
                    for &representative in &chain.members {
                        filters.push(g::edges::EdgeFilter {
                            near: Some(representative),
                            ..Default::default()
                        });
                    }
                }
            }
            let edges = g::edges::EdgeSel {
                named: vec![],
                any: filters,
            };
            let op = if matches!(solid, Solid::Fillet { .. }) {
                Op::Fillet {
                    radius: size,
                    edges,
                }
            } else {
                Op::Chamfer { size, edges }
            };
            let blend = node(graph, op, &[source])?;
            let input = worker.mesh(g::eval::brep_steps(graph, source), CHORD, Some(stop))?;
            let result = worker.mesh(g::eval::brep_steps(graph, blend), CHORD, Some(stop))?;
            crate::finish::check_blend_bounds(
                &input,
                &result,
                size,
                matches!(solid, Solid::Fillet { .. }),
            )?;
            Ok(blend)
        }
        Solid::Shell {
            ref solid,
            thickness,
            open,
        } if valid(thickness) => {
            if !matches!(unplaced(solid), Solid::Box { .. } | Solid::Cylinder { .. }) {
                return Err(unsupported());
            }
            let source = child(graph, solid)?;
            let open = if let Some(p) = open {
                let steps = g::eval::brep_steps(graph, source);
                let mesh = worker.mesh(steps.clone(), CHORD, Some(stop))?;
                let (_, faces) = worker.entities_cancellable(steps, Some(stop))?;
                let p = if let Some(tag) = tag { super::names::supporting_face(origins, &faces, &mesh, p, tag, true)? } else { p };
                let (tri, _) = crate::finish::outer_face(&mesh, p.point, crate::finish::normal(p)?)?;
                check_cancelled(stop)?;
                let f = faces
                    .iter()
                    .find(|f| f.id == mesh.tag(tri))
                    .ok_or_else(unsupported)?;
                let name = f
                    .names
                    .iter()
                    .find(|name| faces.iter().filter(|f| f.names.contains(name)).count() == 1)
                    .ok_or_else(unsupported)?;
                g::Open::Faces(vec![name.clone()])
            } else {
                g::Open::Closed
            };
            node(graph, Op::Shell { thickness, open }, &[source])
        }
        Solid::Hole { solid: ref body, diameter, depth, .. }
        | Solid::Holes { solid: ref body, diameter, depth, .. } if valid(diameter) && depth.is_none_or(valid) => {
            let (entries, seed) = match solid {
                Solid::Hole { at, .. } => (std::slice::from_ref(at), None),
                Solid::Holes { picks, seed, .. } if (1..=8).contains(&picks.len()) => (picks.as_slice(), Some(*seed)),
                _ => return Err(unsupported()),
            };
            let source = child(graph, body)?;
            let mesh = worker.mesh(g::eval::brep_steps(graph, source), CHORD, Some(stop))?;
            let shift = seed.map(|s| crate::finish::seed_shift(&mesh, s)).transpose()?;
            let bounds = mesh.bounding_box();
            let length = depth.unwrap_or_else(|| (bounds.max - bounds.min).length() + 2.);
            let radius = diameter / 2.;
            let cutter = node(
                graph,
                Op::Cylinder {
                    radius,
                    top_radius: radius,
                    height: length,
                },
                &[],
            )?;
            let mut result = source;
            for (index, &at) in entries.iter().enumerate() {
                check_cancelled(stop)?;
                let target = tag.filter(|t| t.capture || !t.picks.is_empty());
                let (start, n) = if let Some(tag) = target.filter(|_| seed.is_none()) {
                    let (_, faces) = worker.entities_cancellable(g::eval::brep_steps(graph, source), Some(stop))?;
                    let p = super::names::supporting_face(origins, &faces, &mesh, at, tag, false)?;
                    if tag.picks.first().is_some_and(Option::is_some) {
                        (p.point, p.normal)
                    } else { crate::finish::drill_entry(&mesh, at, shift, index)? }
                } else { crate::finish::drill_entry(&mesh, at, shift, index)? };
                let center = std::array::from_fn(|i| start[i] - n[i] * length / 2.);
                let tool = placed(graph, cutter, center, align_y(n), [1.; 3])?;
                result = node(graph, Op::Boolean { mode: g::BoolMode::Difference }, &[result, tool])?;
            }
            Ok(result)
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
            node(
                graph,
                Op::Mirror {
                    plane,
                    center,
                    keep,
                },
                &[source],
            )
        }
        Solid::Pattern {
            ref solid,
            step,
            count,
        } if (2..=8).contains(&count) => {
            let source = child(graph, solid)?;
            let mut base = source;
            for i in 1..count {
                check_cancelled(stop)?;
                let (at, rotate) = step.placement(i);
                let next = placed(graph, source, at, rotate, [1.; 3])?;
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
        _ => Err(unsupported()),
    }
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
        let [lo, hi] = plate.bounds();
        match plate {
            Rect { .. } => {}
            Path { start, segments } => {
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
        let clearance = (0..2)
            .map(|i| (center[i] - lo[i]).min(hi[i] - center[i]))
            .fold(f64::INFINITY, f64::min);
        (clearance >= 0. && clearance < *radius && radius.is_finite() && *radius > 0.)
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
        return Err(unsupported());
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
