//! Windows in the same registry cooperate even if their recovery settings differ.
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(crate) struct Registry {
    path: PathBuf,
    #[cfg(test)]
    _owner: Option<std::sync::Arc<crate::working_files::tests::Temp>>,
}

impl std::ops::Deref for Registry {
    type Target = Path;
    fn deref(&self) -> &Path { &self.path }
}

impl Registry {
    fn configured() -> Self {
        let path = std::env::var_os("SOLID_LOCK_DIR").filter(|v| !v.is_empty()).map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("solid-open-documents"));
        Self { path, #[cfg(test)] _owner: None }
    }

    #[cfg(not(test))]
    pub(crate) fn current() -> Self { Self::configured() }

    // Select the directory on the test thread, then carry it to each file worker.
    // No test changes the environment of other threads in this process.
    #[cfg(test)]
    pub(crate) fn current() -> Self {
        TEST_REGISTRY.with(|cell| cell.get_or_init(|| {
            let temp = std::sync::Arc::new(crate::working_files::tests::Temp::new());
            Self { path: temp.join("leases"), _owner: Some(temp) }
        }).clone())
    }

    // A child explicitly started to act as another window of this test.
    #[cfg(test)]
    pub(super) fn use_parent_directory() {
        assert!(std::env::var_os("SOLID_LOCK_DIR").is_some_and(|v| !v.is_empty()));
        TEST_REGISTRY.with(|cell| assert!(cell.set(Self::configured()).is_ok()));
    }
}

#[cfg(test)]
thread_local! { static TEST_REGISTRY: std::cell::OnceCell<Registry> = const { std::cell::OnceCell::new() }; }
