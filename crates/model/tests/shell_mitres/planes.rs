//! Integrate horizontal sections of each closed skin from the specified
//! dimensions. The aperture removes the same area from both skins.
use super::cases::{Case, Step, StepKind::*, Stock::*};
use std::f64::consts::SQRT_2;

const LOSS: f64 = 2. - SQRT_2;

fn skin(case: &Case, u: f64) -> (f64, f64, f64) {
    if case.stock == Pyramid {
        let p = 60. - 2. * u;
        let h = 10. - u;
        let b = 40. - 2. * u * (SQRT_2 - 1.);
        return (
            p * p * h + b * b * b / 6.,
            2. * p * p + 4. * p * h + b * b * (SQRT_2 - 1.),
            p * p,
        );
    }
    let [kx, ky] = case.stock.slopes();
    let [sx, sy] = [kx, ky].map(|k| k.hypot(1.));
    let [w, d] = case.stock.base();
    let (x, y, h) = (w - 2. * sx * u, d - 2. * sy * u, 40. - u);
    let (xt, yt) = (x - 2. * kx * h, y - 2. * ky * h);
    let c = if case.stock == Bevel {
        (1. - LOSS * u).max(0.)
    } else {
        0.
    };
    let mut mouth = x * y - c * c / 2.;
    let mut volume = h * (mouth - (x * ky + y * kx) * h + 4. * kx * ky * h * h / 3.);
    let mut area = mouth + xt * yt - c * c / 2. + h * ((y + yt) * sx + (x + xt) * sy - LOSS * c);

    for (i, &Step(kind, _, [mut w, mut l], mut height)) in case.steps.iter().enumerate() {
        // Touching bosses form one prism. Two pocket exclusions become
        // one when the four millimetre neck closes.
        if case.layout == "touch" {
            if i == 1 {
                continue;
            }
            w = 24.;
        }
        if kind == Pocket && matches!(case.layout, "neck" | "f5") && u >= 2. {
            if i > 0 && case.steps[i - 1].0 == Pocket {
                continue;
            }
            l = 28.;
        }
        let sign = if kind == Pocket { -1. } else { 1. };
        w -= sign * 2. * u;
        l -= sign * 2. * u;
        if w <= 0. || l <= 0. {
            continue;
        }
        if case.open && i == 0 {
            height += u;
            mouth += w * l;
        }
        volume += sign * w * l * height;
        area += 2. * (w + l) * height;
        if kind == TopBevel {
            let c = (1. - LOSS * u).max(0.);
            volume -= c * c * l / 2.;
            area -= LOSS * c * l + c * c;
        }
        if matches!(case.layout, "flush" | "f8_flush") {
            // A wedge between the inset shoulder and the line where
            // the leaning wall meets the vertical step side.
            let base = u * (1. + kx - sx);
            let rise = base / kx;
            volume += base * rise * l / 2.;
            area += base * rise + (sx - 1.) * rise * l - base * l;
        }
    }
    (volume, area, mouth)
}

pub fn figures(case: &Case) -> [f64; 2] {
    let (v, a, _) = skin(case, 0.);
    let (iv, ia, mouth) = skin(case, case.wall);
    [v - iv, a + ia - 2. * mouth]
}
