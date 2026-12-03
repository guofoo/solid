//! The shared, newest-first list. Serialize read/modify/rename across windows.
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub(super) struct Entry {
    pub path: PathBuf,
    pub missing: bool,
}

impl Entry {
    pub fn label(&self, entries: &[Self]) -> String {
        let name = self
            .path
            .file_name()
            .unwrap_or(self.path.as_os_str())
            .to_string_lossy();
        let mut label = if self.missing {
            format!("Remove {name} (gone)")
        } else {
            name.into_owned()
        };
        if entries
            .iter()
            .any(|e| e.path != self.path && e.path.file_name() == self.path.file_name())
        {
            if let Some(parent) = self.path.parent() {
                label.push_str(&format!(" — {}", parent.display()));
            }
        }
        label
    }
}

pub(super) enum Change<'a> {
    List,
    Remember(&'a Path),
    Remove(&'a Path),
}

fn writer_lock(root: &Path) -> io::Result<crate::disk::FileLock> {
    create_data_dir(root)?;
    let lock_path = root.join("recent.lock");
    if lock_path.symlink_metadata().is_ok_and(|m| !m.is_file()) {
        return Err(io::Error::other("invalid Recent lock file"));
    }
    let gate = fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(lock_path)?;
    // Wait for our turn for as long as the holder lives: the OS releases the lock
    // when its process ends, and no update to the list is worth dropping (N-078).
    // Only the working-files worker writes the list, never the UI thread.
    gate.lock()?;
    Ok(crate::disk::FileLock(gate))
}

/// Whether Solid is ending, guarded while the list is written (N-088, finding N13). An
/// update that has begun writing finishes before the process ends, so a clean end leaves
/// no working file; one that has not begun is not started.
#[derive(Default)]
pub(super) struct Closing(std::sync::Mutex<bool>);

impl Closing {
    /// Wait for a write under way to end, and let none begin after it.
    pub(super) fn close(&self) {
        *self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = true;
    }
}

#[cfg(test)]
pub(super) fn update(root: &Path, change: Change<'_>) -> io::Result<Vec<Entry>> {
    update_until(root, change, &Closing::default())
}

pub(super) fn update_until(root: &Path, change: Change<'_>, closing: &Closing) -> io::Result<Vec<Entry>> {
    // Readers see a complete old or new list across the rename, even on a
    // read-only volume. Only a writer needs the inter-process lock.
    let gate = if matches!(change, Change::List) {
        None
    } else {
        Some(writer_lock(root)?)
    };
    let list = root.join("recent");
    let mut paths = Vec::new();
    if list.symlink_metadata().is_ok_and(|m| !m.is_file()) {
        return Err(io::Error::other("invalid Recent list"));
    }
    match fs::read(&list) {
        Ok(bytes) => {
            let mut input = bytes.as_slice();
            while !input.is_empty() {
                if paths.len() == 10 {
                    return Err(io::Error::other("invalid Recent list"));
                }
                paths.push(read_path(&mut input)?);
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    match change {
        Change::Remember(path) => {
            let path = std::path::absolute(path)?;
            paths.retain(|p| p != &path);
            paths.insert(0, path);
            paths.truncate(10);
        }
        Change::Remove(path) => paths.retain(|p| p != path),
        Change::List => {}
    }
    if !matches!(change, Change::List) {
        let mut bytes = Vec::new();
        for path in &paths {
            write_path(&mut bytes, path)?;
        }
        let entry = root.canonicalize()?.join("recent");
        let ending = closing.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if *ending {
            return Err(io::Error::other("Solid is ending"));
        }
        solid_model::WriteMode::Replace
            .check_output(&entry, |target, _| {
                if target != entry || target.is_symlink() {
                    Err("Recent list is a symbolic link".into())
                } else {
                    Ok(())
                }
            })
            .and_then(|output| output.write(&bytes, crate::disk::exchange))
            .map_err(io::Error::other)?;
        drop(ending);
        sync_dir(root)?;
    }
    drop(gate);
    Ok(paths
        .into_iter()
        .map(|path| Entry {
            missing: fs::metadata(&path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound),
            path,
        })
        .collect())
}

// Paths are length-prefixed so quotes, tabs and newlines remain ordinary filename characters.
pub(super) fn write_path(mut out: impl Write, path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    let bytes = path.as_os_str().as_encoded_bytes();
    #[cfg(not(unix))]
    let bytes = path
        .to_str()
        .ok_or_else(|| io::Error::other("unsupported filename"))?
        .as_bytes();
    out.write_all(&(bytes.len() as u32).to_le_bytes())?;
    out.write_all(bytes)
}

pub(super) fn read_path(mut input: impl Read) -> io::Result<PathBuf> {
    let mut n = [0; 4];
    input.read_exact(&mut n)?;
    let len = u32::from_le_bytes(n) as usize;
    if len > 1024 * 1024 || len == 0 {
        return Err(io::Error::other("invalid filename length"));
    }
    let mut bytes = vec![0; len];
    input.read_exact(&mut bytes)?;
    #[cfg(unix)]
    let path = {
        use std::os::unix::ffi::OsStringExt;
        PathBuf::from(std::ffi::OsString::from_vec(bytes))
    };
    #[cfg(not(unix))]
    let path = PathBuf::from(String::from_utf8(bytes).map_err(io::Error::other)?);
    if !path.is_absolute() {
        return Err(io::Error::other("expected an absolute filename"));
    }
    Ok(path)
}

/// Make new application directories private and durable. Existing directories
/// (including a user-specified override) keep their permissions.
pub(super) fn create_data_dir(dir: &Path) -> io::Result<()> {
    if dir.is_dir() {
        return Ok(());
    }
    let parent = dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if dir == parent {
        return Err(io::Error::other(
            "application data directory is unavailable",
        ));
    }
    create_data_dir(parent)?;
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    match builder.create(dir) {
        Ok(()) => sync_dir(parent),
        Err(_) if dir.is_dir() => Ok(()),
        Err(e) => Err(e),
    }
}

pub(super) fn sync_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    fs::File::open(dir)?.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::working_files::tests::Temp;

    #[test]
    fn last_ten_moves_an_existing_path_to_the_front_and_a_missing_row_is_removable() {
        let root = Temp::new();
        for n in 0..12 {
            let path = root.join(format!("part {n}.solid"));
            fs::write(&path, []).unwrap();
            update(&root, Change::Remember(&path)).unwrap();
        }
        let path = root.join("part 5.solid");
        let list = update(&root, Change::Remember(&path)).unwrap();
        assert_eq!(list.len(), 10);
        assert_eq!(list[0].path, path);
        assert_eq!(list[1].path, root.join("part 11.solid"));
        assert_eq!(list.last().unwrap().path, root.join("part 2.solid"));
        fs::remove_file(&path).unwrap();
        assert!(update(&root, Change::List).unwrap()[0].missing);
        let list = update(&root, Change::Remove(&path)).unwrap();
        assert_eq!(list.len(), 9);
        assert!(list.iter().all(|e| e.path != path && !e.missing));
    }

    #[test]
    fn simultaneous_updates_keep_both_paths_and_escaped_filenames_round_trip() {
        let root = Temp::new();
        let a = root.join("one\nquoted \" Ø.solid");
        let b = root.join("two.solid");
        std::thread::scope(|scope| {
            let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
            for path in [&a, &b] {
                let barrier = barrier.clone();
                let root = &root;
                scope.spawn(move || {
                    barrier.wait();
                    update(root, Change::Remember(path)).unwrap();
                });
            }
        });
        let list = update(&root, Change::List).unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.iter().any(|e| e.path == a) && list.iter().any(|e| e.path == b));
    }

    #[test]
    fn an_update_waits_while_another_writer_holds_the_list_and_is_applied() {
        let root = Temp::new();
        let path = root.join("opened while busy.solid");
        let other_writer = writer_lock(&root).unwrap();
        std::thread::scope(|scope| {
            let waiting = scope.spawn(|| update(&root, Change::Remember(&path)));
            // Longer than any deadline a busy machine could excuse.
            std::thread::sleep(std::time::Duration::from_millis(1500));
            drop(other_writer);
            waiting.join().unwrap().expect("the update gave up while the list was busy");
        });
        assert_eq!(update(&root, Change::List).unwrap()[0].path, path);
    }

    #[test]
    fn an_inherited_descriptor_cannot_block_the_next_recent_writer() {
        let root = Temp::new();
        let gate = writer_lock(&root).unwrap();
        let _inherited = gate.try_clone().unwrap();
        drop(gate);
        writer_lock(&root).unwrap();
    }

    #[test]
    fn looking_at_recent_needs_no_writer_lock_and_does_not_create_files() {
        let root = Temp::new();
        let missing = root.join("new data");
        assert!(update(&missing, Change::List).unwrap().is_empty());
        assert!(!missing.exists());
        let path = root.join("part.solid");
        update(&root, Change::Remember(&path)).unwrap();
        let _lock = writer_lock(&root).unwrap();
        assert_eq!(update(&root, Change::List).unwrap()[0].path, path);
    }

    #[test]
    fn matching_basenames_in_different_folders_remain_distinguishable() {
        let entries = ["one", "two"].map(|folder| Entry {
            path: Path::new(folder).join("Plate.solid"),
            missing: false,
        });
        for entry in &entries {
            assert!(entry
                .label(&entries)
                .contains(&*entry.path.parent().unwrap().to_string_lossy()));
        }
        assert_ne!(entries[0].label(&entries), entries[1].label(&entries));
    }

    #[test]
    fn an_unrecognised_list_is_reported_and_its_bytes_survive() {
        let root = Temp::new();
        fs::write(root.join("recent"), [255; 8]).unwrap();
        assert!(update(&root, Change::Remember(&root.join("part.solid"))).is_err());
        assert_eq!(fs::read(root.join("recent")).unwrap(), [255; 8]);
    }
}
