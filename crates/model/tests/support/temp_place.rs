//! A test's own place in the temporary directory (AGENTS.md: anything a test shares with the
//! rest of the machine is private to that test). This is the one place where test code names
//! the temporary directory; `app/src/tests/temp_places.rs` fails when any other does. Each crate
//! that needs it compiles this same file as a module of its own (`#[path = ...] mod temp_place;`),
//! so the behaviour is the same everywhere.
//!
//! A `TempPlace` is a folder that did not exist before and is this test's alone. Its name is
//! `solid-<label>-<process id>-<n>`, where `n` comes from a counter of this process that only
//! goes up: no place is made at a path this process has handed out before, even after that
//! folder was removed by hand. A name that is already there (a folder left by an earlier run
//! whose process id has come round again) is passed over, never taken or emptied. A test that
//! needs a file path takes one inside the folder: `place.join("part.solid")`.
//!
//! The folder is removed when the `TempPlace` is dropped, also when the test fails and unwinds,
//! but only while the path still names the folder it made: a name alone is not ownership. The
//! place keeps its folder open from the moment it made it. An open folder cannot be freed, so
//! its device and inode number cannot be given to another folder while the place lives; if the
//! path names a folder with that device and inode when the place is dropped, it is this folder,
//! and otherwise (removed, replaced by another folder or a link) the place leaves it alone.
//! A place is removed only by the process that made it: it keeps that process's id, and a
//! place dropped in any other process is left alone. A child made by `fork` inherits the place
//! and its open folder, so the folder's identity alone would let the child remove its parent's
//! live folder; the child has another process id, so it does not. After an `exec` the place no
//! longer exists to be dropped, and its open folder was closed (Rust opens files close-on-exec).
//! A child that runs a test again (`run_test_in_child`) makes places of its own. A process that
//! ends with `process::exit` drops nothing: a child process that does so makes its places
//! inside its parent's (give it the parent's folder as its `TMPDIR`).

#![allow(dead_code)]

use std::io::ErrorKind;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub struct TempPlace {
    path: PathBuf,
    /// The folder, held open, so that its identity on disk stays its own while the place lives.
    held: std::fs::File,
    /// The process that made the place, the only one that removes it.
    maker: u32,
}

/// The number of the next place this process makes; it never goes back.
static NEXT: AtomicU64 = AtomicU64::new(0);

impl TempPlace {
    /// A new, empty folder of this test's own in the system's temporary directory.
    pub fn new(label: &str) -> TempPlace {
        TempPlace::inside(&std::env::temp_dir(), label)
    }

    /// The same, inside `parent`.
    pub fn inside(parent: &Path, label: &str) -> TempPlace {
        for _ in 0..100_000 {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!("solid-{label}-{}-{n}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => {
                    let held = std::fs::File::open(&path)
                        .unwrap_or_else(|error| panic!("cannot hold the test's folder {}: {error}", path.display()));
                    return TempPlace { path, held, maker: std::process::id() };
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot make the test's folder {}: {error}", path.display()),
            }
        }
        panic!("every name for a test's folder {label} in {} is taken", parent.display());
    }

    /// The number the next place of this process will be given, or a later one.
    pub fn next_number() -> u64 {
        NEXT.load(Ordering::Relaxed)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether this process made the place and the path still names the folder it made.
    pub fn is_still_its_own(&self) -> bool {
        if std::process::id() != self.maker { return false; }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let (Ok(made), Ok(there)) = (self.held.metadata(), std::fs::symlink_metadata(&self.path)) else {
                return false;
            };
            there.is_dir() && made.dev() == there.dev() && made.ino() == there.ino()
        }
        #[cfg(not(unix))]
        {
            // Without a folder's identity there is no telling: leave it.
            false
        }
    }
}

impl Deref for TempPlace {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for TempPlace {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<std::ffi::OsStr> for TempPlace {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.path.as_os_str()
    }
}

impl Drop for TempPlace {
    fn drop(&mut self) {
        // A test may have removed its folder itself; a failure to remove must not turn an
        // unwinding test into an abort.
        if self.is_still_its_own() {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}
