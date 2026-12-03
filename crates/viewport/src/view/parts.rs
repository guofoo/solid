//! Screen-space edge reach, mesh-local hit payloads and part overlays.
use super::*;
use std::collections::{HashMap, HashSet};

/// A face or edge index in one body's mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Face(u32),
    Edge(u32),
}

/// A part and its local surface point on one displayed mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartHit {
    pub body: u64,
    pub part: Part,
    pub point: V3,
    pub normal: V3,
}

mod edges;

impl SurfaceHit<'_> {
    fn part_hit(self, origin: V3, ray: V3) -> Option<PartHit> {
        let triangle = self.triangle?;
        let mesh = &self.body.mesh;
        let face = *mesh.face_of.get(triangle)?;
        let tri = &mesh.indices[triangle * 3..triangle * 3 + 3];
        let [a,b,c] = [tri[0],tri[1],tri[2]].map(|i|mesh.positions[i as usize].map(f64::from));
        Some(PartHit {
            body: self.body.id, part: Part::Face(face),
            point: to_local_point(&self.body.matrix, add(origin,scale(ray,self.distance))),
            normal: normalize(cross(sub(b,a),sub(c,a))),
        })
    }
}

impl State {
    pub(super) fn parts_active(&self) -> bool {
        self.sketch.is_none() && (self.face_only_picking || self.part_picking && self.tool == Tool::Select)
    }

    pub(super) fn pointer_target(&self, abs: Vec2d) -> (Option<u64>, Option<PartHit>) {
        self.target_at(abs, self.parts_active())
    }

    pub(super) fn target_at(&self, abs: Vec2d, parts: bool) -> (Option<u64>, Option<PartHit>) {
        let (surface, part) = self.hits_at(abs,parts);
        if self.sketch_point_picking {
            if let Some(id) = self.sketch_with_points_at(abs, surface.as_ref().map(|hit| hit.distance)) {
                return (Some(id), None);
            }
        }
        if !self.surface_picking {
            if let Some(plane) = self.plane_border_at(abs, surface.as_ref().map(|hit| hit.distance)) {
                return (Some(plane), None);
            }
        }
        (surface.map(|h| h.body.id), part)
    }

    fn sketch_with_points_at(&self, abs: Vec2d, surface: Option<f64>) -> Option<u64> {
        let (origin, direction) = self.ray_at(abs);
        let front = surface.unwrap_or(f64::INFINITY);
        let idle = self.sketches.iter().map(|shown| &shown.sketch).filter(|s| s.look == SketchLook::Idle);
        let with_points: HashSet<_> = idle.clone().filter(|s| !s.points.is_empty()).map(|s| s.id).collect();
        let mut point_hit = None;
        let mut line_hit = None;
        for sketch in idle.filter(|s| with_points.contains(&s.id)) {
            let world = |p: [f32; 3]| apply(&sketch.matrix, p.map(f64::from));
            for &p in sketch.points.iter() {
                let p = world(p);
                let Some([x, y]) = self.to_window(p) else { continue };
                let distance = (x - abs.x).hypot(y - abs.y);
                let depth = dot(sub(p, origin), direction);
                let key = (distance, depth, sketch.id);
                if distance <= 6. && depth <= front + 1e-6 && point_hit.is_none_or(|best| key < best) {
                    point_hit = Some(key);
                }
            }
            for segment in sketch.lines.iter() {
                let [a, b] = segment.map(world);
                let (Some(a_screen), Some(b_screen)) = (self.to_window(a), self.to_window(b)) else { continue };
                let Some(distance) = self.segment_hit_distance([abs.x, abs.y], a_screen, b_screen) else { continue };
                let delta = sub(b, a);
                let span = length(delta);
                if distance > 5. || span <= 1e-8 { continue; }
                let along = scale(delta, span.recip());
                let t = line_param_nearest_ray(a, along, origin, direction).unwrap_or(0.).clamp(0., span);
                let depth = dot(sub(add(a, scale(along, t)), origin), direction);
                let key = (distance, depth, sketch.id);
                if depth <= front + 1e-6 && line_hit.is_none_or(|best| key < best) { line_hit = Some(key); }
            }
        }
        point_hit.or(line_hit).map(|(_, _, id)| id)
    }

    pub(super) fn other_parts(&self, at: Vec2d) -> Vec<PartHit> {
        let (origin, ray) = self.ray_at(at);
        let forward = dot(ray, self.camera.basis().2);
        let mut hits = self.edges_under_pointer(at);
        self.visit_surfaces(origin, ray, true, |surface| {
            if let Some(hit) = surface.part_hit(origin, ray) {
                hits.push((surface.distance * forward, hit));
            }
            f64::INFINITY
        });
        // At a common boundary prefer the edge. Body and part IDs break ties
        // reproducibly even when roots arrive from the worker in another order.
        let key = |hit: &PartHit| match hit.part {
            Part::Edge(i) => (0,hit.body,i),
            Part::Face(i) => (1,hit.body,i),
        };
        hits.sort_by(|(da,a),(db,b)|da.total_cmp(db).then_with(||key(a).cmp(&key(b))));
        let mut seen = HashSet::new();
        hits.into_iter().filter_map(|(_,h)|seen.insert((h.body,h.part)).then_some(h)).collect()
    }

    fn plane_border_at(&self, abs: Vec2d, surface: Option<f64>) -> Option<u64> {
        let (origin, ray) = self.ray_at(abs);
        let mut best = None;
        for shown in &self.sketches {
            let sketch = &shown.sketch;
            if !matches!(sketch.look, SketchLook::ReferencePlane | SketchLook::PickedPlane) { continue; }
            for segment in sketch.lines.iter() {
                let [a,b] = segment.map(|p| apply(&sketch.matrix, p.map(f64::from)));
                let Some((screen_a, _)) = self.camera.project(a, self.aspect()) else { continue; };
                let Some((screen_b, _)) = self.camera.project(b, self.aspect()) else { continue; };
                let Some(reach) = self.segment_hit_distance([abs.x, abs.y], self.window_xy(screen_a), self.window_xy(screen_b)) else { continue; };
                if reach > 5. { continue; }
                let edge = sub(b, a);
                let span = length(edge);
                if span <= 1e-8 { continue; }
                let along = scale(edge, span.recip());
                let t = line_param_nearest_ray(a, along, origin, ray).unwrap_or(0.).clamp(0., span);
                let depth = dot(sub(add(a, scale(along, t)), origin), ray);
                if !self.camera.draws_depth(depth * dot(ray, self.camera.basis().2)) { continue; }
                if surface.is_some_and(|front| depth >= front - 1e-7) { continue; }
                if best.is_none_or(|(_, near)| depth < near) { best = Some((sketch.id, depth)); }
            }
        }
        best.map(|(id, _)| id)
    }

    fn pointer_hits(&self, abs: Vec2d) -> (Option<SurfaceHit<'_>>, Option<PartHit>) {
        self.hits_at(abs,self.parts_active())
    }

    fn hits_at(&self, abs:Vec2d, parts:bool) -> (Option<SurfaceHit<'_>>, Option<PartHit>) {
        let (o, d) = self.ray_at(abs);
        let surface = self.surface(o, d);
        if !parts || surface.is_some_and(|h| h.triangle.is_none()) {
            return (surface, None);
        }
        let edge = if self.face_only_picking { None } else { self.edge_at(abs) };
        let part = edge.or_else(|| surface?.part_hit(o,d));
        (surface, part)
    }

    pub(super) fn update_hover(&mut self, abs: Vec2d) -> bool {
        let inside = self.rect.contains(abs);
        self.hover_pointer = inside.then_some(abs);
        if matches!(self.drag, Drag::MoveSection { .. } | Drag::Pressed { handle: Some(Handle::Section), .. }) {
            self.overlays_dirty |= self.hover_part.take().is_some();
            self.hover = None;
            self.hover_handle = Some(Handle::Section);
            return true;
        }
        let handle = if inside { self.handle_at(abs) } else { None };
        let (surface, part) = if !inside || matches!(handle, Some(Handle::Arrow(_) | Handle::Ring(_))) || self.sketch.is_some() {
            (None, None)
        } else {
            self.pointer_hits(abs)
        };
        let body = surface.filter(|h| {
            let mesh = &h.body.mesh;
            !self.parts_active() || h.triangle.is_none()
                || (part.is_none() && mesh.face_of.is_empty() && mesh.edge_of.is_empty())
        }).map(|h| h.body.id);
        self.hover_hit = part;
        let part = part.map(|h| (h.body, h.part));
        let changed = (body, handle, part) != (self.hover, self.hover_handle, self.hover_part);
        self.overlays_dirty |= part != self.hover_part;
        (self.hover, self.hover_handle, self.hover_part) = (body, handle, part);
        changed
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum PartGeometry {
    Face(Vec<[u32; 3]>),
    Edge(Vec<[[f32; 3]; 2]>),
}

pub(super) fn part_geometry(mesh: &MeshData, picking: &picking::Picking, part: Part) -> Option<PartGeometry> {
    #[cfg(test)]
    picking::counts::OVERLAY_MEMBERS.set(picking::counts::OVERLAY_MEMBERS.get() + picking.member_count(part));
    let members = picking.members(part);
    match part {
        Part::Face(_) => {
            let tris: Vec<_> = members
                .map(|i| [mesh.indices[3 * i], mesh.indices[3 * i + 1], mesh.indices[3 * i + 2]])
                .collect();
            (!tris.is_empty()).then_some(PartGeometry::Face(tris))
        }
        Part::Edge(_) => {
            let lines: Vec<_> = members.map(|i| mesh.edges[i]).collect();
            (!lines.is_empty()).then_some(PartGeometry::Edge(lines))
        }
    }
}

/// The outline of a face: the triangle sides that no other triangle of the face shares. Corners
/// are matched by position, as a flat-shaded mesh repeats them per face.
fn face_outline(mesh: &MeshData, tris: &[[u32; 3]]) -> Vec<[[f32; 3]; 2]> {
    let key = |i: u32| mesh.positions[i as usize].map(|v| (f64::from(v) * 4096.).round() as i64);
    let mut sides: HashMap<_, (u32, [[f32; 3]; 2])> = HashMap::new();
    for tri in tris {
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            let (ka, kb) = (key(a), key(b));
            if ka == kb {
                continue;
            }
            let side = if ka < kb { (ka, kb) } else { (kb, ka) };
            let segment = [mesh.positions[a as usize], mesh.positions[b as usize]];
            sides.entry(side).or_insert((0, segment)).0 += 1;
        }
    }
    let mut outline: Vec<_> = sides.into_iter().filter(|(_, (n, _))| *n == 1).collect();
    outline.sort_by(|a, b| a.0.cmp(&b.0));
    outline.into_iter().map(|(_, (_, segment))| segment).collect()
}

impl PartGeometry {
    /// The fill or line geometry, and for a face its outline.
    pub(super) fn buffers(self, mesh: &MeshData) -> (Buffers, Option<Buffers>) {
        match self {
            Self::Face(tris) => {
                let outline = face_outline(mesh, &tris);
                let indices = (0..(tris.len() * 3) as u32).collect();
                let positions = tris.iter().flatten().map(|&i| mesh.positions[i as usize]);
                ((indices, sketch::fill_vertices(positions)), (!outline.is_empty()).then(|| line_buffers(&outline)))
            }
            Self::Edge(lines) => (line_buffers(&lines), None),
        }
    }
}

pub(super) struct PartOverlay {
    pub(super) body_index: usize,
    pub(super) body_id: u64,
    pub(super) mesh: Arc<MeshData>,
    pub(super) part: Part,
    pub(super) picked: bool,
    pub(super) geometry: Option<Geometry>,
    /// A face's outline.
    pub(super) outline: Option<Geometry>,
    pub(super) pending: bool,
}

pub(super) struct PreparedOverlay {
    body: u64,
    part: Part,
    mesh: Arc<MeshData>,
    buffers: Option<(Buffers, Option<Buffers>)>,
}

pub(super) type OverlayReply = std::sync::mpsc::Receiver<Vec<PreparedOverlay>>;

fn upload_overlay(cx: &mut Cx, buffers: Option<(Buffers, Option<Buffers>)>) -> (Option<Geometry>, Option<Geometry>) {
    buffers.map_or((None, None), |(fill, outline)| {
        (Some(upload_buffers(cx, fill)), outline.map(|buffer| upload_buffers(cx, buffer)))
    })
}

impl State {
    /// Hover first, then picked parts in the app's order. A picked part is
    /// drawn once even while hovered. Hidden bodies retain their app selection.
    fn overlay_requests(&self) -> Vec<(u64, Part, bool)> {
        if !self.parts_active() || (self.hover_part.is_none() && self.picked_parts.is_empty()) {
            return Vec::new();
        }
        let shown: HashSet<_> = self.shown.iter().map(|s| s.body.id).collect();
        let mut seen = HashSet::new();
        let mut requests: Vec<_> = self
            .picked_parts
            .iter()
            .copied()
            .filter(|&(id, p)| shown.contains(&id) && seen.insert((id, p)))
            .map(|(id, p)| (id, p, true))
            .collect();
        if let Some((id, p)) = self.hover_part {
            if shown.contains(&id) && !seen.contains(&(id, p)) {
                requests.insert(0, (id, p, false));
            }
        }
        requests
    }

    pub(super) fn sync_overlays(&mut self, cx: &mut Cx) {
        if !std::mem::take(&mut self.overlays_dirty) {
            return;
        }
        let requests = self.overlay_requests();
        if requests.is_empty() {
            self.overlays.clear();
            return;
        }
        let mut old: HashMap<_, _> = self
            .overlays
            .drain(..)
            .map(|o| ((o.body_id, o.part), o))
            .collect();
        let shown: HashMap<_, _> = self
            .shown
            .iter()
            .enumerate()
            .map(|(i, s)| (s.body.id, (i, s)))
            .collect();
        let mut inline = replacement::INLINE_PRIMITIVES / 4;
        for (body_id, part, picked) in requests {
            let (body_index, shown) = shown[&body_id];
            let mesh = &shown.body.mesh;
            let members = shown.render.picking.member_count(part);
            let (geometry, outline, pending) = match old.remove(&(body_id, part)) {
                // An overlay made before the body's picking groups were ready drew nothing:
                // make it again rather than keep the empty one (v0.34, lit edges of Edges).
                Some(old) if Arc::ptr_eq(mesh, &old.mesh) && (old.geometry.is_some() || old.pending) => (old.geometry, old.outline, old.pending),
                _ if members > inline => (None, None, true),
                _ => {
                    inline -= members;
                    let buffers = part_geometry(mesh, &shown.render.picking, part).map(|data| data.buffers(mesh));
                    let (geometry, outline) = upload_overlay(cx, buffers);
                    (geometry, outline, false)
                }
            };
            self.overlays.push(PartOverlay {
                body_index,
                body_id,
                mesh: Arc::clone(mesh),
                part,
                picked,
                geometry,
                outline,
                pending,
            });
        }
        self.prepare_overlays();
    }

    fn prepare_overlays(&mut self) {
        if self.overlay_reply.is_some() { return; }
        let requests: Vec<_> = self.overlays.iter().filter(|overlay| overlay.pending)
            .map(|overlay| (overlay.body_id, overlay.part, overlay.mesh.clone(),
                self.shown[overlay.body_index].render.picking.clone()))
            .collect();
        if requests.is_empty() { return; }
        let (send, reply) = std::sync::mpsc::channel();
        self.overlay_reply = Some(reply);
        self.section_worker.get_or_insert_with(section::SectionWorker::new).prepare(move || {
            let ready = requests.into_iter().map(|(body, part, mesh, picking)| {
                let buffers = part_geometry(&mesh, &picking, part).map(|data| data.buffers(&mesh));
                PreparedOverlay { body, part, mesh, buffers }
            }).collect();
            if send.send(ready).is_ok() {
                makepad_widgets::makepad_platform::thread::SignalToUI::set_ui_signal();
            }
        });
    }

    pub(super) fn receive_overlays(&mut self, cx: &mut Cx) -> bool {
        let Some(reply) = &self.overlay_reply else { return false };
        let ready = match reply.try_recv() {
            Ok(ready) => ready,
            Err(std::sync::mpsc::TryRecvError::Empty) => return false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.overlay_reply = None;
                return false;
            }
        };
        self.overlay_reply = None;
        let mut changed = false;
        for ready in ready {
            if let Some(overlay) = self.overlays.iter_mut().find(|o| o.pending && o.body_id == ready.body
                && o.part == ready.part && Arc::ptr_eq(&o.mesh, &ready.mesh))
            {
                (overlay.geometry, overlay.outline) = upload_overlay(cx, ready.buffers);
                overlay.pending = false;
                changed = true;
            }
        }
        if !self.overlays_dirty { self.prepare_overlays(); }
        changed
    }
}

impl SolidViewport {
    /// Enables part hover and click reporting in Select, outside sketch mode.
    pub fn set_part_picking(&mut self, cx: &mut Cx, on: bool) {
        if self.state.part_picking != on {
            self.state.part_picking = on;
            self.state.pressed_part = None;
            self.state.hover_part = None;
            self.state.refresh_hover = true;
            self.state.overlays_dirty = true;
            self.area.redraw(cx);
        }
    }

    /// Prefer the surface face and suspend tool handles while a face is requested.
    fn set_face_only_picking(&mut self, cx: &mut Cx, on: bool) {
        if self.state.face_only_picking != on {
            self.end_press(cx);
            self.state.face_only_picking = on;
            self.state.refresh_hover = true;
            self.state.overlays_dirty = true;
            self.area.redraw(cx);
        }
    }

    /// Replaces the app-owned picked parts, retained across tool and scene changes.
    pub fn set_picked_parts(&mut self, cx: &mut Cx, parts: Vec<(u64, Part)>) {
        if self.state.picked_parts != parts {
            // A consumed pick may also be the last pointer hit. A rebuild under
            // that stationary position must not light it again on the result.
            if !self.state.picked_parts.is_empty() && parts.is_empty()
                && self.state.hover_part.is_none_or(|p| self.state.picked_parts.contains(&p)) {
                self.state.hover_pointer = None;
                self.state.hover_hit = None;
                self.state.hover_part = None;
            }
            self.state.picked_parts = parts;
            self.state.overlays_dirty = true;
            self.area.redraw(cx);
        }
    }

    pub(super) fn draw_parts(&mut self, cx: &mut Cx2d, px: f32, w: f32, h: f32) {
        for overlay in &self.state.overlays {
            let Some(g) = &overlay.geometry else {
                continue;
            };
            let model = self.state.camera.model_matrix(&self.state.shown[overlay.body_index].body.matrix);
            let plane = self.state.clip_uniform(overlay.body_id);
            self.draw_fill.clip_plane = plane;
            self.draw_edge.clip_plane = plane;
            let (color, width, bias) = overlay_style(overlay.picked);
            match overlay.part {
                Part::Face(_) => {
                    self.draw_fill.depth_factor = OUTLINE_DEPTH;
                    self.draw_fill.model = model;
                    self.draw_fill.color = color;
                    self.draw_fill.draw(cx, g);
                    // The outline shows the face's extent, also where its tint is faint.
                    if let Some(outline) = &overlay.outline {
                        self.draw_edge.depth_factor = bias;
                        self.draw_edge.model = model;
                        self.draw_edge.color = vec4(color.x, color.y, color.z, 1.);
                        self.draw_edge.params = vec4(FACE_OUTLINE * width * px, 1., w, h);
                        self.draw_edge.draw(cx, outline);
                    }
                }
                Part::Edge(_) => {
                    // A picked edge in an inside corner lies under the faces that meet there:
                    // pull it further forward so it stays lit (v0.34, a Fillet's edges).
                    self.draw_edge.depth_factor = if overlay.picked { PICKED_EDGE_DEPTH } else { bias };
                    self.draw_edge.model = model;
                    self.draw_edge.color = vec4(color.x, color.y, color.z, 1.);
                    self.draw_edge.params = vec4(width * px, 1., w, h);
                    self.draw_edge.draw(cx, g);
                }
            }
        }
    }
}

/// A face's outline is this fraction of an edge's width.
const FACE_OUTLINE: f32 = 0.6;

/// How far forward a picked edge is drawn, as a factor of its depth.
const PICKED_EDGE_DEPTH: f32 = 1. - 4e-4;

fn overlay_style(picked: bool) -> (Vec4f, f32, f32) {
    if picked {
        (vec4(1., 0.30, 0.025, 0.60), 4.5, 1. - 6. * f32::EPSILON)
    } else {
        (vec4(1., 0.70, 0.15, 0.35), 3.25, 1. - 4. * f32::EPSILON)
    }
}

impl SolidViewportRef {
    pub fn set_part_picking(&self, cx: &mut Cx, on: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_part_picking(cx, on);
        }
    }

    pub fn set_picked_parts(&self, cx: &mut Cx, parts: Vec<(u64, Part)>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_picked_parts(cx, parts);
        }
    }
}

#[cfg(test)]
mod tests;

impl SolidViewportRef {
    pub fn set_face_only_picking(&self, cx: &mut Cx, on: bool) {
        if let Some(mut view) = self.borrow_mut() {
            view.set_face_only_picking(cx, on);
        }
    }
}
