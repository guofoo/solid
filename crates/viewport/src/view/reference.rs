use super::*;

impl SolidViewportRef {
    /// Faces and sharp edges at the window position, ordered from front to back.
    pub fn parts_under_pointer(&self, at: Vec2d) -> Vec<PartHit> {
        self.borrow().map_or_else(Vec::new, |view| view.state.other_parts(at))
    }

    /// With part picking on, supplement body-only clicks with their surface point.
    pub fn set_surface_picking(&self, cx: &mut Cx, on: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            if inner.state.surface_picking != on {
                inner.end_press(cx);
                inner.state.surface_picking = on;
            }
        }
    }

    /// Consume a held section arrow, including a press still below the drag threshold.
    pub fn cancel_section_drag(&self, cx: &mut Cx) -> bool {
        let Some(mut inner) = self.borrow_mut() else { return false };
        if !matches!(inner.state.drag, Drag::Pressed { handle: Some(Handle::Section), .. } | Drag::MoveSection { .. }) {
            return false;
        }
        inner.end_press(cx);
        true
    }

    /// Consume a Move or Rotate gesture so later motion and release cannot commit it.
    pub fn cancel_transform_drag(&self) -> bool {
        let Some(mut inner) = self.borrow_mut() else { return false };
        let state = &mut inner.state;
        match state.drag {
            Drag::MoveAxis { .. } | Drag::MovePlane { .. } | Drag::Rotate { .. } |
            Drag::Pressed { handle: Some(Handle::Arrow(_) | Handle::Ring(_)), pan: false, .. } => {}
            Drag::Pressed { body: Some(id), handle: None, pan: false, .. }
                if !state.face_only_picking && state.tool == Tool::Move && state.selection.contains(&id) => {}
            _ => return false,
        }
        state.drag = Drag::None;
        state.pressed_part = None;
        true
    }

    /// The app refused the last press (N-348): it is not a tap, and the next press is a first one.
    pub fn forget_tap(&self) {
        if let Some(mut inner) = self.borrow_mut() { inner.state.taps.forget(); }
    }

    /// Whether the last press the view heard is the second of a double click (for tests, which
    /// give the view the platform's press, `Event::MouseDown`).
    pub fn last_press_second(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.state.last_press == Some(true))
    }

    /// The plate a label is drawn on, as the last frame laid it out (for tests, which press it
    /// where a person sees it).
    pub fn label_plate(&self, id: u64) -> Option<Rect> {
        self.borrow().and_then(|inner| inner.state.label_plates.iter().find(|(key, _)| *key == id).map(|&(_, plate)| plate))
    }

    /// The view's count of taps as it stands (for tests: what is in hand).
    pub fn taps(&self) -> Option<Taps> {
        self.borrow().map(|inner| inner.state.taps)
    }

    pub fn end_press(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() { inner.end_press(cx); }
    }

    /// Changing the tool in the app can change what the same point takes.
    pub fn forget_click_target(&self) {
        if let Some(mut inner) = self.borrow_mut() { inner.state.last_target = None; }
    }

    pub fn set_label_picking(&self, on: bool) {
        if let Some(mut inner) = self.borrow_mut() { inner.state.label_picking = on; }
    }

    /// Pick a finished sketch at its visible free-standing points or drawing curves.
    pub fn set_sketch_point_picking(&self, on: bool) {
        if let Some(mut inner) = self.borrow_mut() { inner.state.sketch_point_picking = on; }
    }

    /// Report projected sketch picks without enabling point drags.
    pub fn set_projected_sketch_picking(&self, on: bool) {
        if let Some(mut inner) = self.borrow_mut() { inner.state.projected_sketch_picking = on; }
    }

    pub fn set_point_dragging(&self, cx: &mut Cx, on: bool) {
        if let Some(mut inner) = self.borrow_mut() { inner.set_point_dragging(cx, on); }
    }

    pub fn set_sketches(&self, cx: &mut Cx, sketches: Vec<SceneSketch>) {
        if let Some(mut inner) = self.borrow_mut() { inner.set_sketches(cx, sketches); }
    }

    pub fn enter_sketch(&self, cx: &mut Cx, plane: SketchPlane) {
        if let Some(mut inner) = self.borrow_mut() { inner.enter_sketch(cx, plane); }
    }

    pub fn set_snap_points(&self, cx: &mut Cx, points: Vec<[f64; 2]>) {
        if let Some(mut inner) = self.borrow_mut() { inner.set_snap_points(cx, points); }
    }

    pub fn leave_sketch(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() { inner.leave_sketch(cx); }
    }

    pub fn in_sketch(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.in_sketch())
    }

    pub fn set_scene(&self, cx: &mut Cx, bodies: Vec<SceneBody>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_scene(cx, bodies);
        }
    }

    pub fn set_selection(&self, cx: &mut Cx, ids: &[u64]) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_selection(cx, ids);
        }
    }

    pub fn set_marked(&self, cx: &mut Cx, ids: &[u64]) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_marked(cx, ids);
        }
    }

    pub fn set_tool(&self, cx: &mut Cx, tool: Tool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_tool(cx, tool);
        }
    }

    pub fn fit(&self, cx: &mut Cx) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.fit(cx);
        }
    }

    pub fn perspective(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.state.model_camera().perspective())
    }

    pub fn toggle_perspective(&self, cx: &mut Cx) -> bool {
        let Some(mut inner) = self.borrow_mut() else { return false };
        inner.end_press(cx);
        let on = inner.state.toggle_perspective();
        inner.state.refresh_hover |= inner.state.parts_active();
        inner.area.redraw(cx);
        on
    }

    pub fn update_sketch_plane(&self, cx: &mut Cx, plane: SketchPlane) {
        if let Some(mut inner) = self.borrow_mut() {
            if let Some(mode) = &mut inner.state.sketch { mode.plane = plane; }
            inner.area.redraw(cx);
        }
    }

    pub fn frame_additions(&self, ids: Vec<u64>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.state.added.extend(ids);
        }
    }

    /// A root prepared during Open should participate in the first Fit.
    pub fn awaiting_open_fit(&self) -> bool {
        self.borrow().is_some_and(|inner| inner.state.fit_pending)
    }

    /// Part identifiers emitted by picking refer to this generation.
    pub fn drawn_mesh(&self, id: u64) -> Option<Arc<MeshData>> {
        self.borrow()?.state.shown.iter().find(|shown| shown.body.id == id).map(|shown| shown.body.mesh.clone())
    }

    pub fn drawn_cap_section(&self, body: u64) -> Option<Section> {
        Some(self.borrow()?.state.sections.get(&body)?.section)
    }

    pub fn reset_camera(&self, cx: &mut Cx, frame_bodies: bool, frame_sketches: bool) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.state.reset_camera(frame_bodies);
            inner.state.fit_sketch_on_layout = frame_sketches;
            inner.area.redraw(cx);
        }
    }

    pub fn standard_view(&self, cx: &mut Cx, view: StandardView) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.standard_view(cx, view);
        }
    }

    /// What the view reported in this batch of actions, in order.
    pub fn actions(&self, actions: &Actions) -> Vec<ViewportAction> {
        actions.filter_widget_actions_cast::<ViewportAction>(self.widget_uid()).collect()
    }
}
