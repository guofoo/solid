//! A settled preview carries the reason that exact evaluation stopped.
//! Keep the preview allocation for replacement, including when a caller still holds it.
use crate::{BuildError, Mesh};
use std::sync::{Arc, OnceLock};

pub(crate) const TIMEOUT: &str = "the exact build timed out";
pub(crate) const STUCK: &str = "the exact build did not finish in two minutes of processor time. \
    Suppress the last feature or make it simpler (fewer copies, a smaller fillet) to get an exact body";
pub(crate) const FORCED: &str = "mesh-only mode is selected";

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Approximation {
    General,
    CurvedRibContact,
    TriangleBudget,
    Triangles,
    Volume,
    Finish,
    Shell,
    TimedOut,
    /// The display build used its last allowance.
    Stuck,
    MeshOnly,
    Panicked,
    Explained(Arc<str>),
}

impl Approximation {
    pub(crate) fn reason(&self) -> &str {
        match self {
            Self::General => "the exact kernel could not verify this shape",
            Self::CurvedRibContact => "a curved Rib contact requires a tessellated section",
            Self::TriangleBudget => "the exact surface needs too many triangles",
            Self::Triangles => "the exact surface failed its triangle check",
            Self::Volume => "the exact volume could not be verified",
            Self::Finish => "the exact finish could not be verified. Try a smaller size",
            Self::Shell => "the exact shell could not be verified. Try a thinner wall",
            Self::TimedOut => TIMEOUT,
            Self::Stuck => STUCK,
            Self::MeshOnly => FORCED,
            Self::Panicked => "an internal error stopped the exact build",
            Self::Explained(reason) => reason,
        }
    }
}

impl From<Approximation> for BuildError {
    fn from(cause: Approximation) -> Self {
        Self::refused(format!("approximate: {}", cause.reason()), cause)
    }
}

pub(crate) fn unsupported(reason: impl std::fmt::Display) -> BuildError {
    let reason: Arc<str> = reason.to_string().into();
    Approximation::Explained(reason).into()
}

pub(crate) fn checked_error(error: &BuildError) -> Approximation {
    match &error.kind {
        crate::BuildErrorKind::Refused(reason) => reason.clone(),
        _ => Approximation::General,
    }
}

impl Mesh {
    /// Plain words for the properties panel. A pending preview may have no reason yet.
    pub fn approximation_reason(&self) -> Option<&str> {
        self.approximation.get().map(Approximation::reason)
    }

    pub(crate) fn exact_build_timed_out(&self) -> bool {
        matches!(self.approximation.get(), Some(Approximation::TimedOut))
    }
}

pub(crate) fn settled(mesh: Arc<Mesh>, reason: Approximation) -> Arc<Mesh> {
    if mesh.approximation.get_or_init(|| reason.clone()) == &reason {
        return mesh;
    }
    // Different recipes can share a mesh cache key. Preserve a previously
    // published body's reason when a retry or another recipe gets a different answer.
    let mut copy = (*mesh).clone();
    copy.approximation = OnceLock::from(reason);
    Arc::new(copy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, MeshEngine, Solid};

    #[test]
    fn an_unclassified_backend_error_does_not_take_its_kind_from_its_words() {
        let error = BuildError::new("A feature named fillet volume triangle budget failed.");
        assert_eq!(checked_error(&error).reason(), "the exact kernel could not verify this shape");
    }

    #[test]
    fn a_ball_that_exceeds_the_triangle_budget_explains_its_approximation() {
        let mesh = MeshEngine::new()
            .build(&Solid::Sphere { radius: 10000. })
            .unwrap();
        assert!(!mesh.exact);
        assert_eq!(
            mesh.approximation_reason(),
            Some("the exact surface needs too many triangles")
        );
    }

    #[test]
    fn a_shared_preview_keeps_its_own_reason_when_another_attempt_times_out() {
        let mesh = MeshEngine::mesh_only()
            .build(&Solid::Box { size: [2.; 3] })
            .unwrap();
        let first = settled(mesh, Approximation::Triangles);
        let retry = settled(first.clone(), Approximation::TimedOut);
        assert_eq!(
            first.approximation_reason(),
            Some("the exact surface failed its triangle check")
        );
        assert_eq!(retry.approximation_reason(), Some(TIMEOUT));
    }
}
