use super::*;
use std::process::Command;

/// The start of a PNG of this size, then `rest` to tell it from others.
fn png(width: u32, height: u32, rest: &[u8]) -> Vec<u8> {
    [
        PNG_START.as_slice(),
        &width.to_be_bytes(),
        &height.to_be_bytes(),
        rest,
    ]
    .concat()
}

fn git(dir: &Path, args: &[&str]) -> anyhow::Result<()> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()?;
    anyhow::ensure!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

/// A repository with one commit at `main`, and a linked worktree at `linked`.
fn linked_worktree(root: &Path) -> anyhow::Result<(PathBuf, PathBuf)> {
    let (main, linked) = (root.join("main"), root.join("linked"));
    fs::create_dir(&main)?;
    git(&main, &["init"])?;
    git(&main, &["commit", "--allow-empty", "-m", "initial"])?;
    git(&main, &["worktree", "add", "../linked"])?;
    Ok((main, linked))
}

#[test]
fn an_icon_is_copied_to_the_cache() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let bytes = png(64, 64, b"icon");
    fs::write(root.path().join("icon.png"), &bytes)?;
    let icon = project_icon(root.path(), None, cache.path())
        .ok_or_else(|| anyhow::anyhow!("missing icon"))?;
    assert!(Path::new(&icon).starts_with(cache.path()), "{icon}");
    assert_eq!(fs::read(&icon)?, bytes);
    assert_eq!(fs::read_dir(cache.path())?.count(), 1);
    Ok(())
}

#[test]
fn a_focused_folders_icon_wins_over_its_repository() -> anyhow::Result<()> {
    let repo = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let folder = repo.path().join("folder");
    fs::create_dir(&folder)?;
    git(repo.path(), &["init"])?;
    fs::write(repo.path().join("icon.png"), png(1, 1, b"repo"))?;
    let shown = || project_icon(&folder, Some(repo.path()), cache.path()).map(fs::read);
    assert_eq!(shown().transpose()?, Some(png(1, 1, b"repo")));
    fs::write(folder.join("icon.png"), png(1, 1, b"folder"))?;
    assert_eq!(shown().transpose()?, Some(png(1, 1, b"folder")));
    Ok(())
}

#[test]
fn a_linked_worktree_shows_its_main_worktrees_icon() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let (main, linked) = linked_worktree(root.path())?;
    fs::write(main.join("icon.png"), png(1, 1, b"main"))?;
    let icon = project_icon(&linked, Some(&linked), cache.path());
    assert_eq!(icon.map(fs::read).transpose()?, Some(png(1, 1, b"main")));
    Ok(())
}

#[test]
fn a_crafted_git_file_cannot_name_another_repository() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let (main, linked) = linked_worktree(root.path())?;
    fs::write(main.join("icon.png"), png(1, 1, b"private"))?;
    // Unpacked from an archive: it names a real worktree's folder, which
    // does not name it back.
    let crafted = root.path().join("crafted");
    fs::create_dir(&crafted)?;
    fs::copy(linked.join(".git"), crafted.join(".git"))?;
    assert_eq!(project_icon(&crafted, Some(&crafted), cache.path()), None);
    Ok(())
}

#[test]
fn a_top_level_without_a_git_folder_is_not_read() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let folder = root.path().join("folder");
    fs::create_dir(&folder)?;
    fs::write(root.path().join("icon.png"), png(1, 1, b"outside"))?;
    assert_eq!(project_icon(&folder, Some(root.path()), cache.path()), None);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_symlinked_icon_is_not_copied() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let outside = tempfile::NamedTempFile::new()?;
    fs::write(outside.path(), png(1, 1, b"outside"))?;
    std::os::unix::fs::symlink(outside.path(), root.path().join("icon.png"))?;
    assert_eq!(project_icon(root.path(), None, cache.path()), None);
    Ok(())
}

#[test]
fn only_a_png_of_an_icons_size_is_copied() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    let mut heavy = png(1, 1, b"");
    heavy.resize(usize::try_from(MAX_ICON_BYTES)? + 1, 0);
    for bytes in [
        b"not a picture, though long enough to be one".to_vec(),
        png(MAX_ICON_SIDE + 1, 1, b""),
        png(1, MAX_ICON_SIDE + 1, b""),
        png(0, 1, b""),
        heavy,
    ] {
        fs::write(root.path().join("icon.png"), bytes)?;
        assert_eq!(project_icon(root.path(), None, cache.path()), None);
    }
    assert_eq!(fs::read_dir(cache.path())?.count(), 0);
    Ok(())
}

#[test]
fn old_copies_are_removed_and_other_pictures_kept() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    fs::write(cache.path().join("avatar.png"), "another picture")?;
    fs::write(cache.path().join(".project-icon-left"), "half")?;
    for index in 0..MAX_CACHED_ICONS + 3 {
        fs::write(cache.path().join(format!("project-icon-{index}.png")), "")?;
    }
    fs::write(root.path().join("icon.png"), png(1, 1, b"new"))?;
    let icon = project_icon(root.path(), None, cache.path())
        .ok_or_else(|| anyhow::anyhow!("missing icon"))?;
    assert!(Path::new(&icon).is_file());
    assert!(cache.path().join("avatar.png").is_file());
    assert_eq!(fs::read_dir(cache.path())?.count(), MAX_CACHED_ICONS + 1);
    Ok(())
}
