#![allow(clippy::unwrap_used)]
//! History's repository link in the real Details view, without starting providers.
use super::Data;
use moonframe::moonframe_core::{Action, Node, Roots, Workspace};

fn inspect(node: &Node, texts: &mut Vec<String>, links: &mut Vec<String>) {
    match node {
        Node::Problem(problem) => panic!("invalid Details child: {problem}"),
        Node::Text(text) => {
            if text
                .look
                .class
                .iter()
                .any(|class| class == "commit-graph-ref")
            {
                assert!(text.look.style.color.is_some(), "ref text needs a colour");
                assert!(
                    text.look.style.background.is_some(),
                    "ref text needs a pill background"
                );
                assert!(
                    text.look.style.radius.is_some(),
                    "ref text needs rounded corners"
                );
            }
            texts.push(text.text.clone());
        }
        Node::Stack(stack) => {
            if let Some(Action::Send {
                to: Some(to),
                msg: Data::String(url),
            }) = &stack.action
                && to == "app:open"
            {
                links.push(url.clone());
            }
            for child in &stack.children {
                inspect(child, texts, links);
            }
        }
        Node::Split(split) => {
            for pane in &split.panes {
                for child in &pane.children {
                    inspect(child, texts, links);
                }
            }
        }
        _ => {}
    }
}

#[test]
fn history_keeps_github_link_with_or_without_commits_and_preserves_the_branch() {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(fixture.path().join("mods/details")).unwrap();
    std::fs::create_dir_all(fixture.path().join("components")).unwrap();
    std::fs::copy(
        app.join("mods/details/main.luau"),
        fixture.path().join("mods/details/main.luau"),
    )
    .unwrap();
    // The test targets the surrounding History controls, not graph geometry.
    std::fs::write(
        fixture.path().join("components/commit-graph.luau"),
        r#"
        return component {
            title = "Graph fixture", category = "Tests", description = "History content fixture",
            build = function(props)
                local rows = {}
                for _, commit in props.commits do
                    for _, ref in commit.refs or {} do
                        table.insert(rows, ui.text { ref, class = "commit-graph-ref" })
                    end
                end
                return ui.column { table.unpack(rows) }
            end,
        }
    "#,
    )
    .unwrap();
    for (has_commits, has_remote) in [(false, true), (true, true), (true, false)] {
        let mut workspace = Workspace::open(Roots::new([fixture.path().to_path_buf()]), true);
        workspace.set_host(
            "sheprd",
            Data::map([
                ("agents", Data::List(Vec::new())),
                (
                    "workspaces",
                    Data::List(vec![Data::map([
                        ("id", "w1".into()),
                        ("endpoint", "local".into()),
                        ("focused", true.into()),
                        ("label", "Client".into()),
                        ("local_folder", "/project".into()),
                    ])]),
                ),
            ]),
        );
        let url = "https://github.com/team/client";
        workspace.set_host(
            "sheprd_details",
            Data::map([
                ("scope", "/project".into()),
                ("repos", Data::List(Vec::new())),
                (
                    "git",
                    Data::map([
                        ("path", "/project".into()),
                        ("branch", "feature/history".into()),
                        ("changes", Data::List(Vec::new())),
                        ("github", if has_remote { url.into() } else { Data::Nil }),
                        (
                            "log",
                            Data::List(if has_commits {
                                vec![Data::map([
                                    ("sha", "abc123".into()),
                                    ("subject", "Initial commit".into()),
                                    ("refs", Data::List(vec!["tag: v1.0".into(), "main".into()])),
                                ])]
                            } else {
                                Vec::new()
                            }),
                        ),
                    ]),
                ),
            ]),
        );
        workspace.flush();
        let slot = workspace.slot("details").unwrap();
        assert!(slot.error().is_none(), "{:?}", slot.error());
        let mut texts = Vec::new();
        let mut links = Vec::new();
        inspect(slot.view().unwrap(), &mut texts, &mut links);
        assert!(texts.contains(&"History".to_owned()), "{texts:?}");
        assert!(texts.contains(&"feature/history".to_owned()), "{texts:?}");
        if has_commits {
            assert!(texts.contains(&"tag: v1.0".to_owned()), "{texts:?}");
            assert!(texts.contains(&"main".to_owned()), "{texts:?}");
        }
        assert_eq!(
            texts.contains(&"GitHub".to_owned()),
            has_remote,
            "{texts:?}"
        );
        assert_eq!(
            links,
            if has_remote {
                vec![url.to_owned()]
            } else {
                Vec::new()
            }
        );
    }
}

fn has_split(node: &Node, id: &str) -> bool {
    match node {
        Node::Split(split) => {
            split.id.as_deref() == Some(id)
                || split
                    .panes
                    .iter()
                    .any(|pane| pane.children.iter().any(|child| has_split(child, id)))
        }
        Node::Stack(stack) => stack.children.iter().any(|child| has_split(child, id)),
        Node::Panel(panel) => panel.children.iter().any(|child| has_split(child, id)),
        Node::List(list) => list.rows.iter().any(|child| has_split(child, id)),
        _ => false,
    }
}

/// The divider's state lives in the split element, which Moonframe forgets
/// as soon as it is not drawn. The Git tab must therefore stay mounted
/// under Files and Sessions, or the History pane springs back to its first
/// height on every tab or session change.
#[test]
fn the_git_split_stays_mounted_while_another_details_tab_shows() {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(fixture.path().join("mods/details")).unwrap();
    std::fs::create_dir_all(fixture.path().join("components")).unwrap();
    std::fs::copy(
        app.join("mods/details/main.luau"),
        fixture.path().join("mods/details/main.luau"),
    )
    .unwrap();
    std::fs::write(
        fixture.path().join("components/commit-graph.luau"),
        r#"return component {title="Graph", category="Tests", description="Unused graph", build=function(_) return ui.text {"Graph"} end}"#,
    )
    .unwrap();
    let mut workspace = Workspace::open(Roots::new([fixture.path().to_path_buf()]), true);
    workspace.set_host(
        "sheprd",
        Data::map([
            ("agents", Data::List(Vec::new())),
            (
                "workspaces",
                Data::List(vec![Data::map([
                    ("id", "w1".into()),
                    ("focused", true.into()),
                    ("label", "Client".into()),
                    ("local_folder", "/project".into()),
                ])]),
            ),
        ]),
    );
    workspace.set_host(
        "sheprd_details",
        Data::map([
            ("scope", "/project".into()),
            ("repos", Data::List(Vec::new())),
            (
                "git",
                Data::map([
                    ("path", "/project".into()),
                    ("branch", "main".into()),
                    ("changes", Data::List(Vec::new())),
                    ("log", Data::List(Vec::new())),
                ]),
            ),
        ]),
    );
    workspace.flush();
    let slot = workspace.slot("details").unwrap();
    assert!(slot.error().is_none(), "{:?}", slot.error());
    assert!(
        has_split(slot.view().expect("git view"), "details-git-sections"),
        "the Git tab must show its split"
    );

    workspace.send("test", "details", Data::map([("tab", "files".into())]));
    workspace.flush();
    let slot = workspace.slot("details").unwrap();
    assert!(slot.error().is_none(), "{:?}", slot.error());
    assert!(
        has_split(slot.view().expect("files view"), "details-git-sections"),
        "the Git split must stay mounted behind another tab"
    );
}

#[test]
fn sessions_replace_agents_and_show_every_recorded_date() {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(fixture.path().join("mods/details")).unwrap();
    std::fs::create_dir_all(fixture.path().join("components")).unwrap();
    let source = std::fs::read_to_string(app.join("mods/details/main.luau")).unwrap();
    // Load the view in its Sessions state without starting the app or agents.
    let source = source.replace(
        "local state = previous or {}",
        "local state = { tab = \"sessions\" }",
    );
    std::fs::write(fixture.path().join("mods/details/main.luau"), source).unwrap();
    std::fs::write(fixture.path().join("components/commit-graph.luau"),
        r#"return component {title="Graph", category="Tests", description="Unused graph", build=function(_) return ui.text {"Graph"} end}"#).unwrap();
    let mut workspace = Workspace::open(Roots::new([fixture.path().to_path_buf()]), true);
    workspace.set_host(
        "sheprd",
        Data::map([
            ("agents", Data::List(Vec::new())),
            (
                "workspaces",
                Data::List(vec![Data::map([
                    ("id", "w1".into()),
                    ("focused", true.into()),
                    ("label", "App".into()),
                    ("local_folder", "/project".into()),
                ])]),
            ),
        ]),
    );
    workspace.set_host(
        "sheprd_details",
        Data::map([
            ("scope", "/project".into()),
            (
                "sessions",
                Data::map([
                    (
                        "rows",
                        Data::List(vec![
                            Data::map([
                                ("id", "1".into()),
                                ("title", "Recent session".into()),
                                ("agent", "opencode".into()),
                                ("folder", "/project".into()),
                                ("date", "2026-12-02 14:30".into()),
                            ]),
                            Data::map([
                                ("id", "2".into()),
                                ("title", "Earlier session".into()),
                                ("agent", "codex".into()),
                                ("folder", "/project".into()),
                                ("date", "2026-12-01 09:00".into()),
                            ]),
                        ]),
                    ),
                    ("total", 2.into()),
                ]),
            ),
        ]),
    );
    workspace.flush();
    let slot = workspace.slot("details").unwrap();
    assert!(slot.error().is_none(), "{:?}", slot.error());
    let mut texts = Vec::new();
    inspect(slot.view().unwrap(), &mut texts, &mut Vec::new());
    for text in [
        "Sessions",
        "Recent session",
        "Earlier session",
        "2026-12-02 14:30",
        "2026-12-01 09:00",
    ] {
        assert!(
            texts.contains(&text.to_owned()),
            "missing {text}: {texts:?}"
        );
    }
    assert!(!texts.contains(&"Agents".to_owned()), "{texts:?}");
}

fn texts<'a>(node: &'a Node, found: &mut Vec<&'a str>) {
    match node {
        Node::Text(text) => found.push(&text.text),
        Node::Stack(stack) => {
            for child in &stack.children {
                texts(child, found);
            }
        }
        Node::Split(split) => {
            for pane in &split.panes {
                for child in &pane.children {
                    texts(child, found);
                }
            }
        }
        _ => {}
    }
}

fn shown() -> anyhow::Result<Vec<String>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir()?;
    let components = fixture.path().join("components");
    std::fs::create_dir_all(&components)?;
    std::fs::write(
        components.join("commit-graph.luau"),
        r#"return component {
            title = "Commit graph test fixture",
            category = "Tests",
            description = "Stub for the application-provided commit graph.",
            build = function(_)
                return ui.text { "Commit graph" }
            end,
        }"#,
    )?;
    let mut workspace = Workspace::open(Roots::new([root, fixture.path().to_path_buf()]), true);
    let row = vec![
        ("id", "w9".into()),
        ("endpoint", "local".into()),
        ("label", "relay fix".into()),
        ("focused", true.into()),
        ("shared_with", "sheprd".into()),
    ];
    workspace.set_host(
        "sheprd",
        Data::map([
            ("workspaces", Data::List(vec![Data::map(row)])),
            ("agents", Data::List(Vec::new())),
        ]),
    );
    workspace.flush();
    let slot = workspace
        .slot("details")
        .unwrap_or_else(|| panic!("missing the details mod"));
    assert!(slot.error().is_none(), "{:?}", slot.error());
    let mut found = Vec::new();
    texts(
        slot.view().unwrap_or_else(|| panic!("missing its view")),
        &mut found,
    );
    Ok(found.into_iter().map(str::to_owned).collect())
}

#[test]
fn a_focused_workspace_without_a_local_checkout_shows_the_empty_state() -> anyhow::Result<()> {
    let plain = shown()?;
    assert!(plain.iter().any(|text| text == "relay fix"), "{plain:?}");
    assert!(
        plain.iter().any(|text| text == "No local checkout"),
        "{plain:?}"
    );
    Ok(())
}

#[test]
fn a_workspace_without_a_local_folder_falls_back_to_its_trigger_folder() {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(fixture.path().join("mods/details")).unwrap();
    std::fs::create_dir_all(fixture.path().join("components")).unwrap();
    let source = std::fs::read_to_string(app.join("mods/details/main.luau")).unwrap();
    let source = source.replace(
        "local state = previous or {}",
        "local state = { tab = \"sessions\" }",
    );
    std::fs::write(fixture.path().join("mods/details/main.luau"), source).unwrap();
    std::fs::write(fixture.path().join("components/commit-graph.luau"),
        r#"return component {title="Graph", category="Tests", description="Unused graph", build=function(_) return ui.text {"Graph"} end}"#).unwrap();
    let mut workspace = Workspace::open(Roots::new([fixture.path().to_path_buf()]), true);
    workspace.set_host(
        "sheprd",
        Data::map([
            ("agents", Data::List(Vec::new())),
            (
                "workspaces",
                Data::List(vec![Data::map([
                    ("id", "w1".into()),
                    ("focused", true.into()),
                    ("label", "App".into()),
                    ("folder", "/project".into()),
                ])]),
            ),
        ]),
    );
    workspace.set_host(
        "sheprd_details",
        Data::map([
            ("scope", "/project".into()),
            (
                "sessions",
                Data::map([
                    (
                        "rows",
                        Data::List(vec![Data::map([
                            ("id", "1".into()),
                            ("title", "Triggered session".into()),
                            ("agent", "opencode".into()),
                            ("folder", "/project".into()),
                            ("date", "2026-12-02 14:30".into()),
                        ])]),
                    ),
                    ("total", 1.into()),
                ]),
            ),
        ]),
    );
    workspace.flush();
    let slot = workspace.slot("details").unwrap();
    assert!(slot.error().is_none(), "{:?}", slot.error());
    let mut texts = Vec::new();
    inspect(slot.view().unwrap(), &mut texts, &mut Vec::new());
    assert!(
        texts.contains(&"Triggered session".to_owned()),
        "missing the session for {texts:?}"
    );
    assert!(!texts.contains(&"No local folder".to_owned()), "{texts:?}");
}
