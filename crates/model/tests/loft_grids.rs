//! N-363. The same outlines drawn on each pair of grids. The heights, local coordinates,
//! names and volumes below are from the drawing, independent of the built mesh.
use solid_engine::{
    plane_axes, DisplayWorker, Engine, Job, Mesh, MeshEngine, Outline, Plane, Segment, SketchFrame,
    Solid, P2, P3,
};
use solid_model::{Document, ItemId, Kind, PlaneFace, PlaneSupport, ReferencePlane, ShapeKind};
use std::{
    f64::consts::PI,
    sync::mpsc,
    time::{Duration, Instant},
};
fn dot(a: P3, b: P3) -> f64 {
    (0..3).map(|i| a[i] * b[i]).sum()
}

fn section(
    d: &mut Document,
    e: &mut MeshEngine,
    p: Plane,
    route: &str,
    k: usize,
) -> (ItemId, SketchFrame) {
    let n = plane_axes(p).2;
    let h = [40., 80.][k];
    let id = match route {
        "base" | "moved" | "turn" | "shift" => {
            let id = d.add_sketch(p);
            if route != "base" {
                let u = plane_axes(p).0;
                d.set_position(
                    id,
                    std::array::from_fn(|i| {
                        h * n[i]
                            + if route == "shift" {
                                u[i] * [9., 17.][k]
                            } else {
                                0.
                            }
                    }),
                );
            }
            if route == "turn" {
                d.set_rotation(id, n.map(|x| x * 90.));
            }
            id
        }
        "zero" | "+" | "-" => {
            let pl = d
                .add_reference_plane(
                    ReferencePlane {
                        support: PlaneSupport::Base(p),
                        offset: if route == "zero" {
                            0.
                        } else if route == "+" {
                            h
                        } else {
                            -h
                        },
                    },
                    vec![],
                )
                .unwrap();
            d.add_sketch_on_plane(pl).unwrap()
        }
        _ => {
            let b = d.add(ShapeKind::Box);
            let m = e.build(&d.tagged_solid_of(b).unwrap()).unwrap();
            let faces: Vec<_> = (0..m.face_info.len())
                .filter_map(|i| m.sketch_support(i))
                .collect();
            assert_eq!(faces.len(), 6);
            let get = |s: f64| {
                faces
                    .iter()
                    .find(|(_, g, _)| dot(g.normal, n) * s > 0.99)
                    .unwrap()
                    .clone()
            };
            let s = if route.ends_with('+') { 1. } else { -1. };
            let (name, grid, plane) = get(s);
            let support = PlaneFace {
                target: b,
                grid,
                plane,
            };
            let offset = if route.starts_with("out") {
                5.
            } else if route.starts_with("in") {
                -5.
            } else {
                0.
            };
            let mid = route.starts_with("mid");
            let dist = if mid {
                0.
            } else {
                dot(grid.origin, n) + s * offset
            };
            d.set_position(b, n.map(|x| (h - dist) * x));
            d.set_visible(b, false);
            if route.starts_with("direct") {
                let f = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
                let id = d.add_sketch(plane);
                d.attach_sketch(id, b, name, grid, plane, (f.position, f.rotation))
                    .unwrap();
                id
            } else {
                let (support, names) = if mid {
                    let (other, g, q) = get(-s);
                    (
                        PlaneSupport::Midway([
                            support,
                            PlaneFace {
                                target: b,
                                grid: g,
                                plane: q,
                            },
                        ]),
                        vec![name, other],
                    )
                } else {
                    (PlaneSupport::Face(support), vec![name])
                };
                let pl = d
                    .add_reference_plane(ReferencePlane { support, offset }, names)
                    .unwrap();
                d.set_visible(pl, false);
                d.add_sketch_on_plane(pl).unwrap()
            }
        }
    };
    let f = if let Some(q) = d.sketch_plane_query(id) {
        e.build(&q).unwrap().sketch_frame.unwrap()
    } else {
        d.section(id).unwrap().frame
    };
    let expected = station(route, h);
    assert!(
        (dot(f.position, n) - expected).abs() < 1e-7,
        "{route} {p:?} {f:?} {expected}"
    );
    (id, f)
}
const ROUTES: [&str; 17] = [
    "base", "moved", "zero", "+", "-", "face+", "face-", "direct+", "direct-", "mid+", "mid-",
    "out+", "out-", "in+", "in-", "turn", "shift",
];
const PLANES: [Plane; 3] = [Plane::Xy, Plane::Xz, Plane::Yz];
fn station(route: &str, h: f64) -> f64 {
    match route {
        "base" | "zero" => 0.,
        "-" => -h,
        _ => h,
    }
}
fn reversed(route: &str) -> bool {
    route.ends_with('-') && route != "-"
}
#[derive(Debug, Copy, Clone)]
enum Shape {
    Circle,
    Rect,
    Slot,
    D,
}
use Shape::*;

#[derive(Debug, Copy, Clone)]
struct Grid {
    plane: Plane,
    route: &'static str,
    index: usize,
}
impl Grid {
    fn local(self, [x, y]: P2) -> P2 {
        match self.route {
            "turn" => [y, -x],
            "shift" => [x - [9., 17.][self.index], y],
            s if reversed(s) && self.plane == Plane::Xz => [x, -y],
            s if reversed(s) => [-x, y],
            _ => [x, y],
        }
    }
    fn height(self) -> f64 {
        station(self.route, [40., 80.][self.index])
    }
    fn draw(self, d: &mut Document, id: ItemId, shape: Shape, r: f64, c: P2) {
        let pt = |x: f64, y: f64| self.local([c[0] + r * x, c[1] + r * y]);
        match shape {
            Circle => {
                d.try_sketch_add(
                    id,
                    Outline::Circle {
                        center: self.local(c),
                        radius: r,
                    },
                )
                .unwrap();
            }
            Rect => {
                let size = if self.route == "turn" {
                    [r, 2. * r]
                } else {
                    [2. * r, r]
                };
                d.try_sketch_add(
                    id,
                    Outline::Rect {
                        center: self.local(c),
                        size,
                    },
                )
                .unwrap();
            }
            Slot => {
                d.sketch_slot(id, pt(-0.5, 0.), pt(0.5, 0.), r).unwrap();
            }
            D => {
                let start = pt(-1., -1.);
                d.sketch_add_path(
                    id,
                    start,
                    &[
                        Segment::Line { to: pt(0., -1.) },
                        Segment::Arc {
                            through: pt(1., 0.),
                            to: pt(0., 1.),
                        },
                        Segment::Line { to: pt(-1., 1.) },
                        Segment::Line { to: start },
                    ],
                    &[],
                )
                .unwrap();
            }
        }
    }
    // Curve ids under bottom, right, top, left. A rectangle starts at its local low corner.
    // A slot starts to the right of its directed centreline. D is traced in world order.
    fn curves(self, shape: Shape) -> [u32; 4] {
        match shape {
            Circle => [1; 4],
            Rect if self.route == "turn" => [4, 1, 2, 3],
            Rect if reversed(self.route) && self.plane != Plane::Xz => [1, 4, 3, 2],
            Rect | Slot if reversed(self.route) => [3, 2, 1, 4],
            Rect | Slot | D => [1, 2, 3, 4],
        }
    }
}

#[derive(Debug)]
struct Cell {
    grids: [Grid; 2],
    shape: Shape,
    r: f64,
    off: bool,
    ids: [ItemId; 2],
    loft: ItemId,
    first: ItemId,
    miss: f64,
}
impl Cell {
    fn refusal(&self) -> Option<&'static str> {
        let [a, b] = self.grids;
        if a.plane != b.plane {
            Some("The loft section planes must be parallel.")
        } else if a.height() == b.height() {
            Some("Two loft sections lie on the same plane.")
        } else {
            None
        }
    }
    fn exact(&self) -> bool {
        matches!(self.shape, Circle | Rect) || self.r == 8. && !self.off
    }
    fn volume(&self) -> f64 {
        let h = (self.grids[1].height() - self.grids[0].height()).abs();
        // A slot is a square and two half circles. D is a 1 by 2 rectangle and a half circle.
        let k = match self.shape {
            Circle => PI,
            Rect => 2.,
            Slot => 1. + PI / 4.,
            D => 2. + PI / 2.,
        };
        k * h * if self.r == 8. { 64. } else { 409. / 3. }
    }
    fn names(&self, m: &Mesh, first_index: usize) -> Result<(), String> {
        let [a, b] = self.grids;
        let low = usize::from(a.height() > b.height());
        let first = self.ids[first_index];
        let (u, v, n) = plane_axes(a.plane);
        let curves = self.grids[first_index].curves(self.shape);
        let mut actual = vec![];
        for (i, f) in m.face_info.iter().enumerate() {
            let normal = f.normal.unwrap_or([0.; 3]);
            let (role, parent, curve) = if dot(n, normal).abs() > 0.99999 {
                let cap = if dot(n, normal) < 0. { low } else { 1 - low };
                if (dot(n, f.middle) - self.grids[cap].height()).abs() > 1e-6 {
                    return Err("misplaced cap".into());
                }
                ("section cap", self.ids[cap], None)
            } else {
                let x = dot(u, normal);
                let y = dot(v, normal);
                let side = if matches!(self.shape, Circle) {
                    0
                } else if f.normal.is_none() {
                    if dot(u, f.middle) > 2. {
                        1
                    } else {
                        3
                    }
                } else if x.abs() > y.abs() {
                    if x > 0. {
                        1
                    } else {
                        3
                    }
                } else if y > 0. {
                    2
                } else {
                    0
                };
                ("side", first, Some(curves[side]))
            };
            let Some(name) = m.face_name(i) else {
                return Err(format!("unnamed {role} {curve:?}"));
            };
            let good = matches!(name.faces.as_slice(),[s] if s.role==role&&s.item==self.loft&&s.curve==curve&&matches!(s.parents.as_slice(),[p] if p.role=="section"&&p.item==parent));
            if !good {
                return Err(format!(
                    "wanted {role} {parent} {curve:?}, got {:?}",
                    name.faces
                ));
            }
            actual.push((parent, curve));
        }
        actual.sort();
        actual.dedup();
        if actual.len() != if matches!(self.shape, Circle) { 3 } else { 6 }
            || actual.len() != m.face_info.len()
        {
            return Err(format!("missing or duplicate face {actual:?}"));
        }
        Ok(())
    }
}

#[derive(Default)]
struct Counts {
    cells: usize,
    exact: usize,
    refused: usize,
    wrong_exact: usize,
    wrong_volume: usize,
    wrong_order: usize,
    wrong_names: usize,
    wrong_words: usize,
}
impl Counts {
    fn check(&mut self, c: &Cell, result: Result<&Mesh, &str>) {
        self.cells += 1;
        if let Some(reason) = c.refusal() {
            assert_eq!(result.err(), Some(reason), "{c:?}");
            self.refused += 1;
            return;
        }
        let m = result.unwrap_or_else(|why| panic!("{c:?}: {why}"));
        self.exact += usize::from(m.exact);
        let first_index = usize::from(c.grids[0].height() > c.grids[1].height());
        let first = c.ids[first_index];
        if first != c.first {
            self.wrong_order += 1;
        }
        if c.exact() != m.exact {
            if self.wrong_exact < 5 {
                eprintln!("exactness {c:?}: {:?}", m.approximation_reason());
            }
            self.wrong_exact += 1;
        }
        let v = m.shown_volume(c.miss);
        if !v.shown().is_finite()
            || !v.error.is_finite()
            || (v.shown() - c.volume()).abs() > solid_engine::shown_step(v.error)
            || m.exact && (m.volume - c.volume()).abs() > 0.0005
        {
            if self.wrong_volume < 5 {
                eprintln!("{c:?}: volume {} vs {}", m.volume, c.volume())
            }
            self.wrong_volume += 1;
        }
        if m.exact {
            if let Err(reason) = c.names(m, first_index) {
                if self.wrong_names < 8 {
                    eprintln!("names {c:?}: {reason}")
                }
                self.wrong_names += 1;
            }
        } else if !c.exact()
            && m.approximation_reason()
                != Some("an exact loft needs identical outlines here, directly in line")
        {
            self.wrong_words += 1;
        }
    }
}

// All parallel route pairs. For every ordered pair of different axes also
// sample base-to-offset, direct-to-midway and face-to-direct.
fn grid_pairs() -> Vec<[Grid; 2]> {
    let mut pairs = vec![];
    for p in PLANES {
        for q in PLANES {
            for a in ROUTES {
                for b in ROUTES {
                    if p == q
                        || matches!(
                            (a, b),
                            ("base", "+") | ("direct-", "mid+") | ("face+", "direct+")
                        )
                    {
                        pairs.push([
                            Grid {
                                plane: p,
                                route: a,
                                index: 0,
                            },
                            Grid {
                                plane: q,
                                route: b,
                                index: 1,
                            },
                        ]);
                    }
                }
            }
        }
    }
    pairs
}

fn drawings() -> impl Iterator<Item = (Shape, f64, bool)> {
    [Circle, Rect, Slot, D].into_iter().flat_map(|shape| {
        [8., 15.]
            .into_iter()
            .flat_map(move |r| [false, true].map(|off| (shape, r, off)))
    })
}

// Resolve each pair's supports once. Each drawing starts with a fresh copy
// of that document, and the worker still builds all of its dependencies.
struct Pair {
    empty: String,
    grids: [Grid; 2],
    ids: [ItemId; 2],
    frames: [SketchFrame; 2],
}
impl Pair {
    fn new(grids: [Grid; 2], e: &mut MeshEngine) -> Self {
        let mut d = Document::new();
        let [(i, f), (j, g)] =
            grids.map(|grid| section(&mut d, e, grid.plane, grid.route, grid.index));
        Self {
            empty: d.to_json(),
            grids,
            ids: [i, j],
            frames: [f, g],
        }
    }
    fn draw(&self, shape: Shape, r: f64, off: bool) -> Document {
        let mut d = Document::from_json(&self.empty).unwrap();
        self.grids[0].draw(&mut d, self.ids[0], shape, 8., [2., 3.]);
        self.grids[1].draw(
            &mut d,
            self.ids[1],
            shape,
            r,
            if off { [8., 0.] } else { [2., 3.] },
        );
        d
    }
}

// A new command is independent of selection direction. A stored feature
// already owns its order. In the old exact cases with two negative normals,
// the high section came first. Check those identities after a file round trip.
#[test]
fn stored_reversed_pairs_keep_their_first_section_and_sides() {
    let mut e = MeshEngine::new();
    let mut checked = 0;
    for grids in grid_pairs() {
        let [a, b] = grids;
        if a.plane != b.plane || !reversed(a.route) || !reversed(b.route) {
            continue;
        }
        // On Top and Right direct sketches and reference planes had
        // different frame encodings and were outside the old exact set.
        if a.plane != Plane::Xy && (a.route == "direct-") != (b.route == "direct-") {
            continue;
        }
        let pair = Pair::new(grids, &mut e);
        let [i, j] = pair.ids;
        for (shape, r, off) in drawings() {
            let mut cell = Cell {
                grids,
                shape,
                r,
                off,
                ids: [i, j],
                first: j,
                loft: 0,
                miss: 0.,
            };
            if !cell.exact() {
                continue;
            }
            let mut d = pair.draw(shape, r, off);
            cell.loft = d
                .commit_built_section(
                    d.revision(),
                    &Kind::Loft {
                        sections: vec![j, i],
                    },
                )
                .unwrap();
            let saved = Document::from_json(&d.to_json()).unwrap();
            assert!(
                matches!(&saved.item(cell.loft).unwrap().kind,Kind::Loft {sections} if sections==&[j,i])
            );
            let mesh = e.build(&saved.tagged_solid_of(cell.loft).unwrap()).unwrap();
            assert!(
                mesh.exact && (mesh.volume - cell.volume()).abs() < 0.0005,
                "{cell:?}"
            );
            cell.names(&mesh, 1)
                .unwrap_or_else(|why| panic!("{cell:?}: {why}"));
            checked += 1;
        }
    }
    assert_eq!(checked, 590);
}

#[test]
fn two_sections_on_every_pair_of_sketch_grids() {
    let (tx, rx) = mpsc::channel();
    let w = DisplayWorker::new(move || {
        let _ = tx.send(());
    });
    assert!(w.refines());
    let mut e = MeshEngine::new();
    let mut rows = Vec::new();
    let mut jobs = vec![];
    let mut rev = 0;
    let mut count = Counts::default();
    let wait = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
    let mut run = |rows: &mut Vec<Cell>, jobs: &mut Vec<(u64, Solid)>| {
        rev += 1;
        let mut left = jobs.len();
        if left == 0 {
            return;
        }
        w.submit(Job {
            revision: rev,
            bodies: std::mem::take(jobs),
        });
        let mut deadline = Instant::now() + wait;
        while left > 0 {
            while let Some((built, done)) = w.poll() {
                if !done {
                    continue;
                }
                assert_eq!(built.revision, rev);
                for (idx, res) in built.bodies {
                    let row = &rows[idx as usize];
                    count.check(row, res.as_deref().map_err(|e| e.message.as_str()));
                    left -= 1;
                    deadline = Instant::now() + wait;
                }
            }
            if left > 0 {
                rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .unwrap_or_else(|_| {
                        panic!("waiting for {left} final Loft bodies of batch {rev}")
                    });
            }
        }
        assert!(w.take_failure().is_none());
        rows.clear();
    };
    for grids in grid_pairs() {
        let pair = Pair::new(grids, &mut e);
        for (shape, r, off) in drawings() {
            let mut d = pair.draw(shape, r, off);
            let [i, j] = pair.ids;
            let (kind, candidate) = d
                .loft_candidate(&pair.ids, |id| Some(pair.frames[usize::from(id == j)]))
                .unwrap();
            let Kind::Loft { ref sections } = kind else {
                unreachable!()
            };
            let mut cell = Cell {
                grids,
                shape,
                r,
                off,
                ids: [i, j],
                first: sections[0],
                loft: 0,
                miss: 0.,
            };
            let solid = if cell.refusal().is_some() {
                candidate
            } else {
                cell.loft = d.commit_built_section(d.revision(), &kind).unwrap();
                cell.miss = d.sketch_miss(cell.loft);
                d.tagged_solid_of(cell.loft).unwrap()
            };
            jobs.push((rows.len() as u64, solid));
            rows.push(cell);
            if jobs.len() >= 160 {
                run(&mut rows, &mut jobs);
            }
        }
    }
    run(&mut rows, &mut jobs);
    eprintln!(
        "Loft grids: {} cells, {} exact, {} refused. Wrong exactness {}, volume {}, order {}, names {}, words {}",
        count.cells,
        count.exact,
        count.refused,
        count.wrong_exact,
        count.wrong_volume,
        count.wrong_order,
        count.wrong_names,
        count.wrong_words
    );
    assert_eq!(
        [
            count.cells,
            count.exact,
            count.refused,
            count.wrong_exact,
            count.wrong_volume,
            count.wrong_order,
            count.wrong_names,
            count.wrong_words
        ],
        [14160, 8550, 480, 0, 0, 0, 0, 0]
    );
}

// The old mesh-only finish wrote a point without a name. Each test
// distinguishes the rims by the volume removed. At distance z from an end
// the untrimmed radius is r+kz, k=+/-7/40 (stock frustum 17132.151938 mm³;
// dihedral angle 99.926° at r=8, 80.074° at r=15).
// - Fillet of radius t=2: arc centre (r+t(k-sqrt(1+k^2)),t), tangent at
//   z=t(1-k/sqrt(1+k^2)); integrate pi*R(z)^2 to there -> 17104.795530
//   (r=8) and 17017.324415 (r=15).
// - Chamfer of Size s=1 measured along each adjacent face (decisions N-412,
//   N-445, N-522, N-529): cap rail at r_cap = r - s, wall rail at
//   z = s / sqrt(1+k^2), r_wall = r + k*z (rolling-ball radius s*tan(a/2));
//   subtracting the bevel frustum pi*z/3 * ((r^2 + r*r_wall + r_wall^2) -
//   (r_cap^2 + r_cap*r_wall + r_wall^2)) gives 17108.249129 (r=8; removed
//   23.902808 vs old rolling-ball-1 17115.181897) and 17086.942806 (r=15;
//   removed 45.209132 vs old rolling-ball-1 17068.435913).
#[test]
fn old_points_finish_their_own_rim_and_a_fixed_sketch_stays_fixed() {
    use solid_model::FixedFace;
    let mut d = Document::new();
    let ids = [(8., 0., 0.), (15., -40., 180.)].map(|(radius, z, y)| {
        let id = d.add_sketch(Plane::Xy);
        d.set_rotation(id, [0., y, 0.]);
        d.set_position(id, [0., 0., z]);
        d.try_sketch_add(
            id,
            Outline::Circle {
                center: [0., 0.],
                radius,
            },
        )
        .unwrap();
        id
    });
    let loft = d.loft(&ids).unwrap();
    let mut engine = MeshEngine::new();
    for (point, volumes) in [
        ([-8., 0., 0.], [17104.795530, 17108.249129]),
        ([-15., 0., -40.], [17017.324415, 17086.942806]),
    ] {
        for (fillet, volume) in [true, false].into_iter().zip(volumes) {
            let mut part = Document::from_json(&d.to_json()).unwrap();
            let id = if fillet {
                part.fillet(loft, 2., vec![point])
            } else {
                part.chamfer(loft, 1., vec![point])
            }
            .unwrap();
            let saved = part.to_json();
            let reopened = Document::from_json(&saved).unwrap();
            let mesh = engine
                .build(&reopened.tagged_solid_of(id).unwrap())
                .unwrap();
            assert!(
                mesh.exact && (mesh.volume - volume).abs() < 0.0005,
                "{point:?} {fillet} {}",
                mesh.volume
            );
            assert_eq!(reopened.to_json(), saved);
        }
    }
    let fixed = d
        .add_face_sketch_placed(
            Plane::Xy,
            [0.; 3],
            [0.; 3],
            Some((FixedFace::Triangles, loft)),
        )
        .unwrap();
    d.try_sketch_add(
        fixed,
        Outline::Circle {
            center: [0.; 2],
            radius: 2.,
        },
    )
    .unwrap();
    let mut reopened = Document::from_json(&d.to_json()).unwrap();
    reopened.set_position(loft, [0., 0., 5.]);
    let Kind::Sketch(sketch) = &reopened.item(fixed).unwrap().kind else {
        unreachable!()
    };
    assert_eq!(sketch.fixed_face, Some(FixedFace::Triangles));
    assert!(sketch.attachment.is_none());
    assert_eq!(reopened.section(fixed).unwrap().frame.position, [0.; 3]);
}
