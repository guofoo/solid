use super::{spawn_encoder, EncodedExport, Format, State};
use solid_engine::{BuildError, StepError, StepOmission};
use solid_model::{Document, HistoryBuild, Item, ItemId, Kind};
use std::collections::{HashMap, HashSet};
use solid_worker::Reply;

pub(super) enum StepRoot {
    Unavailable(StepOmission),
    Partial {
        omitted: HashSet<ItemId>,
        /// Each failed feature left out, with its own reason.
        features: Vec<(String, String)>,
    },
}

/// The failed features of a part in tree order, each with the reason it failed. A reason names
/// its feature once ("Sketch 5 (failed: the side ... is gone.)", not "Sketch 5: ..." again), and
/// names no failed row the list leaves out (review AE, finding 4).
fn failed_features(doc: &Document, history: &HistoryBuild) -> Vec<(String, String)> {
    let listed: HashSet<ItemId> = history.failed_items(doc).map(|item| item.id).collect();
    let name = |id: ItemId| doc.item(id).map_or("its input", |item| item.name.as_str());
    let reason = |id: ItemId| {
        let error = history.rows.get(&id).and_then(|row| row.failure.as_ref());
        error.map_or_else(
            || "it failed".to_owned(),
            |error| {
                let why = error.feature_detail(name(id)).unwrap_or(&error.message);
                // a sketch's reason comes named for the sketch ("Sketch 5: ...")
                why.strip_prefix(&format!("{}: ", name(id))).unwrap_or(why).to_owned()
            },
        )
    };
    history
        .failed_items(doc)
        .map(|item| {
            let mut why = reason(item.id);
            // A Cut or Union whose tool failed waiting for another row: the list leaves the tool
            // out (it waits), so the reason is the tool's own, which names the row it waits for.
            if let Kind::Combine { inputs, .. } = &item.kind {
                let tool = inputs.iter().skip(1).copied().find(|&tool| {
                    !listed.contains(&tool) && why == format!("its tool {} failed", name(tool))
                });
                if let Some(tool) = tool {
                    why = match history.rows.get(&tool).and_then(|row| row.waiting_for) {
                        Some(cause) => format!("its tool {} waits for {}, which failed", name(tool), name(cause)),
                        None => format!("its tool {} failed: {}", name(tool), reason(tool)),
                    };
                }
            }
            (item.name.clone(), why)
        })
        .collect()
}

/// "Fillet 1 (failed: why)", each feature a file leaves out with its reason.
fn without(features: &[(String, String)]) -> Vec<String> {
    features.iter().map(|(name, why)| format!("{name} (failed: {why})")).collect()
}

impl StepRoot {
    fn surviving(doc: &Document, root: ItemId, history: &HistoryBuild) -> Option<Self> {
        if history.omitted.is_empty() {
            return None;
        }
        let mesh = history.rows.get(&root)?.mesh.as_ref()?;
        let features = failed_features(doc, history);
        if !mesh.exact {
            let reason = mesh
                .approximation_reason()
                .unwrap_or("only approximate geometry is available");
            return Some(Self::Unavailable(StepOmission::Approximate(format!(
                "{reason}, without {}", without(&features).join("; ")
            ))));
        }
        Some(Self::Partial {
            omitted: history.omitted.clone(),
            features,
        })
    }
}

impl State {
    pub(super) fn prepare_step(&self) -> Result<Reply<Result<EncodedExport, String>>, String> {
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
            } else if let Some(error) = self.build_failure(root.id) {
                settled.insert(root.id, StepRoot::Unavailable(StepOmission::Failed(error)));
            } else if let Some(why) = self
                .bodies
                .get(&root.id)
                .filter(|b| b.current && !b.mesh.exact)
                .and_then(|b| b.mesh.approximation_reason())
            {
                settled.insert(root.id, StepRoot::Unavailable(StepOmission::Approximate(why.into())));
            }
        }
        let path = self.path.clone();
        spawn_encoder(Format::Step, move || encode_step(&doc, &settled, path.as_deref()))
    }
}

/// The name a STEP file gives a part's solid: the part's own name, or else the
/// document's file name ("Untitled" before it has one). Never the last feature's name.
pub(crate) fn step_name(doc: &Document, root: ItemId, document: Option<&std::path::Path>) -> String {
    doc.part_own_name(root).unwrap_or_else(|| document_name(document))
}

fn document_name(document: Option<&std::path::Path>) -> String {
    document
        .and_then(|p| p.file_stem())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Untitled".into())
}

pub(super) fn encode_step(
    doc: &Document,
    roots: &HashMap<ItemId, StepRoot>,
    document: Option<&std::path::Path>,
) -> Result<EncodedExport, String> {
    encode_step_into(solid_engine::StepFile::default(), doc, roots, document)
}

/// [`encode_step`] into `file`: a test gives it a writer made wrong on purpose.
pub(super) fn encode_step_into(
    mut file: solid_engine::StepFile,
    doc: &Document,
    roots: &HashMap<ItemId, StepRoot>,
    document: Option<&std::path::Path>,
) -> Result<EncodedExport, String> {
    let mut fallback = Vec::new();
    let mut omitted = Vec::new();
    let mut names = Vec::new();
    for root in doc
        .roots()
        .into_iter()
        .filter(|root| root.visible && root.is_body())
    {
        let name = step_name(doc, root.id, document);
        let result = add_root(&mut file, doc, root, &name, roots.get(&root.id), &mut omitted);
        match result {
            Ok((volume, area)) => {
                if std::env::var_os("SOLID_ENGINE_TRACE").is_some() {
                    eprintln!(
                        "[solid-step] {:?} volume={volume:.12} area={area:.12}",
                        name
                    );
                }
                names.push(name);
            }
            Err(StepError::Omitted(why)) => {
                // The whole part is left out: it is named as the tree names it ("Part 1"), never
                // by its last feature, which a person would read as the one feature dropped
                // (review AE, finding 1). A feature in the reason is one that failed.
                let part = doc.part_name(root.id).unwrap_or_else(|| root.name.clone());
                let why = match &why {
                    StepOmission::Failed(error) => match error.feature_detail(&root.name) {
                        Some(detail) => format!("{} failed: {detail}", root.name),
                        None if error.names_feature(&root.name) => why.to_string(),
                        None => format!("{} failed: {why}", root.name),
                    },
                    // approximate: what made it so may lie below the last feature; refused: the
                    // words are whole, and no feature failed unless they say so
                    StepOmission::Approximate(_) | StepOmission::Refused(_) => why.to_string(),
                };
                fallback.push(format!("{part}: {why}"));
            }
            Err(solid_engine::StepError::Encoding(why)) => {
                return Err(format!("Could not export {}: {why}", root.name))
            }
        }
    }
    // The product is the one part when there is one; several parts share the document's name.
    match names.first() {
        Some(first) if names.iter().all(|n| n == first) => file.set_product(first),
        _ => file.set_product(&document_name(document)),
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
    name: &str,
    settled: Option<&StepRoot>,
    absent: &mut Vec<String>,
) -> Result<(f64, f64), solid_engine::StepError> {
    let mut add = |recipe: Option<solid_engine::Solid>| {
        let solid = recipe.ok_or_else(|| StepError::Omitted(StepOmission::Failed(BuildError::new("no solid recipe"))))?;
        file.add(name, &solid, root.position, root.rotation)
    };
    let recovered;
    let plan = match settled {
        Some(plan) => plan,
        None => {
            let full = add(doc.tagged_solid_of(root.id));
            match &full {
                Err(StepError::Omitted(StepOmission::Failed(_))) => {}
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
            // Both are said, each with its own reason: the features that failed, and why the
            // part without them could not be written either (step2).
            let measures = add(doc.history_recipe(root.id, true, omitted)).map_err(|error| match error {
                StepError::Omitted(why) => {
                    let failed: Vec<String> = features
                        .iter()
                        .map(|(feature, reason)| format!("{feature} failed: {}", reason.trim_end_matches('.')))
                        .collect();
                    let them = features.iter().map(|(f, _)| f.as_str()).collect::<Vec<_>>().join(", ");
                    StepError::Omitted(StepOmission::Refused(format!(
                        "{}. The part without {them} could not be written either: {why}",
                        failed.join("; ")
                    )))
                }
                other => other,
            })?;
            absent.extend(without(features));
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
        time::Instant,
    };

    #[test]
    fn only_settled_build_reasons_exclude_an_otherwise_writable_recipe() {
        let mut state = State::default();
        let id = state.doc.add(ShapeKind::Box);
        state.failures.insert(id, solid_engine::BuildError::new("The face is missing"));
        let receive = state.prepare_step().unwrap();
        assert_eq!(
            receive.recv().unwrap().unwrap().err().as_deref(),
            Some("No exact bodies to export. Left out Part 1: Box 1 failed: The face is missing")
        );
        state.root_builds.retrying.insert(id);
        assert_eq!(
            state
                .prepare_step()
                .unwrap()
                .recv()
                .unwrap()
                .unwrap()
                .unwrap()
                .bodies,
            1
        );
    }

    #[test]
    fn step_button_prepares_the_latest_revision_and_handles_substitute_panel_answers() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let folder = crate::tests::temp_place::TempPlace::new("step-dialog");
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("reply.step");
        app.s.doc.add(ShapeKind::Box);
        for cancel in [true, false] {
            assert!(app.command(&mut cx, Command::ExportStep));
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Preparing STEP");
            if cancel {
                app.s.doc.add(ShapeKind::Cylinder);
            }
            let deadline = Instant::now() + crate::worker_failures::GATE_WAIT;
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
fn a_step_solid_and_its_product_are_named_after_the_part_or_else_the_document() {
    use solid_engine::FacePick;
    use solid_model::ShapeKind;
    use std::path::Path;

    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    let up = FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] };
    let hole = doc.hole(plate, 4., None, up).unwrap();
    assert!(doc.rename_part(hole, "Bracket"));
    let pin = doc.add(ShapeKind::Cylinder);
    doc.set_position(pin, [80., 0., 0.]);
    let step = |doc: &Document, path: Option<&Path>| {
        let bytes = encode_step(doc, &Default::default(), path).unwrap().bytes;
        String::from_utf8(bytes).unwrap()
    };
    let solids = |text: &str| -> Vec<String> {
        let mut names: Vec<_> = text
            .lines()
            .filter_map(|l| l.split_once("=MANIFOLD_SOLID_BREP('").or_else(|| l.split_once("=BREP_WITH_VOIDS('")))
            .map(|(_, rest)| rest.split('\'').next().unwrap().to_owned())
            .collect();
        names.sort();
        names
    };
    let product = |text: &str| text.lines().find_map(|l| l.split_once("=PRODUCT('")).map(|(_, r)| r.split('\'').next().unwrap().to_owned());
    // A named part keeps its name, not "Hole 1"; the default part takes the file's name.
    let text = step(&doc, Some(Path::new("/drawings/flange.solid")));
    assert_eq!(solids(&text), ["Bracket", "flange"]);
    assert_eq!(product(&text).as_deref(), Some("flange"));
    // The header still names the program that wrote the file ('Solid'); the data names no feature.
    let data = text.split_once("\nDATA;").unwrap().1;
    assert!(!data.contains("'Hole 1'") && !data.contains("'Solid'"));
    // One part names the product too.
    doc.set_visible(pin, false);
    assert_eq!(product(&step(&doc, Some(Path::new("flange.solid")))).as_deref(), Some("Bracket"));
    // Before a document has a file, it is "Untitled".
    doc.set_visible(pin, true);
    doc.set_visible(hole, false);
    let text = step(&doc, None);
    assert_eq!((solids(&text), product(&text).as_deref()), (vec!["Untitled".to_owned()], Some("Untitled")));
    // Two parts of one name stay two solids.
    doc.set_visible(hole, true);
    assert!(doc.rename_part(pin, "Bracket"));
    let text = step(&doc, None);
    assert_eq!(solids(&text), ["Bracket", "Bracket"]);
    assert_eq!(product(&text).as_deref(), Some("Bracket"));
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
    let cli = encode_step(&state.doc, &Default::default(), None).unwrap();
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
    let ui = state.prepare_step().unwrap().recv().unwrap().unwrap().unwrap();
    let mut control = state.doc.build_snapshot();
    control.set_suppressed(hole, true);
    let explicit = encode_step(&control, &Default::default(), None).unwrap();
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
            .contains("without Hole 1 (failed: The hole axis no longer meets the body.)"));
        assert_eq!(records(&written), records(&explicit));
    }
    let item = state.doc.item(root).unwrap();
    let grams = crate::show_number(shown.volume * item.density / 1000.);
    assert_eq!(state.body_mass(item), Some(format!("Mass {grams} g")));
    let failed = state.doc.item(hole).unwrap();
    assert_eq!(state.body_mass(failed).as_deref(), Some("Mass 24 g"));
    state.set_input_rows(vec![root]);
    state.roll_back();
    assert!(state.body_mass(state.doc.item(root).unwrap()).is_none());
}

#[cfg(test)]
#[test]
fn step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli() {
    use solid_engine::{FacePick, Outline, Plane, Plane3, Segment};
    let mut state = State::default();
    // The two chambers are connected by a 2 mm neck. A 2 mm wall splits the cavity. The stock
    // is all flat, so the Shell takes the kernel's mitred offset, which fails here: the body
    // is built from triangles. The Hole and its Mirror come after the Shell (the Hole down
    // through the left chamber's floor, its mirror image at x = -7 off the part, not a
    // failure), so they cannot change the Shell's route. Before the Shell, the Hole's bore
    // makes the stock curved and the Shell exact (`step_writes_the_drilled_neck_shell_exact`).
    let outline = [[20.,0.], [20.,9.], [30.,9.], [30.,0.], [50.,0.], [50.,20.],
        [30.,20.], [30.,11.], [20.,11.], [20.,20.], [0.,20.]];
    let sketch = state.doc.add_sketch(Plane::Xy);
    state.doc.sketch_add(sketch, Outline::Path {
        start: [0.,0.], segments: outline.into_iter().map(|to| Segment::Line { to }).collect(),
    }).unwrap();
    let stock = state.doc.extrude(sketch, 10.).unwrap();
    let entry = |x,y| FacePick { point: [x,y,10.], normal: [0.,0.,1.] };
    let shell = state.doc.shell(stock, 2., Some(entry(12., 7.))).unwrap();
    let floor = FacePick { point: [7., 7., 2.], normal: [0., 0., 1.] };
    let seed = state.doc.hole(shell, 2., None, floor).unwrap();
    let root = state.doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false).unwrap();
    let cli = encode_step(&state.doc, &Default::default(), None).err().unwrap();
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
    let window = state.prepare_step().unwrap().recv().unwrap().unwrap().err().unwrap();
    assert_eq!(cli, window);
    assert!(
        // main (c25a5326): Mirror 1 does not fail; with step2's words a failure would read
        // "without Mirror 1 (failed: ...)", so the part's words name no Mirror 1 at all. The
        // part is named as the tree names it, not by its last feature (review AE, finding 1).
        cli.contains("Left out Part 1: approximate:") && !cli.contains("Mirror 1") && !cli.contains("Shell 1"),
        "{cli}"
    );
}

/// The neck document with the Hole and its Mirror before the Shell (as the test above had it
/// until `shelldrop1`): the Hole's bore makes the stock curved, so the Shell takes the
/// kernel's rolling offset, and since `shelldrop1` (ad86991e) that is exact. It is written to
/// STEP in the window and on the command line alike, and reads back as the hand figure.
#[cfg(test)]
#[test]
fn step_writes_the_drilled_neck_shell_exact() {
    use solid_engine::{import_step, FacePick, Outline, Plane, Plane3, Segment};
    use std::f64::consts::PI;
    let mut state = State::default();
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
    // Hand figure. The stock's section is the outline (two 20 x 20 squares and a 10 x 2 neck,
    // 820) less the bore of radius 1. The cavity, 8 deep over a floor at z = 2, is each square
    // inset by 2 (16 x 16), less the bore's wall (radius 1 + 2 = 3), and at each mouth of the
    // neck, which a wall of 2 closes, the points 2 from the neck's two corners: two arcs of
    // radius 2 meeting on the centreline 2 - sqrt(3) past the inset, each adding
    // 2 * integral_0^1 (2 - sqrt(4 - u^2)) du = 4 - sqrt(3) - 2 pi / 3.
    let mouth = 4. - 3f64.sqrt() - 2. * PI / 3.;
    let stock_section = 820. - PI;
    let cavity_section = 2. * 256. - 9. * PI + 2. * mouth;
    let volume = 10. * stock_section - 8. * cavity_section;
    let cli = encode_step(&state.doc, &Default::default(), None).unwrap();
    let history = state
        .doc
        .build_history(root, &mut solid_engine::MeshEngine::new(), &|| false)
        .unwrap();
    let mesh = history.rows[&root].mesh.as_ref().unwrap().clone();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    state.install_history(crate::history::EvaluatedPart {
        root,
        revision: 0,
        document: state.doc.revision(),
        history,
        view: Some(std::sync::Arc::new(crate::view_mesh(&mesh))),
    });
    let window = state.prepare_step().unwrap().recv().unwrap().unwrap().unwrap();
    for written in [&cli, &window] {
        assert_eq!(written.bodies, 1);
        let words = written.success(std::path::Path::new("part.step"));
        assert!(!words.contains("without") && !words.contains("Left out"), "{words}");
        let read = import_step(std::str::from_utf8(&written.bytes).unwrap()).unwrap();
        assert_eq!(read.bodies.len(), 1);
        let back = read.bodies[0].1.volume();
        assert!((back - volume).abs() < 1e-6, "read back {back} mm3, the hand figure {volume}");
    }
    let records = |file: &EncodedExport| {
        String::from_utf8(file.bytes.clone()).unwrap().split_once("DATA;").unwrap().1.to_owned()
    };
    assert_eq!(records(&cli), records(&window));
}

/// step2, piece 5: the ways a part can be left out of a STEP file or cut short in it, each alone
/// and beside a part that writes, through the command line's own path (`--export-step`): the
/// words, the exit status and the solids in the file. A failed feature is named with its own
/// reason, and a part that is not written says why, after the reason of the feature it lost.
#[cfg(test)]
pub(super) mod left_out {
    use solid_engine::{FacePick, Outline, Plane, Plane3, Segment, StepFile};
    use solid_model::{CombineMode, Document, Shape, ShapeKind};

    /// The ways (rows): a failed last feature; a failed feature in the middle; two failed
    /// features; a failed sketch, and a Cut whose tool waits for it (review AB's part, with a
    /// failed Hole and Mirror too); an approximate body; a body that reads back as another,
    /// from a writer made wrong on purpose; a failed last feature whose part without it reads
    /// back as another; a designer's part that Solid's own writer cannot write so that it
    /// reads back (a fillet ending on a slanted wall at a corner: the edge where it meets the
    /// wall is fitted up to 2.5e-5 mm off the fillet, step3's kept fault 7); and by-hand 9's
    /// changed lever, which did not read back before step3 (review AE's finding 1) and now does.
    pub const WAYS: [&str; 9] = [
        "a failed last feature",
        "a failed feature in the middle",
        "two failed features",
        "a failed sketch, and a Cut whose tool waits for it",
        "an approximate body",
        "a body that does not read back",
        "a failed last feature, and the part without it does not read back",
        "a designer's part that does not read back",
        "the changed lever, which reads back since step3",
    ];

    /// Every point of a body's records moved out by 1%: a closed solid 3% larger, which the
    /// reader takes. A sphere's records are left alone, so the second part still writes.
    fn grown(rows: &mut [String]) {
        if rows.iter().any(|row| row.contains("SPHERICAL_SURFACE(")) {
            return;
        }
        for row in rows.iter_mut() {
            let Some(rest) = row.strip_prefix("CARTESIAN_POINT('',(") else { continue };
            let moved: Vec<String> = rest.trim_end_matches("))").split(',').map(|n| format!("{:.12}", n.parse::<f64>().unwrap() * 1.01)).collect();
            *row = format!("CARTESIAN_POINT('',({}))", moved.join(","));
        }
    }

    fn failed_hole(doc: &mut Document) -> solid_model::ItemId {
        let stock = doc.add(ShapeKind::Box);
        doc.set_position(stock, [0.; 3]);
        doc.hole(stock, 4., None, FacePick { point: [70., 10., 0.], normal: [0., 1., 0.] }).unwrap()
    }

    /// The document of a way, and whether its writer is the wrong one.
    pub fn way(name: &str) -> (Document, bool) {
        let mut doc = Document::new();
        match name {
            "a failed last feature" | "a failed last feature, and the part without it does not read back" => {
                failed_hole(&mut doc);
            }
            "a failed feature in the middle" => {
                let hole = failed_hole(&mut doc);
                doc.fillet(hole, 1., vec![[20., 0., 15.]]).unwrap();
            }
            "two failed features" => {
                let hole = failed_hole(&mut doc);
                doc.mirror_with_mode(hole, Plane3::Yz, 0., true, false).unwrap();
            }
            "a failed sketch, and a Cut whose tool waits for it" => {
                // review AB's M-seedfail.solid (2026-12-06), a copy
                doc = Document::open(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/export/seedfail.solid")).unwrap();
            }
            "a designer's part that does not read back" => corner_on_a_slanted_wall(&mut doc, true),
            "the changed lever, which reads back since step3" => {
                let lever = "../docs/notes/2026-12-04/by-hand-9/parts/lever-changed.solid";
                doc = Document::open(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(lever)).unwrap();
            }
            "an approximate body" => {
                // two chambers joined by a 2 mm neck, shelled: the all-flat stock takes the
                // kernel's mitred offset, which fails, so the body is built only approximately;
                // a Hole down through the floor and its Mirror (off the part, not a failure)
                // come after the Shell and leave its route alone (with the Hole before the
                // Shell the stock is curved and the Shell exact since shelldrop1)
                let outline = [[20., 0.], [20., 9.], [30., 9.], [30., 0.], [50., 0.], [50., 20.], [30., 20.], [30., 11.], [20., 11.], [20., 20.], [0., 20.]];
                let sketch = doc.add_sketch(Plane::Xy);
                doc.sketch_add(sketch, Outline::Path { start: [0., 0.], segments: outline.into_iter().map(|to| Segment::Line { to }).collect() }).unwrap();
                let stock = doc.extrude(sketch, 10.).unwrap();
                let entry = |x, y| FacePick { point: [x, y, 10.], normal: [0., 0., 1.] };
                let shell = doc.shell(stock, 2., Some(entry(12., 7.))).unwrap();
                let seed = doc.hole(shell, 2., None, FacePick { point: [7., 7., 2.], normal: [0., 0., 1.] }).unwrap();
                doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false).unwrap();
            }
            _ => {
                let block = doc.add(ShapeKind::Box);
                doc.set_position(block, [0.; 3]);
            }
        }
        (doc, name.contains("does not read back") && !name.starts_with("a designer's"))
    }

    /// The facade's cell "a boss 10 flush against a 10 degree wall R1" (kernel_fitted_edges.rs),
    /// with Y up: a plate 80 x 6 x 60 (y -3..3), a boss of radius 10 on its edge z = 30, 4 above
    /// it, cut by a wall through that edge at the plate's top leaning out 10 degrees, and the
    /// boss's foot inside the plate rounded R1 (with `fillet`).
    pub fn corner_on_a_slanted_wall(doc: &mut Document, fillet: bool) {
        let plate = doc.add(ShapeKind::Box);
        doc.set_shape(plate, Shape::Box { width: 80., height: 6., depth: 60. });
        doc.set_position(plate, [0.; 3]);
        let boss = doc.add(ShapeKind::Cylinder);
        doc.set_shape(boss, Shape::Cylinder { radius: 10., height: 10. });
        doc.set_position(boss, [0., 2., 30.]);
        let body = doc.combine(CombineMode::Union, &[plate, boss]).unwrap();
        let lean = 10f64.to_radians();
        let wall = doc.add(ShapeKind::Box);
        doc.set_shape(wall, Shape::Box { width: 200., height: 200., depth: 100. });
        doc.set_position(wall, [0., 3. + 50. * lean.sin(), 30. + 50. * lean.cos()]);
        doc.set_rotation(wall, [-10., 0., 0.]);
        let cut = doc.combine(CombineMode::Cut, &[body, wall]).unwrap();
        if fillet {
            doc.fillet(cut, 1., vec![[0., 3., 20.]]).unwrap();
        }
    }

    pub fn writer(wrong: bool) -> StepFile {
        if wrong { StepFile::deliberately_wrong(grown) } else { StepFile::default() }
    }

    /// The second part, which writes: a ball well clear of the first.
    pub fn beside(doc: &mut Document) {
        let ball = doc.add(ShapeKind::Sphere);
        doc.set_position(ball, [200., 0., 0.]);
    }

    /// The solids a STEP file names.
    pub fn solids(text: &str) -> Vec<String> {
        text.lines()
            .filter_map(|l| l.split_once("=MANIFOLD_SOLID_BREP('").or_else(|| l.split_once("=BREP_WITH_VOIDS('")))
            .map(|(_, rest)| rest.split('\'').next().unwrap().to_owned())
            .collect()
    }
}
