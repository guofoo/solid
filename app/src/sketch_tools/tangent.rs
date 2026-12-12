//! A tangent arc has one placement, its end. The point on the arc belongs
//! to the construction, never to the snap and placement history.
use super::*;

#[cfg(test)]
thread_local! {
    pub(super) static NO_LIMIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl Drawing {
    pub(crate) fn arc_in_sketch(&mut self, sketch: &solid_model::Sketch) {
        self.arc();
        if self.tangent_armed() {
            self.previous_numbers = sketch.last_line_and_arc_numbers();
        }
    }

    pub(crate) fn tangent_armed(&self) -> bool {
        matches!(self.arc_stage, ArcStage::Tangent)
    }

    pub(super) fn is_tangent_arc(&self, i: usize) -> bool {
        // When the arc closes the outline it is in the effect, outside the draft.
        (i == self.segments.len() && self.tangent_armed()) || self.tangent_arcs.binary_search(&i).is_ok()
    }

    pub(crate) fn take_arc_receipt(&mut self) -> Option<String> {
        self.arc_receipt.take()
    }

    fn preceding_side(&self) -> String {
        let (lines, arcs) = self.previous_numbers;
        let n = self.segments.iter().filter(|s| matches!(s, Segment::Line { .. })).count();
        match self.segments.last().unwrap() {
            Segment::Line { .. } => format!("Line {}", lines as usize + n),
            Segment::Arc { .. } => format!("Arc {}", arcs as usize + self.segments.len() - n),
        }
    }

    pub(crate) fn refuses_arc_end(&self) -> bool {
        self.tangent_armed() && self.pointer.is_some_and(|p| self.tangent_to(p).is_err())
    }

    pub(super) fn tangent_cue(&self) -> String {
        let cue = format!("Arc tangent to {}: click its end", self.preceding_side());
        let Some(to) = self.pointer else { return cue };
        match self.tangent_to(to) {
            Err(why) => why,
            Ok((arc, _)) if to == self.corners[0] => match self.closed_with_arc(arc).validate() {
                Ok(()) => format!("{cue} to close the outline"),
                Err(error) => error.message,
            },
            Ok(_) => cue,
        }
    }

    fn tangent_to(&self, to: P2) -> Result<(Segment, f64), String> {
        let i = self.segments.len();
        let (a, from) = (self.corners[i - 1], self.corners[i]);
        if to != self.corners[0] && to != from && self.corners.contains(&to) {
            return Err("That corner is already in this chain".into());
        }
        let v = match self.segments[i - 1] {
            Segment::Line { .. } => [from[0] - a[0], from[1] - a[1]],
            Segment::Arc { through, .. } => {
                let (c, cw) = solid_engine::arc_center(a, through, from).map_err(|e| e.message)?;
                let s = if cw { -1. } else { 1. };
                [s * (c[1] - from[1]), s * (from[0] - c[0])]
            }
        };
        let (through, radius) = through_point(from, v, to, self.radius_limit(i - 1, v))?;
        Ok((Segment::Arc { through, to }, radius))
    }

    /// N-216. As the end approaches the tangent line the Tangent row grows
    /// like R/L and the independent part of the direction shrinks like L/R.
    /// At the solver's relative rank cutoff the direction trial sees no
    /// freedom taken and drops the earlier Horizontal or Vertical. Predict
    /// that loss without a trial solve on hover.
    fn radius_limit(&self, side: usize, tangent: P2) -> f64 {
        #[cfg(test)]
        if NO_LIMIT.get() { return f64::INFINITY; }
        const RANK_CUT: f64 = 1e-9;
        // Measured at L = 3, 30 and 300 mm. With a Length and a fixed start
        // the limiting pivot ratio is (L/R)² / √2. Use that bound for a
        // sized line even if the start can move.
        let sized = self.made.last().is_some_and(|(k, line)| *k == side && line.length.is_some());
        let cut = if sized { RANK_CUT * std::f64::consts::SQRT_2 } else { RANK_CUT };
        let limit = tangent[0].hypot(tangent[1]) / cut.sqrt();

        // A typed heading also has to hold against a fixed datum of span D.
        // At angle scale 2R the largest pivot is 2√2 R hypot(1/D, 1/L)
        // and the remaining datum pivot is D/R.
        if let Some((0, line)) = self.made.first() {
            if let (Some(l), Some(_), None) = (line.length, line.angle, line.axis) {
                let [a, b] = solid_model::SketchDatum::HorizontalAxis.line().unwrap();
                let d = distance(a, b);
                let scale = 2. * std::f64::consts::SQRT_2 * d.recip().hypot(l.recip());
                return limit.min((d / (RANK_CUT * scale)).sqrt());
            }
        }
        limit
    }

    fn closed_with_arc(&self, arc: Segment) -> Outline {
        let mut segments = self.segments.clone();
        segments.push(arc);
        Outline::Path { start: self.corners[0], segments }
    }

    pub(super) fn place_tangent(&mut self, to: P2) -> Effect {
        let (arc, radius) = match self.tangent_to(to) {
            Ok(pair) => pair,
            Err(why) => return Effect::Say(why),
        };
        let words = format!(
            "Arc radius {} mm, joined and tangent to {}",
            crate::fields::show_number(radius),
            self.preceding_side()
        );
        if to == self.corners[0] {
            let effect = self.complete(self.closed_with_arc(arc));
            if let Some(draft) = &mut self.completed {
                draft.arc_receipt = Some(words);
            }
            return effect;
        }
        self.arc_receipt = Some(words);
        self.tangent_arcs.push(self.segments.len());
        self.segments.push(arc);
        self.corners.push(to);
        self.arc_stage = ArcStage::Straight;
        self.clicked_at(to);
        Effect::Preview
    }
}

/// In the frame of the incoming unit tangent, the chord (x,y) of length d
/// makes angle t with the tangent. The arc turns 2t. Its midpoint is offset
/// from the chord midpoint by d/2 tan(t/2), to the outside of the turn.
/// Use the conjugate for x < 0 to retain the long arc behind the start.
fn through_point(from: P2, v: P2, to: P2, limit: f64) -> Result<(P2, f64), String> {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let d = dx.hypot(dy);
    if d < solid_engine::SMALLEST_LENGTH {
        return Err("No tangent arc here. Choose a different end".into());
    }
    let len = v[0].hypot(v[1]);
    let x = (v[0] * dx + v[1] * dy) / len;
    let y = (v[0] * dy - v[1] * dx) / len;
    if y.abs() <= 32. * f64::EPSILON * d {
        return Err(if x > 0. {
            "No arc here. The tangent goes straight ahead. Choose an end off the line"
        } else {
            "No arc here. The end is directly behind the start. Choose an end off the line"
        }
        .into());
    }
    let k = if x < 0. { (d - x) / y } else { y / (d + x) };
    let through = [from[0] + (dx + k * dy) / 2., from[1] + (dy - k * dx) / 2.];
    let bad = || "No tangent arc here. Choose an end farther from the tangent line".to_string();
    let (center, clockwise) = solid_engine::arc_center(from, through, to).map_err(|_| bad())?;
    let r = d * d / (2. * y);
    let expected = [from[0] - v[1] / len * r, from[1] + v[0] / len * r];
    if r.abs() >= limit
        || r.abs() < solid_engine::SMALLEST_LENGTH
        || clockwise != (y < 0.)
        || !r.is_finite()
        || distance(expected, center) > solid_engine::SMALLEST_LENGTH
        || solid_engine::check_coordinate(center).is_err()
        || solid_engine::check_coordinate(through).is_err()
    {
        return Err(bad());
    }
    Ok((through, distance(from, center)))
}
