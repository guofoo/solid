//! A settled preview carries the reason that exact evaluation stopped.
//! Keep the preview allocation for replacement, including when a caller still holds it.
use crate::{BuildError, Mesh};
use std::sync::{Arc, OnceLock};

pub(crate) const TIMEOUT: &str = "the exact build timed out";
pub(crate) const FORCED: &str = "mesh-only mode is selected";

pub(crate) fn unsupported(reason: impl std::fmt::Display) -> BuildError {
    BuildError::new(format!("approximate: {reason}"))
}

pub(crate) fn checked_error(error: &BuildError) -> Arc<str> {
    let message = error.message.as_str();
    if let Some(plain) = message.strip_prefix("approximate: ") {
        return plain.into();
    }
    if let Some(reason) = message.strip_prefix("shell: ") {
        if let Some((wall, _)) = reason.strip_prefix("a wall of ").and_then(|s| s.split_once(" could not be made in this part (the kernel's inward offset failed:")) {
            return format!("the exact kernel could not offset the shell walls inward by {wall}").into();
        }
        if reason.starts_with("a wall of ") && !reason.contains("the kernel's shell could not be measured:") {
            return reason.into();
        }
    }
    let text = message.to_ascii_lowercase();
    if text.contains("triangle budget") {
        "the exact surface needs too many triangles"
    } else if text.contains("finish") || text.contains("fillet") || text.contains("chamfer") {
        "the exact finish could not be verified. Try a smaller size"
    } else if text.contains("tessell") || text.contains("triangles") || text.contains("facet") {
        "the exact surface failed its triangle check"
    } else if text.contains("volume") || text.contains("mass properties") {
        "the exact volume could not be verified"
    } else if text.contains("shell") || text.contains("offset") {
        "the exact shell could not be verified. Try a thinner wall"
    } else {
        "the exact kernel could not verify this shape"
    }
    .into()
}

impl Mesh {
    /// Plain words for the properties panel. A pending preview may have no reason yet.
    pub fn approximation_reason(&self) -> Option<&str> {
        self.approximation.get().map(Arc::as_ref)
    }
}

pub(crate) fn settled(mesh: Arc<Mesh>, reason: Arc<str>) -> Arc<Mesh> {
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
        let first = settled(mesh, "the exact surface failed its triangle check".into());
        let retry = settled(first.clone(), TIMEOUT.into());
        assert_eq!(
            first.approximation_reason(),
            Some("the exact surface failed its triangle check")
        );
        assert_eq!(retry.approximation_reason(), Some(TIMEOUT));
    }
}
