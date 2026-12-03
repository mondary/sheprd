//! A checkout's size, for the Details pane's weight pill.
//!
//! Measuring a project can walk tens of gigabytes, so the scan runs on a
//! worker thread and the answer is cached per path. The UI thread only reads
//! the last known value; a path seen for the first time reports `None` until
//! its scan finishes.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// How long a measured size stays good before another scan starts.
const FRESH: Duration = Duration::from_secs(120);

#[derive(Default)]
struct Entry {
    bytes: Option<u64>,
    checked: Option<Instant>,
    scanning: bool,
}

static SIZES: OnceLock<Mutex<HashMap<PathBuf, Entry>>> = OnceLock::new();
static SCAN_ACTIVE: AtomicBool = AtomicBool::new(false);

fn sizes() -> &'static Mutex<HashMap<PathBuf, Entry>> {
    SIZES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The last known size of `path` in bytes. Starts a background scan when no
/// measurement is fresh; never blocks the caller.
pub(crate) fn of(path: &Path) -> Option<u64> {
    let now = Instant::now();
    let mut cache = sizes().lock().ok()?;
    let entry = cache.entry(path.to_owned()).or_default();
    if entry
        .checked
        .is_some_and(|checked| now.duration_since(checked) < FRESH)
    {
        return entry.bytes;
    }
    let bytes = entry.bytes;
    if entry.scanning || SCAN_ACTIVE.swap(true, Ordering::AcqRel) {
        return bytes;
    }
    entry.scanning = true;
    let scanned = path.to_owned();
    let spawned = std::thread::Builder::new()
        .name("sheprd-project-size".into())
        .spawn(move || {
            let bytes = scan(&scanned);
            if let Ok(mut cache) = sizes().lock()
                && let Some(entry) = cache.get_mut(&scanned)
            {
                entry.bytes = bytes;
                entry.checked = Some(Instant::now());
                entry.scanning = false;
            }
            SCAN_ACTIVE.store(false, Ordering::Release);
        })
        .is_ok();
    if !spawned {
        entry.scanning = false;
        SCAN_ACTIVE.store(false, Ordering::Release);
    }
    bytes
}

/// Every regular file under `root`, without following symlinks. Unreadable
/// entries are skipped rather than failing the whole measurement.
fn scan(root: &Path) -> Option<u64> {
    let meta = fs::symlink_metadata(root).ok()?;
    if !meta.is_dir() {
        return None;
    }
    let mut total = 0u64;
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                pending.push(entry.path());
            } else if meta.is_file() {
                total = total.saturating_add(meta.len());
            }
        }
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_nested_files_without_following_symlinks() -> anyhow::Result<()> {
        let root = tempfile::tempdir()?;
        let nested = root.path().join("nested");
        fs::create_dir(&nested)?;
        fs::write(root.path().join("a"), b"12345")?;
        fs::write(nested.join("b"), b"1234567")?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&nested, root.path().join("link"))?;
        assert_eq!(scan(root.path()), Some(12));
        Ok(())
    }

    #[test]
    fn a_missing_root_has_no_size() -> anyhow::Result<()> {
        let root = tempfile::tempdir()?;
        assert_eq!(scan(&root.path().join("absent")), None);
        Ok(())
    }
}
