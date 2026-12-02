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

