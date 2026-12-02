//! Close an open sketch against the section of the stock in its own plane.
pub(crate) mod blank;
pub(crate) mod references;
use crate::FeatureRefusal;
use crate::{BuildError, Outline, Profile, Segment, Solid, SweepPath, P2};
use makepad_csg_cad::{
    measure::{section_plane, PlaneFrame},
    Region,
};
use makepad_csg_math::dvec3;
use makepad_csg_mesh::TriMesh;

const EPS: f64 = 1e-7;
fn delta(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn distance(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[derive(Clone, Copy)]
struct Hit {
    ring: usize,
    edge: usize,
    point: P2,
    t: f64,
}

fn hits(origin: P2, toward: P2, rings: &[&[P2]]) -> Vec<Hit> {
    let dir = delta(toward, origin);
    let mut hits = Vec::new();
    for (index, &ring) in rings.iter().enumerate() {
        for (edge, &a) in ring.iter().enumerate() {
            let span = delta(ring[(edge + 1) % ring.len()], a);
            let det = cross(dir, span);
            if det.abs() < 1e-12 {
                continue;
            }
            let offset = delta(a, origin);
            let t = cross(offset, span) / det;
            let u = cross(offset, dir) / det;
            if t >= -EPS && (-EPS..=1. + EPS).contains(&u) {
                hits.push(Hit {
                    ring: index,
                    edge,
                    point: [origin[0] + t * dir[0], origin[1] + t * dir[1]],
                    t,
                });
            }
        }
    }
    hits.sort_by(|a, b| a.t.total_cmp(&b.t));
    hits
}

fn clean(mut points: Vec<P2>) -> Vec<P2> {
    points.dedup_by(|a, b| distance(*a, *b) < EPS);
    if points.len() > 1 && distance(points[0], *points.last().unwrap()) < EPS {
        points.pop();
    }
    let mut i = 0;
    while points.len() >= 3 && i < points.len() {
        let last = points[(i + points.len() - 1) % points.len()];
        let next = points[(i + 1) % points.len()];
        let u = delta(points[i], last);
        let v = delta(next, points[i]);
        if cross(u, v).abs() <= EPS * distance(last, next) && u[0] * v[0] + u[1] * v[1] >= -EPS {
            points.remove(i);
            i = i.saturating_sub(1);
        } else {
            i += 1;
        }
    }
    points
}

struct Pocket {
    outline: Vec<P2>,
    border: Vec<P2>,
    // Directed section segments. Stock is on their left.
    contacts: Vec<[P2; 2]>,
}

fn close(regions: &[Region], chain: &[P2], flipped: bool) -> Result<Pocket, BuildError> {
    let rings: Vec<&[P2]> = regions
        .iter()
        .flat_map(|r| r.loops().map(|l| l.as_slice()))
        .collect();
    let end = |p: P2, q: P2, missing: FeatureRefusal| {
        let mid = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
        hits(mid, p, &rings).first().copied().ok_or(missing)
    };
    let len = chain.len();
    let first = end(chain[0], chain[1], FeatureRefusal::RibFirstEndOpen)?;
    let last = end(
        chain[len - 1],
        chain[len - 2],
        FeatureRefusal::RibLastEndOpen,
    )?;
    if first.ring != last.ring || distance(first.point, last.point) < EPS {
        return Err(FeatureRefusal::RibEndsDoNotEnclose.into());
    }
    let ring = rings[first.ring];
    let mut border = chain.to_vec();
    border[0] = first.point;
    border[len - 1] = last.point;
    for pair in border.windows(2) {
        let mid = [
            (pair[0][0] + pair[1][0]) * 0.5,
            (pair[0][1] + pair[1][1]) * 0.5,
        ];
        if regions.iter().any(|r| r.contains(mid))
            || hits(pair[0], pair[1], &rings)
                .iter()
                .any(|h| h.t > EPS && h.t < 1. - EPS)
        {
            return Err(FeatureRefusal::RibCrossesMaterial.into());
        }
    }
    // Region boundaries have material on the left. Only keep walks whose
    // polygon encloses air on the other side of the supporting boundary.
    let mut pockets = Vec::new();
    for forward in [true, false] {
        let mut poly = border.clone();
        let mut e = last.edge;
        // On the same edge one walk closes directly. The other goes once
        // around the ring; in an aperture it can also enclose a valid pocket.
        let span = delta(ring[(e + 1) % ring.len()], ring[e]);
        let gap = delta(first.point, last.point);
        let direct_forward = gap[0] * span[0] + gap[1] * span[1] > 0.;
        let mut full_lap = e == first.edge && forward != direct_forward;
        while e != first.edge || full_lap {
            full_lap = false;
            let vertex = if forward { (e + 1) % ring.len() } else { e };
            poly.push(ring[vertex]);
            e = if forward {
                vertex
            } else {
                (e + ring.len() - 1) % ring.len()
            };
        }
        let contacts = poly[len - 1..]
            .iter()
            .copied()
            .chain([first.point])
            .collect::<Vec<_>>();
        let contacts = contacts
            .windows(2)
            .filter(|p| distance(p[0], p[1]) > EPS)
            .map(|p| if forward { [p[0], p[1]] } else { [p[1], p[0]] })
            .collect();
        let poly = clean(poly);
        let area: f64 = poly
            .iter()
            .zip(poly.iter().cycle().skip(1))
            .map(|(&a, &b)| cross(a, b))
            .sum();
        if poly.len() >= 3
            && !makepad_csg_cad::sketch::self_intersects(&poly)
            && if forward { area < -EPS } else { area > EPS }
        {
            pockets.push((
                area < 0.,
                Pocket {
                    outline: poly,
                    border: border.clone(),
                    contacts,
                },
            ));
        }
    }
    // In an aperture both walks can close. Keep the left side of the directed
    // sketch first even when an edit makes it the larger of the two pockets.
    pockets.sort_by_key(|(right, _)| *right);
    pockets
        .into_iter()
        .nth(usize::from(flipped))
        .map(|(_, p)| p)
        .ok_or_else(|| FeatureRefusal::RibOpenSide.into())
}

pub(crate) struct Contact {
    pub origin: crate::P3,
    pub axes: [crate::P3; 2],
    pub size: P2,
    faces: Vec<u32>,
}

/// Inputs that generate one cleaned contour segment. Indices and B-rep face
/// IDs are local to this build; the exact evaluator translates them to names.
pub(crate) struct RibSide {
    pub sketch: Vec<usize>,
    pub stock: Vec<u32>,
}

pub(crate) struct RibTool {
    pub solid: Solid,
    pub contacts: Vec<Contact>,
    pub sides: Vec<RibSide>,
}

/// The section may split a straight stock wall at tessellation vertices, or
/// merge adjacent collinear sketch lines. Follow their shared interval.
fn overlaps(a: P2, b: P2, p: P2, q: P2) -> bool {
    let length = distance(a, b);
    let direction = delta(b, a).map(|x| x / length);
    let [p, q] = [p, q].map(|x| delta(x, a));
    if cross(direction, p).abs() > EPS || cross(direction, q).abs() > EPS {
        return false;
    }
    let [s, t] = [p, q].map(|x| direction[0] * x[0] + direction[1] * x[1]);
    s.max(t).min(length) - s.min(t).max(0.) > EPS
}

pub(crate) fn tool(
    mesh: &TriMesh,
    path: &SweepPath,
    thickness: f64,
    flipped: bool,
    planar: Option<&std::collections::HashSet<u32>>,
) -> Result<RibTool, BuildError> {
    if !thickness.is_finite() || thickness <= 0. {
        return Err(FeatureRefusal::RibThickness.into());
    }
    if path.closed || path.segments.is_empty() {
        return Err(FeatureRefusal::RibOpenChain.into());
    }
    let mut chain = vec![path.start];
    for segment in &path.segments {
        let Segment::Line { to } = segment else {
            return Err(FeatureRefusal::RibStraightLines.into());
        };
        if distance(*chain.last().unwrap(), *to) < EPS {
            return Err(FeatureRefusal::RibZeroLength.into());
        }
        chain.push(*to);
    }
    let vec = |[x, y, z]: crate::P3| dvec3(x, y, z);
    let (u, v, n) = path.frame.axes();
    let mut frame = PlaneFrame {
        at: vec(path.frame.position),
        u: vec(u),
        v: vec(v),
        n: vec(n),
    };
    let origin = frame.at;
    let (lo, hi) = mesh
        .vertices
        .iter()
        .map(|&p| (p - origin).dot(frame.n))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), z| {
            (lo.min(z), hi.max(z))
        });
    if hi < -EPS || lo > EPS {
        return Err(FeatureRefusal::RibPlaneMissesStock.into());
    }
    // At an end face, slice just inside the stock. The centred prism can
    // extend beyond that face while remaining joined on the material side.
    let inset = (hi - lo).min(thickness) * 1e-6;
    let inside = |z: f64| z.max(lo + inset).min(hi - inset);
    frame.at = origin + frame.n * inside(0.);
    let pocket = close(&section_plane(mesh, &frame), &chain, flipped)?;
    if let Some(planar) = planar {
        let bvh = makepad_csg_mesh::bvh::Bvh::build(mesh);
        for &[a, b] in &pocket.contacts {
            let mid = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
            if bvh.closest(frame.point(mid)).is_some_and(|(gap, _, tri)| {
                gap < EPS * 4. && !planar.contains(&mesh.tag(tri as usize))
            }) {
                return Err(crate::approximation::Approximation::CurvedRibContact.into());
            }
        }
    }
    let stock_frame = PlaneFrame {
        at: origin,
        ..frame
    };
    let interval = [lo.max(-thickness / 2.), hi.min(thickness / 2.)];
    let contacts: Vec<Contact> = pocket
        .contacts
        .iter()
        .map(|&segment| verify_contact(mesh, &stock_frame, segment, interval, planar))
        .collect::<Result<_, _>>()?;
    let contour = pocket.outline;
    for side in [-0.5, 0.5] {
        frame.at = origin + frame.n * inside(thickness * side);
        let other = close(&section_plane(mesh, &frame), &chain, flipped)
            .map_err(|_| FeatureRefusal::RibWallsChange)?
            .outline;
        if contour.len() != other.len()
            || contour
                .iter()
                .zip(other)
                .any(|(&a, b)| distance(a, b) > EPS * 4.)
        {
            return Err(FeatureRefusal::RibWallsChange.into());
        }
    }
    let sides = contour
        .iter()
        .zip(contour.iter().cycle().skip(1))
        .map(|(&a, &b)| {
            let sketch = pocket
                .border
                .windows(2)
                .enumerate()
                .filter_map(|(i, p)| overlaps(a, b, p[0], p[1]).then_some(i))
                .collect();
            let stock = pocket
                .contacts
                .iter()
                .zip(&contacts)
                .filter(|([p, q], _)| overlaps(a, b, *p, *q))
                .flat_map(|(_, contact)| contact.faces.iter().copied())
                .collect();
            RibSide { sketch, stock }
        })
        .collect();
    let outline = Outline::Path {
        start: contour[0],
        segments: contour[1..]
            .iter()
            .map(|&to| Segment::Line { to })
            .collect(),
    };
    let tool = Solid::Extrude {
        profile: Profile {
            outlines: vec![outline],
        },
        plane: path.frame.plane,
        height: thickness,
        both: true,
    };
    Ok(RibTool {
        solid: Solid::Placed {
            solid: Box::new(tool),
            position: path.frame.position,
            rotation: path.frame.rotation,
        },
        contacts,
        sides,
    })
}

/// Every contact segment sweeps a rectangle within the stock's thickness.
/// Oriented boundary triangles partition the support face, so their clipped
/// areas must cover that rectangle. A notch can lie anywhere inside it.
fn verify_contact(
    mesh: &TriMesh,
    frame: &PlaneFrame,
    [a, b]: [P2; 2],
    z: [f64; 2],
    planar: Option<&std::collections::HashSet<u32>>,
) -> Result<Contact, BuildError> {
    let origin = frame.point(a);
    let edge = frame.point(b) - origin;
    let width = edge.length();
    let along = edge / width;
    let outward = along.cross(frame.n);
    let mut covered = 0.;
    let mut curved = 0.;
    let mut faces = Vec::new();
    for (i, tri) in mesh.triangles.iter().enumerate() {
        let uv = tri.map(|idx| {
            let d = mesh.vertices[idx as usize] - origin;
            [d.dot(along), d.dot(frame.n), d.dot(outward)]
        });
        if uv.iter().any(|p| p[2].abs() > EPS)
            || mesh.triangle_normal_unnormalized(i).dot(outward) <= 0.
        {
            continue;
        }
        let patch = crate::footprint::clip(uv.to_vec(), [0., z[0]], [width, z[1]]);
        let area = crate::footprint::area(&patch);
        covered += area;
        if area > EPS * EPS && !faces.contains(&mesh.tag(i)) {
            faces.push(mesh.tag(i));
        }
        if planar.is_some_and(|faces| !faces.contains(&mesh.tag(i))) {
            curved += area;
        }
    }
    let height = z[1] - z[0];
    let tolerance = EPS * (width + height);
    if curved > tolerance {
        return Err(crate::approximation::Approximation::CurvedRibContact.into());
    }
    if (covered - width * height).abs() > tolerance {
        return Err(FeatureRefusal::RibWallsChange.into());
    }
    let p = origin + frame.n * z[0];
    Ok(Contact {
        origin: [p.x, p.y, p.z],
        axes: [
            [along.x, along.y, along.z],
            [frame.n.x, frame.n.y, frame.n.z],
        ],
        size: [width, height],
        faces,
    })
}
