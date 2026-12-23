//! Mesh shells with planar offsets and mitred inside corners.
use crate::display::{display_mesh, dot, sub};
use crate::mesh_engine::push;
use crate::{BuildError, FacePick, Outline, Segment, Solid};
use makepad_csg_cad::{
    measure::{section_plane, PlaneFrame},
    Region,
};
use makepad_csg_graph::{BoolMode, Evaluator, Graph, NodeId, Op};
use makepad_csg_mesh::TriMesh;
use std::sync::Arc;

const EPS: f64 = 1e-8; // millimetres, in a frame centred on the source

pub(crate) mod aperture;
mod direct;
mod mitres;

fn straight(o: &Outline) -> bool {
    match o {
        Outline::Rect { .. } => true,
        Outline::Path { segments, .. } => segments.iter().all(|s| matches!(s, Segment::Line { .. })),
        Outline::Circle { .. } => false,
    }
}

// Even very shallow dihedrals on a straight-sided sketch are real planes.
fn known_planar(solid: &Solid) -> bool {
    match solid {
        Solid::Box { .. } => true,
        Solid::Extrude { profile, .. } | Solid::DraftedExtrude { profile, .. } => {
            profile.outlines.iter().all(straight)
        }
        // A rib is a prism of straight segments against the stock section.
        // rib::tool rejects arcs and changing contact walls before lowering.
        Solid::Tagged { solid, .. }
        | Solid::Pattern { solid, .. }
        | Solid::Placed { solid, .. }
        | Solid::Mirror { solid, .. }
        | Solid::Rib { solid, .. }
        | Solid::Chamfer { solid, .. }
        | Solid::Shell { solid, .. } => known_planar(solid),
        Solid::Boolean { a, tools, .. } => known_planar(a) && tools.iter().all(known_planar),
        _ => false,
    }
}

// A Loft joined anew (`sections::joined_anew`), and whether its every triangle lies on a plane
// it knows (`sections::loft_mesh` tags a flat end and each side piece between two parallel
// lines): its faces are those planes, as a drafted extrusion's are, and the direct builders offset
// them exactly where they take the body (N-628). None for a body that is not a Loft, and for a
// Loft built as before, whose Shell is built as before (law J (g), N-603).
fn flat_loft(solid: &Solid, mesh: &TriMesh, stop: &dyn Fn() -> bool) -> Option<bool> {
    let mut inner = solid;
    while let Solid::Tagged { solid, .. } | Solid::Placed { solid, .. } = inner { inner = solid; }
    let Solid::Loft { sections } = inner else { return None };
    crate::sections::joined_anew(sections, stop).then(|| {
        mesh.triangle_count() > 0 && (0..mesh.triangle_count()).all(|i| mesh.tag(i) == crate::topology::PLANAR)
    })
}

// A Loft of flat sides the convex builder does not take (one that bends in at a section): the stack of
// slabs its walls leave (`direct::stack`), cut from it once. Kept only where what is left is the
// stock less the slabs' own volume, closed; otherwise the cutter below is asked, and behind its
// decline stands the sampled route.
fn stacked(
    graph: &mut Graph,
    evaluator: &mut Evaluator,
    source: NodeId,
    mesh: &TriMesh,
    t: f64,
    open: &[(usize, FacePick)],
    tag: u32,
    stop: &dyn Fn() -> bool,
) -> Result<Option<NodeId>, BuildError> {
    let Some((cutter, cavity)) = direct::stack::build(mesh, t, open, stop) else {
        return if stop() { Err(BuildError::cancelled()) } else { Ok(None) };
    };
    let inner = push(graph, Op::Mesh { mesh: Arc::new(cutter) })?;
    let inner = push(graph, Op::Tag { source: inner, tag })?;
    let node = push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: vec![inner] })?;
    let result = evaluator.mesh(graph, node, Some(stop)).map_err(|e| shell_error(e, t))?;
    let origin = mesh.bounding_box().min;
    let stock = volume(mesh, origin);
    let expected = stock - cavity;
    // Within what the display allows a body of flat faces for rounding (`Mesh::shown_volume`:
    // `FACET_ROUNDING` times its area and its size): what it writes then holds the stock less
    // the slabs. A relative 1e-9 of the stock let a Loft 40 m across, placed 60 m out, miss by
    // 1393 mm3 where the display wrote to a step of 1000 (N-635). Documents reach this bound with
    // the stock built in its own frame (law 1) too (review DF): a Loft of three sections 1e7 mm
    // apart with a 0.05 mm wall leaves a closed body missing nine tenths of the volume the slabs
    // leave, 1800 times the bound (`loft_declines::a_stack_that_misses_its_volume_is_not_kept`),
    // and the 400 m Loft of three sections at 1.37 times.
    let (area, size) = (total_area(&result), result.bounding_box().size().length());
    let right = cavity > 0. && expected > 0. && closed(&result)
        && (volume(&result, origin) - expected).abs() <= crate::digits::FACET_ROUNDING * area * size;
    Ok(right.then_some(node))
}

fn total_area(mesh: &TriMesh) -> f64 {
    (0..mesh.triangle_count()).map(|i| mesh.triangle_area(i)).sum()
}

// A rectangular prism may be opened on any combination of its six faces.
// Prove the box in its own frame: each outward triangle must lie on a
// support plane and each plane must carry the full area of its rectangle.
// In particular a notch, a through-hole or a second island won't do.
fn block_cavity(
    mesh: &TriMesh,
    frame: PlaneFrame,
    open: &[(usize, FacePick)],
    t: f64,
    stop: &dyn Fn() -> bool,
) -> Result<Option<TriMesh>, BuildError> {
    use makepad_csg_math::dvec3;
    let axes = [frame.u, frame.v, frame.n];
    let mut limits = [[f64::INFINITY, f64::NEG_INFINITY]; 3];
    for &index in mesh.triangles.iter().flatten() {
        let p = mesh.vertices[index as usize] - frame.at;
        for (i, axis) in axes.iter().enumerate() {
            let d = p.dot(*axis);
            limits[i][0] = limits[i][0].min(d);
            limits[i][1] = limits[i][1].max(d);
        }
    }
    let span = limits.map(|[lo, hi]| hi - lo);
    let mut areas = [[0.; 2]; 3];
    let mut picked = [[0usize; 2]; 3];
    for (j, tri) in mesh.triangles.iter().enumerate() {
        if stop() { return Err(BuildError::cancelled()); }
        let normal = mesh.triangle_normal(j);
        let Some(i) = axes.iter().position(|&axis| axis.dot(normal).abs() > 1. - 1e-12) else {
            return Ok(None);
        };
        let side = usize::from(axes[i].dot(normal) > 0.);
        if tri.iter().any(|&v| {
            let p = mesh.vertices[v as usize] - frame.at;
            (p.dot(axes[i]) - limits[i][side]).abs() > EPS
        }) {
            return Ok(None);
        }
        areas[i][side] += mesh.triangle_area(j);
        picked[i][side] += open.iter().filter(|(seed, _)| *seed == j).count();
    }
    for i in 0..3 {
        let expected = span[(i + 1) % 3] * span[(i + 2) % 3];
        if expected <= 0. || areas[i].iter().any(|a| (a - expected).abs() > 1e-10 * expected) {
            return Ok(None);
        }
    }
    if picked.iter().flatten().any(|&count| count > 1) {
        return Err(BuildError::new("The same shell opening was picked twice."));
    }
    for i in 0..3 {
        limits[i][0] += if picked[i][0] == 1 { -t } else { t };
        limits[i][1] += if picked[i][1] == 1 { t } else { -t };
        if limits[i][0] >= limits[i][1] {
            return Err(BuildError::new(format!("The {t} mm walls fill the {:.3} mm body.", span[i])));
        }
    }
    let mut tool = makepad_csg_primitives::cube(dvec3(1., 1., 1.), false);
    for p in &mut tool.vertices {
        *p = frame.at + frame.u * limits[0][p.x as usize]
            + frame.v * limits[1][p.y as usize] + frame.n * limits[2][p.z as usize];
    }
    Ok(Some(tool))
}

// Every side of a prism runs parallel to its axis, and all cap triangles
// lie on one of its two ends. This works on the evaluated boolean, including
// through-holes and placements, without guessing from the feature history.
fn prism(
    mesh: &TriMesh,
    open: &[(usize, FacePick)],
    t: f64,
    stop: &dyn Fn() -> bool,
) -> Result<Option<TriMesh>, BuildError> {
    let bb = mesh.bounding_box();
    let center = bb.min + (bb.max - bb.min) * 0.5;
    let Some(first) =
        (0..mesh.triangles.len()).map(|i| mesh.triangle_normal(i)).find(|v| v.is_finite() && v.length_sq() > 0.9)
    else {
        return Ok(None);
    };
    // Either of two nonparallel triangle normals is a cap normal, or both
    // are side normals and their cross product runs along the extrusion.
    let mut axes = vec![first];
    if let Some(other) = (0..mesh.triangles.len())
        .map(|i| mesh.triangle_normal(i))
        .find(|v| v.is_finite() && v.length_sq() > 0.9 && v.dot(first).abs() < 1. - 1e-10)
    {
        let cross = first.cross(other).normalize();
        if open.len() > 1 && first.dot(other).abs() < 1e-10 {
            let frame = PlaneFrame { at: center, u: first, v: cross.cross(first), n: cross };
            if let Some(tool) = block_cavity(mesh, frame, open, t, stop)? {
                return Ok(Some(tool));
            }
        }
        axes.extend([other, cross]);
    }
    for axis in axes {
        let n = [axis.x, axis.y, axis.z];
        if open.iter().any(|(_, p)| dot(p.normal, n).abs() < 1. - 1e-10) {
            continue;
        }
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        let (lo, hi) = mesh
            .triangles
            .iter()
            .flatten()
            .map(|&v| (mesh.vertices[v as usize] - center).dot(axis))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
        if !(0..mesh.triangles.len()).all(|j| {
            let projection = axis.dot(mesh.triangle_normal(j));
            if projection.abs() < 1e-9 {
                return true;
            }
            let (a, b, d) = mesh.triangle_vertices(j);
            let cap = if projection > 0. { hi } else { lo };
            projection.abs() > 1. - 1e-10 && [a, b, d].iter().all(|&v| ((v - center).dot(axis) - cap).abs() < EPS)
        }) {
            continue;
        }
        let mid = (lo + hi) * 0.5;
        let Some(frame) = PlaneFrame::new(center + axis * mid, axis) else {
            continue;
        };
        let regions = section_plane(mesh, &frame);
        let area: f64 = regions.iter().map(Region::area).sum();
        let volume = (0..mesh.triangles.len())
            .map(|i| {
                let (a, b, c) = mesh.triangle_vertices(i);
                (a - center).dot((b - center).cross(c - center))
            })
            .sum::<f64>()
            / 6.;
        if (area * (hi - lo) - volume).abs() > 1e-7 * volume.abs().max(1.) {
            continue;
        }
        let mut cavity = TriMesh::new();
        let picked: Vec<_> = open.iter().map(|(_, p)| {
            let delta = sub(p.point, [frame.at.x, frame.at.y, frame.at.z]);
            let u = dot(delta, [frame.u.x, frame.u.y, frame.u.z]);
            let v = dot(delta, [frame.v.x, frame.v.y, frame.v.z]);
            (dot(p.normal, n), [u, v])
        }).collect();
        let mut matched = 0;
        for r in &regions {
            let Some(s) = r.offset(-t) else { return Ok(None) };
            if s.holes.len() != r.holes.len() || !valid_inset(r, &s, t, stop)? {
                return Ok(None);
            }
            let mut ends = [false; 2];
            for &(direction, uv) in &picked {
                if !r.contains(uv) { continue; }
                let side = usize::from(direction > 0.);
                if ends[side] {
                    return Err(BuildError::new("The same shell opening was picked twice."));
                }
                ends[side] = true;
                matched += 1;
            }
            let bottom = lo - mid + if ends[0] { -t } else { t };
            let top = hi - mid + if ends[1] { t } else { -t };
            let floors = ends.iter().filter(|&&opened| !opened).count() as f64;
            if hi - lo <= floors * t {
                return Err(BuildError::new(format!("The {t} mm walls fill the {:.3} mm body.", hi - lo)));
            }
            let mut tool = makepad_csg_cad::extrude(&[s], top - bottom, 0., false)
                .map_err(|_| BuildError::new(format!("The {t} mm cavity outline could not be filled.")))?;
            tool.clear_normals();
            for v in &mut tool.vertices {
                *v = frame.point([v.x, v.y]) + frame.n * (bottom + v.z);
            }
            cavity.merge(&tool);
        }
        if matched == open.len() {
            return Ok(Some(cavity));
        }
    }
    Ok(None)
}

fn valid_inset(source: &Region, inner: &Region, t: f64, stop: &dyn Fn() -> bool) -> Result<bool, BuildError> {
    // Verify that the platform's mitres really are t from both side planes.
    // A reversed segment or two boundaries crossing is a change of topology.
    let mut edges = Vec::new();
    for (ring_id, (ring, shifted)) in source.loops().zip(inner.loops()).enumerate() {
        for i in 0..ring.len() {
            let j = (i + 1) % ring.len();
            let (a, b, c, d) = (ring[i], ring[j], shifted[i], shifted[j]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            if (dx * (d[0] - c[0]) + dy * (d[1] - c[1])) <= 0.
                || [c, d].iter().any(|v| ((dx * (v[1] - a[1]) - dy * (v[0] - a[0])) / len - t).abs() > EPS)
            {
                return Ok(false);
            }
            edges.push((c, d, ring_id, i, ring.len()));
        }
    }
    for (i, hole) in inner.holes.iter().enumerate() {
        let contains = makepad_csg_cad::region::contains;
        if !contains(&inner.outer, hole[0])
            || inner.holes.iter().enumerate().any(|(j, h)| i != j && contains(h, hole[0]))
        {
            return Ok(false);
        }
    }
    let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    for (i, &(a, b, ring, idx, count)) in edges.iter().enumerate() {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        for &(c, d, other, j, _) in &edges[i + 1..] {
            if ring == other && ((idx + 1) % count == j || (j + 1) % count == idx) {
                continue;
            }
            if (0..2).any(|k| a[k].max(b[k]) < c[k].min(d[k]) - EPS || c[k].max(d[k]) < a[k].min(b[k]) - EPS) {
                continue;
            }
            if orient(a, b, c) * orient(a, b, d) <= 0. && orient(c, d, a) * orient(c, d, b) <= 0. {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// A cavity needs room between its opposing support planes. An opening can
/// remove at most one wall on its side of each span.
pub(crate) fn check_spans(
    mesh: &TriMesh, t: f64, normals: impl Iterator<Item = [f64; 3]> + Clone,
) -> Result<(), BuildError> {
    let bb = mesh.bounding_box();
    let extent = bb.max - bb.min;
    for (axis, span) in [extent.x, extent.y, extent.z].into_iter().enumerate() {
        let walls = [1., -1.].iter().filter(|&&sign| {
            !normals.clone().any(|n| sign * n[axis] > 1e-10)
        }).count();
        if t * walls as f64 >= span {
            return Err(BuildError::new(format!("A {t} mm wall fills the body along a {span:.3} mm span.")));
        }
    }
    Ok(())
}

pub(super) mod verify;

/// What a body built by [`Construction::Direct`] can be off by for where its corners were
/// worked out: once, at the place it is built ([`crate::finish_spread::rounding_at`]; round 3
/// of `shellwalls1` counted four roundings here, N-650).
pub(super) fn placement_spread(body: &TriMesh) -> crate::finish_spread::FinishSpread {
    let b = body.bounding_box();
    let d = crate::finish_spread::standing([b.min.x, b.min.y, b.min.z], [b.max.x, b.max.y, b.max.z]);
    let mut spread = crate::finish_spread::FinishSpread::default();
    spread.rounded(d, crate::finish_spread::area_and_edges(body));
    spread
}

pub(super) enum Construction {
    Direct(NodeId),
    Difference(NodeId),
    Unverified(NodeId),
    Sampled,
}

pub(super) fn check_resolution(solid: &Solid, mesh: &TriMesh, t: f64) -> Result<f64, BuildError> {
    let rounding = direct::rounding(mesh);
    // An L at 5e14 with a 0.05 mm wall lost 36 percent of its area on placement.
    if known_planar(solid) && !direct::resolved(rounding, t) {
        return Err(BuildError::new(format!("The body could not be hollowed with {t} mm walls. Try a thinner wall.")));
    }
    Ok(rounding)
}

pub(super) fn exact_shell(
    graph: &mut Graph,
    evaluator: &mut Evaluator,
    source: NodeId,
    solid: &Solid,
    mesh: &TriMesh,
    stock_rounding: f64,
    t: f64,
    open: &[(usize, FacePick)],
    stop: &dyn Fn() -> bool,
) -> Result<Construction, BuildError> {
    check_spans(mesh, t, open.iter().map(|(_, pick)| pick.normal))?;
    // A curved surface also has a polygonal preview. Keep multi-opening
    // commands on those bodies with the exact kernel as before.
    let supported = known_planar(solid);
    let planar = supported
        || (open.len() > 1 && display_mesh(mesh)?.face_info.iter().all(|f| f.normal.is_some()));
    let loft = flat_loft(solid, mesh, stop);
    if supported || loft == Some(true) {
        // The far refusal of `check_resolution`, for a flat Loft: none stands where it would
        // speak (its sections are sketched within 1e8 mm and a Loft is not placed, N-688 a),
        // and it holds the route to what it can place.
        if !supported && !direct::resolved(stock_rounding, t) {
            return Err(BuildError::new(format!("The body could not be hollowed with {t} mm walls. Try a thinner wall.")));
        }
        if let Some(mut body) = direct::build(mesh, t, open, stop)? {
            body.tags = vec![crate::topology::PLANAR; body.triangle_count()];
            return push(graph, Op::Mesh { mesh: Arc::new(body) }).map(Construction::Direct);
        }
        if stop() { return Err(BuildError::cancelled()); }
        // A displaced stock may already have lost coplanarity before
        // translation (e.g. the many facets of one straight bevel). If the
        // plane and cell builders cannot establish the stock, a local weld
        // cannot recover digits the fallback needs for its plane tests.
        if supported && stock_rounding > direct::PLANE_TOLERANCE {
            return Err(verify::failure());
        }
    }
    if let Some(flat) = loft {
        // A side piece that twists less than the stack's own tolerance is taken for its plane:
        // what that leaves is measured against the faces it was moved from, not claimed exact.
        let tag = if flat { crate::topology::PLANAR } else { crate::topology::offset_wall_tag(t) };
        if let Some(node) = stacked(graph, evaluator, source, mesh, t, open, tag, stop)? {
            return Ok(Construction::Difference(node));
        }
    }
    let prism_tool = if open.len() <= 1 || planar {
        prism(mesh, open, t, stop)?
    } else {
        None
    };
    let mut difference = Construction::Difference as fn(NodeId) -> Construction;
    let (inner, planar) = if let Some(tool) = prism_tool {
        (push(graph, Op::Mesh { mesh: Arc::new(tool) })?, planar)
    } else {
        let mut opened = std::collections::HashSet::new();
        let mut split_cap = false;
        for &(seed, pick) in open {
            if opened.contains(&seed) { return Err(BuildError::new("The same shell opening was picked twice.")); }
            let (patch, coplanar) = aperture::island(mesh, seed, pick, EPS);
            split_cap |= patch.len() != coplanar;
            opened.extend(patch);
        }
        if planar || (open.len() <= 1 && display_mesh(mesh)?.face_info.iter().all(|f| f.normal.is_some())) {
            let nested = supported && solid.any_node(|s| matches!(s, Solid::Shell { .. }));
            let inner = match mitres::cutter(mesh, t, &opened, stop) {
                Some(mitres::Offset::Cavity(cavity)) => push(graph, Op::Mesh { mesh: Arc::new(cavity) })?,
                offset => {
                    if stop() { return Err(BuildError::cancelled()); }
                    if offset.is_none() {
                        // Behind a decline of the cutter on a Loft joined anew stands the sampled
                        // route, and nothing else (N-728 (c) 3, N-748). The erosion is not the
                        // planes' offset there: at a V-notch of a Loft of three sections it
                        // clipped the notch's mitre, and 22 of 25 such Shells were written outside
                        // their doubt, two outside their step (review DF: 22230.823 for 23318.927).
                        // A Loft built as before is a flat body like any other (law M).
                        if !supported && solid.any_node(|s| matches!(s, Solid::Loft { sections } if crate::sections::joined_anew(sections, stop))) {
                            if open.len() > 1 {
                                // The sampled route opens one face (`Construction::Sampled`).
                                return Err(BuildError::new("This loft's multi-opening shell needs the exact kernel."));
                            }
                            return Ok(Construction::Sampled);
                        }
                        // Far from the origin even a convex bevel can lose coplanarity.
                        // Keep the existing placement and closure diagnostics there,
                        // but never release an unverified erosion if they pass.
                        let b = mesh.bounding_box();
                        let rounding = crate::finish_spread::standing(
                            [b.min.x, b.min.y, b.min.z], [b.max.x, b.max.y, b.max.z],
                        );
                        if rounding <= EPS { return Err(unverified_corners()); }
                        difference = Construction::Unverified;
                    }
                    wall_layers(graph, evaluator, source, mesh, t, &opened, nested, stop)?
                }
            };
            (inner, true)
        } else if split_cap {
            return Err(BuildError::new("The picked flat region cannot be opened on its own on this body."));
        } else {
            return Ok(Construction::Sampled);
        }
    };
    // A curved body's cavity is the prism of its facets moved in by the wall: tagged with the
    // wall, so that the volume measures it against them (`display::cavity_walls`).
    let tag = if planar { crate::topology::PLANAR } else { crate::topology::offset_wall_tag(t) };
    let inner = push(graph, Op::Tag { source: inner, tag })?;
    push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: vec![inner] }).map(difference)
}

pub(super) fn unverified_corners() -> BuildError {
    BuildError::new("The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners.")
}

// For changes of topology, erode by a convex polyhedron tangent to the faces.
// Its sweep over a boundary triangle is the hull of its three translated
// copies. Subtracting these sweeps leaves the cavity, including where narrow
// branches vanish or a growing hole splits it into separate chambers.
fn wall_layers(
    graph: &mut Graph,
    evaluator: &mut Evaluator,
    source: NodeId,
    mesh: &TriMesh,
    t: f64,
    opened: &std::collections::HashSet<usize>,
    nested: bool,
    stop: &dyn Fn() -> bool,
) -> Result<NodeId, BuildError> {
    // Polar dual: each face of the hull of the unit normals gives one
    // intersection of the tangent planes. Its outward normal divided by its
    // distance from the origin is that corner of the unit offset polyhedron.
    let mut normals = Vec::new();
    for i in 0..mesh.triangles.len() {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        let v = mesh.triangle_normal(i);
        let n = [v.x, v.y, v.z];
        if v.is_finite() && v.length_sq() > 0.9 && !normals.iter().any(|&a| dot(a, n) > 1. - 1e-12) {
            normals.extend([n, n.map(|x| -x)]);
        }
    }
    let dual = push(graph, Op::Hull { points: normals })?;
    let hull = evaluator.mesh(graph, dual, Some(stop)).map_err(|e| shell_error(e, t))?;
    let mut offsets = Vec::new();
    for i in 0..hull.triangles.len() {
        let n = hull.triangle_normal(i);
        let d = hull.triangle_vertices(i).0.dot(n);
        if !(d > 0.) {
            return Err(BuildError::new(format!("The face planes cannot enclose a {t} mm cavity.")));
        }
        let corner = n * (t / d);
        if !offsets.iter().any(|p| corner.distance(*p) < EPS) {
            offsets.push(corner);
        }
    }
    let mut tools = Vec::new();
    for i in 0..mesh.triangles.len() {
        if stop() {
            return Err(BuildError::new("Build cancelled."));
        }
        let (a, b, c) = mesh.triangle_vertices(i);
        if opened.contains(&i) {
            continue;
        }
        let mut points = Vec::new();
        for v in [a, b, c] {
            for &o in &offsets {
                let p = v + o;
                points.push([p.x, p.y, p.z]);
            }
        }
        tools.push(push(graph, Op::Hull { points })?);
    }
    let erode = |graph: &mut Graph, tools| {
        push(graph, Op::Boolean { mode: BoolMode::Difference, a: source, b: tools })
    };
    if !nested {
        return erode(graph, tools);
    }

    // An earlier Shell may have rebuilt the stock from planes, splitting
    // a rim into many triangles. Subtracting overlapping sweeps in that
    // order can leave an open cutter. The union of the sweeps is order
    // independent, so try the reverse once. Only use a closed cutter.
    // The resulting shell still goes through V5.
    let reverse = tools.iter().rev().copied().collect();
    for order in [tools, reverse] {
        let cutter = erode(graph, order)?;
        let mesh = evaluator.mesh(graph, cutter, Some(stop)).map_err(|e| shell_error(e, t))?;
        if closed(&mesh) {
            return Ok(cutter);
        }
    }
    Err(verify::failure())
}

pub(super) fn shell_error(e: makepad_csg_graph::Failure, t: f64) -> BuildError {
    if e.message == "cancelled" {
        return BuildError::new("Build cancelled.");
    }
    BuildError::new(format!("The body could not be hollowed with {t} mm walls. Try a thinner wall."))
}

// For convex primitives the inward half-spaces bound the cavity. Test them
// before offsetting: a kernel can trim crossed offset planes into a solid again.
pub(crate) fn check_cavity(mut source: &Solid, thickness: f64, open: &[FacePick]) -> Result<(), BuildError> {
    // Both evaluators enter here. A wall outside the verified range
    // cannot be rescued by falling back to a mesh (N-443).
    if !crate::exact::supported_length(thickness) {
        return Err(BuildError::new(format!(
            "A Shell wall must be 0.05 to 100000 mm. This wall is {thickness} mm."
        )));
    }
    let mut normals = open.iter().copied().map(crate::finish::normal).collect::<Result<Vec<_>, _>>()?;
    loop {
        match source {
            Solid::Tagged { solid, .. } => source = solid,
            Solid::Placed { solid, rotation, .. } => {
                let m = crate::placement_matrix([0.; 3], *rotation);
                for n in &mut normals { *n = std::array::from_fn(|i| (0..3).map(|j| m[j][i]*n[j]).sum()); }
                source = solid;
            }
            _ => break,
        }
    }
    let cap = |axis: usize, sign: f64| normals.iter().any(|n| sign*n[axis] > 1.-1e-8);
    let closed = match *source {
        Solid::Box { size } => (0..3).any(|i| {
            let walls = [1., -1.].iter().filter(|&&s| !cap(i, s)).count() as f64;
            size[i] <= thickness * walls
        }),
        Solid::Extrude { plane, height, .. } => {
            let axis = crate::plane_axes(plane).2;
            let walls = [1., -1.].iter().filter(|&&s| {
                !normals.iter().any(|&n| s * dot(axis, n) > 1e-10)
            }).count();
            height.abs() <= thickness * walls as f64
        }
        Solid::Cylinder { radius, top_radius, height } => {
            let bottom = if cap(1, -1.) { 0. } else { thickness };
            let top = height - if cap(1, 1.) { 0. } else { thickness };
            let slope = (top_radius-radius)/height;
            let widest = radius + (slope*bottom).max(slope*top);
            top <= bottom || widest <= thickness * slope.hypot(1.)
        }
        _ => false,
    };
    if closed { Err(BuildError::new("The wall is too thick to leave a cavity. Reduce its thickness.")) } else { Ok(()) }
}

mod closure;
pub(crate) use closure::closed;

// Compare in the same local frame. Compensate the tetrahedron sum so
// a change of triangulation alone cannot masquerade as a small cavity.
fn volume(mesh: &TriMesh, origin: makepad_csg_math::Vec3d) -> f64 {
    let mut total = 0.;
    let mut carry = 0.;
    for tri in &mesh.triangles {
        let [a, b, c] = tri.map(|i| mesh.vertices[i as usize] - origin);
        let part = a.dot((b - a).cross(c - a)) - carry;
        let next = total + part;
        carry = (next - total) - part;
        total = next;
    }
    total / 6.
}

pub(super) const NOT_CLOSED: &str =
    "The shell walls do not close. Change the thickness or choose another opening.";

// Only after closure and the opening check. A closed, covered shell
// may still have removed material in a sealed cavity.
pub(super) fn check_volume(source: &TriMesh, shell: &TriMesh) -> Result<(), BuildError> {
    let origin = source.bounding_box().min;
    let stock = volume(source, origin);
    let material = volume(shell, origin);
    // Match the exact Shell's minimum evidence of material removed.
    // A few ulps between two readings of the stock establish no cavity.
    if material > 0. && stock - material > stock * 1e-10 { return Ok(()); }
    Err(verify::failure())
}

#[cfg(test)]
mod seams;
