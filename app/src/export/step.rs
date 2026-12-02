use super::{EncodedExport, Format, State};
use makepad_widgets::makepad_platform::thread::SignalToUI;
use solid_model::{Document, HistoryBuild, Item, ItemId};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Receiver;

pub(super) enum StepRoot {
    Unavailable(String),
    Partial {
        omitted: HashSet<ItemId>,
        features: Vec<String>,
    },
}

impl StepRoot {
    fn surviving(doc: &Document, root: ItemId, history: &HistoryBuild) -> Option<Self> {
        if history.omitted.is_empty() {
            return None;
        }
        let mesh = history.rows.get(&root)?.mesh.as_ref()?;
        let features: Vec<_> = history.failed_items(doc).map(|i| i.name.clone()).collect();
        if !mesh.exact {
            let reason = mesh
                .approximation_reason()
                .unwrap_or("only approximate geometry is available");
            return Some(Self::Unavailable(format!(
                "approximate: {reason}, without {} (failed)",
                features.join(", ")
            )));
        }
        Some(Self::Partial {
            omitted: history.omitted.clone(),
            features,
        })
    }
}

impl State {
    pub(super) fn prepare_step(&self) -> Result<Receiver<Result<EncodedExport, String>>, String> {
        let doc = self.doc.build_snapshot();
        let mut settled = HashMap::new();
        for root in doc.roots().into_iter().filter(|r| r.visible && r.is_body()) {
            if self.root_builds.pending.contains(&root.id)
                || self.root_builds.retrying.contains(&root.id)
            {
                continue;
            }
            if let Some(partial) = self.history.parts.get(&root.id).and_then(|h| StepRoot::surviving(&doc, root.id, h)) {
                settled.insert(root.id, partial);
            } else if let Some(reason) = self.failure_text(root.id) {
                settled.insert(root.id, StepRoot::Unavailable(reason));
            } else if let Some(why) = self
                .bodies
                .get(&root.id)
                .filter(|b| b.current && !b.mesh.exact)
                .and_then(|b| b.mesh.approximation_reason())
            {
                settled.insert(root.id, StepRoot::Unavailable(format!("approximate: {why}")));
            }
        }
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("solid-step".into())
            .stack_size(32 * 1024 * 1024)
            .spawn(move || {
                let _ = send.send(encode_step(&doc, &settled));
                SignalToUI::set_ui_signal();
            })
            .map_err(|e| format!("Could not start STEP export: {e}"))?;
        Ok(receive)
    }
}

pub(super) fn encode_step(
    doc: &Document,
    roots: &HashMap<ItemId, StepRoot>,
) -> Result<EncodedExport, String> {
    let mut file = solid_engine::StepFile::default();
    let mut fallback = Vec::new();
    let mut omitted = Vec::new();
    for root in doc
        .roots()
        .into_iter()
        .filter(|root| root.visible && root.is_body())
    {
        let result = add_root(&mut file, doc, root, roots.get(&root.id), &mut omitted);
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
        omitted,
        triangles: 0,
        preview: false,
    })
}

fn add_root(
    file: &mut solid_engine::StepFile,
    doc: &Document,
    root: &Item,
    settled: Option<&StepRoot>,
    absent: &mut Vec<String>,
) -> Result<(f64, f64), solid_engine::StepError> {
    use solid_engine::StepError;
    let mut add = |recipe: Option<solid_engine::Solid>| {
        let solid = recipe.ok_or_else(|| StepError::Omitted("no solid recipe".into()))?;
        file.add(&root.name, &solid, root.position, root.rotation)
    };
    let recovered;
    let plan = match settled {
        Some(plan) => plan,
        None => {
            let full = add(doc.tagged_solid_of(root.id));
            match &full {
                Err(StepError::Omitted(why)) if !why.starts_with("approximate:") => {}
                _ => return full,
            }
            let mut engine = solid_engine::MeshEngine::new();
            let Some(history) = doc.build_history(root.id, &mut engine, &|| false) else {
                return full;
            };
            let Some(partial) = StepRoot::surviving(doc, root.id, &history) else {
                return full;
            };
            recovered = partial;
            &recovered
        }
    };
    match plan {
        StepRoot::Unavailable(reason) => Err(StepError::Omitted(reason.clone())),
        StepRoot::Partial { omitted, features } => {
            let measures = add(doc.history_recipe(root.id, true, omitted))?;
            absent.extend(features.iter().cloned());
            Ok(measures)
        }
    }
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
            assert!(matches!(&app.s.asked,Some(Asked::Export(_, file)) if file.bodies==2));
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

#[cfg(test)]
#[test]
fn the_step_worker_and_cli_write_the_exact_surviving_part_and_name_the_omitted_feature() {
    use solid_engine::{Engine, FacePick, MeshEngine};
    use solid_model::ShapeKind;
    use std::{path::Path, sync::Arc};

    let mut state = State::default();
    let stock = state.doc.add(ShapeKind::Box);
    state.doc.set_position(stock, [0.; 3]);
    let hole = state
        .doc
        .hole(
            stock,
            4.,
            None,
            FacePick {
                point: [70., 10., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let root = state.doc.fillet(hole, 1., vec![[20., 0., 15.]]).unwrap();
    let cli = encode_step(&state.doc, &Default::default()).unwrap();
    let mut engine = MeshEngine::new();
    let history = state
        .doc
        .build_history(root, &mut engine, &|| false)
        .unwrap();
    let shown = history.rows[&root].mesh.as_ref().unwrap().clone();
    state.install_history(crate::history::EvaluatedPart {
        root,
        revision: 0,
        document: state.doc.revision(),
        history,
        view: Some(Arc::new(crate::view_mesh(&shown))),
    });
    let ui = state.prepare_step().unwrap().recv().unwrap().unwrap();
    let mut control = state.doc.build_snapshot();
    control.set_suppressed(hole, true);
    let explicit = encode_step(&control, &Default::default()).unwrap();
    let control_mesh = engine
        .build(&control.tagged_solid_of(root).unwrap())
        .unwrap();
    assert!((control_mesh.volume - shown.volume).abs() < 1e-8);
    let records = |file: &EncodedExport| {
        String::from_utf8(file.bytes.clone())
            .unwrap()
            .split_once("DATA;")
            .unwrap()
            .1
            .to_owned()
    };
    for written in [cli, ui] {
        assert_eq!(written.bodies, 1);
        assert!(written
            .success(Path::new("part.step"))
            .contains("without Hole 1 (failed)"));
        assert_eq!(records(&written), records(&explicit));
    }
    let item = state.doc.item(root).unwrap();
    let grams = crate::show_number(shown.volume * item.density / 1000.);
    assert_eq!(state.body_mass(item), Some(format!("Mass {grams} g")));
    let failed = state.doc.item(hole).unwrap();
    assert_eq!(state.body_mass(failed).as_deref(), Some("Mass 24 g"));
    state.selection = vec![root];
    state.roll_back();
    assert!(state.body_mass(state.doc.item(root).unwrap()).is_none());
}

#[cfg(test)]
#[test]
fn step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli() {
    use solid_engine::{FacePick, Outline, Plane, Plane3, Segment};
    let mut state = State::default();
    // The two chambers are connected by a 2 mm neck. A 2 mm wall splits the cavity.
    let outline = [[20.,0.], [20.,9.], [30.,9.], [30.,0.], [50.,0.], [50.,20.],
        [30.,20.], [30.,11.], [20.,11.], [20.,20.], [0.,20.]];
    let sketch = state.doc.add_sketch(Plane::Xy);
    state.doc.sketch_add(sketch, Outline::Path {
        start: [0.,0.], segments: outline.into_iter().map(|to| Segment::Line { to }).collect(),
    }).unwrap();
    let stock = state.doc.extrude(sketch, 10.).unwrap();
    let entry = |x,y| FacePick { point: [x,y,10.], normal: [0.,0.,1.] };
    let seed = state.doc.hole(stock, 2., None, entry(7., 7.)).unwrap();
    let mirror = state.doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false).unwrap();
    let root = state.doc.shell(mirror, 2., Some(entry(12., 7.))).unwrap();
    let cli = encode_step(&state.doc, &Default::default()).err().unwrap();
    let history = state
        .doc
        .build_history(root, &mut solid_engine::MeshEngine::new(), &|| false)
        .unwrap();
    let mesh = history.rows[&root].mesh.as_ref().unwrap().clone();
    assert!(!mesh.exact);
    state.install_history(crate::history::EvaluatedPart {
        root,
        revision: 0,
        document: state.doc.revision(),
        history,
        view: Some(std::sync::Arc::new(crate::view_mesh(&mesh))),
    });
    let window = state.prepare_step().unwrap().recv().unwrap().err().unwrap();
    assert_eq!(cli, window);
    assert!(
        cli.contains("Shell 1: approximate:") && cli.contains("without Mirror 1 (failed)"),
        "{cli}"
    );
}
