//! A native file contains the authored STEP, not an evaluated boundary.
use super::{part21::*, placements, solids, source, ImportedBody};
use std::sync::{Arc, OnceLock};

#[derive(Clone)]
pub struct EmbeddedStep {
    text: Arc<str>,
    faces: usize,
    extent: [crate::P3; 2],
    built: Arc<OnceLock<R<ImportedBody>>>,
}

impl std::fmt::Debug for EmbeddedStep {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmbeddedStep")
            .field("faces", &self.faces)
            .finish()
    }
}
impl PartialEq for EmbeddedStep {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.text, &other.text) || self.text == other.text
    }
}
impl From<ImportedBody> for EmbeddedStep {
    fn from(body: ImportedBody) -> Self {
        Self {
            text: body.source_text().clone(),
            faces: body.faces,
            extent: body.bounds(),
            built: Arc::new(OnceLock::from(Ok(body))),
        }
    }
}
impl EmbeddedStep {
    pub fn read(text: &str) -> R<Self> {
        let file = parse(text)?;
        let items = placements::instances(&file)?;
        if !items.omitted.is_empty() {
            return Err(format!("Cannot open the embedded STEP without losing content. {}", items.omitted.join(". ")));
        }
        let mut roots = solids(&file);
        let id = roots.next().ok_or("Missing embedded STEP solid")?;
        if roots.next().is_some()
            || file.has(id, "FACETED_BREP")
            || items.bodies.len() != 1
        {
            return Err("An imported item must contain exactly one advanced STEP solid".into());
        }
        let mut faces = 0;
        let mut extent = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
        let mut closed = false;
        for row in source::reachable(&file, id)? {
            if file.has(row, "OPEN_SHELL") {
                return Err("An imported solid needs a closed shell".into());
            }
            closed |= file.has(row, "CLOSED_SHELL");
            faces += usize::from(file.has(row, "ADVANCED_FACE"));
            if let Ok(args) = file.fields(row, "CARTESIAN_POINT") {
                if let [x, y, z] = args.at(1)?.nums()?.as_slice() {
                    for (axis, n) in [*x, *y, *z].into_iter().enumerate() {
                        extent[0][axis] = extent[0][axis].min(n);
                        extent[1][axis] = extent[1][axis].max(n);
                    }
                }
            }
        }
        if !closed || faces == 0 || !extent.iter().flatten().all(|n| n.is_finite()) {
            return Err("An imported solid needs a closed shell with faces and coordinates".into());
        }
        Ok(Self {
            text: text.into(),
            faces,
            extent,
            built: Default::default(),
        })
    }
    pub fn step(&self) -> &str {
        &self.text
    }
    pub fn face_count(&self) -> usize {
        self.faces
    }
    pub fn known_volume(&self) -> Option<f64> {
        self.built.get()?.as_ref().ok().map(ImportedBody::volume)
    }
    pub fn bounds(&self) -> [crate::P3; 2] {
        self.built
            .get()
            .and_then(|r| r.as_ref().ok())
            .map_or(self.extent, ImportedBody::bounds)
    }
    pub(crate) fn body(&self) -> R<&ImportedBody> {
        self.built
            .get_or_init(|| ImportedBody::from_step_source(&self.text))
            .as_ref()
            .map_err(Clone::clone)
    }
}
