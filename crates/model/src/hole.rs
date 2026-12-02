//! Metric coarse screw presets. Dimensions are in mm; the sink angle is included.
pub use solid_engine::HoleShape;

#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Metric {
    pub name: &'static str,
    pub clearance: f64,
    pub bore: f64,
    pub bore_depth: f64,
    pub sink: f64,
    pub drill: f64,
}

// Columns, and the standard behind each:
// - screw designation, ISO 261 coarse thread;
// - clearance hole: ISO 273 medium series. M2 to M10 agree with the clearance
//   column printed in ISO 15065:2005, Table 1; M12 and the others have not been
//   checked against a standard;
// - counterbore diameter and depth (DIN 974-1 for ISO 4762 socket heads, depth
//   is head height plus a seating allowance): written from memory and NOT checked
//   against a standard;
// - countersink diameter, 90 degrees: ISO 15065:2005, Table 1 ("Countersinks for
//   countersunk head screws with head configuration in accordance with ISO 7721"),
//   the nominal diameter Dc (its minimum), for M2, M2.5, M3, M3.5, M4, M5, M6, M8
//   and M10. ISO 15065 lists no countersink for M2.2, M4.5, M5.5, M7, M9, M11 or
//   M12: those presets are workshop allowances, NOT from the standard;
// - tap drill (nominal minus ISO 261 coarse pitch, rounded to an available
//   drill): written from memory and NOT checked against a standard.
// No fit class is certified. Check the screw's own drawing before shop use.
// A file stores a hole's diameters, not only its size name, so changing a number
// here never changes a hole that a file already holds.
const DIMENSIONS: &[(&str, f64, f64, f64, f64, f64)] = &[
    ("M2", 2.4, 4.4, 2.4, 4.4, 1.6),
    ("M2.2", 2.6, 5., 2.6, 5., 1.75),
    ("M2.5", 2.9, 5.5, 2.9, 5.5, 2.05),
    ("M3", 3.4, 6., 3.4, 6.3, 2.5),
    ("M3.5", 3.9, 6.5, 3.9, 8.2, 2.9),
    ("M4", 4.5, 8., 4.4, 9.4, 3.3),
    ("M4.5", 5., 9., 4.9, 9.4, 3.7),
    ("M5", 5.5, 10., 5.4, 10.4, 4.2),
    ("M5.5", 6.2, 10.5, 6.1, 11.5, 4.6),
    ("M6", 6.6, 11., 6.8, 12.6, 5.),
    ("M7", 7.6, 13., 7.8, 14.4, 6.),
    ("M8", 9., 15., 8.6, 17.3, 6.8),
    ("M9", 10., 16., 9.6, 18.5, 7.75),
    ("M10", 11., 18., 10.8, 20., 8.5),
    ("M11", 12., 20., 11.8, 22.5, 9.5),
    ("M12", 13.5, 20., 12.8, 25., 10.2),
];

/// The sizes the Size list offers: ISO 262's first choice, then its second choice
/// (M3.5, M7). Every row of the table can still be named in a file or typed.
const OFFERED: &[&str] = &["M2", "M2.5", "M3", "M4", "M5", "M6", "M8", "M10", "M12", "M3.5", "M7"];

impl Metric {
    /// The sizes offered in the Size list, the sizes a designer uses first.
    pub fn names() -> impl Iterator<Item = &'static str> { OFFERED.iter().copied() }

    pub fn named(text: &str) -> Option<Self> {
        let &(name, clearance, bore, bore_depth, sink, drill) = DIMENSIONS
            .iter()
            .find(|row| row.0.eq_ignore_ascii_case(text.trim()))?;
        Some(Self {
            name,
            clearance,
            bore,
            bore_depth,
            sink,
            drill,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoleKind {
    Simple,
    Counterbore,
    Countersink,
    Tapped,
}

impl HoleKind {
    pub const ALL: [Self; 4] = [Self::Simple, Self::Counterbore, Self::Countersink, Self::Tapped];

    pub fn label(self) -> &'static str {
        match self {
            Self::Simple => "Simple",
            Self::Counterbore => "Counterbore",
            Self::Countersink => "Countersink",
            Self::Tapped => "Tapped",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter()
            .find(|kind| kind.label().eq_ignore_ascii_case(text.trim()))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HoleSpec {
    pub size: Option<Metric>,
    pub tapped: bool,
    pub shape: HoleShape,
}

impl HoleSpec {
    pub fn kind(self) -> HoleKind {
        match self.shape {
            HoleShape::Counterbore { .. } => HoleKind::Counterbore,
            HoleShape::Countersink { .. } => HoleKind::Countersink,
            HoleShape::Straight if self.tapped => HoleKind::Tapped,
            HoleShape::Straight => HoleKind::Simple,
        }
    }

    pub fn preset(kind: HoleKind, size: Metric) -> (Self, f64) {
        let shape = match kind {
            HoleKind::Counterbore => HoleShape::Counterbore {
                diameter: size.bore,
                depth: size.bore_depth,
            },
            HoleKind::Countersink => HoleShape::Countersink {
                diameter: size.sink,
                angle: 90.,
            },
            _ => HoleShape::Straight,
        };
        let tapped = kind == HoleKind::Tapped;
        (
            Self {
                size: Some(size),
                shape,
                tapped,
            },
            if tapped { size.drill } else { size.clearance },
        )
    }

    pub fn size_label(self, diameter: f64) -> String {
        let Some(size) = self.size else {
            return "custom".into();
        };
        if Self::preset(self.kind(), size) == (self, diameter) {
            size.name.into()
        } else {
            format!("{} custom", size.name)
        }
    }

    pub fn description(self, diameter: f64) -> String {
        format!(
            "{} {}",
            self.size_label(diameter),
            self.kind().label().to_lowercase()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metric_coarse_reference_rows() {
        for (name, expected) in [
            ("M3", [3.4, 6., 3.4, 6.3, 2.5]),
            ("M6", [6.6, 11., 6.8, 12.6, 5.]),
            ("M10", [11., 18., 10.8, 20., 8.5]),
        ] {
            let m = Metric::named(name).unwrap();
            assert_eq!([m.clearance, m.bore, m.bore_depth, m.sink, m.drill], expected);
        }
        assert!(Metric::named("M13").is_none());
    }

    #[test]
    fn countersinks_are_iso_15065_and_fit_their_screws() {
        // ISO 15065:2005, Table 1: Dc nominal (minimum), 90 degrees.
        for (name, clearance, sink) in [
            ("M2", 2.4, 4.4),
            ("M2.5", 2.9, 5.5),
            ("M3", 3.4, 6.3),
            ("M3.5", 3.9, 8.2),
            ("M4", 4.5, 9.4),
            ("M5", 5.5, 10.4),
            ("M6", 6.6, 12.6),
            ("M8", 9., 17.3),
            ("M10", 11., 20.),
        ] {
            let m = Metric::named(name).unwrap();
            assert_eq!((m.clearance, m.sink), (clearance, sink), "{name}");
            let (spec, drill) = HoleSpec::preset(HoleKind::Countersink, m);
            assert_eq!(drill, clearance, "{name}");
            assert_eq!(spec.shape, HoleShape::Countersink { diameter: sink, angle: 90. }, "{name}");
        }
        // Sizes the standard does not list keep their workshop presets.
        for (name, sink) in [("M2.2", 5.), ("M4.5", 9.4), ("M5.5", 11.5), ("M7", 14.4), ("M9", 18.5), ("M11", 22.5), ("M12", 25.)] {
            assert_eq!(Metric::named(name).unwrap().sink, sink, "{name}");
        }
        // The counterbore and tap-drill columns are untouched.
        let m4 = Metric::named("M4").unwrap();
        assert_eq!([m4.bore, m4.bore_depth, m4.drill], [8., 4.4, 3.3]);
    }

    #[test]
    fn the_size_list_offers_first_choice_sizes_first_and_every_row_can_still_be_named() {
        let offered: Vec<_> = Metric::names().collect();
        assert_eq!(&offered[..9], ["M2", "M2.5", "M3", "M4", "M5", "M6", "M8", "M10", "M12"]);
        for hidden in ["M2.2", "M4.5", "M5.5", "M9", "M11"] {
            assert!(!offered.contains(&hidden), "{hidden} is offered");
            assert_eq!(Metric::named(hidden).unwrap().name, hidden);
        }
        for name in &offered {
            assert!(Metric::named(name).is_some(), "{name} is offered but not in the table");
        }
        assert_eq!(Metric::named(" m4.5 ").unwrap().name, "M4.5");
    }
}
