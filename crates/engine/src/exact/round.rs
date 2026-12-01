//! Regular parameter grids for whole, untrimmed surfaces of revolution. The
//! general trim tessellator can invert a pole triangle or collapse a periodic
//! torus. Obtain face IDs, outlines and mass from the kernel in either case.
use crate::{placement_matrix, BuildError, Solid, P3};
use makepad_csg_graph::{BrepEntity, BrepOp, Graph, NodeId};
use makepad_csg_math::{dvec3, Vec3d};
use makepad_csg_mesh::TriMesh;

pub(super) struct Round {
    op: BrepOp,
    placements: Vec<(P3, P3)>,
}

use super::recipe::supported_length as valid;

impl Round {
    pub fn identify(mut solid: &Solid) -> Option<Self> {
        let mut placements = Vec::new();
        while let Solid::Placed {
            solid: inner,
            position,
            rotation,
        } = solid
        {
            if placements.len() >= super::MAX_DEPTH || !position.iter().chain(rotation).all(|v| v.is_finite()) {
                return None;
            }
            placements.push((*position, *rotation));
            solid = inner;
        }
        placements.reverse();
        let op = match *solid {
            Solid::Sphere { radius } if valid(radius) => BrepOp::Sphere { radius },
            Solid::Torus { radius, tube } if valid(radius) && valid(tube) && tube < radius => {
                BrepOp::Torus { radius, tube }
            }
            Solid::Cylinder {
                radius,
                top_radius,
                height,
            } if valid(radius) && valid(height) && (top_radius == 0. || top_radius == radius) => {
                BrepOp::Cylinder {
                    radius,
                    top_radius,
                    height,
                }
            }
            _ => return None,
        };
        Some(Self { op, placements })
    }

    pub fn node(&self, g: &mut Graph) -> Result<NodeId, BuildError> {
        let mut node = super::recipe::node(g, self.op.clone(), &[])?;
        for &(at, rotate) in &self.placements {
            node = super::recipe::placed(g, node, at, rotate, [1.; 3])?;
        }
        Ok(node)
    }

    pub fn mesh(&self, faces: &[BrepEntity]) -> Result<TriMesh, BuildError> {
        use makepad_csg_primitives as shape;
        let segments_for = |r: f64, chord: f64, minimum: u32| {
            // Sagitta r*(1-cos(pi/n)); a multiple of four also samples extrema.
            let half_angle = (1.-(chord/r).min(1.)).acos();
            ((std::f64::consts::PI / half_angle).ceil() as u32).max(minimum).next_multiple_of(4)
        };
        let chord = super::recipe::CHORD;
        let (segments, rings) = match self.op {
            BrepOp::Sphere { radius } => {
                let n = segments_for(radius, chord/2., crate::mesh_engine::ROUND_SEGMENTS);
                (n, n/2)
            }
            BrepOp::Torus { radius, tube } => (
                segments_for(radius+tube, chord/2., crate::mesh_engine::ROUND_SEGMENTS),
                segments_for(tube, chord/2., crate::mesh_engine::CROSS_SEGMENTS),
            ),
            BrepOp::Cylinder { radius, .. } => (segments_for(radius, chord, crate::mesh_engine::ROUND_SEGMENTS), 2),
            _ => unreachable!(),
        };
        if 2 * u64::from(segments) * u64::from(rings) > 250_000 {
            return Err(BuildError::new("The exact surface exceeds the display triangle budget."));
        }
        let mut mesh = match self.op {
            BrepOp::Sphere { radius } => shape::sphere(radius, segments, rings),
            BrepOp::Torus { radius, tube } => shape::torus(radius, tube, segments, rings),
            BrepOp::Cylinder {
                radius,
                top_radius,
                height,
            } if top_radius == 0. => shape::cone(radius, height, segments, true),
            BrepOp::Cylinder { radius, height, .. } => {
                shape::cylinder(radius, height, segments, true)
            }
            _ => unreachable!(),
        };
        let matrices: Vec<_> = self
            .placements
            .iter()
            .map(|&(at, rotate)| placement_matrix(at, rotate))
            .collect();
        let transform = |mut p: Vec3d, w: f64| {
            for m in &matrices {
                let v = m.map(|r| r[0] * p.x + r[1] * p.y + r[2] * p.z + w * r[3]);
                p = dvec3(v[0], v[1], v[2]);
            }
            p
        };
        let missing = || BuildError::new("The primitive surface does not match its exact faces.");
        let mut curved = faces.iter().filter(|f| f.normal.is_none());
        let wall = curved.next().ok_or_else(missing)?.id;
        if curved.next().is_some() {
            return Err(missing());
        }
        for (i, tri) in mesh.triangles.iter().enumerate() {
            let facet = mesh.triangle_normal(i);
            let flat = matches!(self.op, BrepOp::Cylinder { .. })
                && tri
                    .iter()
                    .all(|&v| mesh.vertices[v as usize].y == mesh.vertices[tri[0] as usize].y);
            let tag = if flat {
                let n = transform(facet, 0.);
                faces
                    .iter()
                    .find(|f| {
                        f.normal
                            .is_some_and(|v| v[0] * n.x + v[1] * n.y + v[2] * n.z > 0.999999)
                    })
                    .ok_or_else(missing)?
                    .id
            } else {
                wall
            };
            mesh.tags.push(tag);
            for &index in tri {
                let p = mesh.vertices[index as usize];
                let normal = match self.op {
                    _ if flat => facet,
                    BrepOp::Sphere { .. } => p.normalize(),
                    BrepOp::Torus { radius, .. } => {
                        let r = p.x.hypot(p.z);
                        (p - dvec3(radius * p.x / r, 0., radius * p.z / r)).normalize()
                    }
                    BrepOp::Cylinder {
                        radius,
                        top_radius,
                        height,
                    } => {
                        let r = p.x.hypot(p.z);
                        if r == 0. {
                            facet
                        } else {
                            dvec3(p.x / r, (radius - top_radius) / height, p.z / r).normalize()
                        }
                    }
                    _ => unreachable!(),
                };
                mesh.corner_normals.push(transform(normal, 0.));
            }
        }
        for p in &mut mesh.vertices {
            *p = transform(*p, 1.);
        }
        Ok(mesh)
    }
}
