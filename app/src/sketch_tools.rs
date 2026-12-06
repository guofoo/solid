//! Pointer and keyboard gestures in plane-local millimetres.
use super::{Quantity, read_value};
use solid_engine::{Outline, Profile, Segment, P2};
use solid_model::OutlineId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchTool {
    #[default]
    Line,
    Rectangle,
    Circle,
    Centreline,
    Slot,
    Path,
    Pick,
    Dimension,
    CentreRectangle,
    Trim,
    /// A free-standing point: a position for a Hole.
    Point,
}

#[derive(Debug, PartialEq)]
pub enum Effect {
    Preview,
    Add(Outline),
    Path { start: P2, segments: Vec<Segment> },
    Centreline(P2, P2),
    Point(P2),
    Slot(P2, P2, f64),
    Pick(P2, f64),
    Trim(P2, f64),
    Delete,
    Say(String),
}

#[derive(Default, Clone, Copy)]
enum ArcStage {
    #[default]
    Straight,
    End,
    Through(P2),
}

#[derive(Default, Clone)]
pub struct Drawing {
    pub tool: SketchTool,
    corners: Vec<P2>,
    pub(super) part_snaps: Vec<(usize, crate::part_sketch::Snap)>,
    /// The curves each click landed on, by click (N-093).
    ties: Vec<(usize, relations::Ties)>,
    placements: Vec<(P2, Placement)>,
    // Retain the draft until the document accepts the edit.
    completed: Option<Box<Drawing>>,
    completed_by_click: bool,
    free_return: bool,
    typed_size: bool,
    /// Each typed segment: its index, length, typed angle, and whether the pointer showed it
    /// square to the sketch's axes (`relations::square`), drawn so and related as a click is.
    line_sizes: Vec<(usize, f64, Option<f64>, bool)>,
    segments: Vec<Segment>,
    arc_stage: ArcStage,
    pointer: Option<P2>,
    /// The Line tool's snap reach at the pointer, in the sketch's millimetres: the 8 pixels the
    /// view snaps to a point within (`SNAP_RADIUS`), reported with each hover.
    reach: f64,
    /// The pointer was placed free (Alt held over the sketch).
    pointer_free: bool,
    /// The Size field holds a length, so the next act is its Return, not a click (N-140).
    length_typed: bool,
}

fn distance(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Drawing {
    pub fn arc_armed(&self) -> bool {
        !matches!(self.arc_stage, ArcStage::Straight)
    }
    pub fn arc(&mut self) {
        if !matches!(self.tool, SketchTool::Line | SketchTool::Path) {
            self.choose(SketchTool::Line);
        }
        if !self.arc_armed() {
            self.arc_stage = ArcStage::End;
        }
    }
    pub fn choose(&mut self, tool: SketchTool) {
        *self = Self {
            tool,
            ..Default::default()
        };
    }

    fn two_point(&self, a: P2, b: P2) -> Outline {
        match self.tool {
            SketchTool::CentreRectangle => Outline::Rect { center: a, size: std::array::from_fn(|i| 2.*(b[i]-a[i]).abs()) },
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
        self.finish_gesture();
        Effect::Add(outline)
    }
    fn finish_gesture(&mut self) {
        let next = Self { tool: self.tool, ..Default::default() };
        let draft = std::mem::replace(self, next);
        self.completed = Some(Box::new(draft));
    }
    #[cfg(test)]
    pub fn click(&mut self, p: P2, reach: f64) -> Effect {
        self.place(p, reach, Placement::default())
    }
    fn click_at(&mut self, p: P2, reach: f64) -> Effect {
        self.hover(p);
        if self.tool == SketchTool::Trim { return Effect::Trim(p,reach); }
        if self.tool == SketchTool::Point {
            self.finish_gesture();
            return Effect::Point(p);
        }
        if matches!(self.tool, SketchTool::Pick | SketchTool::Dimension) {
            return Effect::Pick(p, reach);
        }
        if let Some(&a) = self.corners.first() {
            if matches!(self.tool, SketchTool::Centreline | SketchTool::Slot) {
                if let Some(&b) = self.corners.get(1) {
                    return self.slot(a, b, slot_width(a, b, p));
                }
                if p == a {
                    return Effect::Say("Choose two different ends".into());
                }
                if self.tool == SketchTool::Centreline {
                    self.finish_gesture();
                    return Effect::Centreline(a, p);
                }
                self.corners.push(p);
                return Effect::Preview;
            }
            if !matches!(self.tool, SketchTool::Line | SketchTool::Path) {
                return self.complete(self.two_point(a, p));
            }
            let from = *self.corners.last().unwrap();
            if p != a && p != from && self.corners.contains(&p) {
                return Effect::Say("That corner is already in this chain".into());
            }
            match self.arc_stage {
                ArcStage::End if p != from => {
                    self.arc_stage = ArcStage::Through(p);
                    return Effect::Preview;
                }
                ArcStage::Through(to) => {
                    if let Err(err) = solid_engine::arc_center(from, p, to) {
                        return Effect::Say(err.message);
                    }
                    let arc = Segment::Arc { through: p, to };
                    if to == a {
                        if self.tool == SketchTool::Path { return self.finish_path(Some(arc)); }
                        let mut segments = self.segments.clone();
                        segments.push(arc);
                        return self.complete(Outline::Path { start: a, segments });
                    }
                    self.segments.push(arc);
                    self.corners.push(to);
                    self.arc_stage = ArcStage::Straight;
                    return Effect::Preview;
                }
                ArcStage::End => return Effect::Say("Choose a different arc end".into()),
                ArcStage::Straight => {}
            }
            if self.tool == SketchTool::Path {
                if p == from { return self.finish_path(None); }
                if p == a { return self.finish_path(Some(Segment::Line { to: a })); }
            }
            if p == a {
                return self.close();
            }
            if Some(&p) == self.corners.last() {
                return Effect::Say("Choose a different corner".into());
            }
            self.segments.push(Segment::Line { to: p });
        }
        self.corners.push(p);
        Effect::Preview
    }
    pub fn hover(&mut self, p: P2) {
        self.pointer = Some(p);
    }
    /// The snap reach the view reports at the pointer, and whether the pointer is free (Alt).
    pub fn set_reach(&mut self, reach: f64, free: bool) {
        self.reach = reach;
        self.pointer_free = free;
    }
    /// Whether the Size field holds a length: the cue then follows its Return (N-140).
    pub fn set_length_typed(&mut self, typed: bool) {
        self.length_typed = typed;
    }
    /// The axis the next straight segment is made along from `from` towards the pointer `p`, by
    /// the act that makes it (sketch9, rule 1; N-140): the one function for the cue and for the
    /// segment. A click ends where it is clicked, so it is square within 2 degrees; a length typed
    /// in a Line leaves only the direction to the pointer, which gets the snap's reach as well.
    /// Alt makes none.
    pub(crate) fn square_by(&self, from: P2, p: P2, free: bool, typed: bool) -> Option<relations::Axis> {
        if free { return None; }
        relations::square_within(from, p, if typed && self.tool == SketchTool::Line { self.reach } else { 0. })
    }
    /// The axis the cue shows: by the act that comes next.
    pub(crate) fn shown_square(&self, from: P2, p: P2, free: bool) -> Option<relations::Axis> {
        self.square_by(from, p, free, self.length_typed)
    }
    /// Where the pointer shows the next straight segment's end: on the axis while it is in reach.
    fn shown_end(&self, from: P2, p: P2) -> P2 {
        match self.shown_square(from, p, self.pointer_free) {
            Some(relations::Axis::Horizontal) => [p[0], from[1]],
            Some(relations::Axis::Vertical) => [from[0], p[1]],
            None => p,
        }
    }
    pub(super) fn recoverable_path(&self) -> Option<(P2, &[Segment])> {
        if !matches!(self.tool, SketchTool::Path | SketchTool::Line) || self.segments.is_empty() { return None; }
        Some((*self.corners.first()?, &self.segments))
    }

    /// A corner of the gesture being drawn, not yet in the document.
    pub fn is_corner(&self, p: P2) -> bool {
        self.corners.contains(&p)
    }
    pub fn in_progress(&self) -> bool {
        !self.corners.is_empty()
    }
    /// Whether the next click places a point of the sketch (a corner, an end or a centre), and
    /// not an arc's middle, a circle's size, a slot's width or a pick.
    pub fn next_click_places_point(&self) -> bool {
        match self.tool {
            SketchTool::Pick | SketchTool::Dimension | SketchTool::Trim => false,
            SketchTool::Circle => self.corners.is_empty(),
            SketchTool::Slot => self.corners.len() < 2,
            _ => !matches!(self.arc_stage, ArcStage::Through(_)),
        }
    }
    pub fn escape(&mut self) -> Effect {
        if self.tool == SketchTool::Line && !self.segments.is_empty() {
            return self.finish_path(None);
        }
        if !self.in_progress() && matches!(self.arc_stage, ArcStage::Straight) {
            self.choose(SketchTool::Pick);
            return Effect::Preview;
        }
        self.choose(self.tool);
        Effect::Say(if self.tool == SketchTool::Path { "Path cancelled" } else { "Outline cancelled" }.into())
    }
    pub fn backspace(&mut self) -> Effect {
        if self.tool == SketchTool::Pick {
            return Effect::Delete;
        }
        self.placements.pop();
        if matches!(self.arc_stage, ArcStage::Through(_)) {
            self.arc_stage = ArcStage::End;
        } else {
            self.corners.pop();
            self.arc_stage = match self.segments.pop() {
                Some(Segment::Arc { to, .. }) => ArcStage::Through(to),
                None if matches!(self.arc_stage, ArcStage::End) && self.placements.is_empty() => ArcStage::End,
                _ => ArcStage::Straight,
            };
            self.line_sizes.retain(|(i, ..)| *i < self.segments.len());
        }
        Effect::Preview
    }
    pub fn close(&mut self) -> Effect {
        self.close_with(false)
    }
    pub fn close_with(&mut self, free: bool) -> Effect {
        if matches!(self.arc_stage, ArcStage::Through(_)) {
            return Effect::Say("Arc: click a point on the arc".into());
        }
        if self.tool == SketchTool::Path {
            let effect = self.finish_path(None);
            self.record_return(free);
            return effect;
        }
        if matches!(self.arc_stage, ArcStage::End) {
            if self.corners.len() < 2 { return Effect::Say(self.status()); }
            self.placements.push((self.corners[0], Placement { point: None, free }));
            self.arc_stage = ArcStage::Through(self.corners[0]);
            return Effect::Preview;
        }
        if matches!(self.tool, SketchTool::Centreline | SketchTool::Slot) {
            return Effect::Say(self.status());
        }
        let curved = self.segments.iter().any(|s| matches!(s, Segment::Arc { .. }));
        if self.tool != SketchTool::Line || (!curved && self.corners.len() < 3) {
            return Effect::Say("A line outline needs at least three corners".into());
        }
        let segments = self.segments.clone();
        let effect = self.complete(Outline::Path {
            start: self.corners[0],
            segments,
        });
        self.record_return(free);
        effect
    }

    pub fn record_return(&mut self, free: bool) {
        if let Some(draft) = &mut self.completed { draft.free_return = free; }
    }
    fn slot(&mut self, a: P2, b: P2, width: f64) -> Effect {
        if !width.is_finite() || width <= 0. {
            return Effect::Say("Enter a positive slot width".into());
        }
        self.finish_gesture();
        Effect::Slot(a, b, width)
    }
    #[cfg(test)]
    pub fn typed(&mut self, text: &str) -> Effect {
        self.typed_with(text, false)
    }
    /// A typed size; `free` (Alt held) draws a typed line where the pointer shows, square or not,
    /// with no direction relation, as an Alt click does.
    pub fn typed_with(&mut self, text: &str, free: bool) -> Effect {
        let Some(&a) = self.corners.first() else {
            return Effect::Say("Click the first point before entering a size".into());
        };
        if self.tool == SketchTool::Line { return self.typed_line(text, free); }
        if self.tool == SketchTool::Slot {
            let Some(&b) = self.corners.get(1) else { return Effect::Say("Click both slot centres first".into()) };
            return match read_value(text, Quantity::Length) {
                Ok(width) => {
                    let effect = self.slot(a, b, width);
                    if let Some(draft) = &mut self.completed { draft.typed_size = true; }
                    effect
                }
                Err(error) => Effect::Say(error.explain(text, || "Enter a positive slot width".into())),
            };
        }
        let outline = match self.tool {
            SketchTool::Rectangle | SketchTool::CentreRectangle => {
                let text = text.trim();
                let message = "Enter two positive rectangle sizes, such as 40 x 20";
                let values = if let Some((w, h)) = text.split_once(['x', 'X']) {
                    let value = |part: &str| read_value(part, Quantity::Length)
                        .map_err(|e| e.explain(part, || message.into()));
                    value(w).and_then(|w| Ok([w, value(h)?]))
                } else {
                    super::field_number::read_pair(text, Quantity::Length, Quantity::Length, message)
                };
                let [w, h] = match values {
                    Ok([w, h]) if w > 0. && h > 0. => [w, h],
                    Err(why) => return Effect::Say(why),
                    _ => return Effect::Say(message.into()),
                };
                let p = self.pointer.unwrap_or(a);
                let size = [w, h];
                Outline::Rect {
                    size,
                    center: if self.tool == SketchTool::CentreRectangle { a } else { std::array::from_fn(|i| a[i] + if p[i] < a[i] { -size[i] / 2. } else { size[i] / 2. }) },
                }
            }
            SketchTool::Circle => {
                let radius = match read_value(text, Quantity::Length) {
                    Ok(diameter) if diameter > 0. => diameter/2.,
                    Ok(_) => return Effect::Say("Enter a positive circle diameter".into()),
                    Err(error) => return Effect::Say(error.explain(text, || "Enter a positive circle diameter".into())),
                };
                Outline::Circle { center: a, radius }
            }
            _ => return Effect::Say("Size applies to Line, Rectangle, Circle and Slot".into()),
        };
        let effect = self.complete(outline);
        if let Some(draft) = &mut self.completed { draft.typed_size = true; }
        effect
    }

    pub fn status(&self) -> String {
        let n = super::show_number;
        match self.arc_stage {
            ArcStage::End => return if self.in_progress() { "Arc: click the end" } else { "Arc: click the start" }.into(),
            ArcStage::Through(to) => {
                let from = *self.corners.last().unwrap();
                if let Some((center, _)) = self.pointer.and_then(|p| solid_engine::arc_center(from, p, to).ok()) {
                    return format!("Arc radius {} mm", n(distance(from, center)));
                }
                return "Arc: click a point on the arc".into();
            }
            ArcStage::Straight => {}
        }
        let Some((&a, p)) = self.corners.first().zip(self.pointer) else {
            return match self.tool {
                SketchTool::Path => "Path: click the corners. Return finishes the path",
                SketchTool::Line => "Line: click the corners. Return closes the outline",
                SketchTool::CentreRectangle => "Centre Rectangle: click the centre",
                SketchTool::Rectangle => "Rectangle: click the first corner",
                SketchTool::Circle => "Circle: click the centre",
                SketchTool::Centreline => "Centreline: click the first end",
                SketchTool::Slot => "Slot: click the first centre",
                SketchTool::Trim => "Trim: click the piece to remove, between the places where curves meet",
                SketchTool::Point => "Point: click to place a point. Each point is a hole position",
                SketchTool::Pick => "Pick: click an outline to edit it",
                SketchTool::Dimension => crate::dimensions::TOOL_HINT,
            }
            .into();
        };
        match self.tool {
            SketchTool::CentreRectangle => format!("Centre Rectangle {} x {} mm", n(2.*(p[0]-a[0]).abs()),n(2.*(p[1]-a[1]).abs())),
            SketchTool::Rectangle => {
                format!("Rectangle {} x {} mm", n((p[0] - a[0]).abs()), n((p[1] - a[1]).abs()))
            }
            SketchTool::Circle => format!("Circle diameter {} mm", n(2.*distance(a, p))),
            SketchTool::Line | SketchTool::Path => {
                let count = self.corners.len();
                let noun = if count == 1 { "corner" } else { "corners" };
                let from = *self.corners.last().unwrap();
                let to = self.shown_end(from, p);
                let length = n(distance(from, to));
                match self.shown_square(from, p, self.pointer_free) {
                    Some(relations::Axis::Horizontal) => format!("Segment {length} mm, horizontal, {count} {noun}"),
                    Some(relations::Axis::Vertical) => format!("Segment {length} mm, vertical, {count} {noun}"),
                    None if to == from => format!("Segment 0 mm, {count} {noun}"),
                    None => {
                        let angle = (to[1] - from[1]).atan2(to[0] - from[0]).to_degrees();
                        format!("Segment {length} mm at {} degrees, {count} {noun}", n(angle))
                    }
                }
            }
            SketchTool::Centreline => format!("Centreline {} mm", n(distance(a, p))),
            SketchTool::Slot => match self.corners.get(1) {
                Some(&b) => format!("Slot width {} mm", n(slot_width(a, b, p))),
                None => "Slot: click the other centre".into(),
            },
            SketchTool::Pick | SketchTool::Trim | SketchTool::Dimension | SketchTool::Point => unreachable!(),
        }
    }
    pub fn preview(&self) -> Profile {
        let mut profile = Profile::default();
        if let Some((&a, p)) = self.corners.first().zip(self.pointer) {
            if matches!(self.tool, SketchTool::Line | SketchTool::Path) {
                let next = match self.arc_stage {
                    ArcStage::Through(to) => Segment::Arc { through: p, to },
                    _ => Segment::Line { to: self.shown_end(*self.corners.last().unwrap(), p) },
                };
                for (&from, segment) in self.corners.iter().zip(self.segments.iter().chain([&next])) {
                    preview_segment(&mut profile, from, segment);
                }
            } else if matches!(self.tool, SketchTool::Centreline | SketchTool::Slot) {
                if let Some(&b) = self.corners.get(1) {
                    profile.outlines.push(solid_model::Document::slot_outline(a, b, slot_width(a, b, p)));
                } else {
                    preview_segment(&mut profile, a, &Segment::Line { to: p });
                }
            } else {
                profile.outlines.push(self.two_point(a, p));
            }
        }
        profile
    }
    pub fn snaps(&self, outlines: &[(OutlineId, Outline)]) -> Vec<P2> {
        let mut points = self.corners.clone();
        for (_, outline) in outlines {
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

fn slot_width(a: P2, b: P2, p: P2) -> f64 {
    2. * ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])).abs() / distance(a, b)
}

// Each piece is open, so the rubber band has no implicit closing chord or fill.
fn preview_segment(profile: &mut Profile, from: P2, segment: &Segment) {
    let mut line = |a, b| profile.outlines.push(Outline::Path { start: a, segments: vec![Segment::Line { to: b }] });
    match *segment {
        Segment::Line { to } => line(from, to),
        Segment::Arc { through, to } => {
            let Ok((center, clockwise)) = solid_engine::arc_center(from, through, to) else {
                return line(from, to);
            };
            let geometry = solid_engine::SketchGeometry {
                points: vec![(1, from), (2, center), (3, to)],
                curves: vec![(1, solid_engine::Curve::Arc { center: 2, start: 1, end: 3, clockwise })],
                constraints: vec![],
            };
            if let Ok(edges) = geometry.curve_segments(1) {
                for [a, b] in edges { line(a, b); }
            }
        }
    }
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
        super::field_number::read_pair(s, Quantity::Length, Quantity::Length,
            &format!("Expected two finite coordinates at '{s}', for example 10 20 or 10,20"))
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

    fn drawing(tool: SketchTool) -> Drawing {
        Drawing {
            tool,
            ..Default::default()
        }
    }
    #[test]
    fn rectangle_size_accepts_decimal_commas_with_an_explicit_x() {
        for text in ["2,5 x 4,5", "2.5, 4.5"] {
            let mut tool = drawing(SketchTool::Rectangle);
            tool.click([0., 0.], 1.);
            assert_eq!(tool.typed(text), Effect::Add(Outline::Rect { center: [1.25, 2.25], size: [2.5, 4.5] }));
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
                "Circle diameter 10 mm",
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
        assert_eq!(d.status(), "Segment 0 mm, 1 corner");
        d.click([4., 6.], 1.);
        assert_eq!(d.status(), "Segment 0 mm, 2 corners");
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
            assert_eq!(d.status(), "Segment 5 mm at 53.13 degrees, 3 corners");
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
    fn escape_abandons_only_the_current_gesture_then_returns_to_pick() {
        for tool in [SketchTool::Circle, SketchTool::Line, SketchTool::Rectangle] {
            let mut d = drawing(tool);
            d.click([0.; 2], 1.);
            assert!(matches!(d.escape(), Effect::Say(_)));
            assert!(d.preview().outlines.is_empty());
            assert_eq!(d.tool, tool);
            assert_eq!(d.escape(), Effect::Preview);
            assert_eq!(d.tool, SketchTool::Pick);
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
            d.typed("25"),
            Effect::Add(Outline::Circle {
                center: [1., 2.],
                radius: 12.5
            })
        );
    }
    #[test]
    fn snap_targets_include_centres_corners_arc_points_and_the_unfinished_line() {
        let s = vec![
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
        ];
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
    // These v0.3 cases identify the loop of the picked curve.
    fn nearest(outlines: &[(OutlineId, Outline)], p: P2, reach: f64) -> Option<OutlineId> {
        let mut doc = solid_model::Document::new();
        let id = doc.add_sketch(solid_engine::Plane::Xy);
        for (_, outline) in outlines {
            doc.sketch_add(id, outline.clone()).unwrap();
        }
        let pick = crate::dimensions::hit(&doc.sketch_geometry(id)?, p, reach)?;
        let sk = crate::features::sketch(&doc, id)?;
        let key = pick.outline(sk)?;
        Some(outlines[sk.outlines.iter().position(|(id, _)| *id == key)?].0)
    }
    #[test]
    fn pick_chooses_the_nearest_boundary_inside_reach_and_clears_on_a_miss() {
        let s = vec![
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
        ];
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
        let s = vec![(8, parse_path("20,0; 0,20 ~ -20,0; -20,-5; 20,-5").unwrap())];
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

#[cfg(test)]
mod arc_tests {
    use super::*;

    #[test]
    fn an_arc_can_start_a_chain_preview_its_radius_and_then_resume_lines() {
        let mut d = Drawing::default();
        d.arc();
        assert!(d.status().contains("Arc"));
        d.click([0., 0.], 1.);
        assert!(d.status().contains("end"));
        d.click([25., 0.], 1.);
        d.hover([12.5, 12.5]);
        assert_eq!(d.status(), "Arc radius 12.5 mm");
        assert!(d.preview().outlines.len() > 2);
        assert_eq!(d.click([12.5, 12.5], 1.), Effect::Preview);
        assert!(d.status().starts_with("Segment"));
        assert_eq!(d.close(), Effect::Add(Outline::Path { start: [0., 0.],
            segments: vec![Segment::Arc { through: [12.5, 12.5], to: [25., 0.] }] }));
    }

    #[test]
    fn backspace_reopens_each_arc_click_and_escape_cancels_the_chain() {
        let mut d = Drawing::default();
        d.click([0., 0.], 1.);
        d.arc();
        d.click([10., 0.], 1.);
        assert!(matches!(d.click([5., 0.], 1.), Effect::Say(_)));
        assert!(matches!(d.close(), Effect::Say(_)));
        d.click([5., 5.], 1.);
        d.backspace();
        assert!(d.status().contains("Arc"));
        d.backspace();
        assert!(d.status().contains("end"));
        d.backspace();
        assert!(!d.in_progress());
        d.click([1., 1.], 1.);
        d.arc();
        assert!(matches!(d.escape(), Effect::Say(_)));
        assert_eq!(d.escape(), Effect::Preview);
        assert_eq!(d.tool, SketchTool::Pick);
    }

    #[test]
    fn clicking_the_first_corner_as_an_arc_end_waits_for_its_through_point() {
        let mut d = Drawing::default();
        d.click([0., 0.], 1.);
        d.click([10., 0.], 1.);
        d.arc();
        assert_eq!(d.click([0., 0.], 1.), Effect::Preview);
        assert_eq!(d.click([5., 5.], 1.), Effect::Add(Outline::Path { start: [0., 0.],
            segments: vec![Segment::Line { to: [10., 0.] }, Segment::Arc { through: [5., 5.], to: [0., 0.] }] }));
    }
}

#[cfg(test)]
mod loose_and_slot_tests {
    use super::*;
    #[test]
    fn a_centreline_needs_two_distinct_ends_and_stays_active_for_another() {
        let mut d = Drawing::default();
        d.choose(SketchTool::Centreline);
        assert_eq!(d.click([0., 0.], 1.), Effect::Preview);
        assert!(matches!(d.click([0., 0.], 1.), Effect::Say(_)));
        d.hover([3., 4.]);
        assert_eq!(d.status(), "Centreline 5 mm");
        assert_eq!(d.click([3., 4.], 1.), Effect::Centreline([0., 0.], [3., 4.]));
        assert!(!d.in_progress());
        assert_eq!(d.tool, SketchTool::Centreline);
    }

    #[test]
    fn slot_width_is_twice_the_perpendicular_distance_or_the_full_typed_number() {
        let mut d = Drawing::default();
        d.choose(SketchTool::Slot);
        for typed in [false, true] {
            d.click([0., 0.], 1.);
            assert!(matches!(d.typed("6"), Effect::Say(_)));
            assert!(matches!(d.click([0., 0.], 1.), Effect::Say(_)));
            d.click([3., 4.], 1.);
            assert!(matches!(d.click([6., 8.], 1.), Effect::Say(_)));
            assert!(matches!(d.typed("0"), Effect::Say(_)));
            d.hover([7., 1.]);
            assert_eq!(d.status(), "Slot width 10 mm");
            let e = if typed { d.typed("10") } else { d.click([7., 1.], 1.) };
            assert_eq!(e, Effect::Slot([0., 0.], [3., 4.], 10.));
            assert!(!d.in_progress());
        }
    }
}

mod path;
#[cfg(test)]
mod typed_line_tests;
mod relations;
pub use relations::Placement;
pub mod on_curve;
#[cfg(test)]
mod habit_tests;
#[cfg(test)]
mod demo_tests;
#[cfg(test)]
mod square_tests;
#[cfg(test)]
mod held_tests;

#[cfg(test)]
mod key_order_tests {
    use super::*;

    #[test]
    fn pressing_arc_again_or_return_before_the_first_end_keeps_the_requested_arc() {
        let mut d = Drawing::default();
        d.arc();
        assert_eq!(d.close(), Effect::Say("Arc: click the start".into()));
        d.click([0., 0.], 1.);
        d.arc();
        assert_eq!(d.close(), Effect::Say("Arc: click the end".into()));
        d.click([10., 0.], 1.);
        d.arc();
        d.click([5., -5.], 1.);
        d.click([10., 10.], 1.);
        d.backspace();
        d.backspace();
        d.hover([5., 5.]);
        assert_eq!(d.status(), "Arc radius 5 mm");
        d.click([5., 5.], 1.);
        assert!(matches!(d.close(), Effect::Add(Outline::Path { ref segments, .. })
            if segments == &[Segment::Arc { through: [5., 5.], to: [10., 0.] }]));
    }

    #[test]
    fn escape_cancels_an_arc_at_every_click_boundary_without_committing_a_partial_path() {
        for clicks in 0..=3 {
            let mut d = Drawing::default();
            d.arc();
            for &p in &[[0., 0.], [10., 0.], [5., 5.]][..clicks] { d.click(p, 1.); }
            if clicks == 3 { assert!(matches!(d.escape(), Effect::Path { .. })); }
            else { assert!(matches!(d.escape(), Effect::Say(_))); }
            assert!(!d.in_progress());
            assert!(d.preview().outlines.is_empty());
            assert_eq!(d.escape(), Effect::Preview);
            assert_eq!(d.tool, SketchTool::Pick);
        }
    }
}

#[cfg(test)]
mod path_tests;
