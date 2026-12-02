//! A rigid map moves points and directions. Its knots, weights and topology belong
//! to one checked definition. Materialize a flat, placed STEP only when requested.
use super::{geometry::Explain, part21::*, placements, source, Frame, ImportedBody};
use crate::{
    exact::step::{number, string, StepFile},
    P3,
};
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

type Matrix = [[f64; 4]; 3];

impl Frame {
    pub(super) fn matrix(self) -> Matrix {
        [
            [self.x.x, self.y.x, self.z.x, self.o.x],
            [self.x.y, self.y.y, self.z.y, self.o.y],
            [self.x.z, self.y.z, self.z.z, self.o.z],
        ]
    }
}

fn rotated(row: [f64; 4], p: P3) -> f64 {
    row[0] * p[0] + row[1] * p[1] + row[2] * p[2]
}

enum Row {
    Geometry(String),
    Coordinate {
        name: String,
        point: bool,
        values: P3,
    },
}

struct Definition {
    rows: Vec<Row>,
    root: usize,
}

impl Definition {
    fn read(body: &ImportedBody, name: &str) -> R<Self> {
        let file = super::part21::parse(&body.text)?;
        let root = super::solids(&file)
            .next()
            .ok_or("Missing normalized solid")?;
        let (rows, mapped_root) = source::records(&file, root, 0, name)?
            .ok_or("Cannot place the normalized STEP entity graph")?;
        let ids: Vec<_> = source::reachable(&file, root)?.into_iter().collect();
        let mut out = Vec::with_capacity(rows.len());
        let mut extra = Vec::new();
        let metric = super::geometry::Geometry {
            file: &file,
            mm: 1.,
            angle: 1.,
            tol: super::super::step::TOL,
            unverified_trims: Default::default(),
        };
        for (id, row) in ids.iter().copied().zip(rows) {
            let kind = file.kind(id)?;
            let args = file.fields(id, kind)?;
            if matches!(kind, "CARTESIAN_POINT" | "DIRECTION") {
                if let [x, y, z] = args.at(1)?.nums()?.as_slice() {
                    out.push(Row::Coordinate {
                        name: string(args.at(0)?.text()?),
                        point: kind == "CARTESIAN_POINT",
                        values: [*x, *y, *z],
                    });
                    continue;
                }
            }
            if kind == "AXIS2_PLACEMENT_3D"
                && (matches!(args.at(2)?, Value::Omitted) || matches!(args.at(3)?, Value::Omitted))
            {
                // The default axes are in the authored frame. Make them explicit before rotating.
                let f = metric.frame(id)?;
                let origin = ids
                    .binary_search(&args.at(1)?.id()?)
                    .map_err(|_| "Missing normalized origin")?
                    + 1;
                let z = ids.len() + extra.len() + 1;
                for v in [f.z, f.x] {
                    extra.push(Row::Coordinate {
                        name: "''".into(),
                        point: false,
                        values: [v.x, v.y, v.z],
                    });
                }
                out.push(Row::Geometry(format!(
                    "AXIS2_PLACEMENT_3D({},#{origin},#{z},#{})",
                    string(args.at(0)?.text()?),
                    z + 1
                )));
            } else {
                out.push(Row::Geometry(row));
            }
        }
        out.extend(extra);
        Ok(Self {
            rows: out,
            root: mapped_root,
        })
    }
    fn check(&self, matrix: Matrix, distance: f64) -> R<()> {
        for row in &self.rows {
            if let Row::Coordinate {
                point: true,
                values,
                ..
            } = row
            {
                for axis in matrix {
                    // Covers the dot product, the translation and the document's Euler
                    // reconstruction. Near cancellation or extreme scales use full placed validation.
                    let magnitude =
                        axis[3].abs() + (0..3).map(|i| (axis[i] * values[i]).abs()).sum::<f64>();
                    if !magnitude.is_finite() || 32. * f64::EPSILON * magnitude > distance {
                        return Err("This placement needs a directly checked STEP solid".into());
                    }
                }
            }
        }
        Ok(())
    }
    fn placed(&self, matrix: Matrix) -> Arc<str> {
        let rows = self
            .rows
            .iter()
            .map(|row| match row {
                Row::Geometry(row) => row.clone(),
                Row::Coordinate {
                    name,
                    point,
                    values,
                } => {
                    let kind = if *point {
                        "CARTESIAN_POINT"
                    } else {
                        "DIRECTION"
                    };
                    let [x, y, z] = matrix.map(|row| {
                        number(rotated(row, *values) + if *point { row[3] } else { 0. })
                    });
                    format!("{kind}({name},({x},{y},{z}))")
                }
            })
            .collect();
        // The normalized envelope has one root and a fixed identity frame.
        StepFile::from_source_rows(rows, self.root)
            .expect("single normalized STEP solid")
            .into()
    }
}

pub(super) struct Occurrence {
    pub matrix: Matrix,
    pub bounds: [P3; 2],
    definition: Arc<Definition>,
    text: OnceLock<Arc<str>>,
}
impl Occurrence {
    pub fn text(&self) -> &Arc<str> {
        self.text
            .get_or_init(|| self.definition.placed(self.matrix))
    }
}

impl ImportedBody {
    fn placed(&self, matrix: Matrix, bounds: [P3; 2], definition: Arc<Definition>) -> R<Self> {
        // Bound the displaced layer well inside the volume comparison as well as the
        // source uncertainty. A rigid copy uses the same exact area and volume.
        let distance = (1e-8 * self.volume / self.area).min(super::super::step::TOL / 4.);
        definition.check(matrix, distance)?;
        let mut copy = self.clone();
        copy.placement = Some(Arc::new(Occurrence {
            matrix,
            bounds,
            definition,
            text: OnceLock::new(),
        }));
        let view = crate::display::exact_vertices(&copy.preview_mesh()).msg()?;
        if view.lost_display_facets {
            return Err("the displayed boundary loses a face at this placement".into());
        }
        super::super::acceptance::surface(
            &view,
            self.volume,
            self.area,
            super::super::recipe::CHORD,
        )
        .msg()?;
        if (0..3).any(|i| {
            (view.min[i] as f64 - bounds[0][i]).abs() > 2. * super::super::recipe::CHORD
                || (view.max[i] as f64 - bounds[1][i]).abs() > 2. * super::super::recipe::CHORD
        }) {
            return Err("the tessellation misses the solid’s bounds".into());
        }
        Ok(copy)
    }
    pub(crate) fn preview_mesh(&self) -> Arc<makepad_csg_graph::TriMesh> {
        let Some(pose) = &self.placement else {
            return self.preview.clone();
        };
        let mut mesh = self.preview.as_ref().clone();
        for (points, translate) in [
            (&mut mesh.vertices, true),
            (&mut mesh.corner_normals, false),
        ] {
            for p in points {
                [p.x, p.y, p.z] = pose
                    .matrix
                    .map(|row| rotated(row, [p.x, p.y, p.z]) + if translate { row[3] } else { 0. });
            }
        }
        Arc::new(mesh)
    }

    /// Native items carry their own rigid pose and share the local STEP definition.
    pub fn into_document_source(mut self) -> (super::EmbeddedStep, P3, P3) {
        let (position, rotation) = self.placement.take().map_or(([0.; 3], [0.; 3]), |p| {
            crate::placement_from_matrix(p.matrix)
        });
        (self.into(), position, rotation)
    }
}

struct Local {
    body: ImportedBody,
    definition: OnceLock<R<Arc<Definition>>>,
    rotated_bounds: HashMap<[u64; 9], [P3; 2]>,
}
impl Local {
    fn occurrence(
        &mut self,
        file: &File,
        instance: &placements::Instance,
        frame: Frame,
        label: &str,
    ) -> R<ImportedBody> {
        if frame == Frame::IDENTITY {
            return Ok(self.body.clone());
        }
        let definition = self
            .definition
            .get_or_init(|| Definition::read(&self.body, label).map(Arc::new))
            .as_ref()
            .map_err(Clone::clone)?;
        let matrix = frame.matrix();
        let basis = matrix.map(|[x, y, z, _]| [x, y, z]);
        let key = std::array::from_fn(|i| (basis[i / 3][i % 3] + 0.).to_bits());
        let local_bounds = match self.rotated_bounds.entry(key) {
            std::collections::hash_map::Entry::Occupied(e) => *e.get(),
            std::collections::hash_map::Entry::Vacant(e) => {
                let bounds = if basis == [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] {
                    self.body.bounds()
                } else {
                    // A rotated bounding box can be larger than the rotated solid. Ask the kernel
                    // for the tight bounds once per orientation, without retaining another body.
                    let mut k = super::new_kernel();
                    let g = placements::geometry(file, instance.context)?;
                    let (mut b, _) = super::topology::build(&mut k, &g, instance.id, false)?;
                    makepad_csg_brep_model::ops::place_frame(
                        &mut k,
                        &mut b,
                        [0.; 3],
                        basis.map(|a| a[0]),
                        basis.map(|a| a[1]),
                    )
                    .msg()?;
                    let bb = super::brep_bounding_box(&k, &b, true).msg()?;
                    [bb.min(), bb.max()].map(|p| [p.x, p.y, p.z])
                };
                *e.insert(bounds)
            }
        };
        let bounds = local_bounds.map(|p| [0, 1, 2].map(|i| p[i] + matrix[i][3]));
        self.body.placed(matrix, bounds, definition.clone())
    }
}

#[derive(Default)]
pub(super) struct Cache {
    locals: HashMap<(Id, Id, String), R<Local>>,
}

impl Cache {
    pub fn body(
        &mut self,
        file: &File,
        instance: &placements::Instance,
        label: &str,
        name: &str,
    ) -> R<ImportedBody> {
        let build = |instance: &placements::Instance, name: &str| {
            super::prepare(&mut super::new_kernel(), file, instance.id, name, instance)
        };
        let frame = instance.frame.clone()?;
        if !instance.mapped {
            return build(instance, name);
        }
        let local = self
            .locals
            .entry((instance.id, instance.context, label.to_owned()))
            .or_insert_with(|| {
                let unplaced = placements::Instance {
                    frame: Ok(Frame::IDENTITY),
                    label: None,
                    ..*instance
                };
                Ok(Local {
                    body: build(&unplaced, label)?,
                    definition: OnceLock::new(),
                    rotated_bounds: HashMap::new(),
                })
            });
        if let Ok(local) = local {
            if let Ok(body) = local.occurrence(file, instance, frame, label) {
                return Ok(body);
            }
        }
        // A local frame may exceed display precision while this occurrence brings the part home.
        // Keep the full placed validation available for such inputs.
        build(instance, name)
    }
}
