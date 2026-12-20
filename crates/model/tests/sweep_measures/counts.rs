use super::*;
use solid_model::{Axis, CombineMode, Document, FixedFace, PatternKind, Shape, ShapeKind};
const OPS: [&str; 14] = [
    "stock",
    "wall_hole",
    "end_hole",
    "end_fillet",
    "end_chamfer",
    "wall_fillet",
    "wall_chamfer",
    "shell",
    "boss",
    "cut",
    "pattern",
    "mirror",
    "box_cut",
    "join_sweep",
];
fn stock(r: f64, k: &str, p: &str) -> (Document, u64) {
    let (solid, _) = sweep(r, k, p, r / 2.);
    let Solid::Sweep { profile, path } = solid else { unreachable!() };
    let mut d = Document::new();
    let a = d.add_sketch(Plane::Yz);
    for o in profile.profile.outlines {
        d.try_sketch_add(a, o).unwrap();
    }
    let b = d.add_sketch(Plane::Xy);
    d.sketch_add_path(b, path.start, &path.segments, &[]).unwrap();
    let id = d.sweep(a, b).unwrap();
    (d, id)
}
fn dist(a: P3, b: P3) -> f64 {
    (0..3).map(|j| (a[j] - b[j]).powi(2)).sum()
}
fn wall(m: &Mesh, aim: P3) -> FacePick {
    let [a, b, c] = m
        .face_triangles()
        .map(|(_, t)| t)
        .min_by(|a, b| dist(mid(*a), aim).total_cmp(&dist(mid(*b), aim)))
        .unwrap();
    let u: P3 = std::array::from_fn(|i| b[i] - a[i]);
    let v: P3 = std::array::from_fn(|i| c[i] - a[i]);
    let n: P3 = std::array::from_fn(|j| u[(j + 1) % 3] * v[(j + 2) % 3] - u[(j + 2) % 3] * v[(j + 1) % 3]);
    let h = dist(n, [0.; 3]).sqrt();
    FacePick { point: mid([a, b, c]), normal: n.map(|x| x / h) }
}
fn mid([a, b, c]: [P3; 3]) -> P3 {
    std::array::from_fn(|j| (a[j] + b[j] + c[j]) / 3.)
}
fn edge(m: &Mesh, aim: P3) -> P3 {
    m.edges
        .iter()
        .map(|e| std::array::from_fn(|j| (e[0][j] as f64 + e[1][j] as f64) / 2.))
        .min_by(|a, b| dist(*a, aim).total_cmp(&dist(*b, aim)))
        .unwrap()
}
fn append(d: &mut Document, b: u64, m: &Mesh, r: f64, k: &str, p: &str, op: &str) -> u64 {
    let s = r / 2.;
    let off = if p == "in" { s / 4. } else { 0. };
    let y = if p == "tube" { -0.375 * s } else { off };
    let end = FacePick { point: [0., y, 0.], normal: [-1., 0., 0.] };
    let outer = off - if p == "in" { 0.375 * s } else { 0.5 * s };
    let x0 = if k == "LAL" { r } else { 0. };
    let xy = |delta: f64, z: f64| {
        if k == "line" {
            [r, delta, z]
        } else {
            let q = (r - delta) * std::f64::consts::FRAC_1_SQRT_2;
            [x0 + q, r - q, z]
        }
    };
    let pick = || wall(m, xy(outer, 0.));
    match op {
        "stock" => b,
        "wall_hole" | "end_hole" | "pattern" => {
            let a = if op == "wall_hole" || k == "closed" { pick() } else { end };
            let h = d.hole(b, s * 0.1, Some(s * 0.15), a).unwrap();
            if op != "pattern" {
                h
            } else {
                d.pattern(h, PatternKind::Linear { axis: Axis::Z, spacing: s * 0.15, count: 2 }).unwrap()
            }
        }
        "end_fillet" | "end_chamfer" | "wall_fillet" | "wall_chamfer" => {
            let a = if op.starts_with("end") { [0., outer, 0.] } else { xy(outer, s / 2.) };
            let pts = vec![edge(m, a)];
            if op.ends_with("fillet") {
                d.fillet(b, s * 0.04, pts).unwrap()
            } else {
                d.chamfer(b, s * 0.04, pts).unwrap()
            }
        }
        "shell" => d.shell(b, s * 0.045, Some(end)).unwrap(),
        "boss" | "cut" => {
            let sk =
                d.add_face_sketch_placed(Plane::Yz, end.point, [0.; 3], Some((FixedFace::Triangles, b))).unwrap();
            d.try_sketch_add(sk, circle(0.06 * s)).unwrap();
            let (mode, h) =
                if op == "boss" { (CombineMode::Union, -0.15 * s) } else { (CombineMode::Cut, 0.15 * s) };
            d.extrude_on_body(mode, b, sk, h).unwrap().0
        }
        "mirror" => d.mirror_with_mode(b, Plane3::Yz, 0., true, true).unwrap(),
        "box_cut" => {
            let tool = d.add(ShapeKind::Box);
            d.set_shape(tool, Shape::Box { width: 0.22 * s, height: 0.31 * s, depth: 2. * s });
            d.set_position(tool, xy(off, 0.));
            d.combine(CombineMode::Cut, &[b, tool]).unwrap()
        }
        "join_sweep" => {
            let pos = xy(off, -s);
            let sk = d.add_sketch_placed(Plane::Xy, pos, [0.; 3]).unwrap();
            d.try_sketch_add(sk, circle(s * 0.12)).unwrap();
            let a = d.add_sketch_placed(Plane::Yz, pos, [0.; 3]).unwrap();
            d.sketch_add_path(a, [0.; 2], &[Segment::Line { to: [-2. * s, 0.] }], &[]).unwrap();
            let sw = d.sweep(sk, a).unwrap();
            d.combine(CombineMode::Union, &[b, sw]).unwrap()
        }
        _ => unreachable!(),
    }
}

// Count selectable planar patches, connected curved walls and continuous
// edge chains. Only hold the cells already right before ii-a. In particular
// sweepfaces1 leaves no bent Shell or closed-path wall finish to hold yet.
fn expected(r: f64, path: &str, shape: &str, op: &str) -> Option<(usize, usize)> {
    let closed = path == "closed";
    let straight = path == "line";
    let legs = path == "LAL";
    let tube = shape == "tube";
    let rect = matches!(shape, "square" | "in");
    let ring = match shape {
        "round" => (1, 0),
        "tube" => (2, 0),
        _ => (4, 4),
    };
    let (faces, edges) = if closed {
        ring
    } else if tube {
        (4, 4)
    } else if !rect {
        (3, 2)
    } else if legs {
        (10, 12)
    } else {
        (6, 12)
    };
    let add = |f, e| Some((faces + f, edges + e));
    match op {
        "stock" => add(0, 0),
        "wall_hole" => add(2, 2), // bore and floor
        "pattern" => add(4, 4),
        // A through box has four walls, four corners and two four-sided rims
        // per layer. The joined round post has two ends and two exposed sides,
        // plus a third length of wall where it crosses a tube's cavity.
        "box_cut" if straight && !rect => None,
        "box_cut" if tube => add(8, 24),
        "box_cut" => add(4, 12),
        "join_sweep" if straight && !rect => None,
        "join_sweep" if tube => add(5, 6),
        "join_sweep" => add(4, 4),
        _ if closed => None,
        "end_hole" | "boss" | "cut" => add(2, 2),
        "mirror" if path == "180" => Some(ring),
        "mirror" if legs && rect => add(4, 0),
        "mirror" => add(0, 0),
        // One rim becomes two. At R30 the round finish already loses a
        // boundary on main. The smaller R5 ends must keep all three circles
        // (five for a tube), even though the adjacent wall bends.
        "end_fillet" if !rect && !straight && r == 5. => add(1, 1),
        "end_chamfer" if !rect => add(1, 1),
        "end_chamfer" => add(1, 3),
        "wall_fillet" if rect && !straight && r == 5. => add(1, 3),
        // Two planar bevels and a conical patch on the line-arc-line.
        "wall_chamfer" if rect && legs && r == 30. => add(3, 3),
        "wall_chamfer" if rect && !legs => add(1, 3),
        "shell" if straight => Some(if rect {
            (11, 24)
        } else if tube {
            (8, 8)
        } else {
            (5, 4)
        }),
        _ => None,
    }
}

#[test]
fn later_faces_and_edges_stay_whole() {
    for r in [5., 30.] {
        for path in ["90", "180", "LAL", "S", "closed", "line"] {
            for shape in ["square", "round", "in", "tube"] {
                let (doc, b) = stock(r, path, shape);
                let mut engine = MeshEngine::new();
                let m = engine.build(&doc.tagged_solid_of(b).unwrap()).unwrap();
                let saved = doc.to_json();
                for op in OPS {
                    let Some(hand) = expected(r, path, shape, op) else { continue };
                    let case = format!("{path}_R{r}_{shape} {op}");
                    let mut d = Document::from_json(&saved).unwrap();
                    let id = append(&mut d, b, &m, r, path, shape, op);
                    let d = Document::from_json(&d.to_json()).unwrap();
                    let body = d.tagged_solid_of(id).unwrap();
                    let result = engine.build(&body).unwrap_or_else(|e| panic!("{case} failed: {e:?}"));
                    assert_eq!((result.face_info.len(), result.edge_info.len()), hand, "{case} (faces, edges)");
                }
            }
        }
    }
}
