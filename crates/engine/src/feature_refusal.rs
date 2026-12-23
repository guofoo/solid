//! Invalid feature geometry, shared by preview, exact evaluation and History.
use crate::{BuildError, BuildErrorKind};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum FeatureRefusal {
    ShellCovered,
    FinishWidth,
    CountersinkAngle,
    RecessDiameter,
    RecessDepth,
    CountersinkOpensIntoFace,
    RibEndsDoNotEnclose,
    RibCrossesMaterial,
    RibOpenSide,
    RibThickness,
    RibOpenChain,
    RibStraightLines,
    RibZeroLength,
    RibPlaneMissesStock,
    RibWallsChange,
    RibFirstEndOpen,
    RibLastEndOpen,
}

impl FeatureRefusal {
    pub fn message(self) -> &'static str {
        match self {
            Self::ShellCovered => "A picked face is still covered. Try a thinner wall or choose another opening.",
            Self::FinishWidth => "The finish needs more room on the adjoining face.",
            Self::CountersinkAngle => "The countersink included angle must be between 0 and 180 degrees.",
            Self::RecessDiameter => "The recess diameter must be larger than the drill diameter.",
            Self::RecessDepth => "The recess needs a positive depth within the drilled hole.",
            Self::CountersinkOpensIntoFace => "The countersink opens into the supporting face at this angle.",
            Self::RibEndsDoNotEnclose => "Rib is open: the two ends do not bound a space against the same section of the part.",
            Self::RibCrossesMaterial => "The Rib line crosses material between its ends.",
            Self::RibOpenSide => "Rib is open on this side: the line and the part do not enclose a space.",
            Self::RibThickness => "Rib thickness must be positive.",
            Self::RibOpenChain => "Rib needs one open line or one connected chain of lines.",
            Self::RibStraightLines => "Rib needs straight sketch lines.",
            Self::RibZeroLength => "A Rib line has zero length.",
            Self::RibPlaneMissesStock => "The Rib sketch plane does not pass through the part.",
            Self::RibWallsChange => "The supporting walls change across the Rib thickness.",
            Self::RibFirstEndOpen => "Rib is open at its first end: the line does not reach the part.",
            Self::RibLastEndOpen => "Rib is open at its last end: the line does not reach the part.",
        }
    }
}

impl From<FeatureRefusal> for BuildError {
    fn from(cause: FeatureRefusal) -> Self {
        Self {
            kind: BuildErrorKind::InvalidFeature(cause),
            ..Self::new(cause.message())
        }
    }
}
