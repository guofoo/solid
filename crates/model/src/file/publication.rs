use super::{FileVersion, WriteMode};
use std::{fs, io, path::Path};

/// Takes ownership of the staged file. An unexpected displaced version must
/// survive even if another writer changes the destination again during recovery.
pub fn publish_checked(stage: &Path, dest: &Path, previous: Option<&FileVersion>,
    is_new: impl Fn(&Path) -> bool, swap: impl Fn(&Path, &Path) -> io::Result<()>) -> io::Result<()> {
    let changed = || io::Error::new(io::ErrorKind::AlreadyExists, "Destination changed on disk");
    let discard_stage = || { let _ = fs::remove_file(stage); };
    let Some(previous) = previous else {
        let result = WriteMode::CreateNew.publish(stage, dest);
        if let Err(error) = result {
            discard_stage();
            return Err(error);
        }
        return Ok(());
    };
    if !previous.matches(dest) {
        discard_stage();
        return Err(changed());
    }
    if let Err(e) = swap(stage, dest) {
        discard_stage();
        if !previous.matches(dest) { return Err(changed()); }
        return Err(e);
    }
    if previous.matches(stage) {
        discard_stage();
        return Ok(());
    }
    // An independent writer won the race between comparison and exchange.
    // Restore that version. If yet another write intervened, keep it too.
    if swap(stage, dest).is_ok() && is_new(stage) {
        discard_stage();
        Err(changed())
    } else {
        Err(io::Error::other(format!("Destination changed on disk. A competing file was kept at {}", stage.display())))
    }
}

/// The chosen output, its resolved directory entry, and the version approved for replacement.
pub struct CheckedOutput {
    path: std::path::PathBuf,
    target: std::path::PathBuf,
    previous: Option<FileVersion>,
    mode: WriteMode,
}

impl WriteMode {
    pub fn check_output(self, path: &Path, check: impl Fn(&Path, Option<&FileVersion>) -> Result<(), String>)
        -> Result<CheckedOutput, String> {
        let failed = |error| format!("Could not write {}: {error}", path.display());
        let target = self.destination(path).map_err(failed)?;
        let previous = if self == Self::Replace { FileVersion::read_existing(&target).map_err(failed)? } else { None };
        check(path, previous.as_ref())?;
        if target != path { check(&target, previous.as_ref())?; }
        Ok(CheckedOutput { path: path.to_owned(), target, previous, mode: self })
    }
}

impl CheckedOutput {
    pub fn path(&self) -> &Path { &self.path }

    pub fn write(&self, bytes: &[u8], exchange: impl Fn(&Path, &Path) -> io::Result<()>) -> Result<(), String> {
        let failed = |why: String| format!("Could not write {}: {why}", self.path.display());
        self.mode.stage_file(&self.target, bytes, failed, |stage, dest, bytes, meta| {
            if !self.mode.destination(&self.path).is_ok_and(|now| now == self.target) {
                let _ = fs::remove_file(stage);
                return Err(failed("Destination changed on disk".into()));
            }
            if self.mode == WriteMode::CreateNew { return self.mode.publish_output(stage, dest, failed); }
            let is_new = |path: &Path| {
                #[cfg(unix)] use std::os::unix::fs::MetadataExt;
                FileVersion::matches_bytes(path, bytes, #[cfg(unix)] (meta.dev(), meta.ino()))
            };
            publish_checked(stage, dest, self.previous.as_ref(), is_new, exchange)
                .map_err(|error| failed(error.to_string()))
        })
    }
}
