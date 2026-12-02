//! Close an open sketch against the section of the stock in its own plane.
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
    // Interior sample of each unmerged section segment along the material.
    contacts: Vec<P2>,
}

fn close(regions: &[Region], chain: &[P2], flipped: bool) -> Result<Pocket, BuildError> {
    let rings: Vec<&[P2]> = regions
        .iter()
        .flat_map(|r| r.loops().map(|l| l.as_slice()))
        .collect();
    let end = |p: P2, q: P2, label: &str| {
        let mid = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
        hits(mid, p, &rings).first().copied().ok_or_else(|| {
            BuildError::new(format!(
                "Rib is open at its {label} end: the line does not reach the part."
            ))
        })
    };
    let len = chain.len();
    let first = end(chain[0], chain[1], "first")?;
    let last = end(chain[len - 1], chain[len - 2], "last")?;
    if first.ring != last.ring || first.edge == last.edge || distance(first.point, last.point) < EPS {
        return Err(BuildError::new(
            "Rib is open: the two ends do not bound a space against the same section of the part.",
        ));
    }
    let ring = rings[first.ring];
    let mut border = chain.to_vec();
    border[0] = first.point;
    border[len - 1] = last.point;
    for pair in border.windows(2) {
        let mid = [(pair[0][0] + pair[1][0]) * 0.5, (pair[0][1] + pair[1][1]) * 0.5];
        if regions.iter().any(|r| r.contains(mid))
            || hits(pair[0], pair[1], &rings)
                .iter()
                .any(|h| h.t > EPS && h.t < 1. - EPS)
        {
            return Err(BuildError::new("The Rib line crosses material between its ends."));
        }
    }
    // Region boundaries have material on the left. Only keep walks whose
    // polygon encloses air on the other side of the supporting boundary.
    let mut pockets = Vec::new();
    for forward in [true, false] {
        let mut poly = border.clone();
        let mut e = last.edge;
        while e != first.edge {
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
            .map(|p| [(p[0][0] + p[1][0]) / 2., (p[0][1] + p[1][1]) / 2.])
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
        .ok_or_else(|| {
            BuildError::new("Rib is open on this side: the line and the part do not enclose a space.")
        })
}

pub(crate) fn tool(
    mesh: &TriMesh,
    path: &SweepPath,
    thickness: f64,
    flipped: bool,
    planar: Option<&std::collections::HashSet<u32>>,
) -> Result<Solid, BuildError> {
    if !thickness.is_finite() || thickness <= 0. {
        return Err(BuildError::new("Rib thickness must be positive."));
    }
    if path.closed || path.segments.is_empty() {
        return Err(BuildError::new(
            "Rib needs one open line or one connected chain of lines.",
        ));
    }
    let mut chain = vec![path.start];
    for segment in &path.segments {
        let Segment::Line { to } = segment else {
            return Err(BuildError::new("Rib needs straight sketch lines."));
        };
        if distance(*chain.last().unwrap(), *to) < EPS {
            return Err(BuildError::new("A Rib line has zero length."));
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
        return Err(BuildError::new(
            "The Rib sketch plane does not pass through the part.",
        ));
    }
    // At an end face, slice just inside the stock. The centred prism can
    // extend beyond that face while remaining joined on the material side.
    let inset = (hi - lo).min(thickness) * 1e-6;
    let inside = |z: f64| z.max(lo + inset).min(hi - inset);
    frame.at = origin + frame.n * inside(0.);
    let pocket = close(&section_plane(mesh, &frame), &chain, flipped)?;
    if let Some(planar) = planar {
        let bvh = makepad_csg_mesh::bvh::Bvh::build(mesh);
        for p in pocket.contacts {
            let supported = bvh
                .closest(frame.point(p))
                .is_some_and(|(gap, _, tri)| gap < EPS * 4. && planar.contains(&mesh.tag(tri as usize)));
            if !supported {
                return Err(crate::approximation::unsupported(
                    "a curved Rib contact requires a tessellated section",
                ));
            }
        }
    }
    let contour = pocket.outline;
    for side in [-0.5, 0.5] {
        frame.at = origin + frame.n * inside(thickness * side);
        let other = close(&section_plane(mesh, &frame), &chain, flipped)?.outline;
        if contour.len() != other.len() || contour.iter().zip(other).any(|(&a, b)| distance(a, b) > EPS * 4.)
        {
            return Err(BuildError::new(
                "The supporting walls change across the Rib thickness.",
            ));
        }
    }
    let outline = Outline::Path {
        start: contour[0],
        segments: contour[1..].iter().map(|&to| Segment::Line { to }).collect(),
    };
    let tool = Solid::Extrude {
        profile: Profile {
            outlines: vec![outline],
        },
        plane: path.frame.plane,
        height: thickness,
        both: true,
    };
    Ok(Solid::Placed {
        solid: Box::new(tool),
        position: path.frame.position,
        rotation: path.frame.rotation,
    })
}
