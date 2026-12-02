//! Import a Part 21 advanced B-rep on the kernel stack, then keep one self-contained source per solid.
mod flux;
mod geometry;
mod part21;
mod source;
mod topology;
mod units;

use geometry::{Explain, Geometry};
use makepad_csg_brep::kernel::Kernel;
use makepad_csg_brep_model::{
    guarded,
    ops::{new_kernel, Body},
    query, stack_size, tess, BrepError, CancelToken,
};
use part21::{Fields, File, Id, R};
use std::{collections::HashMap, sync::Arc};

#[derive(Clone)]
pub struct ImportedBody {
    text: Arc<str>,
    digest: [u8; 32],
    pub(crate) preview: Arc<makepad_csg_graph::TriMesh>,
    pub bounds: [crate::P3; 2],
    pub volume: f64,
    pub area: f64,
    pub faces: usize,
}
impl PartialEq for ImportedBody {
    fn eq(&self, other: &Self) -> bool {
        self.digest == other.digest && self.text == other.text
    }
}
impl std::fmt::Debug for ImportedBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImportedBody")
            .field("faces", &self.faces)
            .field("volume", &self.volume)
            .finish_non_exhaustive()
    }
}
impl ImportedBody {
    pub(super) fn records(&self, base: usize, name: &str) -> R<(Vec<String>, usize)> {
        let file = part21::parse(&self.text)?;
        let id = solids(&file).next().ok_or("Missing embedded solid")?;
        source::records(&file, id, base, name)?.ok_or_else(|| "Invalid embedded STEP source".into())
    }
    /// Only this single-solid source is persisted. The display preview and measurements are rebuilt.
    pub fn step(&self) -> &str {
        &self.text
    }
    pub fn from_step_source(text: &str) -> R<Self> {
        let mut imported = import_step(text)?;
        if imported.bodies.len() != 1 || !imported.omitted.is_empty() {
            return Err("An imported item must contain exactly one valid STEP solid".into());
        }
        Ok(imported.bodies.remove(0).1)
    }
    pub(super) fn register(
        &self,
        worker: &makepad_csg_brep_model::engine::Engine,
        owner: Option<u64>,
    ) -> makepad_csg_graph::Key {
        let mut hash = makepad_core_util::sha256::Sha256::new();
        hash.update(b"Solid/STEP/source/1");
        hash.update(&self.digest);
        if let Some(id) = owner {
            hash.update(&id.to_le_bytes())
        }
        let key = hash.finish();
        let text = self.text.clone();
        worker.register_source(
            key,
            Arc::new(move |k| {
                let mut build = || -> R<Body> {
                    let file = part21::parse(&text)?;
                    let mut roots = solids(&file);
                    let id = roots.next().ok_or("Embedded STEP contains no solid")?;
                    let contexts = representations(&file)?;
                    let g = geometry(&file, id, &contexts)?;
                    topology::build(k, &g, id, false).map(|(b, _)| b)
                };
                build().map_err(BrepError::Input)
            }),
        );
        key
    }
}

pub struct StepImport {
    pub bodies: Vec<(String, ImportedBody)>,
    pub omitted: Vec<String>,
}
fn solids(file: &File) -> impl Iterator<Item = Id> + '_ {
    file.rows
        .iter()
        .filter(|(_, r)| {
            r.iter().any(|(k, _)| {
                matches!(
                    k.as_str(),
                    "MANIFOLD_SOLID_BREP" | "BREP_WITH_VOIDS" | "FACETED_BREP"
                )
            })
        })
        .map(|(&id, _)| id)
}
fn representations(file: &File) -> R<HashMap<Id, Id>> {
    let mut result = HashMap::new();
    for (&id, row) in &file.rows {
        if row.iter().any(|(k, _)| {
            matches!(
                k.as_str(),
                "MAPPED_ITEM"
                    | "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION"
                    | "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION"
            )
        }) {
            return Err(format!("STEP entity #{id} places an assembly or mapped representation. Export its parts as individual solids."));
        }
        if let Some((_, a)) = row.iter().find(|(k, _)| {
            matches!(
                k.as_str(),
                "ADVANCED_BREP_SHAPE_REPRESENTATION"
                    | "MANIFOLD_SURFACE_SHAPE_REPRESENTATION"
                    | "SHAPE_REPRESENTATION"
                    | "FACETED_BREP_SHAPE_REPRESENTATION"
            )
        }) {
            let ctx = a.at(2)?.id()?;
            for i in a.at(1)?.ids()? {
                if result.insert(i, ctx).is_some_and(|v| v != ctx) {
                    return Err(format!(
                        "STEP item #{i} appears in conflicting representation contexts"
                    ));
                }
            }
        }
    }
    Ok(result)
}
fn geometry<'a>(file: &'a File, id: Id, contexts: &HashMap<Id, Id>) -> R<Geometry<'a>> {
    let ctx = contexts
        .get(&id)
        .ok_or_else(|| format!("solid #{id} has no representation and length unit"))?;
    let (mm, tol) = units::context(file, *ctx)?;
    Ok(Geometry { file, mm, tol })
}
fn prepare(
    k: &mut Kernel,
    file: &File,
    id: Id,
    name: &str,
    contexts: &HashMap<Id, Id>,
) -> R<ImportedBody> {
    let g = geometry(file, id, contexts)?;
    let (mut body, volume) = topology::build(k, &g, id, true)?;
    makepad_csg_brep_model::ops::check_solid(&body, "import").msg()?;
    let mut m = query::measure(k, &mut body).msg()?;
    (m.volume, m.area) = query::volume_area(k, &mut body, 1e-9).msg()?;
    if !m.solid || !m.volume.is_finite() || !(m.volume > 0. && m.area > 0.) {
        return Err("the boundary does not enclose a positive solid".into());
    }
    if !volume.is_finite() || (volume - m.volume).abs() > 1e-6 * volume.abs() {
        return Err(format!(
            "the file encloses {volume:.9} mm³ but the built solid measures {:.9} mm³",
            m.volume
        ));
    }
    let source = if g.mm == 1. {
        source::records(file, id, 0, name)?
    } else {
        None
    };
    let text: Arc<str> = match source {
        Some((rows, root)) => super::step::StepFile::from_source_rows(rows, root)?.into(),
        None => super::step::StepFile::source(k, &mut body, name)?.into(),
    };
    let mut mesh = tess::tessellate(
        k,
        &mut body,
        &tess::TessOptions {
            chord: super::recipe::CHORD,
            ..Default::default()
        },
    )
    .msg()?;
    mesh.mesh.tags = mesh.tri_face;
    let view = crate::display::exact_vertices(&mesh.mesh).msg()?;
    if view.lost_display_facets {
        return Err("the displayed boundary loses a face at this placement".into());
    }
    super::acceptance::surface(&view, m.volume, m.area, super::recipe::CHORD).msg()?;
    let mut hash = makepad_core_util::sha256::Sha256::new();
    hash.update(text.as_bytes());
    Ok(ImportedBody {
        text,
        digest: hash.finish(),
        volume: m.volume,
        area: m.area,
        faces: m.faces,
        bounds: [m.min, m.max],
        preview: Arc::new(mesh.mesh),
    })
}
/// Read each solid independently. A failed solid never replaces an existing document.
pub fn import_step(text: &str) -> R<StepImport> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("step-import".into())
            .stack_size(stack_size())
            .spawn_scoped(scope, || {
                let file = part21::parse(text)?;
                let contexts = representations(&file)?;
                let mut out = StepImport {
                    bodies: vec![],
                    omitted: vec![],
                };
                for (i, id) in solids(&file).enumerate() {
                    let row = file.row(id)?;
                    let name = row
                        .iter()
                        .find_map(|(_, args)| args.first()?.text().ok())
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .unwrap_or_else(|| format!("Solid {}", i + 1));
                    let result = guarded(stack_size(), &CancelToken::new(), None, || {
                        prepare(&mut new_kernel(), &file, id, &name, &contexts)
                            .map_err(BrepError::Input)
                    });
                    match result {
                        Ok(body) => out.bodies.push((name, body)),
                        Err(e) => out
                            .omitted
                            .push(format!("Solid {} '{name}' was left out: {e}", i + 1)),
                    }
                }
                if out.bodies.is_empty() {
                    if out.omitted.is_empty() {
                        Err("The STEP file contains no solid bodies. Export a closed solid.".into())
                    } else {
                        Err(out.omitted.join(". "))
                    }
                } else {
                    Ok(out)
                }
            })
            .map_err(|e| format!("Could not start STEP import: {e}"))?
            .join()
            .map_err(|_| "The STEP reader stopped unexpectedly".to_string())?
    })
}
