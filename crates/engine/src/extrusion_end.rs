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

/// A boundary of an exact planar body, clipped to the conservative profile footprint.
struct Crossing {
    low: f64,
    high: f64,
    area: f64,
    facing: f64,
}

fn clip_to_half_plane(poly: Vec<P3>, axis: usize, bound: f64, sign: f64) -> Vec<P3> {
    let mut clipped = Vec::new();
    let Some(&last) = poly.last() else { return clipped };
    let mut a = last;
    for b in poly {
        let (da, db) = (sign * (a[axis] - bound), sign * (b[axis] - bound));
        if (da >= 0.) != (db >= 0.) {
            let mix = da / (da - db);
            clipped.push(std::array::from_fn(|i| a[i] + mix * (b[i] - a[i])));
        }
        if db >= 0. { clipped.push(b); }
        a = b;
    }
    clipped
}

fn next_layer(sweep: &Sweep<'_>, mesh: &Mesh, mode: BoolMode) -> Result<f64, BuildError> {
    let ambiguous = || BuildError::new("Up to Next could not verify one flat boundary across the whole profile.");
    // The tessellation describes planar faces exactly. Curved faces can reach
    // somewhere between their triangles, so there is no proof from this mesh.
    if !mesh.exact || mesh.face_info.iter().any(|f| f.normal.is_none()) {
        return Err(BuildError::new("Up to Next needs an exact body with flat faces."));
    }
    let [lo, hi] = sweep.profile_bounds();
    let footprint = (hi[0] - lo[0]) * (hi[1] - lo[1]);
    if !footprint.is_finite() || footprint <= 0. { return Err(ambiguous()); }
    let (u, v, _) = sweep.frame.axes();
    let axes = [u, v, sweep.direction()];
    let origin = sweep.frame.position;
    let scale = mesh.exact_bounds.into_iter().flatten().flatten().chain(origin)
        .map(f64::abs).fold(1., f64::max);
    let tolerance = (128. * f64::EPSILON * scale).max(1e-8);
    let mut hits = Vec::new();
    for (triangle, &f) in mesh.indices.chunks_exact(3).zip(&mesh.face_of) {
        let mut poly: Vec<_> = triangle.iter().map(|&i| {
            let delta = sub(mesh.source_positions[i as usize], origin);
            axes.map(|axis| dot(delta, axis))
        }).collect();
        for i in 0..2 {
            poly = clip_to_half_plane(poly, i, lo[i], 1.);
            poly = clip_to_half_plane(poly, i, hi[i], -1.);
        }
        let Some(&first) = poly.first() else { continue };
        let mut low = first[2];
        let mut high = first[2];
        for p in &poly {
            low = low.min(p[2]);
            high = high.max(p[2]);
        }
        if high <= tolerance { continue; }
        // Triangulate the clipped polygon about its first point in sketch UV.
        let area = poly.get(1..).unwrap_or(&[]).windows(2).map(|pair| {
            let a = sub(pair[0], first);
            let b = sub(pair[1], first);
            a[0] * b[1] - a[1] * b[0]
        }).sum::<f64>().abs() / 2.;
        if area > footprint * 1e-14 {
            let facing = dot(mesh.face_info[f as usize].normal.unwrap(), axes[2]);
            hits.push(Crossing { low, high, area, facing });
        }
    }
    hits.sort_by(|a, b| a.low.total_cmp(&b.low));
    let mut hits = hits.iter().peekable();
    while let Some(first) = hits.next() {
        let depth = first.low;
        let facing = first.facing.signum();
        let coplanar = |hit: &Crossing| {
            hit.high - depth <= tolerance && facing * hit.facing >= 1. - 1e-9
        };
        if depth <= tolerance || !coplanar(first) { return Err(ambiguous()); }
        let mut area = first.area;
        while let Some(hit) = hits.next_if(|hit| hit.low - depth <= tolerance) {
            if !coplanar(hit) { return Err(ambiguous()); }
            area += hit.area;
        }
        if (area - footprint).abs() > footprint * 1e-8 { return Err(ambiguous()); }
        match mode {
            BoolMode::Union if facing < 0. => return Ok(depth),
            BoolMode::Difference if facing > 0. => return Ok(depth),
            BoolMode::Difference => continue,
            _ => return Err(ambiguous()),
        }
    }
    Err(BuildError::new("Up to Next found no material boundary in the extrusion direction."))
}
