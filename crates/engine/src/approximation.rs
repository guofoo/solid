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
    FinishDetail(Arc<str>),
    Shell,
    TimedOut,
    Watchdog,
    /// The display build used its last allowance.
    Stuck,
    MeshOnly,
    Panicked,
    WorkerStart,
    WorkerStopped(Arc<str>),
    Explained(Arc<str>),
}

impl Approximation {
    /// Why an exact build was given up for time, in a row's words; None when it was not.
    pub(crate) fn given_up(&self) -> Option<&'static str> {
        match self {
            Self::TimedOut | Self::Stuck => Some("out of CPU time"),
            Self::Watchdog => Some("stopped by the watchdog"),
            _ => None,
        }
    }

    /// Whether the exact build ended because its worker could not start or stopped:
    /// Rebuild tries again (workersay1). Kept separate from [`Self::given_up`] so time
    /// limits and worker failures stay distinct.
    pub(crate) fn worker_failed(&self) -> bool {
        matches!(self, Self::WorkerStart | Self::WorkerStopped(_))
    }

    // Keep the split exhaustive. A test measuring a final body cannot use a preview
    // left by an interrupted or disabled build, even if the number happens to match.
    fn exact_build_failure(&self) -> Option<&str> {
        match self {
            Self::TimedOut | Self::Stuck | Self::Watchdog | Self::Panicked
            | Self::WorkerStart | Self::WorkerStopped(_) | Self::MeshOnly => Some(self.reason()),
            Self::General | Self::CurvedRibContact | Self::TriangleBudget | Self::Triangles
            | Self::Volume | Self::Finish | Self::FinishDetail(_) | Self::Shell | Self::Explained(_) => None,
        }
    }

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
            Self::Watchdog => "the exact build stopped at its elapsed time limit. Choose Rebuild in the row's menu (right button) to try again",
            Self::Stuck => STUCK,
            Self::MeshOnly => FORCED,
            Self::Panicked => "an internal error stopped the exact build",
            Self::WorkerStart => "the exact worker could not start",
            Self::WorkerStopped(reason) | Self::Explained(reason) | Self::FinishDetail(reason) => reason,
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

/// Both evaluators refused the finish. Prefer the failure on the exact trimmed faces.
pub(crate) fn finish_error(error: BuildError, reason: Option<&Approximation>) -> BuildError {
    match (&error.kind, reason) {
        (crate::BuildErrorKind::MeshFinish, Some(Approximation::FinishDetail(detail))) => BuildError::new(detail.as_ref()),
        (_, Some(reason)) if reason.exact_build_failure().is_some() => BuildError {
            exact_failure: Some(Box::new(reason.clone())),
            ..error
        },
        _ => error,
    }
}

pub(crate) fn checked_error(error: &BuildError) -> Approximation {
    match &error.kind {
        crate::BuildErrorKind::Refused(reason) => reason.clone(),
        _ => Approximation::General,
    }
}

impl BuildError {
    /// Like [`Mesh::exact_build_failure`] when there was no preview body.
    pub fn exact_build_failure(&self) -> Option<&str> {
        match (&self.exact_failure, &self.kind) {
            (Some(reason), _) => reason.exact_build_failure(),
            (_, crate::BuildErrorKind::Refused(reason)) => reason.exact_build_failure(),
            _ => None,
        }
    }
}

impl Mesh {
    /// On a final body, why exact evaluation failed or was disabled independently
    /// of the shape. A geometric approximation, like an exact body, returns None.
    pub fn exact_build_failure(&self) -> Option<&str> {
        self.approximation.get().and_then(Approximation::exact_build_failure)
    }

    /// Plain words for the properties panel. A pending preview may have no reason yet.
    pub fn approximation_reason(&self) -> Option<&str> {
        self.approximation.get().map(Approximation::reason)
    }

    /// Why the exact build of this body was given up for time (out of CPU, or stopped by
    /// the watchdog): Rebuild may finish it (N-088). None when it was not given up.
    pub fn exact_given_up(&self) -> Option<&'static str> {
        self.approximation.get().and_then(Approximation::given_up)
    }

    /// Whether the exact build of this body ended because its worker could not start or
    /// stopped: Rebuild may finish it (workersay1).
    pub fn exact_worker_failed(&self) -> bool {
        self.approximation.get().is_some_and(Approximation::worker_failed)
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

    #[test]
    fn exact_worker_failed_is_true_for_worker_failures_only_and_given_up_is_unchanged() {
        use Approximation::*;
        let all = [
            General,
            CurvedRibContact,
            TriangleBudget,
            Triangles,
            Volume,
            Finish,
            FinishDetail("detail".into()),
            Shell,
            TimedOut,
            Watchdog,
            Stuck,
            MeshOnly,
            Panicked,
            WorkerStart,
            WorkerStopped("The display refinement worker panicked".into()),
            Explained("explained".into()),
        ];
        for cause in &all {
            // Exhaustive check so a newly added variant must be classified here too.
            let (want_worker, want_time) = match cause {
                WorkerStart | WorkerStopped(_) => (true, false),
                TimedOut | Watchdog | Stuck => (false, true),
                General | CurvedRibContact | TriangleBudget | Triangles | Volume | Finish
                | FinishDetail(_) | Shell | MeshOnly | Panicked | Explained(_) => (false, false),
            };
            assert_eq!(cause.worker_failed(), want_worker, "{cause:?}");
            assert_eq!(cause.given_up().is_some(), want_time, "{cause:?}");
            let error: BuildError = cause.clone().into();
            assert_eq!(error.gave_up_for_time(), want_time, "{cause:?}");
        }
        let exact = MeshEngine::new().build(&Solid::Box { size: [2.; 3] }).unwrap();
        assert!(!exact.exact_worker_failed());
        assert_eq!(exact.exact_given_up(), None);
        let preview = MeshEngine::mesh_only().build(&Solid::Box { size: [2.; 3] }).unwrap();
        let ws = settled(preview.clone(), WorkerStart);
        assert!(ws.exact_worker_failed() && ws.exact_given_up().is_none());
        let wp = settled(preview, WorkerStopped("The display refinement worker panicked".into()));
        assert!(wp.exact_worker_failed() && wp.exact_given_up().is_none());
    }
}
