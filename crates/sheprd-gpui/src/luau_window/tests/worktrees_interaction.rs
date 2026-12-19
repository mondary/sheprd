//! Exercise the actions drawn by Spaces, not just pre-filled filter state.
use super::{Data, Node, Roots, Workspace, problems, session, texts, today_session};
use moonframe::moonframe_core::Action;

fn device(id: &str, label: &str, rows: Vec<Data>) -> Data {
    Data::map([
        ("id", id.into()),
        ("label", label.into()),
        ("workspaces", Data::List(rows)),
    ])
}

fn open_in(devices: Vec<Data>, language: &str) -> Workspace {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let mut workspace = Workspace::open(Roots::new([app]), true);
    workspace.set_languages(&[language]);
    workspace.set_host(
        "sheprd",
        Data::map([
            ("devices", Data::List(devices)),
            ("workspaces", Data::List(Vec::new())),
            ("agents", Data::List(Vec::new())),
        ]),
    );
    workspace.flush();
    workspace
}

fn open(devices: Vec<Data>) -> Workspace {
    open_in(devices, "en-US")
}

fn shown(workspace: &Workspace) -> Vec<String> {
    let slot = workspace.slot("worktrees").unwrap();
    assert!(slot.error().is_none(), "{:?}", slot.error());
    let view = slot.view().unwrap();
    let mut errors = Vec::new();
    problems(view, &mut errors);
    assert!(errors.is_empty(), "{errors:?}");
    let mut strings = Vec::new();
    texts(view, &mut strings);
    strings.into_iter().map(str::to_owned).collect()
}

fn action(node: &Node, message: &Data) -> Option<Action> {
    if let Node::Stack(stack) = node {
        if let Some(Action::Send { msg, .. }) = &stack.action
            && msg == message
        {
            return stack.action.clone();
        }
        return stack
            .children
            .iter()
            .find_map(|child| action(child, message));
    }
    None
}

fn click(workspace: &mut Workspace, message: Data) {
    let view = workspace.slot("worktrees").unwrap().view().unwrap();
    let action = action(view, &message).unwrap_or_else(|| panic!("missing button {message:?}"));
    workspace.dispatch("worktrees", &action);
    workspace.flush();
}

fn fixture() -> Workspace {
    open(vec![device(
        "local",
        "Local",
        vec![
            today_session("working", "Working", Some("/projects/code/a"), "working"),
            session("blocked", "Blocked", Some("/projects/code/b"), "blocked"),
            session("idle", "Idle", Some("/projects/quiet/c"), "idle"),
        ],
    )])
}

#[test]
fn filter_choices_are_exclusive_and_opening_applies_nothing() {
    let mut workspace = fixture();
    // Opening the panel shows every session: it does not bring back a
    // selection from an earlier visit.
    click(&mut workspace, "filter".into());
    let opened = shown(&workspace);
    for session in ["Working", "Blocked", "Idle"] {
        assert!(opened.iter().any(|text| text == session), "{opened:?}");
    }
    click(&mut workspace, "filter".into());
    assert!(shown(&workspace).iter().any(|text| text == "Idle"));

    // A status and Today are two exclusive choices: picking one clears the
    // other, so the list never combines them by accident.
    click(&mut workspace, "filter".into());
    click(
        &mut workspace,
        Data::map([("status_filter", "working".into())]),
    );
    let working = shown(&workspace);
    assert!(working.iter().any(|text| text == "Working"), "{working:?}");
    assert!(
        !working
            .iter()
            .any(|text| text == "Blocked" || text == "Idle"),
        "{working:?}"
    );

    click(&mut workspace, Data::map([("today", true.into())]));
    let today = shown(&workspace);
    assert!(today.iter().any(|text| text == "Working"), "{today:?}");
    assert!(
        !today.iter().any(|text| text == "Blocked" || text == "Idle"),
        "{today:?}"
    );

    click(
        &mut workspace,
        Data::map([("status_filter", "blocked".into())]),
    );
    let blocked = shown(&workspace);
    assert!(blocked.iter().any(|text| text == "Blocked"), "{blocked:?}");
    assert!(
        !blocked
            .iter()
            .any(|text| text == "Working" || text == "Idle"),
        "{blocked:?}"
    );

    click(&mut workspace, Data::map([("status_filter", "all".into())]));
    let all = shown(&workspace);
    for session in ["Working", "Blocked", "Idle"] {
        assert!(all.iter().any(|text| text == session), "{all:?}");
    }
}

#[test]
fn toggling_today_scopes_the_workspace_shortcuts_to_today_rows() {
    let mut workspace = fixture();
    workspace.take_outbox();
    click(&mut workspace, Data::map([("today", true.into())]));
    let sent: Vec<_> = workspace
        .take_outbox()
        .into_iter()
        .filter(|(_, _, message)| message.get("workspace_today_filter").is_some())
        .collect();
    assert_eq!(sent.len(), 1, "Today toggle must tell the host");
    assert_eq!(
        sent[0]
            .2
            .get("workspace_today_filter")
            .and_then(Data::as_bool),
        Some(true)
    );

    // A search ignores Today in the list, so the shortcut scope opens too.
    workspace.send(
        "test",
        "worktrees",
        Data::map([("query", true.into()), ("value", "quiet".into())]),
    );
    workspace.flush();
    let sent = workspace
        .take_outbox()
        .into_iter()
        .find(|(_, _, message)| message.get("workspace_today_filter").is_some());
    assert_eq!(
        sent.and_then(|(_, _, message)| message.get("workspace_today_filter")?.as_bool()),
        Some(false)
    );

    workspace.send("test", "worktrees", Data::map([("today", false.into())]));
    workspace.flush();
    let sent = workspace
        .take_outbox()
        .into_iter()
        .find(|(_, _, message)| message.get("workspace_today_filter").is_some());
    assert_eq!(
        sent.and_then(|(_, _, message)| message.get("workspace_today_filter")?.as_bool()),
        Some(false)
    );
}

#[test]
fn a_pinned_lead_does_not_bypass_the_today_filter() {
    let mut workspace = fixture();
    click(
        &mut workspace,
        Data::map([(
            "set_lead",
            Data::map([
                ("group", "local\0/projects/code".into()),
                ("session", "blocked".into()),
            ]),
        )]),
    );
    click(&mut workspace, "filter".into());
    click(&mut workspace, Data::map([("today", true.into())]));
    assert!(!shown(&workspace).iter().any(|text| text == "Blocked"));
}

#[test]
fn a_pinned_project_stays_in_today_without_activity() {
    let mut workspace = fixture();
    let pin = Data::map([("pin_group", "local\0/projects/quiet".into())]);
    click(&mut workspace, pin.clone());
    click(&mut workspace, "filter".into());
    click(&mut workspace, Data::map([("today", true.into())]));
    let today = shown(&workspace);
    assert!(today.iter().any(|text| text == "Working"), "{today:?}");
    assert!(today.iter().any(|text| text == "Idle"), "{today:?}");

    // The pin speaks to Today only: another status filter still hides it.
    click(
        &mut workspace,
        Data::map([("status_filter", "blocked".into())]),
    );
    let blocked = shown(&workspace);
    assert!(!blocked.iter().any(|text| text == "Idle"), "{blocked:?}");
    assert!(blocked.iter().any(|text| text == "Blocked"), "{blocked:?}");

    click(&mut workspace, Data::map([("today", true.into())]));
    click(&mut workspace, pin);
    let unpinned = shown(&workspace);
    assert!(unpinned.iter().any(|text| text == "Working"), "{unpinned:?}");
    assert!(!unpinned.iter().any(|text| text == "Idle"), "{unpinned:?}");
}

#[test]
fn several_sessions_can_be_leads_of_the_same_group() {
    let mut workspace = open(vec![device(
        "local",
        "Local",
        vec![
            session("a", "Alpha", Some("/projects/code/a"), "idle"),
            session("b", "Beta", Some("/projects/code/b"), "idle"),
            session("c", "Gamma", Some("/projects/code/c"), "idle"),
        ],
    )]);
    let group = "local\0/projects/code";
    let lead = |session: &str| {
        Data::map([(
            "set_lead",
            Data::map([("group", group.into()), ("session", session.into())]),
        )])
    };
    let position = |workspace: &Workspace, label: &str| {
        shown(workspace)
            .iter()
            .position(|text| text == label)
            .unwrap_or_else(|| panic!("missing {label}"))
    };

    click(&mut workspace, lead("b"));
    click(&mut workspace, lead("c"));
    let view = shown(&workspace);
    let beta = view.iter().position(|text| text == "Beta").unwrap();
    let gamma = view.iter().position(|text| text == "Gamma").unwrap();
    let alpha = view.iter().position(|text| text == "Alpha").unwrap();
    assert!(beta < alpha && gamma < alpha, "{view:?}");
    assert!(view.iter().any(|text| text == "lead"), "{view:?}");

    // Clicking a filled star removes only that session from the leads.
    click(&mut workspace, lead("b"));
    assert!(position(&workspace, "Gamma") < position(&workspace, "Alpha"));
    assert!(position(&workspace, "Alpha") < position(&workspace, "Beta"));
}

#[test]
fn filters_name_the_all_and_today_choices() {
    let mut workspace = fixture();
    click(&mut workspace, "filter".into());
    let strings = shown(&workspace);
    assert!(strings.iter().any(|text| text == "All"), "{strings:?}");
    assert!(
        strings.iter().any(|text| text == "Today · any status"),
        "{strings:?}"
    );
    // Today is its own labelled row, not one more status dot whose meaning
    // only the tooltip explains.
    assert_eq!(
        strings
            .iter()
            .filter(|text| *text == "Today · any status")
            .count(),
        1,
        "{strings:?}"
    );
}

#[test]
fn spaces_labels_are_translated_in_french() {
    let mut workspace = open_in(
        vec![device(
            "local",
            "Local",
            vec![session("working", "Working", Some("/projects/code/a"), "working")],
        )],
        "fr",
    );
    click(&mut workspace, "filter".into());
    let strings = shown(&workspace);
    for expected in ["Espaces", "Aujourd’hui", "Tous", "Aujourd’hui · tous statuts"] {
        assert!(
            strings.iter().any(|text| text == expected),
            "missing {expected}: {strings:?}"
        );
    }
}

#[test]
fn remote_root_and_identical_paths_stay_in_separate_device_sections() {
    fn remote(id: &str, endpoint: &str, folder: &str) -> Data {
        let Data::Map(mut fields) = session(id, id, None, "idle") else {
            unreachable!()
        };
        fields.insert("endpoint".into(), endpoint.into());
        fields.insert("folder".into(), folder.into());
        Data::Map(fields)
    }
    let mut workspace = open(vec![
        device(
            "local",
            "Local",
            vec![session(
                "local",
                "Local project",
                Some("/projects/code/local"),
                "idle",
            )],
        ),
        device(
            "ssh:pkcli",
            "PKCLI",
            vec![
                remote("remote", "ssh:pkcli", "/projects/code/remote"),
                remote("root", "ssh:pkcli", "/"),
            ],
        ),
    ]);
    let strings = shown(&workspace);
    assert!(strings.iter().any(|text| text == "Local"));
    assert!(strings.iter().any(|text| text == "PKCLI"));
    assert!(strings.iter().any(|text| text == "/"));
    assert!(!strings.iter().any(|text| text == "Sans dossier"));
    assert_eq!(strings.iter().filter(|text| *text == "code").count(), 2);
    click(
        &mut workspace,
        Data::map([("fold_group", "local\0/projects/code".into())]),
    );
    let strings = shown(&workspace);
    assert!(!strings.iter().any(|text| text == "Local project"));
    assert!(strings.iter().any(|text| text == "remote"));
}
