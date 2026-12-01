//! Conditional publication for ordinary Save. Save As has an explicit destination.
use solid_model::{FileVersion, WriteMode};
use std::{fs, io, path::Path};

fn appeared(name: &str) -> String {
    format!("{name} appeared on disk after this document was started. Use Save As to choose a name")
}

fn changed(name: &str) -> String {
    format!("{name} changed on disk since this document was opened or saved. Use Save As to choose a name")
}

pub(super) fn check(path: &Path, name: &str, previous: Option<&FileVersion>) -> Result<(), String> {
    match previous {
        Some(version) if !path.canonicalize().is_ok_and(|target| version.matches(&target)) => Err(changed(name)),
        None if path.symlink_metadata().is_ok() => Err(appeared(name)),
        _ => Ok(()),
    }
}

// Exchange keeps the displaced entry until we have checked exactly which file
// the kernel replaced. A read followed by an unconditional rename loses that race.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) fn exchange(a: &Path, b: &Path) -> io::Result<()> {
    use std::{ffi::{c_char, c_int, CString}, os::unix::ffi::OsStrExt};
    let a = CString::new(a.as_os_str().as_bytes())?;
    let b = CString::new(b.as_os_str().as_bytes())?;
    #[cfg(target_os = "macos")]
    unsafe extern "C" { fn renamex_np(a: *const c_char, b: *const c_char, flags: u32) -> c_int; }
    #[cfg(target_os = "linux")]
    unsafe extern "C" { fn renameat2(fd1: c_int, a: *const c_char, fd2: c_int, b: *const c_char, flags: u32) -> c_int; }
    // Both NUL-terminated paths remain live throughout the call. RENAME_SWAP on
    // Darwin and RENAME_EXCHANGE on Linux are both 2; AT_FDCWD on Linux is -100.
    #[cfg(target_os = "macos")]
    let result = unsafe { renamex_np(a.as_ptr(), b.as_ptr(), 2) };
    #[cfg(target_os = "linux")]
    let result = unsafe { renameat2(-100, a.as_ptr(), -100, b.as_ptr(), 2) };
    if result == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) fn exchange(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "atomic file exchange unavailable"))
}

/// Takes ownership of the staged file. An unexpected displaced version must
/// survive even if another writer changes the destination again during recovery.
pub(super) fn publish(stage: &Path, dest: &Path, name: &str, previous: Option<&FileVersion>,
    new: &FileVersion, swap: impl Fn(&Path, &Path) -> io::Result<()>) -> Result<(), String> {
    let discard_stage = || { let _ = fs::remove_file(stage); };
    let Some(previous) = previous else {
        let result = WriteMode::CreateNew.publish(stage, dest);
        if let Err(error) = result {
            discard_stage();
            if error.kind() == io::ErrorKind::AlreadyExists {
                return Err(appeared(name));
            }
            return Err(format!("Could not save \"{name}\". {error}"));
        }
        return Ok(());
    };
    if !previous.matches(dest) {
        discard_stage();
        return Err(changed(name));
    }
    if let Err(e) = swap(stage, dest) {
        discard_stage();
        if !previous.matches(dest) { return Err(changed(name)); }
        return Err(format!("Could not safely replace {name}: {e}. Use Save As to choose a name"));
    }
    if previous.matches(stage) {
        discard_stage();
        return Ok(());
    }
    // An independent writer won the race between comparison and exchange.
    // Restore that version. If yet another write intervened, keep it too.
    if swap(stage, dest).is_ok() && new.matches(stage) {
        discard_stage();
        Err(changed(name))
    } else {
        Err(format!("{}. A competing file was kept at {}", changed(name), stage.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_model::{Document, ShapeKind};
    use std::sync::{Arc, Barrier};

    #[test]
    fn an_external_replacement_at_the_exchange_is_restored() {
        let folder = std::env::temp_dir().join(format!("solid-swap-race-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let path = folder.join("part.solid");
        Document::new().save(&path).unwrap();
        let (mut doc, version) = Document::open_recorded(&path).unwrap();
        doc.add(ShapeKind::Box);
        let first = std::cell::Cell::new(true);
        let message = doc.prepare_save(&path).unwrap().write_recorded(WriteMode::Replace, |stage, dest, new| {
            publish(stage, dest, "part.solid", Some(&version), new, |a, b| {
                if first.replace(false) { fs::write(b, b"independent edit")?; }
                exchange(a, b)
            })
        }).err().unwrap();
        assert!(message.contains("changed on disk"));
        assert_eq!(fs::read(&path).unwrap(), b"independent edit");
        assert_eq!(folder.read_dir().unwrap().count(), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn simultaneous_saves_have_one_complete_winner() {
        for missing in [true, false] {
            let path = std::env::temp_dir().join(format!("solid-racing-saves-{}-{missing}.solid", std::process::id()));
            if !missing { Document::new().save(&path).unwrap(); }
            let ready = Arc::new(Barrier::new(2));
            let threads = [ShapeKind::Box, ShapeKind::Sphere].map(|kind| {
                let (mut doc, previous) = if missing { (Document::new(), None) } else {
                    let (doc, version) = Document::open_recorded(&path).unwrap();
                    (doc, Some(version))
                };
                doc.add(kind);
                let save = doc.prepare_save(&path).unwrap();
                let ready = ready.clone();
                std::thread::spawn(move || {
                    let mode = if missing { WriteMode::CreateNew } else { WriteMode::Replace };
                    save.write_recorded(mode, |stage, dest, new| {
                        ready.wait();
                        publish(stage, dest, "part.solid", previous.as_ref(), new, exchange)
                    }).map(|_| doc.to_json())
                })
            });
            let mut winners = threads.map(|thread| thread.join().unwrap()).into_iter().filter_map(Result::ok);
            assert_eq!(winners.next().unwrap(), fs::read_to_string(&path).unwrap());
            assert!(winners.next().is_none());
            fs::remove_file(path).unwrap();
        }
    }
}
