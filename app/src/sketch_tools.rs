//! Pointer and keyboard gestures in plane-local millimetres.
use solid_engine::{Outline, Profile, Segment, P2};
use solid_model::{OutlineId, Sketch};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchTool {
    #[default]
    Line,
    Rectangle,
    Circle,
    Pick,
}

#[derive(Debug, PartialEq)]
pub enum Effect {
    Preview,
    Add(Outline),
    Pick(P2, f64),
    Finish,
    Delete,
    Say(String),
}

#[derive(Default)]
pub struct Drawing {
    pub tool: SketchTool,
    corners: Vec<P2>,
    pointer: Option<P2>,
}

fn distance(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Drawing {
    pub fn choose(&mut self, tool: SketchTool) {
        *self = Self {
            tool,
            ..Default::default()
        };
    }

    fn two_point(&self, a: P2, b: P2) -> Outline {
        match self.tool {
            SketchTool::Rectangle => Outline::Rect {
                center: std::array::from_fn(|i| a[i] + (b[i] - a[i]) / 2.),
                size: std::array::from_fn(|i| (a[i] - b[i]).abs()),
            },
            SketchTool::Circle => Outline::Circle {
                center: a,
                radius: distance(a, b),
            },
            _ => unreachable!(),
        }
    }

    fn complete(&mut self, outline: Outline) -> Effect {
        if let Err(error) = outline.validate() {
            return Effect::Say(error.message);
        }
        self.corners.clear();
        Effect::Add(outline)
    }
    pub fn click(&mut self, p: P2, reach: f64) -> Effect {
        self.hover(p);
        if self.tool == SketchTool::Pick {
            return Effect::Pick(p, reach);
        }
        if let Some(&a) = self.corners.first() {
            if self.tool != SketchTool::Line {
                return self.complete(self.two_point(a, p));
            }
            if p == a {
                return self.close();
            }
            if Some(&p) == self.corners.last() {
                return Effect::Say("Choose a different corner".into());
            }
        }
        self.corners.push(p);
        Effect::Preview
    }
    pub fn hover(&mut self, p: P2) {
        self.pointer = Some(p);
    }
    pub fn in_progress(&self) -> bool {
        !self.corners.is_empty()
    }
    pub fn escape(&mut self) -> Effect {
        if !self.in_progress() {
            return Effect::Finish;
        }
        self.corners.clear();
        Effect::Say("Outline cancelled".into())
    }
    pub fn backspace(&mut self) -> Effect {
        if self.tool == SketchTool::Pick {
            return Effect::Delete;
        }
        self.corners.pop();
        Effect::Preview
    }
    pub fn close(&mut self) -> Effect {
        if self.tool != SketchTool::Line || self.corners.len() < 3 {
            return Effect::Say("A line outline needs at least three corners".into());
        }
        let segments = self.corners[1..].iter().map(|&to| Segment::Line { to }).collect();
        self.complete(Outline::Path {
            start: self.corners[0],
            segments,
        })
    }
    pub fn typed(&mut self, text: &str) -> Effect {
        let Some(&a) = self.corners.first() else {
            return Effect::Say("Click the first point before entering a size".into());
        };
        let positive = |s: &str| super::read_number(s).filter(|&x| x > 0.);
        let outline = match self.tool {
            SketchTool::Rectangle => {
                let text = text.trim();
                let parts: Vec<_> = if text.contains(['x', 'X', ',']) {
                    text.split(['x', 'X', ',']).collect()
                } else {
                    text.split_whitespace().collect()
                };
                let parsed = match parts.as_slice() {
                    [w, h] => positive(w).zip(positive(h)),
                    _ => None,
                };
                let Some((w, h)) = parsed else {
                    return Effect::Say("Enter two positive rectangle sizes, such as 40 x 20".into());
                };
                let p = self.pointer.unwrap_or(a);
                let size = [w, h];
                Outline::Rect {
                    size,
                    center: std::array::from_fn(|i| a[i] + if p[i] < a[i] { -size[i] / 2. } else { size[i] / 2. }),
                }
            }
            SketchTool::Circle => {
                let Some(radius) = positive(text) else {
                    return Effect::Say("Enter a positive circle radius".into());
                };
                Outline::Circle { center: a, radius }
            }
            _ => return Effect::Say("Size applies to Rectangle and Circle".into()),
        };
        self.complete(outline)
    }

    pub fn status(&self) -> String {
        let n = super::show_number;
        let Some((&a, p)) = self.corners.first().zip(self.pointer) else {
            return match self.tool {
                SketchTool::Line => "Line: click the corners. Return closes the outline",
                SketchTool::Rectangle => "Rectangle: click the first corner",
                SketchTool::Circle => "Circle: click the centre",
                SketchTool::Pick => "Pick: click an outline to edit it",
            }
            .into();
        };
        match self.tool {
            SketchTool::Rectangle => {
                format!("Rectangle {} x {} mm", n((p[0] - a[0]).abs()), n((p[1] - a[1]).abs()))
            }
            SketchTool::Circle => format!("Circle radius {} mm", n(distance(a, p))),
            SketchTool::Line => {
                let count = self.corners.len();
                let noun = if count == 1 { "corner" } else { "corners" };
                let length = n(distance(*self.corners.last().unwrap(), p));
                format!("Line {length} mm, {count} {noun}")
            }
            SketchTool::Pick => unreachable!(),
        }
    }
    pub fn preview(&self) -> Profile {
        let mut profile = Profile::default();
        if let Some((&a, p)) = self.corners.first().zip(self.pointer) {
            if self.tool == SketchTool::Line {
                // An unfinished polyline has no implied closing edge.
                for (&from, &to) in self.corners.iter().zip(self.corners.iter().skip(1).chain([&p])) {
                    profile.outlines.push(Outline::Path {
                        start: from,
                        segments: vec![Segment::Line { to }],
                    });
                }
            } else {
                profile.outlines.push(self.two_point(a, p));
            }
        }
        profile
    }
    pub fn snaps(&self, sketch: &Sketch) -> Vec<P2> {
        let mut points = self.corners.clone();
        for (_, outline) in &sketch.outlines {
            match outline {
                Outline::Rect { center, .. } => {
                    let [[l, b], [r, t]] = outline.bounds();
                    points.extend([*center, [l, b], [l, t], [r, b], [r, t]]);
                }
                Outline::Circle { center, .. } => points.push(*center),
                Outline::Path { start, segments } => {
                    points.push(*start);
                    for seg in segments {
                        match *seg {
                            Segment::Line { to } => points.push(to),
                            Segment::Arc { through, to } => points.extend([through, to]),
                        }
                    }
                }
            }
        }
        points
    }
}

fn arc_distance(point: P2, start: P2, through: P2, end: P2) -> f64 {
    let [bx, by] = [through[0] - start[0], through[1] - start[1]];
    let [ex, ey] = [end[0] - start[0], end[1] - start[1]];
    let det = 2. * (bx * ey - by * ex);
    if det.abs() < 1e-12 {
        return solid_viewport::math::dist_point_segment_2d(point, start, end);
    }
    // Circumcentre in coordinates relative to the start of the arc.
    let b2 = bx * bx + by * by;
    let e2 = ex * ex + ey * ey;
    let cx = (ey * b2 - by * e2) / det;
    let cy = (bx * e2 - ex * b2) / det;
    let from = (-cy).atan2(-cx);
    let sweep = |x: f64, y: f64| ((y.atan2(x) - from) * det.signum()).rem_euclid(std::f64::consts::TAU);
    let (px, py) = (point[0] - start[0] - cx, point[1] - start[1] - cy);
    if sweep(px, py) <= sweep(ex - cx, ey - cy) {
        (px.hypot(py) - cx.hypot(cy)).abs()
    } else {
        distance(point, start).min(distance(point, end))
    }
}

pub fn nearest(s: &Sketch, p: P2, reach: f64) -> Option<OutlineId> {
    s.outlines
        .iter()
        .filter_map(|(id, o)| {
            let d = match o {
                Outline::Circle { center, radius } => (distance(*center, p) - radius).abs(),
                Outline::Rect { center, size } => {
                    let [x, y] = std::array::from_fn(|i| (p[i] - center[i]).abs() - size[i] / 2.);
                    if x <= 0. && y <= 0. {
                        -x.max(y)
                    } else {
                        x.max(0.).hypot(y.max(0.))
                    }
                }
                Outline::Path { start, segments } => {
                    let mut from = *start;
                    let mut closest = f64::INFINITY;
                    for segment in segments {
                        let (to, d) = match *segment {
                            Segment::Line { to } => (to, solid_viewport::math::dist_point_segment_2d(p, from, to)),
                            Segment::Arc { through, to } => (to, arc_distance(p, from, through, to)),
                        };
                        closest = closest.min(d);
                        from = to;
                    }
                    closest.min(solid_viewport::math::dist_point_segment_2d(p, from, *start))
                }
            };
            (d <= reach).then_some((*id, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

pub fn path_text(o: &Outline) -> String {
    // `+ 0.0` turns -0 into 0, which a snapped corner can otherwise show as "-0".
    let pair = |[u, v]: P2| format!("{},{}", u + 0.0, v + 0.0);
    let Outline::Path { start, segments } = o else {
        return String::new();
    };
    let mut parts = vec![pair(*start)];
    parts.extend(segments.iter().map(|s| match *s {
        Segment::Line { to } => pair(to),
        Segment::Arc { through, to } => format!("{} ~ {}", pair(through), pair(to)),
    }));
    parts.join("; ")
}
pub fn parse_path(text: &str) -> Result<Outline, String> {
    let pair = |s: &str| {
        let value = |x: &str| x.trim().parse::<f64>().ok().filter(|v| v.is_finite());
        s.split_once(',')
            .and_then(|(u, v)| Some([value(u)?, value(v)?]))
            .ok_or_else(|| format!("Expected a finite u,v pair at '{s}'"))
    };
    let mut parts = text.split(';');
    let start = pair(parts.next().unwrap())?;
    let mut segments = Vec::new();
    for part in parts {
        segments.push(if let Some((through, to)) = part.split_once('~') {
            Segment::Arc {
                through: pair(through)?,
                to: pair(to)?,
            }
        } else {
            Segment::Line { to: pair(part)? }
        });
    }
    let outline = Outline::Path { start, segments };
    outline.validate().map_err(|e| e.message)?;
    Ok(outline)
}
#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::Plane;
    fn drawing(tool: SketchTool) -> Drawing {
        Drawing {
            tool,
            ..Default::default()
        }
    }
    #[test]
    fn rectangles_and_circles_follow_the_pointer_and_reject_zero_size() {
        for (tool, status, outline) in [
            (
                SketchTool::Rectangle,
                "Rectangle 3 x 4 mm",
                Outline::Rect {
                    center: [2.5, 4.],
                    size: [3., 4.],
                },
            ),
            (
                SketchTool::Circle,
                "Circle radius 5 mm",
                Outline::Circle {
                    center: [1., 2.],
                    radius: 5.,
                },
            ),
        ] {
            let mut d = drawing(tool);
            assert_eq!(d.click([1., 2.], 1.), Effect::Preview);
            assert!(matches!(d.click([1., 2.], 1.), Effect::Say(_)));
            d.hover([4., 6.]);
            assert_eq!(d.status(), status);
            assert_eq!(d.preview().outlines, [outline.clone()]);
            assert_eq!(d.click([4., 6.], 1.), Effect::Add(outline));
            assert!(d.corners.is_empty());
        }
    }
    #[test]
    fn line_status_uses_singular_for_the_first_corner() {
        let mut d = Drawing::default();
        d.click([1., 2.], 1.);
        assert_eq!(d.status(), "Line 0 mm, 1 corner");
        d.click([4., 6.], 1.);
        assert_eq!(d.status(), "Line 0 mm, 2 corners");
    }
    #[test]
    fn a_line_closes_on_return_or_its_first_corner_and_backspace_retracts_one_corner() {
        for by_click in [false, true] {
            let mut d = Drawing::default();
            d.click([0., 0.], 1.);
            assert!(matches!(d.close(), Effect::Say(_)));
            d.click([5., 0.], 1.);
            d.click([8., 0.], 1.);
            assert!(matches!(d.close(), Effect::Say(_)));
            d.backspace();
            d.click([5., 5.], 1.);
            d.hover([8., 9.]);
            assert_eq!(d.status(), "Line 5 mm, 3 corners");
            let e = if by_click { d.click([0., 0.], 1.) } else { d.close() };
            assert_eq!(
                e,
                Effect::Add(Outline::Path {
                    start: [0., 0.],
                    segments: vec![Segment::Line { to: [5., 0.] }, Segment::Line { to: [5., 5.] }]
                })
            );
        }
    }
    #[test]
    fn escape_abandons_only_the_current_gesture_then_finishes_the_sketch() {
        for tool in [SketchTool::Circle, SketchTool::Line, SketchTool::Rectangle] {
            let mut d = drawing(tool);
            d.click([0.; 2], 1.);
            assert_ne!(d.escape(), Effect::Finish);
            assert!(d.preview().outlines.is_empty());
            assert_eq!(d.tool, tool);
            assert_eq!(d.escape(), Effect::Finish);
        }
    }
    #[test]
    fn typed_sizes_preserve_a_bad_attempt_and_grow_towards_the_pointer() {
        for text in ["40x20", "40 20", "40,20"] {
            let mut d = drawing(SketchTool::Rectangle);
            d.click([10., 5.], 1.);
            d.hover([8., 7.]);
            for bad in ["nan 1", "1 -2", "40", "1,2,3", "1xx2"] {
                assert!(matches!(d.typed(bad), Effect::Say(_)));
            }
            assert_eq!(
                d.typed(text),
                Effect::Add(Outline::Rect {
                    center: [-10., 15.],
                    size: [40., 20.]
                })
            );
        }
        let mut d = drawing(SketchTool::Circle);
        d.click([1., 2.], 1.);
        assert!(matches!(d.typed("0"), Effect::Say(_)));
        assert_eq!(
            d.typed("12.5"),
            Effect::Add(Outline::Circle {
                center: [1., 2.],
                radius: 12.5
            })
        );
    }
    #[test]
    fn snap_targets_include_centres_corners_arc_points_and_the_unfinished_line() {
        let s = Sketch {
            plane: Plane::Xy,
            outlines: vec![
                (
                    1,
                    Outline::Rect {
                        center: [0., 0.],
                        size: [2., 4.],
                    },
                ),
                (
                    2,
                    Outline::Circle {
                        center: [9., 9.],
                        radius: 4.,
                    },
                ),
                (
                    3,
                    Outline::Path {
                        start: [1., 0.],
                        segments: vec![Segment::Arc {
                            through: [2., 1.],
                            to: [1., 2.],
                        }],
                    },
                ),
            ],
        };
        let mut d = Drawing::default();
        d.click([8., 8.], 1.);
        let pts = d.snaps(&s);
        for p in [
            [0., 0.],
            [-1., -2.],
            [1., 2.],
            [1., -2.],
            [-1., 2.],
            [9., 9.],
            [1., 0.],
            [2., 1.],
            [8., 8.],
        ] {
            assert!(pts.contains(&p));
        }
    }
    #[test]
    fn pick_chooses_the_nearest_boundary_inside_reach_and_clears_on_a_miss() {
        let s = Sketch {
            plane: Plane::Xy,
            outlines: vec![
                (
                    1,
                    Outline::Circle {
                        center: [0.; 2],
                        radius: 10.,
                    },
                ),
                (
                    2,
                    Outline::Rect {
                        center: [0.; 2],
                        size: [18., 8.],
                    },
                ),
            ],
        };
        assert_eq!(
            drawing(SketchTool::Pick).click([9.1, 0.], 1.),
            Effect::Pick([9.1, 0.], 1.)
        );
        assert_eq!(nearest(&s, [9.1, 0.], 1.), Some(2));
        assert_eq!(nearest(&s, [9.9, 0.], 1.), Some(1));
        assert_eq!(nearest(&s, [0., 0.], 1.), None);
    }
    #[test]
    fn picking_an_imported_arc_uses_its_curve_and_stops_at_its_ends() {
        let s = Sketch {
            plane: Plane::Xy,
            outlines: vec![(8, parse_path("20,0; 0,20 ~ -20,0; -20,-5; 20,-5").unwrap())],
        };
        let angle = 0.1_f64;
        assert_eq!(nearest(&s, [20. * angle.cos(), 20. * angle.sin()], 0.0001), Some(8));
        assert_eq!(nearest(&s, [0., -20.], 0.1), None);
    }

    #[test]
    fn a_corner_snapped_to_minus_zero_reads_as_zero() {
        // Snapping rounds -0.2 to -0.0; the corners field showed "0,-0; 60,-0" on the window.
        let l = Outline::Path { start: [0.0, -0.0], segments: vec![Segment::Line { to: [60.0, -0.0] }, Segment::Line { to: [-0.0, 40.0] }] };
        assert_eq!(path_text(&l), "0,0; 60,0; 0,40");
    }

    #[test]
    fn path_fields_round_trip_arc_through_points_and_refuse_invalid_corners() {
        let text = "0,0; 12.000001,0; 15,3 ~ 12,6; 0,6";
        assert_eq!(path_text(&parse_path(text).unwrap()), text);
        for bad in [
            "",
            "1,2; 2,3",
            "0,0; 1,1; 2,2",
            "0,0; 1,2,3; 2,0",
            "nan,0; 1,1; 3,1",
            "0,0 ~ 1,1; 2,2; 3,1",
            "0,0; 2,2 ~ ; 1,1",
            "0,0; 2,2; 0,2; 2,0",
        ] {
            assert!(parse_path(bad).is_err(), "{bad}");
        }
    }
}
