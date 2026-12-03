//! Keep the current sketch visible until a large dimension edit has solved.
use super::*;
use crate::fields::apply_field;
use solid_engine::SketchFillCache;
use solid_model::SketchEditResult;
use solid_viewport::math::M34;
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::TryRecvError;

type AngleCorners = HashMap<(u32, u32), [bool; 2]>;
type Answer = ((String, Option<PreparedDisplay>), Option<SketchEditResult>);

struct DisplayInput {
    matrix: M34,
    picks: Vec<dimensions::Pick>,
    show_marks: bool,
    fill: SketchFillCache,
}

pub(super) struct PreparedDisplay {
    pub id: ItemId,
    pub corners: AngleCorners,
    pub fill: SketchFillCache,
    pub display: dimensions::display::Display,
    pub readout: Option<String>,
}

impl DisplayInput {
    fn prepare(mut self, doc: &Document, id: ItemId) -> Option<PreparedDisplay> {
        let sketch = features::sketch(doc, id)?;
        let geometry = doc.sketch_geometry(id)?;
        let corners = geometry.angle_guide_reversals();
        let profile = doc.profile_of(id)?;
        let committed = (!solid_engine::sketch_trace::reference()).then_some(&profile);
        let display = dimensions::display::compose_with_corners(
            id,
            sketch,
            &geometry,
            doc.sketch_state(id)?,
            &self.picks,
            self.matrix,
            self.show_marks,
            &corners,
            committed,
            committed.map(|_| &mut self.fill),
        );
        let readout = committed.map(|profile| combine::sketch_area_note(profile, display.area));
        Some(PreparedDisplay {
            id,
            corners,
            fill: self.fill,
            display,
            readout,
        })
    }
}

pub(super) enum After {
    Command(Command),
    Close(Discard),
    Save(PathBuf, WriteMode, SaveRequest),
}

pub(super) struct Pending {
    revision: u64,
    ready: solid_worker::Reply<Answer>,
    after: VecDeque<After>,
}

// Keep ordinary dimension edits synchronous. The nonlinear solve grows
// substantially on large sketches, including ones with independent outlines.
const LARGE_SKETCH: usize = 64;

#[cfg(test)]
thread_local! {
    pub(super) static EDITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static DRAWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl App {
    pub(super) fn start_dimension_edit(
        &mut self,
        cx: &mut Cx,
        owner: ItemId,
        field: Field,
        shown: &str,
        exit: &FieldExit,
    ) -> bool {
        let use_pose = matches!(field, Field::Dimension(_));
        let (id, field) = match field {
            Field::Driving(id, driver) => (id, driver.field()),
            field => (owner, field),
        };
        let Field::Dimension(_) = field else {
            return false;
        };
        let (FieldExit::Blur(text) | FieldExit::Return(text)) = exit else {
            return false;
        };
        if text == shown
            || !features::sketch(&self.s.doc, id).is_some_and(|sketch| {
                sketch.curves.len().max(sketch.constraints.len()) >= LARGE_SKETCH
            })
        {
            return false;
        }
        if self.dimension_edit.is_some() {
            return true;
        }
        let doc = self.s.doc.file_snapshot();
        let text = text.clone();
        let pose = use_pose.then(|| self.s.display_pose(id)).flatten();
        let revision = self.s.doc.revision();
        let display = self
            .s
            .editor
            .as_ref()
            .filter(|editor| editor.id == id)
            .map(|editor| DisplayInput {
                matrix: self.s.sketch_matrix(id),
                picks: editor.picked.clone(),
                show_marks: self.s.show_marks,
                fill: std::mem::take(&mut self.sketch_fill),
            });
        let ready = solid_worker::spawn_reply(
            std::thread::Builder::new().name("solid-dimension".into()),
            move || {
                #[cfg(test)]
                assert_eq!(std::thread::current().name(), Some("solid-dimension"));
                doc.edit_sketch(id, |doc| {
                    let revision = doc.revision();
                    let message = if let Some(pose) = pose {
                        doc.edit_on_part(id, Some(&pose), |doc| {
                            Ok(apply_field(doc, id, field, &text))
                        })
                        .unwrap_or_else(|error| error)
                    } else {
                        apply_field(doc, id, field, &text)
                    };
                    let prepared = display
                        .filter(|_| revision != doc.revision())
                        .and_then(|input| input.prepare(doc, id));
                    (message, prepared)
                })
            },
            SignalToUI::set_ui_signal,
        );
        match ready {
            Ok(ready) => {
                self.dimension_edit = Some(Pending {
                    revision,
                    ready,
                    after: VecDeque::new(),
                });
                self.status(cx, "Solving sketch");
            }
            Err(error) => {
                self.status(cx, &format!("Could not start the sketch worker: {error}"));
                self.refresh_selection_panels(cx);
            }
        }
        true
    }

    pub(super) fn wait_for_dimension(&mut self, after: After) -> bool {
        let Some(pending) = &mut self.dimension_edit else {
            return false;
        };
        pending.after.push_back(after);
        true
    }

    pub(super) fn finish_dimension_edit(&mut self, cx: &mut Cx) {
        let Some(pending) = &self.dimension_edit else {
            return;
        };
        let answer = match pending.ready.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(solid_worker::Exit::Stopped),
        };
        let pending = self.dimension_edit.take().unwrap();
        if self.s.doc.revision() != pending.revision {
            self.status(cx, "The sketch changed. Enter the dimension again");
            return;
        }
        let changed = match answer {
            Ok(((message, prepared), edit)) => {
                self.status(cx, &message);
                let changed = edit.is_some_and(|edit| self.s.doc.commit_sketch_edit(edit));
                if changed {
                    self.prepared_dimension_display = prepared;
                    self.document_changed(cx);
                } else {
                    self.refresh_selection_panels(cx);
                }
                changed
            }
            Err(exit) => {
                self.status(
                    cx,
                    &format!("The sketch {exit} before solving the dimension"),
                );
                self.refresh_selection_panels(cx);
                return;
            }
        };
        let mut after = pending.after.into_iter();
        while let Some(next) = after.next() {
            match next {
                After::Command(command) => {
                    self.execute_command(cx, command);
                }
                After::Save(path, mode, request) if changed => {
                    self.write_document(cx, path, mode, request)
                }
                After::Save(..) => {}
                After::Close(kind) => {
                    let close = if kind == Discard::Close {
                        self.request_window_close(cx)
                    } else {
                        self.allow_close(cx, kind)
                    };
                    if close {
                        cx.quit();
                        return;
                    }
                }
            }
            if let Some(edit) = &mut self.dimension_edit {
                edit.after.extend(after);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn large_sketch() -> Document {
        use std::fmt::Write as _;
        let mut points = String::new();
        let mut curves = String::new();
        let mut dimensions = String::new();
        let mut outlines = String::new();
        for i in 1..=LARGE_SKETCH {
            let delimiter = if i == 1 { "" } else { "," };
            write!(points, r#"{delimiter}{{"id":{i},"at":[{},0]}}"#, 5 * i).unwrap();
            write!(
                curves,
                r#"{delimiter}{{"id":{i},"number":{i},"type":"circle","center":{i},"radius":1}}"#
            )
            .unwrap();
            write!(
                dimensions,
                r#"{delimiter}{{"id":{i},"number":{i},"type":"diameter","curve":{i},"value":2}}"#
            )
            .unwrap();
            write!(outlines, r#"{delimiter}{{"id":{i},"curves":[{i}]}}"#).unwrap();
        }
        let next = LARGE_SKETCH + 1;
        Document::from_json(&format!(
            r#"{{
            "format":"solid-document","version":31,"units":"mm","next_id":2,
            "items":[{{"id":1,"name":"Sketch 1","position":[0,0,0],"rotation":[0,0,0],
            "color":[138,160,186],"visible":true,"sketch":{{"plane":"xy",
            "points":[{points}],"curves":[{curves}],"constraints":[{dimensions}],
            "outlines":[{outlines}],"next_ids":[{next},{next},{next}]}}}}]
        }}"#
        ))
        .unwrap()
    }

    #[test]
    fn committing_a_large_dimension_holds_the_old_sketch_and_publishes_one_edit() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = large_sketch();
        app.s.selection = vec![1];
        app.command(&mut cx, Command::Sketch(SketchCommand::Edit));
        app.pick_label(&mut cx, 1, false, None);
        let field = app
            .s
            .shown_fields
            .iter()
            .find(|(_, f, _)| matches!(f, Field::Dimension(1)))
            .unwrap()
            .0;
        app.ui.text_input(&cx, &[field]).set_text(&mut cx, "2.5");
        let counts = (EDITS.get(), DRAWS.get());
        let before = app.s.doc.revision();
        assert!(app.commit_fields(&mut cx, None));
        assert!(app.dimension_edit.is_some());
        assert_eq!(app.s.doc.revision(), before);
        assert_eq!(
            app.s.doc.sketch_constraint_name(1, 1).unwrap(),
            "Diameter 1 = 2 mm"
        );
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Solving sketch");
        let deadline = std::time::Instant::now() + worker_failures::GATE_WAIT;
        while app.dimension_edit.is_some() {
            assert!(
                std::time::Instant::now() < deadline,
                "waiting for the solved dimension and drawing"
            );
            app.finish_dimension_edit(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(
            (EDITS.get(), DRAWS.get()),
            counts,
            "the window solved or repacked the sketch"
        );
        assert_eq!(
            app.s.doc.sketch_constraint_name(1, 1).unwrap(),
            "Diameter 1 = 2.5 mm"
        );
        assert!(app.s.doc.undo());
        assert_eq!(
            app.s.doc.sketch_constraint_name(1, 1).unwrap(),
            "Diameter 1 = 2 mm"
        );
        assert!(!app.s.doc.undo());
        assert!(app.s.doc.redo());
        assert_eq!(
            app.s.doc.sketch_constraint_name(1, 1).unwrap(),
            "Diameter 1 = 2.5 mm"
        );
    }
}
