//! A one-line Rib can be trimmed by the stock itself. The section only chooses
//! the air pocket and its candidate supports; none of its chords become faces.
use super::*;
use std::collections::BTreeSet;

pub(crate) struct Blank {
    pub solid: Solid,
    pub sides: Vec<RibSide>,
    pub supports: BTreeSet<u32>,
    pub slope: u32,
}

pub(crate) fn blank(
    mesh: &TriMesh,
    path: &SweepPath,
    thickness: f64,
    flipped: bool,
) -> Option<Blank> {
    let [Segment::Line { to }] = &path.segments[..] else {
        return None;
    };
    let (u, v, n) = path.frame.axes();
    let xyz = |p: crate::P3| dvec3(p[0], p[1], p[2]);
    let frame = PlaneFrame {
        at: xyz(path.frame.position),
        u: xyz(u),
        v: xyz(v),
        n: xyz(n),
    };
    let pocket = close(&section_plane(mesh, &frame), &[path.start, *to], flipped).ok()?;
    let bvh = makepad_csg_mesh::bvh::Bvh::build(mesh);
    let mut supports = BTreeSet::new();
    for [a, b] in &pocket.contacts {
        let mid = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
        let (gap, _, tri) = bvh.closest(frame.point(mid))?;
        if gap > 4. * EPS {
            return None;
        }
        supports.insert(mesh.tag(tri as usize));
    }
    // Choose a finite blank on the selected side of the actual sketch line.
    // It may overlap stock. If any extra blank side survives the subtraction,
    // the exact evaluator rejects it. The margin cannot extend a finished Rib.
    let pad = (thickness / 3.).clamp(0.1, 2.);
    let bounds = |axis: usize| {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for p in &pocket.outline {
            lo = lo.min(p[axis]);
            hi = hi.max(p[axis]);
        }
        (lo - pad, hi + pad)
    };
    let (x0, x1) = bounds(0);
    let (y0, y1) = bounds(1);
    let rect = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    let dir = delta(*to, path.start);
    let signed = |p: P2| cross(dir, delta(p, path.start));
    let side = pocket
        .outline
        .iter()
        .map(|&p| signed(p))
        .max_by(|a, b| a.abs().total_cmp(&b.abs()))?
        .signum();
    if pocket.outline.iter().any(|&p| side * signed(p) < -EPS) {
        return None;
    }
    let mut points = Vec::new();
    for (a, b) in rect.into_iter().zip(rect.into_iter().cycle().skip(1)) {
        let (da, db) = (side * signed(a), side * signed(b));
        if da >= 0. {
            points.push(a);
        }
        if (da > 0. && db < 0.) || (da < 0. && db > 0.) {
            let t = da / (da - db);
            points.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    let points = clean(points);
    let slope = points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .position(|(&a, &b)| signed(a).abs() < EPS && signed(b).abs() < EPS)?;
    let sides = (0..points.len())
        .map(|i| RibSide {
            sketch: if i == slope { vec![0] } else { vec![] },
            stock: vec![],
        })
        .collect();
    let profile = Profile {
        outlines: vec![Outline::Path {
            start: points[0],
            segments: points[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }],
    };
    let solid = Solid::Placed {
        position: path.frame.position,
        rotation: path.frame.rotation,
        solid: Box::new(Solid::Extrude {
            profile,
            plane: path.frame.plane,
            height: thickness,
            both: true,
        }),
    };
    Some(Blank {
        solid,
        sides,
        supports,
        slope: slope as u32,
    })
}
