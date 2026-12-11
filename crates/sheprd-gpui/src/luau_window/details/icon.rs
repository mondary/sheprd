//! The focused project's `icon.png`, copied into the app's image cache, the
//! only place outside the app's own folders `ui.image` may read. A checkout
//! is untrusted: neither a symlink nor its Git metadata may make this read a
//! file outside the checkout and the main worktree it really belongs to.
use std::{
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

/// The largest project icon copied into the cache; a huge file is not an
/// icon and would only waste the cache.
const MAX_ICON_BYTES: u64 = 4 * 1024 * 1024;
/// The widest or tallest icon shown: a small PNG can decode to gigabytes.
const MAX_ICON_SIDE: u32 = 4096;
/// How many copied project icons stay in the cache; older ones are removed
/// as new names are written.
const MAX_CACHED_ICONS: usize = 32;
/// The longest Git pointer file read.
const MAX_POINTER_BYTES: u64 = 8 * 1024;
/// A PNG up to its width and height: the signature, then the `IHDR` chunk's
/// length and name.
const PNG_START: &[u8; 16] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR";

/// The app's image cache, by Moonframe's own rule: `$XDG_CACHE_HOME` when it
/// is absolute, else `~/.cache`. Without either Moonframe's cache is a private
/// folder of the run's own, so there is no place to put an icon.
pub(super) fn image_cache() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|base| base.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?;
    Some(base.join(super::super::NAME).join("images"))
}

/// The focused checkout's icon, copied into `cache`, as an absolute path a
/// `ui.image` may show. The focused folder comes first, then its repository,
/// and finally the main worktree, so a linked worktree without an icon of its
/// own keeps the one its repository has.
pub(super) fn project_icon(folder: &Path, repo: Option<&Path>, cache: &Path) -> Option<String> {
    // `core.worktree` can name any folder as the top level; only one holding
    // the `.git` is the checkout.
    let repo = repo.filter(|repo| fs::symlink_metadata(repo.join(".git")).is_ok());
    let main = repo.and_then(main_worktree);
    [Some(folder), repo, main.as_deref()]
        .into_iter()
        .flatten()
        .find_map(|place| cached(&place.join("icon.png"), cache))
        .and_then(|icon| icon.to_str().map(str::to_owned))
}

/// The main worktree of the linked worktree `checkout`. Its `.git` file can
/// name any folder, so the repository must name this checkout back: one that
/// was only unpacked here has no entry there.
fn main_worktree(checkout: &Path) -> Option<PathBuf> {
    let pointer = checkout.join(".git");
    let named = read_pointer(&pointer)?;
    let own = checkout
        .join(named.strip_prefix("gitdir:")?.trim())
        .canonicalize()
        .ok()?;
    let worktrees = own.parent()?;
    let common = worktrees.parent()?;
    if worktrees.file_name()? != "worktrees" || common.file_name()? != ".git" {
        return None;
    }
    let back = own
        .join(read_pointer(&own.join("gitdir"))?.trim())
        .canonicalize()
        .ok()?;
    (back == pointer.canonicalize().ok()?)
        .then(|| common.parent().map(Path::to_owned))
        .flatten()
}

fn read_pointer(path: &Path) -> Option<String> {
    let (file, _) = open_regular(path, MAX_POINTER_BYTES)?;
    let mut text = String::new();
    file.take(MAX_POINTER_BYTES)
        .read_to_string(&mut text)
        .ok()?;
    Some(text)
}

/// Opens `path` only when it is itself a regular file of at most `limit`
/// bytes: a symlink could name a file outside the checkout.
fn open_regular(path: &Path, limit: u64) -> Option<(File, fs::Metadata)> {
    if !fs::symlink_metadata(path).ok()?.file_type().is_file() {
        return None;
    }
    let mut options = File::options();
    options.read(true);
    // The file may have been swapped since it was looked at.
    #[cfg(unix)]
    {
        use rustix::fs::OFlags;
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits().cast_signed());
    }
    let file = options.open(path).ok()?;
    let metadata = file.metadata().ok()?;
    (metadata.is_file() && metadata.len() <= limit).then_some((file, metadata))
}

/// The copy of `source` in `cache`, made when it is new or has changed.
fn cached(source: &Path, cache: &Path) -> Option<PathBuf> {
    let (file, metadata) = open_regular(source, MAX_ICON_BYTES)?;
    let mut hasher = DefaultHasher::new();
    source.hash(&mut hasher);
    metadata.len().hash(&mut hasher);
    if let Ok(modified) = metadata.modified()
        && let Ok(since) = modified.duration_since(UNIX_EPOCH)
    {
        since.as_nanos().hash(&mut hasher);
    }
    let dest = cache.join(format!("project-icon-{:016x}.png", hasher.finish()));
    if !dest.is_file() {
        let icon = read_png(file)?;
        if let Err(error) = write(&icon, &dest, cache) {
            tracing::warn!(category = "details", %error, "could not cache the project icon");
            return None;
        }
        prune(cache, &dest);
    }
    Some(dest)
}

/// The whole of `file` when it is a PNG of a size an icon can have.
fn read_png(file: File) -> Option<Vec<u8>> {
    let mut file = file.take(MAX_ICON_BYTES + 1);
    let mut start = [0; 24];
    file.read_exact(&mut start).ok()?;
    let side = |at: usize| {
        let bytes = start.get(at..at + 4)?.try_into().ok()?;
        Some(u32::from_be_bytes(bytes)).filter(|side| (1..=MAX_ICON_SIDE).contains(side))
    };
    if !start.starts_with(PNG_START) {
        return None;
    }
    side(16)?;
    side(20)?;
    let mut icon = start.to_vec();
    file.read_to_end(&mut icon).ok()?;
    (icon.len() as u64 <= MAX_ICON_BYTES).then_some(icon)
}

/// Writes beside the final name and renames only once the whole file is
/// there, so a write interrupted by a full disk or an exit is never mistaken
/// for a complete icon. Each writer has a file of its own: two windows may
/// show the same project.
fn write(icon: &[u8], dest: &Path, cache: &Path) -> io::Result<()> {
    fs::create_dir_all(cache)?;
    let mut file = tempfile::Builder::new()
        .prefix(".project-icon-")
        .tempfile_in(cache)?;
    file.write_all(icon)?;
    file.persist(dest)?;
    Ok(())
}

/// Removes the oldest copied icons past [`MAX_CACHED_ICONS`], keeping `kept`.
/// What an interrupted write left behind counts, so it goes too.
fn prune(cache: &Path, kept: &Path) {
    let Ok(entries) = fs::read_dir(cache) else {
        return;
    };
    let mut icons: Vec<_> = entries
        .flatten()
        .filter(|entry| {
            entry.file_name().to_str().is_some_and(|name| {
                name.strip_prefix('.')
                    .unwrap_or(name)
                    .starts_with("project-icon-")
            })
        })
        .map(|entry| {
            let modified = entry.metadata().and_then(|found| found.modified()).ok();
            (modified, entry.path())
        })
        .filter(|(_, path)| path != kept)
        .collect();
    // `kept` is one of those that stay.
    let excess = (icons.len() + 1).saturating_sub(MAX_CACHED_ICONS);
    icons.sort();
    for (_, path) in icons.into_iter().take(excess) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests;
