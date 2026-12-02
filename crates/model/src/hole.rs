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

// Columns: screw designation, ISO 273 normal clearance, DIN 974-1
// counterbore diameter for ISO 4762 socket heads, head height plus seating
// allowance, DIN 74 countersink for 90-degree flat heads, cutting tap drill
// (nominal minus ISO 261 coarse pitch, rounded to an available drill).
// Seats for non-preferred screw diameters are workshop allowances. Verify
// the actual screw drawing when these sizes are used; no fit class is certified.
const DIMENSIONS: &[(&str, f64, f64, f64, f64, f64)] = &[
    ("M2", 2.4, 4.4, 2.4, 4.7, 1.6),
    ("M2.2", 2.6, 5., 2.6, 5., 1.75),
    ("M2.5", 2.9, 5.5, 2.9, 5.6, 2.05),
    ("M3", 3.4, 6., 3.4, 6.3, 2.5),
    ("M3.5", 3.9, 6.5, 3.9, 7.3, 2.9),
    ("M4", 4.5, 8., 4.4, 8.3, 3.3),
    ("M4.5", 5., 9., 4.9, 9.4, 3.7),
    ("M5", 5.5, 10., 5.4, 10.4, 4.2),
    ("M5.5", 6.2, 10.5, 6.1, 11.5, 4.6),
    ("M6", 6.6, 11., 6.8, 12.4, 5.),
    ("M7", 7.6, 13., 7.8, 14.4, 6.),
    ("M8", 9., 15., 8.6, 16.5, 6.8),
    ("M9", 10., 16., 9.6, 18.5, 7.75),
    ("M10", 11., 18., 10.8, 20.5, 8.5),
    ("M11", 12., 20., 11.8, 22.5, 9.5),
    ("M12", 13.5, 20., 12.8, 25., 10.2),
];

impl Metric {
    pub fn names() -> impl Iterator<Item = &'static str> { DIMENSIONS.iter().map(|row| row.0) }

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
            ("M6", [6.6, 11., 6.8, 12.4, 5.]),
            ("M10", [11., 18., 10.8, 20.5, 8.5]),
        ] {
            let m = Metric::named(name).unwrap();
            assert_eq!([m.clearance, m.bore, m.bore_depth, m.sink, m.drill], expected);
        }
        assert!(Metric::named("M13").is_none());
    }
}
