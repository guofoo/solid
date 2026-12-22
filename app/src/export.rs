//! STL uses visible root meshes. STEP builds their exact recipes. Both publish through Save.

mod step;
#[cfg(test)]
mod revision_tests;

use super::State;
use makepad_widgets::makepad_platform::thread::SignalToUI;
use solid_engine::{Engine, Mesh, MeshEngine};
use solid_model::{CheckedOutput, Document, Item, WriteMode};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use solid_worker::Reply;
use std::sync::mpsc::TryRecvError;
use std::sync::Arc;

pub(super) const ROLL_FORWARD: &str = "Roll forward before exporting";

struct Export {
    bodies: Vec<(Arc<Mesh>, [[f64; 4]; 3])>,
    preview: bool,
    fallback: Vec<String>,
    omitted: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Format { Stl, Step }
impl Format {
    pub(super) fn extension(self) -> &'static str { match self { Self::Stl=>"stl", Self::Step=>"step" } }
    pub(super) fn label(self) -> &'static str { match self { Self::Stl=>"STL", Self::Step=>"STEP" } }
}

pub(super) struct EncodedExport {
    pub(super) format: Format,
    bytes: Vec<u8>,
    pub(super) bodies: usize,
    triangles: u32,
    preview: bool,
    fallback: Vec<String>,
    omitted: Vec<String>,
}

pub(super) struct PendingExport {
    format: Format,
    revision: u64,
    receive: Reply<Result<EncodedExport, String>>,
}

impl Export {
    /// Keep mesh references and placements together so an edit while encoding cannot mix revisions.
    fn from_document(
        doc: &Document,
        mut mesh: impl FnMut(&Item) -> Result<Arc<Mesh>, String>,
    ) -> Result<Self, String> {
        let mut bodies = Vec::new();
        let mut fallback = Vec::new();
        for root in doc.roots().into_iter().filter(|root| root.visible && root.is_body()) {
            let body = mesh(root)?;
            if !body.exact { fallback.push(root.name.clone()); }
            bodies.push((
                body,
                solid_engine::placement_matrix(root.position, root.rotation),
            ));
        }
        Ok(Self { bodies, preview: false, fallback, omitted: Vec::new() })
    }

    fn encode(self) -> Result<EncodedExport, String> {
        let meshes: Vec<_> = self
            .bodies
            .iter()
            .map(|(mesh, matrix)| (mesh.as_ref(), *matrix))
            .collect();
        let mut bytes = Vec::new();
        solid_engine::write_stl(&meshes, &mut bytes).map_err(|e| e.to_string())?;
        // The writer drops degenerate facets. Read the count it actually emitted.
        let triangles = u32::from_le_bytes(bytes[80..84].try_into().unwrap());
        Ok(EncodedExport {
            format: Format::Stl,
            bytes,
            preview: self.preview,
            fallback: self.fallback,
            omitted: self.omitted,
            bodies: meshes.len(),
            triangles,
        })
    }

    fn encode_in_background(self) -> Result<Reply<Result<EncodedExport, String>>, String> {
        spawn_encoder(Format::Stl, move || self.encode())
    }
}

fn spawn_encoder(format: Format, encode: impl FnOnce() -> Result<EncodedExport, String> + Send + 'static)
    -> Result<Reply<Result<EncodedExport, String>>, String> {
    let builder = match format {
        Format::Stl => std::thread::Builder::new().name("solid-stl".into()),
        Format::Step => std::thread::Builder::new().name("solid-step".into()).stack_size(32 * 1024 * 1024),
    };
    solid_worker::spawn_reply(builder, encode, SignalToUI::set_ui_signal)
        .map_err(|e| format!("Could not start {} export: {e}", format.label()))
}

impl EncodedExport {
    pub(super) fn body_count(&self) -> String {
        format!("{} {}{}", self.bodies, if self.bodies == 1 { "body" } else { "bodies" }, if self.preview { " (using preview geometry)" } else { "" })
    }

    pub(super) fn source_description(&self) -> String {
        let mut count = self.body_count();
        if !self.omitted.is_empty() { count.push_str(&format!(", without {} (failed)", self.omitted.join(", "))); }
        if self.preview || self.fallback.is_empty() { return count; }
        format!("{count}, mesh fallback for {} (these surfaces may be coarser than 0.05 mm)", self.fallback.join(", "))
    }

    pub(super) fn success(&self, path: &Path) -> String {
        if self.format == Format::Stl { return format!("Exported {} to {}", self.source_description(), path.display()); }
        let mut message = format!("Exported {} to {}", self.body_count(), path.display());
        // a STEP export names each feature it leaves out with its reason: "Fillet 1 (failed: why)"
        if !self.omitted.is_empty() { message.push_str(&format!(", without {}", self.omitted.join("; "))); }
        if !self.fallback.is_empty() { message.push_str(&format!(". Left out {}",self.fallback.join("; "))); }
        message
    }

    #[cfg(test)]
    pub(super) fn write(&self, path: &Path, document: Option<&Path>, mode: WriteMode) -> Result<(), String> {
        checked_output(path, document, self.format, mode)?.write(&self.bytes, crate::disk::exchange)
    }

    pub(super) fn publish(&self, destination: &CheckedOutput) -> Result<(), String> {
        destination.write(&self.bytes, crate::disk::exchange)
    }
}

fn checked_output(output: &Path, document: Option<&Path>, format: Format, mode: WriteMode) -> Result<CheckedOutput, String> {
    mode.check_output(output, |target, existing| {
        check_name(target, document, format)?;
        if existing.is_some_and(|file| file.has_document_signature()) { return Err(protected_document(format)); }
        Ok(())
    })
}

pub(super) fn chosen_output(path: PathBuf, document: Option<&Path>, format: Format) -> Result<CheckedOutput, String> {
    if path.extension().is_none() { check_output(&path, document, format)?; }
    let (output, mode) = crate::dialog_destination(path, format.extension());
    checked_output(&output, document, format, mode)
}

fn check_output(output: &Path, document: Option<&Path>, format: Format) -> Result<(), String> {
    check_name(output, document, format)?;
    if output.is_file() && Document::has_file_signature(output)
        .map_err(|e| format!("Could not check {}: {e}", output.display()))? {
        return Err(protected_document(format));
    }
    Ok(())
}

fn check_name(output: &Path, document: Option<&Path>, format: Format) -> Result<(), String> {
    let label=format.label();
    let solid_name = |p: &Path| p.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("solid"));
    if let Some(source) = document {
        if source == output || source.canonicalize().ok().zip(output.canonicalize().ok()).is_some_and(|(a, b)| a == b) {
            return Err(format!("The {label} output is the open document. Choose another file."));
        }
        #[cfg(unix)]
        if let (Ok(a), Ok(b)) = (source.metadata(), output.metadata()) {
            use std::os::unix::fs::MetadataExt;
            if (a.dev(), a.ino()) == (b.dev(), b.ino()) {
                return Err(format!("The {label} output is the open document. Choose another file."));
            }
        }
    }
    if solid_name(output) || output.canonicalize().is_ok_and(|p| solid_name(&p)) {
        return Err(protected_document(format));
    }
    Ok(())
}

fn protected_document(format: Format) -> String {
    let article = if format == Format::Stl { "an" } else { "a" };
    format!("Choose {article} {} output file. A .solid document cannot be replaced by an export.", format.label())
}

impl State {
    pub(super) fn export_view_refusal(&self) -> Option<&'static str> {
        if self.rollback.is_some() { return Some(ROLL_FORWARD); }
        let repair = self.repair_view?;
        let mut visible = self.doc.roots().into_iter().filter(|r| r.visible && r.is_body());
        (visible.next().map(|r| r.id) != Some(repair) || visible.next().is_some())
            .then_some("Select the whole part before exporting from a repair view")
    }

    #[cfg(test)]
    pub(super) fn prepare_stl(&mut self) -> Result<(), String> {
        self.prepare_export(Format::Stl)
    }

    pub(super) fn prepare_export(&mut self, format: Format) -> Result<(),String> {
        if let Some(reason) = self.export_view_refusal() { return Err(reason.into()); }
        if let Some(pending) = &self.preparing_stl {
            if pending.format != format { return Err(format!("Preparing {}",pending.format.label())); }
        } else {
            // A feature can commit while the picker is open, ahead of its first display mesh.
            // The build worker signals the window again when that mesh (or its failure) arrives.
            if format == Format::Stl && self.export_destination.is_some()
                && self.doc.roots().into_iter().any(|root| root.visible && root.is_body()
                    && !self.bodies.get(&root.id).is_some_and(|body| body.current)
                    && self.failure_text(root.id).is_none()) {
                return Ok(());
            }
            let receive = match format {
                Format::Stl => self.export_snapshot()?.encode_in_background()?,
                Format::Step => self.prepare_step()?,
            };
            self.preparing_stl = Some(PendingExport {
                revision: self.doc.revision(), format,
                receive,
            });
        }
        Ok(())
    }

    pub(super) fn prepared_stl(&mut self) -> Option<Result<EncodedExport, String>> {
        let pending = self.preparing_stl.as_ref()?;
        let result = match pending.receive.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(solid_worker::Exit::Stopped),
        };
        let format = pending.format;
        let revision = pending.revision;
        self.preparing_stl = None;
        let result = match result {
            Ok(result) => result,
            Err(exit) => return Some(Err(format!("The {} export {exit}", format.label()))),
        };
        if let Some(reason) = self.export_view_refusal() { return Some(Err(reason.into())); }
        if revision != self.doc.revision() {
            // The window stayed interactive while encoding. Present the current model to the picker.
            return self.prepare_export(format).err().map(Err);
        }
        Some(result)
    }

    fn export_snapshot(&self) -> Result<Export, String> {
        let mut snapshot = Export::from_document(&self.doc, |root| {
            if let Some(error) = self.failure_text(root.id).filter(|_| !self.history.has_body(root.id)) {
                if self.failed_input(root.id).is_some() { return Err(error); }
                return Err(format!("{} could not be built: {error}", root.name));
            }
            self.bodies
                .get(&root.id)
                .filter(|body| body.current)
                .map(|body| body.mesh.clone())
                .ok_or_else(|| format!("{} is still building", root.name))
        })?;
        snapshot.omitted = self.doc.roots().into_iter().filter(|r| r.visible)
            .filter_map(|r| self.history.parts.get(&r.id))
            .flat_map(|h| h.failed_items(&self.doc)).map(|i| i.name.clone()).collect();
        snapshot.preview = self.doc.roots().iter().any(|r| r.visible && self.root_builds.pending.contains(&r.id));
        Ok(snapshot)
    }
}

fn arguments(mut args: impl Iterator<Item=OsString>) -> Option<Result<(Format, PathBuf, PathBuf), String>> {
    let format = match args.next()?.to_str()? {
        "--export-stl" => Format::Stl,
        "--export-step" => Format::Step,
        _ => return None,
    };
    let ext = format.extension();
    Some(match (args.next(), args.next(), args.next()) {
        (Some(output), Some(document), None) => Ok((format, output.into(), document.into())),
        _ => Err(format!("Usage: solid --export-{ext} <out.{ext}> <document.solid>")),
    })
}

pub(super) fn suggested_name(path: Option<&Path>, format: Format) -> String {
    let name = path.and_then(Path::file_name).unwrap_or_else(|| "Untitled".as_ref());
    Path::new(name).with_extension(format.extension()).to_string_lossy().into_owned()
}

fn export_file((output, document): (PathBuf, PathBuf)) -> Result<String, String> {
    let checked = checked_output(&output, Some(&document), Format::Stl, WriteMode::Replace)?;
    let doc = crate::import::cli_document(&document)?;
    let mut engine = MeshEngine::new();
    let mut omitted = Vec::new();
    let mut snapshot = Export::from_document(&doc, |root| {
        let solid = doc.solid_of(root.id).unwrap_or_else(|| solid_engine::Solid::Invalid(format!("{} has no solid", root.name)));
        engine.build(&solid).or_else(|error| {
            let result = doc.build_history(root.id, &mut engine, &|| false);
            let history = result.as_ref().filter(|h| h.rows[&root.id].mesh.is_some())
                .ok_or_else(|| format!("{} could not be built: {error}", root.name))?;
            omitted.extend(history.failed_items(&doc).map(|i| i.name.clone()));
            Ok(history.rows[&root.id].mesh.clone().unwrap())
        })
    })?;
    snapshot.omitted = omitted;
    let stl = snapshot.encode()?;
    stl.publish(&checked)?;
    Ok(format!(
        "Exported {}, {} triangles to {}",
        stl.source_description(),
        stl.triangles,
        output.display()
    ))
}

pub(super) fn command_line() -> Option<i32> {
    let args = arguments(std::env::args_os().skip(1))?;
    let result = args.and_then(|(format,output,document)| {
        std::thread::Builder::new().stack_size(32 * 1024 * 1024)
            .spawn(move || match format {
                Format::Stl => export_file((output,document)),
                Format::Step => export_step(&output, &document, solid_engine::StepFile::default()),
            }).map_err(|e| e.to_string())?
            .join().map_err(|_| format!("{} export stopped before it finished", format.label()))?
    });
    match &result {
        Ok(message) => println!("{message}"),
        Err(error) => eprintln!("{}", error.replace(['\r', '\n'], " ")),
    }
    Some(exit_status(&result))
}

/// `--export-step`: the document's parts into `output`, written by `file`'s writer.
fn export_step(output: &Path, document: &Path, file: solid_engine::StepFile) -> Result<String, String> {
    let checked = checked_output(output, Some(document), Format::Step, WriteMode::Replace)?;
    let encoded = step::encode_step_into(file, &crate::import::cli_document(document)?, &Default::default(), Some(document))?;
    encoded.publish(&checked)?;
    Ok(encoded.success(output))
}

/// The command line's exit status for an export's outcome.
fn exit_status(result: &Result<String, String>) -> i32 {
    if result.is_ok() { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_model::{CombineMode, Shape, ShapeKind};

    /// step2, piece 5, and its words (review AE, findings 1 and 4): each way a part is left out
    /// or cut short (`step::left_out::WAYS`) x one part and two, through `--export-step`'s own
    /// path: the words, the exit status, the file. Where the writer is Solid's own, the window's
    /// Export (each part's history installed as the window holds it) says the same words.
    #[test]
    fn a_step_export_names_what_it_left_out_and_why_one_part_or_two() {
        use step::left_out::{beside, solids, way, writer, WAYS};
        let place = crate::tests::temp_place::TempPlace::new("step-left-out");
        std::fs::create_dir_all(&place).unwrap();
        let window = |doc: &Document, document: &Path, output: &Path| -> (i32, String) {
            let mut state = State::default();
            state.doc = doc.build_snapshot();
            state.path = Some(document.to_owned());
            let roots: Vec<_> = state.doc.roots().into_iter().filter(|r| r.visible && r.is_body()).map(|r| r.id).collect();
            for root in roots {
                let history = state.doc.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
                let Some(mesh) = history.rows[&root].mesh.clone() else { continue };
                let document = state.doc.revision();
                state.install_history(crate::history::EvaluatedPart {
                    root, revision: 0, document, history, view: Some(Arc::new(crate::view_mesh(&mesh))),
                });
            }
            match state.prepare_step().unwrap().recv().unwrap().unwrap() {
                Ok(file) => (0, file.success(output)),
                Err(words) => (1, words),
            }
        };
        let (mut seen, mut differ) = (Vec::new(), Vec::new());
        for (row, name) in WAYS.iter().enumerate() {
            for parts in [1, 2] {
                let (mut doc, wrong) = way(name);
                if parts == 2 {
                    beside(&mut doc);
                }
                let document = place.join(format!("way{row}-{parts}.solid"));
                doc.save(&document).unwrap();
                let output = place.join(format!("way{row}-{parts}.step"));
                let result = export_step(&output, &document, writer(wrong));
                let words = match &result { Ok(w) | Err(w) => w.replace(&place.display().to_string(), "<place>") };
                let file = std::fs::read_to_string(&output).ok().map(|t| solids(&t));
                println!("{name} | {parts} | {} | {words} | {file:?}", exit_status(&result));
                if !wrong {
                    let (status, said) = window(&doc, &document, &output);
                    let said = said.replace(&place.display().to_string(), "<place>");
                    if (status, &said) != (exit_status(&result), &words) {
                        differ.push(format!("{name}, {parts} part(s): the window said {status} | {said}"));
                    }
                }
                seen.push((name.to_string(), parts, exit_status(&result), words, file));
            }
        }
        // What each cell is held to: the exit status, the words, the solids in the file.
        const HOLE: &str = "Hole 1 (failed: The hole axis no longer meets the body.)";
        const MIRROR: &str = "Mirror 1 (failed: Hole 1 failed, so there is no feature to repeat)";
        const SEEDFAIL: &str = "Hole 1 (failed: the top of Extrude 2 is gone. The saved pick needs a replacement.); \
            Mirror 1 (failed: Hole 1 failed, so there is no feature to repeat); \
            Sketch 5 (failed: the side of Extrude 1 along Line 3 is gone.); \
            Cut 3 (failed: its tool Extrude 5 waits for Sketch 5, which failed)";
        // the neck's Shell on its all-flat stock fails the kernel's mitred offset and is built
        // from triangles; the Hole and Mirror 1 after it do not fail (since main's c25a5326),
        // so the part is left out as approximate alone, for the Shell's reason
        const SHELL: &str = "Part 1: approximate: the exact kernel could not offset the shell walls inward by 2 mm";
        const GROWN: &str = "it read back from STEP as another body (24727.224000 mm³ where the body measures 24000.000000 mm³). Nothing of it was written";
        // step3: the corner's side-face cut lies up to 2.5e-5 mm off the fillet (kept fault 7)
        const CORNER: &str = "Part 1: it would not read back from STEP (Solid 1 'corner' was left out: \
            face #424: a boundary edge lies off its surface). Nothing of it was written";
        for (row, (name, parts, status, words, file)) in seen.iter().enumerate() {
            let stem = format!("way{}-{parts}", row / 2);
            let to = format!("<place>/{stem}.step");
            let solids = |n: usize| Some(vec![stem.clone(); n]);
            let bodies = if *parts == 1 { "1 body" } else { "2 bodies" };
            let left_out = |why: String| match parts {
                1 => (1, format!("No exact bodies to export. Left out {why}"), None),
                _ => (0, format!("Exported 1 body to {to}. Left out {why}"), solids(1)),
            };
            let expected = match row / 2 {
                0 | 1 => (0, format!("Exported {bodies} to {to}, without {HOLE}"), solids(*parts)),
                2 => (0, format!("Exported {bodies} to {to}, without {HOLE}; {MIRROR}"), solids(*parts)),
                3 => (0, format!("Exported {bodies} to {to}, without {SEEDFAIL}"), solids(*parts)),
                4 => left_out(SHELL.to_owned()),
                5 => left_out(format!("Part 1: {GROWN}")),
                6 => left_out(format!("Part 1: Hole 1 failed: The hole axis no longer meets the body. The part without Hole 1 could not be written either: {GROWN}")),
                7 => left_out(CORNER.replace("'corner'", &format!("'{stem}'"))),
                // the changed lever, written whole since step3 (before: left out, face #831)
                _ => (0, format!("Exported {bodies} to {to}"), solids(*parts)),
            };
            if (*status, words.clone(), file.clone()) != expected {
                differ.push(format!("{name}, {parts} part(s): {status} | {words} | {file:?}\n  expected {expected:?}"));
            }
        }
        println!("{} of {} cells differ", differ.len(), seen.len());
        assert!(differ.is_empty(), "{} of {} cells differ:\n{}", differ.len(), seen.len(), differ.join("\n"));
    }

    #[test]
    fn export_preserves_source_aliases_and_other_solid_documents() {
        let dir = crate::tests::temp_place::TempPlace::new("export-guard");
        let source = dir.join("source.data");
        Document::new().save(&source).unwrap();
        let original = std::fs::read(&source).unwrap();
        let alias = dir.join("alias.stl");
        std::fs::hard_link(&source, &alias).unwrap();
        let other = dir.join("other.SoLiD");
        std::fs::write(&other, &original).unwrap();
        let disguised = dir.join("other.stl");
        std::fs::write(&disguised, &original).unwrap();
        for output in [&source, &alias, &other, &disguised] {
            assert!(export_file((output.clone(), source.clone())).is_err());
            assert_eq!(std::fs::read(output).unwrap(), original);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn export_replacement_respects_permissions_and_relative_symlinks() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = crate::tests::temp_place::TempPlace::new("export-mode");
        let target = dir.join("private.stl");
        let alias = dir.join("alias.stl");
        std::fs::write(&target, b"old mesh").unwrap();
        symlink("private.stl", &alias).unwrap();
        let stl = State::default().export_snapshot().unwrap().encode().unwrap();

        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o444)).unwrap();
        let refused = stl.write(&target, None, WriteMode::Replace);
        let old = std::fs::read(&target).unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
        stl.write(&target, None, WriteMode::Replace).unwrap();
        let mode = target.metadata().unwrap().permissions().mode() & 0o7777;
        std::fs::write(&target, b"previous").unwrap();
        stl.write(&alias, None, WriteMode::Replace).unwrap();
        let link = std::fs::read_link(&alias).ok();
        let bytes = std::fs::read(&target).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(refused, Err("private.stl is read-only".into()));
        assert_eq!(old, b"old mesh");
        assert_eq!(mode, 0o600);
        assert_eq!(link.as_deref(), Some(Path::new("private.stl")));
        assert_eq!(bytes, stl.bytes);
    }

    #[cfg(unix)]
    #[test]
    fn export_refuses_a_dangling_link_to_a_document_name() {
        let dir = crate::tests::temp_place::TempPlace::new("export-dangling");
        let alias = dir.join("alias.stl");
        std::os::unix::fs::symlink("missing.solid", &alias).unwrap();
        let stl = State::default().export_snapshot().unwrap().encode().unwrap();
        let result = stl.write(&alias, None, WriteMode::Replace);
        let intact = alias.is_symlink() && !dir.join("missing.solid").exists();
        std::fs::remove_dir_all(dir).unwrap();
        assert!(result.unwrap_err().contains("Choose an STL output file"));
        assert!(intact);
    }

    #[test]
    fn exporting_a_settled_fallback_reports_its_name_and_possible_chord_loss() {
        use makepad_widgets::*;
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Cylinder);
        let job = app.s.next_job().unwrap();
        app.s.accept_body(id, MeshEngine::mesh_only().build(&job.bodies[0].1));
        app.s.root_builds.finish(id);
        let stl = app.s.export_snapshot().unwrap().encode().unwrap();
        let place = crate::tests::temp_place::TempPlace::new("stl-fallback"); let path = place.join("stl-fallback.stl");
        app.export_to(&mut cx, path.clone(), stl);
        crate::tests::wait_for_file(&mut cx, &mut app);
        std::fs::remove_file(path).unwrap();
        let status = app.ui.label(&cx, ids!(status)).text();
        assert!(status.contains("mesh fallback for Cylinder 1") && status.contains("0.05 mm"), "{status}");
    }

    #[test]
    fn an_export_started_during_refinement_keeps_and_identifies_the_preview() {
        let mut state = State::default();
        let id = state.doc.add(ShapeKind::Cylinder);
        let job = state.next_job().unwrap();
        let solid = &job.bodies[0].1;
        state.root_builds.mark_pending(&job, true);
        state.accept_body(id, MeshEngine::mesh_only().build(solid));
        let snapshot = state.export_snapshot().unwrap();
        assert!(state.measure(state.doc.item(id).unwrap()).contains("checking exact geometry"));
        state.accept_body(id, MeshEngine::new().build(solid));
        state.root_builds.finish(id);
        assert!(!state.measure(state.doc.item(id).unwrap()).contains("checking exact geometry"));
        assert_eq!(snapshot.encode().unwrap().body_count(), "1 body (using preview geometry)");
        assert_eq!(state.export_snapshot().unwrap().encode().unwrap().body_count(), "1 body");
    }

    #[test]
    fn a_loose_sketch_never_counts_as_an_exported_body() {
        let mut s = State::default();
        s.doc.add_sketch(solid_engine::Plane::Xy);
        assert_eq!(s.export_snapshot().unwrap().encode().unwrap().bodies, 0);
    }

    #[test]
    fn replacing_an_existing_export_publishes_the_complete_file_in_one_rename() {
        let dir = crate::tests::temp_place::TempPlace::new("stl-replace");
        let path = dir.join("part.stl");
        let old = dir.join("previous");
        std::fs::write(&path, b"old bytes").unwrap();
        std::fs::hard_link(&path, &old).unwrap();
        let stl = State::default().export_snapshot().unwrap().encode().unwrap();
        stl.write(&path, None, WriteMode::Replace).unwrap();
        assert_eq!(std::fs::read(path).unwrap(), stl.bytes);
        assert_eq!(std::fs::read(old).unwrap(), b"old bytes");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_resized_primitive_keeps_its_preview_but_export_waits_for_the_new_mesh() {
        let mut s = State::default();
        let id = s.doc.add(ShapeKind::Box);
        let mut engine = MeshEngine::new();
        let job = s.next_job().unwrap();
        s.accept_body(id, engine.build(&job.bodies[0].1));
        s.doc.set_shape(
            id,
            Shape::Box {
                width: 7.0,
                height: 5.0,
                depth: 3.0,
            },
        );
        let job = s.next_job().unwrap();
        assert!(s.bodies.contains_key(&id));
        assert_eq!(s.export_snapshot().err().unwrap(), "Box 1 is still building");
        s.accept_body(id, engine.build(&job.bodies[0].1));
        assert_eq!(s.export_snapshot().unwrap().encode().unwrap().triangles, 12);
    }

    #[test]
    fn the_export_command_requires_exactly_an_output_and_a_document_and_leaves_normal_launches_alone() {
        let parse = |args: &str| arguments(args.split_whitespace().map(OsString::from));
        for args in ["", "--remote part.solid", "part.solid"] {
            assert_eq!(parse(args), None);
        }
        assert_eq!(
            parse("--export-stl hole.stl plate.solid"),
            Some(Ok((Format::Stl,"hole.stl".into(), "plate.solid".into())))
        );
        for args in [
            "--export-stl",
            "--export-stl out.stl",
            "--export-stl out.stl in.solid extra",
        ] {
            assert!(parse(args).unwrap().is_err(), "{args}");
        }
        assert_eq!(parse("--export-step out.step in.solid"),
            Some(Ok((Format::Step, "out.step".into(), "in.solid".into()))));
        for args in ["--export-step", "--export-step out.step", "--export-step out.step in.solid extra"] {
            assert!(parse(args).unwrap().is_err());
        }
        assert_eq!(suggested_name(Some(Path::new("a.b.solid")),Format::Step),"a.b.step");
        assert_eq!(suggested_name(None,Format::Stl), "Untitled.stl");
        assert_eq!(
            suggested_name(Some(Path::new("parts/plate.rev2.solid")),Format::Stl),
            "plate.rev2.stl"
        );
    }

    #[test]
    fn only_a_visible_root_that_is_building_or_failed_prevents_export() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Box);
        let root = s.doc.combine(CombineMode::Intersect, &[a, b]).unwrap();
        assert_eq!(s.export_snapshot().err().unwrap(), "Intersect 1 is still building");
        let mut engine = MeshEngine::new();
        let failure = engine.build(&s.doc.solid_of(root).unwrap());
        let reason = failure.as_ref().unwrap_err().to_string();
        s.accept_body(root, failure);
        assert_eq!(
            s.export_snapshot().err().unwrap(),
            format!("Intersect 1 could not be built: {reason}")
        );
        s.set_visible(root, false);
        assert_eq!(s.export_snapshot().unwrap().encode().unwrap().bodies, 0);
        let ready = s.doc.add(ShapeKind::Box);
        s.accept_body(ready, engine.build(&s.doc.solid_of(ready).unwrap()));
        let stl = s.export_snapshot().unwrap().encode().unwrap();
        assert_eq!((stl.bodies, stl.triangles), (1, 12));
    }

    #[test]
    fn the_exported_four_hole_plate_has_placed_bounds_of_forty_by_five_by_thirty() {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        s.doc.set_shape(
            plate,
            Shape::Box {
                width: 40.0,
                height: 5.0,
                depth: 30.0,
            },
        );
        s.doc.set_position(plate, [0.0, 2.5, 0.0]);
        let mut ids = vec![plate];
        for (x, z) in [(-12.0, -8.0), (-12.0, 8.0), (12.0, -8.0), (12.0, 8.0)] {
            let tool = s.doc.add(ShapeKind::Cylinder);
            s.doc.set_shape(
                tool,
                Shape::Cylinder {
                    radius: 3.0,
                    height: 10.0,
                },
            );
            s.doc.set_position(tool, [x, 2.5, z]);
            ids.push(tool);
        }
        let cut = s.doc.combine(CombineMode::Cut, &ids).unwrap();
        s.doc.set_position(cut, [10.0, 7.0, 4.0]);
        s.doc.set_rotation(cut, [0.0, 180.0, 0.0]);
        let hidden = s.doc.add(ShapeKind::Box);
        s.doc.set_visible(hidden, false);
        let mut engine = MeshEngine::new();
        let mut previous = None;
        for radius in [3.0, 4.0] {
            s.doc.set_shape(ids[1], Shape::Cylinder { radius, height: 10.0 });
            s.accept_body(cut, engine.build(&s.doc.solid_of(cut).unwrap()));
            let stl = s.export_snapshot().unwrap().encode().unwrap();
            let count = u32::from_le_bytes(stl.bytes[80..84].try_into().unwrap());
            assert_eq!(stl.bodies, 1);
            assert_eq!(stl.triangles, count);
            assert!(count > 12);
            assert_eq!(stl.bytes.len(), 84 + 50 * count as usize);
            let mut min = [f32::INFINITY; 3];
            let mut max = [f32::NEG_INFINITY; 3];
            for facet in stl.bytes[84..].chunks_exact(50) {
                for vertex in facet[12..48].chunks_exact(12) {
                    for (i, coordinate) in vertex.chunks_exact(4).enumerate() {
                        let v = f32::from_le_bytes(coordinate.try_into().unwrap());
                        min[i] = min[i].min(v);
                        max[i] = max[i].max(v);
                    }
                }
            }
            assert_eq!(min, [-10.0, 7.0, -11.0]);
            assert_eq!(max, [30.0, 12.0, 19.0]);
            assert_ne!(previous.as_ref(), Some(&stl.bytes));
            previous = Some(stl.bytes);
        }
    }
}

#[cfg(test)]
#[test]
fn an_export_worker_error_preserves_a_discard_warning_through_status_hover_and_timer_events() {
    use crate::*;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    let quit = Command::Discard(Discard::Quit);
    assert!(!app.command(&mut cx, quit));
    let (send, receive) = std::sync::mpsc::channel();
    app.s.preparing_stl = Some(PendingExport { revision: app.s.doc.revision(), receive, format: Format::Stl });
    send.send(Ok(Err("encoding failed".into()))).unwrap();
    app.show_export_dialog_when_ready(&mut cx);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "encoding failed");
    let window_id = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
    app.handle_event(&mut cx, &Event::MouseMove(MouseMoveEvent {
        window_id, abs: dvec2(600., 300.), lock_delta: Default::default(), modifiers: Default::default(),
        handled: Default::default(), time: 0.,
    }));
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileCancelled { id: id!(dialog) })]);
    app.handle_event(&mut cx, &Event::ClearHover);
    app.handle_event(&mut cx, &Event::Timer(TimerEvent { timer_id: 123, time: None }));
    assert!(app.command(&mut cx, quit));
}

#[cfg(test)]
#[test]
fn the_recovered_root_measure_and_stl_use_the_same_mesh_on_undo_redo_and_reopen() {
    use super::*;
    use solid_model::ShapeKind;
    let mut s = State::default();
    let b = s.doc.add(ShapeKind::Box);
    let h = s
        .doc
        .hole(
            b,
            3.,
            None,
            solid_engine::FacePick {
                point: [0., 10., 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap();
    let f = s.doc.fillet(h, 1., vec![]).unwrap();
    let miss = solid_engine::FacePick {
        point: [100., 10., 0.],
        normal: [0., 1., 0.],
    };
    s.doc.set_hole_pick(h, miss);
    let file = s.doc.to_json();
    for transition in 0..3 {
        if transition == 1 {
            assert!(s.doc.undo());
            s.next_job();
            assert!(s.history.parts.is_empty());
            let good = MeshEngine::new()
                .build(&s.doc.tagged_solid_of(f).unwrap())
                .unwrap();
            s.accept_body(f, Ok(good));
            assert!(s.export_snapshot().unwrap().omitted.is_empty());
            assert!(s.doc.redo());
        } else if transition == 2 {
            s = State::default();
            s.doc = Document::from_json(&file).unwrap();
        }
        s.next_job();
        let history = s
            .doc
            .build_history(f, &mut MeshEngine::new(), &|| false)
            .unwrap();
        let shown = history.rows[&f].mesh.clone().unwrap();
        let view = Some(Arc::new(view_mesh(&shown)));
        s.install_history(history::EvaluatedPart {
            revision: s.root_builds.revision,
            document: s.doc.revision(),
            root: f,
            history,
            view,
        });
        assert_eq!(
            s.health(&s.marked_rows(), Default::default()),
            ["Hole 1 failed and is left out. Every other feature of Part 1 is built"]
        );
        let snap = s.export_snapshot().unwrap();
        assert!(Arc::ptr_eq(&shown, &snap.bodies[0].0));
        let stl = snap.encode().unwrap();
        assert!(stl.source_description().contains("without Hole 1 (failed)"));
        assert_eq!(
            s.measure(s.doc.item(f).unwrap()),
            mass_properties::BodyMeasures::from_mesh(&shown, s.doc.sketch_miss(f)).size_and_volume()
        );
        assert_eq!(s.doc.to_json(), file);
    }
}
