//! Import a Part 21 advanced B-rep on the kernel stack, then keep one self-contained source per solid.
mod embedded;
pub use embedded::EmbeddedStep;
mod flux;
mod geometry;
mod occurrence;
mod part21;
mod pcurve;
mod placements;
mod source;
mod spline_form;
mod swept;
mod topology;
mod units;

use geometry::{Explain, Frame};
use makepad_csg_brep::{
    kernel::Kernel, query::api_queries::brep_bounding_box, topology::brep::p1::faces,
};
use makepad_csg_brep_model::{
    guarded,
    ops::{new_kernel, Body},
    query, stack_size, tess, BrepError, CancelToken,
};
use part21::{File, Id, R};
use std::sync::Arc;

#[derive(Clone)]
pub struct ImportedBody {
    text: Arc<str>,
    digest: [u8; 32],
    placement: Option<Arc<occurrence::Occurrence>>,
    unverified_trims: Arc<[(Id, Id, Id)]>,
    preview: Arc<makepad_csg_graph::TriMesh>,
    bounds: [crate::P3; 2],
    volume: f64,
    area: f64,
    faces: usize,
}
impl PartialEq for ImportedBody {
    fn eq(&self, other: &Self) -> bool {
        if self.placement.as_ref().map(|p| p.matrix) == other.placement.as_ref().map(|p| p.matrix) {
            return self.digest == other.digest && self.text == other.text;
        }
        self.step() == other.step()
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
    pub fn volume(&self) -> f64 {
        self.volume
    }
    pub fn area(&self) -> f64 {
        self.area
    }
    pub fn face_count(&self) -> usize {
        self.faces
    }
    pub fn bounds(&self) -> [crate::P3; 2] {
        self.placement.as_ref().map_or(self.bounds, |p| p.bounds)
    }
    fn source_text(&self) -> &Arc<str> {
        self.placement.as_ref().map_or(&self.text, |p| p.text())
    }

    pub(super) fn records(&self, base: usize, name: &str) -> R<(Vec<String>, usize)> {
        let file = part21::parse(self.step())?;
        let id = solids(&file).next().ok_or("Missing embedded solid")?;
        source::records(&file, id, base, name)?.ok_or_else(|| "Invalid embedded STEP source".into())
    }
    /// Only this single-solid source is persisted. The display preview and measurements are rebuilt.
    pub fn step(&self) -> &str {
        self.source_text()
    }
    pub fn from_step_source(text: &str) -> R<Self> {
        let mut imported = import_step(text)?;
        if !imported.omitted.is_empty() {
            return Err(imported.omitted.join(". "));
        }
        if imported.bodies.len() != 1 {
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
        let placement = self.placement.as_ref().map(|p| p.matrix);
        if let Some(matrix) = placement {
            hash.update(b"rigid placement");
            for v in matrix.into_iter().flatten() { hash.update(&v.to_le_bytes()); }
        }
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
                    let root = placements::instances(&file)?.bodies
                        .into_iter()
                        .next()
                        .ok_or("Missing embedded representation")?;
                    let g = placements::geometry(&file, root.context)?;
                    let (mut body, _) = topology::build(k, &g, id, false)?;
                    if let Some(matrix) = placement {
                        makepad_csg_brep_model::ops::place_frame(k, &mut body, matrix.map(|a| a[3]), matrix.map(|a| a[0]), matrix.map(|a| a[1])).msg()?;
                    }
                    Ok(body)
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
    /// Diagnostics for accepted solids whose file omitted information.
    pub notes: Vec<String>,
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
fn prepare(
    k: &mut Kernel,
    file: &File,
    id: Id,
    name: &str,
    instance: &placements::Instance,
) -> R<ImportedBody> {
    let frame = instance.frame.clone()?;
    let g = placements::geometry(file, instance.context)?;
    if file.has(id, "FACETED_BREP") {
        return Err(
            "the file contains facets. Export this part as an advanced B-rep solid.".into(),
        );
    }
    let (mut body, (volume, area)) = topology::build(k, &g, id, true)?;
    if frame != Frame::IDENTITY {
        let xyz = |v: makepad_csg_brep::math::Vec3| [v.x, v.y, v.z];
        makepad_csg_brep_model::ops::place_frame(
            k,
            &mut body,
            xyz(frame.o),
            xyz(frame.x),
            xyz(frame.y),
        )
        .msg()?;
    }
    makepad_csg_brep_model::ops::check_solid(&body, "import").msg()?;
    let (built_volume, built_area) = query::volume_area(k, &mut body, 1e-9).msg()?;
    let face_count = faces(&body, None).msg()?.len();
    if ![built_volume, built_area]
        .iter()
        .all(|&n| n.is_finite() && n > 0.)
    {
        return Err("the boundary does not enclose a positive solid".into());
    }
    if !volume.is_finite() || (volume - built_volume).abs() > 1e-6 * volume.abs() {
        return Err(format!(
            "the file encloses {volume:.9} mm³ but the built solid measures {:.9} mm³",
            built_volume
        ));
    }
    if !area.is_finite() || (area - built_area).abs() > 1e-6 * area.abs() {
        return Err(format!(
            "the file has {area:.9} mm² of surface but the built solid measures {:.9} mm²",
            built_area
        ));
    }
    let source = if g.mm == 1. && g.angle == 1. && frame == Frame::IDENTITY {
        source::records(file, id, 0, name)?
    } else {
        source::reachable(file, id)?;
        None
    };
    let text: Arc<str> = match source {
        Some((rows, root)) => super::step::StepFile::from_source_rows(rows, root)?.into(),
        None => {
            // A converted placement, unit or support uses the writer's native geometry.
            // Exercise precisely the source that a subsequent native Open will rebuild.
            let text = super::step::StepFile::source(k, &mut body, name)?;
            let canonical = part21::parse(&text)?;
            let root = placements::instances(&canonical)?.bodies
                .into_iter()
                .next()
                .ok_or("Missing normalized solid")?;
            let metric = placements::geometry(&canonical, root.context)?;
            let (mut restored, (enclosed, surface_area)) =
                topology::build(k, &metric, root.id, true)?;
            let (v, a) = query::volume_area(k, &mut restored, 1e-9).msg()?;
            let agrees = |left: f64, right: f64| (left - right).abs() <= right.abs() * 1e-6;
            if !agrees(v, volume)
                || !agrees(enclosed, volume)
                || !agrees(surface_area, area)
                || !agrees(a, built_area)
                || faces(&restored, None).msg()?.len() != face_count
            {
                return Err("converting this part to millimetre STEP changes its boundary or mass properties. Export it as an advanced B-rep in millimetres.".into());
            }
            body = restored;
            text.into()
        }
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
    super::acceptance::surface(&view, built_volume, built_area, super::recipe::CHORD).msg()?;
    let bbox = brep_bounding_box(k, &mut body, true).msg()?;
    let bounds = [bbox.min(), bbox.max()].map(|p| [p.x, p.y, p.z]);
    if (0..3).any(|i| {
        !bounds[0][i].is_finite()
            || !bounds[1][i].is_finite()
            || bounds[0][i] >= bounds[1][i]
            || (view.min[i] as f64 - bounds[0][i]).abs() > 2. * super::recipe::CHORD
            || (view.max[i] as f64 - bounds[1][i]).abs() > 2. * super::recipe::CHORD
    }) {
        return Err("the tessellation misses the solid’s bounds".into());
    }
    let mut hash = makepad_core_util::sha256::Sha256::new();
    hash.update(text.as_bytes());
    Ok(ImportedBody {
        text,
        digest: hash.finish(),
        placement: None,
        unverified_trims: g.unverified_trims.into_inner().into(),
        volume: built_volume,
        area: built_area,
        faces: face_count,
        bounds,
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
                let mut out = StepImport { bodies: vec![], omitted: vec![], notes: vec![] };
                let mut reported = std::collections::HashSet::new();
                let mut definitions = occurrence::Cache::default();
                let mut ordinal = 0;
                let omitted = placements::for_each_instance(&file, |instance| {
                    ordinal += 1;
                    let id = instance.id;
                    let label = file.fields(id, "REPRESENTATION_ITEM").ok()
                        .and_then(|args| args.first()?.text().ok())
                        .or_else(|| file.row(id).ok()?.iter().find_map(|(_, args)| args.first()?.text().ok()))
                        .filter(|s| !s.is_empty())
                        .or(instance.label.as_deref());
                    let name = label.map(str::to_owned).unwrap_or_else(|| format!("Solid {ordinal}"));
                    let result = guarded(stack_size(), &CancelToken::new(), None, || {
                        definitions.body(&file, &instance, label.unwrap_or("Solid"), &name)
                            .map_err(BrepError::Input)
                    });
                    match result {
                        Ok(body) => {
                            for &(edge, trim, surface) in body.unverified_trims.iter() {
                                if reported.insert((id, edge, trim, surface)) {
                                    out.notes.push(format!("Solid {ordinal} '{name}', edge #{edge}: used the 3D edge. Auxiliary pcurve #{trim} could not be compared because surface #{surface} has implicit knots. Export explicit knots to check the trim."));
                                }
                            }
                            out.bodies.push((name, body));
                        }
                        Err(e) => out.omitted.push(format!("Solid {ordinal} '{name}' was left out: {e}")),
                    }
                })?;
                out.omitted.extend(omitted);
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
