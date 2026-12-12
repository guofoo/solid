use super::{State, TaskWorker};
use solid_worker::Exit;

pub(super) fn retire<R: Send + 'static>(worker: &mut Option<TaskWorker<R>>) -> Option<Exit> {
    let exit = worker.as_ref()?.failure()?;
    *worker = None;
    Some(exit)
}

impl State {
    pub(super) fn cancel_feature_builds(&self) {
        fn cancel<R: Send + 'static>(worker: &Option<TaskWorker<R>>, pending: bool) {
            if let Some(worker) = worker.as_ref().filter(|_| pending) { worker.cancel(); }
        }
        cancel(&self.modifier_worker, self.pending_modifier.is_some() || self.pending_pattern.is_some());
        cancel(&self.section_worker, self.pending_sections.is_some());
        cancel(&self.extrusion_worker, self.pending_extrusion.is_some());
        cancel(&self.revolve_worker, self.pending_revolve.is_some());
    }

    pub(super) fn take_command_worker_failures(&mut self) -> Vec<String> {
        let mut notices = Vec::new();
        if let Some(exit) = retire(&mut self.modifier_worker) {
            let modifier = self
                .pending_modifier
                .take()
                .map(|p| format!("{:?}", p.tool()));
            let pattern = self
                .pending_pattern
                .take()
                .map(|p| p.tool().label().to_owned());
            if let Some(name) = modifier.or(pattern) {
                notices.push(format!("{name} could not finish: the engine {exit}"));
            }
        }
        if let Some(exit) = retire(&mut self.section_worker) {
            if let Some(pending) = self.pending_sections.take() {
                notices.push(format!(
                    "{:?} could not finish: the engine {exit}",
                    pending.command
                ));
            }
        }
        if let Some(exit) = retire(&mut self.extrusion_worker) {
            if let Some(pending) = self.pending_extrusion.take() {
                notices.push(format!(
                    "{} could not finish: the engine {exit}",
                    pending.name()
                ));
            }
        }
        if let Some(exit) = retire(&mut self.revolve_worker) {
            if self.pending_revolve.take().is_some() {
                notices.push(format!("Revolve could not finish: the engine {exit}"));
            }
        }
        notices
    }
}

#[cfg(test)]
mod tests {
    use crate::*;
    use solid_engine::{Engine, Outline};
    use std::{
        sync::mpsc,
        time::Instant,
    };

    fn wait_until(mut condition: impl FnMut() -> bool) {
        let limit = Instant::now() + crate::worker_failures::GATE_WAIT;
        while !condition() {
            assert!(Instant::now() < limit, "worker did not respond");
            std::thread::yield_now();
        }
    }

    fn blocked_worker<R: Send + 'static>(slot: &mut Option<TaskWorker<R>>) -> (mpsc::Sender<()>, mpsc::Receiver<()>) {
        let (wake, ready) = mpsc::channel();
        let worker = TaskWorker::new(
            Box::new(MeshEngine::new()),
            Box::new(move || {
                let _ = wake.send(());
            }),
        )
        .unwrap();
        let (started, running) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        worker.submit_task(move |_, _| {
            let _ = started.send(());
            let _ = blocked.recv();
            panic!("test: active worker panicked with a command queued");
        });
        running.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
        *slot = Some(worker);
        (release, ready)
    }

    #[test]
    fn a_dead_feature_worker_fails_its_command_and_the_next_command_builds() {
        for index in 0..4 {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            let stock = app.s.doc.add(ShapeKind::Box);
            let recipe = app.s.doc.tagged_solid_of(stock).unwrap();
            app.s.accept_body(stock, MeshEngine::new().build(&recipe));
            let (command, (release, woke)) = match index {
                0 => {
                    // An edge picked: Fillet acts at once only on picked edges (smalls1 item 1).
                    let middle = app.s.bodies[&stock].mesh.edge_info[0].middle;
                    app.s.set_input_rows(vec![stock]);
                    app.s.set_input_parts(vec![crate::PickedPart { body: stock, part: solid_viewport::Part::Edge(0), point: middle, normal: [0.; 3] }]);
                    (Command::Finish(Finish::Fillet), blocked_worker(&mut app.s.modifier_worker))
                }
                1 | 2 => {
                    let sketch = app.s.doc.add_sketch(Plane::Xy);
                    app.s
                        .doc
                        .sketch_add(
                            sketch,
                            Outline::Circle {
                                center: [6., 0.],
                                radius: 2.,
                            },
                        )
                        .unwrap();
                    if index == 1 {
                        app.s.set_input_rows(vec![stock, sketch]);
                        (Command::Sketch(SketchCommand::Feature(Feature::Cut)), blocked_worker(&mut app.s.extrusion_worker))
                    } else {
                        // One centreline: Revolve takes it without asking (N-088).
                        app.s.doc.sketch_add_curve(sketch, solid_model::LooseCurve::Line { a: solid_model::SketchPoint::At([0., 0.]), b: solid_model::SketchPoint::At([0., 1.]) }).unwrap();
                        app.s.set_input_rows(vec![sketch]);
                        (Command::Sketch(SketchCommand::Feature(Feature::Revolve)), blocked_worker(&mut app.s.revolve_worker))
                    }
                }
                _ => {
                    let sections = [0., 10.].map(|x| {
                        let sketch = app
                            .s
                            .doc
                            .add_sketch_placed(Plane::Yz, [x, 0., 0.], [0.; 3])
                            .unwrap();
                        app.s
                            .doc
                            .sketch_add(
                                sketch,
                                Outline::Circle {
                                    center: [0.; 2],
                                    radius: 2.,
                                },
                            )
                            .unwrap();
                        sketch
                    });
                    app.s.set_input_rows(sections.to_vec());
                    (Command::Sketch(SketchCommand::Sections(sections::Sections::Loft)), blocked_worker(&mut app.s.section_worker))
                }
            };
            app.document_changed(&mut cx);
            let before = app.s.doc.revision();
            assert!(app.command(&mut cx, command));
            assert!(app.s.pending_feature_name().is_some());
            release.send(()).unwrap();
            woke.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
            if index == 0 {
                // The next click can arrive before the signal reporting the old worker.
                assert!(app.command(&mut cx, command));
                assert!(app.s.pending_feature_name().is_some());
            } else {
                app.take_built(&mut cx);
                assert!(app.s.pending_feature_name().is_none());
            }
            assert!(app
                .ui
                .label(&cx, ids!(status))
                .text()
                .contains("engine worker panicked"));
            assert_eq!(app.s.doc.revision(), before);

            if index != 0 {
                assert!(app.command(&mut cx, command));
            }
            wait_until(|| {
                app.take_built(&mut cx);
                app.s.pending_feature_name().is_none()
            });
            assert_ne!(
                app.s.doc.revision(),
                before,
                "{command:?}: {}",
                app.ui.label(&cx, ids!(status)).text()
            );
        }
    }

    #[test]
    fn a_dead_history_worker_releases_the_repair_preview_and_a_new_edit_retries() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let stock = app.s.doc.add(ShapeKind::Box);
        let hole = app
            .s
            .doc
            .hole(
                stock,
                5.,
                None,
                solid_engine::FacePick {
                    point: [1000., 10., 0.],
                    normal: [0., 1., 0.],
                },
            )
            .unwrap();
        let root = app.s.doc.fillet(hole, 1., vec![]).unwrap();
        let failed = |state: &mut State| {
            let job = state.next_job().unwrap();
            let (_, solid) = &job.bodies[0];
            let failed = MeshEngine::new().build(solid).unwrap_err();
            state.accept_body(root, Err(failed));
        };
        failed(&mut app.s);
        let (release, woke) = blocked_worker(&mut app.s.failed_worker);
        app.s.request_failed_previews().unwrap();
        assert!(app.s.history.receive.is_some());
        release.send(()).unwrap();
        woke.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
        app.take_built(&mut cx);
        assert!(app.s.history.receive.is_none());
        assert!(app.s.failed_worker.is_none());
        assert!(app
            .ui
            .label(&cx, ids!(status))
            .text()
            .contains("history and repair preview worker panicked"));
        assert!(!app.s.failure_text(root).unwrap().contains("checking"));

        app.s.doc.set_fillet(root, 2.);
        failed(&mut app.s);
        app.s.request_failed_previews().unwrap();
        wait_until(|| {
            app.take_built(&mut cx);
            app.s.history.has_body(root)
        });
    }

    #[test]
    fn a_repair_preview_panic_can_be_retried_on_the_next_geometry_request() {
        use solid_engine::{BuildError, Solid};

        struct PanickingPreview(MeshEngine);
        impl Engine for PanickingPreview {
            fn build(&mut self, solid: &Solid) -> Result<Arc<Mesh>, BuildError> {
                if matches!(solid, Solid::Placed { solid, .. } if matches!(solid.as_ref(), Solid::Extrude { .. }))
                {
                    panic!("test: building the straight repair preview");
                }
                self.0.build(solid)
            }
        }

        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let sketch = app.s.doc.add_sketch(Plane::Xy);
        app.s
            .doc
            .sketch_add(
                sketch,
                Outline::Circle {
                    center: [0.; 2],
                    radius: 10.,
                },
            )
            .unwrap();
        let root = app.s.doc.extrude(sketch, 20.).unwrap();
        let request = |state: &mut State| {
            let job = state.next_job().unwrap();
            let result = MeshEngine::new().build(&job.bodies[0].1);
            assert!(
                result.is_err(),
                "the draft must close before its full depth"
            );
            state.accept_body(root, result);
            state.request_failed_previews().unwrap();
        };
        app.s.doc.set_extrude_draft(root, 45.).unwrap();
        let (send, wake) = mpsc::channel();
        app.s.failed_worker = Some(
            Worker::new(
                Box::new(PanickingPreview(MeshEngine::new())),
                Box::new(move || {
                    let _ = send.send(());
                }),
            )
            .unwrap(),
        );
        request(&mut app.s);
        wake.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
        app.take_built(&mut cx);
        assert!(app.s.failed_worker.is_none());
        assert!(app.s.history.receive.is_none());
        assert!(app
            .ui
            .label(&cx, ids!(status))
            .text()
            .contains("repair preview worker panicked"));

        app.s.doc.set_extrude_draft(root, 40.).unwrap();
        request(&mut app.s);
        wait_until(|| {
            app.take_built(&mut cx);
            app.s.bodies.get(&root).is_some_and(|body| !body.current)
        });
        assert!(app.s.failures.contains_key(&root));
    }

    #[test]
    fn a_file_job_panic_reaches_the_status_and_releases_the_next_file_job() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let path = PathBuf::from("worker-probe.solid");
        app.start_file(&mut cx, path.clone(), FileOperation::Open, |_| {
            panic!("test: file job")
        });
        crate::tests::wait_for_file(&mut cx, &mut app);
        assert_eq!(
            app.ui.label(&cx, ids!(status)).text(),
            "The file worker panicked while working on worker-probe.solid"
        );
        app.start_file(&mut cx, path, FileOperation::Open, |_| {
            Ok(FileResult::Exported("Next file job completed".into()))
        });
        crate::tests::wait_for_file(&mut cx, &mut app);
        assert_eq!(
            app.ui.label(&cx, ids!(status)).text(),
            "Next file job completed"
        );
    }
}

/// How long an app test waits for a worker's answer before calling it a hang. The one
/// setting is `tools/gate/hang-seconds`; `app/src/main.rs` is left to its owners, so the
/// app's copy lives here.
#[cfg(test)]
pub(crate) const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../tools/gate/hang-seconds"));
