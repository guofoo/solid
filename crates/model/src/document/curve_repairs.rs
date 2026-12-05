//! What repairs a sketch's lost curve where the person is (delete4, ruling 2).
//!
//! A curve brought in from a part's edge is lost when that edge is gone. The sketch's toolbar
//! offers Release Reference and Replace Reference only in a sketch on a face; Delete of the lost
//! curve works in every sketch. Every sentence that tells a person how to repair a lost curve is
//! built from [`Document::lost_curve_repairs`], never written beside it, so it names no button
//! that is not there.
use super::{Document, ItemId};

/// One repair of a lost curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CurveRepair {
    /// Release Reference: the curve stays, as a sketch curve of its own.
    Release,
    /// Replace Reference: the curve follows a new edge.
    Replace,
    /// Delete: the curve goes.
    Delete,
}

impl CurveRepair {
    /// What to do, after "click the lost curve".
    fn words(self) -> &'static str {
        match self {
            Self::Release => "press Release Reference to keep it as a sketch curve",
            Self::Replace => "Shift-click a new edge and press Replace Reference",
            Self::Delete => "press Delete to remove it",
        }
    }
}

impl Document {
    /// The repairs of a lost curve that this sketch offers when it is edited: Release Reference
    /// and Replace Reference in a sketch on a face, where its toolbar has them; Delete of the
    /// lost curve in every sketch.
    pub fn lost_curve_repairs(&self, sketch: ItemId) -> Vec<CurveRepair> {
        let on_face = self.sketch_attachment(sketch).is_some();
        let mut repairs = Vec::new();
        if on_face { repairs.extend([CurveRepair::Release, CurveRepair::Replace]); }
        repairs.push(CurveRepair::Delete);
        repairs
    }

    /// "click the lost curve, then press Release Reference ..., Shift-click ... or press Delete
    /// to remove it": the repairs this sketch offers, in words.
    pub fn lost_curve_order(&self, sketch: ItemId) -> String {
        let words: Vec<_> = self.lost_curve_repairs(sketch).into_iter().map(CurveRepair::words).collect();
        let choices = match words.as_slice() {
            [one] => (*one).to_owned(),
            [rest @ .., last] => format!("{}, or {last}", rest.join(", ")),
            [] => unreachable!("Delete is offered in every sketch"),
        };
        format!("click the lost curve, then {choices}")
    }
}
