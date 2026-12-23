//! Review DW Round 2, Item 4: One step to the side of what round 4 generated.
//! Tests both a local-charge stock (V-notch) and a whole-skin stock (V-notch with
//! through-hole) — plus whole-side upright after 20 m+ copies + Cut — against
//! independent analytical hand figures on both trial and base.
use solid_engine::{
    shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, Solid, P3,
};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::{PI, SQRT_2};
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

#[path = "support/temp_place.rs"]
mod temp_place;
use temp_place::TempPlace;

#[derive(Clone, Copy, Debug)]
struct Hand {
    v: f64,
    a: f64,
    c: P3,
}

fn built(solid: &Solid) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(120))
}

fn tag() -> String {
    std::env::var("DW_TAG").unwrap_or_else(|_| "r2-trial".into())
}

fn out_path() -> String {
    format!(
        "/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferweld3/{}-item4-side.tsv",
        tag()
    )
}

fn rot_xyz(p: P3, deg: [f64; 3]) -> P3 {
    let (sx, cx) = deg[0].to_radians().sin_cos();
    let (sy, cy) = deg[1].to_radians().sin_cos();
    let (sz, cz) = deg[2].to_radians().sin_cos();
    // Same Rz * Ry * Rx order as facade placement_axes
    let x = [cz * cy, sz * cy, -sy];
    let y = [cz * sy * sx - sz * cx, sz * sy * sx + cz * cx, cy * sx];
    let z = [cz * sy * cx + sz * sx, sz * sy * cx - cz * sx, cy * cx];
    [
        x[0] * p[0] + y[0] * p[1] + z[0] * p[2],
        x[1] * p[0] + y[1] * p[1] + z[1] * p[2],
        x[2] * p[0] + y[2] * p[1] + z[2] * p[2],
    ]
}

fn add_p3(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn poly_area_moment(pts: &[[f64; 2]]) -> (f64, [f64; 2], f64) {
    let mut a = 0.0;
    let mut mx = 0.0;
    let mut my = 0.0;
    let mut perim = 0.0;
    for i in 0..pts.len() {
        let [x0, y0] = pts[i];
        let [x1, y1] = pts[(i + 1) % pts.len()];
        let cr = x0 * y1 - x1 * y0;
        a += cr;
        mx += (x0 + x1) * cr;
        my += (y0 + y1) * cr;
        perim += (x1 - x0).hypot(y1 - y0);
    }
    a *= 0.5;
    (a, [mx / 6.0, my / 6.0], perim)
}

// Analytical V-notch stock (30 x 6 x 20, notch tip at (15, 2)) chamfered on (0,0,0)-(30,0,0) at Size s <= 2
fn vnotch_hand(s: f64, skin: bool) -> Hand {
    let pts = [
        [0.0, 0.0],
        [30.0, 0.0],
        [30.0, 6.0],
        [15.0, 2.0],
        [0.0, 6.0],
    ];
    let (a0, [mx0, my0], p0) = poly_area_moment(&pts);
    let h = 20.0;
    let v0 = a0 * h;
    let ar0 = 2.0 * a0 + p0 * h;
    // Chamfer cut along x in [0, 30], y + z <= s (for s <= 2, notch tip is at y=2 so full triangle prism!)
    let vc = 30.0 * 0.5 * s * s;
    let mxc = vc * 15.0;
    let myc = vc * (s / 3.0);
    let mzc = vc * (s / 3.0);
    let da_ch = 30.0 * s * (SQRT_2 - 2.0) - s * s;
    let mut v = v0 - vc;
    let mut mx = mx0 * h - mxc;
    let mut my = my0 * h - myc;
    let mut mz = v0 * (h / 2.0) - mzc;
    let mut a = ar0 + da_ch;
    if skin {
        // Through-hole dia 1.0 (r = 0.5) at (4.0, 3.5), full height 20
        let r = 0.5_f64;
        let vh = PI * r * r * h;
        v -= vh;
        mx -= vh * 4.0;
        my -= vh * 3.5;
        mz -= vh * (h / 2.0);
        a += 2.0 * PI * r * h - 2.0 * PI * r * r;
    }
    Hand {
        v,
        a,
        c: [mx / v, my / v, mz / v],
    }
}

fn build_vnotch(d: &mut Document, s: f64, skin: bool) -> (ItemId, Hand) {
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(
        sk,
        Outline::Path {
            start: [0.0, 0.0],
            segments: vec![
                Segment::Line { to: [30.0, 0.0] },
                Segment::Line { to: [30.0, 6.0] },
                Segment::Line { to: [15.0, 2.0] },
                Segment::Line { to: [0.0, 6.0] },
                Segment::Line { to: [0.0, 0.0] },
            ],
        },
    )
    .unwrap();
    let ex = d.extrude(sk, 20.0).unwrap();
    let base = if skin {
        d.hole(
            ex,
            1.0,
            None,
            FacePick {
                point: [4.0, 3.5, 20.0],
                normal: [0.0, 0.0, 1.0],
            },
        )
        .unwrap()
    } else {
        ex
    };
    let ch = d.chamfer(base, s, vec![[15.0, 0.0, 0.0]]).unwrap();
    (ch, vnotch_hand(s, skin))
}

fn upright_hand(s: f64) -> Hand {
    let pts = [
        [0.0, 0.0],
        [20.0 - s, 0.0],
        [20.0, s],
        [20.0, 1.5],
        [16.0, 10.0],
        [0.0, 10.0],
    ];
    let (a2, [mx, my], p2) = poly_area_moment(&pts);
    let h = 200.0;
    Hand {
        v: a2 * h,
        a: 2.0 * a2 + p2 * h,
        c: [mx / a2, my / a2, h / 2.0],
    }
}

fn build_upright_xy(d: &mut Document, s: f64) -> (ItemId, Hand) {
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(
        sk,
        Outline::Path {
            start: [0.0, 0.0],
            segments: vec![
                Segment::Line { to: [20.0, 0.0] },
                Segment::Line { to: [20.0, 1.5] },
                Segment::Line { to: [16.0, 10.0] },
                Segment::Line { to: [0.0, 10.0] },
                Segment::Line { to: [0.0, 0.0] },
            ],
        },
    )
    .unwrap();
    let ex = d.extrude(sk, 200.0).unwrap();
    let ch = d.chamfer(ex, s, vec![[20.0, 0.0, 100.0]]).unwrap();
    (ch, upright_hand(s))
}

fn add_disjoint(a: Hand, b: Hand) -> Hand {
    let v = a.v + b.v;
    Hand {
        v,
        a: a.a + b.a,
        c: [
            (a.c[0] * a.v + b.c[0] * b.v) / v,
            (a.c[1] * a.v + b.c[1] * b.v) / v,
            (a.c[2] * a.v + b.c[2] * b.v) / v,
        ],
    }
}

fn mirror_hand(h: Hand, axis: usize, offset: f64, keep: bool) -> Hand {
    let mut c2 = h.c;
    c2[axis] = 2.0 * offset - c2[axis];
    let img = Hand {
        v: h.v,
        a: h.a,
        c: c2,
    };
    if keep {
        add_disjoint(h, img)
    } else {
        img
    }
}

fn rot_about_axis_point(p: P3, axis: Axis, center: P3, deg: f64) -> P3 {
    let q = [p[0] - center[0], p[1] - center[1], p[2] - center[2]];
    let r = match axis {
        Axis::X => rot_xyz(q, [deg, 0.0, 0.0]),
        Axis::Y => rot_xyz(q, [0.0, deg, 0.0]),
        Axis::Z => rot_xyz(q, [0.0, 0.0, deg]),
    };
    add_p3(r, center)
}

fn sub(h: Hand, v: f64, c: P3, da: f64) -> Hand {
    add_disjoint(h, Hand { v: -v, c, a: da })
}
fn stock(d: &mut Document, l: f64, s: f64) -> (ItemId, Hand) {
    let p = [[0., 0.], [l, 0.], [l, 6.], [l / 2., 2.], [0., 6.]];
    let (a, [x, y], per) = poly_area_moment(&p);
    let sk = d.add_sketch(Plane::Xy);
    d.sketch_add(
        sk,
        Outline::Path {
            start: p[0],
            segments: p[1..]
                .iter()
                .chain(&p[..1])
                .map(|&to| Segment::Line { to })
                .collect(),
        },
    )
    .unwrap();
    let ex = d.extrude(sk, 20.).unwrap();
    let ch = d.chamfer(ex, s, vec![[l / 2., 0., 0.]]).unwrap();
    (
        ch,
        sub(
            Hand {
                v: a * 20.,
                a: 2. * a + per * 20.,
                c: [x / a, y / a, 10.],
            },
            l * s * s / 2.,
            [l / 2., s / 3., s / 3.],
            l * s * (SQRT_2 - 2.) - s * s,
        ),
    )
}
fn copies(
    d: &mut Document,
    ch: ItemId,
    h: Hand,
    axis: Axis,
    dim: usize,
    dist: f64,
    n: u32,
) -> (ItemId, Hand) {
    let pat = d
        .pattern(
            ch,
            PatternKind::Linear {
                axis,
                spacing: dist,
                count: n,
            },
        )
        .unwrap();
    d.set_whole_body(pat, true);
    let mut c = h.c;
    c[dim] += dist * (n - 1) as f64 / 2.;
    (
        pat,
        Hand {
            v: h.v * n as f64,
            a: h.a * n as f64,
            c,
        },
    )
}
fn boxcut(d: &mut Document, id: ItemId, c: P3, xyz: P3, r: P3) -> ItemId {
    let bx = d.add(ShapeKind::Box);
    d.set_shape(
        bx,
        Shape::Box {
            width: xyz[0],
            height: xyz[1],
            depth: xyz[2],
        },
    );
    d.set_position(bx, c);
    d.set_rotation(bx, r);
    d.combine(CombineMode::Cut, &[id, bx]).unwrap()
}
fn record(f: &mut std::fs::File, label: &str, d: Document, id: ItemId, h: Hand, pred: Option<P3>) {
    let s = d.tagged_solid_of(id).unwrap();
    let m = match built(&s) {
        Ok(m) => m,
        Err(e) => {
            writeln!(f, "{label}\trefused\t{:?}", e.message).unwrap();
            return;
        }
    };
    let v = m.shown_volume(0.);
    let a = m.shown_area(0.);
    let (c, e) = m.shown_centre(0.);
    let norm = |z: P3| z.into_iter().map(f64::abs).fold(0., f64::max);
    let err: P3 = std::array::from_fn(|i| c[i] - h.c[i]);
    let pred = pred.unwrap_or([f64::NAN; 3]);
    let miss = norm(err);
    let shown = c.map(|x| (solid_engine::rounded_within(x, e) * 1000.).round() / 1000.);
    writeln!(f,"{label}\t{}\t{}\t{miss}\t{e}\t{}\t{}\t{shown:?}\t{c:?}\t{:?}\t{err:?}\t{pred:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",if m.exact{"exact"}else{"about"},if pred[0].is_nan(){f64::NAN}else{norm(pred)},miss<=e,shown_step(e),h.c,v.value,h.v,v.error,(v.value-h.v).abs()<=v.error,a.value,h.a,a.error,(a.value-h.a).abs()<=a.error).unwrap();
}
fn flux(l: f64, s: f64, r: P3, u: P3, dist: f64, n: u32, h: Hand) -> P3 {
    // degree two quadrature on projected missing triangle
    let mut dv = 0.;
    let mut dm = [0.; 3];
    let mut mid = rot_xyz([l / 2., 3., 10.], r);
    if r[0] == 45. {
        mid[2] += s / (2. * SQRT_2);
    }
    for j in 0..n {
        for p in [
            [l / 2., s, 0.],
            [l / 4., (s + 2.) / 2., 0.],
            [3. * l / 4., (s + 2.) / 2., 0.],
        ] {
            let q = rot_xyz(p, r);
            let q: P3 = std::array::from_fn(|i| {
                q[i] - mid[i] + u[i] * (j as f64 - (n - 1) as f64 / 2.) * dist
            });
            let v = l * (2. - s) / 6. * rot_xyz([0., 0., 1.], r)[2] * q[2];
            dv += v;
            for i in 0..3 {
                dm[i] += v * q[i] / if i == 2 { 2. } else { 1. };
            }
        }
    }
    std::array::from_fn(|i| {
        (dm[i] - (h.c[i] - mid[i] - u[i] * (n - 1) as f64 * dist / 2.) * dv) / (h.v + dv)
    })
}
fn cavity(s: f64, t: f64) -> Hand {
    let k = 4. / 15.;
    let q = 1f64.hypot(k);
    let tip = 2. - q * t;
    let end = 6. - (q + k) * t;
    let split = s + (SQRT_2 - 1.) * t;
    let (mut v, mut my, mut mz, mut a) = (0., 0., 0., 0.);
    let height = |y: f64| 20. - t - t.max(s + SQRT_2 * t - y);
    for (lo, hi) in [(t, tip), (tip, split), (split, end)] {
        for (y, w) in [(lo, 1.), ((lo + hi) / 2., 4.), (hi, 1.)] {
            let dy = (hi - lo) * w / 6.;
            let z = height(y);
            let width = 30. - 2. * t - 2. * (y - tip).max(0.) / k;
            let vol = dy * z * width;
            v += vol;
            my += vol * y;
            mz += vol * (20. - t - z / 2.);
            a += dy
                * (width * (if lo < split { 1. + SQRT_2 } else { 2. })
                    + 2. * z * (if lo >= tip { 1. + q / k } else { 1. }));
        }
    }
    Hand {
        v,
        c: [15., my / v, mz / v],
        a: a + (30. - 2. * t) * height(t),
    }
}
#[test]
fn law() {
    let mut f = std::fs::File::create(format!(
        "/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferweld3/{}-law.tsv",
        tag()
    ))
    .unwrap();
    writeln!(f,"id\troute\tpred\tmiss\tdoubt\tok\tstep\tshown\traw\thand\tdelta\tpred_xyz\tv\tvhand\tdv\tvok\ta\tahand\tda\taok").unwrap();
    for (angle, l, nm) in [
        (0., 30., 45.),
        (0., 30., 10.),
        (0., 50., 30.),
        (0., 16., 45.),
        (90., 30., 45.),
        (45., 30., 45.),
    ] {
        for (dim, axis) in [Axis::X, Axis::Y, Axis::Z].into_iter().enumerate() {
            for n in [2, 3, 5] {
                for dist in [2000., 20000., 200000., 2000000.] {
                    if angle != 0. && dist != 20000. {
                        continue;
                    }
                    if (l != 30. || nm != 45.) && dim != 2 {
                        continue;
                    }
                    let mut d = Document::new();
                    let s = 2. - nm * 1e-6;
                    let (ch, h) = stock(&mut d, l, s);
                    let r = [angle, 0., 0.];
                    d.set_rotation(ch, r);
                    let (pat, h) = copies(
                        &mut d,
                        ch,
                        Hand {
                            c: rot_xyz(h.c, r),
                            ..h
                        },
                        axis,
                        dim,
                        dist,
                        n,
                    );
                    let q = rot_xyz([1., 1., 19.], r);
                    let cut = boxcut(&mut d, pat, q, [2.; 3], r);
                    let h = sub(h, 8., q, 0.);
                    record(
                        &mut f,
                        &format!("R{angle}_L{l}_g{nm}_{axis:?}_{n}_{dist}"),
                        d,
                        cut,
                        h,
                        Some(flux(
                            l,
                            s,
                            r,
                            std::array::from_fn(|i| if i == dim { 1. } else { 0. }),
                            dist,
                            n,
                            h,
                        )),
                    );
                }
            }
        }
    }
    for (name, u) in [("XZ", [0.8, 0., 0.6]), ("YZ", [0., -0.6, 0.8])] {
        for n in [2, 3, 5] {
            for angle in [0., 45.] {
                let r = [angle, 0., 0.];
                let dist = 20000.;
                let s = 1.999955;
                let mut d = Document::new();
                let (ch, h) = stock(&mut d, 30., s);
                d.set_rotation(ch, r);
                let mut ids = vec![ch];
                let h = Hand {
                    c: rot_xyz(h.c, r),
                    ..h
                };
                let mut total = h;
                for j in 1..n {
                    let c = d.duplicate(&[ch])[0];
                    let shift = u.map(|a| a * dist * j as f64);
                    d.set_position(c, shift);
                    d.set_rotation(c, r);
                    ids.push(c);
                    total = add_disjoint(
                        total,
                        Hand {
                            c: add_p3(h.c, shift),
                            ..h
                        },
                    );
                }
                let pat = d.combine(CombineMode::Union, &ids).unwrap();
                let q = rot_xyz([1., 1., 19.], r);
                let cut = boxcut(&mut d, pat, q, [2.; 3], r);
                let out = sub(total, 8., q, 0.);
                record(
                    &mut f,
                    &format!("R{angle}_L30_g45_{name}_{n}_20000"),
                    d,
                    cut,
                    out,
                    Some(flux(30., s, r, u, dist, n, out)),
                );
            }
        }
    }
    for op in ["cross", "hole", "shell", "repeat", "other", "none"] {
        for dist in [2000., 20000., 200000., 2000000.] {
            let mut d = Document::new();
            let s = 1.999955;
            let (ch, one) = stock(&mut d, 30., s);
            let (p, h) = copies(&mut d, ch, one, Axis::Z, 2, dist, 2);
            let (id, h) = match op {
                "cross" => {
                    let cut = boxcut(&mut d, p, [4., 1.5, 1.5], [2., 3., 3.], [0.; 3]);
                    let w = sub(
                        Hand {
                            v: 18.,
                            a: 0.,
                            c: [4., 1.5, 1.5],
                        },
                        s * s,
                        [4., s / 3., s / 3.],
                        0.,
                    );
                    (
                        cut,
                        sub(
                            h,
                            w.v,
                            w.c,
                            2. * (9. - s * s / 2.) + 12. - 2. * (6. - 2. * s + s * SQRT_2),
                        ),
                    )
                }
                "hole" => {
                    let radius: f64 = 0.5;
                    let id = d
                        .hole(
                            p,
                            1.,
                            Some(21.),
                            FacePick {
                                point: [4., s, 20.],
                                normal: [0., 0., 1.],
                            },
                        )
                        .unwrap();
                    let w = sub(
                        Hand {
                            v: 20. * PI * radius * radius,
                            a: 0.,
                            c: [4., s, 10.],
                        },
                        2. * radius.powi(3) / 3.,
                        [4., s - 3. * PI * radius / 16., 3. * PI * radius / 32.],
                        0.,
                    );
                    (
                        id,
                        sub(
                            h,
                            w.v,
                            w.c,
                            40. * PI * radius
                                - 2. * radius * radius
                                - PI * radius * radius * (1.5 + SQRT_2 / 2.),
                        ),
                    )
                }
                "shell" => {
                    let id = d.shell(p, 0.25, None).unwrap();
                    let mut w = cavity(s, 0.25);
                    w.c[2] += dist / 2.;
                    (id, sub(h, 2. * w.v, w.c, 2. * w.a))
                }
                "repeat" => {
                    let q = [1., 1., 19.];
                    let cut = boxcut(&mut d, p, q, [2.; 3], [0.; 3]);
                    copies(&mut d, cut, sub(h, 8., q, 0.), Axis::X, 0, 100., 2)
                }
                "other" => {
                    let id = d.chamfer(p, 1., vec![[15., 0., 20.]]).unwrap();
                    (
                        id,
                        sub(
                            h,
                            15.,
                            [15., 1. / 3., 20. - 1. / 3.],
                            30. * (SQRT_2 - 2.) - 1.,
                        ),
                    )
                }
                _ => (p, h),
            };
            record(&mut f, &format!("{op}_{dist}"), d, id, h, None);
        }
    }
}
#[test]
fn traps() {
    let mut f = std::fs::File::create(format!(
        "/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferweld3/{}-traps.tsv",
        tag()
    ))
    .unwrap();
    writeln!(f,"id\troute\tpred\tmiss\tdoubt\tok\tstep\tshown\traw\thand\tdelta\tpred_xyz\tv\tvhand\tdv\tvok\ta\tahand\tda\taok").unwrap();
    for gap in [10., 30., 45., 80.] {
        for tip in [8., 15., 22.] {
            for a in [0.5, 1.99997, 2.00003, 3.] {
                let l = 30.;
                let s = 2. - gap * 1e-6;
                let p = [[0., 0.], [l, 0.], [l, 6.], [tip, 2.], [0., 6.]];
                let (area, [x, y], per) = poly_area_moment(&p);
                let mut d = Document::new();
                let sk = d.add_sketch(Plane::Xy);
                d.sketch_add(
                    sk,
                    Outline::Path {
                        start: p[0],
                        segments: p[1..]
                            .iter()
                            .chain(&p[..1])
                            .map(|&to| Segment::Line { to })
                            .collect(),
                    },
                )
                .unwrap();
                let ex = d.extrude(sk, 20.).unwrap();
                // x=1..3, y=a..4; at x=3 the shallowest far boundary is y=4.5
                let c = [2., (4. + a) / 2., 10.];
                let bx = boxcut(&mut d, ex, c, [2., 4. - a, 22.], [0.; 3]);
                let ch = d.chamfer(bx, s, vec![[l / 2., 0., 0.]]).unwrap();
                let h = sub(
                    Hand {
                        v: area * 20.,
                        a: 2. * area + per * 20.,
                        c: [x / area, y / area, 10.],
                    },
                    l * s * s / 2.,
                    [l / 2., s / 3., s / 3.],
                    l * s * (SQRT_2 - 2.) - s * s,
                );
                let w = 2.;
                let b = 4. - a;
                let t = (s - a).max(0.);
                let void = sub(
                    Hand {
                        v: w * b * 20.,
                        a: 0.,
                        c,
                    },
                    w * t * t / 2.,
                    [2., a + t / 3., t / 3.],
                    0.,
                );
                let da =
                    2. * (20. * b - t * t / 2.) + w * (40. - t) - w * (2. * b + t * (SQRT_2 - 1.));
                let hand = sub(h, void.v, void.c, da);
                record(
                    &mut f,
                    &format!("gap{gap}_tip{tip}_slot{a}"),
                    d,
                    ch,
                    hand,
                    None,
                );
            }
        }
    }
}
