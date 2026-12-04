#![allow(clippy::unwrap_used)]
use super::*;
use std::process::Command;

#[test]
fn parent_lists_child_repositories_and_reads_only_the_selected_checkout() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    for name in ["alpha", "beta"] {
        let dir = tmp.path().join(name);
        fs::create_dir(&dir)?;
        let status = Command::new("git").arg("init").arg(&dir).output()?;
        assert!(status.status.success());
        fs::write(dir.join(name), "untracked")?;
    }
    let scope = tmp.path().to_string_lossy();
    let selected = tmp.path().join("beta");
    let state = snapshot(&scope, &selected.to_string_lossy(), "alpha");
    assert_eq!(state["git"]["changes"][0]["path"], "beta");
    assert_eq!(state["files"][0]["name"], "alpha");
    assert!(snapshot(&scope, "", "..")["files"].is_null());
    Ok(())
}

#[test]
fn files_show_numstat_for_a_repository_nested_in_the_focused_folder() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let repo = tmp.path().join("Chrome");
    fs::create_dir(&repo)?;
    let output = Command::new("git").arg("init").arg(&repo).output()?;
    assert!(output.status.success());
    fs::write(repo.join("README.md"), "before\n")?;
    for args in [vec!["add", "README.md"], vec!["commit", "-m", "initial"]] {
        let mut command = Command::new("git");
        command.arg("-C").arg(&repo);
        if args[0] == "commit" {
            command.args([
                "-c",
                "user.name=Sheprd test",
                "-c",
                "user.email=test@example.com",
            ]);
        }
        let output = command.args(args).output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    for args in [
        vec!["tag", "v1.0"],
        vec![
            "-c",
            "user.name=Sheprd test",
            "-c",
            "user.email=test@example.com",
            "tag",
            "-a",
            "v1.1",
            "-m",
            "Release",
        ],
    ] {
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&repo)
                .args(args)
                .output()?
                .status
                .success()
        );
    }
    fs::write(repo.join("README.md"), "after\nnew line\n")?;

    let state = snapshot(
        &tmp.path().to_string_lossy(),
        &repo.to_string_lossy(),
        "Chrome",
    );
    let file = &state["files"][0];
    assert_eq!(file["name"], "README.md");
    assert_eq!(file["added"], "2", "{state}");
    assert_eq!(file["removed"], "1", "{state}");
    assert_eq!(state["git"]["log"][0]["subject"], "initial", "{state}");
    assert_eq!(state["git"]["log"][0]["parents"], json!([]), "{state}");
    assert!(state["git"]["log"][0]["sha"].is_string(), "{state}");
    let tags = state["git"]["log"][0]["tags"].as_array().unwrap();
    assert!(tags.contains(&json!("v1.0")), "{state}");
    assert!(tags.contains(&json!("v1.1")), "{state}");
    assert!(
        state["git"]["log"][0]["refs"][0]
            .as_str()
            .unwrap()
            .starts_with("tag: ")
    );
    Ok(())
}

#[test]
fn reveal_paths_stay_inside_the_focused_folder() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path().join("project");
    fs::create_dir(&root)?;
    fs::write(root.join("README.md"), "contents")?;
    fs::write(tmp.path().join("outside.txt"), "outside")?;
    let expected = root.canonicalize()?.join("README.md");
    assert_eq!(reveal_target(&root, "README.md"), Some(expected));
    assert_eq!(reveal_target(&root, "../outside.txt"), None);
    Ok(())
}

#[test]
fn history_github_link_follows_the_selected_repository_remote() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let repo = tmp.path();
    assert!(
        Command::new("git")
            .arg("init")
            .arg(repo)
            .output()?
            .status
            .success()
    );
    for (remote, expected) in [
        (
            "git@github.com:mondary/SheprdPK.git",
            json!("https://github.com/mondary/SheprdPK"),
        ),
        (
            "https://user:token@github.com/team/client.git",
            json!("https://github.com/team/client"),
        ),
        (
            "ssh://git@github.com/team/other.git",
            json!("https://github.com/team/other"),
        ),
        ("https://gitlab.com/team/client.git", Value::Null),
        ("/tmp/local-repo", Value::Null),
    ] {
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(repo)
                .args(["config", "remote.origin.url", remote])
                .output()?
                .status
                .success()
        );
        let state = snapshot(&repo.to_string_lossy(), "", "");
        assert_eq!(state["git"]["github"], expected, "remote: {remote}");
    }
    assert!(
        Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["config", "--unset", "remote.origin.url"])
            .output()?
            .status
            .success()
    );
    assert!(snapshot(&repo.to_string_lossy(), "", "")["git"]["github"].is_null());
    Ok(())
}
