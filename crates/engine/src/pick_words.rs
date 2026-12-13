//! One vocabulary for a pick on a built body and for its document reference.
use crate::{PartDetails, PickName, SurfaceName};

/// A repeat as its copies are named (N-294): a Mirror makes one copy, and it is "the copy of
/// Mirror 1", with no number; a pattern numbers its copies, the original counting as copy 1:
/// "copy 3 of Linear Pattern 1".
#[derive(Clone, Debug, PartialEq)]
pub struct RepeatName {
    pub label: String,
    /// The repeat makes one copy (a Mirror).
    pub one_copy: bool,
}

impl From<String> for RepeatName {
    fn from(label: String) -> Self { Self { label, one_copy: false } }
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
            let RepeatName { label, one_copy } = repeat.into();
            if one_copy { text.push_str(&format!(", the copy of {label}")); }
            else { text.push_str(&format!(", copy {copy} of {label}")); }
        }
    }
    text
}

impl PartDetails<'_> {
    /// `one_copy` tells a repeat that makes one copy (a Mirror; N-294).
    pub fn origin_words<'a>(&self, mut name: impl FnMut(u64) -> Option<&'a str>, mut one_copy: impl FnMut(u64) -> bool) -> Option<String> {
        let [a, b] = self.makers?;
        let [Some(first), Some(second)] = [name(a), name(b)] else { return None };
        Some(if a == b {
            let repeat = |id| name(id).map(|label| RepeatName { label: label.to_owned(), one_copy: one_copy(id) });
            format!("of {}", copy_label(first, self.copies.iter().copied(), repeat))
        } else {
            format!("between {first} and {second}")
        })
    }
}
