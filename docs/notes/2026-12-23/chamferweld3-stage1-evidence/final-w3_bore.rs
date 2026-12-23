//! A rail within the blend's zone can consume the last strip of a side.
//! Integrate the intended section independently of the kernel, including that strip.
use solid_engine::{FacePick, Mesh, MeshEngine, Outline, Plane, Plane3, Segment, Solid};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::{f64::consts::PI, sync::Arc, time::Duration};
#[path = "support/temp_place.rs"]
mod temp_place;
use temp_place::TempPlace;

type Point = [f64; 2];

#[derive(Clone, Copy, Default)]
struct Section {
    area: f64,
    moment: Point,
    perimeter: f64,
}
impl Section {
    fn add(&mut self, area: f64, centre: Point, length: f64) {
        self.area += area;
        for i in 0..2 {
            self.moment[i] += area * centre[i];
        }
        self.perimeter += length;
    }
    fn line(&mut self, [x, y]: Point, [u, v]: Point) {
        self.add((x * v - y * u) / 2., [(x + u) / 3., (y + v) / 3.], (x - u).hypot(y - v));
    }
    // Replace a chord by a circular arc. Add the signed segment and its first moment.
    fn arc(&mut self, c: Point, r: f64, start: f64, end: f64) {
        let a = end - start;
        let half = a / 2.;
        let mid = (end + start) / 2.;
        let d = 4. * r * half.sin().powi(3) / (3. * (a - a.sin()));
        self.add(
            r * r * (a - a.sin()) / 2.,
            [c[0] + d * mid.cos(), c[1] + d * mid.sin()],
            r * (a.abs() - 2. * half.sin().abs()),
        );
    }
    fn prism(&self, h: f64) -> Figures {
        Figures {
            v: self.area * h,
            a: self.area * 2. + self.perimeter * h,
            c: [self.moment[0] / self.area, self.moment[1] / self.area, h / 2.],
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Figures {
    v: f64,
    a: f64,
    c: [f64; 3],
}

#[derive(Clone, Copy)]
struct Stock {
    angle: f64,
    curved: bool,
    h: f64,
    l: f64,
    w: f64,
}
impl Stock {
    // DD's width controls run straight up or round a quarter circle.
    // The arc stock in the main sweep instead starts at 30 degrees.
    fn dd(&self) -> bool {
        matches!(self.angle, 60. | 100.)
    }
    fn point(&self, s: f64) -> Point {
        let b = (180. - self.angle).to_radians();
        [self.l + s * b.cos(), s * b.sin()]
    }
    fn arc_point(&self, angle: f64) -> Point {
        let [x, y] = self.point(self.w);
        if self.dd() {
            return if angle == 90. {
                [x - 5., y + 5.]
            } else {
                [x - 5. + 5. / 2f64.sqrt(), y + 5. / 2f64.sqrt()]
            };
        }
        let u = angle.to_radians();
        [x + 5. * (u.cos() - 30f64.to_radians().cos()), y + 5. * (u.sin() - 0.5)]
    }
    fn top(&self) -> Point {
        [
            if self.curved {
                self.arc_point(90.)[0]
            } else {
                self.point(self.w)[0] - if self.angle == 90. { 4. } else { 0. }
            },
            10.,
        ]
    }
    fn build(&self, d: &mut Document, s: f64) -> ItemId {
        let mut segments = vec![
            Segment::Line { to: [self.l, 0.] },
            Segment::Line { to: self.point(self.w) },
        ];
        if self.curved {
            segments.push(Segment::Arc {
                through: self.arc_point(60.),
                to: self.arc_point(90.),
            });
        }
        segments.extend([self.top(), [0., 10.], [0.; 2]].map(|to| Segment::Line { to }));
        let sk = d.add_sketch(Plane::Xy);
        d.sketch_add(
            sk,
            Outline::Path {
                start: [0.; 2],
                segments,
            },
        )
        .unwrap();
        let ex = d.extrude(sk, self.h).unwrap();
        if self.dd() {
            return d.chamfer(ex, s, vec![[self.l, 0., 5.]]).unwrap();
        }
        let m = built(&d.tagged_solid_of(ex).unwrap()).unwrap();
        let p = [self.l, 0., self.h / 2.];
        let ix = m.edge_at(p).unwrap();
        let ch = d.chamfer(ex, s, vec![p]).unwrap();
        d.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
        ch
    }
    fn section(&self, s: f64) -> Section {
        let mut p = vec![[0.; 2], [self.l - s, 0.], self.point(s), self.point(self.w)];
        let mut f = Section::default();
        if self.curved {
            let q = self.arc_point(90.);
            f.arc([q[0], q[1] - 5.], 5., if self.dd() { 0. } else { PI / 6. }, PI / 2.);
            p.push(q);
        }
        p.extend([self.top(), [0., 10.], [0.; 2]]);
        for pair in p.windows(2) {
            f.line(pair[0], pair[1]);
        }
        f
    }
    // Closed shell. The short side has disappeared in the inner offset. Intersect
    // the parallel to the bevel with the next offset line or circle.
    fn inner(&self, s: f64, t: f64) -> Section {
        let [x, y] = self.point(self.w);
        let [u, v] = self.point(s);
        let slope = (u - self.l + s) / v;
        let bottom = self.l - s - t * slope.hypot(1.);
        let on_bevel = |z: f64| [bottom + slope * z, z];
        let top = self.top()[0];
        let mut f = Section::default();
        let mut p = vec![[t, t], on_bevel(t)];
        if self.curved {
            let q = self.arc_point(90.);
            let c = [q[0], q[1] - 5.];
            let r = 5. - t;
            let b = (bottom - c[0]) * slope - c[1];
            let k = 1. + slope * slope;
            let z = ((b * b - k * ((bottom - c[0]).powi(2) + c[1] * c[1] - r * r)).sqrt() - b) / k;
            let a = on_bevel(z);
            f.arc(c, r, (z - c[1]).atan2(a[0] - c[0]), PI / 2.);
            f.arc(q, t, -PI / 2., -PI);
            p.extend([a, [q[0], q[1] - t], [top - t, q[1]], [top - t, 10. - t]]);
        } else {
            let m = (top - x) / (10. - y);
            let x0 = x - m * y - t * m.hypot(1.);
            p.extend([on_bevel((x0 - bottom) / (slope - m)), [x0 + m * (10. - t), 10. - t]]);
        }
        p.extend([[t, 10. - t], [t, t]]);
        for pair in p.windows(2) {
            f.line(pair[0], pair[1]);
        }
        f
    }
}

fn built(solid: &Solid) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(120))
}

fn later(stock: Stock, s: f64, d: &mut Document, c: ItemId, feature: &str) -> (ItemId, Figures) {
    let h = stock.h;
    let mut section = stock.section(s);
    let mut f = section.prism(h);
    let id = match feature {
        "Fillet" => {
            let area = 1. - PI / 4.;
            let centre = (0.5 - PI / 4. + 1. / 3.) / area;
            section.add(-area, [centre; 2], PI / 2. - 2.);
            f = section.prism(h);
            d.fillet(c, 1., vec![[0., 0., h / 2.]]).unwrap()
        }
        "Hole" => {
            section.add(-PI, [5.; 2], 2. * PI);
            f = section.prism(h);
            d.hole(
                c,
                2.,
                None,
                FacePick {
                    point: [5., 5., h],
                    normal: [0., 0., 1.],
                },
            )
            .unwrap()
        }
        "Shell" => {
            let inner = stock.inner(s, 0.5).prism(h - 1.);
            for i in 0..2 {
                f.c[i] = (f.c[i] * f.v - inner.c[i] * inner.v) / (f.v - inner.v);
            }
            f.v -= inner.v;
            f.a += inner.a;
            d.shell(c, 0.5, None).unwrap()
        }
        "Mirror" => {
            f.c[1] = -10.;
            f.v *= 2.;
            f.a *= 2.;
            d.mirror_with_mode(c, Plane3::Xz, -10., true, true).unwrap()
        }
        "Linear" | "Circular" => {
            let pattern = if feature == "Linear" {
                f.c[1] += 30.;
                f.v *= 3.;
                f.a *= 3.;
                PatternKind::Linear {
                    axis: Axis::Y,
                    spacing: 30.,
                    count: 3,
                }
            } else {
                let x = -2. * stock.l;
                f.c = [x, 0., h / 2.];
                f.v *= 6.;
                f.a *= 6.;
                PatternKind::Circular {
                    axis: Axis::Z,
                    center: [x, 0., 0.],
                    angle: 360.,
                    count: 6,
                }
            };
            let id = d.pattern(c, pattern).unwrap();
            d.set_whole_body(id, true);
            id
        }
        "Place" => {
            f.c[0] += 1e6;
            c
        }
        "Second" => {
            let b = 10. - 1e-5;
            section.add(-b * b / 2., [b / 3.; 2], b * (2f64.sqrt() - 2.));
            f = section.prism(h);
            d.chamfer(c, b, vec![[0., 0., h / 2.]]).unwrap()
        }
        "Union" => {
            f.c[1] += 15.;
            f.v *= 2.;
            f.a *= 2.;
            let other = stock.build(d, s);
            d.set_position(other, [0., 30., 0.]);
            d.combine(CombineMode::Union, &[c, other]).unwrap()
        }
        _ => unreachable!(),
    };
    (id, f)
}

struct Row<'a> {
    stock: Stock,
    size: f64,
    feature: &'a str,
    expected: &'a str,
    hand: Figures,
}

impl Row<'_> {
    fn check(&self, d: &Document, id: ItemId, red: &mut Vec<String>, single_loss: f64) -> f64 {
        let Self {
            stock,
            size,
            feature,
            expected,
            hand: f,
        } = *self;
        let Stock { angle, curved, h, l, w } = stock;
        let name = format!("{angle} {} {h} {l} {w} {size} {feature}", curved as u8);
        let mut solid = d.tagged_solid_of(id).unwrap();
        if feature == "Place" {
            solid = Solid::Placed {
                solid: Box::new(solid),
                position: [1e6, 0., 0.],
                rotation: [0.; 3],
            };
        }
        let m = match built(&solid) {
            Ok(m) => m,
            Err(e) => {
                assert!(
                    expected == "failed"
                        && (e.message.contains("wide beside")
                            || e.message.contains("triangle model could not verify")),
                    "{name} {}",
                    e.message
                );
                return 0.;
            }
        };
        let route = if m.exact { "exact" } else { "about" };
        assert_eq!(route, expected, "{name}");
        let v = m.shown_volume(0.);
        let a = m.shown_area(0.);
        let (c, dc) = m.shown_centre(0.);
        let good = (f.v - v.value).abs() <= v.error
            && (f.a - a.value).abs() <= a.error
            && (0..3).all(|i| (f.c[i] - c[i]).abs() <= dc);
        // One swept skin can hide the numerical loss of several copies.
        // After another cut demand the stock sweep per occurrence. On a second
        // bevel the second stock is the result of the first, to within
        // the thin strip. Leave a millionth for it and for integration.
        let mut floor = 0.;
        if m.exact && size == w - 1e-5 {
            let copies = match feature {
                "Mirror" | "Union" => 2.,
                "Linear" => 3.,
                "Circular" => 6.,
                _ => 1.,
            };
            let second = if feature == "Second" {
                stock.section(size).prism(h).a
            } else {
                0.
            };
            if matches!(
                feature,
                "new" | "open" | "Place" | "Mirror" | "Union" | "Circular" | "Linear"
            ) {
                // Rigid copies all carry the same signed difference
                // from the hand volume, even when their moments cancel.
                floor = copies * single_loss * (1. - 1e-6);
            } else {
                floor = (stock.section(0.).prism(h).a + second) * 1e-5 * (1. - 1e-6);
            }
        }
        if !good || v.error < floor {
            red.push(format!(
                "{name} hand {f:?}, volume {v:?} (minimum doubt {floor}), area {a:?}, centre {c:?} ± {dc}"
            ));
        }
        (f.v - v.value).abs()
    }
}

#[test]
fn the_last_strip() {
    let place = TempPlace::new("chamfer-weld");
    let path = place.join("strip.solid");
    let mut red = vec![];
    let mut cases = 0;
    // Angle, arc, height, length, width, route on f2009a8f, then Sizes.
    // Decades and the bisections from the weld sweep. Above width, compare
    // with the limit at width. DD adds four oversizes and two one-end welds.
    for line in include_str!("chamfer_weld/grid.txt").lines() {
        let mut fields = line.split_whitespace();
        let [angle, arc, h, l, w] = std::array::from_fn(|_| fields.next().unwrap().parse::<f64>().unwrap());
        let stock = Stock {
            angle,
            curved: arc > 0.,
            h,
            l,
            w,
        };
        let expected = fields.next().unwrap();
        for size in fields.map(|v| v.parse::<f64>().unwrap()) {
            cases += 1;
            let mut doc = Document::new();
            let ch = stock.build(&mut doc, size);
            let hand = stock.section(size.min(w)).prism(h);
            let loss = Row {
                stock,
                size,
                feature: "new",
                expected,
                hand,
            }
            .check(&doc, ch, &mut red, 0.);
            doc.save(&path).unwrap();
            let doc = Document::open(&path).unwrap();
            Row {
                stock,
                size,
                feature: "open",
                expected,
                hand,
            }
            .check(&doc, ch, &mut red, loss);
            if size == w - 1e-5 {
                for feature in [
                    "Fillet", "Hole", "Shell", "Mirror", "Linear", "Circular", "Place", "Second", "Union",
                ] {
                    let mut d = Document::from_json(&doc.to_json()).unwrap();
                    let (id, hand) = later(stock, size, &mut d, ch, feature);
                    let expected = if stock.curved && feature == "Shell" {
                        "about"
                    } else {
                        "exact"
                    };
                    Row {
                        stock,
                        size,
                        feature,
                        expected,
                        hand,
                    }
                    .check(&d, id, &mut red, loss);
                }
            }
        }
    }
    assert_eq!(cases, 621 + 6);
    assert!(
        red.is_empty(),
        "{} rows outside doubt or short of a sweep, first {}",
        red.len(),
        red[0]
    );
}

#[path="chamfer_weld/contact.rs"] mod contact;
#[path="chamfer_weld/prisms.rs"] mod prisms;
mod readings {
//! The trim fitted at the cross bore has its own error even though
//! the straight chamfer does not reach the boss (review DW).
use super::*;
use solid_model::{Shape, ShapeKind};
#[test]
fn fitted_trim_and_weld_add() {
    let mut misses = vec![];
    let place = TempPlace::new("weld-trim");
    let gaps_ft = [-4.5e-5, -3e-5, -1e-5, 0.0, 1e-5, 3e-5, 4.5e-5];
    for &gap in &gaps_ft {
        let s = 2.0 + gap;
        // A half-round boss. Integrate the bore by slicing both
        // cylinders at y=14.5+2 cos(theta) with Simpson weights.
        {
            let mut d = Document::new();
            let sk = d.add_sketch(Plane::Xy);
            d.sketch_add(
                sk,
                Outline::Path {
                    start: [0., 0.],
                    segments: vec![
                        Segment::Line { to: [30., 0.] },
                        Segment::Line { to: [30., 12.] },
                        Segment::Line { to: [25., 12.] },
                        Segment::Arc {
                            through: [20., 17.],
                            to: [15., 12.],
                        },
                        Segment::Line { to: [11., 12.] },
                        Segment::Line { to: [7., 2.] },
                        Segment::Line { to: [3., 12.] },
                        Segment::Line { to: [0., 12.] },
                        Segment::Line { to: [0., 0.] },
                    ],
                },
            )
            .unwrap();
            let ex = d.extrude(sk, 20.0).unwrap();
            let cyl = d.add(ShapeKind::Cylinder);
            d.set_shape(
                cyl,
                Shape::Cylinder {
                    radius: 2.0,
                    height: 14.0,
                },
            );
            d.set_rotation(cyl, [0.0, 0.0, 90.0]);
            d.set_position(cyl, [20.0, 14.5, 10.0]);
            let stock_id = d.combine(CombineMode::Cut, &[ex, cyl]).unwrap();
            let ch = super::contact::bevel(&mut d, stock_id, s, true);

            let mut bore_v = 0.0;
            let mut bore_my = 0.0;
            let mut bore_wall_a = 0.0;
            let mut boss_cut_a = 0.0;
            let n_int = 4096;
            for i in 0..=n_int {
                let th = PI * (i as f64) / (n_int as f64);
                let w_s = (PI / (3.0 * n_int as f64))
                    * if i == 0 || i == n_int {
                        1.0
                    } else if i % 2 == 0 {
                        2.0
                    } else {
                        4.0
                    };
                let y = 14.5 + 2.0 * th.cos();
                let z_half = 2.0 * th.sin();
                let dy_abs = 2.0 * th.sin() * w_s;
                let x_half = (25.0 - (y - 12.0).powi(2)).sqrt();
                let dv = 4.0 * z_half * x_half * dy_abs;
                bore_v += dv;
                bore_my += dv * y;
                bore_wall_a += 4.0 * x_half * (2.0 * w_s);
                boss_cut_a += 2.0 * (2.0 * z_half) * (5.0 / x_half) * dy_abs;
            }
            let poly = vec![
                [0., 0.],
                [30., 0.],
                [30., 12.],
                [11., 12.],
                [7., 2.],
                [3., 12.],
                [0., 12.],
            ];
            let h_poly = contact::wedge(&poly, s);
            let semi_a = 0.5 * PI * 25.0;
            let semi_v = semi_a * 20.0;
            let semi_cy = 12.0 + 20.0 / (3.0 * PI);
            let v_with_boss = h_poly.v + semi_v;
            let a_with_boss = h_poly.a + 2.0 * semi_a + (PI * 5.0 - 10.0) * 20.0;
            let c_with_boss = [
                (h_poly.v * h_poly.c[0] + semi_v * 20.0) / v_with_boss,
                (h_poly.v * h_poly.c[1] + semi_v * semi_cy) / v_with_boss,
                (h_poly.v * h_poly.c[2] + semi_v * 10.0) / v_with_boss,
            ];
            let v = v_with_boss - bore_v;
            let a = a_with_boss - boss_cut_a + bore_wall_a;
            let c = [
                (v_with_boss * c_with_boss[0] - bore_v * 20.0) / v,
                (v_with_boss * c_with_boss[1] - bore_my) / v,
                (v_with_boss * c_with_boss[2] - bore_v * 10.0) / v,
            ];

            for pass in ["built", "open"] {
                if pass == "open" {
                    let path = place.join("trim.solid.unchecked");
                    d.save(&path).unwrap();
                    d = Document::open(&path).unwrap();
                }
                let mesh = built(&d.tagged_solid_of(ch).unwrap()).unwrap();

                let vol = mesh.shown_volume(0.);
                let area = mesh.shown_area(0.);
                let (p, dc) = mesh.shown_centre(0.);
                let route=if mesh.exact {"exact"}else{"triangles"};
                for (key,x,hand,doubt) in [("V",vol.value,v,vol.error),("A",area.value,a,area.error),("X",p[0],c[0],dc),("Y",p[1],c[1],dc),("Z",p[2],c[2],dc)]{
                   let step=solid_engine::shown_step(doubt);
                   let shown=solid_engine::Bounded{value:x,error:doubt}.shown();
                   eprintln!("READING\t{gap}\t{pass}\t{route}\t{key}\t{x}\t{hand}\t{doubt}\t{shown}\t{step}\t{}\t{}\t{:?}",(x-hand).abs()<=doubt,(shown-hand).abs()<=step,mesh.approximation_reason());
                }
                if (vol.value - v).abs() > vol.error
                    || (area.value - a).abs() > area.error
                    || (0..3).any(|i| (p[i] - c[i]).abs() > dc)
                {
                    misses.push(format!("{gap} {pass} dV {} +/- {}", (vol.value - v).abs(), vol.error));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{misses:?}");
}
}
