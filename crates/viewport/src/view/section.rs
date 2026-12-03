//! World-space section and display settings.
use super::*;
use std::sync::mpsc;
use makepad_widgets::makepad_platform::thread::SignalToUI;

mod worker;
#[cfg(test)]
thread_local! { pub(in crate::view) static CUTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
pub(super) use worker::SectionWorker;
pub(super) use worker::PreparedCut;

/// Everything on the side the normal points to is cut away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub point: [f64; 3],
    pub normal: [f64; 3],
}

/// Body rendering mode. Picking uses the same visible surfaces in every mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Display {
    #[default]
    ShadedEdges,
    Shaded,
    Wireframe,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plane {
    pub(super) normal: V3,
    pub(super) offset: f64,
}

impl Section {
    /// Does the displayed section contain this mesh-local point after rebuilding?
    pub fn contains_cap_point(self, mesh: &MeshData, matrix: &M34, point: V3) -> bool {
        let plane = self.local(matrix);
        if plane.distance(point).abs() > 1e-6 { return false; }
        let eye = add(point, plane.normal);
        let dir = scale(plane.normal, -1.);
        cap_triangles(mesh, plane).into_iter().any(|[a, b, c]| ray_triangle(eye, dir, a, b, c).is_some())
    }

    pub(super) fn local(self, matrix: &M34) -> Plane {
        let n = normalize(self.normal);
        Plane {
            normal: to_local_dir(matrix, n),
            offset: dot(n, sub(origin(matrix), self.point)),
        }
    }
}

impl Plane {
    pub(super) fn distance(self, p: V3) -> f64 {
        dot(self.normal, p) + self.offset
    }

    /// A face on the plane stays whole, even if reconstructing the ray hit would
    /// move it a few ulps across the plane. The GPU interpolates vertex distances too.
    pub(super) fn keeps_hit(self, triangle: [V3; 3], hit: V3) -> bool {
        triangle.into_iter().all(|p| self.distance(p) <= 0.) || self.distance(hit) <= 0.
    }

    pub(super) fn uniform(self) -> Vec4f {
        let [x, y, z] = self.normal.map(|v| v as f32);
        vec4(x, y, z, self.offset as f32)
    }

    /// Intersect from the kept endpoint every time so neighbours agree on a shared edge.
    fn segment(self, tri: [V3; 3]) -> Option<[V3; 2]> {
        let ds = tri.map(|p| self.distance(p));
        let mut cut = [[0.; 3]; 2];
        let mut count = 0;
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            if (ds[a] > 0.) == (ds[b] > 0.) {
                continue;
            }
            let (a, b) = if ds[a] <= 0. { (a, b) } else { (b, a) };
            cut[count] = add(tri[a], scale(sub(tri[b], tri[a]), ds[a] / (ds[a] - ds[b])));
            count += 1;
        }
        (count == 2 && cut[0] != cut[1]).then_some(cut)
    }
}

// Slice the closed mesh into line segments. Between consecutive endpoint heights their
// left-to-right order is constant. Even/odd pairs bound strips of material, including
// disjoint islands and the two sides of a hollow wall. No contour welding tolerance.
pub(super) fn cap_triangles(mesh: &MeshData, plane: Plane) -> Vec<[V3; 3]> {
    // A plane outside the bounds cannot intersect a triangle.
    let min = mesh.min.map(f64::from);
    let max = mesh.max.map(f64::from);
    let corner = |high| {
        std::array::from_fn(|i| {
            if (plane.normal[i] >= 0.) == high {
                max[i]
            } else {
                min[i]
            }
        })
    };
    if plane.distance(corner(true)) <= 0. || plane.distance(corner(false)) > 0. {
        return Vec::new();
    }
    let (u, v) = plane_basis(plane.normal);
    struct Span {
        lo: f64,
        hi: f64,
        a: V3,
        b: V3,
    }
    impl Span {
        fn at(&self, h: f64) -> V3 {
            if h == self.hi {
                return self.b;
            }
            add(
                self.a,
                scale(sub(self.b, self.a), (h - self.lo) / (self.hi - self.lo)),
            )
        }
    }

    let mut spans = Vec::new();
    let mut levels = Vec::new();
    for tri in mesh.indices.chunks_exact(3) {
        let pts = [tri[0], tri[1], tri[2]].map(|i| mesh.positions[i as usize].map(f64::from));
        let Some([a, b]) = plane.segment(pts) else {
            continue;
        };
        let (ha, hb) = (dot(v, a), dot(v, b));
        if ha == hb {
            continue;
        }
        let (a, b, lo, hi) = if ha < hb {
            (a, b, ha, hb)
        } else {
            (b, a, hb, ha)
        };
        spans.push(Span { lo, hi, a, b });
        levels.extend([lo, hi]);
    }
    levels.sort_unstable_by(f64::total_cmp);
    levels.dedup();
    spans.sort_unstable_by(|a, b| a.lo.total_cmp(&b.lo));
    let mut active: Vec<usize> = Vec::new();
    let mut pending = (0..spans.len()).peekable();
    let mut triangles = Vec::new();
    let mut finish = |(l, r): (usize, usize), lo, hi| {
        let (left, right) = (&spans[l], &spans[r]);
        let (a, b, c, d) = (left.at(lo), right.at(lo), right.at(hi), left.at(hi));
        for [a, b, c] in [[a, b, c], [a, c, d]] {
            if dot(cross(sub(b, a), sub(c, a)), plane.normal) > 0. {
                triangles.push([a, b, c]);
            }
        }
    };
    // One trapezoid lasts until either of its two edges changes. An endpoint on
    // another bore does not subdivide this strip of material.
    let mut open = std::collections::HashMap::new();
    let mut next = std::collections::HashMap::new();
    for heights in levels.windows(2) {
        let (lo, hi) = (heights[0], heights[1]);
        active.retain(|&i| spans[i].hi > lo);
        while let Some(i) = pending.next_if(|&i| spans[i].lo <= lo) { active.push(i); }
        if active.len() % 2 == 0 {
            let mid = lo + (hi - lo) * 0.5;
            active.sort_unstable_by(|&a, &b| dot(u, spans[a].at(mid)).total_cmp(&dot(u, spans[b].at(mid))));
            for pair in active.chunks_exact(2) {
                let edges = (pair[0], pair[1]);
                next.insert(edges, open.remove(&edges).unwrap_or(lo));
            }
        }
        for (edges, start) in open.drain() { finish(edges, start, lo); }
        std::mem::swap(&mut open, &mut next);
    }
    if let Some(&end) = levels.last() {
        for (edges, start) in open { finish(edges, start, end); }
    }
    triangles
}

/// Where the plane cuts the mesh's triangles: the outline of the cap, drawn like an edge so that
/// the cut reads as clearly as the body's own edges. A triangle that only touches the plane, or
/// lies in it, gives nothing.
pub(super) fn cut_segments(mesh: &MeshData, plane: Plane) -> Vec<[V3; 2]> {
    mesh.indices
        .chunks_exact(3)
        .filter_map(|tri| plane.segment([tri[0], tri[1], tri[2]].map(|i| mesh.positions[i as usize].map(f64::from))))
        .collect()
}

pub(super) struct BodySection {
    pub(super) mesh: Arc<MeshData>,
    matrix: M34,
    bounds: [V3; 2],
    pub section: Section,
    pub plane: Plane,
    pub triangles: Vec<[V3; 3]>,
    pub picking: picking::Tree,
    pub geometry: Option<Geometry>,
    /// The cap's outline (`cut_segments`), or None when the plane misses the body.
    pub outline: Option<Geometry>,
}

pub(super) struct BodyDraw {
    pub fill: bool,
    pub outlines: bool,
    /// Wireframe draws the outline of curved faces as well (a sphere has no sharp edge).
    pub silhouette: bool,
    pub edge: Vec4f,
    pub cap: Vec4f,
}

impl State {
    pub(super) fn body_draw(&self, body: &SceneBody, style: &BodyStyle) -> BodyDraw {
        let rgb = body.color.map(|v| f32::from(v) / 255.);
        let tint = style.tint;
        let shade = |factor| {
            let [r, g, b] = std::array::from_fn(|i| {
                rgb[i] * factor * (1. - tint.w) + [tint.x, tint.y, tint.z][i] * tint.w
            });
            vec4(r, g, b, 1.)
        };
        BodyDraw {
            fill: self.display != Display::Wireframe,
            outlines: self.display != Display::Shaded,
            silhouette: self.display == Display::Wireframe,
            edge: if self.display == Display::Wireframe {
                shade(0.55)
            } else {
                style.edge
            },
            cap: shade(0.42),
        }
    }

    pub(super) fn queue_section_offset(&mut self, section: Section) {
        self.section = Some(section);
        let worker = self.section_worker.get_or_insert_with(SectionWorker::new);
        worker.request(self.section_scene.clone(), section);
    }

    pub(super) fn receive_section(&mut self, cx: &mut Cx) -> bool {
        let Some(worker) = &self.section_worker else { return false };
        let Some(frame) = worker.latest(&self.section_scene) else { return false };
        self.sections = frame.cuts.into_iter().zip(frame.scene.iter()).map(|(cut, body)| {
            (body.id, cut.install(cx, body))
        }).collect();
        self.center_section(frame.section);
        self.refresh_section_hits();
        true
    }

    pub(super) fn sync_sections(&mut self, cx: &mut Cx) {
        if let Some(worker) = &self.section_worker { worker.cancel_offset(); }
        let Some(section) = self.section else {
            self.section_scene = Arc::default();
            self.section_center = None;
            self.sections.clear();
            return;
        };
        // Changing scene or section directly also invalidates outstanding drag results.
        self.section_scene = self.shown.iter().map(|s| s.body.clone()).collect();
        let mesh_matches = |cut: &BodySection, body: &SceneBody| {
            cut.matrix == body.matrix && Arc::ptr_eq(&cut.mesh, &body.mesh)
        };
        let triangles: usize = self.section_scene.iter().map(|body| body.mesh.indices.len() / 3).sum();
        if triangles > replacement::INLINE_PRIMITIVES {
            let matching_scene = self.sections.len() == self.section_scene.len()
                && self.section_scene.iter().all(|body| {
                    self.sections.get(&body.id).is_some_and(|cut|
                        mesh_matches(cut, body) && cut.section.normal == section.normal)
                });
            if !matching_scene { self.sections.clear(); }
            self.center_section(section);
            if !matching_scene || self.sections.values().any(|cut| cut.section != section) {
                self.queue_section_offset(section);
            }
            return;
        }
        let mut old = std::mem::take(&mut self.sections);
        for body in self.section_scene.iter() {
            let plane = section.local(&body.matrix);
            let cached = old.remove(&body.id).filter(|s| s.plane == plane && mesh_matches(s, body));
            self.sections.insert(body.id, cached.unwrap_or_else(|| PreparedCut::new(body, section).install(cx, body)));
        }
        self.center_section(section);
    }

    pub(super) fn center_section(&mut self, section: Section) {
        let mut low = [f64::INFINITY; 3];
        let mut high = [f64::NEG_INFINITY; 3];
        for cut in self.sections.values() {
            for i in 0..3 {
                low[i] = low[i].min(cut.bounds[0][i]);
                high[i] = high[i].max(cut.bounds[1][i]);
            }
        }
        let middle = if low[0].is_finite() {
            Some(scale(add(low, high), 0.5))
        } else {
            selection_pivot(self.shown.iter().map(|s| &s.body))
        };
        let normal = normalize(section.normal);
        self.section_center = middle.map(|p| sub(p, scale(normal, dot(sub(p, section.point), normal))));
    }

    fn section_handle(&self) -> Option<(V3, V3, f64)> {
        let pivot = self.section_center?;
        let size = self.handle_size(pivot);
        let normal = normalize(self.section?.normal);
        self.handle_visible(Handle::Section, pivot, size).then_some((pivot, normal, size))
    }

    pub(super) fn section_handle_at(&self, abs: Vec2d) -> bool {
        let Some((pivot, normal, size)) = self.section_handle() else { return false };
        let point = |fraction| self.to_window(add(pivot, scale(normal, size * fraction)));
        point(0.12).zip(point(1.0))
            .and_then(|(a, b)| self.segment_hit_distance([abs.x, abs.y], a, b))
            .is_some_and(|distance| distance < HANDLE_REACH)
    }

    pub(super) fn start_section_drag(&self, at: Vec2d) -> Drag {
        let Some((pivot, normal, size)) = self.section_handle() else { return Drag::None };
        let (o, d) = self.ray_at(at);
        let tip = add(pivot, scale(normal, size));
        let projected = self.to_window(pivot).zip(self.to_window(tip));
        // The cone tip is still a grip when projected end-on. In that view drag up or down.
        let last = projected.filter(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) >= 12.0)
            .and_then(|_| line_param_nearest_ray(pivot, normal, o, d));
        Drag::MoveSection { pivot, normal, last }
    }

    pub(super) fn change_section(&mut self, cx: &mut Cx, section: Option<Section>) {
        if section.map(|s| s.normal) != self.section.map(|s| s.normal)
            && matches!(self.drag, Drag::MoveSection { .. } | Drag::Pressed { handle: Some(Handle::Section), .. })
        {
            self.drag = Drag::None;
        }
        self.section = section;
        self.sync_sections(cx);
        self.refresh_section_hits();
    }

    fn refresh_section_hits(&mut self) {
        self.refresh_hover = true;
        // The press stored hits for the old half-space.
        if matches!(self.drag, Drag::Pressed { handle: None, .. }) {
            let (body, part) = self.pointer_target(self.last_abs);
            self.pressed_part = part;
            if let Drag::Pressed { body: old, .. } = &mut self.drag {
                *old = body;
            }
        }
    }

    pub(super) fn clip_uniform(&self, id: u64) -> Vec4f {
        self.sections
            .get(&id)
            .map_or_else(Vec4f::default, |s| s.plane.uniform())
    }
}

impl SolidViewport {
    pub(super) fn draw_section_handle(&mut self, cx: &mut Cx2d, depth_band: f32) {
        let Some((pivot, normal, size)) = self.state.section_handle() else { return };
        let Some(arrow) = &self.state.arrow else { return };
        let lit = self.state.hover_handle == Some(Handle::Section)
            || matches!(self.state.drag, Drag::MoveSection { .. });
        self.draw_body.model = self.state.camera.model_matrix(&arrow_matrix(normal, pivot, size));
        self.draw_body.color = if lit { vec4(0.05, 0.74, 0.75, 1.) } else { vec4(0.04, 0.53, 0.57, 1.) };
        self.draw_body.tint = Vec4f::default();
        self.draw_body.tune = vec4(HANDLE_DEPTH_SCALE, 1.0, 0.0, depth_band);
        self.draw_body.draw(cx, arrow);
    }

    /// Set a world-space section. Passing None shows the entire scene again.
    pub fn set_section(&mut self, cx: &mut Cx, section: Option<Section>) {
        if self.state.section != section {
            match (self.state.section, section) {
                (Some(old), Some(new)) if old.normal == new.normal => self.state.queue_section_offset(new),
                _ => self.state.change_section(cx, section),
            }
            self.area.redraw(cx);
        }
    }

    /// Set how body faces and outlines are drawn.
    pub fn set_display(&mut self, cx: &mut Cx, display: Display) {
        if self.state.display != display {
            self.state.display = display;
            self.area.redraw(cx);
        }
    }
}

impl SolidViewportRef {
    pub fn set_section(&self, cx: &mut Cx, section: Option<Section>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_section(cx, section);
        }
    }

    pub fn set_display(&self, cx: &mut Cx, display: Display) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_display(cx, display);
        }
    }
}
