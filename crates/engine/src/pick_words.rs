//! One vocabulary for a pick on a built body and for its document reference.
use crate::{PartDetails, PickName, SurfaceName};

/// A repeat as its copies are named (N-294): a Mirror makes one copy, and it is "the copy of
/// Mirror 1", with no number; a pattern numbers its copies, the original counting as copy 1:
/// "copy 3 of Linear Pattern 1"; a pattern in two directions says where the copy stands, in
/// the words of its own panel: "the copy in row 2, column 2 of Linear Pattern 1" (N-349). The
/// words come from the copy's own slot, never from what the pattern is now: a Linear Pattern's
/// copy past its first row is in a row and a column whether the pattern has its second
/// direction now or not (N-359).
#[derive(Clone, Debug, PartialEq)]
pub struct RepeatName {
    pub label: String,
    /// The repeat makes one copy (a Mirror).
    pub one_copy: bool,
    /// The repeat lays its copies out in rows and columns now (a Linear Pattern in two
    /// directions): a copy's slot is its place in the grid ([`crate::grid_place`]).
    pub grid: bool,
    /// The repeat is a Linear Pattern: a slot past its first row is a place in a grid, said
    /// as one also when the pattern has only one direction now (the copy is then gone).
    pub linear: bool,
}

impl From<String> for RepeatName {
    fn from(label: String) -> Self { Self { label, one_copy: false, grid: false, linear: false } }
}

impl From<&str> for RepeatName {
    fn from(label: &str) -> Self { label.to_owned().into() }
}

pub struct FaceWords {
    owner: String,
    role: String,
    curve: Option<String>,
}

impl FaceWords {
    /// `up` is the outward normal's component along the document's vertical axis.
    pub fn new<S: Into<RepeatName>>(
        face: &SurfaceName,
        owner: &str,
        curve: Option<String>,
        up: Option<f64>,
        repeat_label: impl FnMut(u64) -> Option<S>,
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

pub(crate) fn copy_label<S: Into<RepeatName>>(
    owner: &str,
    copies: impl IntoIterator<Item = (u64, u32)>,
    mut name: impl FnMut(u64) -> Option<S>,
) -> String {
    let mut text = owner.to_owned();
    for (repeat, copy) in copies {
        if let Some(repeat) = name(repeat) {
            let RepeatName { label, one_copy, grid, linear } = repeat.into();
            // `copy` counts the original as copy 1: its slot is one less.
            let (row, column) = crate::grid_place(copy.saturating_sub(1));
            if one_copy { text.push_str(&format!(", the copy of {label}")); }
            else if grid || (linear && row > 0) {
                text.push_str(&format!(", the copy in row {}, column {} of {label}", row + 1, column + 1));
            }
            else { text.push_str(&format!(", copy {copy} of {label}")); }
        }
    }
    text
}

impl PartDetails<'_> {
    /// `repeat` tells how a repeat names its copies (N-294, N-349).
    pub fn origin_words<'a>(&self, mut name: impl FnMut(u64) -> Option<&'a str>, repeat: impl FnMut(u64) -> Option<RepeatName>) -> Option<String> {
        let [a, b] = self.makers?;
        let [Some(first), Some(second)] = [name(a), name(b)] else { return None };
        Some(if a == b {
            format!("of {}", copy_label(first, self.copies.iter().copied(), repeat))
        } else {
            format!("between {first} and {second}")
        })
    }
}
