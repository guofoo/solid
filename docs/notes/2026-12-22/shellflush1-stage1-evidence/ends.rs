use solid_engine::{FacePick, MeshEngine, Outline, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId, Kind};
use std::fs;
use std::time::Duration;

fn rect_sketch(d: &mut Document, z: f64, center: [f64; 2], size: [f64; 2]) -> ItemId {
    let sk = d
        .add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3])
        .unwrap();
    d.sketch_centre_rectangle(sk, center, size, None, false, &[])
        .unwrap();
    sk
}

fn poly_sketch(d: &mut Document, plane: Plane, pos: [f64; 3], pts: &[[f64; 2]]) -> ItemId {
    let sk = d.add_sketch_placed(plane, pos, [0.; 3]).unwrap();
    d.sketch_add(
        sk,
        Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        },
    )
    .unwrap();
    sk
}

fn add_draft_rect(d: &mut Document, size: [f64; 2], h: f64, k: f64) -> ItemId {
    let sk = rect_sketch(d, 0., [0., 0.], size);
    let b = d.extrude(sk, h).unwrap();
    if k != 0. {
        d.set_extrude_draft(b, k.atan().to_degrees()).unwrap();
    }
    b
}

fn add_rib_xz(
    d: &mut Document,
    base: ItemId,
    z: f64,
    x0: f64,
    x1: f64,
    h: f64,
    thick: f64,
) -> ItemId {
    let sk = d.add_sketch(Plane::Xz);
    let p = |u, hh: f64| [u, -hh];
    d.sketch_add_path(
        sk,
        p(x0, z),
        &[p(x0, z + h), p(x1, z + h), p(x1, z)].map(|to| Segment::Line { to }),
        &[],
    )
    .unwrap();
    d.commit_built_section(
        d.revision(),
        &Kind::Rib {
            source: base,
            sketch: sk,
            thickness: thick,
            flipped: false,
        },
    )
    .unwrap()
}

fn add_boss_or_pocket(
    d: &mut Document,
    base: ItemId,
    z: f64,
    center: [f64; 2],
    size: [f64; 2],
    height: f64,
    cut: bool,
) -> ItemId {
    let sk = rect_sketch(d, z, center, size);
    let tool = d.extrude(sk, if cut { -height } else { height }).unwrap();
    d.combine(
        if cut {
            CombineMode::Cut
        } else {
            CombineMode::Union
        },
        &[base, tool],
    )
    .unwrap()
}
#[test]
fn tracked_shells() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for line in std::fs::read_to_string(
        std::path::Path::new(&std::env::var("P").unwrap()).join("m-tracked.tsv"),
    )
    .unwrap()
    .lines()
    .skip(1)
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[2] == "[]" {
            continue;
        }
        let d = solid_model::Document::open(&root.join(f[0])).unwrap();
        for id in f[2].trim_matches(['[', ']']).split(',') {
            let id = id.trim().parse().unwrap();
            if let Some(s) = d.tagged_solid_of(id) {
                for (j, mut e) in [
                    solid_engine::MeshEngine::new(),
                    solid_engine::MeshEngine::mesh_only(),
                ]
                .into_iter()
                .enumerate()
                {
                    let result = e.build_within(&s, std::time::Duration::from_secs(120));
                    let word = match result {
                        Ok(m) => format!("{}\t{}\t{}", m.exact, m.volume, m.area),
                        Err(err) => format!("err\t-\t{}", err.message),
                    };
                    eprintln!("TRACK\t{}\t{id}\t{j}\t{word}", f[0]);
                }
            } else {
                eprintln!("TRACK\t{}\t{id}\t-\tmissing\t-\t-", f[0]);
            }
        }
    }
}
fn run(row: &str) {
    let v: Vec<_> = row.split_whitespace().collect();
    let (name, kind) = (v[0], v[1]);
    let [k, t, g, w, l, h] = std::array::from_fn(|i| v[i + 2].parse::<f64>().unwrap());
    let mut d = Document::new();
    let x = if kind == "chamfer" {
        70.
    } else {
        80. - 40. * k
    };
    let mut b = match kind {
        "loft" => {
            let lo = rect_sketch(&mut d, 0., [0.; 2], [160., 140.]);
            let hi = rect_sketch(&mut d, 40., [0.; 2], [144., 126.]);
            d.loft(&[lo, hi]).unwrap()
        }
        "draft" => add_draft_rect(&mut d, [160., 140.], 40., k),
        "draftcut" => add_draft_rect(&mut d, [160., 140.], 40., 0.),
        "chamfer" => {
            let bx = add_draft_rect(&mut d, [160., 140.], 40., 0.);
            d.chamfer(bx, 10., vec![[80., 0., 40.]]).unwrap()
        }
        _ => {
            let mut pts = [
                [-80., 0.],
                [80., 0.],
                [x, -40.],
                [if kind == "wedge" { -x } else { -80. }, -40.],
            ];
            if kind == "reverse" {
                pts.reverse();
            }
            let sk = poly_sketch(&mut d, Plane::Xz, [0., -70., 0.], &pts);
            d.extrude(sk, 140.).unwrap()
        }
    };
    let mut y = 0.;
    let mut depth = l;
    let mut width = w;
    if kind == "step" {
        depth = 140.;
    }
    if matches!(kind, "half" | "minimum") {
        depth = 70.;
        y = 35.;
    }
    if matches!(kind, "strip" | "minimum") {
        width = x + 80.;
    }
    let right = x - g;
    b = match kind {
        "bare" => b,
        "rib" => add_rib_xz(&mut d, b, 40., x - w, x, h, l),
        "cylinder" => {
            let sk = d
                .add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3])
                .unwrap();
            d.sketch_add(
                sk,
                Outline::Circle {
                    center: [x - l / 2., 0.],
                    radius: l / 2.,
                },
            )
            .unwrap();
            let post = d.extrude(sk, h).unwrap();
            d.combine(CombineMode::Union, &[b, post]).unwrap()
        }
        "two" => {
            let sk = poly_sketch(
                &mut d,
                Plane::Xz,
                [0., -l / 2., 0.],
                &[
                    [x - w, -40.],
                    [x, -40.],
                    [x - 0.1 * h, -40. - h],
                    [x - w, -40. - h],
                ],
            );
            let boss = d.extrude(sk, l).unwrap();
            d.combine(CombineMode::Union, &[b, boss]).unwrap()
        }
        _ => add_boss_or_pocket(
            &mut d,
            b,
            40.,
            [right - width / 2., y],
            [width, depth],
            h,
            kind == "pocket",
        ),
    };
    if kind == "draftcut" {
        let sk = poly_sketch(
            &mut d,
            Plane::Xz,
            [0., -71., 0.],
            &[[80., 0.], [85., 0.], [85., -40.], [x, -40.]],
        );
        let tool = d.extrude(sk, 142.).unwrap();
        b = d.combine(CombineMode::Cut, &[b, tool]).unwrap();
    }
    if kind.starts_with("mirror") {
        b = d
            .mirror_with_mode(
                b,
                if kind == "mirrorX" {
                    solid_engine::Plane3::Yz
                } else {
                    solid_engine::Plane3::Xz
                },
                0.,
                false,
                true,
            )
            .unwrap();
    }
    let mut picks = vec![];
    if !matches!(kind, "none" | "top") {
        picks.push(FacePick {
            point: [0.; 3],
            normal: [0., 0., -1.],
        });
    }
    if matches!(kind, "top" | "both") {
        picks.push(FacePick {
            point: [x - w / 2., 0., 40. + h],
            normal: [0., 0., 1.],
        });
    }
    let id = d.shell_faces(b, t, picks).unwrap();
    let s = d.tagged_solid_of(id).unwrap();
    let r = MeshEngine::new().build_within(&s, Duration::from_secs(120));
    let mesh = match r {
        Ok(m) => m,
        Err(e) => {
            eprintln!(
                "ROW\t{name}\trefused\t{}",
                e.message.replace(['\t', '\n'], " ")
            );
            return;
        }
    };
    let mut tv = 0.;
    let mut ta = 0.;
    let targets =
        fs::read_to_string(std::path::Path::new(&std::env::var("D").unwrap()).join("targets.tsv"))
            .unwrap();
    let mut line = targets
        .lines()
        .find(|r| r.split_whitespace().next() == Some(name))
        .unwrap()
        .split_whitespace()
        .skip(1);
    let [hv, ha] = std::array::from_fn(|_| line.next().unwrap().parse::<f64>().unwrap());
    let goals: Vec<[f64; 3]> = line
        .map(|p| {
            let mut xyz = p.split(',');
            std::array::from_fn(|_| xyz.next().unwrap().parse::<f64>().unwrap())
        })
        .collect();
    let mut nearest = vec![(f64::INFINITY, [0.; 3]); goals.len()];

    for (_, [a, b, c]) in mesh.face_triangles() {
        let u: [f64; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let v: [f64; 3] = std::array::from_fn(|i| c[i] - a[i]);
        let n =
            [0, 1, 2].map(|i| u[(i + 1) % 3] * v[(i + 2) % 3] - v[(i + 1) % 3] * u[(i + 2) % 3]);
        tv += (0..3).map(|i| a[i] * n[i]).sum::<f64>() / 6.;
        ta += n.iter().map(|x| x * x).sum::<f64>().sqrt() / 2.;

        for p in [a, b, c] {
            for (target, best) in goals.iter().zip(&mut nearest) {
                let d2 = (0..3).map(|i| (p[i] - target[i]).powi(2)).sum::<f64>();
                if d2 < best.0 {
                    *best = (d2, p);
                }
            }
        }
    }
    let ends: Vec<_> = nearest
        .iter()
        .map(|(_, [a, b, c])| format!("{a:.9},{b:.9},{c:.9}"))
        .collect();
    if matches!(
        name,
        "minimum" | "loft0.05" | "loft3.95" | "wedge0.05" | "wedge3.95"
    ) {
        let pass = mesh.exact
            && (mesh.volume - hv).abs() < 1e-6
            && (mesh.area - ha).abs() < 1e-6
            && (tv - hv).abs() < 1e-6
            && (ta - ha).abs() < 1e-6
            && nearest.iter().all(|x| x.0 < 1e-12);
        eprintln!("CHECKEND\t{name}\t{pass}");
    }
    let (v, a) = (mesh.shown_volume(0.), mesh.shown_area(0.));
    let show = |x: Option<f64>| x.map(|x| format!("{x:.3}")).unwrap_or("na".to_string());
    eprintln!(
        "ROW\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{tv}\t{ta}\t{}",
        if mesh.exact { "exact" } else { "tri" },
        mesh.volume,
        mesh.area,
        show(v.readable(None)),
        show(a.readable(None)),
        solid_engine::shown_step(v.error),
        solid_engine::shown_step(a.error),
        v.error,
        a.error,
        ends.into_iter().collect::<Vec<_>>().join(" ")
    );
}
#[test]
fn matrix() {
    for row in
        fs::read_to_string(std::path::Path::new(&std::env::var("D").unwrap()).join("cases.tsv"))
            .unwrap()
            .lines()
            .take(100)
    {
        eprintln!("START {row}");
        if std::panic::catch_unwind(|| run(row)).is_err() {
            eprintln!("ROW\t{}\tpanic", row.split_whitespace().next().unwrap());
        }
    }
}
