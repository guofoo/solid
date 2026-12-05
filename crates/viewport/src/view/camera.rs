use super::*;

pub(super) fn window_ray(camera: &OrbitCamera, rect: Rect, aspect: f64, abs: Vec2d) -> (V3, V3) {
    let nx = (abs.x - rect.pos.x) / rect.size.x.max(1.0) * 2.0 - 1.0;
    let ny = 1.0 - (abs.y - rect.pos.y) / rect.size.y.max(1.0) * 2.0;
    camera.ray(nx, ny, aspect)
}

pub(super) fn window_xy(rect: Rect, ndc: [f64; 2]) -> [f64; 2] {
    [rect.pos.x + (ndc[0] * 0.5 + 0.5) * rect.size.x, rect.pos.y + (0.5 - ndc[1] * 0.5) * rect.size.y]
}

fn to_mat4(m: &M34) -> Mat4f {
    Mat4f {
        v: [
            m[0][0] as f32, m[1][0] as f32, m[2][0] as f32, 0.0,
            m[0][1] as f32, m[1][1] as f32, m[2][1] as f32, 0.0,
            m[0][2] as f32, m[1][2] as f32, m[2][2] as f32, 0.0,
            m[0][3] as f32, m[1][3] as f32, m[2][3] as f32, 1.0,
        ],
    }
}

impl OrbitCamera {
    /// The GPU world origin is the orbit target. Subtract it in document
    /// precision, while each vertex is still in the object's local frame.
    pub(super) fn model_matrix(&self, matrix: &M34) -> Mat4f {
        let mut relative = *matrix;
        for (row, target) in relative.iter_mut().zip(self.target) {
            row[3] -= target;
        }
        to_mat4(&relative)
    }

    pub(super) fn view_matrix(&self) -> Mat4f {
        let (right, up, forward) = self.basis();
        to_mat4(&[
            [right[0], right[1], right[2], 0.],
            [up[0], up[1], up[2], 0.],
            [-forward[0], -forward[1], -forward[2], -self.distance],
        ])
    }
}

impl State {
    pub(super) fn take_clipped_additions(&mut self) -> bool {
        if self.added.is_empty() { return false; }
        let aspect = self.aspect();
        let mut clipped = false;
        for shown in &self.shown {
            if self.added.remove(&shown.body.id) {
                clipped |= !shown.body.wholly_inside(&self.camera, aspect);
            }
        }
        clipped
    }

    pub(super) fn should_frame_layout(&self, clipped: bool, bodies: bool) -> bool {
        self.fit_sketch_on_layout || (self.sketch.is_none() && (clipped || (self.fit_pending && bodies)))
    }

    pub(super) fn reset_camera(&mut self, frame_bodies: bool) {
        self.leave_sketch();
        self.hover_pointer = None;
        self.hover_part = None;
        self.pressed_part = None;
        self.overlays_dirty = true;
        self.camera = OrbitCamera::default();
        self.hover = None;
        self.hover_handle = None;
        self.drag = Drag::None;
        self.added.clear();
        self.fit_pending = frame_bodies;
    }

    pub(super) fn toggle_perspective(&mut self) -> bool {
        let on = self.model_camera_mut().toggle_perspective();
        if !on {
            let target = self.model_camera().target;
            let radius = self.shown.iter().flat_map(|shown| shown.body.corners())
                .map(|point| length(sub(point, target))).fold(0., f64::max);
            let camera = self.model_camera_mut();
            // Perspective zoom can put the eye inside a solid. Parallel scale is
            // independent of distance, so recover a view from outside the scene.
            camera.distance = camera.distance.max(radius * 1.08);
        }
        on
    }

    pub(super) fn aspect(&self) -> f64 {
        (self.rect.size.x / self.rect.size.y.max(1.0)).max(0.01)
    }

    /// The ray under a pointer position given in window coordinates.
    pub(super) fn ray_at(&self, abs: Vec2d) -> (V3, V3) {
        window_ray(&self.camera, self.rect, self.aspect(), abs)
    }

    /// A world point in window coordinates.
    pub(super) fn to_window(&self, p: V3) -> Option<[f64; 2]> {
        let (ndc, _) = self.camera.project(p, self.aspect())?;
        Some(self.window_xy(ndc))
    }

    pub(super) fn window_xy(&self, ndc: [f64; 2]) -> [f64; 2] {
        window_xy(self.rect, ndc)
    }

    pub(super) fn zoom_at_pointer(&mut self, factor: f64, at: Vec2d) {
        let rect = self.rect;
        let delta = at - (rect.pos + rect.size * 0.5);
        let depth = if self.camera.perspective() {
            let (origin, ray) = self.ray_at(at);
            self.pick(origin, ray)
                .map_or(self.camera.distance, |(_, p)| dot(sub(p, origin), self.camera.basis().2))
        } else {
            self.camera.distance
        };
        self.camera.zoom_at(factor, delta.x, delta.y, rect.size.y, depth);
    }
}

impl SolidViewport {
    /// Frames the bodies, or the Active and Defined sketch geometry if the scene has no bodies.
    pub fn fit(&mut self, cx: &mut Cx) {
        self.state.fit_scene(false);
        self.state.refresh_hover |= self.state.parts_active();
        self.area.redraw(cx);
    }

    pub fn standard_view(&mut self, cx: &mut Cx, view: StandardView) {
        self.state.camera.set_standard(view);
        if self.in_sketch() { self.area.redraw(cx); } else { self.fit(cx); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returning_to_parallel_pulls_the_eye_out_of_the_body_without_changing_scale() {
        let mut s = State::default();
        let mut cx = Cx::new(Box::new(|_, _| {}));
        s.shown.push(Shown {
            body: SceneBody {
                id: 1, color: [0; 3], matrix: IDENTITY,
                mesh: Arc::new(MeshData { min: [-10.; 3], max: [10.; 3], ..Default::default() }),
            },
            render: Arc::new(replacement::PreparedMesh::new(&MeshData::default()).upload(&mut cx)),
        });
        s.camera.target = [0.; 3];
        assert!(s.toggle_perspective());
        s.camera.zoom(0.01);
        let height = s.camera.units_per_point(s.camera.distance, 660.);
        assert!(!s.toggle_perspective());
        assert_eq!(s.camera.units_per_point(s.camera.distance, 660.), height);
        let depth = s.camera.project([0., 0., 10.], 1.4).unwrap().1;
        assert!(s.camera.draws_depth(depth));
    }

    #[test]
    fn changing_documents_resets_the_camera_and_only_open_queues_a_fit() {
        let mut s = State::default();
        for open in [true, false] {
            s.camera.target = [10000.0; 3];
            s.camera.set_standard(StandardView::Right);
            s.camera.zoom(5.0);
            s.reset_camera(open);
            let default = OrbitCamera::default();
            assert_eq!(s.camera.target, default.target);
            assert_eq!(s.camera.eye(), default.eye());
            assert_eq!(s.fit_pending, open);
        }
    }

    #[test]
    fn an_opened_plate_that_arrives_after_its_boss_is_framed_once_it_is_drawn() {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        let mut state = State::default();
        state.rect.size = dvec2(800., 600.);
        state.added.extend([1, 2]);
        let mut boss = SceneBody { id: 2, color: [0; 3], matrix: IDENTITY,
            mesh: Arc::new(MeshData { min: [-2.;3], max: [2.;3], ..Default::default() }) };
        let render = Arc::new(replacement::PreparedMesh::new(&MeshData::default()).upload(&mut cx));
        state.shown.push(Shown { body: boss.clone(), render: render.clone() });
        assert!(!state.take_clipped_additions());
        boss.id = 1;
        boss.mesh = Arc::new(MeshData { min: [-500.; 3], max: [500.; 3], ..Default::default() });
        state.shown.push(Shown { body: boss, render });
        assert!(state.take_clipped_additions(), "the larger root has just become visible");
        assert!(!state.take_clipped_additions(), "a later redraw keeps the person's view");
    }
}
