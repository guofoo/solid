use super::*;

impl DrawSolidBody {
    pub(super) fn draw(&mut self, cx: &mut CxDraw, mesh: &Geometry) {
        self.draw_vars.geometry_id = Some(mesh.geometry_id());
        if self.draw_vars.can_instance() {
            let new_area = cx.add_instance(&mut self.draw_vars);
            self.draw_vars.area = cx.update_area_refs(self.draw_vars.area, new_area);
        }
    }
}

impl DrawSolidEdge {
    pub(super) fn draw(&mut self, cx: &mut CxDraw, mesh: &Geometry) {
        self.draw_vars.geometry_id = Some(mesh.geometry_id());
        if self.draw_vars.can_instance() {
            let new_area = cx.add_instance(&mut self.draw_vars);
            self.draw_vars.area = cx.update_area_refs(self.draw_vars.area, new_area);
        }
    }
}

pub(super) const AXIS_COLORS: [[f32; 3]; 3] = [[0.86, 0.22, 0.20], [0.22, 0.66, 0.26], [0.20, 0.42, 0.90]];

// Coplanar outlines precede their face by a few depth-buffer rounding units.
// Changing the world-space distance to the eye would expose covered edges.
pub(super) const OUTLINE_DEPTH: f32 = 1.0 - 2.0 * f32::EPSILON;

// Geometry.

/// The buffers of a body's faces: position (w = 1) and normal (w = 0) per vertex.
pub(super) fn face_geometry(cx: &mut Cx, mesh: &MeshData) -> Geometry {
    upload_buffers(cx, face_buffers(mesh))
}

pub(super) type Buffers = (Vec<u32>, Vec<f32>);

pub(super) fn face_buffers(mesh: &MeshData) -> Buffers {
    let mut vertices = Vec::with_capacity(mesh.positions.len() * 8);
    for (p, n) in mesh.positions.iter().zip(&mesh.normals) {
        vertices.extend_from_slice(&[p[0], p[1], p[2], 1.0, n[0], n[1], n[2], 0.0]);
    }
    (mesh.indices.clone(), vertices)
}

pub(super) fn upload_buffers(cx: &mut Cx, (indices, vertices): Buffers) -> Geometry {
    let geometry = Geometry::new(cx);
    geometry.update(cx, indices, vertices);
    geometry
}

/// The buffers of line segments: a quad per segment, see the edge shader.
pub(super) fn line_geometry(cx: &mut Cx, segments: &[[[f32; 3]; 2]]) -> Geometry {
    let (indices, vertices) = line_buffers(segments);
    let geometry = Geometry::new(cx);
    geometry.update(cx, indices, vertices);
    geometry
}

pub(super) fn line_buffers(segments: &[[[f32; 3]; 2]]) -> (Vec<u32>, Vec<f32>) {
    let mut vertices = Vec::with_capacity(segments.len() * 32);
    let mut indices = Vec::with_capacity(segments.len() * 6);
    for [a, b] in segments {
        let first = (vertices.len() / 8) as u32;
        for (side, end) in [(-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] {
            vertices.extend_from_slice(&[a[0], a[1], a[2], side, b[0], b[1], b[2], end]);
        }
        indices.extend_from_slice(&[first, first + 1, first + 2, first + 2, first + 1, first + 3]);
    }
    (indices, vertices)
}

/// The ground grid's lines every `step` out to `extent`. The lines through the origin are left to
/// the coloured axes, and a minor grid leaves out the lines the major grid draws.
pub(super) fn grid_lines(step: f32, extent: f32, major: bool) -> Vec<[[f32; 3]; 2]> {
    let mut lines = Vec::new();
    let n = (extent / step).round() as i32;
    for i in -n..=n {
        if i == 0 || (!major && i % 5 == 0) {
            continue;
        }
        let t = i as f32 * step;
        lines.push([[t, 0.0, -extent], [t, 0.0, extent]]);
        lines.push([[-extent, 0.0, t], [extent, 0.0, t]]);
    }
    lines
}

/// A ring of points round the Y axis.
fn circle(radius: f32, y: f32, n: usize) -> Vec<[f32; 3]> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            [radius * a.cos(), y, radius * a.sin()]
        })
        .collect()
}

/// An arrow of length 1 along +Y from the origin: a thin shaft and a cone tip.
pub(super) fn arrow_mesh() -> MeshData {
    let n = 16;
    let mut m = MeshData::default();
    let shaft = 0.014;
    let (tip_from, tip_radius) = (0.78, 0.05);
    // The shaft: two rings joined by quads, normals pointing outward.
    let (lo, hi) = (circle(shaft, 0.0, n), circle(shaft, tip_from, n));
    for i in 0..n {
        let normal = [lo[i][0] / shaft, 0.0, lo[i][2] / shaft];
        m.positions.push(lo[i]);
        m.normals.push(normal);
        m.positions.push(hi[i]);
        m.normals.push(normal);
    }
    for i in 0..n as u32 {
        let j = (i + 1) % n as u32;
        let (a, b, c, d) = (i * 2, i * 2 + 1, j * 2, j * 2 + 1);
        // Both windings, as for the ring: a handle is seen from every side.
        m.indices.extend_from_slice(&[a, b, c, c, b, d, a, c, b, c, d, b]);
    }
    // The tip: a fan from the apex to a ring.
    let base = circle(tip_radius, tip_from, n);
    let first = m.positions.len() as u32;
    for p in &base {
        m.positions.push(*p);
        m.normals.push([p[0] / tip_radius, 0.25, p[2] / tip_radius]);
    }
    let apex = m.positions.len() as u32;
    m.positions.push([0.0, 1.0, 0.0]);
    m.normals.push([0.0, 1.0, 0.0]);
    for i in 0..n as u32 {
        let j = (i + 1) % n as u32;
        m.indices.extend_from_slice(&[first + i, apex, first + j, first + i, first + j, apex]);
    }
    m
}

/// A thin ring of radius 1 round the Y axis.
pub(super) fn ring_mesh() -> MeshData {
    let (segments, sides, tube) = (72usize, 8usize, 0.012f32);
    let mut m = MeshData::default();
    for i in 0..segments {
        let a = i as f32 / segments as f32 * std::f32::consts::TAU;
        let (ca, sa) = (a.cos(), a.sin());
        for j in 0..sides {
            let b = j as f32 / sides as f32 * std::f32::consts::TAU;
            let (cb, sb) = (b.cos(), b.sin());
            m.positions.push([(1.0 + tube * cb) * ca, tube * sb, (1.0 + tube * cb) * sa]);
            m.normals.push([cb * ca, sb, cb * sa]);
        }
    }
    let (segments, sides) = (segments as u32, sides as u32);
    for i in 0..segments {
        let i2 = (i + 1) % segments;
        for j in 0..sides {
            let j2 = (j + 1) % sides;
            let (a, b, c, d) = (i * sides + j, i2 * sides + j, i * sides + j2, i2 * sides + j2);
            // Both windings: the ring is seen from every side and is too thin to tell.
            m.indices.extend_from_slice(&[a, c, b, b, c, d, a, b, c, b, d, c]);
        }
    }
    m
}

/// The matrix that puts a unit handle (drawn along or round +Y) at `pivot`, turned to `axis` and
/// scaled to `size`.
fn handle_matrix(axis: usize, pivot: V3, size: f64) -> M34 {
    arrow_matrix(crate::math::axis(axis), pivot, size)
}

pub(super) fn arrow_matrix(y: V3, pivot: V3, size: f64) -> M34 {
    let (z, x) = plane_basis(y);
    [
        [x[0] * size, y[0] * size, z[0] * size, pivot[0]],
        [x[1] * size, y[1] * size, z[1] * size, pivot[1]],
        [x[2] * size, y[2] * size, z[2] * size, pivot[2]],
    ]
}

impl SolidViewport {
    pub(super) fn draw_object_handles(&mut self, cx: &mut Cx2d, depth_band: f32) {
        let s = &self.state;
        // The handles of the active tool, in front of everything.
        if s.face_only_picking { return; }
        let Some(pivot) = s.pivot() else {
            return;
        };
        let size = s.handle_size(pivot);
        let active = match &s.drag {
            Drag::MoveAxis { axis, .. } => Some(Handle::Arrow(*axis)),
            Drag::Rotate { axis, .. } => Some(Handle::Ring(*axis)),
            _ => s.hover_handle,
        };
        let (mesh, make): (&Option<Geometry>, fn(usize) -> Handle) = match s.tool {
            Tool::Select => return,
            Tool::Move => (&s.arrow, Handle::Arrow),
            Tool::Rotate => (&s.ring, Handle::Ring),
        };
        let Some(mesh) = mesh else {
            return;
        };
        for i in 0..3 {
            let c = AXIS_COLORS[i];
            if !s.handle_visible(make(i), pivot, size) { continue; }
            let lit = active == Some(make(i));
            self.draw_body.model = s.camera.model_matrix(&handle_matrix(i, pivot, size));
            self.draw_body.color = vec4(c[0], c[1], c[2], 1.0);
            self.draw_body.tint = if lit { vec4(1.0, 0.82, 0.18, 1.0) } else { vec4(c[0], c[1], c[2], 0.82) };
            self.draw_body.tune = vec4(HANDLE_DEPTH_SCALE, 0.0, 0.0, depth_band);
            self.draw_body.draw(cx, mesh);
        }
    }
}
