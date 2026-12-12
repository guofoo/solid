//! The segment the Line tool's next act would make (N-144, rule 1): one value, from the last
//! corner, the pointer, the text of the Size field and Alt. The status says it, the preview draws
//! it, and the act commits it: with a text in the field, Return or a click (`typed_line`,
//! `typed_click`, N-147), whose end can join a document point; with none, a click (`place_untied`),
//! whose end is tied to what the pointer is on, said and lit only then (`field_makes_next`).
//! Nothing else works out a Line's next segment, its relation or its words. The Rectangle, the
//! Centre Rectangle, the Circle and the Slot take the same rule from `next_shape` (N-147).
use super::*;
use relations::Axis;

/// A straight segment the next act makes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NextLine {
    pub from: P2,
    /// Where it ends: a typed segment's end; a click's end where its relation brings it (on the
    /// axis through `from` when square).
    pub to: P2,
    /// The Horizontal or Vertical it gets, or none.
    pub axis: Option<Axis>,
    /// The typed length (a Length dimension, unless the segment closes the chain); none for a
    /// click.
    pub length: Option<f64>,
    /// The typed angle from the horizontal axis, in [0, 360): 0, 90, 180 and 270 are made as
    /// the `axis`, any other as an angle dimension.
    pub angle: Option<f64>,
    /// A close inside this axis's squaring band that is left unsquared (N-172, 2): its words
    /// are [`relations::unsquared_words`].
    pub unsquared: Option<Axis>,
}

/// What the next act does.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Next {
    Line(NextLine),
    /// Return makes nothing and says this, in the tool's own words.
    Say(String),
}

impl Drawing {
    /// The text of the Size field, for the cue: with a text in it the next act is its Return
    /// (N-140); with none, a click.
    pub fn set_field(&mut self, text: &str) {
        self.field = text.to_owned();
    }

    /// The straight segment the next act makes from the last corner: a click at the pointer when
    /// `text` is blank, else Return with `text` (a length; a length and an angle; or something
    /// that cannot be read, which Return refuses with these words). `free` is Alt. `None` when
    /// no straight segment is next (no corner yet, an arc armed, another tool).
    pub(crate) fn next_line(&self, text: &str, free: bool) -> Option<Next> {
        if !matches!(self.tool, SketchTool::Line | SketchTool::Path) || !matches!(self.arc_stage, ArcStage::Straight) {
            return None;
        }
        let from = *self.corners.last()?;
        let pointer = self.pointer.unwrap_or(from);
        let text = text.trim();
        if text.is_empty() || self.tool != SketchTool::Line {
            let (to, axis) = click_line(from, pointer, free);
            // A click on the first corner closes the chain: the closing side as the close makes
            // it, from where it moves the last corner (N-157, ruling 1b; N-169, 2: every tool
            // that closes a chain on its first corner).
            if self.click_closes_at(pointer) {
                return Some(Next::Line(self.closing_line(axis)));
            }
            // Where what holds the click's point lies off that axis, the click goes there at its
            // own angle (N-157, ruling 2); lying on it, the direction holds as before.
            let (to, axis) = if self.blank_held && to != pointer { (pointer, None) } else { (to, axis) };
            return Some(Next::Line(NextLine { from, to, axis, length: None, angle: None, unsquared: None }));
        }
        let (length, angle) = match read_line_size(text) {
            Ok(size) => size,
            Err(why) => return Some(Next::Say(why)),
        };
        // The pointer shows the direction. Where it shows the sketch's horizontal or vertical,
        // within the snap's reach or two degrees, the segment is drawn exactly so (sketch9). A
        // typed angle is the direction, whatever the pointer shows.
        let axis = match angle {
            Some(a) if a == 0. || a == 180. => Some(Axis::Horizontal),
            Some(a) if a == 90. || a == 270. => Some(Axis::Vertical),
            Some(_) => None,
            None if free => None,
            // Within the snap's reach of the corner both axes are in reach and a pixel turns the
            // pointer's way by degrees: there a pointer within one pixel of an axis shows it
            // (N-160, 4).
            None if distance(from, pointer) <= self.reach => near_axis(from, pointer, self.reach / 8.)
                .or_else(|| relations::square_within(from, pointer, self.reach)),
            None => relations::square_within(from, pointer, self.reach),
        };
        let (sin, cos) = match (angle, axis) {
            (Some(0.), _) => (0., 1.),
            (Some(90.), _) => (1., 0.),
            (Some(180.), _) => (0., -1.),
            (Some(270.), _) => (-1., 0.),
            (Some(a), _) => a.to_radians().sin_cos(),
            (None, Some(Axis::Horizontal)) => (0., (pointer[0] - from[0]).signum()),
            (None, Some(Axis::Vertical)) => ((pointer[1] - from[1]).signum(), 0.),
            (None, None) => (pointer[1] - from[1]).atan2(pointer[0] - from[0]).sin_cos(),
        };
        let mut to = [from[0] + length * cos, from[1] + length * sin];
        // An exact return to the first corner shares it even after trigonometric rounding.
        if distance(to, self.corners[0]) <= length * 8. * f64::EPSILON { to = self.corners[0]; }
        if let Err(why) = solid_engine::check_coordinate(to) { return Some(Next::Say(why)); }
        if to == from { return Some(Next::Say("Choose a length that gives two different ends".into())); }
        if to == self.corners[0] {
            if matches!(self.segments.as_slice(), [Segment::Line { .. }]) {
                return Some(Next::Say("An outline needs at least three corners. Choose another length or angle".into()));
            }
        } else if self.corners.contains(&to) {
            return Some(Next::Say("That corner is already in this chain. Choose a different length or angle.".into()));
        }
        let line = NextLine { from, to, axis, length: Some(length), angle, unsquared: None };
        Some(Next::Line(self.typed_join.as_ref().filter(|j| j.request == line).map_or(line, |j| j.side)))
    }

    /// Whether the field's text makes the next act (N-147): a click there is the Return the
    /// field makes, and the end it makes is tied to nothing the pointer is on.
    pub(crate) fn field_makes_next(&self) -> bool {
        !self.field.trim().is_empty() && self.reads_field()
    }

    /// Whether Return reads the Size field now, while a shape is in work: the Line's length
    /// between corners; the Rectangle's, the Centre Rectangle's and the Circle's size after the
    /// first click; the Slot's width after both centres. The Path, the Centreline and an arc
    /// read none (Return there says so, and a click is a click).
    pub(crate) fn reads_field(&self) -> bool {
        match self.tool {
            SketchTool::Line => self.takes_line_size(),
            SketchTool::Rectangle | SketchTool::CentreRectangle | SketchTool::Circle => self.in_progress(),
            SketchTool::Slot => self.corners.len() >= 2,
            _ => false,
        }
    }

    /// The shape a Rectangle, Centre Rectangle, Circle or Slot makes with `text`, as Return makes
    /// it, or the words it says instead; `None` where Return reads no size (N-147).
    pub(crate) fn typed_shape(&self, text: &str) -> Option<Result<Shape, String>> {
        let &a = self.corners.first()?;
        let size = match self.tool {
            SketchTool::Slot => {
                let &b = self.corners.get(1)?;
                let hint = "Enter a positive slot width";
                return Some(match read_value(text, Quantity::Length) {
                    Ok(width) if width.is_finite() && width > 0. => Ok(Shape::Slot(a, b, width)),
                    Ok(_) => Err(hint.into()),
                    Err(error) => Err(error.explain(text, || hint.into())),
                });
            }
            SketchTool::Rectangle | SketchTool::CentreRectangle => {
                let text = text.trim();
                let message = "Enter two positive rectangle sizes, such as 40 x 20";
                let values = if let Some((w, h)) = text.split_once(['x', 'X']) {
                    let value = |part: &str| read_value(part, Quantity::Length)
                        .map_err(|e| e.explain(part, || message.into()));
                    value(w).and_then(|w| Ok([w, value(h)?]))
                } else {
                    crate::field_number::read_pair(text, Quantity::Length, Quantity::Length, message)
                };
                let size = match values {
                    Ok([w, h]) if w > 0. && h > 0. => [w, h],
                    Err(why) => return Some(Err(why)),
                    _ => return Some(Err(message.into())),
                };
                let p = self.pointer.unwrap_or(a);
                Outline::Rect {
                    size,
                    center: if self.tool == SketchTool::CentreRectangle { a } else { std::array::from_fn(|i| a[i] + if p[i] < a[i] { -size[i] / 2. } else { size[i] / 2. }) },
                }
            }
            SketchTool::Circle => {
                let hint = "Enter a positive circle diameter";
                match read_value(text, Quantity::Length) {
                    Ok(diameter) if diameter > 0. => Outline::Circle { center: a, radius: diameter / 2. },
                    Ok(_) => return Some(Err(hint.into())),
                    Err(error) => return Some(Err(error.explain(text, || hint.into()))),
                }
            }
            _ => return None,
        };
        Some(size.validate().map(|()| Shape::Outline(size)).map_err(|error| error.message))
    }

    /// The shape the next act of a Rectangle, Centre Rectangle, Circle or Slot makes: with a
    /// size in the field, that size (Return or a click); with none, the click's at the pointer.
    /// `None` for the other tools and stages. The status says it and the preview draws it.
    pub(crate) fn next_shape(&self) -> Option<Result<Shape, String>> {
        if !matches!(self.tool, SketchTool::Rectangle | SketchTool::CentreRectangle | SketchTool::Circle | SketchTool::Slot) {
            return None;
        }
        let (&a, p) = self.corners.first().zip(self.pointer)?;
        if self.field_makes_next() { return self.typed_shape(&self.field); }
        Some(Ok(match self.tool {
            SketchTool::Slot => {
                let &b = self.corners.get(1)?;
                Shape::Slot(a, b, super::slot_width(a, b, p))
            }
            _ => Shape::Outline(self.two_point(a, p)),
        }))
    }

    /// Whether the Size field holds no text, as the drawing last read it.
    pub(crate) fn field_is_empty(&self) -> bool {
        self.field.trim().is_empty()
    }

    /// A click at `p` while the field makes the next act (N-147): the act Return is, with the
    /// pointer at the click and Alt as it is held; what it makes empties the field. `None`
    /// where a click is a click.
    pub(super) fn typed_click(&mut self, p: P2, at: Placement) -> Option<Effect> {
        if !self.field_makes_next() { return None; }
        self.hover(p);
        let text = std::mem::take(&mut self.field);
        let effect = self.typed_with(&text, at.free);
        self.record_return(at.free);
        self.completed_by_click = false;
        if let Effect::Say(why) = effect {
            self.field = text;
            return Some(Effect::Say(refused(&why)));
        }
        // The pointer stays where the click was, away from the corner the size put: the next
        // cue measures to it, not to the new corner (N-148).
        if self.in_progress() { self.hover(p); }
        Some(effect)
    }

    /// Whether the field's size makes the next act and that act makes something.
    pub(crate) fn typed_next_makes(&self) -> bool {
        self.field_makes_next() && match self.tool {
            SketchTool::Line => matches!(self.shown_next(), Some(Next::Line(_))),
            _ => matches!(self.next_shape(), Some(Ok(_))),
        }
    }

    /// Whether a click here with the field empty would close the chain on its first corner,
    /// where the typed size makes a segment that does not (N-148, D2): the pointer within the
    /// reach of the first corner, with corners enough to close.
    pub(crate) fn typed_passes_the_start(&self) -> bool {
        let (Some(&start), Some(p)) = (self.corners.first(), self.pointer) else { return false };
        let curved = self.segments.iter().any(|s| matches!(s, Segment::Arc { .. }));
        let _ = p;
        self.tool == SketchTool::Line && self.typed_next_makes() && (curved || self.corners.len() >= 3)
            && self.blank_point() == start && !self.cue_refuses()
            && !matches!(self.shown_next(), Some(Next::Line(line)) if line.to == start)
    }

    /// Where a click with the field blank would put its point: as the view answered for the
    /// pointer when the cue was made (`set_blank_at`), else the pointer.
    pub(crate) fn blank_point(&self) -> P2 {
        self.blank_at.or(self.pointer).or(self.corners.last().copied()).unwrap_or_default()
    }

    /// The view's answer for a click with the field blank where the pointer is now (N-150).
    pub fn set_blank_at(&mut self, at: Option<P2>) {
        self.blank_at = at;
    }

    /// Whether the pointer is placed free (Alt), as the view and the keys last said.
    pub fn pointer_free(&self) -> bool {
        self.pointer_free
    }

    /// A click of the Line's straight stage placed something at `p`: the place of the chain's
    /// last click, which the pointer has not yet left (N-149, rule 1).
    pub fn clicked_at(&mut self, p: P2) {
        if self.tool == SketchTool::Line && self.in_progress() && !self.arc_armed() {
            self.last_click = Some(p);
            self.near_last_click = true;
        }
    }

    /// The place of the chain's last click while the pointer has not left its reach.
    pub fn near_last_click(&self) -> Option<P2> {
        self.last_click.filter(|_| self.near_last_click)
    }

    /// The pointer has left the reach of the last click: a click there places again.
    pub fn left_last_click(&mut self) {
        self.near_last_click = false;
    }

    /// The words of a click of the Line's straight stage, with the field blank, that would put
    /// its point at `at` and makes nothing there; `None` where it makes something (N-149,
    /// N-150). The click says them, and so does the cue before it.
    pub(crate) fn blank_click_refusal(&self, at: P2) -> Option<String> {
        if self.tool != SketchTool::Line || !matches!(self.arc_stage, ArcStage::Straight) { return None; }
        let (&start, &last) = self.corners.first().zip(self.corners.last())?;
        // A point of the sketch lying where the last corner is: the click joins them (ruling 4).
        if !self.near_last_click && at == last && self.blank_joins { return None; }
        if self.near_last_click || at == last {
            return Some(stay(self.corners.len()));
        }
        let curved = self.segments.iter().any(|s| matches!(s, Segment::Arc { .. }));
        if at == start {
            return (!curved && self.corners.len() < 3).then(|| "A line outline needs at least three corners".into());
        }
        self.corners.contains(&at).then(|| "That corner is already in this chain".into())
    }

    /// Whether a click with the field blank where the pointer is makes nothing (N-149, rule 2):
    /// then no segment is drawn to the pointer and no tie is said, whatever the field holds.
    pub(crate) fn cue_refuses(&self) -> bool {
        self.in_progress() && self.blank_click_refusal(self.blank_point()).is_some()
    }

    /// Whether a click with the field blank where the pointer is closes the outline on its
    /// first corner (N-149, rule 3).
    pub(crate) fn blank_click_closes(&self) -> bool {
        matches!(self.arc_stage, ArcStage::Straight) && !self.field_makes_next()
            && self.click_closes_at(self.blank_point()) && !self.cue_refuses()
    }

    /// Whether this tool closes a chain with a click on its first corner (N-169, 2): the Line
    /// (its outline) and the Path. A match that names every tool, so that a tool added later is
    /// placed here; the clicked-close table takes its tools from this list and checks it against
    /// what each tool's click makes.
    pub(crate) fn closes_on_first_corner(&self) -> bool {
        match self.tool {
            SketchTool::Line | SketchTool::Path => true,
            SketchTool::Rectangle | SketchTool::Circle | SketchTool::Centreline | SketchTool::Slot | SketchTool::Pick
            | SketchTool::Dimension | SketchTool::CentreRectangle | SketchTool::Trim | SketchTool::Point => false,
        }
    }

    /// Whether a click at `p` in the straight stage closes the chain on its first corner: the
    /// cue promises a close only where its click makes one (N-172, 4), by [`Self::closing_click`].
    pub(crate) fn click_closes_at(&self, p: P2) -> bool {
        matches!(self.closing_click(p), Some(Ok(_)))
    }

    /// The one test, for the cue and the click, of a click at `p` on the chain's first corner
    /// (N-172, 4): none where `p` is not the first corner or the tool does not close a chain
    /// there; else the closed outline the click makes, as the engine takes it, or the engine's
    /// words for why not ("A path needs at least three different corners": the Path's two
    /// corners; an arc and two corners close). The Line's click makes its outline closed by
    /// the side it draws; the Path's adds that side as a line to the first corner.
    pub(crate) fn closing_click(&self, p: P2) -> Option<Result<Outline, String>> {
        if !self.closes_on_first_corner() || self.corners.first() != Some(&p) { return None; }
        let mut segments = self.segments.clone();
        if self.tool == SketchTool::Path { segments.push(Segment::Line { to: p }); }
        let outline = Outline::Path { start: p, segments };
        Some(outline.validate().map(|()| outline).map_err(|e| e.message))
    }

    /// The chain's last corner, if a chain is in work.
    pub(crate) fn last_corner(&self) -> Option<P2> {
        self.corners.last().copied()
    }

    /// Where the pointer is, as the drawing was last told.
    pub(crate) fn pointer(&self) -> Option<P2> {
        self.pointer
    }

    /// The count of the chain's corners.
    pub(crate) fn corner_count(&self) -> usize {
        self.corners.len()
    }

    /// Where a click with the field blank at `p` stores its corner (N-157, ruling 2): the end
    /// of the segment the cue drew, on the axis through the last corner where the click is
    /// squared, so that the corner it started from does not move; `p` where it is not squared,
    /// on a corner of the chain (a close, or a refusal), or where no straight segment is next.
    pub(crate) fn squared_click(&self, p: P2, free: bool) -> P2 {
        if !self.squares_clicks() || self.is_corner(p) {
            return p;
        }
        match self.corners.last() {
            Some(&from) => click_line(from, p, free).0,
            None => p,
        }
    }

    /// Whether the next click with the field blank makes a straight segment the two degrees can
    /// square, a Horizontal or a Vertical given when it is added (N-161): the Line's or the Path's
    /// straight stage, a chain in work; the Centreline's other end; the Slot's other centre.
    pub(crate) fn squares_clicks(&self) -> bool {
        match self.tool {
            SketchTool::Line | SketchTool::Path => matches!(self.arc_stage, ArcStage::Straight) && self.in_progress(),
            SketchTool::Centreline | SketchTool::Slot => self.corners.len() == 1,
            _ => false,
        }
    }

    /// The line the Centreline's other end or the Slot's other centre makes from the first, a
    /// click at `to` with Alt as `free`, as the Line's click makes its segment: on the axis through
    /// the first where the two degrees square it, at its own angle where what holds the click
    /// lies off that axis (N-161). Its `axis` is the direction the cue says and the add gives.
    pub(crate) fn centre_line(&self, to: P2, free: bool) -> Option<NextLine> {
        if !matches!(self.tool, SketchTool::Centreline | SketchTool::Slot) || self.corners.len() != 1 { return None; }
        let from = self.corners[0];
        let (end, axis) = click_line(from, to, free);
        let (end, axis) = if self.blank_held && end != to { (to, None) } else { (end, axis) };
        Some(NextLine { from, to: end, axis, length: None, angle: None, unsquared: None })
    }

    /// The Centreline's or the Slot's line, recorded with its click as the cue showed it: what
    /// the add gives it (N-144, N-161).
    pub(crate) fn record_centre_line(&mut self, to: P2) {
        let free = self.placements.last().is_some_and(|(_, placement)| placement.free);
        if let Some(line) = self.centre_line(to, free) {
            self.made.retain(|(i, _)| *i != 0);
            self.made.push((0, line));
        }
    }

    /// Whether a click with the field blank on something point-like (a point of the sketch, the
    /// origin, an end or centre of the part's edge) at `at` puts the chain's last corner on it and
    /// ends the line (N-157, ruling 4; N-160, 3). A typed landing on the origin or
    /// a part corner can already be tied. A click there still ends the chain.
    pub(crate) fn click_joins(&self, at: P2) -> bool {
        let Some(&last) = self.corners.last() else { return false };
        self.tool == SketchTool::Line && matches!(self.arc_stage, ArcStage::Straight) && !self.segments.is_empty()
            && !self.near_last_click && distance(at, last) <= JOIN_DISTANCE
            && (self.joined_side().is_some() || self.placements.last().is_none_or(|&(p, placement)| p != at || placement.free))
    }

    /// The click of `click_joins`: the last corner goes on what lies at `at` (`placement`, and
    /// the part's `part` snaps), tied to it when the chain is added, and the chain ends there, as
    /// a double click ends it.
    pub(crate) fn join_last(&mut self, at: P2, placement: Placement, part: Vec<crate::part_sketch::Snap>) -> Effect {
        if self.joined_side().is_some() { return self.finish_path(None); }
        let last = self.corners.len() - 1;
        self.corners[last] = at;
        if let Some(Segment::Line { to } | Segment::Arc { to, .. }) = self.segments.last_mut() { *to = at; }
        let index = self.segments.len() - 1;
        if let Some((_, line)) = self.made.iter_mut().find(|(i, _)| *i == index) { line.to = at; }
        let i = self.placements.len().saturating_sub(1);
        if let Some(last) = self.placements.last_mut() { *last = (at, placement); }
        self.part_snaps.retain(|(k, _)| *k != i);
        self.part_snaps.extend(part.into_iter().map(|snap| (i, snap)));
        self.finish_path(None)
    }

    /// Whether the typed size's segment ends on the chain's first corner: Return or a click
    /// then closes the outline there (N-157, ruling 5).
    pub(crate) fn typed_closes(&self) -> bool {
        self.tool == SketchTool::Line && self.typed_next_makes()
            && matches!(self.shown_next(), Some(Next::Line(line)) if Some(&line.to) == self.corners.first())
    }

    /// The next segment as the cue shows it: by the field's text and Alt as they are now.
    pub(crate) fn shown_next(&self) -> Option<Next> {
        self.next_line(if self.takes_line_size() { &self.field } else { "" }, self.pointer_free)
    }
}

/// What a click says, and its cue before it, where the pointer has not left the place of the
/// chain's last click or rests on the last corner: it places nothing (N-149, rule 1).
pub(crate) const STAY: &str = "A click here places nothing: move the pointer farther from the corner, zoom in, or type a length";

/// How near a point must lie to the chain's last corner for a click on it to join the two
/// (N-157, ruling 4): a typed end computed by trigonometry lands within rounding of it.
const JOIN_DISTANCE: f64 = 1e-6;

/// The words of `STAY` after the count of corners, as the status counts them while a chain is
/// drawn ("2 corners. A click here places nothing: ...").
pub(crate) fn stay(corners: usize) -> String {
    format!("{corners} {}. {STAY}", if corners == 1 { "corner" } else { "corners" })
}

/// The words of an act the field's text refuses, said before it and by a click: the field's
/// own words, and that Escape takes the text back (N-148).
pub(crate) fn refused(why: &str) -> String {
    format!("{}. Escape empties the Size field", why.trim_end_matches('.'))
}

/// A shape the next act of a Rectangle, Centre Rectangle, Circle or Slot makes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shape {
    Outline(Outline),
    /// The two centres and the width.
    Slot(P2, P2, f64),
}

/// The words for a shape: what the status says of the next one.
pub(crate) fn shape_words(tool: SketchTool, shape: &Shape) -> String {
    let n = super::super::show_number;
    match (tool, shape) {
        (_, Shape::Slot(_, _, width)) => format!("Slot width {} mm", n(*width)),
        (_, Shape::Outline(Outline::Circle { radius, .. })) => format!("Circle diameter {} mm", n(2. * radius)),
        (SketchTool::CentreRectangle, Shape::Outline(Outline::Rect { size, .. })) => format!("Centre Rectangle {} x {} mm", n(size[0]), n(size[1])),
        (_, Shape::Outline(Outline::Rect { size, .. })) => format!("Rectangle {} x {} mm", n(size[0]), n(size[1])),
        (_, Shape::Outline(other)) => unreachable!("{other:?}"),
    }
}

/// Where a segment from `from` towards `p` ends once its direction holds.
/// Where a click at `pointer` puts a straight segment's end from the corner `from`, and the
/// direction it gets: within 2 degrees of an axis, that direction, its end on the axis through
/// the corner (the cue draws it so, and the click stores it so: N-157, ruling 2).
fn click_line(from: P2, pointer: P2, free: bool) -> (P2, Option<Axis>) {
    let axis = if free { None } else { relations::square(from, pointer) };
    (on_axis(from, pointer, axis), axis)
}

/// The axis through `from` that `p` lies within `within` of, the nearer of the two.
fn near_axis(from: P2, p: P2, within: f64) -> Option<Axis> {
    let (dx, dy) = ((p[0] - from[0]).abs(), (p[1] - from[1]).abs());
    if dy <= within && dx > dy { Some(Axis::Horizontal) } else if dx <= within && dy > dx { Some(Axis::Vertical) } else { None }
}

fn on_axis(from: P2, p: P2, axis: Option<Axis>) -> P2 {
    match axis {
        Some(Axis::Horizontal) => [p[0], from[1]],
        Some(Axis::Vertical) => [from[0], p[1]],
        None => p,
    }
}

/// A Line's Size field read as Return reads it: a positive length, and an angle if one is given.
pub(crate) fn read_line_size(text: &str) -> Result<(f64, Option<f64>), String> {
    let text = text.trim();
    let hint = "Enter a positive length, or a length and angle from the horizontal axis, such as 20 45";
    // A tight signed second value is a heading (20 -45). Spaced operators
    // keep their usual meaning in a single length expression (20 - 5).
    let signed_second = text.split_whitespace().skip(1)
        .any(|word| word.starts_with(['-', '+']) && word.len() > 1);
    let scalar = read_value(text, Quantity::Length);
    let pair = || crate::field_number::read_pair(text, Quantity::Length, Quantity::Angle, hint);
    let size = if scalar.is_err() || text.contains(',') || signed_second {
        pair().map(|[l, a]| (l, Some(a.rem_euclid(360.))))
            .or_else(|why| scalar.map(|l| (l, None)).map_err(|e| e.explain(text, || why)))
    } else {
        scalar.map(|l| (l, None)).map_err(|e| e.explain(text, || hint.into()))
    };
    match size {
        Ok((l, a)) if l > 0. => Ok((l, a)),
        Ok(_) => Err(hint.into()),
        Err(why) => Err(why),
    }
}

/// The words for a segment: what the status says of the next one.
pub(crate) fn words(line: &NextLine, corners: usize) -> String {
    let n = super::super::show_number;
    let noun = if corners == 1 { "corner" } else { "corners" };
    let length = n(distance(line.from, line.to));
    match line.axis {
        Some(Axis::Horizontal) => format!("Segment {length} mm, horizontal, {corners} {noun}"),
        Some(Axis::Vertical) => format!("Segment {length} mm, vertical, {corners} {noun}"),
        None if line.to == line.from => format!("Segment 0 mm, {corners} {noun}"),
        // A close left unsquared: never as nothing, never as the axis (N-172, 2).
        None if line.unsquared.is_some() => format!("Segment {length} mm{}, {corners} {noun}",
            relations::unsquared_words(line.to, line.from, line.unsquared.unwrap(), relations::Said::Cue)),
        None => {
            let angle = (line.to[1] - line.from[1]).atan2(line.to[0] - line.from[0]).to_degrees();
            format!("Segment {length} mm at {}, {corners} {noun}", relations::degrees_words(angle))
        }
    }
}
