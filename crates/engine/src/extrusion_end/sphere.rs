//! Exact height on either hemisphere, restricted to the tool and trimmed cell.
use crate::{sketch::footprint::Area, P2, P3};

#[derive(Clone, Copy)]
pub(super) struct Hemisphere {
    pub center: P3,
    pub radius: f64,
    pub sign: f64,
}

impl Hemisphere {
    fn radius_squared(self, p: P2) -> f64 {
        (p[0] - self.center[0]).powi(2) + (p[1] - self.center[1]).powi(2)
    }

    pub fn height(self, p: P2) -> f64 {
        self.at_radius(self.radius_squared(p))
    }

    fn at_radius(self, squared: f64) -> f64 {
        self.center[2] + self.sign * (self.radius * self.radius - squared).max(0.).sqrt()
    }

    pub fn extent(self, area: &Area<'_>, polygon: &[P3]) -> Option<[f64; 2]> {
        let [x, y, _] = self.center;
        let [mut low, high] = area.range_with(
            polygon,
            |p| self.radius_squared(p),
            |a, b| {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                Some(((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy))
            },
            |center, _, add| {
                let angle = (y - center[1]).atan2(x - center[0]);
                add(angle);
                add(angle + std::f64::consts::PI);
            },
        )?;
        // The only interior stationary point is the pole.
        let winding = crate::footprint::signed_area(polygon).signum();
        if area.contains([x, y])
            && polygon
                .iter()
                .zip(polygon.iter().cycle().skip(1))
                .all(|(a, b)| winding * ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) >= 0.)
        {
            low = 0.;
        }
        let (a, b) = (self.at_radius(low), self.at_radius(high));
        Some([a.min(b), a.max(b)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sketch::footprint::Footprint, Outline, Profile};

    #[test]
    fn both_hemispheres_use_the_nearest_and_farthest_points_of_the_drawn_profile() {
        let disk = Footprint::from_trims(Vec::new(), vec![([0., 0.], 10.)]);
        let bounds = [[-10., -10., 0.], [10., -10., 0.], [10., 10., 0.], [-10., 10., 0.]];
        for (outlines, near, far) in [
            (vec![Outline::Rect { center: [4., 0.], size: [2., 4.] }], 9., 29.),
            (vec![Outline::Circle { center: [3., 4.], radius: 2. }], 9., 49.),
            (vec![Outline::Circle { center: [0., 0.], radius: 3. }], 0., 9.),
            (
                vec![
                    Outline::Circle { center: [0., 0.], radius: 3. },
                    Outline::Circle { center: [0., 0.], radius: 1. },
                ],
                1.,
                9.,
            ),
            (vec![Outline::Circle { center: [12., 0.], radius: 3. }], 81., 100.),
        ] {
            let tool = Footprint::new(&Profile { outlines });
            for sign in [-1., 1.] {
                let sphere = Hemisphere { center: [0., 0., 18.], radius: 10., sign };
                let got = sphere.extent(&tool.area(&[(&disk, true)]), &bounds).unwrap();
                let a = 18. + sign * (100_f64 - near).sqrt();
                let b = 18. + sign * (100_f64 - far).sqrt();
                assert!(
                    (got[0] - a.min(b)).abs() < 1e-6 && (got[1] - a.max(b)).abs() < 1e-6,
                    "{got:?} against {a} {b}"
                );
            }
        }
    }
}
