use super::*;

pub(super) fn step_suffix(path: &std::path::Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("step") || ext.eq_ignore_ascii_case("stp"))
}

pub(super) fn recorded(path: &std::path::Path, hint: &std::path::Path) -> Result<(solid_model::FileVersion, std::fs::File), String> {
    let verb = if step_suffix(hint) { "read" } else { "open" };
    solid_model::FileVersion::open_stream(path)
        .map_err(|e| format!("Could not {verb} {}. {e}", hint.display()))
}

pub(super) fn step_content(path: &std::path::Path, text: &str) -> bool {
    let mut first = text.trim_start_matches('\u{feff}').trim_ascii_start();
    while let Some(comment) = first.strip_prefix("/*") {
        let Some((_, rest)) = comment.split_once("*/") else { break };
        first = rest.trim_ascii_start();
    }
    if first.starts_with('{') { return false; }
    first.get(..12).is_some_and(|s| s.eq_ignore_ascii_case("ISO-10303-21")) || step_suffix(path)
}

pub(super) fn read(path: &std::path::Path, text: &str) -> Result<(Document, Vec<String>), String> {
    let started = std::time::Instant::now();
    let result = Document::from_step(text)
        .map_err(|e| format!("Could not import {}. {e}", path.display()))?;
    if std::env::var_os("SOLID_ENGINE_TRACE").is_some() {
        eprintln!(
            "[solid-import] bytes={} bodies={} time_ms={:.3}",
            text.len(),
            result.0.items().len(),
            started.elapsed().as_secs_f64() * 1000.
        );
    }
    Ok(result)
}

pub(super) fn cli_document(path: &std::path::Path) -> Result<Document, String> {
    let (file, _) = recorded(path, path)?;
    let text = file.text()?;
    if !step_content(path, text) {
        return Document::from_json(text).map_err(|e| format!("Could not open {}. {e}",path.display()));
    }
    let (doc, omitted) = read(path, text)?;
    for reason in omitted {
        eprintln!("{reason}")
    }
    Ok(doc)
}

impl App {
    pub(super) fn ask_import(&mut self, cx: &mut Cx) {
        self.s.preparing_stl = None;
        self.s.asked = Some(Asked::Import(self.s.doc.revision()));
        self.status(cx, "Choose a STEP file to import");
        cx.open_select_file_dialog(
            FileDialog::new()
                .set_title("Import STEP".into())
                .add_filter("STEP solid".into(), vec!["step".into(), "stp".into()]),
        );
    }
    pub(super) fn import_from(&mut self, cx: &mut Cx, path: PathBuf) {
        self.read_document(cx, path, false, None);
    }
    pub(super) fn finish_import(
        &mut self,
        cx: &mut Cx,
        doc: Document,
        path: PathBuf,
        omitted: Vec<String>,
    ) {
        let count = doc.items().len();
        let word = if count == 1 { "body" } else { "bodies" };
        let mut message = format!(
            "Imported {count} {word} from {}",
            path.file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
        );
        for reason in omitted {
            message.push_str(". ");
            message.push_str(&reason)
        }
        // Two solids of one product name are said once, as on any open (N-090).
        if let Some(note) = crate::file_commands::repeated_names_note(&doc) {
            message.push_str(". ");
            message.push_str(&note);
        }
        self.close_save_choices(cx);
        self.s.initial_link_target = None;
        self.s.path = None;
        self.s.disk_version = None;
        self.s.open_document = None;
        self.s.added.clear();
        self.s.clear_builds();
        self.s.selection.clear();
        self.s.doc = doc;
        self.ui
            .solid_viewport(cx, ids!(viewport))
            .reset_camera(cx, true, false);
        self.status(cx, &message);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{wait_for_file, widget_tree_without_a_window};
    use std::fs;

    #[test]
    fn import_panel_replies_keep_prior_edits_and_save_a_self_contained_native_document() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let dir = crate::tests::temp_place::TempPlace::new("import-panel");
        let source = dir.join("part.STP");
        let original = dir.join("original.solid");
        let saved = dir.join("imported.solid");
        let mut doc = Document::new();
        doc.add(ShapeKind::Box);
        doc.save(&original).unwrap();
        app.open_from(&mut cx, original.clone());
        wait_for_file(&mut cx, &mut app);
        let import = Command::Discard(Discard::Import);
        app.command(&mut cx, import);
        app.handle_actions(
            &mut cx,
            &[Box::new(FileDialogAction::FileCancelled {
                id: id!(dialog),
            })],
        );
        assert_eq!(
            app.ui.label(&cx, ids!(status)).text(),
            "STEP import cancelled"
        );
        app.read_document(&mut cx, source.clone(), true, None);
        wait_for_file(&mut cx, &mut app);
        assert_eq!(app.s.path.as_ref(), Some(&original));
        assert_eq!(app.s.doc.items(), doc.items());
        assert!(app
            .ui
            .label(&cx, ids!(status))
            .text()
            .contains("Could not read"));
        fs::write(&source, "ISO-10303-21;\nBROKEN").unwrap();
        app.open_from(&mut cx, source.clone());
        wait_for_file(&mut cx, &mut app);
        assert!(app
            .ui
            .label(&cx, ids!(status))
            .text()
            .contains("STEP line 2"));
        assert!(app.s.open_document.is_some() && app.s.disk_version.is_some());
        let bytes = include_str!("../../crates/engine/tests/step_fixtures/inch-tetrahedron.stp");
        fs::write(&source, bytes).unwrap();
        app.s.save_conflict = Some((original.clone(), Err("changed on disk".into())));
        app.command(&mut cx, import);
        // An edit between requesting the picker and receiving its reply needs fresh consent.
        app.s.doc.add(ShapeKind::Cylinder);
        app.handle_actions(
            &mut cx,
            &[Box::new(FileDialogAction::FileSelected {
                id: id!(dialog),
                paths: vec![source.clone()],
            })],
        );
        assert_eq!(app.s.confirm_discard, Some(Discard::Import));
        assert!(app.s.file.is_none() && app.s.doc.items().len() == 2);
        app.command(&mut cx, import);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Importing STEP ...");
        assert!(!app.command(&mut cx, Command::Add(ShapeKind::Sphere)));
        assert!(app.command(&mut cx, Command::Fit));
        wait_for_file(&mut cx, &mut app);
        assert!(
            app.s.path.is_none() && app.s.disk_version.is_none() && app.s.open_document.is_none()
        );
        assert!(app.s.save_conflict.is_none());
        assert!(app.s.doc.is_modified());
        assert_eq!(
            app.ui.label(&cx, ids!(status)).text(),
            "Imported 1 body from part.STP"
        );
        assert_eq!(app.s.doc.items()[0].name, "Gauge 'A' Ø😀");
        app.command(&mut cx, Command::SaveAs);
        app.handle_actions(
            &mut cx,
            &[Box::new(FileDialogAction::SaveFileSelected {
                id: id!(dialog),
                path: saved.clone(),
            })],
        );
        wait_for_file(&mut cx, &mut app);
        assert_eq!(fs::read_to_string(&source).unwrap(), bytes);
        fs::remove_file(source).unwrap();
        assert_eq!(Document::open(&saved).unwrap().items(), app.s.doc.items());
        assert_eq!(Document::open(&original).unwrap().items(), doc.items());
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
#[test]
fn open_and_cli_dispatch_on_the_contents_in_both_directions() {
    use crate::tests::{wait_for_file, widget_tree_without_a_window};
    let root = crate::tests::temp_place::TempPlace::new("content-format");
    std::fs::create_dir_all(&root).unwrap();
    for name in ["native-review.step", "native-review.STP"] {
        let path = root.join(name);
        let mut original = Document::new();
        original.add(ShapeKind::Box);
        std::fs::write(&path, format!("\u{feff}  \n{}", original.to_json())).unwrap();
        let loaded = cli_document(&path).unwrap();
        assert_eq!(loaded.items(), original.items());
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.read_document(&mut cx, path.clone(), true, None);
        wait_for_file(&mut cx,&mut app);
        assert_eq!(app.s.path.as_ref(), Some(&path));
        assert!(app.s.disk_version.is_some() && app.s.open_document.is_some());
    }
    for name in ["exchange.solid", "no-extension"] {
        let path = root.join(name);
        let source = include_str!("../../crates/engine/tests/step_fixtures/inch-tetrahedron.stp");
        std::fs::write(&path, format!("\u{feff}  /* producer */\n{source}")).unwrap();
        assert!(matches!(cli_document(&path).unwrap().items()[0].kind, solid_model::Kind::Imported(_)));
        let (mut cx, mut app) = widget_tree_without_a_window();
        let _other = disk::claim(&path, None, false).unwrap();
        app.open_from(&mut cx,path);
        wait_for_file(&mut cx,&mut app);
        assert!(app.s.is_modified() && app.s.path.is_none() && app.s.doc.items().len() == 1);
        assert!(app.s.open_document.is_none() && app.s.open_elsewhere.is_none());
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_renamed_native_file_keeps_the_lease_on_the_bytes_open_read() {
    use crate::disk::{self, OpenClaim};
    let root = crate::working_files::tests::Temp::new();
    let path = root.join("design.step");
    let alias = root.join("original.solid");
    Document::new().save(&path).unwrap();
    std::fs::hard_link(&path, &alias).unwrap();
    let registry = disk::Registry::current();
    let (version, input) = recorded(&path, &path).unwrap();
    assert!(!step_content(&path, version.text().unwrap()));

    // A second program replaces the pathname between format detection and the claim.
    let replacement = root.join("replacement");
    std::fs::write(&replacement, "different file").unwrap();
    std::fs::rename(replacement, &path).unwrap();
    let target = WriteMode::Replace.destination(&path).unwrap();
    let lease = disk::claim_opened(&registry, target, input, None, false).unwrap();
    assert!(matches!(lease, OpenClaim::Held(_)));
    assert!(matches!(disk::claim(&alias, None, false).unwrap(), OpenClaim::Elsewhere));
    assert!(matches!(disk::claim(&path, None, false).unwrap(), OpenClaim::Elsewhere));
    drop(lease);
    assert!(matches!(disk::claim(&alias, None, false).unwrap(), OpenClaim::Held(_)));
}
