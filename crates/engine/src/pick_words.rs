//! One vocabulary for a pick on a built body and for its document reference.
use crate::{PartDetails, PickName, SurfaceName};

/// What kind of repeat an instance in a name belongs to (N-367): one closed list. The document
/// makes it from a feature's kind in one place (`solid_model::Kind::repeat_kind`, a match with no
/// default arm, so a new kind of feature does not compile until it says what it is); the
/// committed recipe's tags, a preview's tag and the words all read that one value. The words for
/// an instance are one match over this list ([`instance_words`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RepeatKind {
    /// A feature that makes no copies, or a tag the document did not make (an engine test's, a
    /// sub-build's). No arm proves a number for it: a copy of it is said without one.
    Uncounted,
    /// A Mirror: one copy.
    Mirror,
    /// A Linear Pattern in one direction.
    LinearRow,
    /// A Linear Pattern in two directions.
    LinearGrid,
    /// A Circular Pattern.
    Circular,
    /// A Hole at the points of a sketch: an instance is the id of the point the bore is at.
    SketchPoints,
}

impl RepeatKind {
    /// Every kind, for tables that must meet each one.
    pub const ALL: [RepeatKind; 6] = [RepeatKind::Uncounted, RepeatKind::Mirror, RepeatKind::LinearRow,
        RepeatKind::LinearGrid, RepeatKind::Circular, RepeatKind::SketchPoints];
}

/// A repeat as its copies are named: its name and its kind.
#[derive(Clone, Debug, PartialEq)]
pub struct RepeatName {
    pub label: String,
    pub kind: RepeatKind,
}

pub struct FaceWords {
    owner: String,
    role: String,
    curve: Option<String>,
}

impl FaceWords {
    /// `up` is the outward normal's component along the document's vertical axis.
    pub fn new(
        face: &SurfaceName,
        owner: &str,
        curve: Option<String>,
        up: Option<f64>,
        repeat_label: impl FnMut(u64) -> Option<RepeatName>,
    ) -> Self {
        let role = match (face.role.as_str(), up) {
            ("top" | "bottom", Some(y)) if y > 1. - 1e-7 => "top",
            ("top" | "bottom", Some(y)) if y < -1. + 1e-7 => "bottom",
            ("top", Some(_)) => "end",
            ("bottom", Some(_)) => "start",
            (role, _) => role,
        };
        Self {
            owner: face.copy_label(owner, repeat_label),
            role: role.into(),
            curve,
        }
    }

    fn full(&self) -> String {
        let mut text = format!("the {} of {}", self.role, self.owner);
        if let Some(curve) = &self.curve {
            text.push_str(&format!(" along {curve}"));
        }
        text
    }

    fn short(&self) -> &str {
        self.curve.as_deref().unwrap_or(&self.role)
    }
}

impl PickName {
    pub fn words(
        &self,
        face: impl FnMut(&SurfaceName, Option<&str>) -> Option<FaceWords>,
    ) -> Option<String> {
        let border = self.ends.first().map(Vec::as_slice).unwrap_or_default();
        let side = self.piece_beside.and_then(|index| border.get(index));
        self.words_at_border(side.map(std::slice::from_ref).unwrap_or(border), face)
    }

    pub(crate) fn words_at_border(
        &self,
        border: &[SurfaceName],
        mut face: impl FnMut(&SurfaceName, Option<&str>) -> Option<FaceWords>,
    ) -> Option<String> {
        let mut words = self
            .faces
            .iter()
            .enumerate()
            .map(|(i, f)| face(f, self.curve_labels.get(i).and_then(Option::as_deref)))
            .collect::<Option<Vec<_>>>()?;
        if self.corner_first().is_some() {
            for f in self.ends.iter().flatten() {
                words.push(face(f, None)?);
            }
            let labels = words.iter().map(FaceWords::full).collect::<Vec<_>>();
            return Some(format!("the corner where {} meet", labels.join(", ")));
        }
        match words.as_slice() {
            [one] if !border.is_empty() => {
                let sides = border.iter().filter_map(|f| face(f, None)).map(|w| w.full()).collect::<Vec<_>>();
                if sides.is_empty() { Some(one.full()) }
                else { Some(format!("{}, the piece beside {}", one.full(), sides.join(" and "))) }
            }
            [one] => Some(one.full()),
            [a, b] if self.faces[0].item == self.faces[1].item => {
                Some(format!("{} edge ({} / {})", a.owner, a.short(), b.short()))
            }
            [a, b] => Some(format!(
                "edge at {} {} / {} {}",
                a.owner,
                a.short(),
                b.owner,
                b.short()
            )),
            _ => None,
        }
    }
}

/// `owner` followed by the words for each instance it lies in, innermost first: "Hole 1, copy 3
/// of Circular Pattern 1", "Hole 1 at Point 4, the copy of Mirror 1". `slots` are (repeat item,
/// slot) as the name keeps them ([`SurfaceName::slots`](crate::SurfaceName::slots)).
pub(crate) fn copy_label(
    owner_item: u64,
    owner: &str,
    slots: impl IntoIterator<Item = (u64, u32)>,
    mut name: impl FnMut(u64) -> Option<RepeatName>,
) -> String {
    let mut text = owner.to_owned();
    for (repeat, slot) in slots {
        if let Some(RepeatName { label, kind }) = name(repeat) {
            text.push_str(&instance_words(kind, slot, &label, repeat == owner_item));
        }
    }
    text
}

/// The words for one instance (N-367): the one match over the closed list, with no default arm.
/// The law: a number in these words is one the window shows under the same name, or one a person
/// would count on the part. `own`: the instance is of the feature whose face it is (a Hole's bore
/// at one of its own points). A slot of 0 never comes here: it is a pattern's original, left out
/// with the name's plain words, and a sketch's point ids start at 1.
fn instance_words(kind: RepeatKind, slot: u32, label: &str, own: bool) -> String {
    let (row, column) = crate::grid_place(slot);
    match kind {
        // No arm proves a number for this repeat: said without one (rule 3 of N-367).
        RepeatKind::Uncounted => format!(", a copy of {label}"),
        // A Mirror makes one copy (N-294): "the copy of Mirror 1", no number.
        RepeatKind::Mirror => format!(", the copy of {label}"),
        // A Linear Pattern in one direction: the copy's place along its row, the original
        // counting as copy 1, which is what a person counts along the row and what the
        // pattern's panel calls it ("Copy 3"); a row holds at most 200.
        RepeatKind::LinearRow if row == 0 => format!(", copy {} of {label}", column + 1),
        // A Linear Pattern's copy past its first row, in a pattern of two directions or of one
        // that has since lost its second (the copy is then gone, N-359): its row and column, in
        // the panel's words ("The copy in row 2, column 2"), never the slot.
        RepeatKind::LinearRow | RepeatKind::LinearGrid => format!(", the copy in row {}, column {} of {label}", row + 1, column + 1),
        // A Circular Pattern: the copy's turn from the original, counting the original as copy
        // 1, as the panel names a copy ("Copy 3"); a count is 2 to 200, so a slot past that is
        // none a person can count, and is said without a number.
        RepeatKind::Circular if slot < crate::GRID_STRIDE => format!(", copy {} of {label}", slot + 1),
        RepeatKind::Circular => format!(", a copy of {label}"),
        // A Hole at a sketch's points: the slot is the point's id, the number the window shows
        // for that point: Edit Sketch's "Selected Point 4" and "Point on: Point 4, …", and the
        // Hole's own notice, "The hole at Point 4 lands off the part". It stays the bore's when
        // another point is deleted or added, as the name does.
        RepeatKind::SketchPoints if own => format!(" at Point {slot}"),
        RepeatKind::SketchPoints => format!(", the hole of {label} at Point {slot}"),
    }
}

impl PartDetails<'_> {
    /// `repeat` tells how a repeat names its copies (N-367).
    pub fn origin_words<'a>(&self, mut name: impl FnMut(u64) -> Option<&'a str>, repeat: impl FnMut(u64) -> Option<RepeatName>) -> Option<String> {
        let [a, b] = self.makers?;
        let [Some(first), Some(second)] = [name(a), name(b)] else { return None };
        Some(if a == b {
            format!("of {}", copy_label(a, first, self.copies.iter().copied(), repeat))
        } else {
            format!("between {first} and {second}")
        })
    }
}
