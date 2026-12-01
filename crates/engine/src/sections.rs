//! Placed sketch frames and loft sections. The graph loft works in one XY frame.
use crate::display::{cross, dot, sub};
use crate::{placement_from_matrix, placement_matrix, plane_axes, BuildError, Plane, Profile, Segment, P2, P3};
use makepad_csg_graph as csg;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchFrame {
    pub plane: Plane,
    pub position: P3,
    pub rotation: P3,
}

impl SketchFrame {
    pub(crate) fn axes(self) -> (P3, P3, P3) {
        let m = placement_matrix([0.; 3], self.rotation);
        let turn = |p: P3| m.map(|r| dot([r[0], r[1], r[2]], p));
        let (u, v, n) = plane_axes(self.plane);
        (turn(u), turn(v), turn(n))
    }
    pub(crate) fn valid(self) -> bool {
        self.rotation.iter().chain(&self.position).all(|x| x.is_finite())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProfileSection {
    pub frame: SketchFrame,
    pub profile: Profile,
}

/// Lines and three-point arcs in sketch coordinates. For a closed chain the final segment returns to start.
#[derive(Clone, Debug, PartialEq)]
pub struct SweepPath {
    pub frame: SketchFrame,
    pub start: P2,
    pub segments: Vec<Segment>,
    pub closed: bool,
}

pub(crate) fn along(at: P3, u: P3, v: P3, p: P2) -> P3 {
    std::array::from_fn(|i| at[i] + u[i] * p[0] + v[i] * p[1])
}

/// Check section count, outlines, and the signed distances along the first normal.
/// Used by the command before insertion and by the worker after an input moves.
pub fn validate_loft_sections(sections: &[ProfileSection]) -> Result<(), BuildError> {
    let [first, _, ..] = sections else {
        return Err(BuildError::new("Loft needs at least two sections."));
    };
    let normal = first.frame.axes().2;
    let mut previous = 0.;
    let mut direction = 0.;
    for (i, section) in sections.iter().enumerate() {
        if section.profile.outlines.len() != 1 {
            return Err(BuildError::new("Each loft section needs exactly one closed outline."));
        }
        if !section.frame.valid() {
            return Err(BuildError::new("Each loft section needs a finite placement."));
        }
        let tilt = cross(section.frame.axes().2, normal);
        if dot(tilt, tilt) > 1e-18 {
            return Err(BuildError::new("The loft section planes must be parallel."));
        }
        let height = dot(sub(section.frame.position, first.frame.position), normal);
        if i > 0 {
            let step = height - previous;
            if step.abs() < 1e-8 {
                return Err(BuildError::new("Two loft sections lie on the same plane."));
            }
            if i == 1 {
                direction = step.signum();
            }
            if !step.is_finite() || step * direction <= 0. {
                return Err(BuildError::new(
                    "Choose the loft sections in order, without folding back.",
                ));
            }
        }
        previous = height;
    }
    Ok(())
}

pub(crate) fn loft(graph: &mut csg::Graph, sections: &[ProfileSection]) -> Result<csg::NodeId, BuildError> {
    validate_loft_sections(sections)?;
    let base = sections[0].frame;
    let (u, mut v, mut n) = base.axes();
    if dot(sub(sections[1].frame.position, base.position), n) < 0. {
        v = v.map(|x| -x);
        n = n.map(|x| -x);
    }
    let mut rings = Vec::with_capacity(sections.len());
    for section in sections {
        let (a, b, _) = section.frame.axes();
        let delta = sub(section.frame.position, base.position);
        let contours = section
            .profile
            .sketch()?
            .loops(&crate::sketch::tolerance())
            .map_err(BuildError::new)?;
        let mut points: Vec<_> = contours[0]
            .iter()
            .map(|&p| {
                let q = along(delta, a, b, p);
                [dot(q, u), dot(q, v)]
            })
            .collect();
        // Makepad picks the first equally near +U vertex. Normalize winding
        // and start in the common frame so reversing a sketch normal cannot
        // twist a pair of otherwise identical sections.
        if makepad_csg_cad::region::signed_area2(&points) < 0. {
            points.reverse();
        }
        let seam = (0..points.len())
            .min_by(|&a, &b| {
                points[b][0]
                    .total_cmp(&points[a][0])
                    .then_with(|| points[a][1].total_cmp(&points[b][1]))
            })
            .unwrap();
        points.rotate_left(seam);
        rings.push(csg::LoftSection {
            sketch: csg::Sketch::new(vec![csg::Shape::Polygon { points, fillet: 0. }]),
            at: dot(delta, n),
        });
    }
    let node = crate::mesh_engine::push(
        graph,
        csg::Op::Loft {
            sections: rings,
            plane: csg::Plane::Xy,
        },
    )?;
    let (at, rotate) = placement_from_matrix(std::array::from_fn(|i| [u[i], v[i], n[i], base.position[i]]));
    crate::mesh_engine::push(
        graph,
        csg::Op::Transform {
            source: node,
            at,
            rotate,
            scale: [1.; 3],
        },
    )
}
