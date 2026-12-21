use super::{dvec3, on_cap, paired, Pick, TriMesh, Vec3d};

#[derive(Clone, Copy)]
struct Plane {
    n: Vec3d,
    d: f64,
    open: bool,
}

impl Plane {
    fn distance(self, p: Vec3d) -> f64 {
        self.n.dot(p) - self.d
    }
}

pub(super) fn build(
    stock: &TriMesh,
    t: f64,
    open: &[Pick],
    allow_shut: bool,
    stop: &dyn Fn() -> bool,
) -> Option<TriMesh> {
    let bounds = stock.bounding_box();
    let center = (bounds.min + bounds.max) * 0.5;
    // Work around the centre. Allow for slivers from the edge finish and
    // roundoff at very large coordinates, always small beside the wall.
    let eps = (bounds.size().length() * 2e-14).max(2e-6).min(t * 0.01);
    let mut planes = Vec::<Plane>::new();
    let mut ranked: Vec<_> = (0..stock.triangle_count()).collect();
    ranked.sort_by(|&a, &b| stock.triangle_area(b).total_cmp(&stock.triangle_area(a)));
    for i in ranked {
        if stop() {
            return None;
        }
        let (x, y, z) = stock.triangle_vertices(i);
        if planes.iter().any(|p| {
            [x, y, z]
                .iter()
                .all(|&v| p.distance(v - center).abs() < eps)
        }) {
            continue;
        }
        let n = stock.triangle_normal(i);
        if !n.is_finite() || n.length() < 0.99 {
            continue;
        }
        let d = (x - center).dot(n);
        if planes.len() >= 32
            || stock
                .vertices
                .iter()
                .any(|&v| (v - center).dot(n) > d + eps)
        {
            return None;
        }
        planes.push(Plane {
            n,
            d,
            open: open.iter().any(|&(_, p)| on_cap(stock, i, p, eps)),
        });
    }
    if planes.iter().filter(|p| p.open).count() != open.len() {
        return None;
    }
    let inset: Vec<_> = planes
        .iter()
        .map(|&p| Plane {
            d: if p.open { p.d } else { p.d - t },
            ..p
        })
        .collect();
    let mut polygons = vec![];
    let mut cavity = TriMesh::new();
    for (inside, sides) in [(false, &planes), (true, &inset)] {
        let vertices = corners(sides, eps, stop)?;
        for &plane in sides {
            let mut face = vertices
                .iter()
                .copied()
                .filter(|&q| plane.distance(q).abs() < eps)
                .collect::<Vec<_>>();
            if face.len() < 3 {
                // A bevel may vanish, but a picked cap must have an opening.
                if plane.open && !allow_shut {
                    return None;
                }
                continue;
            }
            order(&mut face, plane.n);
            if inside {
                // Include even the openings in this closure proof.
                for i in 2..face.len() {
                    let [a, b, c] =
                        [face[0], face[i - 1], face[i]].map(|p| cavity.add_vertex(p + center));
                    cavity.add_triangle(a, b, c);
                }
                if !plane.open {
                    face.reverse();
                    polygons.push(face)
                }
            } else if plane.open {
                rim(face, &inset, eps, &mut polygons);
            } else {
                polygons.push(face)
            }
        }
    }
    if !paired(&cavity) {
        return None;
    }
    triangulate(polygons, center, eps, stop)
}

// Only triple intersections inside every half-space bound the solid.
fn corners(planes: &[Plane], eps: f64, stop: &dyn Fn() -> bool) -> Option<Vec<Vec3d>> {
    let mut pts = Vec::<Vec3d>::new();
    for (i, a) in planes.iter().enumerate() {
        if stop() {
            return None;
        }
        for (j, b) in planes[..i].iter().enumerate() {
            for c in &planes[..j] {
                let det = a.n.dot(b.n.cross(c.n));
                if det.abs() < 1e-9 {
                    continue;
                }
                let v = (b.n.cross(c.n) * a.d + c.n.cross(a.n) * b.d + a.n.cross(b.n) * c.d) / det;
                if planes.iter().all(|p| p.distance(v) <= eps)
                    && !pts.iter().any(|&q| q.distance(v) < eps)
                {
                    pts.push(v)
                }
            }
        }
    }
    (pts.len() >= 4).then_some(pts)
}

fn order(face: &mut [Vec3d], n: Vec3d) {
    let center = face.iter().copied().fold(dvec3(0., 0., 0.), |a, b| a + b) / (face.len() as f64);
    let u = (face[0] - center).normalize();
    let v = n.cross(u);
    let angle = |a: Vec3d| (a - center).dot(v).atan2((a - center).dot(u));
    face.sort_by(|&a, &b| angle(a).total_cmp(&angle(b)));
}

// Split the cap at each inset plane. Save the part outside and pass
// only the remaining polygon to the next plane. The last piece is air.
fn rim(mut face: Vec<Vec3d>, inset: &[Plane], eps: f64, out: &mut Vec<Vec<Vec3d>>) {
    for plane in inset {
        if plane.open || face.len() < 3 {
            continue;
        }
        let mut outside = vec![];
        let mut inside = vec![];
        for i in 0..face.len() {
            let (p, q) = (face[i], face[(i + 1) % face.len()]);
            let (s, r) = (plane.distance(p), plane.distance(q));
            if s >= -eps {
                outside.push(p)
            }
            if s <= eps {
                inside.push(p)
            }
            if s.min(r) < -eps && s.max(r) > eps {
                let v = p + (q - p) * (s / (s - r));
                outside.push(v);
                inside.push(v);
            }
        }
        if outside.len() >= 3 {
            out.push(outside)
        }
        face = inside;
    }
}

fn triangulate(
    polygons: Vec<Vec<Vec3d>>,
    center: Vec3d,
    eps: f64,
    stop: &dyn Fn() -> bool,
) -> Option<TriMesh> {
    let mut pts = Vec::<Vec3d>::new();
    let mut faces = vec![];
    for polygon in polygons {
        let ids: Vec<_> = polygon
            .iter()
            .map(|&p| {
                pts.iter()
                    .position(|&v| p.distance(v) < eps)
                    .unwrap_or_else(|| {
                        pts.push(p);
                        pts.len() - 1
                    })
            })
            .collect();
        faces.push(ids);
    }
    let mut out = TriMesh::new();
    out.vertices = pts.iter().map(|&p| p + center).collect();
    // A strip at the rim can end partway along another polygon's side.
    // Split both at the same vertex before fanning to the middle.
    for face in faces {
        if stop() {
            return None;
        }
        let mid = face.iter().fold(dvec3(0., 0., 0.), |a, &k| a + pts[k]) / (face.len() as f64);
        let hub = out.add_vertex(mid + center);
        for j in 0..face.len() {
            let (a, b) = (face[j], face[(j + 1) % face.len()]);
            if a == b {
                continue;
            }
            let v = pts[b] - pts[a];
            let mut cuts = vec![(0., a), (1., b)];
            for (k, &p) in pts.iter().enumerate() {
                if k == a || k == b {
                    continue;
                }
                let u = (p - pts[a]).dot(v) / v.length_sq();
                if u > 0. && u < 1. && (pts[a] + v * u).distance(p) < eps {
                    cuts.push((u, k))
                }
            }
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            for w in cuts.windows(2) {
                out.add_triangle(hub, w[0].1 as u32, w[1].1 as u32)
            }
        }
    }
    paired(&out).then_some(out)
}
