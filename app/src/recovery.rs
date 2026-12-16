//! An exclusively leased directory per unsaved document. The OS releases the
//! lease on process death; neither PIDs nor timestamps decide whether a copy is live.
use crate::recent::{create_data_dir, read_path, sync_dir, write_path};
use solid_model::{Document, FileVersion};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const COPY: &str = "document.solid";

pub(super) fn data_dir(remote: bool, override_dir: Option<std::ffi::OsString>) -> Option<PathBuf> {
    if let Some(dir) = override_dir {
        return (!dir.is_empty()).then(|| PathBuf::from(dir));
    }
    if remote {
        return None;
    }
    #[cfg(target_os = "macos")]
    return std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library/Application Support/Solid"));
    #[cfg(windows)]
    return std::env::var_os("LOCALAPPDATA").map(|h| PathBuf::from(h).join("Solid"));
    #[cfg(not(any(target_os = "macos", windows)))]
    return std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .map(|p| p.join("Solid"));
}

pub(super) struct Record {
    dir: PathBuf,
    _owner: crate::disk::FileLock,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Offer {
    dir: PathBuf,
    pub original: Option<PathBuf>,
    pub link_target: Option<PathBuf>,
    version: CopyVersion,
}

impl Record {
    fn create(
        root: &Path,
        original: Option<&Path>,
        baseline: Option<&FileVersion>,
        link_target: Option<&Path>,
    ) -> io::Result<Self> {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let parent = root.join("recovery");
        create_data_dir(&parent)?;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = loop {
            let path = parent.join(format!(
                "{}-{nanos}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            let mut builder = fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            match builder.create(&path) {
                Ok(()) => break path,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        };
        // A record becomes discoverable only after its first snapshot is published.
        let init = || {
            let owner = crate::disk::FileLock(fs::File::create_new(dir.join("owner"))?);
            owner.lock()?;
            let mut meta = fs::File::create_new(dir.join("original"))?;
            meta.write_all(&[if baseline.is_some() {
                2
            } else if link_target.is_some() {
                3
            } else {
                u8::from(original.is_some())
            }])?;
            if let Some(path) = original {
                write_path(&mut meta, &std::path::absolute(path)?)?;
            }
            if let Some(target) = link_target { write_path(&mut meta, target)?; }
            meta.sync_all()?;
            if let Some(version) = baseline {
                let mut file = fs::File::create_new(dir.join("baseline"))?;
                version.write_baseline(&mut file)?;
                file.sync_all()?;
            }
            sync_dir(&parent)?;
            Ok(Self {
                dir: dir.clone(),
                _owner: owner,
            })
        };
        init().inspect_err(|_| {
            let _ = fs::remove_dir_all(dir);
        })
    }

    pub fn snapshot(
        active: &mut Option<Self>,
        root: &Path,
        original: Option<&Path>,
        baseline: Option<&FileVersion>,
        link_target: Option<&Path>,
        doc: Document,
    ) -> Result<(), String> {
        if active.is_none() {
            *active = Some(Self::create(root, original, baseline, link_target).map_err(|e| e.to_string())?);
        }
        let dir = &active.as_ref().unwrap().dir;
        let path = dir.join(COPY);
        // Native Save deliberately follows a symlink. A private snapshot must
        // stage in its own directory and replace only its own directory entry.
        doc.prepare_save(&path)?.write_recorded(
            solid_model::WriteMode::CreateNew,
            |stage, dest, _| {
                let publish = || {
                    match fs::symlink_metadata(dest) {
                        Ok(m) if !m.is_file() => {
                            return Err(io::Error::other("invalid recovery destination"))
                        }
                        Ok(m) if m.permissions().readonly() => {
                            return Err(io::Error::other("the recovery copy is read-only"))
                        }
                        Ok(_) => {}
                        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                        Err(e) => return Err(e),
                    }
                    fs::rename(stage, dest)
                };
                publish().map_err(|e| {
                    let _ = fs::remove_file(stage);
                    e.to_string()
                })
            },
        )?;
        match fs::remove_file(dir.join("clean")) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
        sync_dir(dir).map_err(|e| e.to_string())
    }

    /// Whether this record holds a copy that would be offered after an unclean end.
    pub fn holds_copy(&self) -> bool {
        self.dir.join(COPY).is_file() && !self.dir.join("clean").exists()
    }

    // Undo back to the saved contents: retain the copy until a clean end, but
    // don't offer an obsolete edit if the process stops here.
    pub fn suspend(&self) -> io::Result<()> {
        let path = self.dir.join("clean");
        match fs::File::create_new(&path) {
            Ok(file) => file.sync_all()?,
            Err(e)
                if e.kind() == io::ErrorKind::AlreadyExists
                    && path.symlink_metadata()?.is_file() => {}
            Err(e) => return Err(e),
        }
        sync_dir(&self.dir)
    }

    pub fn remove(self) -> io::Result<()> {
        for name in [COPY, "original", "baseline", "clean", "owner"] {
            match fs::remove_file(self.dir.join(name)) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        match fs::remove_dir(&self.dir) {
            Ok(()) => {}
            // Leave any foreign files in place.
            Err(e) if e.kind() == io::ErrorKind::DirectoryNotEmpty => {}
            Err(e) => return Err(e),
        }
        sync_dir(self.dir.parent().unwrap())
    }

    pub fn read(&self) -> Result<(Document, Option<FileVersion>), String> {
        let mut doc = Document::open(&self.dir.join(COPY))?;
        let (_, saved, _) = origin(&self.dir).map_err(|e| e.to_string())?;
        let version = if saved {
            let file = open_private(&self.dir.join("baseline"))
                .map_err(|e| format!("Could not read the original Save baseline. {e}"))?;
            Some(FileVersion::read_baseline(file).map_err(|e| e.to_string())?)
        } else {
            None
        };
        doc.mark_recovered();
        Ok((doc, version))
    }
}

#[derive(Clone, PartialEq, Eq)]
struct CopyVersion {
    time: SystemTime,
    length: u64,
    #[cfg(unix)]
    identity: (u64, u64),
}

fn copy_version(dir: &Path) -> io::Result<CopyVersion> {
    let metadata = fs::symlink_metadata(dir.join(COPY))?;
    if !metadata.is_file() {
        return Err(io::Error::other("invalid recovery document"));
    }
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    Ok(CopyVersion {
        time: metadata.modified()?,
        length: metadata.len(),
        #[cfg(unix)]
        identity: (metadata.dev(), metadata.ino()),
    })
}

// Damaged metadata must fail promptly too (e.g. an entry that became a FIFO).
fn open_private(path: &Path) -> io::Result<fs::File> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(io::Error::other("invalid recovery metadata"));
    }
    fs::File::open(path)
}

fn origin(dir: &Path) -> io::Result<(Option<PathBuf>, bool, Option<PathBuf>)> {
    let mut file = open_private(&dir.join("original"))?;
    let mut kind = [0];
    file.read_exact(&mut kind)?;
    match kind[0] {
        0 => Ok((None, false, None)),
        1 | 2 => Ok((Some(read_path(file)?), kind[0] == 2, None)),
        3 => Ok((Some(read_path(&mut file)?), false, Some(read_path(file)?))),
        _ => Err(io::Error::other("invalid recovery origin")),
    }
}

fn open_record(dir: &Path, adopt: bool) -> io::Result<Option<Record>> {
    let path = dir.join("owner");
    if !fs::symlink_metadata(&path)?.is_file() {
        return Err(io::Error::other("invalid recovery owner file"));
    }
    let file = fs::File::options().read(true).write(true).open(&path)?;
    loop {
        let lock = if adopt {
            file.try_lock()
        } else {
            file.try_lock_shared()
        };
        match lock {
            Ok(()) => {
                return Ok(Some(Record {
                    dir: dir.to_owned(),
                    _owner: crate::disk::FileLock(file),
                }))
            }
            // Another window's scan holds the file shared for a moment; an owner holds
            // it exclusively for as long as it lives. A claim waits out the scans and
            // stops at an owner: which of the two is in the way is checked, not timed
            // (N-078). Only the worker claims.
            Err(fs::TryLockError::WouldBlock) if adopt && !owned(&path)? => {
                std::thread::sleep(std::time::Duration::from_millis(1))
            }
            Err(fs::TryLockError::WouldBlock) => return Ok(None),
            Err(fs::TryLockError::Error(e)) => return Err(e),
        }
    }
}

/// Whether a window holds the record exclusively: a shared probe fails only then.
fn owned(path: &Path) -> io::Result<bool> {
    match fs::File::open(path)?.try_lock_shared() {
        Ok(()) => Ok(false), // closing the probe releases it
        Err(fs::TryLockError::WouldBlock) => Ok(true),
        Err(fs::TryLockError::Error(e)) => Err(e),
    }
}

impl Offer {
    pub fn label(&self, offers: &[Offer]) -> String {
        let name = self
            .original
            .as_ref()
            .map(|path| {
                let ambiguous = offers
                    .iter()
                    .filter_map(|o| o.original.as_ref())
                    .any(|other| other != path && other.file_name() == path.file_name());
                if ambiguous {
                    path.to_string_lossy()
                } else {
                    path.file_name()
                        .unwrap_or(path.as_os_str())
                        .to_string_lossy()
                }
            })
            .unwrap_or("Untitled".into());
        offer_words(&name, self.version.time)
    }

    pub fn claim(&self) -> io::Result<Record> {
        // Recheck under the lease. Another window may have adopted or discarded it
        // since this window drew the banner.
        self.checked(true)
    }

    pub fn available(&self) -> bool {
        self.checked(false).is_ok()
    }

    fn checked(&self, adopt: bool) -> io::Result<Record> {
        let record = open_record(&self.dir, adopt)?
            .ok_or_else(|| io::Error::other("another window is using this recovery copy"))?;
        if self.dir.join("clean").try_exists()? || copy_version(&self.dir)? != self.version {
            return Err(io::Error::other(
                "the recovery copy has changed; check the current offer",
            ));
        }
        Ok(record)
    }
}

/// The offer's words for a document of this name whose copy was written at `time`.
pub(super) fn offer_words(name: &str, time: std::time::SystemTime) -> String {
    let age = time.elapsed().unwrap_or_default().as_secs();
    let when = match age {
        0..60 => "less than a minute ago".to_owned(),
        60..120 => "1 minute ago".into(),
        120..3600 => format!("{} minutes ago", age / 60),
        3600..7200 => "1 hour ago".into(),
        7200..86400 => format!("{} hours ago", age / 3600),
        86400..172800 => "1 day ago".into(),
        _ => format!("{} days ago", age / 86400),
    };
    let seconds = time.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    format!(
        "Recover {name} from {when} ({})?",
        wall_clock(makepad_civil_time::local_or_utc(seconds))
    )
}

pub(super) struct Scan {
    pub offers: Vec<Offer>,
    pub unreadable: Option<String>,
}

pub(super) fn offers(root: &Path, opened: Option<&Path>) -> io::Result<Scan> {
    let dirs = match fs::read_dir(root.join("recovery")) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(Scan {
                offers: vec![],
                unreadable: None,
            })
        }
        other => other?,
    };
    let mut found = vec![];
    let mut unreadable = None;
    let opened = opened.map(std::path::absolute).transpose()?;
    for entry in dirs {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let dir = entry.path();
        let inspect = || -> io::Result<Option<Offer>> {
            let Some(_held) = open_record(&dir, false)? else {
                return Ok(None);
            };
            if dir.join("clean").try_exists()? {
                return Ok(None);
            }
            let version = copy_version(&dir)?;
            let (original, _, link_target) = origin(&dir)?;
            if let Some(opened) = &opened {
                let Some(path) = &original else {
                    return Ok(None);
                };
                if path != opened
                    && !path
                        .canonicalize()
                        .is_ok_and(|p| Some(p) == opened.canonicalize().ok())
                {
                    return Ok(None);
                }
                if fs::metadata(opened)
                    .and_then(|m| m.modified())
                    .is_ok_and(|m| m >= version.time)
                {
                    return Ok(None);
                }
            }
            Ok(Some(Offer {
                dir: dir.clone(),
                original,
                link_target,
                version,
            }))
        };
        match inspect() {
            Ok(Some(offer)) => found.push(offer),
            Ok(None) => {}
            // A concurrent retirement or a crash before the first publication.
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => {
                unreadable.get_or_insert_with(|| {
                    format!("Could not inspect recovery copy {}. {e}", dir.display())
                });
            }
        }
    }
    found.sort_by(|a, b| {
        b.version
            .time
            .cmp(&a.version.time)
            .then_with(|| a.dir.cmp(&b.dir))
    });
    Ok(Scan {
        offers: found,
        unreadable,
    })
}

/// A time as the person's clock shows it. Only where the system has no local zone is it
/// UTC, and then it says so.
pub(crate) fn wall_clock(time: makepad_civil_time::LocalDateTime) -> String {
    if time.zoned { time.hms() } else { format!("{} UTC", time.hms()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::working_files::tests::Temp;
    use std::time::Duration;

    #[test]
    fn the_recovery_offer_gives_its_time_as_the_persons_clock_shows_it() {
        use makepad_civil_time::LocalDateTime;
        let at = |zoned| LocalDateTime { hour: 14, minute: 22, second: 39, zoned, ..Default::default() };
        assert_eq!(wall_clock(at(true)), "14:22:39");
        // Only a system with no local zone shows UTC, and then it says so.
        assert_eq!(wall_clock(at(false)), "14:22:39 UTC");
        let root = Temp::new();
        let mut active = None;
        Record::snapshot(&mut active, &root, None, None, None, Document::new()).unwrap();
        drop(active);
        let offers = offers(&root, None).unwrap().offers;
        let secs = offers[0].version.time.duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
        let local = makepad_civil_time::local_or_utc(secs);
        // macOS and Linux have a local zone: the offer names no UTC.
        assert!(local.zoned);
        let label = offers[0].label(&offers);
        assert!(label.starts_with("Recover Untitled from "), "{label}");
        assert!(label.ends_with(&format!(" ago ({})?", local.hms())) && !label.contains("UTC"), "{label}");
    }

    #[test]
    fn an_inherited_descriptor_cannot_hide_a_released_recovery_record() {
        let root = Temp::new();
        let mut active = None;
        Record::snapshot(&mut active, &root, None, None, None, Document::new()).unwrap();
        // dup and fork retain the same open file description.
        let _inherited = active.as_ref().unwrap()._owner.try_clone().unwrap();
        drop(active);
        assert_eq!(offers(&root, None).unwrap().offers.len(), 1);
    }

    #[test]
    fn a_claim_waits_for_another_windows_scan_but_not_for_an_owner() {
        let root = Temp::new();
        let mut active = None;
        Record::snapshot(&mut active, &root, None, None, None, Document::new()).unwrap();
        drop(active);
        let offer = offers(&root, None).unwrap().offers.pop().unwrap();
        // Another window is looking at the copy: it holds the owner file shared.
        let scan = fs::File::open(offer.dir.join("owner")).unwrap();
        scan.lock_shared().unwrap();
        std::thread::scope(|scope| {
            let waiting = scope.spawn(|| offer.claim());
            // Longer than any deadline a busy machine could excuse.
            std::thread::sleep(Duration::from_millis(1000));
            drop(scan);
            let adopted = waiting.join().unwrap().expect("the claim gave up while another window looked");
            // An owner is a fact: a second claim is refused at once, not after a wait.
            assert!(offer.claim().is_err());
            drop(adopted);
        });
    }

    #[test]
    fn a_live_record_cannot_be_claimed_or_discarded_even_from_an_earlier_offer() {
        let root = Temp::new();
        let mut active = None;
        Record::snapshot(&mut active, &root, None, None, None, Document::new()).unwrap();
        assert!(offers(&root, None).unwrap().offers.is_empty());
        drop(active);
        let offer = offers(&root, None).unwrap().offers.pop().unwrap();
        let adopted = offer.claim().unwrap();
        assert!(offer.claim().is_err());
        assert!(offers(&root, None).unwrap().offers.is_empty());
        drop(adopted);
        offer.claim().unwrap().remove().unwrap();
        assert!(offer.claim().is_err());
    }

    #[test]
    fn opening_a_path_finds_only_its_newer_copies_and_observes_a_symlink_alias() {
        let root = Temp::new();
        let path = root.join("original.solid");
        Document::new().save(&path).unwrap();
        let mut active = None;
        Record::snapshot(&mut active, &root, Some(&path), None, None, Document::new()).unwrap();
        drop(active);
        let time = offers(&root, None).unwrap().offers[0].version.time;
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(time - Duration::from_secs(10)).unwrap();
        assert_eq!(offers(&root, Some(&path)).unwrap().offers.len(), 1);
        assert!(offers(&root, Some(&root.join("different.solid")))
            .unwrap()
            .offers
            .is_empty());
        #[cfg(unix)]
        {
            let alias = root.join("alias.solid");
            std::os::unix::fs::symlink(&path, &alias).unwrap();
            assert_eq!(offers(&root, Some(&alias)).unwrap().offers.len(), 1);
        }
        file.set_modified(time + Duration::from_secs(10)).unwrap();
        assert!(offers(&root, Some(&path)).unwrap().offers.is_empty());
        assert_eq!(offers(&root, None).unwrap().offers.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn an_old_offer_cannot_discard_a_replacement_with_identical_length_and_timestamp() {
        let root = Temp::new();
        let mut active = None;
        Record::snapshot(&mut active, &root, None, None, None, Document::new()).unwrap();
        drop(active);
        let offer = offers(&root, None).unwrap().offers.pop().unwrap();
        let path = offer.dir.join(COPY);
        let replacement = offer.dir.join("replacement");
        fs::copy(&path, &replacement).unwrap();
        fs::File::options()
            .write(true)
            .open(&replacement)
            .unwrap()
            .set_modified(offer.version.time)
            .unwrap();
        fs::rename(&replacement, &path).unwrap();
        assert!(offer.claim().is_err());
        assert!(offers(&root, None).unwrap().offers[0].claim().is_ok());
    }

    #[test]
    fn unreadable_metadata_does_not_hide_a_second_good_document_or_delete_either() {
        let root = Temp::new();
        let mut first = None;
        Record::snapshot(&mut first, &root, None, None, None, Document::new()).unwrap();
        let bad = first.as_ref().unwrap().dir.clone();
        drop(first);
        fs::write(bad.join("original"), [255; 4]).unwrap();
        let mut second = None;
        Record::snapshot(&mut second, &root, None, None, None, Document::new()).unwrap();
        drop(second);
        let scan = offers(&root, None).unwrap();
        assert_eq!(scan.offers.len(), 1);
        assert!(scan.unreadable.is_some());
        assert!(bad.join(COPY).is_file());
    }

    #[test]
    #[cfg(unix)]
    fn a_redirected_private_copy_or_clean_marker_cannot_write_the_original_document() {
        let root = Temp::new();
        let path = root.join("person.solid");
        fs::write(&path, b"original work").unwrap();
        let mut active = None;
        Record::snapshot(&mut active, &root, Some(&path), None, None, Document::new()).unwrap();
        let dir = active.as_ref().unwrap().dir.clone();
        fs::remove_file(dir.join(COPY)).unwrap();
        std::os::unix::fs::symlink(&path, dir.join(COPY)).unwrap();
        assert!(Record::snapshot(&mut active, &root, Some(&path), None, None, Document::new()).is_err());
        std::os::unix::fs::symlink(&path, dir.join("clean")).unwrap();
        assert!(active.as_ref().unwrap().suspend().is_err());
        assert_eq!(fs::read(&path).unwrap(), b"original work");
    }

    #[test]
    fn a_failed_replacement_leaves_the_previous_ordinary_document_readable() {
        let root = Temp::new();
        let mut doc = Document::new();
        doc.add(solid_model::ShapeKind::Box);
        let mut active = None;
        Record::snapshot(
            &mut active,
            &root,
            None,
            None,
            None,
            doc.file_snapshot().into_document(),
        )
        .unwrap();
        let record = active.as_ref().unwrap();
        let path = record.dir.join(COPY);
        let first = fs::read(&path).unwrap();
        let mut mode = fs::metadata(&path).unwrap().permissions();
        mode.set_readonly(true);
        fs::set_permissions(&path, mode).unwrap();
        doc.add(solid_model::ShapeKind::Torus);
        assert!(Record::snapshot(&mut active, &root, None, None, None, doc).is_err());
        assert_eq!(fs::read(&path).unwrap(), first);
        assert_eq!(Document::open(&path).unwrap().items().len(), 1);
    }

    #[test]
    fn original_identity_and_bytes_survive_recovery_including_an_empty_recovered_document() {
        let root = Temp::new();
        let path = root.join("baseline.solid");
        Document::new().save(&path).unwrap();
        let (_, baseline) = Document::open_recorded(&path).unwrap();
        let mut active = None;
        Record::snapshot(
            &mut active,
            &root,
            Some(&path),
            Some(&baseline),
            None,
            Document::new(),
        )
        .unwrap();
        drop(active);
        let offer = offers(&root, None).unwrap().offers.pop().unwrap();
        let record = offer.claim().unwrap();
        let (doc, version) = record.read().unwrap();
        assert!(doc.items().is_empty() && doc.is_modified());
        assert!(version.as_ref().unwrap().matches(&path));
        fs::copy(&path, root.join("same bytes")).unwrap();
        fs::rename(root.join("same bytes"), &path).unwrap();
        #[cfg(unix)]
        assert!(!version.as_ref().unwrap().matches(&path));
        fs::remove_file(&path).unwrap();
        assert!(crate::disk::check(&path, "baseline.solid", version.as_ref()).is_err());
        let foreign = record.dir.join("someone else's.solid");
        fs::write(&foreign, b"other work").unwrap();
        record.remove().unwrap();
        assert_eq!(fs::read(foreign).unwrap(), b"other work");
    }
}
