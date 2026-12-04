//! A point placed on a curve is tied to it (N-093). The document decides where the point goes
//! and which curves it is tied to (`Document::sketch_place_on`, N-095); the window asks for the
//! hover and the click, lights what it was told and names it.
use solid_engine::P2;
pub use solid_model::{PlacedOn as OnCurve, SketchTie as Tie};

/// The words for the status: "on Line 3", "on the centreline Line 1", "on the Horizontal axis".
fn words_of(doc: &solid_model::Document, id: solid_model::ItemId, on: &OnCurve) -> String {
    words(doc, id, on)
}

pub fn words(doc: &solid_model::Document, id: solid_model::ItemId, on: &OnCurve) -> String {
    doc.sketch_tie_words(id, on).unwrap_or_default()
}

impl crate::State {
    /// Let go a dragged point over curves (N-093): the document moves it and ties it there
    /// only if it moved and reached the place (N-095). The words are written once the sketch is
    /// as it will be saved, so the count of freedom is the count after the tie.
    pub(crate) fn drop_point_on(&mut self, on: OnCurve) -> Option<String> {
        use solid_model::Dropped;
        let e = self.editor.as_mut()?;
        let Some(crate::dimensions::Drag::Point(d)) = e.drag.take() else { return None };
        let id = e.id;
        let name = crate::features::sketch(&self.doc, id)?.point_name(d.point);
        let free = self.doc.sketch_state(id).is_some_and(|s| s.free_points.contains(&d.point));
        let ties = on.ties.clone();
        let drop = |doc: &mut solid_model::Document| if free {
            doc.sketch_drop_point(id, d.point, d.target, &ties)
        } else {
            Ok(Dropped::Unmoved)
        };
        let result = match self.display_pose(id) {
            Some(pose) => self.doc.edit_on_part(id, Some(&pose), drop),
            None => drop(&mut self.doc),
        };
        let message = match result {
            Err(reason) => reason,
            Ok(Dropped::Unmoved) if !free => format!("{name} is fully constrained"),
            Ok(Dropped::Unmoved) => "Point unchanged".into(),
            Ok(Dropped::Moved { reached, tied, refused }) => {
                let at = crate::features::sketch(&self.doc, id).and_then(|s| crate::dimensions::lookup(&s.points, d.point)).unwrap_or(d.target);
                let n = crate::show_number;
                let mut words = format!("{name} at ({}, {})", n(at[0]), n(at[1]));
                if !reached { words.push_str(", as far as the constraints allow"); }
                if tied > 0 { words.push_str(&format!(", {}", words_of(&self.doc, id, &on))); }
                if let Some(reason) = refused {
                    words.push_str(&format!(". The point is not tied to the curve it was dropped on: {}", reason.trim_end_matches('.')));
                }
                words
            }
        };
        Some(crate::dimensions::with_state(&self.doc, id, message))
    }

    /// The tie a dragged point would get where it is let go (N-093), with `raw` the pointer
    /// and `grid` the place the grid snap gives it.
    pub(crate) fn on_curve_for_drag(&self, raw: P2, grid: P2, reach: f64, snap: solid_viewport::Snap) -> Option<OnCurve> {
        if snap == solid_viewport::Snap::Free { return None; }
        let e = self.editor.as_ref()?;
        let Some(crate::dimensions::Drag::Point(d)) = &e.drag else { return None };
        let pose = self.display_pose(e.id);
        let grid = if snap == solid_viewport::Snap::Grid { grid } else { raw.map(f64::round) };
        self.doc.sketch_place_on(e.id, pose.as_deref(), raw, grid, reach, Some(d.point))
    }

    /// The tie the active tool's next click would make at `raw` (the pointer on the plane),
    /// `grid` (where the grid snap puts it) within `reach`; none when the click does not place
    /// a point, lands on a point, or is placed free.
    ///
    /// The view's own snap counts only as far as this: Alt places the point free, and a point
    /// that is not yet in the document (a corner of the chain being drawn) is the view's. Every
    /// other click, on the grid or on a point of the sketch, is decided by the document, which
    /// ranks every kind of target by its distance from the pointer (N-095).
    pub(crate) fn on_curve_at(&self, raw: P2, grid: P2, reach: f64, snap: solid_viewport::Snap) -> Option<OnCurve> {
        let e = self.editor.as_ref()?;
        if !e.drawing.next_click_places_point() || !self.document_decides(e.id, snap, grid) { return None; }
        let pose = self.display_pose(e.id);
        let grid = if snap == solid_viewport::Snap::Grid { grid } else { raw.map(f64::round) };
        let (_, edges) = self.part_sketches.get(&e.id).map(|s| s.part_edges()).unwrap_or_default();
        self.doc.sketch_place_on_part(e.id, pose.as_deref(), &edges, raw, grid, reach, None)
    }

    /// The part's snaps for the edges among the ties of `on` (as `on_curve_at` numbered them).
    pub(crate) fn part_snaps(&self, on: &OnCurve) -> Vec<crate::part_sketch::Snap> {
        let Some(support) = self.editor.as_ref().and_then(|e| self.part_sketches.get(&e.id)) else { return Vec::new() };
        let (index, _) = support.part_edges();
        on.ties.iter().filter_map(|t| match *t {
            Tie::Edge(i, anchor) => support.snap_at(*index.get(i)?, anchor, on.at),
            _ => None,
        }).collect()
    }

    /// Whether a click with this snap is the document's to decide: on the grid, or on a point
    /// the view found that is a point of the sketch or its origin.
    fn document_decides(&self, id: solid_model::ItemId, snap: solid_viewport::Snap, at: P2) -> bool {
        match snap {
            solid_viewport::Snap::Grid => true,
            solid_viewport::Snap::Free => false,
            // Every point the view snaps to but a corner of the chain being drawn, which is not
            // in the document yet: the sketch's points, the origin, the part's corners.
            solid_viewport::Snap::Point(_) => {
                let _ = id;
                !self.editor.as_ref().is_some_and(|e| e.drawing.is_corner(at))
            }
        }
    }
}

#[cfg(test)]
mod tests;
