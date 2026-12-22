//! The mesh-derived measurements shown in the properties panel.
use crate::{fields::measure_text, show_number, State};
use solid_engine::{Bounded, Mesh, P3};
use solid_model::Item;
use solid_viewport::math::{apply, M34};

#[derive(Clone)]
pub(super) struct BodyMeasures {
    pub(super) exact: bool,
    pub(super) hole_counts: Vec<solid_engine::HoleCount>,
    pub(super) finish_runs: Vec<solid_engine::FinishRun>,
    pub(super) combination: Option<solid_engine::CombinationReport>,
    /// Hole entries left out of this body's history because they have nothing to cut.
    pub(super) left_out: Vec<solid_engine::LeftOutCopy>,
    /// Stored edges of this body's rows found with an end they were picked at no longer at
    /// them (N-162).
    pub(super) unheld_ends: Vec<solid_engine::UnheldEnd>,
    pub(super) reason: Option<String>,
    size: [solid_engine::Bounded; 3],
    /// The volume, area and centre the window writes, each with how far it can be off (N-088):
    /// all from one body, the engine's `Mesh::shown_*` (the one place that decides the digits).
    pub(super) volume: solid_engine::Bounded,
    area: solid_engine::Bounded,
    centre: (P3, f64),
    // A cached nested measure may be turned after evaluation.
    approximate: Option<std::sync::Arc<Mesh>>,
}

impl BodyMeasures {
    /// The measures of `mesh`, a body built from sketches that miss their own dimensions by up
    /// to `sketch_miss` mm (`Document::sketch_miss`).
    pub(super) fn from_mesh(mesh: &std::sync::Arc<Mesh>, sketch_miss: f64) -> Self {
        Self {
            exact: mesh.exact, hole_counts: mesh.hole_counts.clone(), finish_runs: mesh.finish_runs.clone(), combination: mesh.combination, left_out: mesh.left_out.clone(),
            unheld_ends: mesh.unheld_ends.clone(),
            reason: mesh.approximation_reason().map(str::to_owned),
            size: mesh.shown_size(sketch_miss),
            volume: mesh.shown_volume(sketch_miss),
            area: mesh.shown_area(sketch_miss),
            centre: mesh.shown_centre(sketch_miss),
            approximate: (!mesh.exact).then(|| mesh.clone()),
        }
    }

    // If the error bound leaves no significant digit, neither a zero
    // volume nor a mass or centre derived from it describes the solid.
    fn has_volume(&self) -> bool {
        self.volume.readable(None).is_some()
    }

    pub(super) fn size_and_volume(&self) -> String {
        let [x, y, z] = self.size.map(|side| measure_text(side, None).unwrap_or_else(|| "—".into()));
        let prefix = if self.exact { "" } else { "about " };
        let volume = match measure_text(self.volume, None) {
            Some(value) if self.exact => format!("volume {value} mm3"),
            Some(value) => format!("about {value} mm3"),
            None => "volume unavailable".into(),
        };
        format!("{prefix}{x} x {y} x {z} mm, {volume}")
    }

    fn has_area(&self) -> bool {
        self.area.readable(None).is_some()
    }

    fn area_and_centre(self, world: &M34) -> String {
        let suffix = if self.exact { "" } else { " (approximate)" };
        let area = match measure_text(self.area, None) {
            Some(value) if self.exact => format!("area {value} mm2"),
            Some(value) => format!("about {value} mm2"),
            None => "area unavailable".into(),
        };
        if !self.has_volume() { return format!("{area}{suffix}"); }
        let coordinates = self.world_centre(world).map(|(centre, span)| measure_text(centre, Some(span)));
        if coordinates.iter().all(Option::is_none) {
            return format!("{area}, centre unavailable{suffix}");
        }
        let [x, y, z] = coordinates.map(|v| v.unwrap_or_else(|| "—".into()));
        format!("{area}, centre ({x}, {y}, {z}){suffix}")
    }

    /// The centre where the part stands in the document, each coordinate with how far it can be
    /// off and the body's span along it. The body's doubt bounds how far its centre can be
    /// from where it is, which a turn does not change; turning and moving it rounds to the
    /// doubles where it is written, at most half a unit in the last place of each product and
    /// sum, and of the turn's own entries (round 4 of `shellwalls1`, N-650: a part placed 1e13
    /// mm out was written to 0.001, where the doubles there are 0.002 apart).
    fn world_centre(&self, world: &M34) -> [(Bounded, f64); 3] {
        let point = apply(world, self.centre.0);
        let reach = self.centre.0.iter().fold(0., |r: f64, c| r.max(c.abs()));
        [0, 1, 2].map(|i| {
            let [x, y, z, _] = world[i];
            let error = self.centre.1 + f64::EPSILON * (point[i].abs() + 4. * reach);
            // Only an approximate body's doubt can exhaust a coordinate.
            // An exact centre keeps its normal display rounding.
            let span = self.approximate.as_ref().map_or(f64::INFINITY, |mesh| mesh.shown_span([x, y, z]));
            (Bounded { value: point[i], error }, span)
        })
    }
}

impl State {
    pub(super) fn combination_density_notice(&self, id: solid_model::ItemId) -> Option<String> {
        let result = self.doc.item(id)?;
        let solid_model::Kind::Combine { inputs, .. } = &result.kind else { return None };
        let (first, rest) = inputs.split_first()?;
        let base = self.doc.item(*first)?;
        if result.density != base.density {
            return Some(format!("{} uses its own density, {} g/cm³", result.name, crate::fields::field_number(result.density)));
        }
        let others: Vec<_> = rest.iter().filter_map(|id| self.doc.item(*id))
            .filter(|i| i.density != base.density)
            .map(|i| format!("{}'s {} g/cm³ is not used", i.name, crate::fields::field_number(i.density))).collect();
        (!others.is_empty()).then(|| format!("{} takes {}'s density, {} g/cm³; {}",
            result.name, base.name, crate::fields::field_number(base.density), others.join("; ")))
    }

    /// The measures of the body the panel shows for `item`: the one its sizes and volume are
    /// read from, so that its mass, area and centre come from the same body. A feature inside
    /// a part is measured by its own evaluation, never by a preview left from when it was made.
    pub(super) fn shown_measures(&self, item: &Item) -> Option<BodyMeasures> {
        let inner = self.doc.parent_of(item.id).is_some() && self.repair_input() != Some(item.id);
        if inner && !self.bodies.get(&item.id).is_some_and(|body| !body.current) {
            return self.nested_measures.get(&item.id).cloned();
        }
        match self.bodies.get(&item.id) {
            Some(body) if body.current => Some(BodyMeasures::from_mesh(&body.mesh, self.doc.sketch_miss(item.id))),
            Some(_) => None,
            None => self.nested_measures.get(&item.id).cloned(),
        }
    }

    pub(super) fn body_mass(&self, item: &Item) -> Option<String> {
        if !item.is_body() || self.rolled_rows().contains(&item.id) || self.failures.contains_key(&item.id) && !self.history.has_body(item.id) { return None; }
        let measures = self.shown_measures(item).filter(BodyMeasures::has_volume)?;
        let (volume, exact) = (measures.volume.value, measures.exact);
        // The mass carries no more digits than the volume it is made from.
        let grams = (volume / 1000.) * item.density;
        if !grams.is_finite() { return Some("Mass is outside the display range".into()); }
        let error = measures.volume.error / 1000. * item.density.abs();
        let (value, error, unit) = if grams > 1000. { (grams / 1000., error / 1000., "kg") } else { (grams, error, "g") };
        let mass = measure_text(Bounded { value, error }, None)?;
        Some(format!("Mass {}{mass} {unit}", if exact { "" } else { "about " }))
    }

    pub(super) fn mass_note(&self, item: &Item) -> Option<String> {
        if self.rolled_rows().contains(&item.id) || self.failures.contains_key(&item.id) && !self.history.has_body(item.id) {
            return None;
        }
        let measures = self.shown_measures(item)?;
        if !measures.has_volume() && (measures.exact || !measures.has_area()) {
            return None;
        }
        Some(measures.area_and_centre(&self.doc.world_matrix(item.id)))
    }
}

#[cfg(test)]
mod tests {
    use crate::*;
    use solid_engine::Engine;

    fn build(state: &mut State, id: ItemId) {
        let mesh = MeshEngine::new().build(&state.doc.solid_of(id).unwrap());
        assert_eq!(state.accept_body(id, mesh), None);
    }

    #[test]
    fn a_translated_box_keeps_the_original_measure_line_and_reports_mass_on_its_own_line() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_position(id, [12.25, 3., -5.125]);
        app.s.set_input_rows(vec![id]);
        app.refresh_panels(&mut cx);
        let measure = app.ui.label(&cx, ids!(measure));
        let mass_note = app.ui.label(&cx, ids!(mass_note));
        let expected = "40 x 20 x 30 mm, volume 24000 mm3";
        assert_eq!(measure.text(), "building");
        build(&mut app.s, id);
        app.refresh_measure(&mut cx);
        assert_eq!(measure.text(), expected);
        assert_eq!(mass_note.text(), "area 5200 mm2, centre (12.25, 3, -5.125)");
        app.s.toggle_section();
        app.refresh_measure(&mut cx);
        assert_eq!(measure.text(), expected);
        assert_eq!(mass_note.text(), "area 5200 mm2, centre (12.25, 3, -5.125)");
    }

    #[test]
    fn rotating_a_built_body_moves_its_reported_centre_and_keeps_its_original_measure_line() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let state = &mut app.s;
        let a = state.doc.add(ShapeKind::Box);
        let b = state.doc.add(ShapeKind::Box);
        for id in [a, b] {
            state.doc.set_position(id, [10., 10., 30.]);
        }
        let root = state.doc.combine(CombineMode::Intersect, &[a, b]).unwrap();
        build(state, root);
        state.doc.set_position(root, [12., -3., 5.]);
        state.doc.set_rotation(root, [0., 0., 90.]);
        state.set_input_rows(vec![root]);
        app.refresh_panels(&mut cx);
        assert_eq!(
            app.ui.label(&cx, ids!(measure)).text(),
            "40 x 20 x 30 mm, volume 24000 mm3"
        );
        assert_eq!(
            app.ui.label(&cx, ids!(mass_note)).text(),
            "area 5200 mm2, centre (2, 7, 35)"
        );
    }

    #[test]
    fn selecting_a_nested_primitive_builds_its_area_and_uses_its_ancestors_current_placement() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let state = &mut app.s;
        let a = state.doc.add(ShapeKind::Box);
        let b = state.doc.add(ShapeKind::Box);
        state.doc.set_position(a, [12., 10., -5.]);
        let root = state.doc.combine(CombineMode::Union, &[a, b]).unwrap();
        assert!(state.nested_job().unwrap().bodies.is_empty());
        state.pick_input_row(Some(a), true, false);
        let job = state
            .nested_job()
            .expect("the selected input needs a mesh for its area");
        assert_eq!(job.bodies.len(), 1);
        assert_eq!(job.bodies[0].0, a);
        assert_eq!(
            state.accept_measure(a, MeshEngine::new().build(&job.bodies[0].1)),
            None
        );
        state.doc.set_position(root, [10., 20., 30.]);
        state.doc.set_rotation(root, [0., 0., 90.]);
        assert!(state.nested_job().is_none());
        app.refresh_panels(&mut cx);
        assert_eq!(
            app.ui.label(&cx, ids!(measure)).text(),
            "40 x 20 x 30 mm, volume 24000 mm3"
        );
        assert_eq!(
            app.ui.label(&cx, ids!(mass_note)).text(),
            "area 5200 mm2, centre (0, 32, 25)"
        );
    }

    #[test]
    fn the_mass_note_is_hidden_until_the_current_body_mesh_is_ready() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Box);
        app.s.set_input_rows(vec![id]);
        app.document_changed(&mut cx);
        let note = app.ui.widget(&cx, ids!(mass_note));
        let measure = app.ui.label(&cx, ids!(measure));
        assert!(!note.visible());

        build(&mut app.s, id);
        app.refresh_measure(&mut cx);
        assert!(note.visible());
        assert_eq!(note.text(), "area 5200 mm2, centre (0, 10, 0)");

        app.s.doc.set_shape(
            id,
            Shape::Box {
                width: 20.,
                height: 20.,
                depth: 30.,
            },
        );
        app.document_changed(&mut cx);
        assert_eq!(measure.text(), "updating...");
        assert!(!note.visible());
        assert!(note.text().is_empty());

        build(&mut app.s, id);
        app.refresh_measure(&mut cx);
        assert_eq!(measure.text(), "20 x 20 x 30 mm, volume 12000 mm3");
        assert!(note.visible());
        assert_eq!(note.text(), "area 3200 mm2, centre (0, 10, 0)");

        let sketch = app.s.doc.add_sketch(Plane::Xy);
        app.s.set_input_rows(vec![sketch]);
        app.refresh_panels(&mut cx);
        assert_eq!(measure.text(), "0 closed outlines, area 0 mm2");
        assert!(!note.visible());

        app.s.set_input_rows(Vec::new());
        app.refresh_panels(&mut cx);
        assert!(!app.ui.widget(&cx, ids!(props)).visible());
        assert!(!note.visible());
    }

    #[test]
    fn the_properties_panel_scrolls_both_measurement_lines_and_the_fields_below_them() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Box);
        app.s.set_input_rows(vec![id]);
        build(&mut app.s, id);
        app.refresh_panels(&mut cx);
        let panel = app.ui.widget(&cx, ids!(property_scroll));
        let measure = app.ui.widget(&cx, ids!(measure));
        let note = app.ui.widget(&cx, ids!(mass_note));
        let last_row = app.ui.widget(&cx, ids!(colour_row));
        assert!(note.visible());
        let size = dvec2(250., 280.);
        let pass = DrawPass::new(&mut cx);
        pass.set_size(&mut cx, size);
        let mut list = DrawList2d::new(&mut cx);
        let mut draw_panel = |cx: &mut Cx| {
            let event = DrawEvent::default();
            let mut draw = CxDraw::new(cx, &event);
            let mut cx2d = Cx2d::new(&mut draw);
            cx2d.begin_pass(&pass, None);
            list.begin_always(&mut cx2d);
            cx2d.begin_root_turtle(size, Layout::flow_down());
            panel.draw_walk_all(&mut cx2d, &mut Scope::empty(), Walk::fixed(size.x, size.y));
            cx2d.end_pass_sized_turtle();
            list.end(&mut cx2d);
            cx2d.end_pass(&pass);
        };
        for _ in 0..2 {
            draw_panel(&mut cx);
        }
        let before = note.area().rect(&cx);
        let volume = measure.area().rect(&cx);
        assert!(before.size.y > 0. && before.pos.y >= volume.pos.y + volume.size.y);
        assert!(last_row.area().rect(&cx).pos.y > size.y);
        let view = panel.as_view();
        let extent = view.scroll_extent().unwrap();
        assert!(extent.max().y > 0. && extent.max().x == 0., "{extent:?}");
        view.set_scroll_pos(&mut cx, extent.max());
        draw_panel(&mut cx);
        let last = last_row.area().rect(&cx);
        assert!(last.pos.y >= 0. && last.pos.y + last.size.y <= size.y);
        let after = note.area().rect(&cx);
        assert_eq!(before.pos.y - after.pos.y, extent.max().y);
    }
}

#[cfg(test)]
#[test]
fn the_size_readout_preserves_fractional_millimetres_on_large_parts_and_every_axis_on_small_ones() {
    use solid_engine::{Engine, MeshEngine, Solid};
    let mut engine = MeshEngine::new();
    let large = engine.build(&Solid::Box { size: [99999.999, 8., 12.] }).unwrap();
    assert!(large.exact);
    let line = BodyMeasures::from_mesh(&large, 0.).size_and_volume();
    assert!(line.starts_with("99999.999 x 8 x 12 mm"), "{line}");
    let tiny = engine.build(&Solid::Sphere { radius: 0.0008 }).unwrap();
    let line = BodyMeasures::from_mesh(&tiny, 0.).size_and_volume();
    assert!(line.starts_with("about 0.002 x 0.002 x 0.002 mm"), "{line}");
}

#[cfg(test)]
#[test]
fn fallback_primitive_properties_label_triangle_estimates() {
    use solid_engine::{Engine, MeshEngine, Solid};
    let body = MeshEngine::new().build(&Solid::Cylinder { radius: 100001., top_radius: 100001., height: 1. }).unwrap();
    assert!(!body.exact);
    let m = BodyMeasures::from_mesh(&body, 0.);
    // pi r^2 h = 31,416,554,857.6 mm3; the facets alone hold 31,376,694,914 (N-088: written to
    // the digits the facets bear out, no longer to the whole mm3).
    let line = m.size_and_volume();
    let written: f64 = line.split("about ").nth(2).unwrap().trim_end_matches(" mm3").parse().unwrap();
    let truth = std::f64::consts::PI * 100001f64.powi(2);
    assert!((written - truth).abs() <= solid_engine::shown_step(m.volume.error), "{line} for {truth}");
    assert!((written - 31376694914.).abs() > 1e7, "{line}");
    assert!(m.area_and_centre(&solid_viewport::math::IDENTITY).contains("about"));
}

#[cfg(test)]
#[test]
fn a_settled_approximate_body_names_the_obstacle_on_its_measure_block() {
    use crate::*;
    use solid_engine::Engine;
    let mut s=State::default();
    let base=s.doc.add(ShapeKind::Box);
    let ball=s.doc.add(ShapeKind::Sphere);
    let root=s.doc.combine(solid_model::CombineMode::Union,&[base,ball]).unwrap();
    let mesh=MeshEngine::new().build(&s.doc.solid_of(root).unwrap()).unwrap();
    assert!(!mesh.exact);
    s.accept_body(root,Ok(mesh.clone()));
    s.root_builds.pending.insert(root);
    assert!(s.measure(s.doc.item(root).unwrap()).contains("checking exact geometry"));
    assert!(!s.measure(s.doc.item(root).unwrap()).contains("approximate:"));
    s.root_builds.finish(root);
    let expected="approximate: a ball inside a combination is built from triangles";
    assert!(s.measure(s.doc.item(root).unwrap()).contains(expected));
    let other=s.doc.add(ShapeKind::Box);
    s.doc.combine(solid_model::CombineMode::Union,&[other,root]).unwrap();
    s.accept_measure(root,Ok(mesh));
    assert!(s.measure(s.doc.item(root).unwrap()).contains(expected));
}

#[cfg(test)]
#[test]
fn the_retry_row_covers_a_missing_preview_and_clears_when_exact_arrives() {
    use crate::*;
    use solid_engine::Engine;
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Box);
    let solid = s.doc.solid_of(id).unwrap();
    s.root_builds.pending.insert(id);
    s.root_builds.retrying.insert(id);
    assert_eq!(s.measure(s.doc.item(id).unwrap()), "checking exact geometry: the exact body is still being built");
    let preview = MeshEngine::mesh_only().build(&solid).unwrap();
    s.accept_body(id, Ok(preview));
    assert!(s.measure(s.doc.item(id).unwrap()).ends_with("(checking exact geometry: the exact body is still being built)"));
    s.accept_body(id, MeshEngine::new().build(&solid));
    s.root_builds.finish(id);
    assert!(!s.measure(s.doc.item(id).unwrap()).contains("checking"));
    assert!(!s.measure(s.doc.item(id).unwrap()).contains("still being built"));
}

#[cfg(test)]
#[test]
fn a_build_status_or_long_mass_readout_cannot_move_the_position_field() {
    use crate::*;
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.set_input_rows(vec![id]);
    app.refresh_panels(&mut cx);
    let panel = app.ui.widget(&cx, ids!(property_scroll));
    let field = app.ui.widget(&cx, ids!(pos_x));
    let size = dvec2(250., 1000.);
    let pass = DrawPass::new(&mut cx);
    pass.set_size(&mut cx, size);
    let mut list = DrawList2d::new(&mut cx);
    let mut position = |cx: &mut Cx| {
        let event = DrawEvent::default();
        let mut draw = CxDraw::new(cx, &event);
        let mut cx2d = Cx2d::new(&mut draw);
        cx2d.begin_pass(&pass, None);
        list.begin_always(&mut cx2d);
        cx2d.begin_root_turtle(size, Layout::flow_down());
        panel.draw_walk_all(&mut cx2d, &mut Scope::empty(), Walk::fixed(size.x, size.y));
        cx2d.end_pass_sized_turtle();
        list.end(&mut cx2d);
        cx2d.end_pass(&pass);
        drop(cx2d);
        drop(draw);
        field.area().rect(cx)
    };
    let building = position(&mut cx);
    assert_eq!(app.ui.label(&cx, ids!(build_state)).text(), "building");
    let recipe = app.s.doc.solid_of(id).unwrap();
    for mesh in [solid_engine::Engine::build(&mut MeshEngine::mesh_only(), &recipe),
                 solid_engine::Engine::build(&mut MeshEngine::new(), &recipe)] {
        app.s.root_builds.pending.insert(id);
        app.s.accept_body(id, mesh);
        app.refresh_measure(&mut cx);
        assert_eq!(position(&mut cx), building);
        app.s.root_builds.finish(id);
        app.refresh_measure(&mut cx);
        assert_eq!(position(&mut cx), building);
    }
    let reason = "An input to the requested feature could not be built. ".repeat(4);
    app.s.failures.insert(id, solid_engine::BuildError::new(reason.clone()));
    app.refresh_measure(&mut cx);
    assert_eq!(position(&mut cx), building);
    assert_eq!(app.ui.label(&cx, ids!(build_state)).text(), reason);
    // Review E, S6: with the sizes and the mass shown, the longest reason a body is
    // approximate is read in full above the position fields.
    app.s.failures.clear();
    app.refresh_measure(&mut cx);
    let longest = "approximate: a loft between a round and a straight-sided section uses triangles";
    app.ui.label(&cx, ids!(build_state)).set_text(&mut cx, longest);
    assert_eq!(position(&mut cx), building);
    let note = app.ui.label(&cx, ids!(build_state)).area().rect(&cx);
    let readouts = app.ui.widget(&cx, ids!(readouts)).area().rect(&cx);
    assert!(note.size.y > 30., "the reason wraps onto several lines: {note:?}");
    assert!(note.pos.y + note.size.y <= readouts.pos.y + readouts.size.y, "{note:?} is cut off by {readouts:?}");
}

#[cfg(test)]
#[test]
fn measured_volume_and_density_give_grams_and_then_kilograms() {
    use crate::*;
    use solid_engine::Engine;
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&s.doc.solid_of(id).unwrap());
    s.accept_body(id, mesh);
    assert_eq!(s.body_mass(s.doc.item(id).unwrap()).as_deref(), Some("Mass 24 g"));
    apply_field(&mut s.doc, id, Field::Density, "7.85");
    assert_eq!(s.body_mass(s.doc.item(id).unwrap()).as_deref(), Some("Mass 188.4 g"));
    s.doc.set_density(id, 50.);
    assert_eq!(s.body_mass(s.doc.item(id).unwrap()).as_deref(), Some("Mass 1.2 kg"));
}

#[cfg(test)]
#[test]
fn an_approximation_with_parentheses_keeps_the_numbers_and_its_full_reason() {
    use crate::*;
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let a = app.s.doc.add(ShapeKind::Box);
    let b = app.s.doc.add(ShapeKind::Box);
    app.s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
    let mesh = MeshEngine::mesh_only().build(&app.s.doc.solid_of(a).unwrap()).unwrap();
    let mut measures = BodyMeasures::from_mesh(&mesh, 0.);
    let numbers = measures.size_and_volume();
    let explanation = "a detail could not be checked (approximate: the source body)";
    measures.reason = Some(explanation.into());
    app.s.nested_measures.insert(a, measures);
    app.s.props_item = Some(a);
    app.refresh_measure(&mut cx);
    assert_eq!(app.ui.widget(&cx, ids!(measure)).text(), numbers);
    assert_eq!(app.ui.label(&cx, ids!(build_state)).text(), format!("approximate: {explanation}"));
}

#[cfg(test)]
#[test]
fn a_combination_shows_which_density_its_mass_uses_in_both_orders() {
    use crate::*;
    use solid_engine::Engine;
    for (reverse, grams) in [(false,2.),(true,16.)] {
        let (mut cx,mut app) = crate::tests::widget_tree_without_a_window();
        let light = app.s.doc.add(ShapeKind::Box);
        let heavy = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_density(heavy,8.);
        for (i,id) in [light,heavy].into_iter().enumerate() {
            app.s.doc.set_shape(id,Shape::Box { width:10., height:10., depth:10. });
            app.s.doc.set_position(id,[i as f64 * 20.,0.,0.]);
        }
        let [base,other] = if reverse { [heavy,light] } else { [light,heavy] };
        app.s.set_input_rows(vec![base,other]);
        app.command(&mut cx,Command::Combine(CombineMode::Union));
        let id = app.s.inputs().rows()[0];
        let (a,b) = (app.s.doc.item(base).unwrap(),app.s.doc.item(other).unwrap());
        let expected = format!("Union 1 takes {}'s density, {} g/cm³; {}'s {} g/cm³ is not used",a.name,a.density,b.name,b.density);
        assert!(app.ui.label(&cx,ids!(status)).text().contains(&expected));
        let base_name = a.name.clone();
        let mesh = MeshEngine::new().build(&app.s.doc.solid_of(id).unwrap());
        app.s.accept_body(id,mesh);
        app.refresh_panels(&mut cx);
        assert!(app.s.combination_notice(id).unwrap().contains(&expected));
        assert_eq!(app.ui.label(&cx,ids!(body_mass)).text(),format!("Mass {grams} g"));
        assert_eq!(app.ui.text_input(&cx,ids!(density)).text(),crate::fields::field_number(grams/2.));
        assert!(app.ui.label(&cx,ids!(density_source)).text().contains(&base_name));
        apply_field(&mut app.s.doc,id,Field::Density,"3");
        app.refresh_panels(&mut cx);
        assert_eq!(app.ui.label(&cx,ids!(body_mass)).text(),"Mass 6 g");
        assert!(app.s.doc.undo());
        assert_eq!(app.s.doc.item(id).unwrap().density,grams/2.);
        apply_field(&mut app.s.doc,id,Field::Density,"3.12345678");
        assert!(app.s.combination_density_notice(id).unwrap().starts_with(
            &format!("Union 1 takes {base_name}'s density, 3.123457 g/cm³")));
    }
}

#[cfg(test)]
#[test]
fn cut_and_intersect_report_mixed_density_and_equal_inputs_keep_the_usual_status() {
    use crate::*;
    for mode in [CombineMode::Cut, CombineMode::Intersect] {
        for mixed in [false,true] {
            let mut s = State::default();
            let a = s.doc.add(ShapeKind::Box);
            let b = s.doc.add(ShapeKind::Box);
            let c = s.doc.add(ShapeKind::Cylinder);
            s.doc.set_density(a,3.);
            s.doc.set_density(b,if mixed { 8. } else { 3. });
            s.doc.set_density(c,if mixed { 2. } else { 3. });
            s.set_input_rows(vec![a,b,c]);
            let text = s.combine_selected(mode);
            assert_eq!(text.contains("takes Box 1's density, 3 g/cm³"),mixed,"{text}");
            assert_eq!(text.contains("Box 2's 8 g/cm³ is not used"),mixed);
            assert_eq!(text.contains("Cylinder 1's 2 g/cm³ is not used"),mixed);
            let reopened = solid_model::Document::from_json(&s.doc.to_json()).unwrap();
            assert_eq!(reopened.item(s.inputs().rows()[0]).unwrap().density,3.);
        }
    }
}

#[cfg(test)]
#[test]
fn a_feature_inside_a_part_takes_its_mass_area_and_centre_from_the_body_its_volume_is_read_from() {
    // The README's reader: Linear Pattern 1, inserted below Union 1, read "volume 57031.035 mm3"
    // beside "Mass about 447.712 g": the mass and the area came from the pattern's preview,
    // left in the root bodies when it was made, and the volume from its own evaluation.
    use crate::*;
    use solid_engine::Engine;
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let pin = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_shape(pin, Shape::Cylinder { radius: 5., height: 40. });
    let cut = s.doc.combine(CombineMode::Cut, &[plate, pin]).unwrap();
    let cap = s.doc.add(ShapeKind::Box);
    s.doc.set_position(cap, [0., 25., 0.]);
    let root = s.doc.combine(CombineMode::Union, &[cut, cap]).unwrap();
    assert_eq!(s.doc.parent_of(cut), Some(root));
    s.doc.set_density(cut, 7.85);
    let solid = s.doc.solid_of(cut).unwrap();
    let exact = MeshEngine::new().build(&solid).unwrap();
    let preview = MeshEngine::mesh_only().build(&solid).unwrap();
    assert!(exact.exact && !preview.exact);
    s.cache_measure(cut, &exact);
    s.bodies.insert(cut, BuiltBody { current: true, view: Arc::new(view_mesh(&preview)), mesh: preview });
    let item = s.doc.item(cut).unwrap().clone();
    let measure = s.measure(&item);
    assert!(measure.contains(", volume ") && !measure.contains("about"), "{measure}");
    for line in [s.body_mass(&item).unwrap(), s.mass_note(&item).unwrap()] {
        assert!(!line.contains("about") && !line.contains("approximate"), "{line} beside {measure}");
    }
    let grams = exact.volume / 1000. * 7.85;
    assert_eq!(s.body_mass(&item).unwrap(), format!("Mass {} g", show_number(solid_engine::rounded_within(grams, exact.volume_error().unwrap() / 1000. * 7.85))));
}

#[cfg(test)]
#[test]
fn every_number_of_a_body_of_triangles_says_about_and_all_come_from_one_body() {
    /// The four measures the window writes for a body built from triangles (review I, finding 6;
    /// N-088): each says "about", and volume, mass, area and centre all come from the one body,
    /// written to the digits its facets bear out.
    fn the_four_measures_of_triangles(s: &crate::State, id: solid_model::ItemId, mesh: &Mesh, density: f64) {
        let item = s.doc.item(id).unwrap().clone();
        let measure = s.measure(&item);
        let volume = mesh.shown_volume(0.);
        assert!(measure.contains(&format!("about {} mm3", show_number(volume.shown()))), "{measure}");
        let mass = s.body_mass(&item).unwrap();
        let grams = volume.value / 1000. * density;
        assert_eq!(mass, format!("Mass about {} g", show_number(solid_engine::rounded_within(grams, volume.error / 1000. * density))), "beside {measure}");
        // The mass and the volume written agree to the steps they are written to.
        let written: f64 = mass.split(' ').nth(2).unwrap().parse().unwrap();
        let step = solid_engine::shown_step(volume.error / 1000. * density) / density * 1000.;
        assert!((written / density * 1000. - volume.value).abs() <= step, "{mass} beside {measure}");
        let note = s.mass_note(&item).unwrap();
        let area = mesh.shown_area(0.);
        assert!(note.starts_with(&format!("about {} mm2, centre (", show_number(area.shown()))), "{note}");
        assert!(note.ends_with("(approximate)"), "{note}");
    }

    use crate::*;
    use solid_engine::Engine;
    use std::f64::consts::PI;
    // A combination with a ball, built from triangles.
    let mut s = State::default();
    let base = s.doc.add(ShapeKind::Box);
    let ball = s.doc.add(ShapeKind::Sphere);
    s.doc.set_position(ball, [3.3, 7.1, 1.7]);
    let root = s.doc.combine(CombineMode::Union, &[base, ball]).unwrap();
    s.doc.set_density(root, 7.85);
    let mesh = MeshEngine::new().build(&s.doc.solid_of(root).unwrap()).unwrap();
    assert!(!mesh.exact);
    s.accept_body(root, Ok(mesh.clone()));
    assert!(s.measure(s.doc.item(root).unwrap()).contains("(approximate: a ball inside a combination is built from triangles)"));
    the_four_measures_of_triangles(&s, root, &mesh, 7.85);

    // Review I: a cylinder of radius 22.5 by 40 at 1 g/cm3 built from triangles only read
    // "volume 63617 mm3" (its sizes' volume, with no "about") beside "Mass about 63.537 g"
    // (its facets'). A primitive is no exception: one body, and it says "about".
    let mut s = State::default();
    let cylinder = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_shape(cylinder, Shape::Cylinder { radius: 22.5, height: 40. });
    s.doc.set_density(cylinder, 1.);
    let mesh = MeshEngine::mesh_only().build(&s.doc.solid_of(cylinder).unwrap()).unwrap();
    assert!(!mesh.exact);
    s.accept_body(cylinder, Ok(mesh.clone()));
    the_four_measures_of_triangles(&s, cylinder, &mesh, 1.);
    let truth = PI * 22.5 * 22.5 * 40.;
    let volume = mesh.shown_volume(0.);
    assert!((volume.value - truth).abs() <= volume.error, "{volume:?} vs pi r^2 h = {truth}");
    assert!((mesh.volume - truth).abs() > 50., "the facets alone are about 80 mm3 short");

    // A body inside a part, built from triangles: the same four from its own measures.
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let pin = s.doc.add(ShapeKind::Cylinder);
    let cut = s.doc.combine(CombineMode::Cut, &[plate, pin]).unwrap();
    let cap = s.doc.add(ShapeKind::Box);
    s.doc.set_position(cap, [0., 25., 0.]);
    let root = s.doc.combine(CombineMode::Union, &[cut, cap]).unwrap();
    s.doc.set_density(root, 2.7);
    s.doc.set_density(cut, 2.7);
    let nested = MeshEngine::mesh_only().build(&s.doc.solid_of(cut).unwrap()).unwrap();
    assert!(!nested.exact);
    s.accept_body(root, MeshEngine::mesh_only().build(&s.doc.solid_of(root).unwrap()));
    s.cache_measure(cut, &nested);
    the_four_measures_of_triangles(&s, cut, &nested, 2.7);
}

#[cfg(test)]
#[test]
fn a_parts_density_stays_in_the_panel_and_the_status_answers_the_last_thing_done() {
    // The README's reader: once a density was set on a part, "Union 2 takes Fillet 1's density,
    // 7.85 g/cm³; Extrude 4's 1 g/cm³ is not used" and its like came before or in place of every
    // status, and "Created Linear Pattern 1" and "Depth 25 mm" were never shown.
    use crate::*;
    use solid_engine::Engine;
    let mut s = State::default();
    let plate = s.doc.add(ShapeKind::Box);
    let pin = s.doc.add(ShapeKind::Cylinder);
    let cut = s.doc.combine(CombineMode::Cut, &[plate, pin]).unwrap();
    let cap = s.doc.add(ShapeKind::Box);
    s.doc.set_position(cap, [0., 25., 0.]);
    let root = s.doc.combine(CombineMode::Union, &[cut, cap]).unwrap();
    apply_field(&mut s.doc, root, Field::Density, "7.85");
    let mesh = MeshEngine::new().build(&s.doc.solid_of(root).unwrap());
    s.accept_body(root, mesh);
    s.cache_measure(cut, &MeshEngine::new().build(&s.doc.solid_of(cut).unwrap()).unwrap());
    let union = s.doc.item(root).unwrap().name.clone();
    // The panel keeps it.
    assert!(s.combination_notice(root).is_some_and(|n| n.contains("7.85 g/cm³")), "{:?}", s.combination_notice(root));
    // The status does not: not after a build, nor on selecting the row.
    assert_eq!(s.change_notice(root), None);
    s.set_input_rows(vec![root]);
    assert_eq!(s.selection_status(), format!("Selected {union}"));
    // What a build found about the geometry is still the answer to the edit.
    s.doc.set_position(pin, [0., 0., 200.]);
    s.accept_body(root, MeshEngine::new().build(&s.doc.solid_of(root).unwrap()));
    s.cache_measure(cut, &MeshEngine::new().build(&s.doc.solid_of(cut).unwrap()).unwrap());
    assert_eq!(s.change_notice(cut).as_deref(), Some("The cut removes no material"));
    // Joining two bodies of different densities says first what it made.
    let a = s.doc.add(ShapeKind::Box);
    let b = s.doc.add(ShapeKind::Box);
    s.doc.set_density(b, 2.);
    s.doc.set_position(b, [10., 0., 0.]);
    s.set_input_rows(vec![a, b]);
    let made = s.combine_selected(CombineMode::Union);
    assert!(made.starts_with("Union 2 of 2 bodies. Union 2 takes Box 3's density"), "{made}");
}

/// Review I, third pass, the fifth test to keep (N-088): the numeral the window writes for a
/// body's volume, against its closed form, for bores crossing square at three scales, thin flat
/// stock, and the by-hand session's plain bore. Every digit written is true to the step it is
/// written to, and none is written more than two places coarser than the body's error.
#[cfg(test)]
#[test]
fn the_volume_the_window_writes_is_true_to_its_last_digit() {
    use solid_engine::{shown_step, BoolMode, Engine, MeshEngine, Outline, Plane, Profile, Solid};
    use std::f64::consts::PI;
    let crossing = |lx: f64, ly: f64, lz: f64, r: f64| {
        let along = |rotation, length: f64| Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r, top_radius: r, height: 2. * length }), position: [0.; 3], rotation };
        (Solid::Boolean { mode: BoolMode::Difference, a: Box::new(Solid::Box { size: [lx, ly, lz] }), tools: vec![along([0., 0., 90.], lx), along([0.; 3], ly)] },
            lx * ly * lz - PI * r * r * (lx + ly) + 16. * r.powi(3) / 3.)
    };
    let bore = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(Solid::Box { size: [50., 36., 30.] }), tools: vec![Solid::Placed {
        solid: Box::new(Solid::Extrude { profile: Profile { outlines: vec![Outline::Circle { center: [0., -4.], radius: 10. }] }, plane: Plane::Xy, height: -40., both: false }),
        position: [0., 0., 20.], rotation: [0.; 3] }] };
    let mut cases = vec![
        ("the reviewer's block with bores of 32 (it wrote 1364825.883)", crossing(160., 80., 120., 16.)),
        ("40 x 20 x 30 with bores of 18 (it wrote 12619.859)", crossing(40., 20., 30., 9.)),
        ("the same a quarter the size", crossing(10., 5., 7.5, 2.25)),
        ("four times the size", crossing(640., 320., 480., 64.)),
        ("the by-hand clamp's plain bore (it wrote 44575.223)", (bore, 54000. - 3000. * PI)),
    ];
    for size in [[34567.8987, 0.3211, 30432.1689], [8765.4321, 0.3211, 7532.1854], [39.1234, 12.0023, 2.4321]] {
        cases.push(("a plate (34567.8987 by 30432.1689 by 0.3211 wrote 337789540)", (Solid::Box { size }, size[0] * size[1] * size[2])));
    }
    for (what, (solid, truth)) in cases {
        let mesh = MeshEngine::new().build(&solid).unwrap();
        assert!(mesh.exact, "{what}");
        let line = BodyMeasures::from_mesh(&mesh, 0.).size_and_volume();
        let written: f64 = line.split("volume ").nth(1).unwrap().trim_end_matches(" mm3").parse().unwrap();
        let error = mesh.volume_error().unwrap();
        let off = (mesh.volume - truth).abs();
        eprintln!("{what}: writes {written} for {truth:.6} ({line})");
        assert!((written - truth).abs() <= shown_step(error), "{what}: writes {written} for {truth}");
        assert!(shown_step(error) <= (100. * shown_step(off)).max(1e-3), "{what}: writes to {} where it is off by {off:.1e}", shown_step(error));
    }
}

/// The cases of the engine's table of bodies built from triangles (review L; `crates/engine/
/// tests/common/facet_cases.rs`), shared so that the window's numeral is held to the same list.
#[cfg(test)]
#[path = "../../crates/engine/tests/common/facet_cases.rs"]
mod facet_cases;

/// Review L, digits4: the numeral the window writes for a body built from triangles, against
/// its closed form, for every body of the engine's tables (solid and hollow) at a tenth, one and
/// ten times its size.
/// Every digit written is true to the step it is written to, the line says "about", and none is
/// written more than two places coarser than the body bears (its value's miss, or its
/// triangles' alone where that is less), but for the cells the tables name as known to be
/// coarser (`KNOWN_COARSE`) and the kept faults of the platform's mesh (`KEPT_FAULTS`, each held to
/// its current step or to the explicit absence of a figure).
#[cfg(test)]
#[test]
fn the_volume_the_window_writes_for_a_body_of_triangles_is_true_to_its_last_digit() {
    use solid_engine::{shown_step, Engine, MeshEngine};
    let mut failed = Vec::new();
    let mut cells = 0;
    for (what, solid, truth) in facet_cases::every().into_iter().chain(facet_cases::hollow()) {
        let Ok(mesh) = MeshEngine::mesh_only().build(&solid) else { failed.push(format!("{what}: not built")); continue };
        cells += 1;
        assert!(!mesh.exact, "{what}");
        let line = BodyMeasures::from_mesh(&mesh, 0.).size_and_volume();
        let fault = facet_cases::kept_fault(&what);
        if let Some(facet_cases::KeptFault::Unavailable) = fault {
            assert!(line.ends_with(", volume unavailable"), "{what}: {line}, check KEPT_FAULTS");
            eprintln!("{what}: {line}");
            continue;
        }
        let written: f64 = line.split("about ").nth(2).unwrap_or_else(|| panic!("{what}: {line}"))
            .trim_end_matches(" mm3").parse().unwrap();
        let volume = mesh.shown_volume(0.);
        let step = shown_step(volume.error);
        let bears = (volume.value - truth).abs().min((mesh.volume - truth).abs()).max(1e-9);
        eprintln!("{what}: writes {written} for {truth:.4} ({line})");
        if !((written - truth).abs() <= step) { failed.push(format!("{what}: writes {written} for {truth}")); }
        if let Some(facet_cases::KeptFault::Step(kept)) = fault {
            // Held as it is: written to the step it is written to now, and still coarser than the
            // rule allows. A finer step, or a cell the rule passes, fails: the mesh is good again.
            if step != kept || step <= 100. * shown_step(bears) { failed.push(format!("{what}: a kept fault writes to {step} where it bears {bears:.1e}, not to {kept} beyond the rule; take it off KEPT_FAULTS")); }
        } else if step > 100. * shown_step(bears) && !facet_cases::KNOWN_COARSE.contains(&what.as_str()) { failed.push(format!("{what}: writes to {step} where it bears {bears:.1e}")); }
    }
    assert!(cells > 150 && failed.is_empty(), "{cells} cells:\n{}", failed.join("\n"));
}

#[cfg(test)]
#[test]
fn no_volume_or_mass_when_the_precision_leaves_no_significant_digit() {
    use crate::*;
    use solid_engine::Engine;
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Box);
    s.doc.set_shape(id, solid_model::Shape::Box { width: 45., height: 12., depth: 3. });
    let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(id).unwrap()).unwrap();
    // N-323: a 1 mm uncertainty on 1422 mm2 of faces made 1620 read as 0.
    let m = BodyMeasures::from_mesh(&mesh, 1.);
    assert_eq!(m.size_and_volume(), "45 x 12 x 3 mm, volume unavailable");
    let second = s.doc.add(ShapeKind::Box);
    s.doc.combine(solid_model::CombineMode::Union, &[id, second]).unwrap();
    s.nested_measures.insert(id, m);
    let item = s.doc.item(id).unwrap();
    assert_eq!(s.measure(item), "45 x 12 x 3 mm, volume unavailable");
    assert_eq!(s.body_mass(item), None);
    assert_eq!(s.mass_note(item), None);
}

#[cfg(test)]
mod about;
#[cfg(test)]
mod settle;
#[cfg(test)]
mod wrap;
