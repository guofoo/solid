//! One vocabulary for a pick on a built body and for its document reference.
use crate::{PartDetails, PickName, SurfaceName};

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
        repeat_label: impl FnMut(u64) -> Option<String>,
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
    /// Render a saved pick against the current document, keeping its last description when an owner is gone.
    pub fn saved_words(
        &self,
        face: impl FnMut(&SurfaceName, Option<&str>) -> Option<FaceWords>,
    ) -> String {
        self.words(face).unwrap_or_else(|| {
            if self.description.ends_with(" (owner removed)") { self.description.clone() }
            else { format!("{} (owner removed)", self.description) }
        })
    }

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

pub(crate) fn copy_label<S: AsRef<str>>(
    owner: &str,
    copies: impl IntoIterator<Item = (u64, u32)>,
    mut name: impl FnMut(u64) -> Option<S>,
) -> String {
    let mut text = owner.to_owned();
    for (repeat, copy) in copies {
        if let Some(repeat) = name(repeat) {
            text.push_str(&format!(", copy {copy} of {}", repeat.as_ref()));
        }
    }
    text
}

impl PartDetails<'_> {
    pub fn origin_words<'a>(&self, mut name: impl FnMut(u64) -> Option<&'a str>) -> Option<String> {
        let [a, b] = self.makers?;
        let [Some(first), Some(second)] = [name(a), name(b)] else { return None };
        Some(if a == b {
            format!("of {}", copy_label(first, self.copies.iter().copied(), name))
        } else {
            format!("between {first} and {second}")
        })
    }
}
