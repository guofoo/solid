//! Prepare a large sketch's passive drawing and constraint inspection on workers.
use super::*;
use solid_engine::SketchGeometry;
use solid_model::Sketch;
use solid_viewport::{
    math::{IDENTITY, M34},
    SceneSketch, SketchLook,
};
use std::collections::HashMap;
use std::sync::mpsc::TryRecvError;

#[cfg(test)]
thread_local! {
    pub(super) static INSPECTION_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static DRAW_OUTLINES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(super) fn ui_work() -> (usize, usize) {
    (INSPECTION_ROWS.get(), DRAW_OUTLINES.get())
}

pub(super) fn large(sketch: &Sketch) -> bool {
    sketch
        .points
        .len()
        .max(sketch.curves.len())
        .max(sketch.constraints.len())
        >= 256
}

#[derive(Default)]
pub(super) struct Presentation {
    drawing: HashMap<ItemId, Drawing>,
    inspecting: HashMap<(u64, ItemId), Option<solid_worker::Reply<()>>>,
}

struct Drawing {
    revision: u64,
    pose: Option<Arc<SketchGeometry>>,
    shown: Vec<SceneSketch>,
    ready: Option<solid_worker::Reply<Vec<SceneSketch>>>,
}

impl Presentation {
    pub fn retain(&mut self, doc: &Document) {
        self.drawing
            .retain(|id, _| features::sketch(doc, *id).is_some_and(large));
        self.inspecting
            .retain(|(revision, _), _| *revision == doc.revision());
    }

    pub fn idle(
        &mut self,
        state: &State,
        id: ItemId,
        sketch: &Sketch,
        matrix: M34,
    ) -> Vec<SceneSketch> {
        let revision = state.doc.revision();
        let pose = state.display_pose(id);
        let drawing = self.drawing.entry(id).or_insert_with(|| Drawing {
            revision: revision.wrapping_sub(1),
            pose: None,
            shown: Vec::new(),
            ready: None,
        });
        let same_pose = match (&drawing.pose, &pose) {
            (None, None) => true,
            (Some(old), Some(new)) => Arc::ptr_eq(old, new),
            _ => false,
        };
        if drawing.revision != revision || !same_pose {
            drawing.revision = revision;
            drawing.pose = pose.clone();
            let sketch = sketch.clone();
            drawing.ready = solid_worker::spawn_reply(
                std::thread::Builder::new().name("solid-sketch-drawing".into()),
                move || {
                    let profile = if let Some(g) = &pose {
                        let Some(outlines) = sketch
                            .outlines
                            .iter()
                            .map(|r| g.outline(&r.1).ok())
                            .collect()
                        else {
                            return Vec::new();
                        };
                        solid_engine::Profile { outlines }
                    } else {
                        sketch.profile()
                    };
                    let shape = sketch_ui::scene_sketch(
                        id,
                        sketch.plane,
                        IDENTITY,
                        &profile,
                        SketchLook::Idle,
                    );
                    let loose = sketch_ui::loose_geometry(id, &sketch, IDENTITY, || {
                        pose.map_or_else(|| sketch.geometry(), |g| (*g).clone())
                    });
                    shape.into_iter().chain(loose).collect()
                },
                SignalToUI::set_ui_signal,
            )
            .ok();
        }
        drawing
            .shown
            .iter()
            .cloned()
            .map(|mut piece| {
                piece.matrix = matrix;
                piece
            })
            .collect()
    }

    pub fn inspect(&mut self, doc: &Document, id: ItemId) -> bool {
        self.retain(doc);
        self.inspecting
            .entry((doc.revision(), id))
            .or_insert_with(|| {
                let snapshot = doc.file_snapshot();
                solid_worker::spawn_reply(
                    std::thread::Builder::new().name("solid-sketch-inspection".into()),
                    move || {
                        snapshot.into_document().sketch_state(id);
                    },
                    SignalToUI::set_ui_signal,
                )
                .ok()
            })
            .is_some()
    }
}

impl App {
    pub(super) fn take_sketch_presentation(&mut self, cx: &mut Cx) {
        self.sketch_presentation.retain(&self.s.doc);
        let mut redraw = false;
        for (id, drawing) in &mut self.sketch_presentation.drawing {
            let Some(ready) = &drawing.ready else {
                continue;
            };
            match ready.try_recv() {
                Err(TryRecvError::Empty) => continue,
                Ok(Ok(pieces)) if drawing.revision == self.s.doc.revision() => {
                    drawing.shown = pieces;
                    redraw |= self.s.sketch_look(*id).is_some();
                }
                _ => {}
            }
            drawing.ready = None;
        }
        let mut panel = None;
        self.sketch_presentation
            .inspecting
            .retain(|&(_, id), slot| {
                let Some(ready) = slot else { return true };
                match ready.try_recv() {
                    Err(TryRecvError::Empty) => true,
                    Ok(Ok(())) => {
                        if self.s.editor.is_none() && self.s.properties_row() == Some((id, false)) { panel = Some(id); }
                        false
                    }
                    _ => {
                        if self.s.editor.is_none() && self.s.properties_row() == Some((id, false)) { panel = Some(id); }
                        *slot = None;
                        true
                    }
                }
            });
        if redraw {
            self.refresh_sketches(cx);
        }
        if let Some(id) = panel {
            let text = if self.s.doc.cached_sketch_state(id).is_some() {
                self.s.sketch_panel(id).state
            } else {
                "Sketch constraints could not be inspected".into()
            };
            self.ui.label(cx, ids!(sketch_state)).set_text(cx, &text);
            self.ui.widget(cx, ids!(sketch_state)).set_visible(cx, !text.is_empty());
        }
    }
}
