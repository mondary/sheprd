//! Automatic folder groups, filters and the collapsed rail in Spaces.
use super::Data;
use moonframe::moonframe_core::{Node, Roots, Workspace};

#[path = "worktrees_interaction.rs"]
mod interaction;

fn problems(node: &Node, found: &mut Vec<String>) {
    match node {
        Node::Problem(message) => found.push(message.clone()),
        Node::Stack(stack) => {
            for child in &stack.children {
                problems(child, found);
            }
        }
        Node::Panel(panel) => {
            for child in panel.actions.iter().chain(&panel.children) {
                problems(child, found);
            }
        }
        Node::Split(split) => {
            for pane in &split.panes {
                if !pane.asleep() {
                    for child in &pane.children {
                        problems(child, found);
                    }
                }
            }
        }
        Node::List(list) => {
            for child in &list.rows {
                problems(child, found);
            }
        }
        _ => {}
    }
}

fn texts<'a>(node: &'a Node, found: &mut Vec<&'a str>) {
    match node {
        Node::Text(text) => found.push(&text.text),
        Node::Badge(badge) => found.push(&badge.text),
        Node::Stack(stack) => {
            for child in &stack.children {
                texts(child, found);
            }
        }
        _ => {}
    }
}

fn session(id: &str, label: &str, folder: Option<&str>, status: &str) -> Data {
    let mut fields = vec![
        ("id", id.into()),
        ("endpoint", "local".into()),
        ("label", label.into()),
        ("agent_status", status.into()),
        ("focused", false.into()),
        ("linked", false.into()),
        ("child", false.into()),
        ("added", "0".into()),
        ("removed", "0".into()),
    ];
    if let Some(folder) = folder {
        fields.push(("local_folder", folder.into()));
        fields.push(("project_key", folder.into()));
    }
    Data::map(fields)
}

fn today_session(id: &str, label: &str, folder: Option<&str>, status: &str) -> Data {
    let Data::Map(mut fields) = session(id, label, folder, status) else {
        unreachable!()
    };
    fields.insert("worked_today".into(), true.into());
    Data::Map(fields)
}

fn used_session(id: &str, label: &str, folder: Option<&str>, status: &str) -> Data {
    let Data::Map(mut fields) = session(id, label, folder, status) else {
        unreachable!()
    };
    fields.insert("used_today".into(), true.into());
    Data::Map(fields)
}

fn focused_session(id: &str, label: &str, folder: Option<&str>, status: &str) -> Data {
    let Data::Map(mut fields) = session(id, label, folder, status) else {
        unreachable!()
    };
    fields.insert("focused".into(), true.into());
    Data::Map(fields)
}

/// The mod's own view over one device whose sessions span three folders.
fn shown(patches: &[(&str, &str)], sidebar_visible: bool) -> (Vec<String>, Vec<String>) {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir().unwrap();
    let mods = fixture.path().join("mods/worktrees");
    std::fs::create_dir_all(&mods).unwrap();
    let mut source = std::fs::read_to_string(app.join("mods/worktrees/main.luau")).unwrap();
    for (from, to) in patches {
        assert!(source.contains(from), "patch target missing: {from}");
        source = source.replace(from, to);
    }
    std::fs::write(mods.join("main.luau"), source).unwrap();
    let mut workspace = Workspace::open(Roots::new([app, fixture.path().to_path_buf()]), true);
    workspace.set_languages(&["en-US"]);
    let rows = Data::List(vec![
        session(
            "webstore",
            "webstore-audit",
            Some("/Users/me/PROJECTS/Chrome/webstore-audit"),
            "working",
        ),
        session(
            "ext-a",
            "Ext A",
            Some("/Users/me/PROJECTS/Chrome/ext-a"),
            "working",
        ),
        session(
            "ext-b",
            "Ext B",
            Some("/Users/me/PROJECTS/Chrome/ext-b"),
            "blocked",
        ),
        session(
            "sheprd",
            "SheprdPK",
            Some("/Users/me/PROJECTS/Macos/Macos_SheprdPK"),
            "idle",
        ),
        session("scratch", "scratch", None, "unknown"),
    ]);
    workspace.set_host(
        "sheprd",
        Data::map([
            ("agents", Data::List(Vec::new())),
            (
                "devices",
                Data::List(vec![Data::map([
                    ("id", "local".into()),
                    ("label", "Local".into()),
                    ("selected", true.into()),
                    ("workspaces", rows.clone()),
                ])]),
            ),
            ("workspaces", rows),
            ("sidebar_visible", sidebar_visible.into()),
        ]),
    );
    workspace.flush();
    let slot = workspace
        .slot("worktrees")
        .unwrap_or_else(|| panic!("missing the worktrees mod"));
    assert!(slot.error().is_none(), "{:?}", slot.error());
    let view = slot.view().unwrap_or_else(|| panic!("missing its view"));
    let mut strings = Vec::new();
    texts(view, &mut strings);
    let mut found = Vec::new();
    problems(view, &mut found);
    (strings.into_iter().map(str::to_owned).collect(), found)
}

#[test]
fn sessions_group_themselves_by_parent_folder() {
    let (shown, marked) = shown(&[], true);
    for name in ["Chrome", "Macos", "No folder"] {
        assert!(
            shown.iter().any(|text| text == name),
            "missing {name}: {shown:?}"
        );
    }
    assert!(marked.is_empty(), "{marked:?}");
}

#[test]
fn a_state_filter_hides_groups_without_a_match() {
    let (shown, marked) = shown(
        &[("status_filters = {},", "status_filters = { \"blocked\" },")],
        true,
    );
    assert!(shown.iter().any(|text| text == "Chrome"), "{shown:?}");
    assert!(!shown.iter().any(|text| text == "Macos"), "{shown:?}");
    assert!(
        !shown.iter().any(|text| text == "Sans dossier"),
        "{shown:?}"
    );
    assert!(
        shown
            .iter()
            .any(|text| text.contains("hidden by the filter")),
        "{shown:?}"
    );
    assert!(marked.is_empty(), "{marked:?}");
}

#[test]
fn a_filter_hides_the_focused_session_that_does_not_match() {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir().unwrap();
    let mods = fixture.path().join("mods/worktrees");
    std::fs::create_dir_all(&mods).unwrap();
    let mut source = std::fs::read_to_string(app.join("mods/worktrees/main.luau")).unwrap();
    source = source.replace("status_filters = {},", "status_filters = { \"blocked\" },");
    std::fs::write(mods.join("main.luau"), source).unwrap();
    let mut workspace = Workspace::open(Roots::new([app, fixture.path().to_path_buf()]), true);
    let rows = Data::List(vec![
        focused_session(
            "sheprd",
            "SheprdPK",
            Some("/Users/me/PROJECTS/Macos/Macos_SheprdPK"),
            "idle",
        ),
        session(
            "ext-b",
            "Ext B",
            Some("/Users/me/PROJECTS/Chrome/ext-b"),
            "blocked",
        ),
    ]);
    workspace.set_host(
        "sheprd",
        Data::map([
            ("agents", Data::List(Vec::new())),
            (
                "devices",
                Data::List(vec![Data::map([
                    ("id", "local".into()),
                    ("label", "Local".into()),
                    ("selected", true.into()),
                    ("workspaces", rows.clone()),
                ])]),
            ),
            ("workspaces", rows),
        ]),
    );
    workspace.flush();
    let slot = workspace.slot("worktrees").unwrap();
    assert!(slot.error().is_none(), "{:?}", slot.error());
    let mut strings = Vec::new();
    texts(slot.view().unwrap(), &mut strings);
    assert!(!strings.contains(&"Macos"), "{strings:?}");
    assert!(!strings.contains(&"SheprdPK"), "{strings:?}");
    assert!(strings.contains(&"Ext B"), "{strings:?}");
}

#[test]
fn a_work_today_filter_keeps_only_groups_with_activity() {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir().unwrap();
    let mods = fixture.path().join("mods/worktrees");
    std::fs::create_dir_all(&mods).unwrap();
    let mut source = std::fs::read_to_string(app.join("mods/worktrees/main.luau")).unwrap();
    source = source.replace("today = false,", "today = true,");
    std::fs::write(mods.join("main.luau"), source).unwrap();
    let mut workspace = Workspace::open(Roots::new([app, fixture.path().to_path_buf()]), true);
    let rows = Data::List(vec![
        today_session(
            "ext-a",
            "Ext A",
            Some("/Users/me/PROJECTS/Chrome/ext-a"),
            "idle",
        ),
        used_session(
            "used",
            "Used",
            Some("/Users/me/PROJECTS/Chrome/used"),
            "idle",
        ),
        session(
            "sheprd",
            "SheprdPK",
            Some("/Users/me/PROJECTS/Macos/Macos_SheprdPK"),
            "working",
        ),
    ]);
    workspace.set_host(
        "sheprd",
        Data::map([
            ("agents", Data::List(Vec::new())),
            (
                "devices",
                Data::List(vec![Data::map([
                    ("id", "local".into()),
                    ("label", "Local".into()),
                    ("selected", true.into()),
                    ("workspaces", rows.clone()),
                ])]),
            ),
            ("workspaces", rows),
        ]),
    );
    workspace.flush();
    let slot = workspace.slot("worktrees").unwrap();
    assert!(slot.error().is_none(), "{:?}", slot.error());
    let mut strings = Vec::new();
    texts(slot.view().unwrap(), &mut strings);
    assert!(strings.contains(&"Chrome"), "{strings:?}");
    assert!(strings.contains(&"Ext A"), "{strings:?}");
    assert!(strings.contains(&"Used"), "{strings:?}");
    assert!(!strings.contains(&"Macos"), "{strings:?}");
}

#[test]
fn opening_filters_changes_nothing_and_today_ignores_status() {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir().unwrap();
    let mods = fixture.path().join("mods/worktrees");
    std::fs::create_dir_all(&mods).unwrap();
    std::fs::copy(app.join("mods/worktrees/main.luau"), mods.join("main.luau")).unwrap();
    let mut workspace = Workspace::open(Roots::new([app, fixture.path().to_path_buf()]), true);
    let rows = Data::List(vec![
        today_session(
            "ext-a",
            "Ext A",
            Some("/Users/me/PROJECTS/Chrome/ext-a"),
            "idle",
        ),
        session(
            "sheprd",
            "SheprdPK",
            Some("/Users/me/PROJECTS/Macos/Macos_SheprdPK"),
            "working",
        ),
    ]);
    workspace.set_host(
        "sheprd",
        Data::map([
            ("agents", Data::List(Vec::new())),
            (
                "devices",
                Data::List(vec![Data::map([
                    ("id", "local".into()),
                    ("label", "Local".into()),
                    ("selected", true.into()),
                    ("workspaces", rows.clone()),
                ])]),
            ),
            ("workspaces", rows),
        ]),
    );
    workspace.flush();
    let shown = |workspace: &Workspace| {
        let slot = workspace.slot("worktrees").unwrap();
        assert!(slot.error().is_none(), "{:?}", slot.error());
        let mut strings = Vec::new();
        texts(slot.view().unwrap(), &mut strings);
        strings.into_iter().map(str::to_owned).collect::<Vec<_>>()
    };
    let both = shown(&workspace);
    assert!(both.contains(&"Ext A".to_owned()), "{both:?}");
    assert!(both.contains(&"SheprdPK".to_owned()), "{both:?}");

    // Opening the panel is not itself a filter: nothing the user had
    // selected elsewhere comes back.
    workspace.send("test", "worktrees", Data::String("filter".into()));
    workspace.flush();
    let open = shown(&workspace);
    assert!(open.contains(&"Ext A".to_owned()), "{open:?}");
    assert!(open.contains(&"SheprdPK".to_owned()), "{open:?}");

    // Today is a preset of its own: the idle session worked today stays,
    // the working one from another day goes, whatever its status.
    workspace.send("test", "worktrees", Data::map([("today", true.into())]));
    workspace.flush();
    let today = shown(&workspace);
    assert!(today.contains(&"Ext A".to_owned()), "{today:?}");
    assert!(!today.contains(&"SheprdPK".to_owned()), "{today:?}");

    // A status is another choice: it clears Today instead of combining.
    workspace.send(
        "test",
        "worktrees",
        Data::map([("status_filter", "working".into())]),
    );
    workspace.flush();
    let working = shown(&workspace);
    assert!(working.contains(&"SheprdPK".to_owned()), "{working:?}");
    assert!(!working.contains(&"Ext A".to_owned()), "{working:?}");

    workspace.send(
        "test",
        "worktrees",
        Data::map([("status_filter", "all".into())]),
    );
    workspace.flush();
    let all = shown(&workspace);
    assert!(all.contains(&"Ext A".to_owned()), "{all:?}");
    assert!(all.contains(&"SheprdPK".to_owned()), "{all:?}");
}

#[test]
fn a_pinned_lead_moves_first_without_warning_markers() {
    let (shown, marked) = shown(
        &[(
            "leads = previous and previous.leads or {},",
            "leads = { [\"/Users/me/PROJECTS/Chrome\"] = \"ext-b\" },",
        )],
        true,
    );
    let position = |label: &str| {
        shown
            .iter()
            .position(|text| text == label)
            .unwrap_or_else(|| panic!("missing {label}: {shown:?}"))
    };
    assert!(position("Ext B") < position("Ext A"), "{shown:?}");
    assert!(shown.iter().any(|text| text == "lead"), "{shown:?}");
    assert!(marked.is_empty(), "{marked:?}");
}

#[test]
fn a_collapsed_sidebar_keeps_the_project_tiles() {
    let (shown, marked) = shown(&[], false);
    assert!(marked.is_empty(), "{marked:?}");
    // The rail draws tiles, not the group tree.
    assert!(!shown.iter().any(|text| text == "Chrome"), "{shown:?}");
}

#[test]
fn a_pinned_project_is_restored_into_today() {
    let (shown, marked) = shown(
        &[
            ("today = false,", "today = true,"),
            (
                "pins = previous and previous.pins or {},",
                "pins = { [\"local\\0/Users/me/PROJECTS/Macos\"] = true },",
            ),
        ],
        true,
    );
    assert!(shown.iter().any(|text| text == "Macos"), "{shown:?}");
    assert!(shown.iter().any(|text| text == "SheprdPK"), "{shown:?}");
    assert!(!shown.iter().any(|text| text == "Chrome"), "{shown:?}");
    assert!(marked.is_empty(), "{marked:?}");
}

#[test]
fn a_search_finds_sessions_outside_the_active_today_filter() {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let fixture = tempfile::tempdir().unwrap();
    let mods = fixture.path().join("mods/worktrees");
    std::fs::create_dir_all(&mods).unwrap();
    std::fs::copy(app.join("mods/worktrees/main.luau"), mods.join("main.luau")).unwrap();
    let mut workspace = Workspace::open(Roots::new([app, fixture.path().to_path_buf()]), true);
    let rows = Data::List(vec![
        today_session(
            "today",
            "Today only",
            Some("/Users/me/PROJECTS/Today"),
            "working",
        ),
        session(
            "outside",
            "Outside project",
            Some("/Users/me/PROJECTS/Outside"),
            "idle",
        ),
    ]);
    workspace.set_host(
        "sheprd",
        Data::map([
            ("agents", Data::List(Vec::new())),
            (
                "devices",
                Data::List(vec![Data::map([
                    ("id", "local".into()),
                    ("label", "Local".into()),
                    ("selected", true.into()),
                    ("workspaces", rows.clone()),
                ])]),
            ),
            ("workspaces", rows),
        ]),
    );
    workspace.send("test", "worktrees", Data::map([("today", true.into())]));
    workspace.send(
        "test",
        "worktrees",
        Data::map([("query", true.into()), ("value", "outside".into())]),
    );
    workspace.flush();
    let slot = workspace.slot("worktrees").unwrap();
    assert!(slot.error().is_none(), "{:?}", slot.error());
    let mut strings = Vec::new();
    texts(slot.view().unwrap(), &mut strings);
    assert!(
        strings.iter().any(|text| *text == "Outside project"),
        "the search must reach a session outside Today: {strings:?}"
    );
    assert!(
        !strings.iter().any(|text| *text == "Today only"),
        "the unmatched Today session stays out: {strings:?}"
    );
}
