use solid_engine::*;
use solid_model::{Document, ItemId, Shape, ShapeKind};
mod docs {
    include!("stock.inc");
}
#[path = "notes/ribdraft1-recipe/hand.rs"]
#[allow(dead_code)]
mod hand;
#[path = "notes/ribdraft1-recipe/rib.rs"]
mod rib;
use std::io::Write;
fn run(id: &str, s: &Solid, h: (f64, f64), _: &str) {
    for (route, mut e) in [
        MeshEngine::new(),
        MeshEngine::for_command(),
        MeshEngine::mesh_only(),
    ]
    .into_iter()
    .enumerate()
    {
        let tag = format!("{id}\t{route}\t{}\t{}", h.0, h.1);
        match e.build_within(s, std::time::Duration::from_secs(120)) {
            Err(b) => println!("{tag}\trefused\t{}\t-\t-\t-\t-\t-\t-", b.message),
            Ok(m) => {
                let v = m.shown_volume(0.);
                let a = m.shown_area(0.);
                println!(
                    "{tag}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{}\t{}",
                    if m.exact { "exact" } else { "tri" },
                    m.approximation_reason().unwrap_or("-"),
                    v.value,
                    a.value,
                    v.shown(),
                    a.shown(),
                    shown_step(v.error),
                    shown_step(a.error)
                );
                if id.contains("draft") || id.starts_with("side") {
                    let mut file = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(format!("{}/facets.tsv", std::env::var("P").unwrap()))
                        .unwrap();
                    for tri in m.indices.chunks_exact(3) {
                        write!(file, "{id}\t{route}").unwrap();
                        for i in tri {
                            for x in m.positions[*i as usize] {
                                write!(file, "\t{x:.9}").unwrap();
                            }
                        }
                        writeln!(file).unwrap();
                    }
                }
            }
        }
    }
}
fn extra(k: f64, yz: bool, t: f64, n: usize, order: &str) {
    let mut d = Document::new();
    let base = Solid::DraftedExtrude {
        profile: Profile {
            outlines: vec![Outline::Rect {
                center: [0.; 2],
                size: [80., 60.],
            }],
        },
        plane: Plane::Xy,
        height: 40.,
        both: false,
        draft: k.atan().to_degrees(),
    };
    let b = docs::stock(&mut d, base).unwrap();
    let bottom = FacePick {
        point: [0.; 3],
        normal: [0., 0., -1.],
    };
    let top = |z| FacePick {
        point: [0., 0., z],
        normal: [0., 0., 1.],
    };
    let before = order == "pre";
    let id = format!("side:{k}:{}:{t}:{n}:{order}", if yz { "yz" } else { "xz" });
    let source = if before {
        d.shell_faces(b, t, vec![bottom, top(40.)][..n].to_vec())
            .unwrap()
    } else {
        b
    };
    if before {
        run(
            &format!("{id}:stock"),
            &d.tagged_solid_of(source).unwrap(),
            hand::figures("draft", 1., t, k * 40., n),
            "012",
        );
    }
    let sk = d.add_sketch(if yz { Plane::Yz } else { Plane::Xz });
    let point = |u: f64, z: f64| {
        if yz {
            [-z, u]
        } else if order == "sign" {
            [u, z]
        } else {
            [u, -z]
        }
    };
    d.sketch_add_path(
        sk,
        point(-10., 40.),
        &[point(-10., 52.), point(10., 52.), point(10., 40.)].map(|to| Segment::Line { to }),
        &[],
    )
    .unwrap();
    let r = d
        .commit_built_section(
            d.revision(),
            &solid_model::Kind::Rib {
                source,
                sketch: sk,
                thickness: 12.,
                flipped: false,
            },
        )
        .unwrap();
    if order == "stage" {
        // The stock terms of rib.rs::section at u=0, then its whole section at u=0.
        let s = 40. * k;
        let v = 40. * (80. * 60. - 140. * s + 4. * s * s / 3.);
        let a =
            2. * k.hypot(1.) * 40. * (140. - 2. * s) + 80. * 60. + (80. - 2. * s) * (60. - 2. * s);
        run("stock:draft", &d.tagged_solid_of(b).unwrap(), (v, a), "012");
        run(
            "rib:draft",
            &d.tagged_solid_of(r).unwrap(),
            (v + 20. * 12. * 12., a + 2. * (20. + 12.) * 12.),
            "012",
        );
        return;
    }
    let final_id = if order == "post" {
        d.shell_faces(r, t, vec![bottom, top(52.)][..n].to_vec())
            .unwrap()
    } else {
        r
    };
    run(
        &id,
        &d.tagged_solid_of(final_id).unwrap(),
        (f64::NAN, f64::NAN),
        "012",
    );
}
fn main() {
    assert_ne!(std::env::var("SOLID_ENGINE").ok().as_deref(), Some("mesh"));
    std::fs::write(
        format!("{}/facets.tsv", std::env::var("P").unwrap()),
        "id\troute\tx1\ty1\tz1\tx2\ty2\tz2\tx3\ty3\tz3\n",
    )
    .unwrap();
    println!("id\troute\thandV\thandA\tstate\treason\trawV\trawA\tV\tA\tstepV\tstepA");
    rib::probe();
    extra(0.03, false, 0.5, 1, "stage");
    extra(0.03, false, 0.5, 1, "sign");
    for k in [0.03, -0.03] {
        for yz in [false, true] {
            for t in [0.05, 0.5, 1., 2., 5.] {
                for n in [1, 2] {
                    if !(k > 0. && !yz && t != 0.05) {
                        extra(k, yz, t, n, "post");
                    }
                    extra(k, yz, t, n, "pre");
                }
            }
        }
    }
}
