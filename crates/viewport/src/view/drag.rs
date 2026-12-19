use super::*;

/// What a drag in the view does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Select,
    Move,
    Rotate,
}

/// What the first press actually took. In Move and Rotate the body
/// itself is the target. Select distinguishes faces and edges too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Target {
    Stock(Tool, u64, Option<Part>),
    Label(u64),
    Outline([f64; 2], Snap),
}

impl Target {
    fn same(self, other: Self, reach: f64) -> bool {
        match (self, other) {
            // The first click can create the very point the next snaps to.
            (Self::Outline(a, Snap::Point(i)), Self::Outline(b, Snap::Point(j))) => i == j && a == b,
            (Self::Outline(a, _), Self::Outline(b, _)) => (a[0] - b[0]).hypot(a[1] - b[1]) <= reach,
            _ => self == other,
        }
    }
}

/// The parts of a handle. Axes are 0 X, 1 Y, 2 Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Handle {
    Arrow(usize),
    Ring(usize),
    Section,
}

#[derive(Clone, Debug, Default)]
pub(super) enum Drag {
    #[default]
    None,
    /// Pressed, not yet moved far enough to be a drag. `body` is what was under the pointer.
    Pressed { body: Option<u64>, handle: Option<Handle>, primary: bool, shift: bool, pan: bool },
    /// `label`: the label the press landed on, as the view was drawn when it was pressed.
    SketchPressed { primary: bool, shift: bool, pan: bool, candidate: Option<DragPoint>, label: Option<u64> },
    SketchPoint { point: DragPoint, last_alt: bool },
    Orbit,
    Pan,
    /// Along a world axis through `pivot`: `start` is the parameter along it at the press.
    MoveAxis { axis: usize, pivot: V3, start: f64 },
    MoveSection { pivot: V3, normal: V3, last: Option<f64> },
    /// Over the horizontal plane through `anchor`, the point grabbed.
    MovePlane { anchor: V3 },
    /// About a world axis through `pivot`: `last` is the pointer's angle at the latest event and
    /// `turned` the sum of the steps since the press, radians.
    Rotate { axis: usize, pivot: V3, last: f64, turned: f64 },
}

pub(super) const HANDLE_DEPTH_SCALE: f32 = 0.06;

#[derive(Clone, Copy)]
pub(super) enum HandleLayer { Section, Object }
pub(super) const HANDLE_LAYERS: [HandleLayer; 2] = [HandleLayer::Section, HandleLayer::Object];
/// A handle's length as a share of the view's height.
const HANDLE_SIZE: f64 = 0.17;
/// How near the pointer must be to a handle to grab it, layout points.
pub(super) const HANDLE_REACH: f64 = 9.0;
/// A press becomes a drag after this many layout points.
const DRAG_START: f64 = 4.0;

const MOVE_SNAP: f64 = 1.0;
const ROTATE_SNAP: f64 = 5.0;

fn snap(value: f64, step: f64) -> f64 {
    (value / step).round() * step
}

impl State {
    pub(super) fn segment_hit_distance(&self, pointer: [f64; 2], a: [f64; 2], b: [f64; 2]) -> Option<f64> {
        // Clip the centreline before applying the screen-space grab tolerance.
        let min = [self.rect.pos.x, self.rect.pos.y];
        let max = [min[0] + self.rect.size.x, min[1] + self.rect.size.y];
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for k in 0..2 {
            let step = b[k] - a[k];
            if step == 0.0 {
                if !(min[k]..=max[k]).contains(&a[k]) { return None }
            } else {
                let enter = (min[k] - a[k]) / step;
                let exit = (max[k] - a[k]) / step;
                lo = lo.max(enter.min(exit));
                hi = hi.min(enter.max(exit));
            }
        }
        let point = |t: f64| [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
        (lo <= hi).then(|| dist_point_segment_2d(pointer, point(lo), point(hi)))
    }

    /// A handle's length in the world, so that it keeps its size on screen.
    pub(super) fn handle_size(&self, pivot: V3) -> f64 {
        let depth = dot(sub(pivot, self.camera.eye()), self.camera.basis().2).max(self.camera.clip_planes().0);
        self.camera.units_per_point(depth, self.rect.size.y) * self.rect.size.y * HANDLE_SIZE
    }

    pub(super) fn handle_visible(&self, handle: Handle, pivot: V3, size: f64) -> bool {
        if self.sketch.is_some() { return false; }
        let depth = dot(sub(pivot, self.camera.eye()), self.camera.basis().2);
        // Keep the whole handle, including the ring tube, inside the drawable depth range.
        let radius = size * 1.02;
        if ![depth - radius, depth + radius].into_iter()
            .all(|z| self.camera.draws_depth(z * f64::from(HANDLE_DEPTH_SCALE))) {
            return false;
        }
        match handle {
            Handle::Arrow(i) => {
                let tip = add(pivot, scale(axis(i), size));
                self.to_window(pivot).zip(self.to_window(tip)).is_some_and(|(a, b)| {
                    (a[0] - b[0]).hypot(a[1] - b[1]) >= 12.0
                })
            }
            Handle::Section => true,
            Handle::Ring(i) => {
                let sight = if self.camera.perspective() {
                    normalize(sub(self.camera.eye(), pivot))
                } else {
                    self.camera.basis().2
                };
                sight[i].abs() >= 8.0_f64.to_radians().sin()
            }
        }
    }

    /// The handle under the pointer, if the tool shows handles.
    pub(super) fn handle_at(&self, abs: Vec2d) -> Option<Handle> {
        if self.face_only_picking { return None; }
        HANDLE_LAYERS.iter().rev().find_map(|layer| match layer {
            HandleLayer::Object if self.tool != Tool::Select => self.handle_at_pivot(abs, self.pivot()?),
            HandleLayer::Section if self.section_handle_at(abs) => Some(Handle::Section),
            _ => None,
        })
    }

    pub(super) fn handle_at_pivot(&self, abs: Vec2d, pivot: V3) -> Option<Handle> {
        let size = self.handle_size(pivot);
        let pointer = [abs.x, abs.y];
        let mut best: Option<(Handle, f64)> = None;
        let mut consider = |handle: Handle, a: V3, b: V3| {
            let (Some(a), Some(b)) = (self.to_window(a), self.to_window(b)) else {
                return;
            };
            let Some(d) = self.segment_hit_distance(pointer, a, b) else { return };
            if d < HANDLE_REACH && best.is_none_or(|(_, e)| d < e) {
                best = Some((handle, d));
            }
        };
        match self.tool {
            Tool::Select => {}
            Tool::Move => {
                for i in 0..3 {
                    if !self.handle_visible(Handle::Arrow(i), pivot, size) { continue; }
                    consider(Handle::Arrow(i), add(pivot, scale(axis(i), size * 0.12)), add(pivot, scale(axis(i), size)));
                }
            }
            Tool::Rotate => {
                for i in 0..3 {
                    if !self.handle_visible(Handle::Ring(i), pivot, size) { continue; }
                    let (u, v) = plane_basis(axis(i));
                    let n = 48;
                    let point = |k: usize| {
                        let a = k as f64 / n as f64 * std::f64::consts::TAU;
                        add(pivot, add(scale(u, size * a.cos()), scale(v, size * a.sin())))
                    };
                    for k in 0..n {
                        consider(Handle::Ring(i), point(k), point(k + 1));
                    }
                }
            }
        }
        best.map(|(handle, _)| handle)
    }

    /// The angle of the pointer round `axis` through `pivot`, radians.
    fn angle_at(&self, abs: Vec2d, axis_index: usize, pivot: V3) -> Option<f64> {
        let (o, d) = self.ray_at(abs);
        let n = axis(axis_index);
        let t = ray_plane(o, d, pivot, n).or_else(|| ray_plane(o, d, pivot, scale(n, -1.0)))?;
        let p = sub(add(o, scale(d, t)), pivot);
        let (u, v) = plane_basis(n);
        Some(dot(p, v).atan2(dot(p, u)))
    }

    /// Turns a press that moved far enough into the corresponding drag.
    pub(super) fn drag_from_press(&self, abs_start: Vec2d, body: Option<u64>, handle: Option<Handle>, pan: bool) -> Drag {
        if pan {
            return Drag::Pan;
        }
        if handle == Some(Handle::Section) {
            return self.start_section_drag(abs_start);
        }
        let pivot = self.pivot();
        match (handle, pivot) {
            (Some(Handle::Arrow(i)), Some(pivot)) => {
                let (o, d) = self.ray_at(abs_start);
                if let Some(start) = line_param_nearest_ray(pivot, axis(i), o, d) {
                    return Drag::MoveAxis { axis: i, pivot, start };
                }
            }
            (Some(Handle::Ring(i)), Some(pivot)) => {
                if let Some(start) = self.angle_at(abs_start, i, pivot) {
                    return Drag::Rotate { axis: i, pivot, last: start, turned: 0.0 };
                }
            }
            _ => {}
        }
        if handle.is_some() {
            return Drag::None;
        }
        // With the Move tool a selected body slides over the ground.
        if !self.face_only_picking && self.tool == Tool::Move && body.is_some_and(|id| self.selection.contains(&id)) {
            let (o, d) = self.ray_at(abs_start);
            if let Some((_, anchor)) = self.pick(o, d) {
                // At the horizon the starting ray cannot locate a point on the drag plane.
                // Starting anyway lets the first tilted ray move the body toward the eye.
                if ray_plane(o, d, anchor, axis(1)).is_none() {
                    return Drag::None;
                }
                return Drag::MovePlane { anchor };
            }
        }
        Drag::Orbit
    }

    /// A press of the window at `at`, at the platform's `time`, as the view hears every one
    /// (`Event::MouseDown`, wherever it lands, or a touch): whether it is the second of a
    /// double click, by the view's count of taps.
    pub(super) fn count_press(&mut self, time: f64, at: Vec2d) -> bool {
        let second = self.taps.press(time, at);
        self.last_press = Some(second);
        second
    }

    pub(super) fn pointer_tap_down(&mut self, at: Vec2d, primary: bool, shift: bool, pan: bool, second: bool) {
        self.double_press = second && primary;
        if self.sketch.is_none() {
            let last = self.last_target.take();
            self.double_press &= last.is_some_and(|previous| {
                let (body, hit) = self.pointer_target(at);
                body.is_some_and(|id| previous.same(Target::Stock(self.tool, id, hit.map(|h| h.part)), 0.))
            });
        } else if !self.double_press {
            self.last_target = None;
        }
        self.pointer_down(at, primary, shift, pan);
    }

    pub(super) fn pointer_down(&mut self, abs: Vec2d, primary: bool, shift: bool, pan: bool) {
        self.last_abs = abs;
        self.pressed_part = None;
        self.double_press &= primary && !shift && !self.surface_picking && !self.face_only_picking;
        self.drag = if let Some(mode) = &mut self.sketch {
            mode.pointer = None;
            let candidate = if primary && self.point_dragging {
                self.drag_point_at(abs)
            } else {
                None
            };
            // The label under the press as drawn now: a field's blur that the press causes can
            // change the document and clear the plates before the release (N-393, law 5).
            let label = self.label_picking.then(|| self.label_at(abs)).flatten();
            Drag::SketchPressed { primary, shift, pan, candidate, label }
        } else {
            let handle = if primary { self.handle_at(abs) } else { None };
            let (body, part) = if matches!(handle, Some(Handle::Arrow(_) | Handle::Ring(_))) {
                (None, None)
            } else {
                if pan || self.double_press { self.target_at(abs, true) } else { self.pointer_target(abs) }
            };
            self.pressed_part = part;
            Drag::Pressed { body, handle, primary, shift, pan }
        };
    }

    pub(super) fn pointer_move(&mut self, start: Vec2d, abs: Vec2d, free: bool, emit: &mut impl FnMut(ViewportAction)) {
        let moved = abs - start;
        let past_threshold = moved.x.abs().max(moved.y.abs()) >= DRAG_START;
        match self.drag {
            Drag::Pressed { .. } | Drag::SketchPressed { .. } if !past_threshold => return,
            Drag::SketchPressed { candidate: Some(point), .. } if self.point_dragging => {
                self.drag = Drag::SketchPoint { point, last_alt: free };
                emit(ViewportAction::SketchDragBegin { index: point.index });
            }
            Drag::SketchPressed { shift, pan, .. } => {
                self.last_abs = start;
                self.drag = if shift || pan { Drag::Pan } else { Drag::Orbit };
            }
            Drag::Pressed { body, handle, shift, pan, .. } => {
                // Shift-drag on empty space pans; on a body or handle Shift only means "add".
                self.last_abs = start;
                self.drag = self.drag_from_press(start, body, handle, pan || (shift && body.is_none() && handle.is_none()));
                if matches!(self.drag, Drag::MoveAxis { .. } | Drag::MovePlane { .. } | Drag::Rotate { .. }) {
                    emit(ViewportAction::DragBegin);
                }
            }
            _ => {}
        }
        self.drag_to(abs, start, free, emit);
    }

    pub(super) fn pointer_up(&mut self, start: Vec2d, abs: Vec2d, free: bool, is_over: bool, emit: &mut impl FnMut(ViewportAction)) {
        // Include a final position delivered only on release, without repeating the last point move.
        if !matches!(self.drag, Drag::SketchPoint { last_alt, .. } if abs == self.last_abs && free == last_alt) {
            self.pointer_move(start, abs, free, emit);
        }
        let drag = std::mem::take(&mut self.drag);
        if let Drag::SketchPressed { primary: true, shift, label: pressed, .. } = drag {
            if is_over && (self.projected_sketch_picking || self.label_picking && self.point_dragging) {
                // The label the press landed on, as drawn when it was pressed: a click that did
                // not move is a click on what it pressed, also when a field's blur at the press
                // changed the document and the plates were drawn again, or not yet, before the
                // release (N-393, law 5); otherwise the label under the release.
                let mut label = self.label_picking.then(|| pressed.or_else(|| self.label_at(abs))).flatten();
                if let Some(mode) = &mut self.sketch {
                    let previous = self.last_target.take();
                    // During relayout there may be no plates yet. A laid-out
                    // miss, or another label at this point, is a new target.
                    if self.double_press && self.label_picking && self.label_plates.is_empty() {
                        if let Some(Target::Label(id)) = previous { label = Some(id); }
                    }
                    self.last_target = label.map(Target::Label);
                    let double = self.double_press && previous.zip(self.last_target)
                        .is_some_and(|(a, b)| a.same(b, 0.));
                    if label.is_none() { mode.pointer = Some((abs, free)); }
                    let plane = mode.plane;
                    let projection = SketchProjection::new(self, plane);
                    emit(ViewportAction::SketchPick { at: [abs.x, abs.y], label, additive: shift, double, projection });
                }
                return;
            }
        }
        if let Drag::Pressed { primary: true, shift, .. } | Drag::SketchPressed { primary: true, shift, .. } = drag {
            if let Some(id) = self.label_at(abs).filter(|_| is_over && self.label_picking) {
                self.pressed_part = None;
                let plane_hit = self.sketch_plane_hit(abs);
                emit(ViewportAction::LabelClick { id, additive: shift, plane_hit });
                return;
            }
        }
        match drag {
            Drag::SketchPoint { .. } => emit(ViewportAction::SketchDragEnd),
            Drag::SketchPressed { primary, shift, pan, .. } => {
                if pan && !primary && is_over {
                    emit(ViewportAction::Context { at:abs,body:None,hit:None });
                } else if primary && is_over {
                    if let Some(mode) = &mut self.sketch { mode.pointer = Some((abs, free)); }
                    self.saw_the_view();
                    if let Some(hit) = self.sketch_hit(abs, free) {
                        let raw = self.unsnapped_sketch_pointer().unwrap_or(hit.point);
                        let target = Target::Outline(hit.point, hit.snap);
                        let previous = self.last_target.replace(target);
                        let double = self.double_press && previous.is_some_and(|p| p.same(target, hit.reach));
                        emit(ViewportAction::SketchClick { point: hit.point, raw, snap: hit.snap, reach: hit.reach, additive: shift, double });
                    }
                }
            }
            Drag::Pressed { body, handle, shift, pan, primary } => {
                // A click. On a handle it does nothing; elsewhere it picks.
                if pan && is_over && matches!(drag, Drag::Pressed { primary: false, .. }) {
                    emit(ViewportAction::Context { at: abs, body, hit: self.pressed_part.take() });
                } else if !pan && matches!(handle, None | Some(Handle::Section)) && is_over {
                    if self.double_press && !shift {
                        if let Some(hit) = self.pressed_part.take() {
                            emit(ViewportAction::Inspect(hit));
                            return;
                        }
                    }
                    if primary && !shift {
                        self.last_target = body.map(|id| Target::Stock(self.tool, id, self.pressed_part.map(|h| h.part)));
                    }
                    emit(ViewportAction::Pick { id: body, additive: shift });
                    if let Some(h) = self.pressed_part.take().filter(|_| self.parts_active()) {
                        emit(ViewportAction::PickPart {
                            body: h.body, part: h.part, point: h.point, normal: h.normal, additive: shift,
                        });
                    } else if self.surface_picking && !self.face_only_picking && self.parts_active() && body.is_some() {
                        let (o, d) = self.ray_at(start);
                        if let Some(hit) = self.surface(o, d).filter(|hit| Some(hit.body.id) == body) {
                            let point = to_local_point(&hit.body.matrix, add(o, scale(d, hit.distance)));
                            let cap = self.sections.get(&hit.body.id)
                                .filter(|_| hit.triangle.is_none()).map(|cut| cut.section);
                            emit(ViewportAction::PickSurface { body: hit.body.id, point, cap });
                        }
                    }
                }
            }
            Drag::MoveAxis { .. } | Drag::MovePlane { .. } | Drag::Rotate { .. } => {
                emit(ViewportAction::DragEnd);
            }
            // A turn or a pan of a sketch ends with the pointer where it was let go: what is under
            // it there is told when the view is next drawn (`sketch_rehover`).
            Drag::Orbit | Drag::Pan => {
                if let Some(mode) = self.sketch.as_mut().filter(|_| is_over) { mode.pointer = Some((abs, free)); }
            }
            Drag::MoveSection { .. } | Drag::None => {}
        }
    }

    fn drag_to(&mut self, abs: Vec2d, start_abs: Vec2d, free: bool, emit: &mut impl FnMut(ViewportAction)) {
        let delta = abs - self.last_abs;
        self.last_abs = abs;
        let (o, d) = self.ray_at(abs);
        let height = self.rect.size.y;
        let camera = &self.camera;
        match &mut self.drag {
            Drag::MoveSection { pivot, normal, last } => {
                let by = if let Some(previous) = last {
                    let Some(next) = line_param_nearest_ray(*pivot, *normal, o, d) else { return };
                    next - std::mem::replace(previous, next)
                } else {
                    let depth = dot(sub(*pivot, camera.eye()), camera.basis().2);
                    -delta.y * camera.units_per_point(depth, height)
                };
                if by.is_finite() && by != 0.0 {
                    emit(ViewportAction::SectionMoved { by });
                }
            }
            Drag::SketchPoint { last_alt, .. } => {
                *last_alt = free;
                if let Some(hit) = self.sketch_hit(abs, free) {
                    emit(ViewportAction::SketchDrag { point: hit.point, snap: hit.snap, reach: hit.reach });
                }
            }
            Drag::Orbit if delta.x != 0.0 || delta.y != 0.0 => {
                self.camera.orbit(delta.x, delta.y);
                emit(ViewportAction::Navigated("Orbited view"));
            }
            Drag::Pan if delta.x != 0.0 || delta.y != 0.0 => {
                self.camera.pan(delta.x, delta.y, height);
                emit(ViewportAction::Navigated("Panned view"));
            }
            Drag::MoveAxis { axis: i, pivot, start } => {
                if let Some(now) = line_param_nearest_ray(*pivot, axis(*i), o, d) {
                    let by = if free { now - *start } else { snap(now - *start, MOVE_SNAP) };
                    emit(ViewportAction::MoveBy { delta: scale(axis(*i), by) });
                }
            }
            Drag::MovePlane { anchor } => {
                if let Some(t) = ray_plane(o, d, *anchor, [0.0, 1.0, 0.0]).or_else(|| ray_plane(o, d, *anchor, [0.0, -1.0, 0.0])) {
                    let p = add(o, scale(d, t));
                    let mut by = [p[0] - anchor[0], 0.0, p[2] - anchor[2]];
                    if abs == start_abs {
                        by = [0.0; 3];
                    } else if !free {
                        by = [snap(by[0], MOVE_SNAP), 0.0, snap(by[2], MOVE_SNAP)];
                    }
                    emit(ViewportAction::MoveBy { delta: by });
                }
            }
            Drag::Rotate { axis: i, pivot, last, turned, .. } => {
                let (i, pivot) = (*i, *pivot);
                // Sum the small steps, so that a drag can go round more than once.
                let (o2, d2) = (o, d);
                let n = axis(i);
                let hit = ray_plane(o2, d2, pivot, n).or_else(|| ray_plane(o2, d2, pivot, scale(n, -1.0)));
                if let Some(t) = hit {
                    let p = sub(add(o2, scale(d2, t)), pivot);
                    let (u, v) = plane_basis(n);
                    let now = dot(p, v).atan2(dot(p, u));
                    let mut step = now - *last;
                    if step > std::f64::consts::PI {
                        step -= std::f64::consts::TAU;
                    } else if step < -std::f64::consts::PI {
                        step += std::f64::consts::TAU;
                    }
                    *last = now;
                    *turned += step;
                    let degrees = turned.to_degrees();
                    let degrees = if abs == start_abs { 0.0 } else if free { degrees } else { snap(degrees, ROTATE_SNAP) };
                    emit(ViewportAction::RotateBy { axis: i, degrees });
                }
            }
            Drag::None | Drag::Pressed { .. } | Drag::SketchPressed { .. } | Drag::Orbit | Drag::Pan => {}
        }
    }
}

impl SolidViewport {
    pub(super) fn end_press(&mut self, cx: &mut Cx) {
        match std::mem::take(&mut self.state.drag) {
            Drag::MoveAxis { .. } | Drag::MovePlane { .. } | Drag::Rotate { .. } =>
                cx.widget_action(self.uid, ViewportAction::DragEnd),
            Drag::SketchPoint { .. } => cx.widget_action(self.uid, ViewportAction::SketchDragEnd),
            _ => {}
        }
        self.state.pressed_part = None;
    }

    pub fn set_tool(&mut self, cx: &mut Cx, tool: Tool) {
        if self.state.tool != tool {
            self.end_press(cx);
            self.state.tool = tool;
            if self.state.part_picking {
                self.state.pressed_part = None;
                self.state.hover_part = None;
                self.state.overlays_dirty = true;
                self.state.refresh_hover = true;
            }
            self.state.hover_handle = None;
            self.area.redraw(cx);
        }
    }

    pub fn tool(&self) -> Tool {
        self.state.tool
    }
}

/// The view's count of taps (N-360): a press is the second of a double click when it is the
/// second of two accepted presses close in time and place, by the platform's rule
/// (`process_tap_count`: within `TAP_COUNT_TIME` and `TAP_COUNT_DISTANCE` of the last press one
/// more, after three a first again), counted from the press's own time and place. Where nothing
/// is refused the count is the platform's, press for press. A press the app refused is forgotten
/// (`forget`): the count is as it was before it, so the next press is counted against the last
/// accepted one. The platform's `tap_count` is not read.
#[derive(Clone, Copy, Debug, Default)]
pub struct Taps {
    last: Option<(f64, Vec2d)>,
    count: u32,
    /// The count before the last press, for `forget`; taken by it, so a second forget is none.
    before: Option<(Option<(f64, Vec2d)>, u32)>,
}

impl Taps {
    /// A press at `at` at the platform's `time` (s): whether it is the second of a double click.
    pub fn press(&mut self, time: f64, at: Vec2d) -> bool {
        use makepad_widgets::event::{TAP_COUNT_DISTANCE, TAP_COUNT_TIME};
        self.before = Some((self.last, self.count));
        let near = self.last.is_some_and(|(t, p)| time - t < TAP_COUNT_TIME && (at - p).length() < TAP_COUNT_DISTANCE);
        self.count = if near && self.count < 3 { self.count + 1 } else { 1 };
        self.last = Some((time, at));
        self.count == 2
    }

    /// The last press was refused: it is forgotten, the count as it was before it.
    pub fn forget(&mut self) {
        if let Some((last, count)) = self.before.take() {
            self.last = last;
            self.count = count;
        }
    }

    /// The count of the last press kept (0 before any).
    pub fn count(&self) -> u32 {
        self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forgotten_press_is_not_a_tap() {
        let at = dvec2(100., 100.);
        let presses = |taps: &mut Taps, times: &[f64]| times.iter().map(|&t| taps.press(t, at)).collect::<Vec<_>>();
        // The platform's count, a cycle of three: a double click is its second press.
        let mut taps = Taps::default();
        assert_eq!(presses(&mut taps, &[0., 0.1, 0.2, 0.3, 0.4]), [false, true, false, false, true]);
        // Two refused presses, then two accepted at once (review BH's third read): the second
        // accepted is the double, as with no refusal.
        let mut taps = Taps::default();
        for t in [0., 0.1] { taps.press(t, at); taps.forget(); }
        assert_eq!(presses(&mut taps, &[0.2, 0.3, 0.4, 0.5]), [false, true, false, false]);
        // An accepted press, a refused one, an accepted one: the refused is forgotten, the third
        // is the second of the two accepted.
        let mut taps = Taps::default();
        assert!(!taps.press(0., at));
        assert!(taps.press(0.1, at));
        taps.forget();
        taps.forget();
        assert!(taps.press(0.2, at), "a second forget is none");
        // Past the time or the distance: a first press.
        let mut taps = Taps::default();
        assert!(!taps.press(0., at));
        assert!(!taps.press(0.6, at));
        assert!(!taps.press(0.7, at + dvec2(6., 0.)));
        assert_eq!(taps.count(), 1);
    }

    #[test]
    fn a_handle_clipped_by_its_draw_scale_cannot_be_grabbed() {
        let mut s = State::default();
        s.camera.toggle_perspective();
        s.camera.distance = 100.0;
        let pivot = add(s.camera.eye(), scale(s.camera.basis().2, 50.0));
        assert!(!s.handle_visible(Handle::Arrow(0), pivot, 3.0));
    }

    #[test]
    fn an_end_on_arrow_and_an_edge_on_ring_are_hidden() {
        let mut s = State::default();
        s.camera.set_standard(StandardView::Front);
        s.rect.size = dvec2(800.0, 600.0);
        let p = s.camera.target;
        let size = s.handle_size(p);
        assert!(!s.handle_visible(Handle::Arrow(2), p, size));
        assert!(!s.handle_visible(Handle::Ring(0), p, size));
        assert!(s.handle_visible(Handle::Arrow(0), p, size));
        assert!(s.handle_visible(Handle::Ring(2), p, size));
    }

    #[test]
    fn a_handle_press_with_no_solution_never_starts_an_orbit() {
        let s = State::default();
        assert!(matches!(s.drag_from_press(dvec2(1.0, 1.0), None, Some(Handle::Arrow(0)), false), Drag::None));
    }

    #[test]
    fn release_applies_the_final_axis_position_before_ending_the_drag() {
        let mut s = State::default();
        s.rect.size = dvec2(800.0, 600.0);
        s.camera.set_standard(StandardView::Front);
        s.drag = Drag::MoveAxis { axis: 0, pivot: s.camera.target, start: 0.0 };
        let mut actions = Vec::new();
        s.pointer_up(dvec2(400.0, 300.0), dvec2(450.0, 300.0), false, true, &mut |a| actions.push(a));
        assert!(matches!(actions.as_slice(), [ViewportAction::MoveBy { delta }, ViewportAction::DragEnd] if delta[0] > 0.0));
    }

    #[test]
    fn a_distant_release_without_a_move_is_a_drag() {
        let mut s = State::default();
        let yaw = s.camera.yaw;
        s.drag = Drag::Pressed { body: None, handle: None, primary: true, shift: false, pan: false };
        let mut actions = Vec::new();
        s.pointer_up(dvec2(40.0, 30.0), dvec2(60.0, 30.0), false, true, &mut |a| actions.push(a));
        assert_ne!(s.camera.yaw, yaw);
        assert!(!actions.iter().any(|a| matches!(a, ViewportAction::Pick { .. })));
    }

    #[test]
    fn a_handle_outside_the_view_cannot_reach_back_across_the_border() {
        let mut s = State::default();
        s.rect.size = dvec2(800.0, 600.0);
        assert_eq!(s.segment_hit_distance([1.0, 24.0], [-2.0, 20.0], [-2.0, 28.0]), None);
        assert_eq!(s.segment_hit_distance([1.0, 20.0], [-5.0, 20.0], [10.0, 20.0]), Some(0.0));
    }

    #[test]
    fn the_parallel_demo_drags_hit_the_x_handles_and_reach_their_final_snaps() {
        let mut s = State::default();
        s.rect.pos = dvec2(231.0, 41.0);
        s.rect.size = dvec2(838.0, 738.0);
        let start = dvec2(895.0, 465.0);
        let pivot = [55.0, 20.0, 0.0];
        s.tool = Tool::Move;
        assert_eq!(s.handle_at_pivot(start, pivot), Some(Handle::Arrow(0)));
        let (o, d) = s.ray_at(start);
        s.drag = Drag::MoveAxis { axis: 0, pivot, start: line_param_nearest_ray(pivot, axis(0), o, d).unwrap() };
        let mut actions = Vec::new();
        s.pointer_up(start, dvec2(789.0, 433.0), false, true, &mut |a| actions.push(a));
        assert!(matches!(actions.as_slice(), [ViewportAction::MoveBy { delta }, ViewportAction::DragEnd] if *delta == [-32.0, 0.0, 0.0]));

        let start = dvec2(774.0, 461.0);
        let pivot = [23.0, 20.0, 0.0];
        s.tool = Tool::Rotate;
        assert_eq!(s.handle_at_pivot(start, pivot), Some(Handle::Ring(0)));
        s.drag = Drag::Rotate { axis: 0, pivot, last: s.angle_at(start, 0, pivot).unwrap(), turned: 0.0 };
        actions.clear();
        s.pointer_up(start, dvec2(774.0, 307.0), false, true, &mut |a| actions.push(a));
        assert!(matches!(actions.as_slice(), [ViewportAction::RotateBy { axis: 0, degrees: 90.0 }, ViewportAction::DragEnd]));
    }
}
