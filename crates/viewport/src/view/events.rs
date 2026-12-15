use super::*;

/// What the view reports to the app.
#[derive(Clone, Debug, Default)]
pub enum ViewportAction {
    #[default]
    None,
    Inspect(PartHit),
    Context { at: Vec2d, body: Option<u64>, hit: Option<PartHit> },
    /// A click: the body under the pointer, or none. `additive` with Shift held.
    Pick { id: Option<u64>, additive: bool },
    /// The part under the press. Point and normal are in mesh coordinates.
    PickPart { body: u64, part: Part, point: [f64; 3], normal: [f64; 3], additive: bool },
    /// A surface without a part ID, such as a section cap. Point is in mesh coordinates.
    PickSurface { body: u64, point: [f64; 3], cap: Option<Section> },
    /// The face or edge a click would pick now, lit in the view while parts are picked; none
    /// when the pointer leaves it. Sent when it changes. Point and normal are in mesh coordinates.
    PartHover(Option<PartHit>),
    /// A hover in plane coordinates (mm). Reach is eight layout points measured in the plane.
    SketchHover { point: [f64; 2], snap: Snap, reach: f64 },
    /// A sketch Pick in layout points, including any label plate under the release.
    SketchPick { at: [f64; 2], label: Option<u64>, additive: bool, double: bool, projection: SketchProjection },
    /// A primary click with the same mapping as hover. Shift at press sets `additive`.
    SketchClick { point: [f64; 2], raw: [f64; 2], snap: Snap, reach: f64, additive: bool, double: bool },
    /// A label click, with unsnapped coordinates and pick reach when a sketch plane is under the pointer.
    LabelClick { id: u64, additive: bool, plane_hit: Option<([f64; 2], f64)> },
    /// Index in the snap-point list at press. Emitted when the drag crosses the click threshold.
    SketchDragBegin { index: usize },
    /// Current snapped plane coordinates, or the original point with `Snap::Free` on Escape.
    SketchDrag { point: [f64; 2], snap: Snap, reach: f64 },
    SketchDragEnd,
    /// A handle or body drag started. Every `MoveBy` and `RotateBy` until `DragEnd` is measured
    /// from the selection as it was at this moment.
    DragBegin,
    /// Move the selection by this much in all (millimetres).
    MoveBy { delta: [f64; 3] },
    /// Turn the selection by this much in all about the world axis `axis` (0 X, 1 Y, 2 Z).
    RotateBy { axis: usize, degrees: f64 },
    /// The section arrow was pressed. The app can remember its exact starting offset.
    SectionDragBegin,
    /// Incremental section offset along the visible section arrow, in millimetres.
    SectionMoved { by: f64 },
    Navigated(&'static str),
    DragEnd,
}

impl Widget for SolidViewport {
    fn semantics_parts(&self, _: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        if self.state.sketch.is_some() || !self.state.label_picking { return; }
        for &(id,plate) in &self.state.label_plates {
            if let Some(label)=self.state.labels.iter().find(|l|l.id==id && matches!(l.look,LabelLook::Dimension|LabelLook::Picked)) {
                out.push((id,None,a11y_tree::Node {
                    role:a11y_tree::Role::Button, name:label.text.clone(),
                    bounds:makepad_widgets::makepad_platform::a11y::semantic_rect(plate),
                    actions:a11y_tree::Actions::PRESS, ..Default::default()
                }));
            }
        }
    }

    fn handle_action(&mut self,cx:&mut Cx,request:&a11y_tree::ActionRequest,_:&mut Scope)->a11y_tree::ActionResult {
        if request.action==a11y_tree::Actions::PRESS && self.state.label_picking && self.state.sketch.is_none() {
            if let Some(id)=cx.a11y.action_part_key(request.node).filter(|id|self.state.label_plates.iter().any(|(key,_)|key==id)) {
                cx.widget_action(self.uid,ViewportAction::LabelClick {id,additive:false,plane_hit:None});
                return a11y_tree::ActionResult::Handled;
            }
        }
        a11y_tree::ActionResult::Unhandled
    }


    viewport_semantics!();

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        if rect.size.x < 1.0 || rect.size.y < 1.0 {
            return DrawStep::done();
        }
        self.state.refresh_hover |= self.state.rect != rect && self.state.parts_active();
        self.state.rect = rect;
        let clipped = self.state.take_clipped_additions();
        let complete_scene = !self.state.shown.is_empty()
            && self.state.scene_wanted.len() == self.state.shown.len()
            && self.state.scene_wanted.iter().zip(&self.state.shown).all(|(wanted, shown)| {
                wanted.id == shown.body.id && Arc::ptr_eq(&wanted.mesh, &shown.body.mesh)
            });
        if self.state.should_frame_layout(clipped, complete_scene) {
            if self.in_sketch() || !self.state.sketches.is_empty() {
                self.state.fit_sketch_on_layout = false;
            }
            if complete_scene { self.state.fit_pending = false; }
            self.state.fit_scene(self.in_sketch());
            self.state.refresh_hover |= self.state.parts_active();
        }
        if std::mem::take(&mut self.state.refresh_hover) {
            if let Some(abs) = self.state.hover_pointer {
                self.state.update_hover(abs);
            }
        }
        if let Some(action) = self.state.sketch_rehover() { cx.widget_action(self.uid, action); }
        self.state.sync_overlays(cx);
        let dpi = cx.current_dpi_factor();
        let camera = &self.state.camera;
        let (near, far) = camera.clip_planes();
        let view = camera.view_matrix();
        let aspect = self.state.aspect();
        let projection = if let Some(h) = camera.parallel_half_height() {
            // Symmetric orthographic projection, with drawable depths mapped to 0..1 on Metal.
            Mat4f { v: [
                (1.0 / (h * aspect)) as f32, 0., 0., 0.,
                0., (1.0 / h) as f32, 0., 0.,
                0., 0., (1.0 / (near - far)) as f32, 0.,
                0., 0., (near / (near - far)) as f32, 1.,
            ] }
        } else {
            Mat4f::perspective(camera.fov_y as f32, aspect as f32, near as f32, far as f32)
        };
        self.pass.set_camera(cx, view, projection);

        cx.make_child_pass(&self.pass);
        cx.begin_pass(&self.pass, None);
        self.draw_list.begin_always(cx);
        self.draw_scene(cx, dpi);
        self.draw_list.end(cx);
        cx.end_pass(&self.pass);

        self.draw_image.draw_vars.set_texture(0, &self.color_texture);
        self.draw_image.draw_abs(cx, rect);
        self.area = self.draw_image.area();
        cx.set_pass_area(&self.pass, self.area);
        self.draw_labels(cx);
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if matches!(event, Event::Signal) {
            if self.state.take_scene_buffers(cx) { self.publish_scene(cx); }
            if self.state.receive_section(cx) { self.area.redraw(cx); }
            if self.state.receive_overlays(cx) { self.area.redraw(cx); }
        }
        // Every press of the window is counted as the platform counts it, wherever it lands.
        let heard = if let Event::MouseDown(m) = event { Some(self.state.count_press(m.time, m.abs)) } else { None };
        if matches!(event, Event::KeyDown(_) | Event::A11yAction(_) | Event::Scroll(_))
            || matches!(event, Event::MouseDown(m) if !self.area.rect(cx).contains(m.abs)) {
            self.state.last_click_body = None;
        }
        let uid = self.uid;
        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                if self.in_sketch() {
                    if let Some(a) = self.state.sketch_hover(fe.abs, fe.modifiers.alt) { cx.widget_action(uid, a); }
                    cx.set_cursor(MouseCursor::Default);
                    self.area.redraw(cx);
                    return;
                }
                let before = self.state.hover_part;
                if self.state.update_hover(fe.abs) { self.area.redraw(cx); }
                if self.state.hover_part != before {
                    cx.widget_action(uid, ViewportAction::PartHover(self.state.hover_hit.filter(|_| self.state.hover_part.is_some())));
                }
                cx.set_cursor(if self.state.hover_handle.is_some() { MouseCursor::Hand } else { MouseCursor::Default });
            }
            Hit::FingerHoverOut(_) => {
                if let Some(mode) = &mut self.state.sketch {
                    mode.pointer = None;
                    self.area.redraw(cx);
                }
                self.state.hover_pointer = None;
                if self.state.hover_part.take().is_some() {
                    self.state.overlays_dirty = true;
                    self.area.redraw(cx);
                    cx.widget_action(uid, ViewportAction::PartHover(None));
                }
                if self.state.hover.is_some() || self.state.hover_handle.is_some() {
                    self.state.hover = None;
                    self.state.hover_handle = None;
                    self.area.redraw(cx);
                }
            }
            Hit::FingerDown(fe) => {
                cx.set_key_focus(self.area);
                let button = fe.device.mouse_button();
                let primary = button.is_none_or(|b| b.is_primary());
                // The middle button orbits like the primary one; any other button pans.
                let pan = !primary && !button.is_some_and(|b| b.is_middle());
                // The press as heard above; a touch, which comes as no mouse button, counted here.
                let second = heard.unwrap_or_else(|| self.state.count_press(fe.time, fe.abs));
                self.state.pointer_tap_down(fe.abs, primary, fe.modifiers.shift, pan, second);
                if matches!(self.state.drag, Drag::Pressed { handle: Some(Handle::Section), .. }) {
                    cx.widget_action(uid, ViewportAction::SectionDragBegin);
                }
                if self.in_sketch() { self.area.redraw(cx); }
            }
            Hit::FingerMove(fe) => {
                self.state.pointer_move(fe.abs_start, fe.abs, fe.modifiers.alt, &mut |a| cx.widget_action(uid, a));
                if self.state.parts_active() { self.state.update_hover(fe.abs); }
                self.area.redraw(cx);
            }
            Hit::FingerUp(fe) => {
                self.state.pointer_up(fe.abs_start, fe.abs, fe.modifiers.alt, fe.is_over, &mut |a| cx.widget_action(uid, a));
                if self.state.parts_active() { self.state.update_hover(fe.abs); }
                self.area.redraw(cx);
            }
            Hit::KeyDown(key) if key.key_code == KeyCode::Escape => {
                self.state.cancel_point_drag(&mut |a| cx.widget_action(uid, a));
            }
            Hit::FingerScroll(fe) => {
                let amount = if fe.scroll.y.abs() >= fe.scroll.x.abs() { fe.scroll.y } else { fe.scroll.x };
                if amount != 0.0 {
                    // A wheel notch is about 120 units, a touchpad sends many small ones.
                    cx.widget_action(uid, ViewportAction::Navigated("Zoomed view"));
                    let factor = (amount * 0.0015).exp();
                    self.state.zoom_at_pointer(factor, fe.abs);
                    if self.state.parts_active() { self.state.update_hover(fe.abs); }
                    self.area.redraw(cx);
                }
            }
            _ => {}
        }
    }
}
