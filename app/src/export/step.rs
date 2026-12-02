use super::{EncodedExport, Format, State};
use makepad_widgets::makepad_platform::thread::SignalToUI;
use solid_model::{Document, ItemId};
use std::collections::HashMap;
use std::sync::mpsc::Receiver;

impl State {
    pub(super) fn prepare_step(&self) -> Result<Receiver<Result<EncodedExport, String>>, String> {
        let doc = self.doc.build_snapshot();
        let mut omissions = HashMap::new();
        for root in doc.roots().into_iter().filter(|r| r.visible && r.is_body()) {
            if self.root_builds.pending.contains(&root.id)
                || self.root_builds.retrying.contains(&root.id)
            {
                continue;
            }
            if let Some(reason) = self.failure_text(root.id) {
                omissions.insert(root.id, reason);
            } else if let Some(why) = self
                .bodies
                .get(&root.id)
                .filter(|b| b.current && !b.mesh.exact)
                .and_then(|b| b.mesh.approximation_reason())
            {
                omissions.insert(root.id, format!("approximate: {why}"));
            }
        }
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("solid-step".into())
            .stack_size(32 * 1024 * 1024)
            .spawn(move || {
                let _ = send.send(encode_step(&doc, &omissions));
                SignalToUI::set_ui_signal();
            })
            .map_err(|e| format!("Could not start STEP export: {e}"))?;
        Ok(receive)
    }
}

pub(super) fn encode_step(
    doc: &Document,
    omitted: &HashMap<ItemId, String>,
) -> Result<EncodedExport, String> {
    let mut file = solid_engine::StepFile::default();
    let mut fallback = Vec::new();
    for root in doc
        .roots()
        .into_iter()
        .filter(|root| root.visible && root.is_body())
    {
        let result = match omitted.get(&root.id) {
            Some(reason) => Err(solid_engine::StepError::Omitted(reason.clone())),
            None => doc
                .tagged_solid_of(root.id)
                .ok_or_else(|| solid_engine::StepError::Omitted("no solid recipe".into()))
                .and_then(|solid| file.add(&root.name, &solid, root.position, root.rotation)),
        };
        match result {
            Ok((volume, area)) => {
                if std::env::var_os("SOLID_ENGINE_TRACE").is_some() {
                    eprintln!(
                        "[solid-step] {:?} volume={volume:.12} area={area:.12}",
                        root.name
                    );
                }
            }
            Err(solid_engine::StepError::Omitted(why)) => {
                let named = why
                    .strip_prefix(&root.name)
                    .is_some_and(|rest| rest.starts_with(": ") || rest.starts_with(" waits for "));
                fallback.push(if named {
                    why
                } else {
                    format!("{}: {why}", root.name)
                });
            }
            Err(solid_engine::StepError::Encoding(why)) => {
                return Err(format!("Could not export {}: {why}", root.name))
            }
        }
    }
    let bodies = file.body_count();
    if bodies == 0 && !fallback.is_empty() {
        return Err(format!(
            "No exact bodies to export. Left out {}",
            fallback.join("; ")
        ));
    }
    Ok(EncodedExport {
        format: Format::Step,
        bytes: file.finish()?,
        bodies,
        fallback,
        triangles: 0,
        preview: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        tests::{wait_for_file, widget_tree_without_a_window},
        Asked, Command,
    };
    use makepad_widgets::*;
    use solid_model::ShapeKind;
    use std::{
        fs,
        time::{Duration, Instant},
    };

    #[test]
    fn only_settled_build_reasons_exclude_an_otherwise_writable_recipe() {
        let mut state = State::default();
        let id = state.doc.add(ShapeKind::Box);
        state.failures.insert(id, "The face is missing".into());
        let receive = state.prepare_step().unwrap();
        assert_eq!(
            receive.recv().unwrap().err().as_deref(),
            Some("No exact bodies to export. Left out Box 1: The face is missing")
        );
        state.root_builds.retrying.insert(id);
        assert_eq!(
            state
                .prepare_step()
                .unwrap()
                .recv()
                .unwrap()
                .unwrap()
                .bodies,
            1
        );
    }

    #[test]
    fn step_button_prepares_the_latest_revision_and_handles_substitute_panel_answers() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let folder = std::env::temp_dir().join(format!("solid-step-dialog-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("reply.step");
        app.s.doc.add(ShapeKind::Box);
        for cancel in [true, false] {
            assert!(app.command(&mut cx, Command::ExportStep));
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Preparing STEP");
            if cancel {
                app.s.doc.add(ShapeKind::Cylinder);
            }
            let deadline = Instant::now() + Duration::from_secs(12);
            while app.s.asked.is_none() {
                assert!(Instant::now() < deadline);
                app.show_export_dialog_when_ready(&mut cx);
                std::thread::yield_now();
            }
            // This Cx has no OS event loop. Deliver the reply to the real callback.
            assert!(matches!(&app.s.asked,Some(Asked::Export(file)) if file.bodies==2));
            assert_eq!(
                app.ui.label(&cx, ids!(status)).text(),
                "Choose where to export the STEP"
            );
            let answer = if cancel {
                FileDialogAction::SaveFileCancelled { id: id!(dialog) }
            } else {
                FileDialogAction::SaveFileSelected {
                    id: id!(dialog),
                    path: path.with_extension(""),
                }
            };
            app.handle_actions(&mut cx, &[Box::new(answer)]);
            if cancel {
                assert!(!path.exists());
                assert_eq!(
                    app.ui.label(&cx, ids!(status)).text(),
                    "STEP export cancelled"
                );
            } else {
                assert!(app.s.file.is_some());
                assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
                assert!(!app.command(&mut cx, Command::Delete));
                assert!(app.command(&mut cx, Command::Fit));
                wait_for_file(&mut cx, &mut app);
                assert_eq!(
                    app.ui.label(&cx, ids!(status)).text(),
                    format!("Exported 2 bodies to {}", path.display())
                );
                assert_eq!(
                    fs::read_to_string(&path)
                        .unwrap()
                        .matches("MANIFOLD_SOLID_BREP(")
                        .count(),
                    2
                );
            }
        }
        assert!(app.s.is_modified());
        fs::remove_dir_all(folder).unwrap();
    }
}
