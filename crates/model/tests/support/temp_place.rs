//! A test's own place in the temporary directory (AGENTS.md: anything a test shares with the
//! rest of the machine is private to that test). This is the one place where test code names
//! the temporary directory; `app/src/tests/temp_places.rs` fails when any other does. Each crate
//! that needs it compiles this same file as a module of its own (`#[path = ...] mod temp_place;`),
//! so the behaviour is the same everywhere.
//!
//! A `TempPlace` is a folder that did not exist before and is this test's alone. A name that is
//! already there (a folder left by an earlier run whose process id has come round again, or a
//! test of this process with the same label) is passed over, never taken or emptied. The folder
//! is removed when the `TempPlace` is dropped, also when the test fails and unwinds. A test that
//! needs a file path takes one inside the folder: `place.join("part.solid")`.

#![allow(dead_code)]

use std::io::ErrorKind;
use std::ops::Deref;
use std::path::{Path, PathBuf};

pub struct TempPlace(PathBuf);

impl TempPlace {
    /// A new, empty folder of this test's own in the system's temporary directory, named
    /// `solid-<label>-<process id>-<n>` with the first `n` whose name is free.
    pub fn new(label: &str) -> TempPlace {
        TempPlace::inside(&std::env::temp_dir(), label)
    }

    /// The same, inside `parent`.
    pub fn inside(parent: &Path, label: &str) -> TempPlace {
        for n in 0..100_000u32 {
            let path = parent.join(format!("solid-{label}-{}-{n}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return TempPlace(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot make the test's folder {}: {error}", path.display()),
            }
        }
        panic!("every name for a test's folder {label} in {} is taken", parent.display());
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Deref for TempPlace {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TempPlace {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<std::ffi::OsStr> for TempPlace {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.0.as_os_str()
    }
}

impl Drop for TempPlace {
    fn drop(&mut self) {
        // A test may have removed its folder itself; a failure to remove must not turn an
        // unwinding test into an abort.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
