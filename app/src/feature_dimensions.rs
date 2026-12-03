//! A model-space label carries the owner and field that drive it, including an absorbed tool.
use super::*;
use solid_model::Kind;
use solid_viewport::{math::apply, LabelLook, SceneLabel};

const FIRST_LABEL: u64 = 1 << 60;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Driver {
    Size(usize),
    Constraint(u32),
}
impl Driver {
    pub(super) fn field(self) -> Field {
        match self {
            Self::Size(i) => Field::Size(i),
            Self::Constraint(k) => Field::Dimension(k),
        }
    }
}

struct Dimension {
    owner: ItemId,
    driver: Driver,
    caption: &'static str,
    value: String,
    label: SceneLabel,
}

pub(super) struct Inspector {
    feature: ItemId,
    revision: u64,
    dimensions: Vec<Dimension>,
    active: Option<usize>,
}

impl Inspector {
    fn new(s: &State, feature: ItemId) -> Self {
        let mut dimensions = Vec::new();
        let mut push = |owner, driver, caption, value, text, at| {
            let id = FIRST_LABEL + dimensions.len() as u64;
            dimensions.push(Dimension {
                owner,
                driver,
                caption,
                value,
                label: SceneLabel {
                    id,
                    at,
                    text,
                    look: LabelLook::Dimension,
                    clear_of: None,
                },
            });
        };
        let item = s.doc.item(feature).unwrap();
        let tools = if matches!(item.kind, Kind::Combine { .. }) {
            s.doc.inputs_of(feature).into_iter().skip(1).collect()
        } else {
            vec![item]
        };
        let root = combine::root_of(&s.doc, feature).unwrap();
        let body = s.displayed_items().into_iter().find(|item| {
            item.id == root.id
                || (s.rollback_body() == Some(item.id)
                    && combine::root_of(&s.doc, item.id).is_some_and(|r| r.id == root.id))
        });
        for item in tools {
            let at = body
                .and_then(|body| {
                    let mesh = &s.bodies.get(&body.id)?.mesh;
                    let surface = mesh.face_names.iter().zip(&mesh.face_info).find(|(name, _)| {
                        name.as_ref().is_some_and(|n| n.faces.iter().any(|f| f.item == item.id))
                    });
                    Some(apply(
                        &s.scene_matrix(body),
                        surface.map_or(mesh.centre, |(_, face)| face.middle),
                    ))
                })
                .unwrap_or_else(|| apply(&features::world_matrix(&s.doc, item.id), [0.; 3]));
            let stock_feature = s.doc.parent_of(item.id).and_then(|id| {
                let settings = s.doc.extrusion_settings(id)?;
                (settings.tool == item.id).then_some((id, settings))
            });
            let (owner, fields) = if let Some((result, settings)) = stock_feature {
                (result, extrusion_ends::fields(settings))
            } else {
                (item.id, sketch_ui::body_params(&s.doc, item))
            };
            for (index, (caption, value)) in fields.into_iter().enumerate() {
                if value.parse::<f64>().is_err() || !item.is_body() {
                    continue;
                }
                let unit = match caption {
                    "Angle" | "Draft" => "°",
                    "Count" => "",
                    _ => " mm",
                };
                let text = format!("{caption} {value}{unit}");
                push(owner, Driver::Size(index), caption, value, text, at);
            }
            for sketch in s.doc.inputs_of(item.id) {
                if let (Some(sk), Some(g)) =
                    (features::sketch(&s.doc, sketch.id), s.doc.sketch_geometry(sketch.id))
                {
                    for (k, at, text, number) in
                        dimensions::display::feature_labels(sk, &g, s.sketch_matrix(sketch.id))
                    {
                        push(sketch.id, Driver::Constraint(k), "Value", crate::fields::full_number(number), text, at);
                    }
                }
            }
        }
        Self {
            feature,
            revision: s.doc.revision(),
            dimensions,
            active: None,
        }
    }

    pub(super) fn labels(&self) -> impl Iterator<Item = SceneLabel> + '_ {
        self.dimensions.iter().enumerate().map(|(i, d)| {
            let mut label = d.label.clone();
            if self.active == Some(i) {
                label.look = LabelLook::Picked;
            }
            label
        })
    }
}

impl App {
    pub(super) fn inspect_feature(&mut self, cx: &mut Cx, id: ItemId) {
        let inspector = Inspector::new(&self.s, id);
        if inspector.dimensions.is_empty() {
            return;
        }
        self.inspector = Some(inspector);
        self.ui.solid_viewport(cx, ids!(viewport)).set_label_picking(true);
        self.refresh_measure_overlay(cx);
        self.status(cx, "Click a dimension to edit it. Escape closes the dimensions");
    }

    pub(super) fn refresh_driving_dimensions(&mut self) {
        let Some(i) = &self.inspector else { return };
        if self.s.selection != [i.feature] || self.s.doc.item(i.feature).is_none() {
            self.inspector = None;
        } else if i.revision != self.s.doc.revision() {
            let mut next = Inspector::new(&self.s, i.feature);
            next.active = i.active.filter(|idx| *idx < next.dimensions.len());
            self.inspector = Some(next);
        }
    }

    pub(super) fn show_driving_field(&mut self, cx: &mut Cx) {
        let active = self.inspector.as_ref().and_then(|i| i.dimensions.get(i.active?));
        self.ui.widget(cx, ids!(driving_row)).set_visible(cx, active.is_some());
        if let Some(d) = active {
            self.ui.label(cx, ids!(driving_caption)).set_text(cx, d.caption);
            self.show_field(
                cx,
                ids!(driving_value),
                Field::Driving(d.owner, d.driver),
                d.value.clone(),
            );
        }
    }

    pub(super) fn pick_driving_dimension(&mut self, cx: &mut Cx, id: u64) -> bool {
        let Some(i) = &mut self.inspector else { return false };
        let Some(index) = id
            .checked_sub(FIRST_LABEL)
            .and_then(|j| usize::try_from(j).ok())
            .filter(|idx| *idx < i.dimensions.len())
        else {
            return false;
        };
        i.active = Some(index);
        self.show_driving_field(cx);
        self.refresh_measure_overlay(cx);
        let field = self.ui.text_input(cx, ids!(driving_value));
        field.set_key_focus(cx);
        if let Some(mut input) = field.borrow_mut() {
            input.select_all(cx);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::{Constraint, Outline, Plane};
    use solid_model::{ExtrusionEnd, ShapeKind};

    #[test]
    fn the_cut_depth_and_its_sketch_dimension_edit_their_owners_and_an_automatic_end_has_no_depth_label() {
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        let sketch = s.doc.add_sketch(Plane::Xz);
        s.doc
            .sketch_add(
                sketch,
                Outline::Circle {
                    center: [0., 0.],
                    radius: 3.,
                },
            )
            .unwrap();
        let curve = s.doc.sketch_geometry(sketch).unwrap().curves[0].0;
        let k = s.doc.sketch_constrain(sketch, Constraint::Diameter(curve, 6.)).unwrap();
        let tool = s.doc.extrude(sketch, -3.).unwrap();
        let cut = s.doc.combine(CombineMode::Cut, &[stock, tool]).unwrap();
        let inspect = Inspector::new(&s, cut);
        let depth = inspect.dimensions.iter().find(|d| d.caption == "Depth").unwrap();
        assert_eq!(depth.owner, cut);
        assert_eq!(depth.value, "3");
        apply_field(&mut s.doc, cut, Field::Driving(depth.owner, depth.driver), "4.5");
        assert_eq!(s.doc.extrusion_settings(cut).unwrap().height, -4.5);
        let dimension = inspect
            .dimensions
            .iter()
            .find(|d| matches!(d.driver,Driver::Constraint(key) if key==k))
            .unwrap();
        apply_field(&mut s.doc, cut, Field::Driving(dimension.owner, dimension.driver), "8");
        assert_eq!(
            s.doc
                .sketch_geometry(sketch)
                .unwrap()
                .constraints
                .iter()
                .find(|c| c.0 == k)
                .unwrap()
                .1,
            Constraint::Diameter(curve, 8.)
        );
        s.doc.set_extrusion_end(cut, ExtrusionEnd::ThroughAll, None).unwrap();
        for row in [cut, tool] {
            let inspector = Inspector::new(&s, row);
            assert!(inspector.dimensions.iter().all(|d| d.caption != "Depth"));
            assert!(inspector
                .dimensions
                .iter()
                .any(|d| matches!(d.driver,Driver::Constraint(key) if key==k)));
        }
    }

    #[test]
    fn each_finish_dimension_edits_its_own_row_even_below_another_finish() {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        let fillet = s.doc.fillet(plate, 1., vec![]).unwrap();
        let chamfer = s.doc.chamfer(fillet, 1., vec![]).unwrap();
        let shell = s.doc.shell(chamfer, 1., None).unwrap();
        for (row, caption) in [(fillet, "Radius"), (chamfer, "Size"), (shell, "Thickness")] {
            let inspector = Inspector::new(&s, row);
            let [dimension] = inspector.dimensions.as_slice() else { panic!("one driving finish size") };
            assert_eq!(dimension.label.text, format!("{caption} 1 mm"));
            apply_field(&mut s.doc, shell, Field::Driving(dimension.owner, dimension.driver), "2");
            assert_eq!(Inspector::new(&s, row).dimensions[0].label.text, format!("{caption} 2 mm"));
            assert!(s.doc.undo());
            assert_eq!(Inspector::new(&s, row).dimensions[0].value, "1");
        }
    }

    #[test]
    fn a_rib_follows_its_stock_with_one_sketch_child_and_drives_its_own_thickness() {
        let mut s = State::default();
        let source = s.doc.add(ShapeKind::Box);
        let sketch = s.doc.add_sketch(Plane::Xy);
        s.doc.sketch_add_path(sketch, [6., 36.], &[solid_engine::Segment::Line { to: [36., 6.] }], &[]).unwrap();
        let rib = s.doc.commit_built_section(s.doc.revision(), &Kind::Rib { source, sketch, thickness: 3., flipped: false }).unwrap();
        let rows: Vec<_> = s.tree_rows().into_iter().map(|r| (r.name, r.depth)).collect();
        assert_eq!(rows, [("Part 1".into(), 0), ("Box 1".into(), 1), ("Rib 1".into(), 1), ("Sketch 1".into(), 2)]);
        let inspector = Inspector::new(&s, rib);
        assert_eq!(inspector.dimensions[0].label.text, "Thickness 3 mm");
        assert_eq!(inspector.dimensions[0].owner, rib);
    }

    #[test]
    fn blind_and_through_holes_offer_only_their_numeric_drivers() {
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        for (depth, n) in [(None, 1), (Some(3.), 2)] {
            let hole = s
                .doc
                .hole(
                    stock,
                    4.,
                    depth,
                    solid_engine::FacePick {
                        point: [0., 10., 0.],
                        normal: [0., 1., 0.],
                    },
                )
                .unwrap();
            let inspector = Inspector::new(&s, hole);
            assert_eq!(inspector.dimensions.len(), n);
            assert_eq!(inspector.dimensions[0].label.text, "Diameter 4 mm");
            assert!(s.doc.undo());
        }
    }
}
