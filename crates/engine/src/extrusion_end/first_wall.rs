//! A common stopping interval for all the material rays in an extrusion cut.
mod band;
use super::cylinder::Cylinder;
use super::{sphere::Hemisphere, NextSurface};
use super::{BoolMode, BuildError, Mesh, Sweep, P3};
use crate::display::{cross, dot, sub};
use crate::footprint::{clip, clip_by, has_area, partition, subtract};
use crate::sketch::footprint::{Area, Footprint};
use band::Band;
use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Surface {
    Facet,
    Cylinder(Cylinder),
    Sphere(Hemisphere),
    ChordBand { error: [f64; 2] },
}

#[derive(Clone, Copy)]
enum Earlier {
    Proven,
    Possible,
}

struct Patch {
    polygon: Vec<P3>,
    face: usize,
    bounds: [P3; 2],
    slope: [f64; 2],
    surface: Surface,
    range: [f64; 2],
}

impl Patch {
    fn from_triangle(
        [a, b, c]: [P3; 3],
        face: usize,
        lo: [f64; 2],
        hi: [f64; 2],
        tol: f64,
        cylinder: Option<Cylinder>,
    ) -> Option<Self> {
        let n = cross(sub(b, a), sub(c, a));
        if n[2] == 0. || a[2].max(b[2]).max(c[2]) <= tol {
            return None;
        }
        let polygon = clip_by(clip(vec![a, b, c], lo, hi), |p| p[2]);
        if !has_area(&polygon, tol) {
            return None;
        }
        let bounds = [f64::min, f64::max].map(|f| [0, 1, 2].map(|i| polygon.iter().map(|p| p[i]).reduce(f).unwrap()));
        Some(Self {
            face,
            polygon,
            bounds,
            slope: [-n[0] / n[2], -n[1] / n[2]],
            surface: cylinder.map_or(Surface::Facet, Surface::Cylinder),
            range: [bounds[0][2], bounds[1][2]],
        })
    }

    fn z(&self, [x, y]: [f64; 2]) -> f64 {
        let [u, v, z] = self.polygon[0];
        z + self.slope[0] * (x - u) + self.slope[1] * (y - v)
    }

    fn before(&self, other: &Self, tol: f64) -> bool {
        self.range[0] < other.range[1] - tol
            && (0..2).all(|i| self.bounds[0][i] < other.bounds[1][i] && other.bounds[0][i] < self.bounds[1][i])
    }

    fn height(&self, p: [f64; 2]) -> f64 {
        match self.surface {
            Surface::Cylinder(c) => c.height(p),
            Surface::Sphere(s) => s.height(p),
            _ => self.z(p),
        }
    }

    fn shadows(
        &self,
        subject: &Patch,
        overlap: &[P3],
        tol: f64,
        tool: &Footprint,
        masks: &[(&Footprint, bool)],
        extra: Option<&Footprint>,
        earlier: Earlier,
    ) -> bool {
        if matches!(self.surface, Surface::Sphere(_)) || matches!(subject.surface, Surface::Sphere(_)) {
            // The rectangle framing a hemisphere includes air. Order the two
            // crossings over the actual clipped tool; its cell centre can lie
            // on the other side of the sphere, entirely outside the profile.
            if let (Surface::Sphere(a), Surface::Sphere(b)) = (self.surface, subject.surface) {
                if self.face == subject.face {
                    return a.sign < b.sign;
                }
            }
            let mut masks = masks.to_vec();
            if let Some(trim) = extra {
                masks.push((trim, true));
            }
            let area = tool.area(&masks);
            let Some(a) = self.extent(&area, overlap) else { return false };
            let Some(b) = subject.extent(&area, overlap) else { return false };
            return match earlier {
                Earlier::Proven => a[1] < b[0],
                Earlier::Possible => a[0] < b[1],
            };
        }
        // Two boundary patches of a manifold cannot exchange order in the
        // interior of their common projection without crossing one another.
        let p = [0, 1].map(|i| overlap.iter().map(|p| p[i]).sum::<f64>() / overlap.len() as f64);
        self.height(p) < subject.height(p) - tol
    }

    fn extent(&self, footprint: &Area<'_>, poly: &[P3]) -> Option<[f64; 2]> {
        match self.surface {
            Surface::Cylinder(c) => c.depth_range(footprint, poly),
            Surface::Sphere(s) => s.extent(footprint, poly),
            Surface::ChordBand { error } => {
                let [low, high] = footprint.range(poly, self.slope, |p| self.z(p))?;
                let range = [(low + error[0]).max(self.range[0]), (high + error[1]).min(self.range[1])];
                (range[0] <= range[1]).then_some(range)
            }
            _ => footprint.range(poly, self.slope, |p| self.z(p)),
        }
    }
}

#[derive(Debug)]
pub(super) struct WallEnd {
    pub depth: f64,
    pub has_reentry: bool,
}

pub(super) fn depth_and_faces(
    sweep: &Sweep<'_>,
    mesh: &Mesh,
    mode: BoolMode,
    project: impl Fn(P3) -> P3,
    tol: f64,
    stop: &dyn Fn() -> bool,
    first: &mut Vec<bool>,
) -> Result<WallEnd, BuildError> {
    let footprint = Footprint::new(sweep.profile);
    let [lo, hi] = sweep.profile_bounds();
    let (mut exits, mut entries) = (Vec::new(), Vec::new());
    let mut sides = Vec::new();
    let mut bands = Vec::new();
    let mut rims = band::TrimEdges::default();
    if mode == BoolMode::Difference {
        first.resize(mesh.face_info.len(), false);
    }

    let (u, v, _) = sweep.frame.axes();
    let direction = sweep.direction();
    // A chord on a planar end may either close off a real sliver of stock or
    // intrude into a bore. Keep its true circular trims, also when that end
    // casts a shadow on another face.
    let mut trims = HashMap::new();
    if mode == BoolMode::Difference {
        for (face, info) in mesh.face_info.iter().enumerate() {
            crate::mesh_engine::check_cancelled(stop)?;
            let Some(normal) = info.normal else { continue };
            if cross(normal, direction).iter().any(|n| n.abs() > 1e-13) {
                continue;
            }
            let z = project(info.middle)[2];
            if z <= tol {
                continue;
            }
            let Some((trim, [lower, upper])) =
                mesh.measure_trims.get(&(face as u32)).and_then(|t| t.sweep_footprint(&project, [lo, hi]))
            else {
                continue;
            };
            trims.insert(face, trim);
            let (a, b) = ([0, 1].map(|i| lower[i].max(lo[i])), [0, 1].map(|i| upper[i].min(hi[i])));
            if a[0] >= b[0] || a[1] >= b[1] {
                continue;
            }
            let polygon = vec![[a[0], a[1], z], [b[0], a[1], z], [b[0], b[1], z], [a[0], b[1], z]];
            let patch = Patch {
                face,
                polygon,
                bounds: [[a[0], a[1], z], [b[0], b[1], z]],
                slope: [0., 0.],
                surface: Surface::Facet,
                range: [z, z],
            };
            if footprint.area(&[(&trims[&face], true)]).range(&patch.polygon, [0.; 2], |_| z).is_some() {
                if dot(normal, direction) > 0. {
                    exits.push(patch);
                } else {
                    entries.push(patch);
                }
            }
        }
    }
    if mode == BoolMode::Difference {
        for (face, shape) in mesh.extrusion_next_faces.get().into_iter().flat_map(|s| s.iter()).enumerate() {
            let Some(NextSurface::WholeSphere { center, radius, outer }) = *shape else { continue };
            let c = project(center);
            if c[2] - radius <= tol {
                continue;
            }
            let a = [0, 1].map(|i| lo[i].max(c[i] - radius));
            let b = [0, 1].map(|i| hi[i].min(c[i] + radius));
            trims.insert(face, Footprint::from_trims(Vec::new(), vec![([c[0], c[1]], radius)]));
            if (0..2).any(|i| a[i] >= b[i]) {
                continue;
            }
            for sign in [-1., 1.] {
                let polygon = vec![[a[0], a[1], c[2]], [b[0], a[1], c[2]], [b[0], b[1], c[2]], [a[0], b[1], c[2]]];
                let sphere = Hemisphere { center: c, radius, sign };
                let Some(range) = sphere.extent(&footprint.area(&[(&trims[&face], true)]), &polygon) else { continue };
                let patch = Patch {
                    polygon,
                    face,
                    bounds: [[a[0], a[1], range[0]], [b[0], b[1], range[1]]],
                    slope: [0.; 2],
                    surface: Surface::Sphere(sphere),
                    range,
                };
                if (sign > 0.) == outer {
                    exits.push(patch);
                } else {
                    entries.push(patch);
                }
            }
        }
    }
    let cylinders: Vec<_> = (0..mesh.face_info.len())
        .map(|i| {
            let (center, axis, radius, taper) = if let Some(c) = mesh.round_face(i) {
                (c.center, c.axis, c.diameter / 2., 0.)
            } else if let Some(NextSurface::Cone {center, axis, radius, taper}) = mesh.extrusion_next_faces.get()?.get(i)? {
                // In a radial cut each tool ray stays at one axial station.
                // Other incidence angles retain the complete chord-band check.
                if dot(*axis, direction).abs() > 16. * f64::EPSILON { return None; }
                (*center, *axis, *radius, *taper)
            } else { return None };
            Some(Cylinder {
                center: project(center), axis: [u, v, direction].map(|d| dot(d, axis)), radius, taper, branch: 0.,
            })
        })
        .collect();
    for (indices, &face) in mesh.indices.chunks_exact(3).zip(&mesh.face_of) {
        crate::mesh_engine::check_cancelled(stop)?;
        if trims.contains_key(&(face as usize)) {
            continue;
        }
        let world = [indices[0], indices[1], indices[2]].map(|i| mesh.source_positions[i as usize]);
        let [a, b, c] = world.map(&project);
        // An extrusion-parallel plane or cylinder contributes no entry or exit.
        if mode == BoolMode::Difference && [a, b, c].iter().all(|p| p[2].abs() <= tol) {
            if footprint.range(&[a, b, c], [0.; 2], |_| 0.).is_some() {
                first[face as usize] = true;
            }
        }
        if normal(mesh, face as usize).is_some_and(|n| dot(n, direction).abs() <= 1e-13)
            || cylinders[face as usize].is_some_and(|c| c.axis[0].hypot(c.axis[1]) < 1e-13)
        {
            if mode == BoolMode::Difference {
                // A side parallel to the cut can be trimmed by an overhanging tool.
                // Give its edge-on projection a narrow interior for the visibility test.
                let n = cross(sub(b, a), sub(c, a));
                let span = n[0].hypot(n[1]);
                if span > 0. {
                    let zspan = (a[2] - b[2]).abs().max((a[2] - c[2]).abs()).max(1.);
                    let tilted = [a, b, c].map(|[x, y, z]| {
                        let shift =
                            -sweep.signed_height.signum() * 16. * tol * (1. + (z - a[2].min(b[2]).min(c[2])) / zspan);
                        [x + shift * n[0] / span, y + shift * n[1] / span, z]
                    });
                    if let Some(p) = Patch::from_triangle(tilted, face as usize, lo, hi, tol, None) {
                        sides.push(p);
                    }
                }
            }
            continue;
        }
        let tri = [a, b, c];
        if mode == BoolMode::Difference {
            let facing =
                [indices[0], indices[1], indices[2]].map(|i| dot(mesh.normals[i as usize].map(f64::from), direction));
            let winding = crate::footprint::signed_area(&tri) * sweep.signed_height.signum();
            let senses =
                [winding >= 0. || facing.iter().any(|n| *n >= 0.), winding <= 0. || facing.iter().any(|n| *n <= 0.)];
            if normal(mesh, face as usize).is_none() && cylinders[face as usize].is_none() {
                if let Some(band) = Band::new(tri, face as usize, [lo, hi], senses, tol) {
                    if footprint.range(&band.patch.polygon, [0.; 2], |_| 0.).is_some() {
                        bands.push(band);
                    }
                }
            } else if let Some(boundary) = mesh.face_boundaries.get(face as usize).filter(|f| !f.curved_trims.is_empty()) {
                rims.record(tri, face as usize, [lo, hi], senses, |i, j| {
                    // A chord along a straight trim of the face has no error, whatever
                    // the face's other trims are: the line where a revolved bore that a
                    // keyway has opened is split at its seam is one (N-090).
                    if boundary.straight_trims.iter().any(|&line| band::along(line, [world[i], world[j]], tol)) {
                        return false;
                    }
                    // An axial generator between a D bore and its flat is
                    // straight. A curved end trim elsewhere on the same face
                    // cannot bow that generator out into the tool.
                    boundary.curved_trims.iter().any(|plane| plane.is_none_or(|(at, n)|
                        [world[i], world[j]].iter().all(|&p|
                            dot(sub(p, at), n).abs() <= crate::exact::DISPLAY_CHORD + tol)))
                });
            }
        }
        let pieces = cylinders[face as usize].and_then(|cylinder| cylinder.split_silhouette(tri));
        for &[a, b, c] in pieces.as_deref().unwrap_or(std::slice::from_ref(&tri)) {
            let cylinder = cylinders[face as usize].map(|mut cylinder| {
                let delta = [0, 1, 2].map(|i| (a[i] + b[i] + c[i]) / 3. - cylinder.center[i]);
                cylinder.branch = (delta[2] - dot(delta, cylinder.axis) * cylinder.axis[2]).signum();
                cylinder
            });
            let Some(mut patch) = Patch::from_triangle([a, b, c], face as usize, lo, hi, tol, cylinder) else {
                continue;
            };
            let Some(range) = patch.extent(&footprint.area(&[]), &patch.polygon) else {
                continue;
            };
            patch.range = range;
            if cross(sub(b, a), sub(c, a))[2] * sweep.signed_height.signum() > 0. {
                exits.push(patch);
            } else {
                entries.push(patch);
            }
        }
    }
    if mode == BoolMode::Union {
        return boss_depth(sweep, mesh, &footprint, &entries, &exits, tol, stop)
            .map(|depth| WallEnd { depth, has_reentry: true });
    }
    rims.append_bands(&mut bands, &footprint, [lo, hi], tol, stop)?;
    cut_depth(sweep, mesh, &footprint, &trims, entries, exits, sides, &bands, first, tol, stop)
}

struct Visible<'a> {
    polygon: Vec<P3>,
    masks: Vec<(&'a Footprint, bool)>,
}

impl<'a> Visible<'a> {
    fn remove_shadow(
        self,
        front: &Patch,
        subject: &Patch,
        trim: Option<&'a Footprint>,
        tool: &Footprint,
        earlier: Earlier,
        tol: f64,
        output: &mut Vec<Self>,
    ) {
        let start = output.len();
        let mid = partition(self.polygon.clone(), &front.polygon, |p| {
            if has_area(&p, tol) {
                output.push(Self { polygon: p, masks: self.masks.clone() });
            }
        });
        if !has_area(&mid, tol) || !front.shadows(subject, &mid, tol, tool, &self.masks, trim, earlier) {
            output.truncate(start);
            output.push(self);
        } else if let Some(trim) = trim {
            let mut masks = self.masks;
            masks.push((trim, false));
            output.push(Self { polygon: mid, masks });
        }
    }
}

fn visible_cells<'a>(
    exit: &Patch,
    index: &Shadows<'_>,
    trims: &'a HashMap<usize, Footprint>,
    tool: &Footprint,
    earlier: Earlier,
    tol: f64,
    stop: &dyn Fn() -> bool,
    can_hide: impl Fn(&Patch) -> bool,
) -> Result<Vec<Visible<'a>>, BuildError> {
    let mut visible = vec![Visible {
        polygon: exit.polygon.clone(),
        masks: trims.get(&exit.face).map(|m| (m, true)).into_iter().collect(),
    }];
    for front in index.before(exit, tol) {
        crate::mesh_engine::check_cancelled(stop)?;
        if !can_hide(front) {
            continue;
        }
        let mut next = Vec::new();
        for cell in visible {
            cell.remove_shadow(front, exit, trims.get(&front.face), tool, earlier, tol, &mut next);
        }
        visible = next;
        if visible.is_empty() {
            break;
        }
    }
    Ok(visible)
}

fn cut_depth(
    sweep: &Sweep<'_>,
    mesh: &Mesh,
    footprint: &Footprint,
    trims: &HashMap<usize, Footprint>,
    entries: Vec<Patch>,
    mut exits: Vec<Patch>,
    sides: Vec<Patch>,
    bands: &[Band],
    first: &mut [bool],
    tol: f64,
    stop: &dyn Fn() -> bool,
) -> Result<WallEnd, BuildError> {
    // From a plane in air or already inside the stock, the first positive
    // outward crossing on each ray is where that ray clears its first wall.
    exits.sort_by(|a, b| a.range[0].total_cmp(&b.range[0]));
    let index = Shadows::new(exits.iter().collect());
    let mut last_exit: Option<(f64, usize)> = None;
    for exit in &exits {
        crate::mesh_engine::check_cancelled(stop)?;
        if last_exit.is_some_and(|(last, _)| last >= exit.range[1]) {
            continue;
        }
        let visible = visible_cells(exit, &index, trims, footprint, Earlier::Proven, tol, stop, |front| {
            !std::ptr::eq(front, exit)
        })?;
        for cell in visible {
            if let Some([_, z]) = exit.extent(&footprint.area(&cell.masks), &cell.polygon) {
                if last_exit.is_none_or(|(last, _)| z > last) {
                    last_exit = Some((z, exit.face));
                }
            }
        }
    }
    let (mut leave, mut leaving_face) = last_exit
        .ok_or_else(|| BuildError::new("Up to Next found no material boundary in the extrusion direction."))?;
    // An inward crossing is a re-entry only on the portion shadowed by an
    // earlier exit. A separate outline may first enter stock farther along.
    let mut reentry: Option<(f64, usize)> = None;
    for entry in &entries {
        if reentry.is_some_and(|(z, _)| entry.range[0] >= z) {
            continue;
        }
        for exit in index.before(entry, tol) {
            crate::mesh_engine::check_cancelled(stop)?;
            let poly = partition(entry.polygon.clone(), &exit.polygon, |_| {});
            if !has_area(&poly, tol) {
                continue;
            }
            let masks: Vec<_> =
                [entry.face, exit.face].into_iter().filter_map(|i| trims.get(&i).map(|m| (m, true))).collect();
            if !exit.shadows(entry, &poly, tol, footprint, &masks, None, Earlier::Possible) {
                continue;
            }
            if let Some([z, _]) = entry.extent(&footprint.area(&masks), &poly) {
                if reentry.is_none_or(|(first, _)| z < first) {
                    reentry = Some((z, entry.face));
                }
            }
        }
    }
    if !bands.is_empty() {
        band::constrain_gap(
            mesh,
            footprint,
            trims,
            &entries,
            &exits,
            bands,
            tol,
            stop,
            &mut leave,
            &mut leaving_face,
            &mut reentry,
        )?;
    }
    let depth = match reentry {
        None => {
            // No later wall under this profile. End just past the last exit even
            // when unrelated material elsewhere makes the stock much longer.
            let clearance = (leave.abs() * 1e-6).max(0.1);
            Ok((leave + clearance).min(super::through_all(sweep, mesh)))
        }
        Some((enter, _)) if enter >= leave => Ok(leave + (enter - leave) * 0.5),
        Some((_, face)) => {
            let name = |i: usize| {
                let label = mesh_face_label(mesh, i);
                if normal(mesh, i).is_none() {
                    format!("the curved face ({label})")
                } else {
                    label
                }
            };
            Err(BuildError::new(format!(
                "Up to Next meets {} again before the whole profile clears {}. Choose Blind or Up to Face.",
                name(face),
                name(leaving_face)
            )))
        }
    }?;
    // Membership of the first wall is a separate question from the stopping
    // depth. Require a witness on the stock face under the profile that an
    // earlier outward crossing cannot hide. An uncertain occluder casts its
    // whole chord band here, on the side that protects the face from a cut.
    let uncertain = Shadows::new(bands.iter().filter(|b| b.outward).map(|b| &b.patch).collect());
    for patch in entries.iter().chain(&exits).chain(&sides) {
        crate::mesh_engine::check_cancelled(stop)?;
        if first[patch.face] {
            continue;
        }
        let visible = visible_cells(patch, &index, trims, footprint, Earlier::Possible, tol, stop, |front| {
            front.face != patch.face
        })?;
        let possible = uncertain.before(patch, 0.);
        for cell in visible {
            let mut pieces = vec![cell.polygon];
            for front in &possible {
                if front.face != patch.face {
                    pieces = subtract(pieces, &front.polygon, tol, |_| true);
                    if pieces.is_empty() {
                        break;
                    }
                }
            }
            if pieces.iter().any(|p| patch.extent(&footprint.area(&cell.masks), p).is_some()) {
                first[patch.face] = true;
                break;
            }
        }
    }
    Ok(WallEnd { depth, has_reentry: reentry.is_some() })
}

/// Compare stock and result B-rep properties, including smooth and seam edges.
pub(super) fn check_faces(
    stock: &Mesh,
    result: &Mesh,
    first: &[bool],
    stop: &dyn Fn() -> bool,
) -> Result<(), BuildError> {
    if stock.face_boundaries.len() != first.len() || result.face_boundaries.len() != result.face_info.len() {
        return Err(BuildError::new("The exact build could not verify the Up to Next cut."));
    }
    let mut matched = vec![false; result.face_info.len()];
    let mut by_area: Vec<_> = (0..result.face_info.len()).collect();
    by_area.sort_unstable_by(|&a, &b| result.face_info[a].area.total_cmp(&result.face_info[b].area));
    let near = |a: f64, b: f64| (a - b).abs() <= 128. * f64::EPSILON * a.abs().max(b.abs()).max(1.);
    for (i, &allowed) in first.iter().enumerate() {
        if allowed {
            continue;
        }
        crate::mesh_engine::check_cancelled(stop)?;
        let area = stock.face_info[i].area;
        let start =
            by_area.partition_point(|&j| result.face_info[j].area < area && !near(area, result.face_info[j].area));
        let unchanged = stock.face_boundaries.get(i).and_then(|original| {
            by_area[start..].iter().copied().take_while(|&j| near(area, result.face_info[j].area)).find(|&j| {
                let candidate = &result.face_boundaries[j];
                !matched[j]
                    && original.edges == candidate.edges
                    && (0..3).all(|k| near(original.centroid[k], candidate.centroid[k]))
                    && match (&stock.face_names[i], &result.face_names[j]) {
                        (Some(a), Some(b)) => a.faces == b.faces,
                        _ => true,
                    }
            })
        });
        if let Some(j) = unchanged {
            matched[j] = true;
        } else {
            let label = mesh_face_label(stock, i);
            return Err(BuildError::new(format!(
                "Up to Next would change {label} beyond the first wall. Choose Blind or Up to Face."
            )));
        }
    }
    Ok(())
}

fn mesh_face_label(mesh: &Mesh, i: usize) -> String {
    mesh.face_description(i).map(str::to_owned).unwrap_or_else(|| format!("face {}", i + 1))
}

fn normal(mesh: &Mesh, i: usize) -> Option<P3> {
    mesh.face_info[i].normal.or_else(|| match mesh.extrusion_next_faces.get()?.get(i)? {
        Some(NextSurface::Plane(n)) => Some(*n),
        _ => None,
    })
}

fn boss_depth(
    sweep: &Sweep<'_>,
    mesh: &Mesh,
    footprint: &Footprint,
    entries: &[Patch],
    exits: &[Patch],
    tol: f64,
    stop: &dyn Fn() -> bool,
) -> Result<f64, BuildError> {
    let [lo, hi] = sweep.profile_bounds();
    let missed = || BuildError::new("Up to Next could not verify one flat boundary across the whole profile.");
    let closest = entries
        .iter()
        .chain(exits)
        .min_by(|a, b| a.range[0].total_cmp(&b.range[0]))
        .ok_or_else(|| BuildError::new("Up to Next found no material boundary in the extrusion direction."))?;
    let Some(n) = normal(mesh, closest.face) else {
        let name = mesh
            .face_description(closest.face)
            .map(str::to_owned)
            .unwrap_or_else(|| format!("face {}", closest.face + 1));
        return Err(BuildError::new(format!("Up to Next for a boss needs a flat face. The profile reaches {name}.")));
    };
    if crate::display::dot(n, sweep.direction()) > -1. + 1e-9 {
        return Err(missed());
    }
    let z = closest.range[0];
    let mut uncovered =
        vec![vec![[lo[0], lo[1], z + 1.], [hi[0], lo[1], z + 1.], [hi[0], hi[1], z + 1.], [lo[0], hi[1], z + 1.]]];
    for face in entries {
        crate::mesh_engine::check_cancelled(stop)?;
        if normal(mesh, face.face).is_none() || face.range.iter().any(|v| (v - z).abs() > tol) {
            continue;
        }
        uncovered = subtract(uncovered, &face.polygon, tol, |_| true);
        if uncovered.is_empty() {
            break;
        }
    }
    if uncovered.iter().any(|p| footprint.range(p, [0.; 2], |_| 0.).is_some()) {
        return Err(missed());
    }
    Ok(z)
}

// Query only the exit patches whose projections can shadow this cell.
struct Shadows<'a> {
    bounds: [[f64; 2]; 2],
    nearest: f64,
    node: Node<'a>,
}

enum Node<'a> {
    Leaf(Vec<&'a Patch>),
    Branch(Box<[Shadows<'a>; 2]>),
}

impl<'a> Shadows<'a> {
    fn new(mut items: Vec<&'a Patch>) -> Self {
        let mut bounds = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
        let mut nearest = f64::INFINITY;
        for item in &items {
            for i in 0..2 {
                bounds[0][i] = bounds[0][i].min(item.bounds[0][i]);
                bounds[1][i] = bounds[1][i].max(item.bounds[1][i]);
            }
            nearest = nearest.min(item.range[0]);
        }
        let node = if items.len() <= 8 {
            Node::Leaf(items)
        } else {
            let axis = usize::from(bounds[1][1] - bounds[0][1] > bounds[1][0] - bounds[0][0]);
            let center = |p: &Patch| p.bounds[0][axis] + p.bounds[1][axis];
            let half = items.len() / 2;
            items.select_nth_unstable_by(half, |a, b| center(a).total_cmp(&center(b)));
            let right = items.split_off(half);
            Node::Branch(Box::new([Self::new(items), Self::new(right)]))
        };
        Self { bounds, nearest, node }
    }

    fn before(&self, patch: &Patch, tol: f64) -> Vec<&'a Patch> {
        let mut hits = Vec::new();
        self.query(patch, tol, &mut hits);
        hits.sort_unstable_by(|a, b| a.range[0].total_cmp(&b.range[0]));
        hits
    }

    fn query(&self, p: &Patch, tol: f64, hits: &mut Vec<&'a Patch>) {
        if self.nearest >= p.range[1] - tol
            || (0..2).any(|i| self.bounds[1][i] <= p.bounds[0][i] || self.bounds[0][i] >= p.bounds[1][i])
        {
            return;
        }
        match &self.node {
            Node::Leaf(items) => hits.extend(items.iter().copied().filter(|f| f.before(p, tol))),
            Node::Branch(children) => {
                for child in children.iter() {
                    child.query(p, tol, hits);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, MeshEngine, Outline, Plane, Profile, SketchFrame, Solid};

    #[test]
    fn a_spherical_entry_is_ordered_where_the_profile_reaches_it() {
        let mesh = MeshEngine::new().build(&Solid::Box { size: [100.; 3] }).unwrap();
        let profile = Profile {
            outlines: vec![
                Outline::Circle { center: [9.8, 1.5], radius: 0.02 },
                Outline::Circle { center: [30., 0.], radius: 1. },
            ],
        };
        let mut h = 1.;
        let sweep = Sweep {
            frame: SketchFrame { plane: Plane::Xy, position: [0.; 3], rotation: [0.; 3] },
            profile: &profile,
            signed_height: &mut h,
            both: false,
        };
        let patch = |face: usize, lo: [f64; 2], hi: [f64; 2], range: [f64; 2], surface| Patch {
            face,
            polygon: vec![
                [lo[0], lo[1], range[0]],
                [hi[0], lo[1], range[0]],
                [hi[0], hi[1], range[0]],
                [lo[0], hi[1], range[0]],
            ],
            bounds: [[lo[0], lo[1], range[0]], [hi[0], hi[1], range[1]]],
            slope: [0.; 2],
            surface,
            range,
        };
        let sphere = Hemisphere { center: [0., 0., 20.], radius: 10., sign: -1. };
        let entries = vec![patch(1, [-10.; 2], [10.; 2], [10., 20.], Surface::Sphere(sphere))];
        // The flat wall ends at 17; over the little circle the sphere starts
        // beyond 18. The centre of the projected cell is outside that circle.
        let exits = vec![
            patch(2, [7., -10.], [10., 10.], [17.; 2], Surface::Facet),
            patch(3, [29., -1.], [31., 1.], [36.; 2], Surface::Facet),
        ];
        let trims = HashMap::from([(1, Footprint::from_trims(Vec::new(), vec![([0.; 2], 10.)]))]);
        let result = cut_depth(
            &sweep,
            &mesh,
            &Footprint::new(&profile),
            &trims,
            entries,
            exits,
            Vec::new(),
            &[],
            &mut [false; 6],
            1e-8,
            &|| false,
        );
        assert!(result.unwrap_err().message.contains("Blind or Up to Face"));
    }

    #[test]
    fn a_bore_near_the_silhouette_has_a_gap_only_while_the_whole_drill_fits() {
        let stock = Solid::Extrude {
            plane: Plane::Xy,
            both: true,
            height: 40.,
            profile: Profile { outlines: [30., 17.5].map(|radius| Outline::Circle { center: [0.; 2], radius }).into() },
        };
        let mesh = MeshEngine::new().build(&stock).unwrap();
        assert!(mesh.exact);
        let mut signed_height = -10.;
        for offset in [14.495, 14.505] {
            let profile = Profile { outlines: vec![Outline::Circle { center: [offset, 0.], radius: 3. }] };
            // Turn away from the tessellator's angular stations.
            let angle = 19_f64.to_radians();
            let frame = SketchFrame {
                plane: Plane::Xz,
                rotation: [0., 0., 19.],
                position: [-40. * angle.sin(), 40. * angle.cos(), 0.],
            };
            let sweep = Sweep { frame, profile: &profile, signed_height: &mut signed_height, both: false };
            let end = super::super::next_layer(&sweep, &mesh, BoolMode::Difference, &|| false);
            if offset < 14.5 {
                let half = (17.5_f64.powi(2) - (offset + 3.).powi(2)).sqrt();
                assert!((end.unwrap() - 40.).abs() < half);
            } else {
                assert!(end.unwrap_err().message.contains("Blind or Up to Face"));
            }
        }
    }
}
