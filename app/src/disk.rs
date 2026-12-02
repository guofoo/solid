//! Conditional publication for ordinary Save. Save As has an explicit destination.
mod recovery;
pub(super) use recovery::{Observed, SaveRequest};
use solid_model::FileVersion;
#[cfg(test)] use solid_model::WriteMode;
use std::{fs, io, path::{Path, PathBuf}, sync::Arc};

fn appeared(name: &str) -> String {
    format!("{name} appeared on disk after this document was started")
}

fn changed(name: &str) -> String {
    format!("{name} changed on disk since this document was opened or saved")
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

fn publish(stage: &Path, dest: &Path, name: &str, previous: Option<&FileVersion>,
    new: &FileVersion, swap: impl Fn(&Path, &Path) -> io::Result<()>) -> Result<(), recovery::SaveFailure> {
    solid_model::publish_checked(stage, dest, previous, |path| new.matches(path), swap).map_err(|error| {
        if error.kind() == io::ErrorKind::AlreadyExists {
            recovery::SaveFailure::Conflict(if previous.is_some() { changed(name) } else { appeared(name) })
        } else { recovery::SaveFailure::Other(format!("Could not safely replace {name}: {error}. Use Save As to choose a name")) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_model::{Document, ShapeKind, WriteMode};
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
            }).map_err(|error| error.message())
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
                        publish(stage, dest, "part.solid", previous.as_ref(), new, exchange).map_err(|error| error.message())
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

/// Each open document holds a shared OS lock. The lock file is stable across
/// Save's atomic replacement and remains safe to reuse after a crash.
pub(super) struct OpenDocument {
    canonical: PathBuf,
    lease: Arc<RegistryLock>,
    inode: Option<((u64, u64), Arc<RegistryLock>)>,
}

impl OpenDocument {
    pub(super) fn holds_version(&self, version: &FileVersion) -> bool {
        self.inode.as_ref().map(|(key, _)| *key) == version.unix_identity()
    }
}

pub(super) enum OpenClaim {
    Held(Arc<OpenDocument>),
    Elsewhere,
}

#[cfg(test)]
pub(super) fn claim(path: &Path, current: Option<Arc<OpenDocument>>, anyway: bool)
    -> io::Result<OpenClaim>
{
    claim_target(WriteMode::Replace.destination(path)?, current, anyway)
}

pub(super) fn claim_target(canonical: PathBuf, current: Option<Arc<OpenDocument>>, anyway: bool)
    -> io::Result<OpenClaim>
{
    #[cfg(unix)]
    let inode = match canonical.metadata() {
        Ok(meta) if meta.is_file() => {
            use std::os::unix::fs::MetadataExt;
            Some((meta.dev(), meta.ino()))
        }
        Ok(_) => None,
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    #[cfg(not(unix))]
    let inode = None;
    claim_identity(canonical, inode, current, anyway)
}

// The pathname reservation spans atomic replacement. The inode reservation catches hard links.
pub(super) fn claim_identity(canonical: PathBuf, inode: Option<(u64, u64)>,
    current: Option<Arc<OpenDocument>>, anyway: bool) -> io::Result<OpenClaim> {
    let current_path = current.as_ref().filter(|held| held.canonical == canonical);
    if anyway {
        if let Some(held) = current_path.filter(|held| held.inode.as_ref().map(|(key, _)| *key) == inode) {
            return Ok(OpenClaim::Held(held.clone()));
        }
    }

    let registry = std::env::temp_dir().join("solid-open-documents");
    fs::create_dir_all(&registry)?;
    // Open the registry entries before taking the gate. Directory I/O can be slow under load.
    let key = canonical.as_os_str().as_encoded_bytes().iter().fold(0xcbf29ce484222325_u64, |hash, &b|
        (hash ^ u64::from(b)).wrapping_mul(0x100000001b3));
    let path_lease = match current_path {
        Some(held) => held.lease.clone(),
        None => Arc::new(open_lock(&registry.join(format!("{key:016x}")))?),
    };
    let inode_lock = if let Some((dev, ino)) = inode {
        let own = current.as_ref().and_then(|d| d.inode.as_ref()).filter(|(id, _)| *id == (dev, ino));
        let lock = match own {
            Some((_, held)) => held.clone(),
            None => Arc::new(open_lock(&registry.join(format!("inode-{dev:x}-{ino:x}")))?),
        };
        Some(((dev, ino), lock, own.is_some()))
    } else { None };
    // Serialize probing and acquisition; a second copy cannot slip between the
    // exclusive probe and the shared lock. All of this runs on the file worker.
    let gate = open_lock(&registry.join("gate"))?;
    // A wedged process can hold the registry gate even though the document is writable.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match gate.try_lock() {
            Ok(()) => break,
            Err(fs::TryLockError::WouldBlock) if std::time::Instant::now() < deadline =>
                std::thread::sleep(std::time::Duration::from_millis(5)),
            Err(error) => return Err(error.into()),
        }
    }
    let Some(lease) = reserve(path_lease, current_path.is_some(), anyway)?
        else { return Ok(OpenClaim::Elsewhere); };
    let inode = if let Some((key, lock, own)) = inode_lock {
        let Some(lease) = reserve(lock, own, anyway)? else { return Ok(OpenClaim::Elsewhere); };
        Some((key, lease))
    } else { None };
    Ok(OpenClaim::Held(Arc::new(OpenDocument { canonical, lease, inode })))
}

// close alone releases flock only after every inherited descriptor has closed.
struct RegistryLock(fs::File);

impl std::ops::Deref for RegistryLock {
    type Target = fs::File;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl Drop for RegistryLock {
    fn drop(&mut self) { let _ = self.0.unlock(); }
}

fn open_lock(path: &Path) -> io::Result<RegistryLock> {
    fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).map(RegistryLock)
}

/// Called under the gate. Exclude our own shared lock from an exclusive probe.
fn reserve(lease: Arc<RegistryLock>, own: bool, anyway: bool) -> io::Result<Option<Arc<RegistryLock>>> {
    if own {
        if !anyway {
            lease.unlock()?;
            let free = available(&lease);
            lease.try_lock_shared()?;
            if !free? { return Ok(None); }
        }
    } else {
        if !anyway && !available(&lease)? { return Ok(None); }
        lease.try_lock_shared()?;
    }
    Ok(Some(lease))
}

fn available(lease: &fs::File) -> io::Result<bool> {
    match lease.try_lock() {
        Ok(()) => { lease.unlock()?; Ok(true) }
        Err(std::fs::TryLockError::WouldBlock) => Ok(false),
        Err(std::fs::TryLockError::Error(error)) => Err(error),
    }
}

#[cfg(test)]
mod open_tests {
    use super::*;
    use std::{io::{Read, Write}, process::{Command, Stdio}, time::{Duration, Instant}};

    fn held(claim: OpenClaim) -> Arc<OpenDocument> {
        let OpenClaim::Held(lease) = claim else { panic!("another copy still holds the file") };
        lease
    }

    #[test]
    fn approved_copies_keep_the_warning_alive_across_atomic_save_and_symlink_open() {
        let folder = std::env::temp_dir().join(format!("solid-shared-document-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let file = folder.join("part.solid");
        let alias = folder.join("shortcut.solid");
        fs::write(&file, "before").unwrap();
        std::os::unix::fs::symlink(&file, &alias).unwrap();
        let first = held(claim(&file, None, false).unwrap());
        assert!(matches!(claim(&alias, None, false).unwrap(), OpenClaim::Elsewhere));
        let second = held(claim(&alias, None, true).unwrap());
        assert!(matches!(claim(&file, Some(first.clone()), false).unwrap(), OpenClaim::Elsewhere));
        assert!(std::sync::Arc::ptr_eq(&first, &held(claim(&file, Some(first.clone()), true).unwrap())));
        let stage = folder.join("replacement");
        fs::write(&stage, "after").unwrap();
        fs::rename(&stage, &file).unwrap();
        assert!(matches!(claim(&file, None, false).unwrap(), OpenClaim::Elsewhere));
        drop(first);
        assert!(matches!(claim(&alias, None, false).unwrap(), OpenClaim::Elsewhere));
        drop(second);
        held(claim(&file, None, false).unwrap());
        fs::remove_dir_all(folder).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn releasing_a_document_during_another_threads_fork_releases_both_leases() {
        use std::os::unix::{net::UnixStream, process::CommandExt};
        let dir = crate::working_files::tests::Temp::new();
        let path = dir.join("part.solid");
        let alias = dir.join("hard-link.solid");
        fs::write(&path, []).unwrap();
        fs::hard_link(&path, &alias).unwrap();
        let first = held(claim(&path, None, false).unwrap());

        // Hold a child between fork and exec, when even close-on-exec file
        // descriptors still refer to the parent's open file descriptions.
        let (mut parent, mut child) = UnixStream::pair().unwrap();
        parent.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        child.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let worker = std::thread::spawn(move || {
            let mut command = Command::new("true");
            // The child only uses read and write before exec.
            unsafe { command.pre_exec(move || {
                child.write_all(b"r")?;
                child.read_exact(&mut [0])
            }) };
            command.status().unwrap()
        });
        parent.read_exact(&mut [0]).unwrap();
        drop(first);
        let by_path = claim(&path, None, false).unwrap();
        let by_path_held = matches!(by_path, OpenClaim::Held(_));
        drop(by_path);
        let by_alias = claim(&alias, None, false).unwrap();
        parent.write_all(b"x").unwrap();
        assert!(worker.join().unwrap().success());
        assert!(by_path_held && matches!(by_alias, OpenClaim::Held(_)),
            "another copy still holds the file after the last document was dropped");
    }

    #[test]
    fn simultaneous_first_opens_allow_one_copy_and_warn_the_other() {
        let path = std::env::temp_dir().join(format!("solid-simultaneous-open-{}.solid", std::process::id()));
        fs::write(&path, []).unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let workers = [(); 2].map(|()| {
            let path = path.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                claim(&path, None, false).unwrap()
            })
        });
        let claims = workers.map(|worker| worker.join().unwrap());
        assert_eq!(claims.iter().filter(|claim| matches!(claim, OpenClaim::Held(_))).count(), 1);
        drop(claims);
        held(claim(&path, None, false).unwrap());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn the_os_releases_an_open_document_when_a_process_exits_without_dropping_it() {
        const CHILD_PATH: &str = "SOLID_TEST_OPEN_LEASE";
        if let Some(path) = std::env::var_os(CHILD_PATH) {
            let path = Path::new(&path);
            let lease = held(claim(path, None, false).unwrap());
            fs::write(path.with_extension("ready"), []).unwrap();
            let _ = std::io::stdin().read_exact(&mut [0]);
            std::hint::black_box(lease.as_ref());
            std::process::exit(0);
        }

        let path = std::env::temp_dir().join(format!("solid-exit-document-{}.solid", std::process::id()));
        fs::write(&path, []).unwrap();
        let other = path.with_extension("ready");
        let mut process = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "disk::open_tests::the_os_releases_an_open_document_when_a_process_exits_without_dropping_it"])
            .env(CHILD_PATH, &path)
            .stdin(Stdio::piped()).spawn().unwrap();
        let start = Instant::now();
        while !other.exists() {
            assert!(start.elapsed() < Duration::from_secs(10) && process.try_wait().unwrap().is_none());
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(matches!(claim(&path, None, false).unwrap(), OpenClaim::Elsewhere));
        process.stdin.take().unwrap().write_all(b"x").unwrap();
        assert!(process.wait().unwrap().success());
        held(claim(&path, None, false).unwrap());
        fs::remove_file(path).unwrap();
        fs::remove_file(other).unwrap();
    }
}

#[cfg(test)]
mod window_tests;
