//! Extrema of a measurement on the intersection of the drawn tool and a convex cell.
//! Contacts split the boundaries into intervals of constant membership. In particular a
//! circular hole in the tool stays empty, and contact at just an edge or a point has no area.
use super::{boundary, Boundary, Profile, P2};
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
            notch: profile.edge_hole().and_then(|(plate, circle)| match circle {
                super::Outline::Circle { center, radius } => Some((plate.bounds(), *center, *radius)),
                _ => None,
            }),
        }
    }

    pub(crate) fn from_trims(lines: Vec<[P2; 2]>, circles: Vec<(P2, f64)>) -> Self {
        let edges = lines
            .into_iter()
            .map(|[a, b]| Boundary::Line(a, b))
            .chain(circles.into_iter().map(|(p, r)| Boundary::Round(super::Arc::circle(p, r))))
            .collect();
        Self { edges, notch: None }
    }

    pub(crate) fn area<'a>(&'a self, masks: &'a [(&'a Footprint, bool)]) -> Area<'a> {
        Area { tool: self, masks }
    }

    fn contains(&self, p: P2) -> bool {
        self.notch.is_none_or(|([lo, hi], _, _)| (0..2).all(|i| p[i] >= lo[i] && p[i] <= hi[i]))
            && self.edges.iter().fold(false, |inside, e| inside ^ e.crosses_ray(p))
    }

    pub(crate) fn range(&self, polygon: &[P3], gradient: P2, value: impl Fn(P2) -> f64) -> Option<[f64; 2]> {
        self.area(&[]).range(polygon, gradient, value)
    }
}

pub(crate) struct Area<'a> {
    tool: &'a Footprint,
    masks: &'a [(&'a Footprint, bool)],
}

impl Area<'_> {
    pub(crate) fn contains(&self, p: P2) -> bool {
        self.tool.contains(p) && self.masks.iter().all(|(mask, inside)| mask.contains(p) == *inside)
    }

    pub(crate) fn range(&self, polygon: &[P3], gradient: P2, value: impl Fn(P2) -> f64) -> Option<[f64; 2]> {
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
                    take(((angle - arc.start) * arc.sweep.signum()).rem_euclid(super::TAU) / arc.sweep.abs());
                }),
            }
        };
        let area = crate::footprint::signed_area(polygon);
        if area == 0. {
            return None;
        }
        if !self.masks.is_empty() {
            return self.masked_range(polygon, area.signum(), critical_points, value);
        }
        let center = [0, 1].map(|i| polygon.iter().map(|p| p[i]).sum::<f64>() / polygon.len() as f64);

        let mut range = [f64::INFINITY, f64::NEG_INFINITY];
        let mut take = |p| {
            let v = value(p);
            range = [range[0].min(v), range[1].max(v)];
        };
        let mut curve_cuts = vec![vec![0., 1.]; self.tool.edges.len()];
        if self.tool.notch.is_some() {
            for (i, edge) in self.tool.edges.iter().enumerate() {
                for (j, other) in self.tool.edges[..i].iter().enumerate() {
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
            for (edge, other) in self.tool.edges.iter().zip(&mut curve_cuts) {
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
                    for edge in &self.tool.edges {
                        probe.contacts(edge, |_, u, _, _| {
                            if u > 16. * f64::EPSILON {
                                until = until.min(u);
                            }
                        });
                    }
                    self.tool.contains(probe.at(until * 0.5))
                } else {
                    self.tool.contains(p)
                };
                if inside {
                    take(side.at(s));
                    take(side.at(t));
                }
            });
        }
        for (edge, mut cuts) in self.tool.edges.iter().zip(curve_cuts) {
            critical_points(edge, &mut cuts);
            intervals(cuts, |s, t| {
                let p = edge.at(0.5 * (s + t));
                if let Some(([lo, hi], center, radius)) = self.tool.notch {
                    let removed = match edge {
                        Boundary::Line(..) => (p[0] - center[0]).hypot(p[1] - center[1]) < radius,
                        Boundary::Round(_) => (0..2).any(|i| p[i] < lo[i] || p[i] > hi[i]),
                    };
                    if removed {
                        return;
                    }
                }
                if sides
                    .iter()
                    .all(|&(a, b)| area.signum() * ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) > 0.)
                {
                    take(edge.at(s));
                    take(edge.at(t));
                }
            });
        }
        (range[0] <= range[1]).then_some(range)
    }
    // Split the boundaries of the actual tool, stock faces and cell at every
    // intersection. On each open interval, testing both adjacent regions also
    // handles coincident boundaries (including a drill exactly fitting a bore).
    fn masked_range(
        &self,
        poly: &[P3],
        winding: f64,
        critical: impl Fn(&Boundary, &mut Vec<f64>),
        value: impl Fn(P2) -> f64,
    ) -> Option<[f64; 2]> {
        let sides: Vec<_> = poly
            .iter()
            .zip(poly.iter().cycle().skip(1))
            .filter(|(a, b)| a[0] != b[0] || a[1] != b[1])
            .map(|(a, b)| Boundary::Line([a[0], a[1]], [b[0], b[1]]))
            .collect();
        let span = poly.iter().map(|p| (p[0] - poly[0][0]).abs().max((p[1] - poly[0][1]).abs())).fold(1., f64::max);
        let bounds = [f64::min, f64::max].map(|f| [0, 1].map(|i| poly.iter().map(|p| p[i]).reduce(f).unwrap()));
        let nearby = |edge: &&Boundary| {
            (0..2).all(|i| {
                let (lo, hi) = match edge {
                    Boundary::Line(a, b) => (a[i].min(b[i]), a[i].max(b[i])),
                    Boundary::Round(arc) => (arc.center[i] - arc.radius, arc.center[i] + arc.radius),
                };
                hi >= bounds[0][i] && lo <= bounds[1][i]
            })
        };
        let edges: Vec<_> = self
            .tool
            .edges
            .iter()
            .chain(self.masks.iter().flat_map(|(f, _)| &f.edges))
            .filter(nearby)
            .chain(&sides)
            .collect();
        let mut cuts = vec![vec![0., 1.]; edges.len()];
        for (i, edge) in edges.iter().enumerate() {
            critical(edge, &mut cuts[i]);
            for (j, other) in edges[..i].iter().enumerate() {
                edge.contacts(other, |_, a, b, _| {
                    cuts[i].push(a);
                    cuts[j].push(b);
                });
            }
        }
        let inside = |p: P2| {
            sides.iter().all(|side| {
                let Boundary::Line(a, b) = side else { unreachable!() };
                winding * ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) > 0.
            }) && self.tool.contains(p)
                && self.masks.iter().all(|(m, yes)| m.contains(p) == *yes)
        };
        let mut range = [f64::INFINITY, f64::NEG_INFINITY];
        for (&edge, knots) in edges.iter().zip(cuts) {
            intervals(knots, |s, t| {
                let p = edge.at(0.5 * (s + t));
                let n = match edge {
                    Boundary::Line(a, b) => [a[1] - b[1], b[0] - a[0]],
                    Boundary::Round(arc) => [p[0] - arc.center[0], p[1] - arc.center[1]],
                };
                let len = n[0].hypot(n[1]);
                if len == 0. {
                    return;
                }
                let touches = [-1., 1.].into_iter().any(|sign| {
                    let q = [0, 1].map(|i| p[i] + sign * span * (n[i] / len));
                    if p == q {
                        return false;
                    }
                    let probe = Boundary::Line(p, q);
                    let mut end = 1_f64;
                    let start_tol = 64. * f64::EPSILON * (p[0].abs().max(p[1].abs()) / span + 1.);
                    for boundary in &edges {
                        probe.contacts(boundary, |_, u, _, _| {
                            if u > start_tol {
                                end = end.min(u);
                            }
                        });
                    }
                    inside(probe.at(end * 0.5))
                });
                if touches {
                    for u in [s, t] {
                        let z = value(edge.at(u));
                        range = [range[0].min(z), range[1].max(z)];
                    }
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
                Outline::Circle { center: [0.; 2], radius: 5. },
                Outline::Circle { center: [0.; 2], radius: 2. },
            ],
        });
        let range = |c: &[P3]| tool.range(c, [1., 0.], |p| p[0]);
        assert_eq!(range(&cell([-1., -1.], [1., 1.])), None);
        assert_eq!(range(&cell([5., -1.], [6., 1.])), None);
        let lens = range(&cell([4.999, -0.1], [6., 0.1])).unwrap();
        assert_eq!(lens, [4.999, 5.]);
        let diagonal = tool.range(&cell([-6., -6.], [6., 6.]), [1., 1.], |p| p[0] + p[1]).unwrap();
        assert!((diagonal[1] - 5. * 2_f64.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn a_shared_boundary_counts_only_on_its_material_side() {
        let tool = Footprint::new(&Profile {
            outlines: vec![
                Outline::Rect { center: [0.; 2], size: [4., 4.] },
                Outline::Circle { center: [2., 0.], radius: 1. },
            ],
        });
        let range = |c: &[P3]| tool.range(c, [1., 1.], |p| p[0] + p[1]);
        assert_eq!(range(&cell([2., 1.], [3., 2.])), None);
        assert_eq!(range(&cell([2., -0.2], [2.5, 0.2])), None);
        assert_eq!(range(&cell([1.5, -0.2], [2., 0.2])), None);
        assert_eq!(range(&cell([-2., -2.], [-1., -1.])), Some([-4., -2.]));
    }
}
