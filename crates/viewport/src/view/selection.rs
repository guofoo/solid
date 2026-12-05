use super::*;

const SELECT_COLOR: [f32; 3] = [0.16, 0.47, 0.96];

pub(super) struct BodyStyle {
    pub(super) tint: Vec4f,
    pub(super) edge: Vec4f,
    pub(super) width: f32,
}

/// World-space middle of the selected, built bodies supplied by the caller.
pub fn selection_pivot<'a>(bodies: impl Iterator<Item = &'a SceneBody>) -> Option<V3> {
    let mut corners = bodies.flat_map(SceneBody::corners);
    let first = corners.next()?;
    let (mut low, mut high) = (first, first);
    for p in corners {
        for i in 0..3 {
            low[i] = low[i].min(p[i]);
            high[i] = high[i].max(p[i]);
        }
    }
    Some(std::array::from_fn(|i| (low[i] + high[i]) / 2.))
}

impl State {
    fn highlighted(&self, id: u64) -> bool {
        self.selection.contains(&id) || self.marked.contains(&id)
    }

    pub(super) fn body_style(&self, id: u64) -> BodyStyle {
        if self.sketch.is_some() {
            return BodyStyle {
                tint: vec4(0.88, 0.88, 0.88, 0.5),
                edge: vec4(0.52, 0.52, 0.52, 1.0),
                width: 1.0,
            };
        }
        let hovered = self.hover == Some(id);
        if self.highlighted(id) {
            let [r, g, b] = SELECT_COLOR;
            return BodyStyle {
                tint: vec4(r, g, b, if hovered { 0.54 } else { 0.45 }),
                edge: vec4(r * 0.55, g * 0.55, b * 0.75, 1.0),
                width: 2.0,
            };
        }
        BodyStyle {
            tint: if hovered { vec4(1.0, 1.0, 1.0, 0.16) } else { vec4(0.0, 0.0, 0.0, 0.0) },
            edge: vec4(0.13, 0.15, 0.18, 1.0),
            width: 1.25,
        }
    }

    /// The middle of the selected bodies, where the handles sit.
    pub(super) fn pivot(&self) -> Option<V3> {
        selection_pivot(self.shown.iter().map(|s| &s.body).filter(|b| self.selection.contains(&b.id)))
    }

}

impl SolidViewport {
    pub fn set_selection(&mut self, cx: &mut Cx, ids: &[u64]) {
        if self.state.selection != ids {
            self.state.selection = ids.to_vec();
            self.area.redraw(cx);
        }
    }

    /// Highlight the roots of selected inputs without giving them handles.
    pub fn set_marked(&mut self, cx: &mut Cx, ids: &[u64]) {
        if self.state.marked != ids {
            self.state.marked = ids.to_vec();
            self.area.redraw(cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sketch_mode_subdues_every_body_and_ignores_highlights() {
        let mut s = State { selection: vec![1], marked: vec![2], ..Default::default() };
        let normal = vec4(0.0, 0.0, 0.0, 0.0);
        let hovered = vec4(1.0, 1.0, 1.0, 0.16);
        let [r, g, b] = SELECT_COLOR;
        let selected = vec4(r, g, b, 0.45);
        let selected_hover = vec4(r, g, b, 0.54);
        let ordinary_edge = vec4(0.13, 0.15, 0.18, 1.0);
        let selected_edge = vec4(r * 0.55, g * 0.55, b * 0.75, 1.0);
        let cases = [
            (1, selected, selected_hover, selected_edge, 2.0),
            (2, selected, selected_hover, selected_edge, 2.0),
            (3, normal, hovered, ordinary_edge, 1.25),
        ];
        for (id, tint, hover_tint, edge, width) in cases {
            for (hover, expected) in [(None, tint), (Some(id), hover_tint)] {
                s.hover = hover;
                let style = s.body_style(id);
                assert_eq!((style.tint, style.edge, style.width), (expected, edge, width));
            }
        }

        s.enter_sketch(SketchPlane { origin: [0.0; 3], u: axis(0), v: axis(1) });
        for id in [1, 2, 3] {
            for hover in [None, Some(id)] {
                s.hover = hover;
                let style = s.body_style(id);
                assert_eq!(style.tint, vec4(0.88, 0.88, 0.88, 0.5));
                assert_eq!(style.edge, vec4(0.52, 0.52, 0.52, 1.0));
                assert_eq!(style.width, 1.0);
            }
        }
        s.leave_sketch();
        assert_eq!(s.body_style(1).tint, selected);
        assert_eq!(s.body_style(2).tint, selected);
    }

    #[test]
    fn a_marked_body_is_highlighted_but_does_not_supply_a_pivot_or_start_a_move() {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        let mut s = State { marked: vec![1], tool: Tool::Move, ..Default::default() };
        s.shown.push(Shown {
            body: SceneBody { id: 1, color: [0; 3], matrix: IDENTITY, mesh: Arc::new(MeshData::default()) },
            render: Arc::new(replacement::PreparedMesh::new(&MeshData::default()).upload(&mut cx)),
        });
        assert!(s.highlighted(1));
        assert!(s.pivot().is_none());
        assert!(matches!(s.drag_from_press(dvec2(10.0, 10.0), Some(1), None, false), Drag::Orbit));
        s.selection = vec![1];
        s.marked.clear();
        assert!(s.highlighted(1));
        assert_eq!(s.pivot(), Some([0.0; 3]));
    }
}
