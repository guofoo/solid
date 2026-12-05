//! A command needs both the stock a Hole row actually cut and the drills it can repeat.
use super::*;

impl ReferencePick {
    pub(super) fn build(&self, seed: Solid, displayed_recipe: Option<&Solid>, item: &Item, whole: bool, tag: solid_engine::NodeTag,
        start: Option<PatternStart>, engine: &mut dyn Engine, stop: &dyn Fn() -> bool,
    ) -> Result<CheckedReference, BuildError> {
        let reference = self.tool.reference_kind().resolve(&self.displayed, displayed_recipe.unwrap_or(&seed), self.hit.mesh_hit(), whole, stop)?;
        let creation = match reference {
            RepeatReference::AcrossFace(name) => Creation::OnFace(name),
            RepeatReference::AboutAxis(name) => Creation::AboutPick { name, angle: SWEEP, count: CIRCULAR_COUNT },
            RepeatReference::AlongEdge { edge, spacing } => Creation::LinearEdge { edge, spacing, count: LINEAR_COUNT },
        }.with_start(start);
        let recipe = creation.preview(seed, item, whole, tag);
        let built = engine.build_cancellable(&recipe, stop);
        Ok(CheckedReference { creation, built })
    }
}

pub(super) fn submit(worker: &super::super::TaskWorker<ModifierReply>, request: u64,
    doc: Document, item: Item, stage: &Stage, start: Option<PatternStart>) {
    let body = item.id;
    enum Use { Bounds, Reference(ReferencePick), Plane(ItemId) }
    let usage = match stage {
        Stage::Source(..) => Use::Bounds,
        Stage::Reference(reference) => Use::Reference(reference.clone()),
        Stage::Feature(Creation::OnPlane(id), _) => Use::Plane(*id),
        Stage::Feature(..) => unreachable!("a Hole repeater requires a source or a reference"),
    };
    worker.submit_task(move |engine, stop| {
        let build = || {
            let mut history = doc.build_history(body, engine, stop).ok_or_else(BuildError::cancelled)?;
            let row = history.rows.remove(&body).expect("the history includes its root");
            if let Some(error) = row.failure {
                if !error.hole_failure.as_deref().is_some_and(|(count, _)| count.owner == body && count.cut > 0) {
                    return Err(error);
                }
            }
            let mesh = row.mesh.ok_or_else(|| BuildError::about_feature(&item.name, "has no surviving body"))?;
            if let Some(&count) = mesh.hole_counts.iter().find(|count| count.owner == body && count.cut == 0) {
                let mut error = BuildError::about_feature(&item.name, "cuts no hole");
                error.hole_failure = Some(Box::new((count, mesh.left_out.clone())));
                return Err(error);
            }
            // Keep the recovered stock for the bounds, but move every nominal drill (including
            // the ones left out here) when building the command's own copies.
            let stock = doc.history_recipe(body, true, &history.omitted)
                .ok_or_else(|| BuildError::about_feature(&item.name, "has no solid"))?;
            history.omitted.remove(&body);
            if let Use::Plane(plane) = usage {
                let recipe = doc.mirror_plane_in_history(body, plane, &history.omitted)
                    .ok_or_else(|| BuildError::new("This plane could not be resolved"))?;
                let feature = CheckedReference { creation: Creation::OnPlane(plane), built: engine.build_cancellable(&recipe, stop) };
                return Ok(PatternResult::RowFeature(feature, mesh));
            }
            let nominal = doc.history_recipe(body, true, &history.omitted)
                .ok_or_else(|| BuildError::about_feature(&item.name, "has no drill to repeat"))?;
            Ok(if let Use::Reference(reference) = usage {
                let tag = doc.new_feature_tag(reference.tool.label());
                let feature = reference.build(nominal, Some(&stock), &item, false, tag, start, engine, stop)?;
                PatternResult::RowFeature(feature, mesh)
            } else {
                let mesh = if item.position == [0.; 3] && item.rotation == [0.; 3] { mesh } else {
                    engine.build_cancellable(&Solid::Placed {
                        solid: Box::new(stock), position: item.position, rotation: item.rotation,
                    }, stop)?
                };
                PatternResult::MeasuredSource { mesh, nominal }
            })
        };
        ModifierReply::Pattern(PatternReply { request, body, result: build().unwrap_or_else(PatternResult::Unavailable) })
    });
}
