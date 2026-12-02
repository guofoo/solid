use super::*;

pub(super) fn is_step(path: &std::path::Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("step") || ext.eq_ignore_ascii_case("stp"))
}

fn read(path: &std::path::Path) -> Result<(Document, Vec<String>), String> {
    let started = std::time::Instant::now();
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    let result = Document::from_step(&text).map_err(|e| format!("Could not import {}. {e}", path.display()))?;
    if std::env::var_os("SOLID_ENGINE_TRACE").is_some() {
        eprintln!("[solid-import] bytes={} bodies={} time_ms={:.3}", text.len(), result.0.items().len(), started.elapsed().as_secs_f64()*1000.);
    }
    Ok(result)
}

pub(super) fn cli_document(path: &std::path::Path) -> Result<Document, String> {
    if !is_step(path) {
        return Document::open(path);
    }
    let (doc, omitted) = read(path)?;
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
        self.start_file(cx, path, FileOperation::Import, |path| {
            let (doc, omitted) = read(path)?;
            Ok(FileResult::Imported(doc, omitted))
        });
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
