//! Independent review DY probe for chamferflare2 (89bcaf78) vs base (c4a52fbb).
//! Self-contained: depends only on solid_engine and solid_model so it runs identically on trial and base.

use solid_engine::{
    shown_step, BoolMode, Bounded, FacePick, Mesh, MeshEngine, Outline, PatternStep, Plane, Plane3,
    Profile, Segment, Solid,
};
use solid_model::{Document, ItemId};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, SQRT_2};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const FINAL: Duration = Duration::from_secs(120);

fn out_dir() -> PathBuf {
    let dir = std::env::var("REVIEW_DY_OUT")
        .unwrap_or_else(|_| "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dy/tables".into());
    let p = PathBuf::from(dir);
    let _ = fs::create_dir_all(&p);
    p
}

fn tag() -> String {
    std::env::var("REVIEW_DY_TAG").unwrap_or_else(|_| "trial".into())
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn route_name(m: &Mesh) -> String {
    if m.exact {
        return "exact".into();
    }
    let why = m.approximation_reason().unwrap_or("");
    if why.contains("in triangles on the exact") {
        "link2".into()
    } else if why.contains("rolling ball") || why.contains("set back") {
        "link3".into()
    } else {
        "link4".into()
    }
}

fn fmt_written(b: Bounded) -> (String, String) {
    let step = shown_step(b.error);
    let step_s = if step.is_finite() { format!("{step}") } else { "-".into() };
    let val_s = match b.readable(None) {
        Some(v) => format!("{v:.3}"),
        None => "unreadable".into(),
    };
    (step_s, val_s)
}

fn clean_sentence(s: &str) -> String {
    s.replace('\t', " ").replace('\n', " ").replace('\r', " ")
}

fn inside_doubt(b: Bounded, hand: f64) -> bool {
    (b.value - hand).abs() <= b.error + 32. * (hand.next_up() - hand)
}

// ---------- Independent hand-figure math (Simpson quadrature & analytic) ----------

fn simpson(a: f64, b: f64, n: usize, f: impl Fn(f64) -> f64) -> f64 {
    let n = if n % 2 == 0 { n } else { n + 1 };
    let h = (b - a) / n as f64;
    let mut sum = f(a) + f(b);
    for i in 1..n {
        let w = if i % 2 == 1 { 4. } else { 2. };
        sum += w * f(a + i as f64 * h);
    }
    sum * h / 3.
}

fn slope_deg(deg: i32) -> f64 {
    match deg {
        45 => 1.,
        -45 => -1.,
        _ => f64::from(deg).to_radians().tan(),
    }
}

/// Independent hand volume and surface area for a flared plate with a Chamfer or Fillet
/// on the front top edge (y=0, z=height, length=l, flare slopes m_r, m_l over y in [0, 10]).
fn hand_plate(
    round: bool,
    stock: &str,
    l: f64,
    right_deg: i32,
    left_deg: i32,
    h: f64,
    s: f64,
) -> (f64, f64) {
    if stock == "cylinder" {
        return hand_cylinder(round, f64::from(right_deg), s);
    }
    let mr = slope_deg(right_deg);
    let ml = slope_deg(left_deg);
    let k = mr + ml;
    let width = |y: f64| l + k * y.min(10.);
    let w10 = width(10.);
    let sec = (1. + mr * mr).sqrt() + (1. + ml * ml).sqrt();
    let is_mini = stock.starts_with("mini");
    let base_area = if is_mini {
        0.5 * (l + w10) * 10.
    } else {
        0.5 * (l + w10) * 10. + w10 * 20.
    };
    let perim = if is_mini {
        l + w10 + 10. * sec
    } else {
        l + w10 + 40. + 10. * sec
    };

    if stock == "draft" {
        // 2 degree inward draft on all vertical faces of the symmetric 45° plate (l=2, w10=22).
        let g = 2f64.to_radians();
        let tan_g = g.tan();
        let cos_g = g.cos();
        // Horizontal cross-section at height z (from 0 to h): offset inward by d(z) = z * tan(g).
        // Corner offset factor for 6-gon with angles: front 135°, 135°, mid 135°, 135°, back 90°, 90°.
        // Change in perimeter per unit inward offset: 2*(tan(45°) + 2*tan(22.5°)) = 2*(1 + 2*(sqrt(2)-1)) = 4*sqrt(2) - 2?
        // Let's compute directly from exact inset polygon vertices at offset d!
        let poly_metrics = |d: f64| -> (f64, f64, f64) {
            let y_front = d;
            let y_back = 30. - d;
            let x_straight = w10 / 2. - d;
            // Right flared line: x - y = l/2, normal (1,-1)/sqrt(2), inset by d: x - y = l/2 - d*sqrt(2)
            let x_front = y_front + l / 2. - d * SQRT_2;
            let y_knee = x_straight - (l / 2. - d * SQRT_2);
            let trap = (x_front + x_straight) * (y_knee - y_front);
            let rect = 2. * x_straight * (y_back - y_knee);
            let area = trap + rect;
            let per = 2. * x_front + 2. * x_straight + 2. * (y_back - y_knee) + 2. * SQRT_2 * (y_knee - y_front);
            (area, per, 2. * x_front)
        };
        let v_stock = simpson(0., h, 64, |z| poly_metrics(z * tan_g).0);
        let (a0, _, _) = poly_metrics(0.);
        let (ah, _, l_top) = poly_metrics(h * tan_g);
        let side_a = simpson(0., h, 64, |z| poly_metrics(z * tan_g).1) / cos_g;
        let a_stock = a0 + ah + side_a;
        // Finish on top front edge of length l_top, dihedral angle theta_n = pi/2 - g (interior = pi/2 + g).
        // Wait: inward draft leans front wall BACK (+y) as z increases, so normal to front wall is (0, -cos g, sin g).
        // Top normal is (0, 0, 1). Dot = sin g => turn between outward normals is pi/2 - g?
        // WAIT: inward draft narrows the top! As z increases, y_front = z*tan(g) increases (+y).
        // So the outward normal of front face points (-y, +z): (0, -cos g, +sin g).
        // Wait: dot((0,0,1), (0,-cos g, sin g)) = +sin g > 0, so angle between outward normals is pi/2 - g!
        // Interior dihedral angle is pi - (pi/2 - g) = pi/2 + g (obtuse!).
        let alpha = FRAC_PI_2 + g; // interior dihedral angle
        // Along top face (+y), unit vector is (0, 1, 0), width increases at rate dW/dy = 2 (two 45° walls).
        // Along front face (downward along wall), unit vector is (0, -sin g, -cos g).
        // Wait: on front face at distance u down from top edge: z = h - u cos g, y_front = z tan g = (h - u cos g) tan g.
        // x_front(z) = (l/2) + z tan g * (1 - sqrt(2)), so dW/du = 2 * (-cos g) * tan g * (1 - sqrt(2)) = 2 * sin g * (sqrt(2) - 1)!
        let m_down = 2. * (SQRT_2 - 1.) * g.sin();
        let (rem_v, loss_a) = if !round {
            // Chamfer of size s along both faces: triangle in (u_top, u_front) with u_top >= 0, u_front >= 0, u_top + u_front <= s.
            // Jacobian of (u_top, u_front) -> 2D section is sin(alpha).
            // Width at (u_top, u_front) is l_top + 2*u_top + m_down*u_front.
            let area_sec = 0.5 * s * s * alpha.sin();
            let rem_v = area_sec * (l_top + (2. + m_down) * s / 3.);
            let bevel_w = 2. * s * (alpha / 2.).sin();
            let bevel_a = bevel_w * (l_top + (2. + m_down) * s / 2.);
            let top_loss = s * (l_top + s);
            let front_loss = s * (l_top + 0.5 * m_down * s);
            // Side wall loss: each flared wall has plane normal (cos g, -cos g, sin g) / sqrt(2 cos^2 g + sin^2 g)?
            // Actually, side face is tilted at angle g from vertical, so projection of section onto side face has factor sqrt(2)/cos(g) each!
            let side_loss = 2. * (SQRT_2 / cos_g) * area_sec;
            (rem_v, top_loss + front_loss + side_loss - bevel_a)
        } else {
            // Fillet of radius s in interior angle alpha = pi/2 + g (turn theta = pi/2 - g).
            let theta = PI - alpha;
            let setback = s * (theta / 2.).tan();
            let dist_c = s / (alpha / 2.).sin();
            // Bisector direction: (e_top + e_front) / (2 cos(alpha/2)), where gradient of width along e_top is 2 and along e_front is m_down.
            // By symmetry of the removed circular corner about the bisector, centroid distance along bisector gives exact integral!
            let tri_a = 0.5 * setback * setback * alpha.sin();
            let seg_a = 0.5 * s * s * (theta - theta.sin());
            let sec_a = tri_a - seg_a;
            let tri_m = tri_a * (2. / 3.) * setback * (alpha / 2.).cos();
            let seg_m = seg_a * dist_c - (2. / 3.) * (s * (theta / 2.).sin()).powi(3);
            let grad_bis = (2. + m_down) / (2. * (alpha / 2.).cos());
            let rem_v = sec_a * l_top + grad_bis * (tri_m - seg_m);
            let arc_a = s * (theta * l_top + grad_bis * (dist_c * theta - 2. * s * (theta / 2.).sin()));
            let top_loss = setback * (l_top + setback);
            let front_loss = setback * (l_top + 0.5 * m_down * setback);
            let side_loss = 2. * (SQRT_2 / cos_g) * sec_a;
            (rem_v, top_loss + front_loss + side_loss - arc_a)
        };
        return (v_stock - rem_v, a_stock - loss_a);
    }

    let mut v = base_area * h;
    let mut a = 2. * base_area + perim * h;

    let (mut rem_v, mut loss_a, sec_u) = if !round {
        let rv = simpson(0., s, 64, |y| width(y) * (s - y));
        let top_l = simpson(0., s, 64, |y| width(y));
        let front_l = l * s;
        let sec_u = 0.5 * s * s;
        let side_l = sec * sec_u;
        let bevel_a = SQRT_2 * top_l;
        (rv, top_l + front_l + side_l - bevel_a, sec_u)
    } else {
        let rv = simpson(0., FRAC_PI_2, 128, |phi| {
            let y = s * (1. - phi.cos());
            width(y) * s * (1. - phi.sin()) * s * phi.sin()
        });
        let top_l = simpson(0., s, 64, |y| width(y));
        let front_l = l * s;
        let sec_u = s * s * (1. - FRAC_PI_4);
        let side_l = sec * sec_u;
        let round_a = simpson(0., FRAC_PI_2, 128, |phi| {
            let y = s * (1. - phi.cos());
            width(y) * s
        });
        (rv, top_l + front_l + side_l - round_a, sec_u)
    };

    match stock {
        "hole" | "after" | "small" | "near" | "inside" | "cross" | "arcHole" | "miniHole" => {
            let r = match stock {
                "small" => 0.2,
                "miniHole" => 0.5,
                "near" | "inside" | "cross" => 1.,
                _ => 2.,
            };
            v -= PI * r * r * h;
            a += 2. * PI * r * h - 2. * PI * r * r;
            if stock == "cross" {
                rem_v -= 2. / 3.;
                loss_a += (SQRT_2 - 1.) * FRAC_PI_2 + 2.;
            }
            if stock == "inside" {
                rem_v -= PI * s / 2.;
                loss_a += (SQRT_2 - 1.) * PI + PI * s;
            }
        }
        "cut" => {
            v -= 16. * h;
            a += 16. * h - 32.;
        }
        "bevel" => {
            v -= 0.5 * w10;
            a -= 1.0 + w10 * (2. - SQRT_2);
        }
        "round" => {
            let q = 1. - FRAC_PI_4;
            v -= q * w10;
            a -= 2. * q + w10 * (2. - FRAC_PI_2);
        }
        "support" => {
            v += 4. * 34. * (h + 2.);
            a += 2. * (4. * 34. + 38. * (h + 2.)) - 2. * 30. * h;
            loss_a -= 2. * sec_u;
        }
        "pattern" | "keep" => {
            v *= 2.;
            a *= 2.;
        }
        "shell" => {
            let q = 27. - (3. * SQRT_2 - 1.) - 8.;
            let inner = 64. + 16. * q;
            v -= inner * (h - 6.);
            a += 2. * inner + (h - 6.) * (16. * SQRT_2 + 16. + 2. * q);
        }
        "none" | "mirror" | "mini" | "arc" => {}
        _ => panic!("unknown stock {stock}"),
    }
    if stock.starts_with("arc") {
        let dx = |y: f64| (100. - (8. - y).powi(2)).sqrt() - 6.;
        let ds = |y: f64| 10. / (6. + dx(y));
        let extra = simpson(0., 8., 256, dx) + 4. * 22.;
        v += extra * h;
        a += 2. * extra + h * (4. + 10. * 0.8f64.asin() - 8.);
        if round {
            let y = |t: f64| s * (1. - t.cos());
            let wt = |t: f64| s * s * t.sin() * (1. - t.sin());
            rem_v += simpson(0., FRAC_PI_2, 256, |t| dx(y(t)) * wt(t));
            loss_a += simpson(0., s, 256, dx)
                + simpson(0., FRAC_PI_2, 256, |t| (ds(y(t)) - 1.) * wt(t) - s * dx(y(t)));
        } else {
            rem_v += simpson(0., s, 256, |y| dx(y) * (s - y));
            loss_a += simpson(0., s, 256, |y| (1. - SQRT_2) * dx(y) + (ds(y) - 1.) * (s - y));
        }
    }
    (v - rem_v, a - loss_a)
}

fn hand_cylinder(round: bool, xc: f64, s: f64) -> (f64, f64) {
    let r = 20.0_f64;
    let z0 = (r * r - xc * xc).sqrt();
    let theta0 = z0.atan2(xc); // angle from +x to (xc, z0)
    // Kept region is x <= xc inside circle of radius 20, height 40 along Y.
    let kept_half_angle = PI - theta0; // from theta0 to pi
    let base_area = r * r * kept_half_angle + xc * z0;
    let perim = 2. * z0 + 2. * r * kept_half_angle;
    let v0 = 40. * base_area;
    let a0 = 2. * base_area + 40. * perim;
    if !round {
        // Chamfer setback s along flat x=xc to (xc, z0 - s) and arc length s along cylinder to theta1 = theta0 + s/r.
        let delta = s / r;
        let theta1 = theta0 + delta;
        let (x2, z2) = (r * theta1.cos(), r * theta1.sin());
        // Removed area = triangle((xc,z0), (xc,z0-s), (x2,z2)) + circular segment between theta0 and theta1
        let tri = 0.5 * s * (xc - x2);
        let seg = 0.5 * r * r * (delta - delta.sin());
        let rem_sec = tri + seg;
        let bevel_len = (xc - x2).hypot((z0 - s) - z2);
        let shorten = 2. * s - bevel_len;
        (v0 - 40. * rem_sec, a0 - 2. * rem_sec - 40. * shorten)
    } else {
        // Fillet radius s tangent to circle R=20 (internally) and line x=xc.
        let cx = xc - s;
        let cz = ((r - s).powi(2) - cx * cx).sqrt();
        let xt = r * cx / (r - s);
        let zt = r * cz / (r - s);
        // Integrate (z_outer(x) - z_fillet(x)) for x in [xt, xc].
        // Substitute x = cx + s*cos(u) or directly Simpson on smooth x in [xt, xc] via angle on fillet!
        let phi_t = (zt - cz).atan2(xt - cx); // angle on fillet circle at tangency (equals outer angle!)
        let rem_sec = simpson(0., phi_t, 512, |phi| {
            let x = cx + s * phi.cos();
            let dx = s * phi.sin(); // -dx/dphi > 0 as phi goes 0 -> phi_t (x goes xc -> xt)
            let z_out = (r * r - x * x).sqrt();
            let z_fil = cz + s * phi.sin();
            (z_out - z_fil) * dx
        });
        let arc_outer = r * (phi_t - theta0);
        let arc_fillet = s * phi_t;
        let flat_lost = z0 - cz;
        let shorten = flat_lost + arc_outer - arc_fillet;
        (v0 - 40. * rem_sec, a0 - 2. * rem_sec - 40. * shorten)
    }
}

// ---------- Grid case generator (independent copy of parameter lists for comparison) ----------

#[derive(Clone, Copy, Debug, PartialEq)]
struct GridCase {
    round: bool,
    stock: &'static str,
    length: f64,
    right: i32,
    left: i32,
    height: f64,
    size: f64,
    mesh: bool,
}

impl GridCase {
    fn id(self) -> String {
        let op = if self.round { "F" } else { "C" };
        let m = if self.mesh { "-mesh" } else { "" };
        if self.stock == "cylinder" {
            format!("{op}-cyl-{}-s{}", self.right, self.size)
        } else {
            format!(
                "{op}-{}-L{}-a{}-b{}-h{}-s{}{m}",
                self.stock, self.length, self.right, self.left, self.height, self.size
            )
        }
    }

    fn plate(round: bool) -> Self {
        Self {
            round,
            stock: "none",
            length: 2.,
            right: 45,
            left: 45,
            height: 12.,
            size: 4.,
            mesh: false,
        }
    }
    fn mini(round: bool) -> Self {
        Self {
            stock: "mini",
            length: 0.5,
            height: 3.,
            size: 2.,
            ..Self::plate(round)
        }
    }
    fn cylinder(round: bool, x: i32, size: f64) -> Self {
        Self {
            stock: "cylinder",
            right: x,
            left: 0,
            length: 40.,
            height: 40.,
            size,
            ..Self::plate(round)
        }
    }
    fn build_solid(self) -> Solid {
        let (pre, l, h, s) = (self.stock, self.length, self.height, self.size);
        let (a, b) = if pre == "cylinder" {
            (f64::from(self.right), 0.)
        } else {
            (slope_deg(self.right), slope_deg(self.left))
        };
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
        let mut part = if !self.round {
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
        part
    }
}

fn all_grid_cases() -> (Vec<GridCase>, Vec<GridCase>) {
    let mut grid = vec![];
    for round in [false, true] {
        let plate = GridCase::plate(round);
        let mut rows = vec![];
        let mut add = |c| {
            if !rows.contains(&c) {
                rows.push(c);
            }
        };
        for stock in ["none", "hole", "after"] {
            for length in [0.5, 1., 2., 4., 10., 50.] {
                let sizes: &[f64] = if length <= 2. {
                    &[0.1, 1., 2., 3., 4., 5., 6., 8.]
                } else {
                    &[1., 4., 8.]
                };
                for &size in sizes {
                    add(GridCase { stock, length, size, ..plate });
                }
            }
        }
        for stock in ["none", "hole"] {
            for right in [0, 5, 15, 30, 40, 45, 50, 60, 70, 75, 80] {
                for left in [0, right] {
                    let stock = if stock == "hole" && (right < 15 || left == 0) {
                        "small"
                    } else {
                        stock
                    };
                    add(GridCase { stock, right, left, ..plate });
                }
            }
            for (right, left) in [(45, -5), (60, -5), (80, -5), (70, -30), (0, -15), (-10, -10)] {
                let stock = if stock == "hole" { "small" } else { stock };
                let length = if right.min(left) <= -10 { 12. } else { 2. };
                add(GridCase { stock, length, right, left, ..plate });
            }
            for height in [2f64, 4., 4.001, 4.1, 6., 8., 12., 40., 100.] {
                for size in [1., height.min(4.), if height <= 8. { height } else { 4. }] {
                    add(GridCase { stock, height, size, ..plate });
                }
            }
        }
        for stock in [
            "small", "near", "cut", "bevel", "round", "mirror", "keep", "pattern", "draft",
            "support", "shell", "arc", "arcHole", "cross", "inside",
        ] {
            let sizes: &[f64] = match stock {
                "shell" | "near" => &[1., 4.],
                "cross" | "inside" if round => &[],
                "cross" | "inside" => &[4.],
                _ => &[1., 4., 6.],
            };
            let right = if matches!(stock, "support" | "arc" | "arcHole") { 0 } else { 45 };
            for &size in sizes {
                add(GridCase { stock, size, right, ..plate });
            }
        }
        for (stock, length, size) in [
            ("hole", 2., 4.),
            ("none", 0.5, 2.),
            ("none", 0.5, 4.),
            ("none", 2., 4.),
        ] {
            add(GridCase { stock, length, size, mesh: true, ..plate });
        }
        for stock in ["mini", "miniHole"] {
            for size in [1., 1.1, 1.25, 1.5, 1.75, 2., 2.5, 2.9] {
                add(GridCase { stock, size, ..GridCase::mini(round) });
            }
        }
        grid.extend(rows);
    }
    for round in [false, true] {
        for x in [-10, 0, 5, 10] {
            for s in [1., 4., 8.] {
                if !round || x >= 0 || s < 5. {
                    grid.push(GridCase::cylinder(round, x, s));
                }
            }
        }
    }
    let mut stress = vec![];
    for x in [-19, -18, -17, -16, -15, -14, -12, -10, -8, -6, -4, -2] {
        for k in [0.1, 0.3, 0.5, 0.7, 0.8, 0.9, 0.95, 0.98, 0.99] {
            stress.push(GridCase::cylinder(true, x, k * f64::from(20 + x) / 2.));
        }
    }
    (grid, stress)
}

fn top_rail_x(m: &Mesh, y_target: f64, z_target: f64) -> (f64, f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for p in &m.positions {
        if ((p[1] as f64) - y_target).abs() < 1e-2 && ((p[2] as f64) - z_target).abs() < 1e-2 {
            lo = lo.min(p[0] as f64);
            hi = hi.max(p[0] as f64);
        }
    }
    (lo, hi)
}

// ---------- ITEM 2: Named parts ----------
#[test]
fn item2_named_parts() {
    let t = tag();
    let path = out_dir().join(format!("item2-{t}.tsv"));
    let mut f = File::create(&path).unwrap();
    writeln!(f, "name\troute\texact\traw_v\terr_v\tstep_v\twritten_v\thand_v\tinside_v\traw_a\terr_a\tstep_a\twritten_a\thand_a\tinside_a\trail_lo_x\trail_hi_x\tsentence").unwrap();

    // 1. Named plate from N-711 document
    let doc_path = repo_root().join("docs/notes/2026-12-22/review-dd-chamfersize1-second-read-evidence/S-named-S-order-1-2-4.solid.unchecked");
    let doc = Document::from_json(&fs::read_to_string(&doc_path).unwrap()).unwrap();
    let solid = doc.tagged_solid_of(4).unwrap();
    let miss = doc.sketch_miss(4);
    let (hv, ha) = hand_plate(false, "hole", 2., 45, 45, 12., 4.);
    match MeshEngine::new().build_within(&solid, FINAL) {
        Ok(m) => {
            let bv = m.shown_volume(miss);
            let ba = m.shown_area(miss);
            let (sv, wv) = fmt_written(bv);
            let (sa, wa) = fmt_written(ba);
            let (lo, hi) = top_rail_x(&m, 4., 12.);
            writeln!(
                f,
                "named_plate_n711\t{}\t{}\t{:.9}\t{:.9e}\t{sv}\t{wv}\t{hv:.9}\t{}\t{:.9}\t{:.9e}\t{sa}\t{wa}\t{ha:.9}\t{}\t{lo:.4}\t{hi:.4}\t{}",
                route_name(&m), m.exact, bv.value, bv.error, inside_doubt(bv, hv),
                ba.value, ba.error, inside_doubt(ba, ha),
                clean_sentence(m.approximation_reason().unwrap_or("-"))
            ).unwrap();
        }
        Err(e) => {
            writeln!(f, "named_plate_n711\trefused\tfalse\t-\t-\t-\t-\t{hv:.9}\tfalse\t-\t-\t-\t-\t{ha:.9}\tfalse\t-\t-\t{}", clean_sentence(&e.message)).unwrap();
        }
    }

    // 2. Four-point trapezoid (Chamfer size 2 & Fillet radius 2)
    for (name, round) in [("trapezoid_chamfer2", false), ("trapezoid_fillet2", true)] {
        let c = GridCase::mini(round);
        let (hv, ha) = hand_plate(round, "mini", 0.5, 45, 45, 3., 2.);
        match MeshEngine::new().build_within(&c.build_solid(), FINAL) {
            Ok(m) => {
                let bv = m.shown_volume(0.);
                let ba = m.shown_area(0.);
                let (sv, wv) = fmt_written(bv);
                let (sa, wa) = fmt_written(ba);
                let (lo, hi) = top_rail_x(&m, 2., 3.);
                writeln!(
                    f,
                    "{name}\t{}\t{}\t{:.9}\t{:.9e}\t{sv}\t{wv}\t{hv:.9}\t{}\t{:.9}\t{:.9e}\t{sa}\t{wa}\t{ha:.9}\t{}\t{lo:.4}\t{hi:.4}\t{}",
                    route_name(&m), m.exact, bv.value, bv.error, inside_doubt(bv, hv),
                    ba.value, ba.error, inside_doubt(ba, ha),
                    clean_sentence(m.approximation_reason().unwrap_or("-"))
                ).unwrap();
            }
            Err(e) => {
                writeln!(f, "{name}\trefused\tfalse\t-\t-\t-\t-\t{hv:.9}\tfalse\t-\t-\t-\t-\t{ha:.9}\tfalse\t-\t-\t{}", clean_sentence(&e.message)).unwrap();
            }
        }
    }
    println!("item2 wrote {}", path.display());
}

// ---------- ITEM 3 & ITEM 5: Full 630-row grid + 24 width rows + 40-row sample ----------
#[test]
fn item3_and_5_grid() {
    let t = tag();
    let (grid, stress) = all_grid_cases();
    assert_eq!(grid.len(), 521);
    assert_eq!(stress.len(), 108);
    let mut all: Vec<(&'static str, Option<GridCase>)> = grid.into_iter().map(|c| ("grid", Some(c))).collect();
    all.push(("grid", None)); // 522nd row: named_plate_n711 document
    all.extend(stress.into_iter().map(|c| ("stress", Some(c))));

    let n = all.len();
    assert_eq!(n, 630);
    let doc_path = repo_root().join("docs/notes/2026-12-22/review-dd-chamfersize1-second-read-evidence/S-named-S-order-1-2-4.solid.unchecked");
    let named_doc_json = fs::read_to_string(&doc_path).unwrap();
    let next = AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<String>>> = (0..n).map(|_| std::sync::Mutex::new(None)).collect();

    let named_doc_ref = &named_doc_json;
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let named_doc_json = named_doc_ref;
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n { break; }
                    let (group, opt_c) = all[i];
                    let (id_str, solid, miss, hv, ha, mesh_only) = match opt_c {
                        Some(c) => {
                            let (hv, ha) = hand_plate(c.round, c.stock, c.length, c.right, c.left, c.height, c.size);
                            (c.id(), c.build_solid(), 0., hv, ha, c.mesh)
                        }
                        None => {
                            let doc = Document::from_json(named_doc_json).unwrap();
                            let solid = doc.tagged_solid_of(4).unwrap();
                            let miss = doc.sketch_miss(4);
                            let (hv, ha) = hand_plate(false, "hole", 2., 45, 45, 12., 4.);
                            ("S-named-S-order-1-2-4".into(), solid, miss, hv, ha, false)
                        }
                    };
                    let mut engine = if mesh_only { MeshEngine::mesh_only() } else { MeshEngine::new() };
                    let line = match engine.build_within(&solid, FINAL) {
                        Ok(m) => {
                            let bv = m.shown_volume(miss);
                            let ba = m.shown_area(miss);
                            let (sv, wv) = fmt_written(bv);
                            let (sa, wa) = fmt_written(ba);
                            let iv = inside_doubt(bv, hv);
                            let ia = inside_doubt(ba, ha);
                            let rv = (bv.value - hv).abs() <= 0.0005;
                            let ra = (ba.value - ha).abs() <= 0.0005;
                            format!(
                                "{group}\t{id_str}\t{}\t{}\t{:.9}\t{:.9e}\t{sv}\t{wv}\t{hv:.9}\t{iv}\t{rv}\t{:.9}\t{:.9e}\t{sa}\t{wa}\t{ha:.9}\t{ia}\t{ra}\t{}",
                                route_name(&m), m.exact,
                                bv.value, bv.error, ba.value, ba.error,
                                clean_sentence(m.approximation_reason().unwrap_or("-"))
                            )
                        }
                        Err(e) => {
                            format!(
                                "{group}\t{id_str}\trefused\tfalse\t-\t-\t-\t-\t{hv:.9}\tfalse\tfalse\t-\t-\t-\t-\t{ha:.9}\tfalse\tfalse\t{}",
                                clean_sentence(&e.message)
                            )
                        }
                    };
                    *results[i].lock().unwrap() = Some(line);
                }
            });
        }
    });

    let path = out_dir().join(format!("item3-grid-{t}.tsv"));
    let mut f = File::create(&path).unwrap();
    writeln!(f, "group\tid\troute\texact\traw_v\terr_v\tstep_v\twritten_v\thand_v\tinside_v\tright_v\traw_a\terr_a\tstep_a\twritten_a\thand_a\tinside_a\tright_a\tsentence").unwrap();
    for r in results {
        writeln!(f, "{}", r.into_inner().unwrap().unwrap()).unwrap();
    }
    println!("item3 wrote {} ({n} rows)", path.display());
}

// ---------- ITEM 4: Saved files (3-section Loft Pair/Trio + BQ 2-section file) ----------
fn make_loft_pair_trio(k: f64, middle: bool, drilled: bool) -> (Document, ItemId) {
    let mut d = Document::new();
    let mut sections = vec![];
    for (y, r) in [(0., 8.), (20., 11.5), (40., 15.)] {
        if !middle && y == 20. { continue; }
        let i = d.add_sketch_placed(Plane::Xz, [0., y * k, 0.], [0.; 3]).unwrap();
        d.sketch_add(i, Outline::Rect { center: [0.; 2], size: [r * 2. * k, r * k] }).unwrap();
        sections.push(i);
    }
    let stock = d.loft(&sections).unwrap();
    let round = d.fillet(stock, 2. * k, vec![[0., 0., 4. * k]]).unwrap();
    let bevel = d.chamfer(round, k, vec![[11.5 * k, 20. * k, 5.75 * k]]).unwrap();
    let id = if drilled {
        d.hole(bevel, 5. * k, None, FacePick { point: [0., 40. * k, 0.], normal: [0., 1., 0.] }).unwrap()
    } else {
        bevel
    };
    (d, id)
}

#[test]
fn item4_saved_files() {
    let t = tag();
    let path = out_dir().join(format!("item4-saved-{t}.tsv"));
    let mut f = File::create(&path).unwrap();
    writeln!(f, "case\tmode\troute\texact\tmesh_v\tshown_v\terr_v\tstep_v\twritten_v\tmesh_a\tshown_a\terr_a\tstep_a\twritten_a\tbottom_max_x\tsentence").unwrap();

    let bq_path = repo_root().join("docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-together.solid.unchecked");
    let bq_json = fs::read_to_string(&bq_path).unwrap();

    let cases: Vec<(String, Document, ItemId, f64)> = vec![
        { let (d, id) = make_loft_pair_trio(1., true, false); ("3sec_k1_Pair".into(), d, id, 1.) },
        { let (d, id) = make_loft_pair_trio(1., true, true); ("3sec_k1_Trio".into(), d, id, 1.) },
        { let (d, id) = make_loft_pair_trio(2., true, false); ("3sec_k2_Pair".into(), d, id, 2.) },
        { let (d, id) = make_loft_pair_trio(2., true, true); ("3sec_k2_Trio".into(), d, id, 2.) },
        { let (d, id) = make_loft_pair_trio(1., false, false); ("2sec_k1_Pair".into(), d, id, 1.) },
        { let (d, id) = make_loft_pair_trio(1., false, true); ("2sec_k1_Trio".into(), d, id, 1.) },
        ("BQ_saved_Pair".into(), Document::from_json(&bq_json).unwrap(), 6, 1.),
        ("BQ_saved_Trio".into(), Document::from_json(&bq_json).unwrap(), 7, 1.),
    ];

    for (name, d, id, k) in cases {
        let solid = d.tagged_solid_of(id).unwrap();
        let miss = d.sketch_miss(id);
        for (mode, mesh_only) in [("normal", false), ("mesh_only", true)] {
            let mut engine = if mesh_only { MeshEngine::mesh_only() } else { MeshEngine::new() };
            match engine.build_within(&solid, FINAL) {
                Ok(m) => {
                    let bv = m.shown_volume(miss);
                    let ba = m.shown_area(miss);
                    let (sv, wv) = fmt_written(bv);
                    let (sa, wa) = fmt_written(ba);
                    let bmax = m.positions.iter()
                        .filter(|p| (p[1] as f64).abs() <= 1e-3 * k)
                        .map(|p| p[0] as f64)
                        .fold(f64::NEG_INFINITY, f64::max);
                    writeln!(
                        f,
                        "{name}\t{mode}\t{}\t{}\t{:.9}\t{:.9}\t{:.9e}\t{sv}\t{wv}\t{:.9}\t{:.9}\t{:.9e}\t{sa}\t{wa}\t{bmax:.4}\t{}",
                        route_name(&m), m.exact, m.volume, bv.value, bv.error, m.area, ba.value, ba.error,
                        clean_sentence(m.approximation_reason().unwrap_or("-"))
                    ).unwrap();
                }
                Err(e) => {
                    writeln!(f, "{name}\t{mode}\trefused\tfalse\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{}", clean_sentence(&e.message)).unwrap();
                }
            }
        }
    }
    println!("item4 wrote {}", path.display());
}

// ---------- ITEM 6: Adversarial tests of the new exact guard (span.rs) ----------
#[test]
fn item6_guard_adversarial() {
    let t = tag();
    let path = out_dir().join(format!("item6-guard-{t}.tsv"));
    let mut f = File::create(&path).unwrap();
    writeln!(f, "case\troute\texact\traw_v\terr_v\twritten_v\thand_v\tdiff_v\tinside_v\traw_a\thand_a\tsentence").unwrap();

    let hole = |base: Solid, x: f64, y: f64, h: f64, r: f64| Solid::Hole {
        solid: base.into(),
        shape: Default::default(),
        diameter: 2. * r,
        depth: None,
        at: FacePick { point: [x, y, h], normal: [0., 0., 1.] },
    };
    let box_at = |pos: [f64; 3], size: [f64; 3]| Solid::Placed {
        solid: Solid::Box { size }.into(),
        position: pos,
        rotation: [0.; 3],
    };
    let extrude_poly = |pts: &[[f64; 2]], h: f64| Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: pts[0],
                segments: pts[1..].iter().map(|&to| Segment::Line { to }).chain(std::iter::once(Segment::Line { to: pts[0] })).collect(),
            }],
        },
        plane: Plane::Xy,
        height: h,
        both: false,
    };

    let mut cases: Vec<(String, Solid, f64, f64)> = vec![];

    // A. Size over face width on composite stock (hole plate height=4, sizes 4.00005, 4.0001, 4.001, 4.1, 5, 6)
    for &s in &[3.99996, 4.0, 4.00005, 4.0001, 4.001, 4.1, 5.0, 6.0] {
        let base = extrude_poly(&[[-1., 0.], [1., 0.], [11., 10.], [11., 30.], [-11., 30.], [-11., 10.]], 4.);
        let stock = hole(base, 0., 20., 4., 2.);
        let part = Solid::Chamfer { solid: stock.into(), size: s, edges: vec![[0., 0., 4.]] };
        let (hv, ha) = if s <= 4.0 { hand_plate(false, "hole", 2., 45, 45, 4., s) } else { (f64::NAN, f64::NAN) };
        cases.push((format!("flared_hole_h4_chamfer_s{s}"), part, hv, ha));
    }
    // B. Narrow step/ledge on composite stock: 60x30x12 block with a 2mm wide step along +Y front, cut with Chamfer 1.5, 2, 2.001, 3, 4
    // Actually: extrude L-step in YZ? Easier: 60x30x12 box minus a 60x28x10 cutout on top -> front wall is 2mm thick (y in [0,2], z in [0,12]), rear floor z in [0,2].
    for &s in &[1.5, 2.0, 2.001, 2.5, 4.0] {
        let base = extrude_poly(&[[-30., 0.], [30., 0.], [30., 30.], [-30., 30.]], 12.);
        let cutout = box_at([0., 16., 7.], [62., 28., 10.]); // y in [2, 30], z in [2, 12]
        let stock = Solid::Boolean { mode: BoolMode::Difference, a: base.into(), tools: vec![cutout] };
        let v_stock = 60. * 30. * 12. - 60. * 28. * 10.;
        let part = Solid::Chamfer { solid: stock.clone().into(), size: s, edges: vec![[0., 0., 12.]] };
        let hv = if s <= 2.0 { v_stock - 0.5 * s * s * 60. } else { f64::NAN };
        cases.push((format!("ledge_w2_chamfer_s{s}"), part, hv, f64::NAN));
    }
    // C. Long front face split by a deep notch: front edge y=0 has two segments [-50, -25] and [25, 50] plus a tiny 2mm island [-1, 1] on the SAME front plane and SAME top plane!
    // Picking ONLY the 2mm segment [-1, 1]: span::allowance scans ALL trims of `left` (top face) and `right` (front face)!
    // Wait: top face has trims from x=-50 to x=+50 in y in [0, s]! So `span::allowance` will compute span = 100 mm -> allowance = 0.5 * s^2 * 100!
    // What if we chamfer [-1, 1] at s=2, 4, 6 (with 45° or 90° notch walls)?
    for &s in &[2.0, 4.0, 6.0, 8.0] {
        // Plate [-50,50]x[0,30]x12, with two notches cut from y=0 to y=15 at x in [-25,-1] and [1,25] -> center finger is 2mm wide!
        let base = extrude_poly(&[[-50., 0.], [50., 0.], [50., 30.], [-50., 30.]], 12.);
        let n1 = box_at([-13., 7.5, 6.], [24., 15., 14.]);
        let n2 = box_at([13., 7.5, 6.], [24., 15., 14.]);
        let stock = Solid::Boolean { mode: BoolMode::Difference, a: base.into(), tools: vec![n1, n2] };
        let v_stock = 100. * 30. * 12. - 2. * 24. * 15. * 12.;
        let part = Solid::Chamfer { solid: stock.clone().into(), size: s, edges: vec![[0., 0., 12.]] };
        let hv = v_stock - 0.5 * s * s * 2.;
        cases.push((format!("split_finger2_chamfer_s{s}"), part, hv, f64::NAN));
        let part_f = Solid::Fillet { solid: stock.into(), radius: s, edges: vec![[0., 0., 12.]] };
        let hvf = v_stock - (1. - FRAC_PI_4) * s * s * 2.;
        cases.push((format!("split_finger2_fillet_s{s}"), part_f, hvf, f64::NAN));
    }
    // D. Edge ending on a curved face (cylinder cut flat WITH a hole so composite=true)
    for round in [false, true] {
        for &(x, s) in &[(-10, 4.), (0, 4.), (5, 4.), (5, 8.), (10, 4.), (10, 8.)] {
            let cyl = Solid::Cylinder { radius: 20., top_radius: 20., height: 40. };
            let cut = box_at([x as f64 + 20., 0., 0.], [40., 60., 60.]);
            let stock = Solid::Boolean { mode: BoolMode::Difference, a: cyl.into(), tools: vec![cut] };
            let pos = [x as f64, 0., (400. - (x * x) as f64).sqrt()];
            let part = if round {
                Solid::Fillet { solid: stock.into(), radius: s, edges: vec![pos] }
            } else {
                Solid::Chamfer { solid: stock.into(), size: s, edges: vec![pos] }
            };
            let (hv, ha) = hand_cylinder(round, x as f64, s);
            cases.push((format!("cyl_{}_x{}_s{}", if round {"F"} else {"C"}, x, s), part, hv, ha));
        }
    }
    // E. Hole overlapping or right beside the bevel strip on flared plate (y = 2, 3, 4, 5; r = 2; s = 4)
    for &hy in &[2.0, 3.0, 4.0, 4.5, 5.0, 6.0] {
        let base = extrude_poly(&[[-1., 0.], [1., 0.], [11., 10.], [11., 30.], [-11., 30.], [-11., 10.]], 12.);
        let stock = hole(base, 0., hy, 12., 2.);
        let part = Solid::Chamfer { solid: stock.into(), size: 4., edges: vec![[0., 0., 12.]] };
        let (hv, ha) = if hy >= 6.0 { hand_plate(false, "hole", 2., 45, 45, 12., 4.) } else { (f64::NAN, f64::NAN) };
        cases.push((format!("flared_hole_at_y{hy}_s4"), part, hv, ha));
    }
    // F. Closing inward flare (-45° both sides on L=4, h=12) where face narrows to 0 at y=2: Chamfer s=1.5, 2, 2.5, 4 on composite stock (with hole at y=15)
    for &s in &[1.5, 2.0, 2.5, 4.0] {
        // Front edge y=0 is [-5, 5] (L=10), sides narrow at -45° to [-1, 1] at y=4, then straight to y=20?
        // Better: [-4, 0], [4, 0], [1, 3], [10, 12], [10, 30], [-10, 30], [-10, 12], [-1, 3]
        let base = extrude_poly(&[[-4., 0.], [4., 0.], [1., 3.], [10., 12.], [10., 30.], [-10., 30.], [-10., 12.], [-1., 3.]], 12.);
        let stock = hole(base, 0., 20., 12., 2.);
        let part = Solid::Chamfer { solid: stock.clone().into(), size: s, edges: vec![[0., 0., 12.]] };
        cases.push((format!("neck_narrow_s{s}"), part, f64::NAN, f64::NAN));
    }
    // G. Steep acute/obtuse dihedral on composite stock
    for &deg in &[15.0_f64, 30.0, 60.0, 120.0, 150.0] {
        let rad = deg.to_radians();
        let p2 = [20. * rad.cos(), 20. * rad.sin()];
        let p3 = [20. + 20. * rad.cos(), 20. * rad.sin().max(5.) + 10.];
        let base = extrude_poly(&[[0., 0.], [20., 0.], p3, p2], 12.);
        let stock = hole(base, 15., 5., 12., 1.5);
        for round in [false, true] {
            let part = if round {
                Solid::Fillet { solid: stock.clone().into(), radius: 2., edges: vec![[0., 0., 6.]] }
            } else {
                Solid::Chamfer { solid: stock.clone().into(), size: 2., edges: vec![[0., 0., 6.]] }
            };
            let pts = [[0., 0.], [20., 0.], p3, p2];
            let mut shoelace = 0.;
            for i in 0..4 {
                let a = pts[i];
                let b = pts[(i + 1) % 4];
                shoelace += a[0] * b[1] - b[0] * a[1];
            }
            let v_stock = 0.5 * shoelace.abs() * 12. - PI * 2.25 * 12.;
            let turn = PI - rad;
            let rem_sec = if round {
                4. * ((turn / 2.).tan() - turn / 2.)
            } else {
                0.5 * 4. * turn.sin()
            };
            let hv = v_stock - rem_sec * 12.;
            cases.push((format!("dihedral_{deg}_{}", if round {"F2"} else {"C2"}), part, hv, f64::NAN));
        }
    }
    // H. Slot 1.5 mm behind a 2mm front edge on a flared plate with Hole (Chamfer s=4 cuts right across slot!)
    for &s in &[1.5, 2.0, 4.0] {
        let base = extrude_poly(&[[-1., 0.], [1., 0.], [11., 10.], [11., 30.], [-11., 30.], [-11., 10.]], 12.);
        let slot = box_at([0., 2.5, 6.], [20., 2., 14.]); // y in [1.5, 3.5]
        let stock = Solid::Boolean { mode: BoolMode::Difference, a: base.into(), tools: vec![slot] };
        let part = Solid::Chamfer { solid: stock.into(), size: s, edges: vec![[0., 0., 12.]] };
        cases.push((format!("flared_slot_y1.5_s{s}"), part, f64::NAN, f64::NAN));
    }
    // I. Step on top face 2mm behind a 2mm front edge on flared plate (boss rising from z=12 to z=18 for y>=2)
    for &s in &[2.0, 3.0, 4.0] {
        let base = extrude_poly(&[[-1., 0.], [1., 0.], [11., 10.], [11., 30.], [-11., 30.], [-11., 10.]], 12.);
        let boss = box_at([0., 16., 15.], [30., 28., 6.]); // y in [2, 30], z in [12, 18]
        let stock = Solid::Boolean { mode: BoolMode::Union, a: base.into(), tools: vec![boss] };
        let part = Solid::Chamfer { solid: stock.into(), size: s, edges: vec![[0., 0., 12.]] };
        cases.push((format!("flared_boss_y2_s{s}"), part, f64::NAN, f64::NAN));
    }

    for (name, solid, hv, ha) in cases {
        match MeshEngine::new().build_within(&solid, FINAL) {
            Ok(m) => {
                let bv = m.shown_volume(0.);
                let (_, wv) = fmt_written(bv);
                let diff = if hv.is_finite() { format!("{:+.6}", bv.value - hv) } else { "-".into() };
                let iv = if hv.is_finite() { format!("{}", inside_doubt(bv, hv)) } else { "-".into() };
                let hv_s = if hv.is_finite() { format!("{hv:.6}") } else { "-".into() };
                let ha_s = if ha.is_finite() { format!("{ha:.6}") } else { "-".into() };
                writeln!(
                    f,
                    "{name}\t{}\t{}\t{:.6}\t{:.6e}\t{wv}\t{hv_s}\t{diff}\t{iv}\t{:.6}\t{ha_s}\t{}",
                    route_name(&m), m.exact, bv.value, bv.error, m.area,
                    clean_sentence(m.approximation_reason().unwrap_or("-"))
                ).unwrap();
            }
            Err(e) => {
                let hv_s = if hv.is_finite() { format!("{hv:.6}") } else { "-".into() };
                let ha_s = if ha.is_finite() { format!("{ha:.6}") } else { "-".into() };
                writeln!(f, "{name}\trefused\tfalse\t-\t-\t-\t{hv_s}\t-\t-\t-\t{ha_s}\t{}", clean_sentence(&e.message)).unwrap();
            }
        }
    }
    println!("item6 wrote {}", path.display());
}

// ---------- ITEM 8: One step to the side ----------
#[test]
fn item8_side_steps() {
    let t = tag();
    let path = out_dir().join(format!("item8-side-{t}.tsv"));
    let mut f = File::create(&path).unwrap();
    writeln!(f, "case\troute\texact\traw_v\terr_v\twritten_v\thand_v\tinside_v\traw_a\thand_a\tinside_a\tsentence").unwrap();

    let extrude_poly = |pts: &[[f64; 2]], h: f64| Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path {
                start: pts[0],
                segments: pts[1..].iter().map(|&to| Segment::Line { to }).chain(std::iter::once(Segment::Line { to: pts[0] })).collect(),
            }],
        },
        plane: Plane::Xy,
        height: h,
        both: false,
    };
    let hole = |base: Solid, x: f64, y: f64, h: f64, r: f64| Solid::Hole {
        solid: base.into(),
        shape: Default::default(),
        diameter: 2. * r,
        depth: None,
        at: FacePick { point: [x, y, h], normal: [0., 0., 1.] },
    };

    let mut cases: Vec<(String, Solid, f64, f64)> = vec![];

    // 1. Edge whose ends lie on a cylinder: cylinder R=20 cut flat at x=0 (C4, F4) and box unioned with cylinders at both ends
    for round in [false, true] {
        let c = GridCase::cylinder(round, 0, 4.);
        let (hv, ha) = hand_cylinder(round, 0., 4.);
        cases.push((format!("ends_on_cyl_cutflat_{}", if round {"F4"} else {"C4"}), c.build_solid(), hv, ha));
    }
    // Box [-10,10]x[0,20]x10 with two R=5 cylinders centred at (-10, 5) and (10, 5) cut out (notches) so front edge [-5, 5] ends on cylindrical walls!
    for round in [false, true] {
        let base = extrude_poly(&[[-10., 0.], [10., 0.], [10., 20.], [-10., 20.]], 10.);
        let c1 = Solid::Placed { solid: Solid::Cylinder { radius: 5., top_radius: 5., height: 14. }.into(), position: [-10., 0., 5.], rotation: [90., 0., 0.] };
        let c2 = Solid::Placed { solid: Solid::Cylinder { radius: 5., top_radius: 5., height: 14. }.into(), position: [10., 0., 5.], rotation: [90., 0., 0.] };
        let stock = Solid::Boolean { mode: BoolMode::Difference, a: base.into(), tools: vec![c1, c2] };
        let part = if round {
            Solid::Fillet { solid: stock.into(), radius: 2., edges: vec![[0., 0., 10.]] }
        } else {
            Solid::Chamfer { solid: stock.into(), size: 2., edges: vec![[0., 0., 10.]] }
        };
        // Exact hand: stock = 20*20*10 - 2*(0.25*pi*25)*10 = 4000 - 125*pi.
        // At y in [0, 2], x runs from -(10 - sqrt(25 - y^2)) to +(10 - sqrt(25 - y^2)), width W(y) = 20 - 2*sqrt(25 - y^2).
        let v_stock = 4000. - 125. * PI;
        let rem = if !round {
            simpson(0., 2., 256, |y| (20. - 2. * (25. - y * y).sqrt()) * (2. - y))
        } else {
            simpson(0., FRAC_PI_2, 256, |phi| {
                let y = 2. * (1. - phi.cos());
                (20. - 2. * (25. - y * y).sqrt()) * 2. * (1. - phi.sin()) * 2. * phi.sin()
            })
        };
        cases.push((format!("ends_on_cyl_notch_{}", if round {"F2"} else {"C2"}), part, v_stock - rem, f64::NAN));
    }

    // 2. Edge whose ends lie on a Hole's rim: plate 30x20x10 with two holes R=3 at (-6, 0) and (6, 0) (via Cut cylinder) or hole tangent to edge?
    // Hole at (0, 3) R=3 doesn't split edge, Hole at (-5, 0) via Sketch/Hole at (-5, 0.5) R=2.5!
    // Wait: Solid::Hole at (-5, 0.5, 10) R=2.5 cuts through y=0 from x=-5-sqrt(6) to x=-5+sqrt(6), leaving front edge [-5+sqrt(6), 15] ending on the Hole's rim!
    for round in [false, true] {
        let base = extrude_poly(&[[-15., 0.], [15., 0.], [15., 20.], [-15., 20.]], 10.);
        let s1 = hole(base, -5., 0.5, 10., 2.5);
        let stock = hole(s1, 5., 0.5, 10., 2.5);
        let part = if round {
            Solid::Fillet { solid: stock.into(), radius: 1.5, edges: vec![[0., 0., 10.]] }
        } else {
            Solid::Chamfer { solid: stock.into(), size: 1.5, edges: vec![[0., 0., 10.]] }
        };
        // Exact hand: front edge between the two holes at y in [0, 1.5]:
        // Hole centers at (-5, 0.5) and (5, 0.5), r=2.5. For y in [0, 1.5], inner x limit is 5 - sqrt(6.25 - (y-0.5)^2), so width W(y) = 10 - 2*sqrt(6.25 - (y-0.5)^2).
        // Area of one hole inside y >= 0: circle r=2.5 cut at y = -0.5 below center -> cap height 2.0 (missing segment height 2.5-0.5=2? No, y<0 is distance >0.5 below center, segment height 2.0!).
        let phi_h = (0.5_f64 / 2.5).acos();
        let seg_out = 6.25 * (phi_h - phi_h.sin() * phi_h.cos());
        let hole_in_area = PI * 6.25 - seg_out;
        let v_stock = 30. * 20. * 10. - 2. * hole_in_area * 10.;
        let rem = if !round {
            simpson(0., 1.5, 256, |y| (10. - 2. * (6.25 - (y - 0.5).powi(2)).sqrt()) * (1.5 - y))
        } else {
            simpson(0., FRAC_PI_2, 256, |phi| {
                let y = 1.5 * (1. - phi.cos());
                (10. - 2. * (6.25 - (y - 0.5).powi(2)).sqrt()) * 1.5 * (1. - phi.sin()) * 1.5 * phi.sin()
            })
        };
        cases.push((format!("ends_on_hole_rim_{}", if round {"F1.5"} else {"C1.5"}), part, v_stock - rem, f64::NAN));
    }

    // 3. Edge whose ends lie on a Fillet's face:
    // (a) 20x20x10 box with R=3 Fillet on vertical edge (10, 0, 5) and (-10, 0, 5), then Chamfer/Fillet Size 2 on front top edge [0, 0, 10]
    for round in [false, true] {
        let base = extrude_poly(&[[-10., 0.], [10., 0.], [10., 20.], [-10., 20.]], 10.);
        let filleted = Solid::Fillet { solid: base.into(), radius: 3., edges: vec![[-10., 0., 5.], [10., 0., 5.]] };
        let part = if round {
            Solid::Fillet { solid: filleted.into(), radius: 2., edges: vec![[0., 0., 10.]] }
        } else {
            Solid::Chamfer { solid: filleted.into(), size: 2., edges: vec![[0., 0., 10.]] }
        };
        // Note: on a box with two vertical R=3 fillets, the front top edge is tangent to both top arcs of the fillets!
        // So the tangent chain runs around the front edge AND both R=3 arcs AND both side edges!
        // Let's also test on the flared plate with a Fillet on the right vertical corner (1, 0, 6)!
        cases.push((format!("ends_on_fillet_box_run_{}", if round {"F2"} else {"C2"}), part, f64::NAN, f64::NAN));
    }
    // (b) Box 20x20x10 with R=2 Fillet on bottom front edge [0,0,0], then vertical edge [10,0,5] Chamfer/Fillet Size 1 (ends on Fillet face)
    for round in [false, true] {
        let base = extrude_poly(&[[-10., 0.], [10., 0.], [10., 20.], [-10., 20.]], 10.);
        let filleted = Solid::Fillet { solid: base.into(), radius: 2., edges: vec![[0., 0., 0.]] };
        let part = if round {
            Solid::Fillet { solid: filleted.into(), radius: 1., edges: vec![[10., 0., 5.]] }
        } else {
            Solid::Chamfer { solid: filleted.into(), size: 1., edges: vec![[10., 0., 5.]] }
        };
        cases.push((format!("ends_on_fillet_vert_{}", if round {"F1"} else {"C1"}), part, f64::NAN, f64::NAN));
    }

    // 4. Chain of three edges: 3 contiguous top edges on the flared plate (left flare, front, right flare), Chamfer 2 & Fillet 2
    for round in [false, true] {
        let base = extrude_poly(&[[-1., 0.], [1., 0.], [11., 10.], [11., 30.], [-11., 30.], [-11., 10.]], 12.);
        let stock = hole(base, 0., 20., 12., 2.);
        let edges = vec![[-6., 5., 12.], [0., 0., 12.], [6., 5., 12.]];
        let part = if round {
            Solid::Fillet { solid: stock.into(), radius: 2., edges }
        } else {
            Solid::Chamfer { solid: stock.into(), size: 2., edges }
        };
        // Exact hand for 3-edge chain on flared plate (2mm setback on top & vertical walls):
        // At height z in [10, 12] (distance w = 12 - z in [0, 2] below top), the 3 edges inset inward by d(w) = 2 - w (for Chamfer) or 2 - sqrt(4-(2-w)^2) (for Fillet).
        // Let's compute exact 2D area removed at inset d from those 3 edges:
        // Front edge y=0 moves to y=d. Flared edges x - y = 1 move to x - y = 1 - d*sqrt(2).
        // They meet at y=d, x = 1 + d*(1 - sqrt(2)). At y=10 (where flare meets straight x=11), inset line reaches x=11 at y = 10 + d*sqrt(2)!
        //Wait: the straight wall x=11 is NOT chamfered, so the chamfer runs along the flared edge up to x=11 (where y = 10 + d*sqrt(2))!
        let removed_area_at_inset = |d: f64| -> f64 {
            // Trapezoid of original boundary vs inset boundary:
            // Original right half from y=0 to y=10+d*sqrt(2):
            //   from y=0..10: x = 1 + y; from y=10..10+d*sqrt(2): x = 11.
            // Inset right half from y=d to y=10+d*sqrt(2):
            //   x_in(y) = 1 + y - d*sqrt(2).
            // Area of right half removed = int_0^d (1+y) dy + int_d^10 (d*sqrt(2)) dy + int_10^{10+d*sqrt(2)} (11 - (1+y-d*sqrt(2))) dy
            let a1 = d + 0.5 * d * d;
            let a2 = (10. - d) * d * SQRT_2;
            let a3 = 0.5 * (d * SQRT_2).powi(2); // = d^2
            2. * (a1 + a2 + a3)
        };
        let v_stock = 6720. - 48. * PI;
        let rem = if !round {
            simpson(0., 2., 128, |w| removed_area_at_inset(2. - w))
        } else {
            simpson(0., FRAC_PI_2, 128, |phi| {
                let d = 2. * (1. - phi.cos());
                let dw = 2. * phi.sin(); // w = 2*(1-sin phi), |dw/dphi| = 2 cos phi! Wait: integrate over phi from 0 to pi/2: d = 2*(1-cos phi) -> w goes from 2 to 0? No, d(w) = 2 - sqrt(4-w^2): let w = 2 sin(theta), dw = 2 cos(theta) dtheta, d = 2(1-cos theta)!
                let _ = dw;
                removed_area_at_inset(d) * 2. * phi.cos()
            })
        };
        cases.push((format!("chain_3_edges_{}", if round {"F2"} else {"C2"}), part, v_stock - rem, f64::NAN));
    }

    // 5. Mirror and Pattern of the plate (both AFTER the Chamfer and BEFORE the Chamfer, keep=true/false)
    {
        let c = GridCase { stock: "hole", ..GridCase::plate(false) };
        let (hv1, ha1) = hand_plate(false, "hole", 2., 45, 45, 12., 4.);
        let plate_ch = c.build_solid();
        cases.push(("mirror_after_keep_false".into(), Solid::Mirror { solid: plate_ch.clone().into(), plane: Plane3::Yz, offset: 25., keep: false }, hv1, ha1));
        cases.push(("mirror_after_keep_true".into(), Solid::Mirror { solid: plate_ch.clone().into(), plane: Plane3::Yz, offset: 25., keep: true }, 2. * hv1, 2. * ha1));
        cases.push(("pattern_after_3".into(), Solid::Pattern { solid: plate_ch.clone().into(), step: PatternStep::Linear([30., 0., 0.]), count: 3 }, 3. * hv1, 3. * ha1));

        // Mirror BEFORE Chamfer (offset 25, keep=true -> two bodies, chamfer one front edge [0,0,12])
        let base = extrude_poly(&[[-1., 0.], [1., 0.], [11., 10.], [11., 30.], [-11., 30.], [-11., 10.]], 12.);
        let hstock = hole(base, 0., 20., 12., 2.);
        let mir = Solid::Mirror { solid: hstock.clone().into(), plane: Plane3::Yz, offset: 25., keep: true };
        let pat = Solid::Pattern { solid: hstock.into(), step: PatternStep::Linear([30., 0., 0.]), count: 3 };
        let v_hstock = 6720. - 48. * PI;
        let a_hstock = 1888. + 240. * SQRT_2 + 40. * PI;
        cases.push(("mirror_before_chamfer1".into(), Solid::Chamfer { solid: mir.into(), size: 4., edges: vec![[0., 0., 12.]] }, v_hstock + hv1, a_hstock + ha1));
        cases.push(("pattern_before_chamfer1".into(), Solid::Chamfer { solid: pat.into(), size: 4., edges: vec![[0., 0., 12.]] }, 2. * v_hstock + hv1, 2. * a_hstock + ha1));
    }

    // 6. Plate 1 km (1e6 mm) and 100 km (1e8 mm) from origin (Placed AND sketch-drawn)
    let (hv_p, ha_p) = hand_plate(false, "hole", 2., 45, 45, 12., 4.);
    let (hv_m, ha_m) = hand_plate(false, "mini", 0.5, 45, 45, 3., 2.);
    for &(label, dist) in &[("1km", 1_000_000.0_f64), ("100km", 100_000_000.0_f64)] {
        // Placed AFTER Chamfer
        let c = GridCase { stock: "hole", ..GridCase::plate(false) };
        cases.push((format!("plate_placed_after_{label}"), Solid::Placed { solid: c.build_solid().into(), position: [dist, 0., 0.], rotation: [0.; 3] }, hv_p, ha_p));
        // Placed BEFORE Chamfer (hole plate)
        let base = extrude_poly(&[[-1., 0.], [1., 0.], [11., 10.], [11., 30.], [-11., 30.], [-11., 10.]], 12.);
        let hstock = hole(base, 0., 20., 12., 2.);
        let moved = Solid::Placed { solid: hstock.into(), position: [dist, 0., 0.], rotation: [0.; 3] };
        cases.push((format!("plate_placed_before_{label}"), Solid::Chamfer { solid: moved.into(), size: 4., edges: vec![[dist, 0., 12.]] }, hv_p, ha_p));
        // Sketch drawn at dist (hole plate)
        let sk_base = extrude_poly(&[[dist - 1., 0.], [dist + 1., 0.], [dist + 11., 10.], [dist + 11., 30.], [dist - 11., 30.], [dist - 11., 10.]], 12.);
        let sk_hstock = hole(sk_base, dist, 20., 12., 2.);
        cases.push((format!("plate_sketch_{label}"), Solid::Chamfer { solid: sk_hstock.into(), size: 4., edges: vec![[dist, 0., 12.]] }, hv_p, ha_p));
        // Trapezoid (triangle route!) placed BEFORE Chamfer at dist
        let m_base = extrude_poly(&[[-0.25, 0.], [0.25, 0.], [10.25, 10.], [-10.25, 10.]], 3.);
        let m_moved = Solid::Placed { solid: m_base.into(), position: [dist, 0., 0.], rotation: [0.; 3] };
        cases.push((format!("mini_placed_before_{label}"), Solid::Chamfer { solid: m_moved.into(), size: 2., edges: vec![[dist, 0., 3.]] }, hv_m, ha_m));
    }

    // 7. Size of 0.01 and of the whole face
    for round in [false, true] {
        let op = if round { "F" } else { "C" };
        // Size 0.01 on hole plate
        let c1 = GridCase { stock: "hole", size: 0.01, ..GridCase::plate(round) };
        let (hv1, ha1) = hand_plate(round, "hole", 2., 45, 45, 12., 0.01);
        cases.push((format!("plate_s0.01_{op}"), c1.build_solid(), hv1, ha1));
        // Size 0.01 on mini trapezoid
        let c2 = GridCase { size: 0.01, ..GridCase::mini(round) };
        let (hv2, ha2) = hand_plate(round, "mini", 0.5, 45, 45, 3., 0.01);
        cases.push((format!("mini_s0.01_{op}"), c2.build_solid(), hv2, ha2));
        // Whole face: plate height 12, size 12 (with hole at y=20, note chamfer reaches y=12, flare ends at y=10!)
        let c3 = GridCase { stock: "hole", height: 12., size: 12., ..GridCase::plate(round) };
        let (hv3, ha3) = hand_plate(round, "hole", 2., 45, 45, 12., 12.);
        cases.push((format!("plate_wholeface_h12_s12_{op}"), c3.build_solid(), hv3, ha3));
        // Whole face: mini height 3, size 3
        let c4 = GridCase { height: 3., size: 3., ..GridCase::mini(round) };
        let (hv4, ha4) = hand_plate(round, "mini", 0.5, 45, 45, 3., 3.);
        cases.push((format!("mini_wholeface_h3_s3_{op}"), c4.build_solid(), hv4, ha4));
        // Whole face: plain 10x10x10 box size 10
        let bx = Solid::Box { size: [10., 10., 10.] };
        let part = if round {
            Solid::Fillet { solid: bx.into(), radius: 10., edges: vec![[0., -5., 5.]] }
        } else {
            Solid::Chamfer { solid: bx.into(), size: 10., edges: vec![[0., -5., 5.]] }
        };
        let hv5 = if round { 1000. - (1. - FRAC_PI_4) * 1000. } else { 500. };
        cases.push((format!("box10_wholeface_s10_{op}"), part, hv5, f64::NAN));
    }

    for (name, solid, hv, ha) in cases {
        match MeshEngine::new().build_within(&solid, FINAL) {
            Ok(m) => {
                let bv = m.shown_volume(0.);
                let ba = m.shown_area(0.);
                let (_, wv) = fmt_written(bv);
                let iv = if hv.is_finite() { format!("{}", inside_doubt(bv, hv)) } else { "-".into() };
                let ia = if ha.is_finite() { format!("{}", inside_doubt(ba, ha)) } else { "-".into() };
                let hv_s = if hv.is_finite() { format!("{hv:.6}") } else { "-".into() };
                let ha_s = if ha.is_finite() { format!("{ha:.6}") } else { "-".into() };
                writeln!(
                    f,
                    "{name}\t{}\t{}\t{:.6}\t{:.6e}\t{wv}\t{hv_s}\t{iv}\t{:.6}\t{ha_s}\t{ia}\t{}",
                    route_name(&m), m.exact, bv.value, bv.error, ba.value,
                    clean_sentence(m.approximation_reason().unwrap_or("-"))
                ).unwrap();
            }
            Err(e) => {
                let hv_s = if hv.is_finite() { format!("{hv:.6}") } else { "-".into() };
                let ha_s = if ha.is_finite() { format!("{ha:.6}") } else { "-".into() };
                writeln!(f, "{name}\trefused\tfalse\t-\t-\t-\t{hv_s}\t-\t-\t{ha_s}\t-\t{}", clean_sentence(&e.message)).unwrap();
            }
        }
    }
    println!("item8 wrote {}", path.display());
}

// ---------- ITEM 9: Every tracked .solid part's roots ----------
#[test]
fn item9_tracked_roots() {
    let t = tag();
    let root = repo_root();
    let list = Command::new("git").arg("-C").arg(&root).args(["ls-files", "-z", "--", "*.solid"]).output().unwrap();
    assert!(list.status.success());
    let text = String::from_utf8(list.stdout).unwrap();
    let mut jobs: Vec<(String, ItemId, Solid, f64)> = vec![];
    let mut open_errs: Vec<String> = vec![];
    for rel in text.split_terminator('\0') {
        match Document::open(&root.join(rel)) {
            Ok(doc) => {
                for item in doc.roots().into_iter().filter(|i| i.is_body()) {
                    let solid = doc.tagged_solid_of(item.id).unwrap_or_else(|| {
                        Solid::Invalid(format!("{} has no solid", item.name))
                    });
                    jobs.push((format!("{rel}#{}", item.id), item.id, solid, doc.sketch_miss(item.id)));
                }
            }
            Err(e) => open_errs.push(format!("{rel}#-\topen_error\tfalse\t-\t-\t-\t-\t-\t-\t-\t-\t{}", clean_sentence(&e))),
        }
    }
    let n = jobs.len();
    let next = AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<String>>> = (0..n).map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n { break; }
                    let (id_str, _, solid, miss) = &jobs[i];
                    let line = match MeshEngine::new().build_within(solid, FINAL) {
                        Ok(m) => {
                            let bv = m.shown_volume(*miss);
                            let ba = m.shown_area(*miss);
                            let (sv, wv) = fmt_written(bv);
                            let (sa, wa) = fmt_written(ba);
                            format!(
                                "{id_str}\t{}\t{}\t{:.9}\t{:.9e}\t{sv}\t{wv}\t{:.9}\t{:.9e}\t{sa}\t{wa}\t{}",
                                route_name(&m), m.exact, bv.value, bv.error, ba.value, ba.error,
                                clean_sentence(m.approximation_reason().unwrap_or("-"))
                            )
                        }
                        Err(e) => format!("{id_str}\trefused\tfalse\t-\t-\t-\t-\t-\t-\t-\t-\t{}", clean_sentence(&e.message)),
                    };
                    *results[i].lock().unwrap() = Some(line);
                }
            });
        }
    });

    let path = out_dir().join(format!("item9-roots-{t}.tsv"));
    let mut f = File::create(&path).unwrap();
    writeln!(f, "id\troute\texact\traw_v\terr_v\tstep_v\twritten_v\traw_a\terr_a\tstep_a\twritten_a\tsentence").unwrap();
    for line in open_errs { writeln!(f, "{line}").unwrap(); }
    for r in results { writeln!(f, "{}", r.into_inner().unwrap().unwrap()).unwrap(); }
    println!("item9 wrote {} ({n} roots)", path.display());
}

// ---------- ITEM 12: Cost (CPU per Chamfer and Fillet step, 20 parts, 5 builds each, 1 thread) ----------
extern "C" {
    fn getrusage(who: i32, usage: *mut i64) -> i32;
}
fn process_cpu_secs() -> f64 {
    let mut buf = [0_i64; 32];
    let rc = unsafe { getrusage(0 /* RUSAGE_SELF */, buf.as_mut_ptr()) };
    assert_eq!(rc, 0);
    let u_sec = buf[0] as f64;
    let u_usec = (buf[1] as i32) as f64;
    let s_sec = buf[2] as f64;
    let s_usec = (buf[3] as i32) as f64;
    u_sec + u_usec * 1e-6 + s_sec + s_usec * 1e-6
}

fn split_finish_stock(part: &Solid) -> Option<&Solid> {
    match part {
        Solid::Chamfer { solid, .. } | Solid::Fillet { solid, .. } => Some(solid.as_ref()),
        _ => None,
    }
}

#[test]
fn item12_cost() {
    let t = tag();
    let path = out_dir().join(format!("item12-cost-{t}.tsv"));
    let mut f = File::create(&path).unwrap();
    writeln!(f, "id\troute\texact\tcpu_s_1\tcpu_s_2\tcpu_s_3\tcpu_s_4\tcpu_s_5\tmedian_cpu_s\tmean_cpu_s\twall_mean_s").unwrap();

    // 20 parts of the grid: 10 Chamfers, 10 Fillets across exact, link2, link4, hole, flared, mini, cylinder, support, cut, draft
    let cases = vec![
        GridCase { stock: "hole", ..GridCase::plate(false) },
        GridCase { stock: "none", ..GridCase::plate(false) },
        GridCase::mini(false),
        GridCase { stock: "cut", ..GridCase::plate(false) },
        GridCase { stock: "pattern", ..GridCase::plate(false) },
        GridCase { stock: "support", right: 0, ..GridCase::plate(false) },
        GridCase { stock: "draft", ..GridCase::plate(false) },
        GridCase { stock: "shell", ..GridCase::plate(false) },
        GridCase { stock: "none", length: 2., right: 60, left: 60, size: 4., ..GridCase::plate(false) },
        GridCase::cylinder(false, -10, 4.),
        GridCase { stock: "hole", ..GridCase::plate(true) },
        GridCase { stock: "none", ..GridCase::plate(true) },
        GridCase::mini(true),
        GridCase { stock: "cut", ..GridCase::plate(true) },
        GridCase { stock: "pattern", ..GridCase::plate(true) },
        GridCase { stock: "support", right: 0, ..GridCase::plate(true) },
        GridCase { stock: "draft", ..GridCase::plate(true) },
        GridCase { stock: "shell", ..GridCase::plate(true) },
        GridCase { stock: "none", length: 2., right: 60, left: 60, size: 4., ..GridCase::plate(true) },
        GridCase::cylinder(true, 5, 4.),
    ];
    assert_eq!(cases.len(), 20);

    for c in cases {
        let part = c.build_solid();
        let stock = split_finish_stock(&part).unwrap();
        let mut cpus = Vec::with_capacity(5);
        let mut walls = Vec::with_capacity(5);
        let mut last_route = String::new();
        let mut last_exact = false;
        for _ in 0..5 {
            let mut engine = MeshEngine::new();
            // Pre-build stock so we time the finish step (kernel + mesh cache warmed with stock).
            let _ = engine.build_within(stock, FINAL);
            let t0 = Instant::now();
            let c0 = process_cpu_secs();
            let res = engine.build_within(&part, FINAL);
            let c1 = process_cpu_secs();
            let dt = t0.elapsed().as_secs_f64();
            cpus.push(c1 - c0);
            walls.push(dt);
            match res {
                Ok(m) => { last_route = route_name(&m); last_exact = m.exact; }
                Err(_) => { last_route = "refused".into(); last_exact = false; }
            }
        }
        let mut sorted = cpus.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let med = sorted[2];
        let mean = cpus.iter().sum::<f64>() / 5.;
        let wmean = walls.iter().sum::<f64>() / 5.;
        writeln!(
            f,
            "{}\t{last_route}\t{last_exact}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{med:.6}\t{mean:.6}\t{wmean:.6}",
            c.id(), cpus[0], cpus[1], cpus[2], cpus[3], cpus[4]
        ).unwrap();
    }
    println!("item12 wrote {}", path.display());
}
