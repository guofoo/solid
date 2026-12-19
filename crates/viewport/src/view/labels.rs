use super::*;

/// Text centred on a world-space anchor; the app owns its ID and contents.
#[derive(Clone, Debug)]
pub struct SceneLabel {
    pub id: u64,
    pub at: [f64; 3],
    pub text: String,
    pub look: LabelLook,
    /// A line through the anchor (two world points) that the plate must leave in sight: it then
    /// sits beside the line instead of on it. A measurement's label clears its guide this way.
    pub clear_of: Option<[[f64; 3]; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelLook {
    ReferencePlane,
    Dimension,
    Relation,
    Picked,
}

impl LabelLook {
    /// Opaque ink and scale relative to the regular UI font.
    pub(super) fn style(self) -> (Vec4f, f32) {
        match self {
            Self::ReferencePlane => (vec4(0.22, 0.43, 0.56, 1.), 0.9),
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

fn overlaps(a: Rect, b: Rect) -> bool {
    a.pos.x < b.pos.x + b.size.x && b.pos.x < a.pos.x + a.size.x && a.pos.y < b.pos.y + b.size.y && b.pos.y < a.pos.y + a.size.y
}

/// One label to place: its anchor on screen, its measured text, and for a relation mark the mark
/// it follows in its row (`Some(None)` for the first of a row; `None` for a dimension).
pub(super) struct PlateRequest {
    pub id: u64,
    pub center: Vec2d,
    pub measured: Vec2d,
    pub after: Option<Option<u64>>,
    /// For a dimension: the screen direction of a line through the anchor that the plate must
    /// not cover (see `SceneLabel::clear_of`).
    pub along: Option<Vec2d>,
}

/// Plates on either side of a line through `center` in direction `along` (unit), just clear of it.
fn beside_line(base: Rect, center: Vec2d, along: Vec2d) -> [Rect; 2] {
    let normal = dvec2(-along.y, along.x);
    let reach = base.size.x * 0.5 * normal.x.abs() + base.size.y * 0.5 * normal.y.abs() + 4.;
    [1., -1.].map(|side| Rect { pos: center + normal * (reach * side) - base.size * 0.5, size: base.size })
}

/// The plate of each label, in the order given. Dimensions are placed first, on their anchors,
/// then relation marks beside theirs (a row of marks side by side). A plate that would cover one
/// placed before it takes the first free place nearby instead, so that labels never pile up:
/// a dimension moves up or down a line, a mark goes to another corner of its anchor.
pub(super) fn place_plates(requests: &[PlateRequest]) -> Vec<Rect> {
    let mut plates: Vec<Option<Rect>> = vec![None; requests.len()];
    let mut placed: Vec<Rect> = vec![];
    let free = |placed: &[Rect], r: Rect| !placed.iter().any(|p| overlaps(*p, r));
    let take = |candidates: Vec<Rect>, placed: &mut Vec<Rect>| {
        let chosen = candidates.iter().copied().find(|r| free(placed, *r)).unwrap_or(candidates[0]);
        placed.push(chosen);
        chosen
    };
    for (i, r) in requests.iter().enumerate().filter(|(_, r)| r.after.is_none()) {
        let base = plate_rect(r.center, r.measured);
        let (dx, dy) = (base.size.x + 2., base.size.y + 2.);
        let candidates = match r.along {
            Some(along) => beside_line(base, r.center, along)
                .into_iter()
                .flat_map(|plate| [(0., 0.), (0., -dy), (0., dy)].map(|(x, y)| Rect { pos: plate.pos + dvec2(x, y), size: plate.size }))
                .collect(),
            None => [(0., 0.), (0., -dy), (0., dy), (dx, 0.), (-dx, 0.), (0., -2. * dy), (0., 2. * dy)]
                .into_iter()
                .map(|(x, y)| Rect { pos: base.pos + dvec2(x, y), size: base.size })
                .collect(),
        };
        plates[i] = Some(take(candidates, &mut placed));
    }
    for (i, r) in requests.iter().enumerate() {
        let Some(after) = r.after else { continue };
        let previous = after.and_then(|id| {
            requests
                .iter()
                .zip(&plates)
                .rev()
                .find(|(q, p)| q.id == id && p.is_some())
                .and_then(|(_, p)| *p)
        });
        let first = relation_plate(r.center, r.measured, previous);
        let size = first.size;
        let candidates = if let Some(prev) = previous {
            let up = dvec2(0., -(prev.size.y + 2.));
            vec![first, Rect { pos: prev.pos + up, size }, Rect { pos: prev.pos - up, size }]
        } else {
            // Up-right of the anchor first (as before), then the other three corners.
            let (w, h) = (size.x, size.y);
            [(4., -h - 4.), (-w - 4., -h - 4.), (4., 4.), (-w - 4., 4.), (4., -2. * h - 6.), (-w - 4., -2. * h - 6.)]
                .into_iter()
                .map(|(x, y)| Rect { pos: r.center + dvec2(x, y), size })
                .collect()
        };
        plates[i] = Some(take(candidates, &mut placed));
    }
    plates.into_iter().map(|p| p.unwrap()).collect()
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
            .filter(|(_, plate)| plate.contains(abs))
            .min_by_key(|(id, _)| self.relation_predecessors.contains_key(id))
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
        if let Some(drag::Target::Label(id)) = self.state.last_target {
            if !labels.iter().any(|label| label.id == id) { self.state.last_target = None; }
        }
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
        // Lay every visible label out first, so that the plates can make way for each other.
        let mut shown = vec![];
        let mut requests = vec![];
        for label in &s.labels {
            let Some(center) = s.label_center(label.at) else {
                continue;
            };
            let (ink, scale) = label.look.style();
            self.draw_label.font_scale = scale;
            let layout =
                self.draw_label
                    .layout(cx, 0., 0., None, false, Align::default(), &label.text);
            let size = layout.size_in_lpxs * scale;
            let measured = dvec2(size.width as f64, size.height as f64);
            // The line's direction on screen, from its two ends (or its anchor and one end when
            // the other is off screen).
            let along = label.clear_of.and_then(|[a, b]| {
                let (a, b) = (s.label_center(a).unwrap_or(center), s.label_center(b).unwrap_or(center));
                let d = b - a;
                let length = d.length();
                (length > 1e-6).then(|| d / length)
            });
            requests.push(PlateRequest {
                id: label.id,
                center,
                measured,
                after: s.relation_predecessors.get(&label.id).copied(),
                along,
            });
            shown.push((label.id, ink, scale, layout, measured));
        }
        let plates = place_plates(&requests);
        for ((id, ink, scale, layout, measured), plate) in shown.into_iter().zip(plates) {
            self.draw_label.color = ink;
            self.draw_label.font_scale = scale;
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
            s.label_plates.push((id, plate));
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
    fn a_relation_mark_makes_way_for_a_dimension_beside_the_same_line() {
        // The right side of a rectangle: its "V" mark and its length "40" share the middle of the
        // line; the length sits 16 points out. Up-right of the anchor the mark would be under it.
        let anchor = dvec2(300., 200.);
        let requests = [
            PlateRequest { id: 1, center: anchor, measured: dvec2(8., 12.), after: Some(None), along: None },
            PlateRequest { id: 2, center: anchor + dvec2(16., 0.), measured: dvec2(15., 16.), after: None, along: None },
        ];
        let plates = place_plates(&requests);
        assert!(!overlaps(plates[0], plates[1]), "{plates:?}");
        // The dimension keeps its place; the mark still leaves its anchor free.
        assert_eq!(plates[1], plate_rect(requests[1].center, requests[1].measured));
        assert!(!plates[0].contains(anchor));
    }
    #[test]
    fn a_plate_that_clears_a_line_leaves_the_whole_line_in_sight() {
        // A measurement's label on the middle of its guide, the guide in eight directions: the
        // plate takes a side of it and no point of the line (however long) is under it.
        let at = dvec2(200., 150.);
        for i in 0..8 {
            let angle = i as f64 * std::f64::consts::PI / 8.;
            let along = dvec2(angle.cos(), angle.sin());
            let request = PlateRequest { id: 1, center: at, measured: dvec2(60., 16.), after: None, along: Some(along) };
            let plate = place_plates(&[request])[0];
            for t in -400..=400 {
                assert!(!plate.contains(at + along * t as f64), "{i}: {plate:?} covers {t}");
            }
            assert!((plate.center() - at).length() < 45., "{i}: {plate:?} strays from its anchor");
        }
    }
    #[test]
    fn two_dimensions_on_one_spot_are_stacked_not_piled() {
        let at = dvec2(100., 100.);
        let requests: Vec<_> = (1..=3)
            .map(|id| PlateRequest { id, center: at, measured: dvec2(30., 16.), after: None, along: None })
            .collect();
        let plates = place_plates(&requests);
        for i in 0..3 {
            for j in i + 1..3 {
                assert!(!overlaps(plates[i], plates[j]), "{plates:?}");
            }
        }
        assert_eq!(plates[0], plate_rect(at, dvec2(30., 16.)));
    }
    #[test]
    fn marks_in_a_row_still_sit_side_by_side() {
        let at = dvec2(50., 50.);
        let requests = [
            PlateRequest { id: 1, center: at, measured: dvec2(8., 12.), after: Some(None), along: None },
            PlateRequest { id: 2, center: at, measured: dvec2(25., 12.), after: Some(Some(1)), along: None },
        ];
        let plates = place_plates(&requests);
        assert_eq!(plates[0], relation_plate(at, dvec2(8., 12.), None));
        assert_eq!(plates[1], relation_plate(at, dvec2(25., 12.), Some(plates[0])));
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
                    clear_of: None,
                },
                SceneLabel {
                    id: 2,
                    at,
                    text: "=".into(),
                    look: LabelLook::Relation,
                    clear_of: None,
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
            assert_eq!(plate.size, run.rect.size + dvec2(6., 4.));
            assert!((plate.center().x - run.rect.center().x).abs() < 1e-4);
        }
        assert!(dimension.size.x > relation.size.x && dimension.size.y > relation.size.y);
        assert!(relation.size.x > 6. && relation.size.y > 4.);
        // Two labels on one anchor no longer pile up: the first keeps the anchor, the second
        // takes the line above it, and a click on either picks that one.
        assert!((dimension.center() - bounds.center()).length() < 1e-8);
        assert!(!overlaps(*dimension, *relation));
        assert_eq!(view.state.label_at(dimension.center()), Some(1));
        assert_eq!(view.state.label_at(relation.center()), Some(2));
    }
}
