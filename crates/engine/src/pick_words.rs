//! One vocabulary for a pick on a built body and for its document reference.
use crate::{PartDetails, PickName, SurfaceName};

/// Writes the closed list of kinds once: the enum and [`RepeatKind::ALL`] are made from the same
/// list, so a kind added to one is in the other (copysay1: the list is closed by the compiler).
macro_rules! repeat_kinds {
    ($(#[$meta:meta])* pub enum $name:ident { $($(#[$doc:meta])* $kind:ident,)* }) => {
        $(#[$meta])*
        pub enum $name { $($(#[$doc])* $kind,)* }
        impl $name {
            /// Every kind, for tables that must meet each one: made from the enum's own list.
            pub const ALL: [$name; [$(stringify!($kind)),*].len()] = [$($name::$kind),*];
        }
    };
}

repeat_kinds! {
    /// What kind of repeat an instance in a name belongs to (N-367): one closed list. The document
    /// makes it from a feature's kind in one place (`solid_model::Kind::repeat_kind`, a match with no
    /// default arm, so a new kind of feature does not compile until it says what it is); the
    /// committed recipe's tags, a preview's tag and the words all read that one value. Where an
    /// instance stands is one match over this list ([`RepeatKind::place`]); every sentence's words
    /// for it are made from that ([`Place`]).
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
}

/// Where an instance stands in its repeat, as a person counts it (N-367, copysay1): made by the
/// one match ([`RepeatKind::place`]) and nowhere else. The law: a number here is one the window
/// shows under the same name, or one a person would count on the part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// A repeat's original position: the seed itself.
    Seed,
    /// A copy counted along its row or around its circle, the original counting as 1: the
    /// panel's "Copy 3".
    Counted(u32),
    /// A copy of a pattern in two directions, by the panel's row and column.
    Grid { row: u32, column: u32 },
    /// A Mirror's one copy.
    Mirrored,
    /// A bore at a sketch's point, by the point's id: Edit Sketch's "Point 4".
    Point(u32),
    /// A copy no arm proves a number for.
    Uncounted,
}

impl RepeatKind {
    /// Where the instance at `slot` (as a name keeps it: a pattern's slot, a Mirror's 1, a sketch's
    /// point id) stands: the one match, with no default arm.
    pub fn place(self, slot: u32) -> Place {
        let (row, column) = crate::grid_place(slot);
        match self {
            // A sketch's point ids start at 1: a bore is always at a point.
            RepeatKind::SketchPoints => Place::Point(slot),
            // Slot 0 of every repeat is its original (a Mirror kept whole holds it at 0).
            _ if slot == 0 => Place::Seed,
            // No arm proves a number for this repeat: said without one (rule 3 of N-367).
            RepeatKind::Uncounted => Place::Uncounted,
            // A Mirror makes one copy (N-294): no number.
            RepeatKind::Mirror => Place::Mirrored,
            // A Linear Pattern in one direction: the copy's place along its row, the original
            // counting as copy 1, which is what a person counts along the row and what the
            // pattern's panel calls it ("Copy 3"); a row holds at most 200.
            RepeatKind::LinearRow if row == 0 => Place::Counted(column + 1),
            // A Linear Pattern's copy past its first row, in a pattern of two directions or of one
            // that has since lost its second (the copy is then gone, N-359): its row and column, in
            // the panel's words ("The copy in row 2, column 2"), never the slot.
            RepeatKind::LinearRow | RepeatKind::LinearGrid => Place::Grid { row: row + 1, column: column + 1 },
            // A Circular Pattern: the copy's turn from the original, counting the original as copy
            // 1, as the panel names a copy ("Copy 3"); a count is 2 to 200, so a slot past that is
            // none a person can count, and is said without a number.
            RepeatKind::Circular if slot < crate::GRID_STRIDE => Place::Counted(slot + 1),
            RepeatKind::Circular => Place::Uncounted,
        }
    }
}

impl Place {
    /// The instance as a sentence's subject: "Copy 2", "The copy in row 2, column 1," (the
    /// panel's words, a comma closing the place before the verb), "The mirrored copy", "The hole
    /// at Point 4" (the Hole's own notice), "The seed position", "A copy".
    pub fn subject(self) -> String {
        match self {
            Place::Seed => "The seed position".into(),
            Place::Counted(n) => format!("Copy {n}"),
            Place::Grid { row, column } => format!("The copy in row {row}, column {column},"),
            Place::Mirrored => "The mirrored copy".into(),
            Place::Point(p) => format!("The hole at Point {p}"),
            Place::Uncounted => "A copy".into(),
        }
    }

    /// The instance inside a sentence: "copy 2", "the copy in row 2, column 1", "the mirrored
    /// copy", "the hole at Point 4"; the original by the name of the seed it is (`seed`), and a
    /// copy with no number as "a copy of" the seed.
    pub fn inside(self, seed: &str) -> String {
        match self {
            Place::Seed => seed.into(),
            Place::Counted(n) => format!("copy {n}"),
            Place::Grid { row, column } => format!("the copy in row {row}, column {column}"),
            Place::Mirrored => "the mirrored copy".into(),
            Place::Point(p) => format!("the hole at Point {p}"),
            Place::Uncounted => format!("a copy of {seed}"),
        }
    }

    /// The instance with the name of the repeat it is in (`label`): "copy 3 of Circular Pattern
    /// 1", "the copy in row 2, column 2 of Linear Pattern 1", "the copy of Mirror 1", "a copy of
    /// Extrude 3", "the hole of Hole 1 at Point 4"; the original by that name alone.
    fn of(self, label: &str) -> String {
        match self {
            Place::Seed => label.into(),
            Place::Uncounted => format!("a copy of {label}"),
            Place::Mirrored => format!("the copy of {label}"),
            Place::Counted(n) => format!("copy {n} of {label}"),
            Place::Grid { row, column } => format!("the copy in row {row}, column {column} of {label}"),
            Place::Point(p) => format!("the hole of {label} at Point {p}"),
        }
    }

    /// The instance within a pick's words, after its owner's name: ", " and [`Place::of`], or
    /// " at Point 4" for a bore of the owner's own Hole (`own`), which stays the bore's when
    /// another point is deleted or added, as the name does. The original is the owner's name alone.
    fn in_pick(self, label: &str, own: bool) -> String {
        match self {
            Place::Seed => String::new(),
            Place::Point(p) if own => format!(" at Point {p}"),
            _ => format!(", {}", self.of(label)),
        }
    }
}

/// An entry of a Hole's row as its notices name it (copysay1): the seed it is a drill of, and
/// where it stands in each row it lies in, with that row's name, from the Hole outward (its
/// sketch's point first where it has one, then each repeat, the row whose notice it is last).
/// Made from the same match as a pick's words ([`RepeatKind::place`]).
#[derive(Clone, Debug, PartialEq)]
pub struct EntryName {
    seed: String,
    places: Vec<(Place, String)>,
}

impl EntryName {
    /// `seed` is the Hole's name; `steps` are each row's name and the entry's slot in it, from
    /// the Hole outward.
    pub fn new(seed: &str, steps: impl IntoIterator<Item = (RepeatName, u32)>) -> Self {
        Self { seed: seed.into(), places: steps.into_iter().map(|(row, slot)| (row.kind.place(slot), row.label)).collect() }
    }

    /// The bore inside the row's own copy, as a pick's words name it: the seed's name, at its
    /// point where it has one, then each inner repeat's copy by that repeat's name ("Hole 1 at
    /// Point 4 in copy 2 of Linear Pattern 1"); the original of an inner repeat adds nothing.
    fn bore(&self, inner: &[(Place, String)]) -> String {
        let mut text = self.seed.clone();
        for (place, label) in inner {
            match place {
                Place::Point(_) => text.push_str(&place.in_pick(label, true)),
                Place::Seed => {}
                _ => { text.push_str(" in "); text.push_str(&place.of(label)); }
            }
        }
        text
    }

    /// The entry as the subject of its row's notice: the copy alone where the row is one repeat of
    /// one drill ("Copy 2", "The mirrored copy"), the bore alone where it is a Hole's own row
    /// ("The hole at Point 5") or stands at the row's original, else the row's copy first and then
    /// the bore in it ("At the copy in row 1, column 2, Hole 1 at Point 4").
    pub fn subject(&self) -> String {
        match self.places.as_slice() {
            [] => self.seed.clone(),
            [(one, _)] => one.subject(),
            [inner @ .., (Place::Seed, _)] => self.bore(inner),
            [inner @ .., (outer, _)] => format!("At {}, {}", outer.inside(&self.seed), self.bore(inner)),
        }
    }

    /// The entry inside a sentence, where it is the other one a notice names: "Hole 1", "copy 2",
    /// "the copy in row 2, column 1", "the hole at Point 4", "Hole 1 at Point 4 in the copy in row
    /// 2, column 1", and the seed's own bore by its pick's words, "Hole 1 at Point 4".
    pub fn inside(&self) -> String {
        match self.places.as_slice() {
            [] => self.seed.clone(),
            [(one, _)] => one.inside(&self.seed),
            [inner @ .., (Place::Seed, _)] => self.bore(inner),
            [inner @ .., (outer, _)] => format!("{} in {}", self.bore(inner), outer.inside(&self.seed)),
        }
    }
}

/// A repeat as its copies are named: its name and its kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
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

/// The words for one instance in a pick's words (N-367): where it stands, by the one match
/// ([`RepeatKind::place`]). `own`: the instance is of the feature whose face it is (a Hole's bore
/// at one of its own points). A slot of 0 never comes here: it is a pattern's original, left out
/// with the name's plain words, and a sketch's point ids start at 1.
fn instance_words(kind: RepeatKind, slot: u32, label: &str, own: bool) -> String {
    kind.place(slot).in_pick(label, own)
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
