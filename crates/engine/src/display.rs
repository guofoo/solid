//! Kernel triangles in, display [`Mesh`] out: creased normals, sharp edges, bounds and mass properties.

mod faces;

use crate::{BuildError, EdgeInfo, Mesh};
use faces::faces;
use crate::topology::{edge_key, sharp_chains, weld_key};
use makepad_csg_mesh::mesh::TriMesh;
use std::collections::{HashMap, HashSet};

type V = [f64; 3];

/// Faces that meet at more than this many degrees form a crease: the shading breaks there and the
/// edge is drawn as an outline.
pub(crate) const CREASE_DEG: f64 = 30.0;

/// The display mesh of a closed, outward-facing triangle mesh.
pub(crate) fn display_mesh(source: &TriMesh) -> Result<Mesh, BuildError> {
    display_mesh_with_box(source, None)
}

pub(crate) fn display_mesh_with_box(source: &TriMesh, native_box: Option<&TriMesh>) -> Result<Mesh, BuildError> {
    display_vertices(source, native_box, false)
}

pub(crate) fn exact_vertices(source: &TriMesh) -> Result<Mesh, BuildError> {
    display_vertices(source, None, true)
}

fn display_vertices(source: &TriMesh, native_box: Option<&TriMesh>, exact: bool) -> Result<Mesh, BuildError> {
    // Vertices at the same place become one, so faces that touch are neighbours even when the
    // kernel gave each its own copy of a corner.
    let mut ids: HashMap<[u64; 3], u32> = HashMap::new();
    let mut points: Vec<V> = Vec::new();
    let mut welded = Vec::with_capacity(source.vertices.len());
    for p in &source.vertices {
        // Adding 0.0 turns -0.0 into 0.0, so the two compare as the same place.
        let p = [p.x + 0.0, p.y + 0.0, p.z + 0.0];
        if !p.iter().all(|c| c.is_finite()) {
            return Err(BuildError::new("A corner of the body has an invalid position."));
        }
        welded.push(*ids.entry(p.map(f64::to_bits)).or_insert_with(|| {
            points.push(p);
            points.len() as u32 - 1
        }));
    }

    // Triangles over the welded points, without those that collapsed to a line or a point.
    // `origin` is each one's place in `source`, for its exact normals.
    let mut triangles: Vec<[u32; 3]> = Vec::with_capacity(source.triangles.len());
    let mut origin: Vec<usize> = Vec::with_capacity(source.triangles.len());
    for (i, t) in source.triangles.iter().enumerate() {
        if t.iter().any(|&v| v as usize >= welded.len()) {
            return Err(BuildError::new("A face of the body is missing a corner."));
        }
        let t = t.map(|v| welded[v as usize]);
        if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] {
            triangles.push(t);
            origin.push(i);
        }
    }
    if triangles.is_empty() {
        return Err(BuildError::new("the solid is empty"));
    }

    // Three normals per triangle: the kernel's own when it has them, else worked out here.
    let mut normals: Vec<V> = match exact_normals(source) {
        Some(exact) => origin.iter().flat_map(|&i| [exact[i * 3], exact[i * 3 + 1], exact[i * 3 + 2]]).collect(),
        None => smooth_normals(&points, &triangles),
    };

    for (i, corners) in origin.iter().zip(normals.chunks_exact_mut(3)) {
        if !exact && source.tag(*i) == crate::topology::PLANAR {
            let n = source.triangle_normal(*i);
            if n.is_finite() && n.length_sq() > 0.9 {
                corners.fill([n.x, n.y, n.z]);
            }
        }
    }

    // One display vertex per (point, normal): a point on a crease is split, one in a smooth
    // region is shared.
    let mut mesh = Mesh {
        exact,
        chamfer_unmeasured: 0,
        projected_miss: 0.,
        item_frames: Default::default(),
        approximation: Default::default(), named_root:None, sketch_frame:None, face_names: vec![], edge_names: vec![], sketch_face_fill: Default::default(), incomplete_reference_faces: Default::default(), sketch_error: None, sketch_edges: Default::default(), sketch_geometry: None, edge_pattern_axes: vec![], referenced_revolves: vec![], measure_trims: Default::default(), part_edges: vec![], makers: None, straight_edges: vec![], straight_segments: vec![], tangent_runs: vec![], round_edges: vec![], surface_axes: Default::default(), round_faces: vec![], quadric: vec![], captured: vec![], resolved: vec![], hole_command_input: None, repaired_hole_entry: None,
        exact_bounds: None, facet_bounds: [[0.; 3]; 2],
        face_boundaries: Vec::new(),
        cylinder_frames: Vec::new(),
        extrusion_next_faces: Default::default(),
        hole_row: None, hole_counts: Vec::new(), finish_runs: Vec::new(), combination: None, left_out: Vec::new(), unheld_ends: Vec::new(),
        tessellated_volume: None,
        source_positions: Vec::new(),
        positions: Vec::new(),
        normals: Vec::new(),
        indices: Vec::with_capacity(triangles.len() * 3),
        edges: Vec::new(),
        edge_info: Vec::new(),
        edge_of: Vec::new(),
        face_info: Vec::new(),
        face_of: Vec::new(),
        min: [f32::INFINITY; 3],
        max: [f32::NEG_INFINITY; 3],
        volume: 0.0,
        area: 0.0,
        centre: [0.0; 3],
        facets: None,
        fitted: Default::default(),
        lost_display_facets: triangles.iter().any(|t| {
            let before = t.map(|i| points[i as usize]);
            let after = before.map(|p| p.map(|v| (v as f32) as f64));
            let area = |[a, b, c]: [V; 3]| cross(sub(b, a), sub(c, a));
            area(after) == [0.; 3] && area(before) != [0.; 3]
        }),
    };
    let mut vertices: HashMap<(u32, [u32; 3]), u32> = HashMap::new();
    let mut exact_min = [f64::INFINITY; 3];
    let mut exact_max = [f64::NEG_INFINITY; 3];
    for (&point, normal) in triangles.iter().flatten().zip(&normals) {
        let normal = normal.map(|c| c as f32 + 0.0);
        let index = *vertices.entry((point, normal.map(f32::to_bits))).or_insert_with(|| {
            let p = points[point as usize];
            for i in 0..3 {
                exact_min[i] = exact_min[i].min(p[i]);
                exact_max[i] = exact_max[i].max(p[i]);
            }
            mesh.source_positions.push(p);
            mesh.positions.push(p.map(|c| c as f32));
            mesh.normals.push(normal);
            mesh.positions.len() as u32 - 1
        });
        mesh.indices.push(index);
    }

    mesh.facet_bounds = [exact_min, exact_max];
    for p in &mesh.positions {
        for axis in 0..3 {
            mesh.min[axis] = mesh.min[axis].min(p[axis]);
            mesh.max[axis] = mesh.max[axis].max(p[axis]);
        }
    }
    if !mesh.min.iter().chain(&mesh.max).all(|c| c.is_finite()) {
        return Err(BuildError::new("the solid is too large to display. Scale it down and try again."));
    }

    mesh.lost_display_facets |= (0..3).any(|i| crate::stl::distorted(
        exact_max[i] - exact_min[i], f64::from(mesh.max[i]) - f64::from(mesh.min[i])));

    if exact {
        mesh.tessellated_volume = Some(mass_properties(&points, &triangles).0);
        mesh.face_of = origin.iter().map(|&i| source.tags[i]).collect();
        return Ok(mesh);
    }

    let mut sharp = HashSet::new();
    for chain in sharp_chains(source, native_box.is_some()) {
        let length = chain.length();
        let mut left = length * 0.5;
        let mut middle = None;
        let id = mesh.edge_info.len() as u32;
        for (a, b) in
            chain.points.iter().zip(chain.points.iter().cycle().skip(1)).take(chain.segment_normals.len())
        {
            let d = a.distance(*b);
            if middle.is_none() && left <= d {
                let p = a.lerp(*b, left / d);
                middle = Some([p.x, p.y, p.z]);
            }
            left -= d;
            let ends = [[a.x, a.y, a.z], [b.x, b.y, b.z]];
            sharp.insert(edge_key(ends.map(weld_key)));
            mesh.edges.push(ends.map(|p| p.map(|v| v as f32)));
            mesh.edge_of.push(id);
        }
        let middle = middle.ok_or_else(|| BuildError::new("A sharp edge has no measurable length."))?;
        mesh.edge_info.push(EdgeInfo { length, middle, closed: chain.closed });
    }
    (mesh.face_of, mesh.face_info) = faces(&points, &triangles, &sharp, &origin, source, native_box);
    (mesh.volume, mesh.area, mesh.centre) = mass_properties(&points, &triangles);
    // A triangle of a face found flat stands off nothing, whatever its corner normals: where a
    // fillet meets a flat face tangent, the corners they share take a normal averaged over both.
    let planar: Vec<bool> = mesh.face_of.iter().map(|&f| mesh.face_info.get(f as usize).is_some_and(|f| f.normal.is_some())).collect();
        // A Shell's cavity that the kernel made on a grid: the wall it was hollowed by, per triangle.
    let wall: Vec<f64> = origin.iter().map(|&i| crate::topology::cavity_wall(source.tag(i))).collect();
    let mut facets = facet_shortfall(&points, &triangles, &normals, &planar, &wall, mesh.facet_bounds);
    let length = |a: V, b: V| sub(b, a).iter().map(|x| x * x).sum::<f64>().sqrt();
    facets.edges = triangles.iter().map(|t| {
        let [a, b, c] = t.map(|i| points[i as usize]);
        length(a, b) + length(b, c) + length(c, a)
    }).sum();
    mesh.facets = Some(facets);
    Ok(mesh)
}

/// How far the facets of a body built from triangles fall short of the round faces they stand
/// for (N-088), from the triangles and their corner normals alone.
///
/// A facet's corners lie on the surface and its corner normals are the surface's there (the
/// kernel's own, or the average round the corner, which on a turn cut evenly is the same). Over a
/// facet the surface is a quadratic whose height above the facet is zero at the corners, so it is
/// `1/2 sum λi λj II(e_ij)` over the three edges, where `II(e) = (n_j - n_i) . (p_j - p_i)` is how
/// far the normals turn along the edge. Its mean over the facet (the mean of `λi λj` is 1/12) is
/// `sum II / 24`: positive where the surface bulges out of the body, negative in a bore. For a
/// facet across a turn of θ on a radius r that is `r^2 θ^3 / 12` per unit length, the circular
/// segment. The surface's slope over the facet is the tilt `t_i` of each corner's normal from the
/// facet's, linear in between, so the area it adds, half the mean square slope times the area,
/// is at most `A/2 max |t_i|^2`: half of that is added, and all of it is its error (a sphere's
/// facets, measured, fall short by nearly all of it). A flat facet, whose corner normals are its own, adds nothing.
fn facet_shortfall(points: &[V], triangles: &[[u32; 3]], normals: &[V], planar: &[bool], wall: &[f64], bounds: [V; 2]) -> crate::digits::Facets {
    // A triangle in the plane of a flat face it borders is flat too, though it was counted in
    // the round face beside it (a sliver along a fillet's tangent line): grown edge by edge.
    let mut planar = planar.to_vec();
    planar.resize(triangles.len(), false);
    {
        let facet = |t: usize| { let p = triangles[t].map(|i| points[i as usize]); unit(cross(sub(p[1], p[0]), sub(p[2], p[0]))) };
        let mut by_edge: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for (t, tri) in triangles.iter().enumerate() {
            for k in 0..3 { let (a, b) = (tri[k], tri[(k + 1) % 3]); by_edge.entry((a.min(b), a.max(b))).or_default().push(t); }
        }
        loop {
            let mut grown = false;
            for t in 0..triangles.len() {
                if planar[t] { continue; }
                let Some(own) = facet(t) else { continue };
                let tri = triangles[t];
                let beside_flat = (0..3).any(|k| {
                    let (a, b) = (tri[k], tri[(k + 1) % 3]);
                    by_edge.get(&(a.min(b), a.max(b))).is_some_and(|ts| ts.iter().any(|&o| o != t && planar[o] && facet(o).is_some_and(|n| dot(n, own) > 1. - 1e-10)))
                });
                if beside_flat { planar[t] = true; grown = true; }
            }
            if !grown { break; }
        }
    }
    let planar = &planar[..];
    let mut f = crate::digits::Facets::default();
    // A cut can end on a chord. The cut pieces' neighbours then
    // tell us little about the original chord. Keep at least the
    // normal estimate up to a full five-degree facet of body radius.
    let diagonal = sub(bounds[1], bounds[0]);
    let chord_sag = dot(diagonal, diagonal).sqrt()
        * (1. - (std::f64::consts::PI / f64::from(crate::mesh_engine::ROUND_SEGMENTS)).cos());
    let corner = |t: usize| -> ([V; 3], [V; 3]) { (triangles[t].map(|i| points[i as usize]), std::array::from_fn(|i| normals[t * 3 + i])) };
    let own = |p: &[V; 3]| unit(cross(sub(p[1], p[0]), sub(p[2], p[0])));
    let flat = |t: usize| {
        let (p, n) = corner(t);
        planar.get(t).copied().unwrap_or(false) || own(&p).is_some_and(|o| n.iter().all(|n| dot(*n, o) > 1. - 1e-12))
    };
    // A tip: a point where more than two smooth sheets meet (a cone's point, which has a normal
    // per facet round it). Its corner normal is no surface's, so along an edge from a tip the
    // surface is taken to turn as little as it does at the edge's other end: not at all.
    let mut sheets: HashMap<u32, Vec<[u64; 3]>> = HashMap::new();
    for t in (0..triangles.len()).filter(|&t| !flat(t)) {
        for k in 0..3 {
            let bits = normals[t * 3 + k].map(f64::to_bits);
            let seen = sheets.entry(triangles[t][k]).or_default();
            if !seen.contains(&bits) { seen.push(bits); }
        }
    }
    let tip = |point: u32| sheets.get(&point).is_some_and(|s| s.len() > 2);
    // How far the normals turn along an edge, II(e) = (n_j - n_i) . (p_j - p_i).
    let turn = |t: usize, p: &[V; 3], n: &[V; 3], i: usize, j: usize| {
        if tip(triangles[t][i]) || tip(triangles[t][j]) { 0. } else { dot(sub(n[j], n[i]), sub(p[j], p[i])) }
    };
    let mut beside: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (t, tri) in triangles.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            beside.entry((a.min(b), a.max(b))).or_default().push(t);
        }
    }
    // The facets round each point, and round the points within a hundred-thousandth of the
    // body's size of it: a round face built from triangles can leave a crack of slivers between
    // two rows of its facets (a fillet's, 2e-4 mm wide on a body of 54), whose points then have
    // no facet of the next row round them.
    let mut round: HashMap<u32, Vec<usize>> = HashMap::new();
    for (t, tri) in triangles.iter().enumerate() {
        for &c in tri { round.entry(c).or_default().push(t); }
    }
    let near = {
        let (lo, hi) = points.iter().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| (std::array::from_fn(|k| lo[k].min(p[k])), std::array::from_fn(|k| hi[k].max(p[k]))));
        let size = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();
        let gap = 1e-5 * size;
        let cell = |p: &V| p.map(|v| (v / gap).floor() as i64);
        let mut cells: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
        for c in round.keys() { cells.entry(cell(&points[*c as usize])).or_default().push(*c); }
        let mut near: HashMap<u32, Vec<usize>> = HashMap::new();
        if gap > 0. && gap.is_finite() {
            for &c in round.keys() {
                let [x, y, z] = cell(&points[c as usize]);
                let mut ring = Vec::new();
                for d in 0..27i64 {
                    for &o in cells.get(&[x + d % 3 - 1, y + d / 3 % 3 - 1, z + d / 9 - 1]).into_iter().flatten() {
                        let gone = sub(points[o as usize], points[c as usize]);
                        if dot(gone, gone) <= gap * gap { ring.extend(round[&o].iter().copied()); }
                    }
                }
                ring.sort_unstable();
                ring.dedup();
                near.insert(c, ring);
            }
        }
        near
    };
    // A Shell's cavity: the area of it that repeats each facet outside it, and how far it lies
    // from where the wall puts it.
    let (repeated, repeated_wall, walls) = cavity_walls(points, triangles, wall);
    f.walls = walls;
    // A displaced cavity patch of area A can account for as much
    // as A * wall of unexplained volume. Count wholly unmatched
    // patches in full and the measured share of the others.
    if let Some(t) = wall.iter().copied().filter(|t| *t > 0.).reduce(f64::min) {
        f.area_size += (walls.offset.abs() + walls.spread) / t;
    }
    let walled = |t: usize| wall.get(t).is_some_and(|w| *w > 0.);
    for t in 0..triangles.len() {
        if planar.get(t).copied().unwrap_or(false) || walled(t) { continue; }
        let (p, n) = corner(t);
        let twice = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        let Some(facet) = unit(twice) else { continue };
        let area = dot(twice, twice).sqrt() / 2.;
        let turns = [(0, 1), (1, 2), (2, 0)].map(|(i, j)| turn(t, &p, &n, i, j));
        let tilt = n.map(|n| { let along = dot(n, facet); [n[0] - along * facet[0], n[1] - along * facet[1], n[2] - along * facet[2]] });
        let volume = area * turns.iter().sum::<f64>() / 24.;
        // The stretch lies between none and half the area times the steepest tilt squared.
        let stretch = area / 2. * tilt.iter().map(|t| dot(*t, *t)).fold(0., f64::max);
        let mut added_area = stretch / 2.;
        let mut unsure = stretch;
        let mut segments = 0.;
        // A flat face beside a round one ends on the round face's chords, not on its curve: it
        // misses the circular segment the round face bulges by along that edge, L II / 12, seen
        // in its own plane (divided by the sine between the two faces).
        if turns.iter().any(|t| *t != 0.) {
            for (k, &(i, j)) in [(0usize, 1usize), (1, 2), (2, 0)].iter().enumerate() {
                let (a, b) = (triangles[t][i], triangles[t][j]);
                let Some(others) = beside.get(&(a.min(b), a.max(b))) else { continue };
                let Some(&other) = others.iter().find(|&&o| o != t && flat(o)) else { continue };
                let (q, _) = corner(other);
                let Some(third) = q.iter().find(|x| **x != p[i] && **x != p[j]) else { continue };
                let along = unit(sub(p[j], p[i])).unwrap_or([0.; 3]);
                let inward = sub(*third, p[i]);
                let inward = sub(inward, along.map(|v| v * dot(inward, along)));
                let Some(outward) = unit(inward.map(|v| -v)) else { continue };
                let length = dot(sub(p[j], p[i]), sub(p[j], p[i])).sqrt();
                let segment = length * turns[k] / 12.;
                let sine = dot(outward, facet);
                if sine > 0.25 {
                    added_area += segment / sine;
                    segments += (segment / sine).abs();
                } else {
                    unsure += (segment / 0.25).abs();
                }
            }
        }
        if !(volume.is_finite() && added_area.is_finite() && unsure.is_finite()) { continue; }
        let middle = [0, 1, 2].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.);
        // The most the surface can stand off this facet: the sagitta of the chord it lies on,
        // r (1 - cos a), with a the steepest corner tilt and r the radius the corner normals
        // show across the turn where they turn the most (a chord's length over that angle). A cut can
        // split a facet with corners on its chord rather than on the surface: this holds for
        // the piece as for the whole facet, where the estimate above does not.
        let (mut radius, mut widest) = (0f64, 1e-9);
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            if tip(triangles[t][i]) || tip(triangles[t][j]) { continue; }
            let dn = sub(n[j], n[i]);
            let angle = dot(dn, dn).sqrt();
            // The radius along the edge whose normals turn the most: the most curved way.
            if angle > widest {
                widest = angle;
                radius = (dot(sub(p[j], p[i]), dn) / angle).abs() / angle;
            }
        }
        let steepest = tilt.iter().map(|t| dot(*t, *t)).fold(0., f64::max).sqrt().min(1.);
        let sag = radius * (1. - (1. - steepest * steepest).sqrt());
        let standoff = area * sag;
        // What the facets beside it say: the surface bends across an edge by the angle between
        // the two facets, so over the narrower of them it stands off at most its width times
        // that angle over 8, across each of its edges, summed so that a surface curved both ways
        // (a ball) is not cut short. Corner normals averaged across a region the triangle only
        // reaches into (a long sliver from a fillet to the corner where three meet) can claim
        // more (review L: a box with every edge filleted read 855 mm3 over).
        let mut bend = 0f64;
        for k in 0..3 {
            let (a, b) = (triangles[t][k], triangles[t][(k + 1) % 3]);
            let length = dot(sub(points[b as usize], points[a as usize]), sub(points[b as usize], points[a as usize])).sqrt();
            if length <= 0. { continue; }
            for &o in beside.get(&(a.min(b), a.max(b))).into_iter().flatten().filter(|&&o| o != t) {
                let (q, _) = corner(o);
                let twice_o = cross(sub(q[1], q[0]), sub(q[2], q[0]));
                let Some(other) = unit(twice_o) else { continue };
                let angle = dot(facet, other).clamp(-1., 1.).acos();
                let width = (2. * area / length).min(dot(twice_o, twice_o).sqrt() / length);
                bend += width * angle / 8.;
            }
        }
        let most = area * bend;
        // Where the corner normals claim more than the facets show, the estimate is not trusted
        // (`FacetSide::doubt`); neither it nor the standoff is cut to what the facets show, for
        // what they show is not a bound either: a sliver beside a facet takes the bend across
        // their edge with its own width (review of digits4: a box with one edge filleted 5 was
        // held to 0.43 where its facets fall 0.89 short).
        let doubted = volume.abs() > most;
        // The most the facet stands off by what the facets round its corners show (of any face:
        // a flat face meets a fillet tangent, and the normal where they meet is the flat face's),
        // whatever its corner normals say (they can be the middle of the next turn, not the
        // surface's: a fillet's facets beside slivers). The surface's normal at a corner lies
        // among those of the facets round it, so its tangent plane there leans off the facet by
        // no more than theirs do, and a surface curved one way stays between the facet and that
        // plane: at a point x of the facet, within min over corners c of max over the facets o
        // round c of |(x - c) . tilt(o)| (tilt: how o's normal leans in the facet's plane, as a
        // slope). Its mean over the facet, sampled, times the area. A face bulges out where the
        // normals round it turn away from it, into the body where they turn towards it. Neither
        // a tip (the facets round a cone's point face every way) nor a crease (a turn of more
        // than [`CREASE_DEG`], where two round faces cross) is the surface turning.
        let mut convex = 0f64;
        let mut leans: Vec<(V, Vec<V>)> = Vec::with_capacity(3);
        for (k, &c) in triangles[t].iter().enumerate() {
            if tip(c) { continue; }
            let mut slopes = Vec::new();
            for &o in near.get(&c).or(round.get(&c)).into_iter().flatten() {
                if o == t { continue; }
                let (q, _) = corner(o);
                let Some(other) = own(&q) else { continue };
                let cos = dot(facet, other);
                if cos < CREASE_DEG.to_radians().cos() { continue; }
                let turned = sub(other, facet);
                slopes.push(sub(other, facet.map(|v| v * cos)).map(|v| v / cos));
                let there = [0, 1, 2].map(|k| (q[0][k] + q[1][k] + q[2][k]) / 3.);
                convex += dot(turned, sub(there, middle));
            }
            // A corner with no facet round it that turns smoothly from this one tells nothing.
            if !slopes.is_empty() { leans.push((p[k], slopes)); }
        }
        // On a sliver, nearly equal normals along the long edge can
        // imply an enormous radius for the turn across the short one.
        // From each corner the largest departure allowed by its tangent
        // planes occurs at a vertex (each slope is linear). The tightest
        // of these envelopes also bounds the sag over the whole facet.
        let reach = leans.iter().map(|(corner, slopes)| {
            slopes.iter().flat_map(|s| p.iter().map(move |v| dot(sub(*v, *corner), *s).abs())).fold(0., f64::max)
        }).fold(sag, f64::min).max(sag.min(chord_sag));
        // Only a facet that can reach a supporting plane can move it.
        // Project its sag onto each axis and credit the gap to the plane.
        for axis in 0..3 {
            let gap = p.iter().map(|v| (bounds[1][axis] - v[axis]).min(v[axis] - bounds[0][axis]))
                .fold(f64::INFINITY, f64::min);
            f.sag[axis] = f.sag[axis].max(reach * facet[axis].abs() - gap);
        }
        const SAMPLES: usize = 8;
        let (mut sum, mut count) = (0f64, 0usize);
        for i in 0..=SAMPLES {
            for j in 0..=SAMPLES - i {
                let (u, v) = (i as f64 / SAMPLES as f64, j as f64 / SAMPLES as f64);
                let x = [0, 1, 2].map(|k| p[0][k] * (1. - u - v) + p[1][k] * u + p[2][k] * v);
                let h = leans.iter().map(|(c, slopes)| { let d = sub(x, *c); slopes.iter().map(|s| dot(d, *s).abs()).fold(0., f64::max) }).fold(f64::INFINITY, f64::min);
                if h.is_finite() { sum += h; count += 1; }
            }
        }
        let held = if count > 0 { area * sum / count as f64 } else { 0. };
        let held = if held.is_finite() { held } else { 0. };
        let bulges = if convex < 0. { 1 } else { 0 };
        // What the cavity repeats of this facet it takes back: only the rest of its area counts,
        // and where the cavity repeats more than all of it (offset from a bore), the other way.
        let share = 1. - repeated.get(t).copied().unwrap_or(0.) / area;
        // The cavity moved in from a facet that leans off the surface by a lies off the true
        // inner surface by more than the facet does: by up to the wall times (1 / cos a - 1),
        // about a^2 / 2 (a cylinder's: the wall times (pi / n)^2 / 6 on average), with a no more
        // than the facets round it lean (review K of digits4: the shelled cylinders).
        let steep = leans.iter().flat_map(|(_, s)| s.iter()).map(|s| dot(*s, *s)).fold(0., f64::max);
        let beyond = repeated_wall.get(t).copied().unwrap_or(0.) * steep / 2.;
        if beyond.is_finite() && beyond > 0. {
            if bulges == 0 { f.walls.offset += beyond / 2.; f.walls.spread += beyond / 2.; } else { f.walls.spread += beyond; }
        }
        let (volume, standoff, held) = (volume * share.abs(), standoff * share.abs(), held * share.abs());
        let flip = |side: usize| if share < 0. { 1 - side } else { side };
        let volume = if share < 0. { -volume } else { volume };
        let bulges = flip(bulges);
        if doubted {
            // Its corner normals are not trusted: it falls short by up to the most of the three.
            f.sides[bulges].doubt += standoff.max(held).max(volume.abs());
        } else {
            f.sides[bulges].held += held;
            let side = if volume < 0. { 1 } else { 0 };
            f.sides[side].volume += volume;
            f.sides[side].standoff += standoff;
            for k in 0..3 { f.sides[side].moment[k] += volume * middle[k]; }
        }
        f.area += added_area;
        f.area_size += crate::digits::FACET_SPREAD * segments + unsure;
    }
    f
}

/// A Shell's cavity (review K of digits4: a ball shelled 0.3 was written "about 380" for
/// 365.794) is not cut from a surface of its own: the kernel moved the facets outside it in by
/// the wall (on a grid, or exactly for a prism), so it falls short of the true inner surface by
/// what those facets fall short of the true outer one, and lies off it by how far it was put.
/// Each of its triangles is measured against the facet it was moved from (the nearest facet
/// outside it that faces the other way): its corners' distance to it, less the wall, is
/// material it has too much of; and its area, given to that facet, is the part of the facet's
/// shortfall it repeats. Returns that area per facet, the same times the wall, and the material
/// with how far it can be off.
fn cavity_walls(points: &[V], triangles: &[[u32; 3]], wall: &[f64]) -> (Vec<f64>, Vec<f64>, crate::digits::Walls) {
    let mut repeated = vec![0.; triangles.len()];
    let mut repeated_wall = vec![0.; triangles.len()];
    let mut walls = crate::digits::Walls::default();
    let walled = |t: usize| wall.get(t).is_some_and(|w| *w > 0.);
    if !(0..triangles.len()).any(walled) { return (repeated, repeated_wall, walls); }
    let vec = |p: V| makepad_csg_math::dvec3(p[0], p[1], p[2]);
    let kept: Vec<usize> = (0..triangles.len()).filter(|&t| !walled(t)).collect();
    if kept.is_empty() { return (repeated, repeated_wall, walls); }
    let mut outside = TriMesh::new();
    outside.vertices = points.iter().map(|p| vec(*p)).collect();
    outside.triangles = kept.iter().map(|&t| triangles[t]).collect();
    let bvh = makepad_csg_mesh::bvh::Bvh::build(&outside);
    let facing = |t: usize| { let p = triangles[t].map(|i| points[i as usize]); unit(cross(sub(p[1], p[0]), sub(p[2], p[0]))) };
    for t in (0..triangles.len()).filter(|&t| walled(t)) {
        let p = triangles[t].map(|i| points[i as usize]);
        let twice = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        let area = dot(twice, twice).sqrt() / 2.;
        let Some(own) = unit(twice) else { continue };
        let middle = [0, 1, 2].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.);
        // A point's distance to the facet it was moved from: not to one it meets (the rim of an
        // opening, the faces at its edge), which faces across it.
        let from = |x: V| bvh.closest(vec(x)).and_then(|(d, _, k)| {
            let o = *kept.get(k as usize)?;
            facing(o).filter(|n| dot(*n, own) < -0.5).map(|_| (d, o))
        });
        let seen: Vec<(f64, usize)> = [p[0], p[1], p[2], middle].into_iter().filter_map(from).collect();
        if seen.is_empty() {
            // Nothing outside it to measure by: as far off as the wall.
            walls.spread += area * wall[t];
            continue;
        }
        let mean = seen.iter().map(|s| s.0).sum::<f64>() / seen.len() as f64;
        let spread = seen.iter().map(|s| (s.0 - mean).abs()).fold(0., f64::max);
        if !(mean.is_finite() && spread.is_finite()) { walls.spread += area * wall[t]; continue; }
        walls.offset += area * (mean - wall[t]);
        walls.spread += area * spread + if seen.len() < 4 { area * (mean - wall[t]).abs() } else { 0. };
        let nearest = from(middle).map_or(seen[0].1, |s| s.1);
        repeated[nearest] += area;
        repeated_wall[nearest] += area * wall[t];
    }
    (repeated, repeated_wall, walls)
}

/// The normal of a corner that has no direction at all.
const UP: V = [0.0, 1.0, 0.0];

/// The kernel's own corner normals (three per source triangle), when it gave usable ones.
fn exact_normals(source: &TriMesh) -> Option<Vec<V>> {
    source.exact_normals()?.iter().map(|n| {
        let n = [n.x, n.y, n.z];
        let length = dot(n, n).sqrt();
        // Close to unit length: anything else is not a normal the kernel meant.
        if length > 0.9 && length < 1.1 { unit(n) } else { None }
    }).collect()
}

/// [`smooth_normals`] for `source` as the display would work them out (its points welded, its
/// collapsed triangles left out), three per triangle of `source` in its order; a collapsed
/// triangle takes straight up, which nothing reads (the display drops it).
pub(crate) fn smooth_corner_normals(source: &TriMesh) -> Vec<V> {
    let mut ids: HashMap<[u64; 3], u32> = HashMap::new();
    let mut points: Vec<V> = Vec::new();
    let welded: Vec<u32> = source.vertices.iter().map(|p| {
        let p = [p.x + 0.0, p.y + 0.0, p.z + 0.0];
        *ids.entry(p.map(f64::to_bits)).or_insert_with(|| { points.push(p); points.len() as u32 - 1 })
    }).collect();
    let mut kept = Vec::with_capacity(source.triangles.len());
    let mut origin = Vec::with_capacity(source.triangles.len());
    for (i, t) in source.triangles.iter().enumerate() {
        let t = t.map(|v| welded.get(v as usize).copied().unwrap_or(0));
        if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] { kept.push(t); origin.push(i); }
    }
    let normals = smooth_normals(&points, &kept);
    let mut out = vec![UP; source.triangles.len() * 3];
    for (k, &i) in origin.iter().enumerate() {
        out[i * 3..i * 3 + 3].copy_from_slice(&normals[k * 3..k * 3 + 3]);
    }
    out
}

/// Smooth normals with a crease angle, three per triangle: a corner's normal is the average of the
/// faces round its point that turn less than [`CREASE_DEG`] away from the corner's own face, each
/// weighted by the angle it fills there (so how a flat face is cut into triangles does not matter).
fn smooth_normals(points: &[V], triangles: &[[u32; 3]]) -> Vec<V> {
    let faces: Vec<(Option<V>, [f64; 3])> = triangles.iter().map(|t| face(points[t[0] as usize], points[t[1] as usize], points[t[2] as usize])).collect();
    // For each point, the (triangle, corner) pairs that meet there: `around[first[p]..first[p + 1]]`.
    let mut first = vec![0usize; points.len() + 1];
    for &p in triangles.iter().flatten() {
        first[p as usize + 1] += 1;
    }
    for p in 0..points.len() {
        first[p + 1] += first[p];
    }
    let mut next = first.clone();
    let mut around = vec![(0usize, 0usize); triangles.len() * 3];
    for (ti, t) in triangles.iter().enumerate() {
        for (corner, &p) in t.iter().enumerate() {
            around[next[p as usize]] = (ti, corner);
            next[p as usize] += 1;
        }
    }
    let limit = CREASE_DEG.to_radians().cos();
    let mut normals = Vec::with_capacity(triangles.len() * 3);
    for (ti, t) in triangles.iter().enumerate() {
        let own = faces[ti].0;
        for &p in t {
            let mut sum = [0.0; 3];
            for &(other, corner) in &around[first[p as usize]..first[p as usize + 1]] {
                let (Some(normal), angles) = faces[other] else { continue };
                // The same test as the outlines' (`feature_edges`): at the crease angle exactly, a crease.
                // A triangle without area has no direction of its own: it takes its neighbours'.
                if own.map_or(true, |own| dot(own, normal) > limit) {
                    let weight = angles[corner];
                    sum = [sum[0] + normal[0] * weight, sum[1] + normal[1] * weight, sum[2] + normal[2] * weight];
                }
            }
            normals.push(unit(sum).or(own).unwrap_or(UP));
        }
    }
    normals
}

/// A triangle's unit normal and its angle at each corner, whatever its size.
fn face(a: V, b: V, c: V) -> (Option<V>, [f64; 3]) {
    let (Some(ab), Some(bc), Some(ca)) = (unit(sub(b, a)), unit(sub(c, b)), unit(sub(a, c))) else {
        return (None, [0.0; 3]);
    };
    let angle = |u: V, v: V| (-dot(u, v)).clamp(-1.0, 1.0).acos();
    (unit(cross(ab, bc)), [angle(ca, ab), angle(ab, bc), angle(bc, ca)])
}

/// Volume, surface area and centre of mass of the closed, outward-facing triangles.
/// Sum about their bounds' middle to avoid cancellation far from the origin.
fn mass_properties(points: &[V], triangles: &[[u32; 3]]) -> (f64, f64, V) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for t in triangles {
        for &p in t {
            for axis in 0..3 {
                min[axis] = min[axis].min(points[p as usize][axis]);
                max[axis] = max[axis].max(points[p as usize][axis]);
            }
        }
    }
    let middle = [0.5 * (min[0] + max[0]), 0.5 * (min[1] + max[1]), 0.5 * (min[2] + max[2])];
    let mut twice_area = 0.0;
    let mut six_volume = 0.0;
    let mut moment = [0.0; 3];
    for t in triangles {
        let [a, b, c] = t.map(|p| sub(points[p as usize], middle));
        let normal = cross(sub(b, a), sub(c, a));
        twice_area += normal[0].hypot(normal[1]).hypot(normal[2]);

        // The tetrahedron with vertices 0, a, b and c has signed volume dot(a, normal) / 6
        // and centroid (a + b + c) / 4. Keep the common factors outside the sums.
        let weight = dot(a, normal);
        six_volume += weight;
        for axis in 0..3 {
            moment[axis] += weight * (a[axis] + b[axis] + c[axis]);
        }
    }
    let volume = six_volume / 6.0;
    let centre = if volume == 0.0 {
        middle
    } else {
        std::array::from_fn(|axis| middle[axis] + moment[axis] / (4.0 * six_volume))
    };
    (volume, twice_area / 2.0, centre)
}

pub(crate) fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// `v` at unit length; none for a zero or non-finite vector. Scaled first, so that neither a very
/// small nor a very large vector is lost to rounding.
pub(crate) fn unit(v: V) -> Option<V> {
    let largest = v[0].abs().max(v[1].abs()).max(v[2].abs());
    if !(largest > 0.0 && v.iter().all(|c| c.is_finite())) {
        return None;
    }
    let v = [v[0] / largest, v[1] / largest, v[2] / largest];
    let length = dot(v, v).sqrt();
    Some([v[0] / length, v[1] / length, v[2] / length])
}

impl Mesh {
    /// Triangles in evaluation precision and their connected face ids, in draw order.
    pub fn face_triangles(&self) -> impl Iterator<Item = (u32, [crate::P3; 3])> + '_ {
        self.face_of.iter().zip(self.indices.chunks_exact(3)).map(|(&face, indices)| {
            (face, [0, 1, 2].map(|i| self.source_positions[indices[i] as usize]))
        })
    }

    /// Resolve a local pick when the display tessellation of the same body changes.
    pub fn face_at(&self, point: crate::P3, normal: crate::P3) -> Option<u32> {
        self.indices.chunks_exact(3).zip(&self.face_of).map(|(tri, &face)| {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| self.source_positions[i as usize]);
            let nearest = makepad_csg_brep_model::query::on_triangle(point, a, b, c);
            let d = sub(nearest, point);
            let alignment = self.face_info[face as usize].normal.map_or(0., |n| dot(n, normal));
            (dot(d, d), alignment, face)
        }).min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| b.1.total_cmp(&a.1)))
            .filter(|(distance2, _, _)| self.within_rebind_tolerance(*distance2))
            .map(|(_, _, face)| face)
    }

    pub fn edge_at(&self, point: crate::P3) -> Option<u32> {
        let (distance2, edge) = self.edges.iter().zip(&self.edge_of).map(|(ends, &id)| {
            let [a, b] = ends.map(|p| p.map(f64::from));
            let nearest = makepad_csg_brep_model::query::on_segment(point, a, b);
            let d = sub(nearest, point);
            (dot(d, d), id)
        }).min_by(|a, b| a.0.total_cmp(&b.0))?;
        self.within_rebind_tolerance(distance2).then_some(edge)
    }

    pub(crate) fn within_rebind_tolerance(&self, distance2: f64) -> bool {
        // The preview samples circles at five degrees. Allow its chord error and the
        // trim tessellation's 0.05 mm chord when matching a point across that swap.
        let span = (0..3).map(|i| f64::from(self.max[i]) - f64::from(self.min[i])).fold(0., f64::max);
        distance2 <= pick_tolerance(span).powi(2)
    }
}

pub(crate) fn pick_tolerance(span: f64) -> f64 {
    0.05 + span * (1. - 2.5_f64.to_radians().cos())
}

pub(crate) fn mesh_pick_tolerance(mesh: &TriMesh) -> f64 {
    let bounds = mesh.bounding_box();
    let extent = bounds.max - bounds.min;
    pick_tolerance(extent.x.max(extent.y).max(extent.z))
}
