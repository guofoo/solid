use super::*;

/// The world frame of a sketch, with orthonormal axes in increasing plane coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchPlane {
    pub origin: V3,
    pub u: V3,
    pub v: V3,
}

/// The projection a sketch click used, even if the camera moves before it is replayed.
#[derive(Clone, Debug)]
pub struct SketchProjection {
    camera: OrbitCamera,
    rect: Rect,
    aspect: f64,
    plane: SketchPlane,
}

impl SketchProjection {
    pub(super) fn new(state: &State, plane: SketchPlane) -> Self {
        Self { camera: state.camera.clone(), rect: state.rect, aspect: state.aspect(), plane }
    }

    pub fn project(&self, point: [f64; 2]) -> Option<[f64; 2]> {
        let (ndc, _) = self.camera.project(self.plane.world(point), self.aspect)?;
        Some(window_xy(self.rect, ndc))
    }

    pub fn hit(&self, at: [f64; 2]) -> Option<([f64; 2], f64)> {
        plane_hit(self.plane, dvec2(at[0], at[1]), |p| window_ray(&self.camera, self.rect, self.aspect, p))
    }
}

fn plane_hit(plane: SketchPlane, abs: Vec2d, ray: impl Fn(Vec2d) -> (V3, V3)) -> Option<([f64; 2], f64)> {
    let raw = plane.intersect(ray(abs))?;
    // With an oblique view the footprint is directional. Use the largest of the
    // horizontal and vertical eight-point offsets that still intersect the plane.
    let r = SNAP_RADIUS;
    let offsets = [dvec2(r, 0.), dvec2(-r, 0.), dvec2(0., r), dvec2(0., -r)];
    let reach = offsets.into_iter().filter_map(|offset| plane.intersect(ray(abs + offset)))
        .map(|p| (p[0] - raw[0]).hypot(p[1] - raw[1])).fold(0., f64::max);
    Some((raw, reach))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Snap {
    Free,
    Grid,
    /// Index into the most recent list supplied to `set_snap_points`.
    Point(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchLook {
    ReferencePlane,
    PickedPlane,
    Idle,
    Active,
    Preview,
    Defined,
    Referenced,
    Guide,
    Construction,
    PickedConstruction,
    OpenEnd,
    Junction,
    /// A guide with overlay depth, so a measurement can pass through a solid.
    OverlayGuide,
    /// The pick-to-pick guide behind a square measurement.
    OverlayReference,
}

/// Points, segments and triangles in the sketch's own world frame, placed by `matrix`.
#[derive(Clone, Debug)]
pub struct SceneSketch {
    pub id: u64,
    /// Visible point markers in the same local frame as the lines.
    pub points: Arc<Vec<[f32; 3]>>,
    pub lines: Arc<Vec<[[f32; 3]; 2]>>,
    pub fill_positions: Arc<Vec<[f32; 3]>>,
    pub fill_indices: Arc<Vec<u32>>,
    pub matrix: M34,
    pub look: SketchLook,
}

pub(super) struct ShownSketch {
    pub(super) sketch: SceneSketch,
    pub(super) lines: Option<Geometry>,
    pub(super) fill: Option<Geometry>,
}

pub(super) struct SketchMode {
    pub(super) plane: SketchPlane,
    saved_camera: OrbitCamera,
    pub(super) points: Vec<[f64; 2]>,
    pub(super) pointer: Option<(Vec2d, bool)>,
    /// The view as it was when what is under the pointer was last told (a hover or a click):
    /// when it changes under a still pointer, that is told again (`sketch_rehover`).
    pub(super) seen: Option<ViewKey>,
}

/// What decides which place of the sketch is under a still pointer: the view's rectangle, its
/// camera and the place itself (which also follows the plane).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ViewKey {
    rect: Rect,
    camera: [f64; 8],
    under: Option<[f64; 2]>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct SketchHit {
    pub(super) point: [f64; 2],
    pub(super) snap: Snap,
    pub(super) reach: f64,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct DragPoint {
    pub(super) index: usize,
    origin: [f64; 2],
    reach: f64,
}

const SNAP_RADIUS: f64 = 8.0;
pub(super) const OUTLINE_EYE_SCALE: f32 = 0.997;

impl SketchPlane {
    pub(super) fn world(self, point: [f64; 2]) -> V3 {
        add(self.origin, add(scale(self.u, point[0]), scale(self.v, point[1])))
    }

    fn intersect(self, (eye, direction): (V3, V3)) -> Option<[f64; 2]> {
        let t = ray_plane(eye, direction, self.origin, cross(self.u, self.v))?;
        let offset = add(sub(eye, self.origin), scale(direction, t));
        Some([dot(offset, self.u), dot(offset, self.v)])
    }

    /// The cached grid is in XZ. Its X and Z lines become u and v respectively.
    pub(super) fn grid_matrix(self) -> M34 {
        let y = cross(self.v, self.u);
        std::array::from_fn(|k| [self.u[k], y[k], self.v[k], self.origin[k]])
    }
}

impl SketchLook {
    // Keep the edited profile readable on the back plane of an extrusion.
    // Idle geometry retains its scene depth; the preview sits above the active lines.
    pub(super) fn depth_factor(self, editing: bool) -> f32 {
        match (editing, self) {
            (_, Self::OverlayGuide) | (true, Self::Active | Self::Defined | Self::Referenced | Self::Guide) => 0.02,
            (_, Self::OverlayReference) => 0.021,
            (true, Self::Construction) => 0.015,
            (true, Self::Preview | Self::PickedConstruction | Self::OpenEnd | Self::Junction) => 0.01,
            _ => 1.0,
        }
    }

    pub(super) fn dash_period(self) -> f32 {
        match self { Self::Construction | Self::PickedConstruction => 12., _ => 0. }
    }

    /// Outline colour, width in layout points, and fill opacity.
    pub(super) fn style(self) -> (Vec4f, f32, f32) {
        match self {
            Self::Referenced => (vec4(0.02, 0.46, 0.40, 1.0), 2.4, 0.0),
            Self::ReferencePlane => (vec4(0.32, 0.55, 0.68, 1.), 1.2, 0.10),
            Self::PickedPlane => (vec4(0.12, 0.43, 0.72, 1.), 1.8, 0.14),
            Self::Defined => (vec4(0.10, 0.11, 0.13, 1.0), 2.0, 0.23),
            Self::Construction => (vec4(0.35, 0.35, 0.35, 1.0), 2.0, 0.0),
            Self::Guide => (vec4(0.60, 0.60, 0.60, 1.0), 1.0, 0.0),
            // A measurement: a colour of its own, read on light faces, dark caps and the sky.
            Self::OverlayGuide => (vec4(0.80, 0.12, 0.50, 1.0), 2.0, 0.0),
            Self::OverlayReference => (vec4(0.80, 0.12, 0.50, 0.45), 1.0, 0.0),
            Self::Idle => (vec4(0.36, 0.45, 0.55, 1.0), 1.4, 0.10),
            Self::Active => (vec4(0.10, 0.41, 0.91, 1.0), 2.0, 0.23),
            Self::OpenEnd => (vec4(1.0, 0.39, 0.04, 1.0), 2.4, 0.0),
            Self::Junction => (vec4(0.76, 0.10, 0.48, 1.0), 2.4, 0.0),
            Self::Preview | Self::PickedConstruction => (vec4(0.97, 0.43, 0.08, 1.0), 2.4, 0.0),
        }
    }
}

#[cfg(test)]
#[test]
fn the_measurement_guide_stands_out_unfilled_and_draws_in_front_of_solids() {
    let (colour, width, fill) = SketchLook::OverlayGuide.style();
    assert_ne!(colour, SketchLook::Guide.style().0);
    assert!(width > SketchLook::Guide.style().1);
    assert_eq!(fill, 0.0);
    assert_eq!(SketchLook::OverlayGuide.depth_factor(false), SketchLook::Guide.depth_factor(true));
    assert_eq!(SketchLook::Guide.depth_factor(false), 1.0);
}

impl SceneSketch {
    fn same_lines(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.lines, &other.lines)
    }

    fn same_fill(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.fill_positions, &other.fill_positions) && Arc::ptr_eq(&self.fill_indices, &other.fill_indices)
    }

    fn world_points(&self) -> impl Iterator<Item = V3> + '_ {
        self.lines
            .iter()
            .flatten()
            .chain(self.fill_positions.iter())
            .chain(self.points.iter())
            .map(|p| apply(&self.matrix, p.map(f64::from)))
    }
}

pub(super) fn framing_bounds<'a>(
    mut bodies: impl Iterator<Item = V3>,
    sketches: impl Iterator<Item = &'a SceneSketch>,
    entering: bool,
) -> Option<(V3, V3)> {
    let mut bounds = bodies.next().map(|p| (p, p));
    let use_sketches = entering || bounds.is_none();
    let active = sketches.filter(move |s| use_sketches && (matches!(s.look, SketchLook::Active | SketchLook::Defined | SketchLook::Referenced)
        || (!entering && matches!(s.look, SketchLook::Idle | SketchLook::Guide | SketchLook::Construction | SketchLook::ReferencePlane | SketchLook::PickedPlane))));
    for p in bodies.chain(active.flat_map(SceneSketch::world_points)) {
        let (min, max) = bounds.get_or_insert((p, p));
        for k in 0..3 {
            min[k] = min[k].min(p[k]);
            max[k] = max[k].max(p[k]);
        }
    }
    bounds
}

impl SolidViewportRef {
    /// While placing new geometry, Alt bypasses both point and grid snaps.
    pub fn set_free_placement(&self, cx: &mut Cx, on: bool) {
        if let Some(mut view) = self.borrow_mut() {
            if view.state.free_placement != on {
                view.state.free_placement = on;
                view.redraw(cx);
            }
        }
    }
    /// Project a sketch point into window layout coordinates, including after orbiting edge-on.
    pub fn project_sketch_point(&self, point: [f64; 2]) -> Option<[f64; 2]> {
        let view = self.borrow()?;
        view.state.to_window(view.state.sketch.as_ref()?.plane.world(point))
    }

    /// Plane coordinates and pick radius at the actual release position.
    pub fn sketch_plane_hit(&self, at: [f64;2]) -> Option<([f64;2], f64)> {
        self.borrow()?.state.sketch_plane_hit(dvec2(at[0],at[1]))
    }

    /// Plane-local pointer before grid or point snapping, for measuring a Pick click's reach.
    pub fn unsnapped_sketch_pointer(&self) -> Option<[f64; 2]> {
        self.borrow()?.state.unsnapped_sketch_pointer()
    }

    /// What a click where the pointer last was (its last move or click) would snap to if the
    /// view's snap points were `points`, with Alt `alt`: the point, the kind of snap and the
    /// reach, by the same rule as the hover and the click (`sketch_hit`). Read-only; `None` with
    /// no pointer on the sketch plane.
    pub fn sketch_pointer_hit(&self, points: &[[f64; 2]], alt: bool) -> Option<([f64; 2], Snap, f64)> {
        let hit = self.borrow()?.state.pointer_hit(points, alt)?;
        Some((hit.point, hit.snap, hit.reach))
    }

    /// For the app's tests, which have no window (N-153): the view laid out at `rect` (a sketch
    /// framed as a draw frames it on entering), then what a draw tells of a still pointer
    /// (`sketch_rehover`, the one the window's draw asks).
    #[doc(hidden)]
    pub fn lay_out_for_test(&self, rect: Rect) -> Option<ViewportAction> {
        let mut inner = self.borrow_mut()?;
        inner.state.rect = rect;
        if std::mem::take(&mut inner.state.fit_sketch_on_layout) { inner.state.fit_scene(true); }
        inner.state.sketch_rehover()
    }

    /// For the app's tests: the pointer moved to `abs` in the window, as the view tells a hover.
    #[doc(hidden)]
    pub fn hover_for_test(&self, abs: Vec2d, alt: bool) -> Option<ViewportAction> {
        self.borrow_mut()?.state.sketch_hover(abs, alt)
    }

    /// For the app's tests: a primary press and release at `abs` with no move, as the view
    /// tells a click.
    #[doc(hidden)]
    pub fn click_for_test(&self, abs: Vec2d, alt: bool) -> Vec<ViewportAction> {
        let Some(mut inner) = self.borrow_mut() else { return Vec::new() };
        inner.state.pointer_tap_down(abs, true, false, false, false);
        let mut out = Vec::new();
        inner.state.pointer_up(abs, abs, alt, true, &mut |a| out.push(a));
        out
    }

    /// A press and release at a platform time, with a label plate placed
    /// by the test instead of a GPU layout. Use the view's own count.
    #[doc(hidden)]
    pub fn timed_click_for_test(&self, abs: Vec2d, time: f64, label: Option<u64>) -> Vec<ViewportAction> {
        let Some(mut inner) = self.borrow_mut() else { return Vec::new() };
        if let Some(id) = label {
            inner.state.label_plates = vec![(id, Rect { pos: abs - dvec2(10., 5.), size: dvec2(20., 10.) })];
        }
        let second = inner.state.count_press(time, abs);
        inner.state.pointer_tap_down(abs, true, false, false, second);
        let mut out = Vec::new();
        inner.state.pointer_up(abs, abs, false, true, &mut |a| out.push(a));
        out
    }

    /// For the app's tests (N-633): the camera the view draws with now, as target, yaw, pitch
    /// and distance, so that a test can tell whether a key moved the view.
    #[doc(hidden)]
    pub fn camera_for_test(&self) -> Option<[f64; 6]> {
        let inner = self.borrow()?;
        let c = &inner.state.camera;
        Some([c.target[0], c.target[1], c.target[2], c.yaw, c.pitch, c.distance])
    }

    /// For the app's tests: where a point of the sketch plane shows in the window.
    #[doc(hidden)]
    pub fn window_point_for_test(&self, p: [f64; 2]) -> Option<Vec2d> {
        let inner = self.borrow()?;
        let [x, y] = inner.state.to_window(inner.state.sketch.as_ref()?.plane.world(p))?;
        Some(dvec2(x, y))
    }
}

impl State {
    pub(super) fn model_camera(&self) -> &OrbitCamera {
        self.sketch.as_ref().map_or(&self.camera, |mode| &mode.saved_camera)
    }

    pub(super) fn model_camera_mut(&mut self) -> &mut OrbitCamera {
        self.sketch.as_mut().map_or(&mut self.camera, |mode| &mut mode.saved_camera)
    }

    fn clear_clicks(&mut self) {
        self.taps = Default::default();
        self.last_press = None;
        self.last_target = None;
        self.double_press = false;
    }

    pub(super) fn enter_sketch(&mut self, plane: SketchPlane) {
        self.clear_clicks();
        let saved_camera = self
            .sketch
            .take()
            .map_or_else(|| self.camera.clone(), |s| s.saved_camera);
        self.sketch = Some(SketchMode {
            plane,
            saved_camera,
            points: Vec::new(),
            pointer: None,
            seen: None,
        });
        self.hover = None;
        self.hover_part = None;
        self.pressed_part = None;
        self.overlays_dirty = true;
        self.hover_handle = None;
        self.drag = Drag::None;
        let n = cross(plane.u, plane.v);
        let horizontal = n[0].hypot(n[2]);
        self.camera.pitch = n[1].atan2(horizontal);
        self.camera.yaw = if horizontal == 0.0 {
            (-plane.u[2]).atan2(plane.u[0])
        } else {
            n[0].atan2(n[2])
        };
        self.fit_sketch_on_layout = self.rect.size.x < 1.0 || self.rect.size.y < 1.0;
        self.fit_scene(true);
    }

    pub(super) fn leave_sketch(&mut self) {
        if let Some(mode) = self.sketch.take() {
            self.clear_clicks();
            self.camera = mode.saved_camera;
            self.overlays_dirty = true;
            self.refresh_hover |= self.parts_active();
            self.fit_sketch_on_layout = false;
            self.drag = Drag::None;
        }
    }

    pub(super) fn fit_scene(&mut self, entering: bool) {
        let aspect = self.aspect();
        let shown_ids: std::collections::HashSet<_> = self.shown.iter().map(|s| s.body.id).collect();
        let unshown = self.scene_wanted.iter().filter(|body| !shown_ids.contains(&body.id));
        let bounds = framing_bounds(
            self.shown.iter().map(|s| &s.body).chain(unshown).flat_map(SceneBody::corners),
            // Guide geometry in a finished scene is a loose curve. Editing also emits
            // dimension guides, and the edited sketch already supplies its defining points.
            self.sketches.iter().map(|s| &s.sketch).filter(|s| self.sketch.is_none() || s.look != SketchLook::Guide),
            entering,
        );
        match (bounds, &self.sketch) {
            (Some((min, max)), _) => self.camera.fit(min, max, aspect),
            (None, Some(mode)) => {
                self.camera.target = mode.plane.origin;
                self.camera.distance = 100.0 / ((self.camera.fov_y.to_radians() * 0.5).tan() * aspect.min(1.0));
            }
            (None, None) => self.camera.fit([-60.0, 0.0, -60.0], [60.0, 40.0, 60.0], aspect),
        }
        if let Some(mode) = &self.sketch {
            // Enter with the exact old magnification of the sketch plane. A fit after orbiting
            // frames the target at the new angle without tying scale to an oblique plane.
            let facing = dot(cross(mode.plane.u, mode.plane.v), self.camera.basis().2).abs() > 1.0 - 1e-12;
            let reference = if facing { mode.plane.origin } else { self.camera.target };
            self.camera.align_parallel_scale(reference);
        }
    }

    pub(super) fn unsnapped_sketch_pointer(&self) -> Option<[f64; 2]> {
        let mode = self.sketch.as_ref()?;
        let (abs, _) = mode.pointer?;
        mode.plane.intersect(self.ray_at(abs))
    }

    pub(super) fn sketch_plane_hit(&self, abs: Vec2d) -> Option<([f64; 2], f64)> {
        plane_hit(self.sketch.as_ref()?.plane, abs, |p| self.ray_at(p))
    }

    pub(super) fn sketch_hit(&self, abs: Vec2d, alt: bool) -> Option<SketchHit> {
        self.sketch_hit_among(abs, alt, &self.sketch.as_ref()?.points)
    }

    /// What the pointer at `abs` snaps to among `points`: the one rule of the view's snap, asked
    /// by the hover, the click and the drag with the points it was given, and by the window
    /// with any other list (`SolidViewportRef::sketch_pointer_hit`).
    pub(super) fn pointer_hit(&self, points: &[[f64; 2]], alt: bool) -> Option<SketchHit> {
        let (abs, _) = self.sketch.as_ref()?.pointer?;
        self.sketch_hit_among(abs, alt, points)
    }

    pub(super) fn sketch_hit_among(&self, abs: Vec2d, alt: bool, points: &[[f64; 2]]) -> Option<SketchHit> {
        let mode = self.sketch.as_ref()?;
        let (raw, reach) = self.sketch_plane_hit(abs)?;
        if self.free_placement && alt {
            return Some(SketchHit { point: raw, snap: Snap::Free, reach });
        }
        let mut nearest = None;
        let mut best = f64::INFINITY;
        for (i, &p) in points.iter().enumerate() {
            if matches!(self.drag, Drag::SketchPoint { point, .. } if point.index == i) {
                continue;
            }
            if let Some([x, y]) = self.to_window(mode.plane.world(p)) {
                let distance = (x - abs.x).hypot(y - abs.y);
                if distance <= SNAP_RADIUS && distance < best {
                    nearest = Some((p, Snap::Point(i)));
                    best = distance;
                }
            }
        }
        let (point, snap) = nearest.unwrap_or_else(|| {
            if alt {
                (raw, Snap::Free)
            } else {
                (raw.map(f64::round), Snap::Grid)
            }
        });
        Some(SketchHit { point, snap, reach })
    }

    pub(super) fn sketch_hover(&mut self, abs: Vec2d, alt: bool) -> Option<ViewportAction> {
        self.sketch.as_mut()?.pointer = Some((abs, alt));
        self.hover_pointer = Some(abs);
        self.saw_the_view();
        let SketchHit { point, snap, reach } = self.sketch_hit(abs, alt)?;
        Some(ViewportAction::SketchHover { point, snap, reach })
    }

    /// The view as it is now, for the place under the sketch pointer.
    pub(super) fn view_key(&self) -> ViewKey {
        let c = &self.camera;
        ViewKey {
            rect: self.rect,
            camera: [c.target[0], c.target[1], c.target[2], c.yaw, c.pitch, c.distance, c.fov_y, c.parallel_half_height().unwrap_or(-1.)],
            under: self.unsnapped_sketch_pointer(),
        }
    }

    /// What is under the pointer has just been told.
    pub(super) fn saw_the_view(&mut self) {
        let key = self.view_key();
        if let Some(mode) = &mut self.sketch { mode.seen = Some(key); }
    }

    /// The view changed under a still pointer (N-153): the window resized or laid out anew, a
    /// Fit, a standard view, perspective, a zoom, a pan or a turn, by the mouse or by a key. What
    /// is now under the pointer is told as a move to it would tell it, so the cue is made again
    /// by the one snap rule. Asked after every change, when the view is drawn; not during a press
    /// or a drag, whose release tells it.
    pub(super) fn sketch_rehover(&mut self) -> Option<ViewportAction> {
        if !matches!(self.drag, Drag::None) { return None; }
        let mode = self.sketch.as_ref()?;
        let (abs, alt) = mode.pointer?;
        if mode.seen == Some(self.view_key()) { return None; }
        self.sketch_hover(abs, alt)
    }

    /// Carry forward the two buffers independently: an edit to the outline need not replace its fill.
    pub(super) fn set_sketches(&mut self, cx: &mut Cx, sketches: Vec<SceneSketch>) {
        let mut old = std::mem::take(&mut self.sketches);
        for sketch in sketches {
            let lines = if sketch.lines.is_empty() {
                None
            } else {
                old.iter_mut()
                    .filter(|s| s.sketch.same_lines(&sketch))
                    .find_map(|s| s.lines.take())
                    .or_else(|| Some(line_geometry(cx, &sketch.lines)))
            };
            let fill = if sketch.fill_indices.is_empty() {
                None
            } else {
                old.iter_mut()
                    .filter(|s| s.sketch.same_fill(&sketch))
                    .find_map(|s| s.fill.take())
                    .or_else(|| Some(fill_geometry(
                        cx, sketch.fill_positions.iter().copied(), (*sketch.fill_indices).clone(),
                    )))
            };
            self.sketches.push(ShownSketch { sketch, lines, fill });
        }
    }
}

pub(super) fn fill_geometry(cx: &mut Cx, positions: impl Iterator<Item = [f32; 3]>, indices: Vec<u32>) -> Geometry {
    let g = Geometry::new(cx);
    g.update(cx, indices, fill_vertices(positions));
    g
}

pub(super) fn fill_vertices(positions: impl Iterator<Item = [f32; 3]>) -> Vec<f32> {
    // The fill uses IcoVertex like the edge shader. Only pos.xyz is read.
    let mut vertices = Vec::with_capacity(positions.size_hint().0 * 8);
    for p in positions {
        vertices.extend_from_slice(&[p[0], p[1], p[2], 1.0, 0.0, 0.0, 0.0, 0.0]);
    }
    vertices
}

pub(super) fn cross_color(snap: Snap) -> Vec4f {
    match snap {
        Snap::Point(_) => vec4(0.08, 0.70, 0.35, 1.0),
        Snap::Free | Snap::Grid => vec4(0.14, 0.21, 0.31, 1.0),
    }
}

pub(super) fn grid_axes(sketching: bool) -> &'static [(usize, usize)] {
    if sketching {
        &[(0, 0), (2, 1)]
    } else {
        &[(0, 0), (1, 1), (2, 2)]
    }
}

impl State {
    pub(super) fn point_squares<'a>(&'a self, sketch: &'a SceneSketch) -> impl Iterator<Item = M34> + 'a {
        sketch.points.iter().map(|p| {
            let world = apply(&sketch.matrix, p.map(f64::from));
            let size = if matches!(sketch.look, SketchLook::OpenEnd | SketchLook::Junction) { 9.0 } else { 5.0 };
            self.screen_matrix(world, size)
        })
    }

    pub(super) fn drag_point_at(&self, abs: Vec2d) -> Option<DragPoint> {
        // Acquire the existing point first. Alt controls where the drag goes.
        let hit = self.sketch_hit(abs, false)?;
        let Snap::Point(index) = hit.snap else { return None };
        Some(DragPoint { index, origin: hit.point, reach: hit.reach })
    }

    pub(super) fn cancel_point_drag(&mut self, emit: &mut impl FnMut(ViewportAction)) {
        if let Drag::SketchPoint { point, .. } = self.drag {
            self.drag = Drag::None;
            emit(ViewportAction::SketchDrag { point: point.origin, snap: Snap::Free, reach: point.reach });
            emit(ViewportAction::SketchDragEnd);
        }
    }

    /// A five-layout-point arm in each direction, facing the viewer even after an orbit.
    pub(super) fn cross_matrix(&self, point: V3) -> M34 {
        self.screen_matrix(point, 5.0)
    }

    fn screen_matrix(&self, point: V3, size: f64) -> M34 {
        let (right, up, forward) = self.camera.basis();
        let depth = dot(sub(point, self.camera.eye()), forward);
        let world_size = size * self.camera.units_per_point(depth, self.rect.size.y);
        std::array::from_fn(|i| [right[i] * world_size, up[i] * world_size, 0.0, point[i]])
    }
}

#[cfg(test)]
mod tests;

impl SolidViewport {
    /// Replaces the displayed sketches, retaining buffers for unchanged geometry Arcs.
    pub fn set_sketches(&mut self, cx: &mut Cx, sketches: Vec<SceneSketch>) {
        self.state.set_sketches(cx, sketches);
        self.area.redraw(cx);
    }

    /// Enables primary drags of snap points while editing a sketch.
    pub fn set_point_dragging(&mut self, cx: &mut Cx, on: bool) {
        self.state.point_dragging = on;
        if !on && matches!(self.state.drag, Drag::SketchPoint { .. }) {
            self.state.drag = Drag::None;
            cx.widget_action(self.uid, ViewportAction::SketchDragEnd);
        }
    }

    /// Faces the plane and frames the bodies and edited sketch. Starts with no snap points.
    pub fn enter_sketch(&mut self, cx: &mut Cx, plane: SketchPlane) {
        self.state.enter_sketch(plane);
        self.area.redraw(cx);
    }

    /// Supplies point targets in the current plane's (u, v) coordinates, in millimetres.
    pub fn set_snap_points(&mut self, cx: &mut Cx, points: Vec<[f64; 2]>) {
        if let Some(mode) = &mut self.state.sketch {
            mode.points = points;
            self.area.redraw(cx);
        }
    }

    /// Restores the camera saved when sketching began and drops the plane's snap targets.
    pub fn leave_sketch(&mut self, cx: &mut Cx) {
        self.state.leave_sketch();
        self.area.redraw(cx);
    }

    pub fn in_sketch(&self) -> bool {
        self.state.sketch.is_some()
    }
}
