use super::*;

/// Text centred on a world-space anchor; the app owns its ID and contents.
#[derive(Clone, Debug)]
pub struct SceneLabel {
    pub id: u64,
    pub at: [f64; 3],
    pub text: String,
    pub look: LabelLook,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelLook {
    Dimension,
    Relation,
    Picked,
}

impl LabelLook {
    /// Opaque ink and scale relative to the regular UI font.
    pub(super) fn style(self) -> (Vec4f, f32) {
        match self {
            Self::Dimension => (vec4(0.13, 0.16, 0.19, 1.), 1.),
            Self::Relation => (vec4(0.38, 0.41, 0.45, 1.), 0.8),
            Self::Picked => (vec4(1., 0.30, 0.025, 1.), 1.),
        }
    }
}

pub(super) fn plate_rect(center: Vec2d, measured: Vec2d) -> Rect {
    let size = measured + dvec2(6., 4.);
    Rect {
        pos: center - size * 0.5,
        size,
    }
}

fn relation_plate(center: Vec2d, measured: Vec2d, previous: Option<Rect>) -> Rect {
    let mut plate = plate_rect(center, measured);
    if let Some(prev) = previous {
        plate.pos = dvec2(prev.pos.x + prev.size.x + 2., prev.center().y - plate.size.y * 0.5);
    } else {
        plate.pos = center + dvec2(4., -plate.size.y - 4.);
    }
    plate
}

impl State {
    pub(super) fn label_center(&self, at: V3) -> Option<Vec2d> {
        let (ndc, depth) = self.camera.project(at, self.aspect())?;
        let [x, y] = self.window_xy(ndc);
        let center = dvec2(x, y);
        (self.camera.draws_depth(depth) && self.rect.contains(center)).then_some(center)
    }

    pub(super) fn label_at(&self, abs: Vec2d) -> Option<u64> {
        if !self.rect.contains(abs) {
            return None;
        }
        self.label_plates
            .iter()
            .rev()
            .find(|(_, plate)| plate.contains(abs))
            .map(|&(id, _)| id)
    }
}

/// The scene image's vertical background gradient, sampled at the label centre.
fn plate_color(y: f32) -> Vec4f {
    let top = vec4(0.985, 0.988, 0.992, 1.);
    let bottom = vec4(0.86, 0.885, 0.915, 1.);
    top + (bottom - top) * y
}

impl SolidViewport {
    /// Replaces world-anchored labels. Later entries appear on top.
    pub fn set_labels(&mut self, cx: &mut Cx, labels: Vec<SceneLabel>) {
        self.state.relation_predecessors.clear();
        self.state.labels = labels;
        self.state.label_plates.clear();
        self.area.redraw(cx);
    }

    pub(super) fn draw_labels(&mut self, cx: &mut Cx2d) {
        let s = &mut self.state;
        s.label_plates.clear();
        if s.labels.is_empty() {
            return;
        }
        cx.begin_turtle(
            Walk::abs_rect(s.rect),
            Layout::default().with_clip(true, true),
        );
        for label in &s.labels {
            let Some(center) = s.label_center(label.at) else {
                continue;
            };
            let (ink, scale) = label.look.style();
            self.draw_label.color = ink;
            self.draw_label.font_scale = scale;
            let layout =
                self.draw_label
                    .layout(cx, 0., 0., None, false, Align::default(), &label.text);
            let size = layout.size_in_lpxs * scale;
            let measured = dvec2(size.width as f64, size.height as f64);
            let plate = if let Some(after) = s.relation_predecessors.get(&label.id) {
                let previous = after.and_then(|id| {
                    s.label_plates
                        .iter()
                        .rev()
                        .find(|(k, _)| *k == id)
                        .map(|(_, rect)| *rect)
                });
                relation_plate(center, measured, previous)
            } else {
                plate_rect(center, measured)
            };
            let center = plate.center();
            self.draw_plate.color = plate_color(((center.y - s.rect.pos.y) / s.rect.size.y) as f32);
            // Keep this plate above the preceding text when Makepad batches backgrounds.
            self.draw_plate.new_draw_call(cx);
            self.draw_plate.draw_abs(cx, plate);
            let text = Rect {
                pos: center - measured * 0.5,
                size: measured,
            };
            self.draw_label
                .draw_walk_laidout(cx, Walk::abs_rect(text), &layout);
            s.label_plates.push((label.id, plate));
        }
        cx.end_turtle();
    }
}

impl SolidViewportRef {
    /// Place relation marks sharing an anchor side by side using their measured screen widths.
    /// Each row lists label IDs in drawing order. Other labels remain centred on their anchors.
    pub fn set_sketch_labels(&self, cx: &mut Cx, labels: Vec<SceneLabel>, rows: Vec<Vec<u64>>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_labels(cx, labels);
            for row in rows {
                let mut previous = None;
                for id in row {
                    inner.state.relation_predecessors.insert(id, previous);
                    previous = Some(id);
                }
            }
        }
    }
    pub fn set_labels(&self, cx: &mut Cx, labels: Vec<SceneLabel>) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_labels(cx, labels);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relation_plates_follow_the_measured_width_and_leave_the_anchor_pickable() {
        for anchor in [dvec2(150., 100.), dvec2(345., 40.)] {
            let first = relation_plate(anchor, dvec2(22., 12.), None);
            let second = relation_plate(anchor, dvec2(33., 16.), Some(first));
            assert!(!first.contains(anchor));
            assert!(second.pos.x > first.pos.x + first.size.x);
            assert_eq!(second.center().y, first.center().y);
        }
    }
    #[test]
    fn the_widget_publishes_plates_that_fit_each_laid_out_text_run() {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        let mut view = cx.with_vm(|vm| {
            makepad_widgets::script_mod(vm);
            crate::script_mod(vm);
            let value = script_eval!(vm, {
                use mod.widgets.*
                SolidViewport{}
            });
            SolidViewport::script_from_value(vm, value)
        });
        let at = view.state.camera.target;
        view.set_labels(
            &mut cx,
            vec![
                SceneLabel {
                    id: 1,
                    at,
                    text: "60 mm".into(),
                    look: LabelLook::Dimension,
                },
                SceneLabel {
                    id: 2,
                    at,
                    text: "=".into(),
                    look: LabelLook::Relation,
                },
            ],
        );

        let pass = DrawPass::new(&mut cx);
        let mut list = DrawList2d::new(&mut cx);
        let size = dvec2(600., 400.);
        pass.set_size(&mut cx, size);
        let event = DrawEvent::default();
        let mut draw = CxDraw::new(&mut cx, &event);
        let mut cx2d = Cx2d::new(&mut draw);
        cx2d.text_runs = Some(Default::default());
        cx2d.begin_pass(&pass, None);
        list.begin_always(&mut cx2d);
        cx2d.begin_root_turtle(size, Layout::flow_down());
        let bounds = rect(80., 30., 300., 200.);
        view.draw_walk(&mut cx2d, &mut Scope::empty(), Walk::abs_rect(bounds))
            .unwrap();
        cx2d.end_pass_sized_turtle();
        list.end(&mut cx2d);
        cx2d.end_pass(&pass);

        let [(1, dimension), (2, relation)] = &view.state.label_plates[..] else {
            panic!("both drawn labels must publish their plates");
        };
        let runs = &cx2d.text_runs.as_ref().unwrap().runs;
        assert_eq!(runs.len(), 2);
        for (plate, run) in [dimension, relation].into_iter().zip(runs) {
            assert!((plate.center() - bounds.center()).length() < 1e-8);
            assert_eq!(plate.size, run.rect.size + dvec2(6., 4.));
            assert!((plate.center().x - run.rect.center().x).abs() < 1e-4);
        }
        assert!(dimension.size.x > relation.size.x && dimension.size.y > relation.size.y);
        assert!(relation.size.x > 6. && relation.size.y > 4.);
        assert_eq!(view.state.label_at(bounds.center()), Some(2));
    }
}
