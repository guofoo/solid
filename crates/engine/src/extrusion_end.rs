//! Resolve an end condition in the Boolean's frame, then use the ordinary extrusion and Boolean.
use crate::display::{dot, sub};
use crate::{BoolMode, BuildError, Mesh, P3, PickName, Profile, SketchFrame, Solid};

#[derive(Clone, Debug, PartialEq)]
pub enum ExtrusionLimit {
    ThroughAll,
    Face(Box<PickName>),
    Next,
}

/// The extrusion axis includes the sketch and tool placements in the Boolean's frame.
struct Sweep<'a> {
    frame: SketchFrame,
    profile: &'a Profile,
    signed_height: &'a mut f64,
    both: bool,
}

impl<'a> Sweep<'a> {
    fn from_tool(mut tool: &'a mut Solid) -> Result<Self, BuildError> {
        let mut pose = ([0.; 3], [0.; 3]);
        loop {
            match tool {
                Solid::Placed { position, rotation, solid } => {
                    pose = crate::compose_placements(pose, (*position, *rotation));
                    tool = solid;
                }
                Solid::Tagged { solid, .. } => tool = solid,
                Solid::Extrude { profile, plane, height, both } => return Ok(Self {
                    frame: SketchFrame { plane: *plane, position: pose.0, rotation: pose.1 },
                    profile,
                    signed_height: height,
                    both: *both,
                }),
                _ => return Err(BuildError::new("This End needs a straight extrusion without draft.")),
            }
        }
    }

    fn direction(&self) -> P3 {
        let (_, _, n) = self.frame.axes();
        n.map(|v| v * self.signed_height.signum())
    }

    fn set_depth(&mut self, depth: f64) {
        *self.signed_height = depth.copysign(*self.signed_height);
    }

    fn profile_bounds(&self) -> [[f64; 2]; 2] {
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for outline in &self.profile.outlines {
            let [a, b] = outline.bounds();
            for i in 0..2 {
                low[i] = low[i].min(a[i]);
                high[i] = high[i].max(b[i]);
            }
        }
        [low, high]
    }
}

pub(crate) fn resolve(stock: Box<Solid>, mut tool: Solid, mode: BoolMode, end: &ExtrusionLimit, mesh: &Mesh) -> Result<Solid, BuildError> {
    let mut sweep = Sweep::from_tool(&mut tool)?;
    if sweep.both && !matches!(end, ExtrusionLimit::ThroughAll) {
        return Err(BuildError::new("Choose one side for Up to Face or Up to Next."));
    }
    let clip = match end {
        ExtrusionLimit::ThroughAll => {
            if mode != BoolMode::Difference {
                return Err(BuildError::new("Through All is available for cuts."));
            }
            sweep.set_depth(through_all(&sweep, mesh));
            None
        }
        ExtrusionLimit::Face(name) => to_face(&mut sweep, mesh, name)?,
        ExtrusionLimit::Next => {
            let depth = next_layer(&sweep, mesh, mode)?;
            sweep.set_depth(depth);
            None
        }
    };
    if let Some(clip) = clip {
        tool = Solid::Boolean { mode: BoolMode::Intersection, a: Box::new(tool), tools: vec![clip] };
    }
    Ok(Solid::Boolean { mode, a: stock, tools: vec![tool] })
}

fn through_all(sweep: &Sweep<'_>, mesh: &Mesh) -> f64 {
    let [lo, hi] = mesh.exact_bounds.unwrap_or_else(|| [mesh.min.map(f64::from), mesh.max.map(f64::from)]);
    let dir = sweep.direction();
    let far = std::array::from_fn(|i| if dir[i] >= 0. { hi[i] } else { lo[i] });
    let near = std::array::from_fn(|i| if dir[i] >= 0. { lo[i] } else { hi[i] });
    let length = dot(sub(far, sweep.frame.position), dir);
    // Leave clearance beyond the bounds for numeric tolerance and outward f32 rounding.
    let clearance = 1e-6 * lo.into_iter().chain(hi).map(f64::abs).fold(1., f64::max);
    if sweep.both {
        2. * (length.max(-dot(sub(near, sweep.frame.position), dir)) + clearance)
    } else {
        length.max(0.) + clearance
    }
}

fn to_face(sweep: &mut Sweep<'_>, mesh: &Mesh, name: &PickName) -> Result<Option<Solid>, BuildError> {
    let i = mesh.face_index(name, "Up to Face", "Pick a flat face and set End to Up to Face again.")?;
    let face = &mesh.face_info[i];
    let mut normal = face.normal.ok_or_else(|| BuildError::new(format!("{} is no longer flat.", name.description)))?;
    let direction = sweep.direction();
    let across = dot(normal, direction);
    if across.abs() < 1e-9 {
        return Err(BuildError::new(format!("The extrusion runs parallel to {}.", name.description)));
    }
    if across < 0. { normal = normal.map(|v| -v); }
    let origin = sweep.frame.position;
    let offset = dot(sub(face.middle, origin), normal);
    let (u, v, _) = sweep.frame.axes();
    let [lo, hi] = sweep.profile_bounds();
    let mut depths = [f64::INFINITY, f64::NEG_INFINITY];
    for x in [lo[0], hi[0]] {
        for y in [lo[1], hi[1]] {
            let start = x * dot(u, normal) + y * dot(v, normal);
            let depth = (offset - start) / across.abs();
            depths = [depths[0].min(depth), depths[1].max(depth)];
        }
    }
    if depths[0] <= 1e-7 || !depths[1].is_finite() {
        return Err(BuildError::new(format!("{} must be ahead of the whole profile.", name.description)));
    }
    if across.abs() > 1. - 1e-14 && (depths[1] - depths[0]) < 1e-8 {
        sweep.set_depth(offset / across.abs());
        return Ok(None);
    }

    // For a slanted face, intersect the sweep with the start side of the plane.
    // This finite box covers the entire swept profile, leaving only its far face active.
    let depth = depths[1] + (1e-6 * depths[1]).max(1e-5);
    sweep.set_depth(depth);
    let reach = depth + offset.abs() + lo.into_iter().chain(hi).map(f64::abs).sum::<f64>() + 1.;
    let point = std::array::from_fn(|i| origin[i] + normal[i] * (offset - reach / 2.));
    let (plane, position, rotation) = crate::sketch_placement_on_face(crate::FacePick { point, normal });
    let (x, y, z) = SketchFrame { plane, position, rotation }.axes();
    let (position, rotation) = crate::placement_from_matrix(std::array::from_fn(|i| [x[i], y[i], z[i], point[i]]));
    Ok(Some(Solid::Placed { solid: Box::new(Solid::Box { size: [2. * reach, 2. * reach, reach] }), position, rotation }))
}

/// A planar boundary clipped to one outline's rectangular footprint.
struct Crossing {
    low: f64,
    high: f64,
    area: f64,
    facing: f64,
    polygon: Vec<P3>,
}

#[derive(Clone, Debug)]
pub(crate) enum FaceShape {
    Plane(P3),
    Curved([P3; 2]),
}

fn ambiguous_next() -> BuildError {
    BuildError::new("Up to Next could not verify one flat boundary across the whole profile.")
}

fn next_layer(sweep: &Sweep<'_>, mesh: &Mesh, mode: BoolMode) -> Result<f64, BuildError> {
    if !mesh.exact {
        return Err(BuildError::new("Up to Next needs an exact body."));
    }
    let (u, v, _) = sweep.frame.axes();
    let axes = [u, v, sweep.direction()];
    let origin = sweep.frame.position;
    let scale = mesh.exact_bounds.into_iter().flatten().flatten().chain(origin)
        .map(f64::abs).fold(1., f64::max);
    let tolerance = (128. * f64::EPSILON * scale).max(1e-8);
    let project = |p| axes.map(|axis| dot(sub(p, origin), axis));
    let shape = |index| mesh.extrusion_next_faces.get().and_then(|faces| faces.get(index))
        .and_then(Option::as_ref);
    let normal = |index: usize| mesh.face_info[index].normal.or_else(|| match shape(index) {
        Some(FaceShape::Plane(normal)) => Some(*normal),
        _ => None,
    });
    let triangles: Vec<_> = mesh.indices.chunks_exact(3).zip(&mesh.face_of).filter_map(|(tri, &face)| {
        let normal = normal(face as usize)?;
        let facing = dot(normal, axes[2]);
        let corners = [tri[0], tri[1], tri[2]].map(|i| project(mesh.source_positions[i as usize]));
        Some((corners, facing))
    }).collect();
    let curve_boxes: Vec<_> = (0..mesh.face_info.len()).filter_map(|index| {
        if normal(index).is_some() { return None; }
        let bounds = match shape(index) {
            Some(FaceShape::Curved(bounds)) => Some(*bounds),
            _ => mesh.exact_bounds,
        };
        let bounds = bounds.map(|bounds| {
            let mut frame = axes.map(|axis| projected_range(bounds, origin, axis));
            if let Some(circle) = mesh.round_face(index) {
                // Some trimmed cylindrical faces have no kernel face box.
                // Every point is on the cylinder and inside the body's bounds.
                let [near, far] = projected_range(bounds, circle.center, circle.axis);
                for (range, axis) in frame.iter_mut().zip(axes) {
                    let along = dot(circle.axis, axis);
                    let radius = circle.diameter * 0.5 * (1. - along * along).max(0.).sqrt();
                    let center = dot(sub(circle.center, origin), axis);
                    let axial = [along * near, along * far];
                    range[0] = range[0].max(center + axial[0].min(axial[1]) - radius);
                    range[1] = range[1].min(center + axial[0].max(axial[1]) + radius);
                }
            }
            frame
        });
        Some((index, bounds))
    }).collect();

    let mut result: Option<f64> = None;
    for outline in &sweep.profile.outlines {
        let [lo, hi] = outline.bounds();
        let next = planar_layer(&triangles, lo, hi, mode, tolerance);
        // Use the analytic surface bounds. Curves outside this outline or after
        // its verified boundary cannot change where the extrusion stops.
        let reach = next.as_ref().copied().unwrap_or(f64::INFINITY);
        if let Some((index, _)) = curve_boxes.iter().find(|(_, bounds)| bounds.is_none_or(|[x, y, z]| {
            x[1] > lo[0] - tolerance && x[0] < hi[0] + tolerance
                && y[1] > lo[1] - tolerance && y[0] < hi[1] + tolerance
                && z[1] > -tolerance && z[0] <= reach + tolerance
        })) {
            let name = mesh.face_description(*index).map(str::to_owned)
                .unwrap_or_else(|| format!("face {}", index + 1));
            return Err(BuildError::new(format!("Up to Next could not clear the curved face ({name}) along the profile.")));
        }
        let depth = next?;
        if result.is_some_and(|other| (other - depth).abs() > tolerance) { return Err(ambiguous_next()); }
        result = Some(depth);
    }
    result.ok_or_else(ambiguous_next)
}

fn projected_range([min, max]: [P3; 2], origin: P3, axis: P3) -> [f64; 2] {
    let low = std::array::from_fn(|i| if axis[i] < 0. { max[i] } else { min[i] });
    let high = std::array::from_fn(|i| if axis[i] < 0. { min[i] } else { max[i] });
    [dot(sub(low, origin), axis), dot(sub(high, origin), axis)]
}

fn planar_layer(triangles: &[([P3; 3], f64)], lo: [f64; 2], hi: [f64; 2],
    mode: BoolMode, tolerance: f64) -> Result<f64, BuildError> {
    let footprint = (hi[0] - lo[0]) * (hi[1] - lo[1]);
    if !footprint.is_finite() || footprint <= 0. { return Err(ambiguous_next()); }
    let mut hits = Vec::new();
    let mut entry = Vec::new();
    for &(corners, facing) in triangles {
        let polygon = crate::footprint::clip(corners.to_vec(), lo, hi);
        let area = crate::footprint::area(&polygon);
        if area <= footprint * 1e-14 { continue; }
        let [low, high] = polygon.iter().fold([f64::INFINITY, f64::NEG_INFINITY],
            |[low, high], p| [low.min(p[2]), high.max(p[2])]);
        let hit = Crossing { low, high, area, facing, polygon };
        if high > tolerance {
            hits.push(hit);
        } else if low >= -tolerance && facing <= -(1. - 1e-9) {
            entry.push(hit);
        }
    }
    hits.sort_by(|a, b| a.low.total_cmp(&b.low));
    let mut first = 0;
    while let Some(hit) = hits.get(first) {
        let depth = hit.low;
        let facing = hit.facing.signum();
        let end = first + hits[first..].partition_point(|hit| hit.low - depth <= tolerance);
        let layer = &hits[first..end];
        if depth <= tolerance || layer.iter().any(|hit| hit.high - depth > tolerance
            || facing * hit.facing < 1. - 1e-9) {
            return Err(ambiguous_next());
        }
        let area: f64 = layer.iter().map(|hit| hit.area).sum();
        let same = |a: f64, b: f64| (a - b).abs() <= footprint * 1e-8;
        if !same(area, footprint) {
            // A notch can hang over a flat, open rim. Only the portion that
            // entered the wall is allowed to exit here, without picking a
            // second depth for the part of the profile in air.
            if mode != BoolMode::Difference || facing < 0. || first != 0
                || !same(area, entry.iter().map(|hit| hit.area).sum()) {
                return Err(ambiguous_next());
            }
            let overlap: f64 = entry.iter().flat_map(|start| layer.iter().map(move |end|
                crate::footprint::overlap(start.polygon.clone(), &end.polygon))).sum();
            if !same(area, overlap) { return Err(ambiguous_next()); }
        }
        match mode {
            BoolMode::Union if facing < 0. => return Ok(depth),
            BoolMode::Difference if facing > 0. => return Ok(depth),
            BoolMode::Difference => first = end,
            _ => return Err(ambiguous_next()),
        }
    }
    Err(BuildError::new("Up to Next found no material boundary in the extrusion direction."))
}
