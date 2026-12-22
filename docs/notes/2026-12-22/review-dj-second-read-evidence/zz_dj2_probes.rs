use solid_engine::{rounded_within, rotation, shown_step, FacePick, Mesh, MeshEngine, Outline, Plane, P3};
use solid_model::{CombineMode, Document, ItemId, Plane3, Shape, ShapeKind};
use std::time::Duration;

const AS_BEFORE: &str = "The exact kernel cannot keep this Chamfer at its size along both faces, so it is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.";
const RADIUS: f64 = 2.;

fn budget() -> Duration {
    Duration::from_secs(120)
}

#[derive(Clone, Copy)]
struct Place {
    at: P3,
    turn: P3,
    k: f64,
}
impl Place {
    fn p(&self, q: P3) -> P3 {
        let v = rotation::apply(&rotation::matrix_of(self.turn), q.map(|x| x * self.k));
        [v[0] + self.at[0], v[1] + self.at[1], v[2] + self.at[2]]
    }
}

#[derive(Clone, Copy)]
struct Stock {
    w0: f64, d0: f64, w1: f64, d1: f64, x1: f64, h: f64,
}
const LOFT: Stock = Stock { w0: 16., d0: 8., w1: 30., d1: 15., x1: 0., h: 40. };

impl Stock {
    fn make(self, d: &mut Document, pl: &Place) -> ItemId {
        let mut rect = |y: f64, x: f64, w: f64, depth: f64| {
            let id = d.add_sketch_placed(Plane::Xz, pl.p([x, y, 0.]), pl.turn).unwrap();
            d.sketch_add(id, Outline::Rect { center: [0.; 2], size: [w * pl.k, depth * pl.k] }).unwrap();
            id
        };
        let a = rect(0., 0., self.w0, self.d0);
        let b = rect(self.h, self.x1, self.w1, self.d1);
        d.loft(&[a, b]).unwrap()
    }
    fn walls(self) -> (f64, f64, f64, f64, f64, f64) {
        let (x0, z0) = (self.w0 / 2., self.d0 / 2.);
        let ax = (self.x1 + self.w1 / 2. - x0) / self.h;
        let axm = (self.x1 - self.w1 / 2. + x0) / self.h;
        let bz = (self.d1 / 2. - z0) / self.h;
        (x0, z0, self.h, ax, axm, bz)
    }
}

type V = [f64; 3];
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, s: f64) -> V { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: V) -> V { mul(a, 1. / dot(a, a).sqrt()) }

fn section(e: V, n1: V, n2: V, d: f64) -> (f64, V) {
    let mut t1 = unit(cross(n1, e));
    if dot(t1, n2) > 0. { t1 = mul(t1, -1.); }
    let mut t2 = unit(cross(n2, e));
    if dot(t2, n1) > 0. { t2 = mul(t2, -1.); }
    let alpha = dot(t1, t2).clamp(-1., 1.).acos();
    (0.5 * d * d * alpha.sin(), mul(add(t1, t2), d / 3.))
}

fn bottom_run_pick_and_hand(stock: Stock, d: f64) -> (P3, f64) {
    let (x0, z0, h, ax, _, bz) = stock.walls();
    let n_x = unit([1., -ax, 0.]);
    let n_z = unit([0., -bz, 1.]);
    let r = RADIUS;
    let zc = z0 + bz * r - r * (1. + bz * bz).sqrt();
    let top_phi = 1f64.atan2(bz);
    let arc = move |t: f64| {
        let phi = top_phi * (1. - t);
        let y = r - r * phi.cos();
        ([x0 + ax * y, y, zc + r * phi.sin()], [0., -phi.cos(), phi.sin()])
    };
    let tangent = arc(0.).0;
    let top = [x0 + ax * h, h, z0 + bz * h];
    let (b0, b1) = ([x0, 0., zc], [x0, 0., -z0]);
    let pieces: Vec<Box<dyn Fn(f64) -> (V, V)>> = vec![
        Box::new(move |t| (add(top, mul(sub(tangent, top), t)), n_z)),
        Box::new(arc),
        Box::new(move |t| (add(b0, mul(sub(b1, b0), t)), [0., -1., 0.])),
    ];
    let ends = [[0., 1., 0.], [0., bz, 1.]];
    const N: usize = 400;
    let step = 1e-5;
    let mut total = 0.;
    for piece in &pieces {
        for i in 0..=N {
            let t = i as f64 / N as f64;
            let w = if i == 0 || i == N { 1. } else if i % 2 == 1 { 4. } else { 2. } / (3. * N as f64);
            let (tm, tp) = ((t - step).max(0.), (t + step).min(1.));
            let (pm, pp) = (piece(tm).0, piece(tp).0);
            let d1 = mul(sub(pp, pm), 1. / (tp - tm));
            let mid = piece((tm + tp) / 2.).0;
            let d2 = mul(add(sub(pp, mul(mid, 2.)), pm), 4. / ((tp - tm) * (tp - tm)));
            let speed = dot(d1, d1).sqrt();
            let e = mul(d1, 1. / speed);
            let kappa = mul(sub(d2, mul(e, dot(d2, e))), 1. / (speed * speed));
            let (area, c) = section(e, n_x, piece(t).1, d);
            total += w * speed * area * (1. - dot(kappa, c));
        }
    }
    for (end, m) in [(0usize, ends[0]), (1, ends[1])] {
        let piece = &pieces[if end == 0 { 0 } else { pieces.len() - 1 }];
        let (t0, t1) = if end == 0 { (0., 1e-6) } else { (1. - 1e-6, 1.) };
        let e = unit(sub(piece(t1).0, piece(t0).0));
        let (area, c) = section(e, n_x, piece(if end == 0 { 0. } else { 1. }).1, d);
        let s = -dot(c, m) / dot(e, m);
        total += if end == 0 { -area * s } else { area * s };
    }
    (pieces[2](0.5).0, total)
}

fn boxed(d: &mut Document, size: f64, at: P3) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, Shape::Box { width: size, height: size, depth: size });
    d.set_position(b, at);
    b
}

fn link_of(m: &Mesh) -> &'static str {
    match (m.exact, m.approximation_reason()) {
        (true, _) => "Exact",
        (false, Some(AS_BEFORE)) => "Link3_AsBefore",
        (false, _) if !m.finish_runs.is_empty() => "Link2_AtSize",
        (false, _) => "Link4_Plain",
    }
}

#[test]
fn p3a_save_link2_link3_docs() {
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/out2";
    let mut home = Document::new();
    let l0 = LOFT.make(&mut home, &Place { at: [0.; 3], turn: [0.; 3], k: 1. });
    let f0 = home.fillet(l0, RADIUS, vec![[0., 0., LOFT.d0 / 2.]]).unwrap();
    let stock = MeshEngine::new().build_within(&home.tagged_solid_of(f0).unwrap(), budget()).unwrap();
    println!("HOME_STOCK exact={} V={:.6} A={:.6}", stock.exact, stock.volume, stock.area);

    let p = 1e7_f64;
    for (tag, size, fname) in [
        ("link2", 1.8_f64, "link2_1e7_back.solid.unchecked"),
        ("link3", 1.98_f64, "link3_1e7_back.solid.unchecked"),
    ] {
        let (pick_local, removed) = bottom_run_pick_and_hand(LOFT, size);
        let hand_v = stock.volume - removed;
        let pl = Place { at: [p, 0., 0.], turn: [0.; 3], k: 1. };
        let mut d = Document::new();
        let loft = LOFT.make(&mut d, &pl);
        let body = d.fillet(loft, RADIUS, vec![pl.p([0., 0., LOFT.d0 / 2.])]).unwrap();
        let chamfer = d.chamfer(body, size, vec![pl.p(pick_local)]).unwrap();
        let wide = 400. + 8e-9 * p.abs();
        let there = boxed(&mut d, wide, [p, 0., 0.]);
        let kept = d.combine(CombineMode::Intersect, &[chamfer, there]).unwrap();
        d.set_position(kept, [-p, 0., 0.]);
        let at_home = boxed(&mut d, wide, [0.; 3]);
        let id = d.combine(CombineMode::Intersect, &[kept, at_home]).unwrap();
        let json = d.to_json();
        std::fs::write(format!("{out_dir}/{fname}"), &json).unwrap();
        let saved = Document::from_json(&json).unwrap();
        let m = MeshEngine::new().build_within(&saved.tagged_solid_of(id).unwrap(), budget()).unwrap();
        let v = m.shown_volume(0.);
        let a = m.shown_area(0.);
        let (c, ce) = m.shown_centre(0.);
        println!(
            "SAVED {tag} size={size} link={} hand_v={hand_v:.6} (removed={removed:.6}) | V_shown={:.6} +- {:.6} written={} step={} | A_shown={:.6} +- {:.6} written={} step={} | C=({:.4},{:.4},{:.4}) +- {:.6} step={} | words={:?}",
            link_of(&m), v.value, v.error, rounded_within(v.value, v.error), shown_step(v.error),
            a.value, a.error, rounded_within(a.value, a.error), shown_step(a.error),
            c[0], c[1], c[2], ce, shown_step(ce), m.approximation_reason()
        );
    }
}

#[test]
fn p3b_shell_after_chained_chamfer() {
    // Compare Shell after chained Chamfer (Link 2 size 1.8, Link 3 size 1.98) at origin vs far out & back
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/out2";
    for (tag, size, wall, places) in [
        ("L2_shell_openY", 1.8_f64, 1.0_f64, vec![0.0, 1e6, 1e7, 1e8, 1e9]),
        ("L3_shell_openY", 1.98_f64, 1.0_f64, vec![0.0, 1e6, 1e7]),
        ("L2_shell_thin", 1.8_f64, 0.2_f64, vec![0.0, 1e7, 1e8]),
        ("L3_shell_thin", 1.98_f64, 0.2_f64, vec![0.0, 1e6, 1e7]),
        ("L2_shell_closed", 1.8_f64, 1.0_f64, vec![0.0, 1e7, 1e8]),
        ("L3_shell_closed", 1.98_f64, 1.0_f64, vec![0.0, 1e6, 1e7]),
    ] {
        let (pick_local, _) = bottom_run_pick_and_hand(LOFT, size);
        let closed = tag.contains("closed");
        let mut ref_v = None;
        let mut ref_a = None;
        for &p in &places {
            let backs: &[&str] = if p == 0.0 { &["Home"] } else { &["Placed", "Mirror"] };
            for &back in backs {
                let pl = Place { at: [p, 0., 0.], turn: [0.; 3], k: 1. };
                let mut d = Document::new();
                let loft = LOFT.make(&mut d, &pl);
                let body = d.fillet(loft, RADIUS, vec![pl.p([0., 0., LOFT.d0 / 2.])]).unwrap();
                let chamfer = d.chamfer(body, size, vec![pl.p(pick_local)]).unwrap();
                let open = if closed {
                    vec![]
                } else {
                    vec![FacePick { point: pl.p([0., LOFT.h, 0.]), normal: [0., 1., 0.] }]
                };
                let shell = match d.shell_faces(chamfer, wall, open) {
                    Some(s) => s,
                    None => { println!("SHELL_CHAIN {tag} p={p:e} back={back}: doc refused shell"); continue; }
                };
                let id = if p == 0.0 {
                    shell
                } else if back == "Placed" {
                    let wide = 400. + 8e-9 * p.abs();
                    let there = boxed(&mut d, wide, [p, 0., 0.]);
                    let kept = d.combine(CombineMode::Intersect, &[shell, there]).unwrap();
                    d.set_position(kept, [-p, 0., 0.]);
                    let at_home = boxed(&mut d, wide, [0.; 3]);
                    d.combine(CombineMode::Intersect, &[kept, at_home]).unwrap()
                } else {
                    d.mirror_with_mode(shell, Plane3::Yz, p / 2., false, true).unwrap()
                };
                let json = d.to_json();
                let saved = Document::from_json(&json).unwrap();
                let solid = saved.tagged_solid_of(id).unwrap();
                match MeshEngine::new().build_within(&solid, budget()) {
                    Ok(m) => {
                        let v = m.shown_volume(0.);
                        let a = m.shown_area(0.);
                        let (c, ce) = m.shown_centre(0.);
                        let vw = rounded_within(v.value, v.error);
                        let vs = shown_step(v.error);
                        let aw = rounded_within(a.value, a.error);
                        let a_s = shown_step(a.error);
                        if p == 0.0 {
                            ref_v = Some(v.value);
                            ref_a = Some(a.value);
                        }
                        let rv = ref_v.unwrap_or(v.value);
                        let ra = ref_a.unwrap_or(a.value);
                        let v_ok = (vw - rv).abs() <= vs + 1e-9 && (v.value - rv).abs() <= v.error + 1e-9;
                        let a_ok = (aw - ra).abs() <= a_s + 1e-9;
                        let flag = if v_ok && a_ok { "OK" } else { "CHECK" };
                        if flag == "CHECK" {
                            let _ = std::fs::write(format!("{out_dir}/shell_chain_{tag}_{p}_{back}.solid.unchecked"), &json);
                        }
                        println!(
                            "{flag} SHELL_CHAIN {tag} p={p:e} back={back} link={} V={:.4}+-{:.4} (w={vw} s={vs} ref={rv:.4}) A={:.4}+-{:.4} (w={aw} s={a_s} ref={ra:.4}) C=({:.3},{:.3},{:.3})+-{:.4} words={:?}",
                            link_of(&m), v.value, v.error, a.value, a.error, c[0], c[1], c[2], ce, m.approximation_reason()
                        );
                    }
                    Err(e) => println!("REF  SHELL_CHAIN {tag} p={p:e} back={back}: {}", e.message),
                }
            }
        }
    }

    // Also: stock mirrored out and back -> Fillet -> Chamfer -> Shell (open Y)
    for (tag, size, c_dist) in [("L2_mir_shell", 1.8, 1e7), ("L3_mir_shell", 1.98, 1e7), ("L2_mir_shell_1e9", 1.8, 1e9)] {
        let (pick_local, _) = bottom_run_pick_and_hand(LOFT, size);
        for mirrored in [false, true] {
            let mut d = Document::new();
            let loft = LOFT.make(&mut d, &Place { at: [0.; 3], turn: [0.; 3], k: 1. });
            let stock = if mirrored {
                let out = d.mirror_with_mode(loft, Plane3::Yz, c_dist, false, true).unwrap();
                d.mirror_with_mode(out, Plane3::Yz, c_dist, false, true).unwrap()
            } else {
                loft
            };
            let body = d.fillet(stock, RADIUS, vec![[0., 0., LOFT.d0 / 2.]]).unwrap();
            let chamfer = d.chamfer(body, size, vec![pick_local]).unwrap();
            let shell = d.shell_faces(chamfer, 1.0, vec![FacePick { point: [0., LOFT.h, 0.], normal: [0., 1., 0.] }]).unwrap();
            let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(shell).unwrap();
            match MeshEngine::new().build_within(&solid, budget()) {
                Ok(m) => {
                    let v = m.shown_volume(0.);
                    println!(
                        "MIR_SHELL {tag} mir={mirrored} link={} V={:.6}+-{:.6} w={} s={} A={:.4}",
                        link_of(&m), v.value, v.error, rounded_within(v.value, v.error), shown_step(v.error), m.area
                    );
                }
                Err(e) => println!("REF MIR_SHELL {tag} mir={mirrored}: {}", e.message),
            }
        }
    }
}

#[test]
fn p4_link3_45pct_sweep() {
    let (pick_local, _) = bottom_run_pick_and_hand(LOFT, 1.98);
    // Test both Link 2 (1.8) and Link 3 (1.98) across powers of 2 and non-powers of 2
    let cs = [0.5_f64, 16.0, 100.0, 1024.0, 10000.0, 65536.0, 100000.0, 1048576.0, 1e6, 1e7, 1e8];
    for (link_name, size) in [("L2", 1.8_f64), ("L3", 1.98_f64)] {
        // Still build once
        let still = {
            let mut d = Document::new();
            let loft = LOFT.make(&mut d, &Place { at: [0.; 3], turn: [0.; 3], k: 1. });
            let body = d.fillet(loft, RADIUS, vec![[0., 0., LOFT.d0 / 2.]]).unwrap();
            let chamfer = d.chamfer(body, size, vec![pick_local]).unwrap();
            let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(chamfer).unwrap();
            MeshEngine::new().build_within(&solid, budget()).unwrap()
        };
        let se = still.shown_volume(0.).error;
        let sv = still.shown_volume(0.).value;
        println!("STILL {link_name} link={} rawV={:.9} shownV={:.9} err={:.9e} A={:.6}", link_of(&still), still.volume, sv, se, still.area);
        for &c in &cs {
            let mut d = Document::new();
            let loft = LOFT.make(&mut d, &Place { at: [0.; 3], turn: [0.; 3], k: 1. });
            let out = d.mirror_with_mode(loft, Plane3::Yz, c, false, true).unwrap();
            let stock = d.mirror_with_mode(out, Plane3::Yz, c, false, true).unwrap();
            let body = d.fillet(stock, RADIUS, vec![[0., 0., LOFT.d0 / 2.]]).unwrap();
            let chamfer = d.chamfer(body, size, vec![pick_local]).unwrap();
            let solid = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(chamfer).unwrap();
            match MeshEngine::new().build_within(&solid, budget()) {
                Ok(moved) => {
                    let me = moved.shown_volume(0.).error;
                    let mv = moved.shown_volume(0.).value;
                    let hand = f64::EPSILON / 2. * (6. * LOFT.w1 / 2. + 10. * c) * moved.area;
                    let apart = me - se;
                    let rel = (apart - hand) / hand;
                    println!(
                        "P4 {link_name} c={c:<12} link={} dRawV={:+.6e} dShownV={:+.6e} dA={:+.6e} apart={:+.6e} hand={:.6e} apart-hand={:+.6e} rel={:+.4}%",
                        link_of(&moved), moved.volume - still.volume, mv - sv, moved.area - still.area, apart, hand, apart - hand, rel * 100.
                    );
                }
                Err(e) => println!("P4 {link_name} c={c:<12} REFUSED: {}", e.message),
            }
        }
    }
}
