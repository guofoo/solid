use solid_engine::{
    shown_step, BoolMode, Bounded, FacePick, MeshEngine, Outline, PatternStep, Plane, Plane3,
    Profile, Segment, Solid,
};
use solid_model::Document;
use std::{env, fs, io::Write, path::PathBuf, time::Duration};
fn measure(b: Bounded) -> String {
    let val = b
        .readable(None)
        .map(|x| format!("{x:.3}"))
        .unwrap_or("-".to_string());
    format!("{}\t{}\t{}\t{}", b.value, b.error, shown_step(b.error), val)
}
fn record(id: &str, s: &Solid, miss: f64, mode: &str) {
    println!("STARTROW {id}");
    std::io::stdout().flush().unwrap();
    let mut e = if mode == "mesh" {
        MeshEngine::mesh_only()
    } else {
        MeshEngine::new()
    };
    match e.build_within(s, Duration::from_secs(120)) {
        Err(err) => println!(
            "DATA\t{id}\trefused\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{}",
            err.message.replace(['\n', '\t'], " ")
        ),
        Ok(m) => {
            let why = m.approximation_reason().unwrap_or("-");
            let route = if m.exact {
                "exact"
            } else if why.contains("built as before") {
                "L3"
            } else if id.starts_with("C-cyl-") || why.contains("in triangles on the exact") || !m.finish_runs.is_empty() {
                "L2"
            } else {
                "mesh"
            };
            println!(
                "DATA\t{id}\t{route}\t{}\t{}\t{}\t{}\t{}",
                measure(m.shown_volume(miss)),
                measure(m.shown_area(miss)),
                m.volume,
                m.area,
                why.replace(['\n', '\t'], " ")
            );
            if mode == "mesh" || mode == "detail" {
                for t in m.indices.chunks_exact(3) {
                    let pts = [t[0], t[1], t[2]].map(|i| m.positions[i as usize]);
                    if pts.iter().any(|p| p[1] < 8.1 && p[2] > 2.) {
                        println!("TRI\t{id}\t{pts:?}");
                    }
                }
            }
        }
    }
}
#[test]
fn flare() {
    let p = PathBuf::from(env::var("FLARE").unwrap());
    let group = env::var("GROUP").unwrap_or_default();
    if group == "tracked" || group == "replay" {
        let mut seen: Vec<(Solid, f64, String)> = Vec::new();
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        for f in fs::read_to_string(p.join(if group == "replay" {
            "replay"
        } else {
            "tracked"
        }))
        .unwrap()
        .lines()
        {
            let d = Document::open(&root.join(f)).unwrap();
            for item in d.roots().into_iter().filter(|item| item.is_body()) {
                let s = d.tagged_solid_of(item.id).unwrap();
                let miss = d.sketch_miss(item.id);
                let id = format!("{f}#{}", item.id);
                if let Some((_, _, old)) = seen.iter().find(|(x, m, _)| x == &s && *m == miss) {
                    println!("REUSE\t{id}\t{old}");
                } else {
                    record(&id, &s, miss, "");
                    seen.push((s, miss, id));
                }
            }
            println!("FILE {f}");
        }
        return;
    }
    for f in fs::read_to_string(p.join("cases")).unwrap().lines() {
        let v = f.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| v[i].parse::<f64>().unwrap();
        let (id, op, pre, l, a, b, h, s, mode) =
            (v[0], v[1], v[2], n(3), n(4), n(5), n(6), n(7), v[8]);
        if group == "detail" && mode == "normal" && pre!="cylinder" && pre!="mini" {
            continue;
        }
        let w = l / 2.;
        let x = w + 10. * a;
        let y = w + 10. * b;
        let mut pts = vec![];
        let line = |to| Segment::Line { to };
        if pre == "arc" || pre == "arcHole" {
            pts.push(Segment::Arc {
                through: [w - 6. + 80f64.sqrt(), 8. - 20f64.sqrt()],
                to: [w + 4., 8.],
            });
            pts.push(line([w + 4., 30.]));
        } else {
            if a != 0. {
                pts.push(line([x, 10.]));
            }
            if !pre.starts_with("mini") {
                pts.push(line([x, 30.]));
            }
        }
        if !pre.starts_with("mini") {
            pts.push(line([-y, 30.]));
        }
        if b != 0. {
            pts.push(line([-y, 10.]));
        }
        pts.push(line([-w, 0.]));
        pts.push(line([w, 0.]));
        let profile = Profile {
            outlines: vec![Outline::Path {
                start: [w, 0.],
                segments: pts,
            }],
        };
        let mut pos = [0., 0., h];
        let mut stock = if pre == "draft" {
            pos[1] = h * 2f64.to_radians().tan();
            Solid::DraftedExtrude {
                profile,
                plane: Plane::Xy,
                height: h,
                both: false,
                draft: 2.,
            }
        } else {
            Solid::Extrude {
                profile,
                plane: Plane::Xy,
                height: h,
                both: false,
            }
        };
        let hole = |base: Solid, z: f64, r: f64| Solid::Hole {
            solid: base.into(),
            shape: Default::default(),
            diameter: 2. * r,
            depth: None,
            at: FacePick {
                point: [0., z, h],
                normal: [0., 0., 1.],
            },
        };
        let block = |position, size| Solid::Placed {
            solid: Solid::Box { size }.into(),
            position,
            rotation: [0.; 3],
        };
        stock = match pre {
            "hole" | "arcHole" => hole(stock, 20., 2.),
            "miniHole" => hole(stock, 7., 0.5),
            "small" => hole(stock, 20., 0.2),
            "near" => hole(stock, s + 1.1, 1.),
            "cross" => hole(stock, s, 1.),
            "inside" => hole(stock, s / 2., 1.),
            "cylinder" => {
                pos = [a, 0., (400. - a * a).sqrt()];
                Solid::Boolean {
                    mode: BoolMode::Difference,
                    a: Solid::Cylinder {
                        radius: 20.,
                        top_radius: 20.,
                        height: 40.,
                    }
                    .into(),
                    tools: vec![block([a + 20., 0., 0.], [40., 60., 60.])],
                }
            }
            "cut" => Solid::Boolean {
                mode: BoolMode::Difference,
                a: stock.into(),
                tools: vec![block([0., 20., h / 2.], [4., 4., h + 2.])],
            },
            "support" => Solid::Boolean {
                mode: BoolMode::Union,
                a: stock.into(),
                tools: vec![block([w + 2., 15., h / 2.], [4., 34., h + 2.])],
            },
            "round" => Solid::Fillet {
                solid: stock.into(),
                radius: 1.,
                edges: vec![[0., 30., h]],
            },
            "bevel" => Solid::Chamfer {
                solid: stock.into(),
                size: 1.,
                edges: vec![[0., 30., h]],
            },
            "shell" => Solid::Shell {
                solid: stock.into(),
                thickness: 3.,
                open: vec![],
            },
            "mirror" | "keep" => Solid::Mirror {
                solid: stock.into(),
                plane: Plane3::Yz,
                offset: if pre == "keep" { 25. } else { 0. },
                keep: pre == "keep",
            },
            "pattern" => Solid::Pattern {
                solid: stock.into(),
                step: PatternStep::Linear([50., 0., 0.]),
                count: 2,
            },
            _ => stock,
        };
        let mut part = if op == "C" {
            Solid::Chamfer {
                solid: stock.into(),
                size: s,
                edges: vec![pos],
            }
        } else {
            Solid::Fillet {
                solid: stock.into(),
                radius: s,
                edges: vec![pos],
            }
        };
        if pre == "after" {
            part = hole(part, 20., 2.);
        }
        record(id, &part, 0., mode);
    }
    let f = p.join(
        "/Users/edwardtan/git/solid-new/.worktrees/new/reviewP/docs/notes/2026-12-22/review-dd-chamfersize1-second-read-evidence/S-named-S-order-1-2-4.solid.unchecked",
    );
    let d = Document::from_json(&fs::read_to_string(f).unwrap()).unwrap();
    record(
        "named",
        &d.tagged_solid_of(4).unwrap(),
        d.sketch_miss(4),
        "detail",
    );
}
