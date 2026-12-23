//! Review DV's probe (not product code; removed before the review ends). Builds the
//! Shell documents listed in $REVIEW_DV_LIST ("name wall" a line) and writes, for each, the
//! route, the written and raw figures, the stock's raw figures and the body's vertices.
use solid_engine::{shown_step, FacePick, Outline, Plane, Plane3, Segment, MeshEngine};
use solid_model::{Axis, CombineMode, Document, ItemId, Kind, PatternKind};
use std::io::Write;
use std::time::Duration;

struct Ctx {
    d: Document,
    o: [f64; 3],
    k: f64,
}

impl Ctx {
    fn p(&self, p: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| self.o[i] + self.k * p[i])
    }
    // XZ polygon (x, z) on the plane y = y0, extruded by depth along +y.
    fn poly_xz(&mut self, y0: f64, depth: f64, pts: &[[f64; 2]]) -> ItemId {
        let pos = self.p([0., y0, 0.]);
        let k = self.k;
        let uv: Vec<[f64; 2]> = pts.iter().map(|q| [k * q[0], -k * q[1]]).collect();
        let sk = self.d.add_sketch_placed(Plane::Xz, pos, [0.; 3]).unwrap();
        self.d
            .sketch_add(sk, Outline::Path { start: uv[0], segments: uv[1..].iter().map(|&to| Segment::Line { to }).collect() })
            .unwrap();
        self.d.extrude(sk, k * depth).unwrap()
    }
    // YZ polygon (y, z) on the plane x = x0, extruded by length along +x.
    fn poly_yz(&mut self, x0: f64, length: f64, pts: &[[f64; 2]]) -> ItemId {
        let pos = self.p([x0, 0., 0.]);
        let k = self.k;
        // Yz: u = -Z, v = +Y
        let uv: Vec<[f64; 2]> = pts.iter().map(|q| [-k * q[1], k * q[0]]).collect();
        let sk = self.d.add_sketch_placed(Plane::Yz, pos, [0.; 3]).unwrap();
        self.d
            .sketch_add(sk, Outline::Path { start: uv[0], segments: uv[1..].iter().map(|&to| Segment::Line { to }).collect() })
            .unwrap();
        self.d.extrude(sk, k * length).unwrap()
    }
    fn rect(&mut self, z: f64, center: [f64; 2], size: [f64; 2], h: f64) -> ItemId {
        let pos = self.p([0., 0., z]);
        let k = self.k;
        let sk = self.d.add_sketch_placed(Plane::Xy, pos, [0.; 3]).unwrap();
        self.d
            .sketch_centre_rectangle(sk, [k * center[0], k * center[1]], [k * size[0], k * size[1]], None, false, &[])
            .unwrap();
        self.d.extrude(sk, k * h).unwrap()
    }
    fn circle(&mut self, z: f64, center: [f64; 2], r: f64, h: f64) -> ItemId {
        let pos = self.p([0., 0., z]);
        let k = self.k;
        let sk = self.d.add_sketch_placed(Plane::Xy, pos, [0.; 3]).unwrap();
        self.d.sketch_add(sk, Outline::Circle { center: [k * center[0], k * center[1]], radius: k * r }).unwrap();
        self.d.extrude(sk, k * h).unwrap()
    }
    fn union(&mut self, a: ItemId, b: ItemId) -> ItemId {
        self.d.combine(CombineMode::Union, &[a, b]).unwrap()
    }
    fn cut(&mut self, a: ItemId, b: ItemId) -> ItemId {
        self.d.combine(CombineMode::Cut, &[a, b]).unwrap()
    }
    fn pick(&self, p: [f64; 3], n: [f64; 3]) -> FacePick {
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        FacePick { point: self.p(p), normal: n.map(|c| c / l) }
    }
}

const BOTTOM: ([f64; 3], [f64; 3]) = ([0., -35., 0.], [0., 0., -1.]);

// The engineer's family by its parameters, written again here.
struct Boss {
    slope: f64,
    wedge: bool,
    loft: bool,
    inset: f64,
    length: f64,
    width: f64,
    height: f64,
    yc: f64,
}

fn single_base(c: &mut Ctx, s: f64, wedge: bool) -> ItemId {
    let x = 80. - 40. * s;
    c.poly_xz(-70., 140., &[[-80., 0.], [80., 0.], [x, 40.], [if wedge { -x } else { -80. }, 40.]])
}

fn boss_body(c: &mut Ctx, b: &Boss) -> ItemId {
    let right = 80. - 40. * b.slope;
    let base = if b.loft {
        let lo = {
            let pos = c.p([0., 0., 0.]);
            let sk = c.d.add_sketch_placed(Plane::Xy, pos, [0.; 3]).unwrap();
            c.d.sketch_centre_rectangle(sk, [0., 0.], [c.k * 160., c.k * 140.], None, false, &[]).unwrap();
            sk
        };
        let hi = {
            let pos = c.p([0., 0., 40.]);
            let sk = c.d.add_sketch_placed(Plane::Xy, pos, [0.; 3]).unwrap();
            c.d.sketch_centre_rectangle(sk, [0., 0.], [c.k * 144., c.k * 126.], None, false, &[]).unwrap();
            sk
        };
        c.d.loft(&[lo, hi]).unwrap()
    } else {
        single_base(c, b.slope, b.wedge)
    };
    let x1 = right - b.inset;
    let tool = c.rect(40., [x1 - b.length / 2., b.yc], [b.length, b.width], b.height);
    c.union(base, tool)
}

fn minimum(c: &mut Ctx) -> ItemId {
    boss_body(c, &Boss { slope: 0.25, wedge: false, loft: false, inset: 0., length: 150., width: 70., height: 12., yc: 35. })
}

fn single(c: &mut Ctx) -> ItemId {
    boss_body(c, &BOSS)
}

const BOSS: Boss = Boss { slope: 0.25, wedge: false, loft: false, inset: 0., length: 20., width: 8., height: 12., yc: 0. };

fn draft_base(c: &mut Ctx) -> ItemId {
    let b = c.rect(0., [0., 0.], [160., 140.], 40.);
    c.d.set_extrude_draft(b, 0.25_f64.atan().to_degrees()).unwrap();
    b
}

/// The stock and the openings of a named part.
fn part(c: &mut Ctx, name: &str) -> (ItemId, Vec<FacePick>) {
    let bottom = c.pick(BOTTOM.0, BOTTOM.1);
    let mut picks = vec![bottom];
    let body = match name {
        "minimum" | "far" | "small" | "large" => minimum(c),
        "single" => single(c),
        "wedge" => boss_body(c, &Boss { wedge: true, ..BOSS }),
        "loft" => boss_body(c, &Boss { loft: true, slope: 0.2, ..BOSS }),
        "step" => boss_body(c, &Boss { width: 140., ..BOSS }),
        "half" => boss_body(c, &Boss { width: 70., yc: 35., ..BOSS }),
        "strip" => boss_body(c, &Boss { length: 150., ..BOSS }),
        "closed" => {
            picks.clear();
            single(c)
        }
        "top" | "both" => {
            if name == "top" {
                picks.clear();
            }
            picks.push(c.pick([60., 0., 52.], [0., 0., 1.]));
            single(c)
        }
        "out0.1" => boss_body(c, &Boss { inset: -0.1, ..BOSS }),
        "in0.01" => boss_body(c, &Boss { inset: 0.01, ..BOSS }),
        n if n.starts_with("slope") && n != "slopeopen" => {
            let s: f64 = n[5..].parse().unwrap();
            boss_body(c, &Boss { slope: s, ..BOSS })
        }
        "draft" => {
            let b = draft_base(c);
            let tool = c.rect(40., [60., 0.], [20., 8.], 12.);
            c.union(b, tool)
        }
        "height1" => boss_body(c, &Boss { height: 1., ..BOSS }),
        "rib" => {
            let base = single_base(c, 0.25, false);
            let sk = c.d.add_sketch_placed(Plane::Xz, c.p([0., 0., 0.]), [0.; 3]).unwrap();
            let k = c.k;
            let q = |u: f64, z: f64| [k * u, -k * z];
            c.d.sketch_add_path(sk, q(50., 40.), &[q(50., 52.), q(70., 52.), q(70., 40.)].map(|to| Segment::Line { to }), &[]).unwrap();
            let rev = c.d.revision();
            c.d.commit_built_section(rev, &Kind::Rib { source: base, sketch: sk, thickness: k * 8., flipped: false }).unwrap()
        }
        "pocket" => {
            let base = single_base(c, 0.25, false);
            let tool = c.rect(40., [60., 0.], [20., 8.], -12.);
            c.cut(base, tool)
        }
        "two" => {
            let base = single_base(c, 0.25, false);
            let boss = c.poly_xz(-4., 8., &[[50., 40.], [70., 40.], [68.8, 52.], [50., 52.]]);
            c.union(base, boss)
        }
        "chamfer" => {
            let b = c.rect(0., [0., 0.], [160., 140.], 40.);
            let e = c.p([80., 0., 40.]);
            let b = c.d.chamfer(b, c.k * 10., vec![e]).unwrap();
            let tool = c.rect(40., [60., 0.], [20., 8.], 12.);
            c.union(b, tool)
        }
        "mirrorX" => {
            let b = single(c);
            c.d.mirror_with_mode(b, Plane3::Yz, 0., false, true).unwrap()
        }
        "twocorner" => {
            let b = draft_base(c);
            let tool = c.rect(40., [60., 50.], [20., 20.], 12.);
            c.union(b, tool)
        }
        "riserslope" => {
            let base = single_base(c, 0.25, false);
            let step = c.poly_yz(-80., 150., &[[0., 40.], [70., 40.], [70., 52.], [3., 52.]]);
            c.union(base, step)
        }
        "outward" => {
            let base = c.poly_xz(-70., 140., &[[-80., 0.], [70., 0.], [80., 40.], [-80., 40.]]);
            let tool = c.rect(40., [0., 35.], [160., 70.], 12.);
            c.union(base, tool)
        }
        "cutstep" => {
            let base = single_base(c, 0.25, false);
            let tool = c.rect(41., [-5.5, 35.5], [151., 71.], -11.);
            c.cut(base, tool)
        }
        "twosteps" => {
            let b = minimum(c);
            let tool = c.rect(40., [-5., -10.], [150., 20.], 6.);
            c.union(b, tool)
        }
        "chamfercorner" => {
            let b = minimum(c);
            let e = c.p([70., -35., 40.]);
            c.d.chamfer(b, c.k * 2., vec![e]).unwrap()
        }
        "pattern" => {
            let base = single_base(c, 0.25, false);
            let tool = c.rect(40., [60., 0.], [20., 8.], 12.);
            let row = c
                .d
                .pattern(tool, PatternKind::Linear { axis: Axis::Y, spacing: c.k * 30., count: 3 })
                .unwrap();
            c.union(base, row)
        }
        "slopeopen" => {
            picks.push(c.pick([75., -35., 20.], [1., 0., 0.25]));
            minimum(c)
        }
        "twoopen" => {
            picks.push(c.pick([-80., -35., 20.], [-1., 0., 0.]));
            minimum(c)
        }
        "topopen" => {
            picks.clear();
            picks.push(c.pick([0., 35., 52.], [0., 0., 1.]));
            minimum(c)
        }
        "hole" => {
            let b = minimum(c);
            let tool = c.circle(41., [-40., -35.], 4., -42.);
            c.cut(b, tool)
        }
        other => panic!("no part {other}"),
    };
    (body, picks)
}

fn frame(name: &str) -> ([f64; 3], f64) {
    match name {
        "far" => ([1e6, 0., 0.], 1.),
        "small" => ([0.; 3], 1e-3),
        "large" => ([0.; 3], 1e3),
        _ => ([0.; 3], 1.),
    }
}

#[test]
fn review_dv_rows() {
    let list = std::env::var("REVIEW_DV_LIST").expect("REVIEW_DV_LIST");
    let out = std::env::var("REVIEW_DV_OUT").expect("REVIEW_DV_OUT");
    let rows: Vec<(String, f64)> = std::fs::read_to_string(&list)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut w = l.split_whitespace();
            (w.next().unwrap().to_string(), w.next().unwrap().parse().unwrap())
        })
        .collect();
    let mut tsv = std::fs::File::create(format!("{out}/rows.tsv")).unwrap();
    writeln!(tsv, "name\twall\troute\twrittenV\twrittenA\tstepV\tstepA\trawV\trawA\ttriV\tstockV\tstockA\tcpu_s\tnote").unwrap();
    for (name, wall) in rows.iter().take(400) {
        let (o, k) = frame(name);
        let _ = k;
        let mut c = Ctx { d: Document::new(), o, k };
        let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (body, picks) = part(&mut c, name);
            let stock = c.d.tagged_solid_of(body).unwrap();
            let id = c.d.shell_faces(body, *wall, picks).unwrap();
            let saved = Document::from_json(&c.d.to_json()).unwrap();
            (stock, saved.tagged_solid_of(id).unwrap())
        }));
        if name == "minimum" && *wall == 0.05 && built.is_ok() {
            let _ = c.d.save(std::path::Path::new(&format!("{out}/minimum.solid.unchecked")));
        }
        let Ok((stock, recipe)) = built else {
            writeln!(tsv, "{name}\t{wall}\tno-document\t\t\t\t\t\t\t\t\t\t\tthe document could not be made").unwrap();
            continue;
        };
        let (sv, sa) = match MeshEngine::new().build_within(&stock, Duration::from_secs(120)) {
            Ok(m) => (format!("{}", m.shown_volume(0.).value), format!("{}", m.shown_area(0.).value)),
            Err(e) => (format!("ERR {}", e.message), String::new()),
        };
        let t0 = cpu();
        let result = MeshEngine::new().build_within(&recipe, Duration::from_secs(120));
        let dt = cpu() - t0;
        match result {
            Err(e) => {
                writeln!(tsv, "{name}\t{wall}\trefused\t\t\t\t\t\t\t\t{sv}\t{sa}\t{dt:.3}\t{}", e.message.replace('\t', " ")).unwrap();
            }
            Ok(mesh) => {
                let r = [mesh.shown_volume(0.), mesh.shown_area(0.)];
                let steps = r.map(|x| shown_step(x.error));
                let w = r.map(|x| x.readable(None).map(|v| format!("{v:.3}")).unwrap_or("withheld".into()));
                let mut six = 0.;
                let mut verts: Vec<[f64; 3]> = Vec::new();
                for (_, tri) in mesh.face_triangles() {
                    let [a, b, cc] = tri.map(|p| [0, 1, 2].map(|i| p[i] - o[i]));
                    six += a[0] * (b[1] * cc[2] - b[2] * cc[1]) + a[1] * (b[2] * cc[0] - b[0] * cc[2]) + a[2] * (b[0] * cc[1] - b[1] * cc[0]);
                    verts.extend([a, b, cc]);
                }
                verts.sort_by(|p, q| p.partial_cmp(q).unwrap());
                verts.dedup();
                let mut vf = std::fs::File::create(format!("{out}/{name}_{wall}.v")).unwrap();
                for v in &verts {
                    writeln!(vf, "{:.12} {:.12} {:.12}", v[0], v[1], v[2]).unwrap();
                }
                let route = if mesh.exact { "exact" } else { "triangles" };
                writeln!(
                    tsv,
                    "{name}\t{wall}\t{route}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{sv}\t{sa}\t{dt:.3}\t",
                    w[0], w[1], steps[0], steps[1], r[0].value, r[1].value, six / 6.
                )
                .unwrap();
            }
        }
        tsv.flush().unwrap();
    }
}

fn cpu() -> f64 {
    // process CPU time, user + system, from getrusage through the shell-free libc call
    let mut ru: [i64; 18] = [0; 18];
    extern "C" {
        fn getrusage(who: i32, usage: *mut i64) -> i32;
    }
    unsafe { getrusage(0, ru.as_mut_ptr()) };
    (ru[0] as f64 + (ru[1] & 0xffff_ffff) as f64 * 1e-6) + (ru[2] as f64 + (ru[3] & 0xffff_ffff) as f64 * 1e-6)
}

#[test]
fn review_dv_tracked() {
    let Ok(list) = std::env::var("REVIEW_DV_TRACKED") else { return };
    let out = std::env::var("REVIEW_DV_OUT").expect("REVIEW_DV_OUT");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut tsv = std::fs::File::create(format!("{out}/tracked.tsv")).unwrap();
    for path in std::fs::read_to_string(&list).unwrap().lines().take(5000) {
        let doc = match Document::open(&root.join(path)) {
            Ok(d) => d,
            Err(e) => {
                writeln!(tsv, "{path}\t-\topen-error\t{}", e.replace(['\t', '\n'], " ")).unwrap();
                continue;
            }
        };
        let shells: Vec<ItemId> = doc.items().iter().filter(|i| matches!(i.kind, Kind::Shell { .. })).map(|i| i.id).collect();
        for id in shells {
            let Some(s) = doc.tagged_solid_of(id) else {
                writeln!(tsv, "{path}\t{id:?}\tno-solid").unwrap();
                continue;
            };
            let word = match MeshEngine::new().build_within(&s, Duration::from_secs(120)) {
                Ok(m) => format!("{}\t{:?}\t{:?}\t{}\t{}", if m.exact { "exact" } else { "triangles" }, m.shown_volume(0.).value, m.shown_area(0.).value, m.positions.len(), m.indices.len()),
                Err(e) => format!("refused\t{}", e.message.replace(['\t', '\n'], " ")),
            };
            writeln!(tsv, "{path}\t{id:?}\t{word}").unwrap();
        }
        tsv.flush().unwrap();
    }
}
