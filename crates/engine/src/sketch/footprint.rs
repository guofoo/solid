//! Extrema of a measurement on the intersection of the drawn tool and a convex cell.
//! Contacts split the boundaries into intervals of constant membership. In particular a
//! circular hole in the tool stays empty, and contact at just an edge or a point has no area.
use super::{Boundary, P2, Profile, boundary};
use crate::P3;

pub(crate) struct Footprint {
    edges: Vec<Boundary>,
    notch: Option<([P2; 2], P2, f64)>,
}

impl Footprint {
    pub(crate) fn new(profile: &Profile) -> Self {
        Self {
            edges: profile.outlines.iter().flat_map(boundary).collect(),
            // The supported open notch is a plate minus the crossing disk.
            notch: profile
                .edge_hole()
                .and_then(|(plate, circle)| match circle {
                    super::Outline::Circle { center, radius } => {
                        Some((plate.bounds(), *center, *radius))
                    }
                    _ => None,
                }),
        }
    }

    fn contains(&self, p: P2) -> bool {
        self.notch
            .is_none_or(|([lo, hi], _, _)| (0..2).all(|i| p[i] >= lo[i] && p[i] <= hi[i]))
            && self
                .edges
                .iter()
                .fold(false, |inside, e| inside ^ e.crosses_ray(p))
    }

    pub(crate) fn range(
        &self,
        polygon: &[P3],
        gradient: P2,
        value: impl Fn(P2) -> f64,
    ) -> Option<[f64; 2]> {
        let angle = gradient[1].atan2(gradient[0]);
        self.range_with(
            polygon,
            value,
            |_, _| None,
            |_, _, add| {
                add(angle);
                add(angle + super::PI);
            },
        )
    }

    // The caller supplies stationary points on straight and circular boundaries.
    // Their parameters split the same intervals as the footprint intersections.
    pub(crate) fn range_with(
        &self,
        polygon: &[P3],
        value: impl Fn(P2) -> f64,
        line_peak: impl Fn(P2, P2) -> Option<f64>,
        arc_peaks: impl Fn(P2, f64, &mut dyn FnMut(f64)),
    ) -> Option<[f64; 2]> {
        let critical_points = |edge: &Boundary, cuts: &mut Vec<f64>| {
            let mut take = |t: f64| {
                if t > 0. && t < 1. {
                    cuts.push(t);
                }
            };
            match edge {
                Boundary::Line(a, b) => {
                    if let Some(t) = line_peak(*a, *b) {
                        take(t);
                    }
                }
                Boundary::Round(arc) => arc_peaks(arc.center, arc.radius, &mut |angle| {
                    take(
                        ((angle - arc.start) * arc.sweep.signum()).rem_euclid(super::TAU)
                            / arc.sweep.abs(),
                    );
                }),
            }
        };
        let area = crate::footprint::signed_area(polygon);
        if area == 0. {
            return None;
        }
        let center =
            [0, 1].map(|i| polygon.iter().map(|p| p[i]).sum::<f64>() / polygon.len() as f64);

        let mut range = [f64::INFINITY, f64::NEG_INFINITY];
        let mut take = |p| {
            let v = value(p);
            range = [range[0].min(v), range[1].max(v)];
        };
        let mut curve_cuts = vec![vec![0., 1.]; self.edges.len()];
        if self.notch.is_some() {
            for (i, edge) in self.edges.iter().enumerate() {
                for (j, other) in self.edges[..i].iter().enumerate() {
                    edge.contacts(other, |_, s, t, _| {
                        curve_cuts[i].push(s);
                        curve_cuts[j].push(t);
                    });
                }
            }
        }
        let sides = polygon
            .iter()
            .zip(polygon.iter().cycle().skip(1))
            .map(|(a, b)| ([a[0], a[1]], [b[0], b[1]]))
            .filter(|(a, b)| a != b)
            .collect::<Vec<_>>();
        for &(a, b) in &sides {
            let side = Boundary::Line(a, b);
            let mut cuts = vec![0., 1.];
            critical_points(&side, &mut cuts);
            let mut shared = false;
            for (edge, other) in self.edges.iter().zip(&mut curve_cuts) {
                shared |= side.contacts(edge, |_, t, u, _| {
                    cuts.push(t);
                    other.push(u);
                });
            }
            intervals(cuts, |s, t| {
                let p = side.at(0.5 * (s + t));
                // On a shared boundary test the cell's interior side. Its membership
                // stays constant up to the first contact towards the cell's centre.
                let inside = if shared {
                    let probe = Boundary::Line(p, center);
                    let mut until: f64 = 1.;
                    for edge in &self.edges {
                        probe.contacts(edge, |_, u, _, _| {
                            if u > 16. * f64::EPSILON {
                                until = until.min(u);
                            }
                        });
                    }
                    self.contains(probe.at(until * 0.5))
                } else {
                    self.contains(p)
                };
                if inside {
                    take(side.at(s));
                    take(side.at(t));
                }
            });
        }
        for (edge, mut cuts) in self.edges.iter().zip(curve_cuts) {
            critical_points(edge, &mut cuts);
            intervals(cuts, |s, t| {
                let p = edge.at(0.5 * (s + t));
                if let Some(([lo, hi], center, radius)) = self.notch {
                    let removed = match edge {
                        Boundary::Line(..) => (p[0] - center[0]).hypot(p[1] - center[1]) < radius,
                        Boundary::Round(_) => (0..2).any(|i| p[i] < lo[i] || p[i] > hi[i]),
                    };
                    if removed {
                        return;
                    }
                }
                if sides.iter().all(|&(a, b)| {
                    area.signum() * ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]))
                        > 0.
                }) {
                    take(edge.at(s));
                    take(edge.at(t));
                }
            });
        }
        (range[0] <= range[1]).then_some(range)
    }
}

fn intervals(mut cuts: Vec<f64>, mut visit: impl FnMut(f64, f64)) {
    cuts.sort_by(f64::total_cmp);
    for pair in cuts.windows(2) {
        if pair[1] > pair[0] {
            visit(pair[0], pair[1]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Outline;

    fn cell([x, y]: P2, [u, v]: P2) -> Vec<P3> {
        vec![[x, y, 0.], [u, y, 0.], [u, v, 0.], [x, v, 0.]]
    }

    #[test]
    fn a_cell_in_a_hole_or_only_tangent_to_the_tool_has_no_swept_area() {
        let tool = Footprint::new(&Profile {
            outlines: vec![
                Outline::Circle {
                    center: [0.; 2],
                    radius: 5.,
                },
                Outline::Circle {
                    center: [0.; 2],
                    radius: 2.,
                },
            ],
        });
        let range = |c: &[P3]| tool.range(c, [1., 0.], |p| p[0]);
        assert_eq!(range(&cell([-1., -1.], [1., 1.])), None);
        assert_eq!(range(&cell([5., -1.], [6., 1.])), None);
        let lens = range(&cell([4.999, -0.1], [6., 0.1])).unwrap();
        assert_eq!(lens, [4.999, 5.]);
        let diagonal = tool
            .range(&cell([-6., -6.], [6., 6.]), [1., 1.], |p| p[0] + p[1])
            .unwrap();
        assert!((diagonal[1] - 5. * 2_f64.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn a_shared_boundary_counts_only_on_its_material_side() {
        let tool = Footprint::new(&Profile {
            outlines: vec![
                Outline::Rect {
                    center: [0.; 2],
                    size: [4., 4.],
                },
                Outline::Circle {
                    center: [2., 0.],
                    radius: 1.,
                },
            ],
        });
        let range = |c: &[P3]| tool.range(c, [1., 1.], |p| p[0] + p[1]);
        assert_eq!(range(&cell([2., 1.], [3., 2.])), None);
        assert_eq!(range(&cell([2., -0.2], [2.5, 0.2])), None);
        assert_eq!(range(&cell([1.5, -0.2], [2., 0.2])), None);
        assert_eq!(range(&cell([-2., -2.], [-1., -1.])), Some([-4., -2.]));
    }
}
