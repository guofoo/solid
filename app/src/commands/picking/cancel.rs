use super::*;

impl FeaturePicker {
    pub(crate) fn cancellation(self) -> String {
        if self == Self::Hole { return "Hole tool closed. Click a part or sketch to select it.".into(); }
        format!("{} cancelled", self.name())
    }

    pub(crate) fn name(self) -> String {
        match self {
            Self::Finish(Finish::SketchOnFace) => "Sketch on Face".into(),
            Self::Finish(tool) => format!("{tool:?}"),
            Self::Sections(tool) => format!("{tool:?}"),
            Self::Pattern(PatternTool::Linear) => "Linear Pattern".into(),
            Self::Pattern(PatternTool::Circular) => "Circular Pattern".into(),
            Self::Pattern(PatternTool::Mirror) => "Mirror".into(),
            Self::Hole => "Hole".into(),
            Self::Rib => "Rib".into(),
            Self::Cut => "Extrude Cut".into(),
            Self::Revolve => "Revolve".into(),
            Self::RevolveCut => "Revolve Cut".into(),
        }
    }
}
