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

fn open(devices: Vec<Data>) -> Workspace {
    let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    let mut workspace = Workspace::open(Roots::new([app]), true);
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
fn search_finds_a_session_in_a_folded_device() {
    let mut workspace = open(vec![Data::map([
        ("id", "remote".into()),
        ("label", "Remote".into()),
        ("collapsed", true.into()),
        ("workspaces", Data::List(Vec::new())),
        (
            "all_workspaces",
            Data::List(vec![session(
                "w",
                "Needle",
                Some("/projects/code/w"),
                "idle",
            )]),
        ),
    ])]);
    assert!(!shown(&workspace).iter().any(|text| text == "Needle"));
    workspace.send(
        "worktrees",
        "worktrees",
        Data::map([("query", true.into()), ("value", "Needle".into())]),
    );
    workspace.flush();
    assert!(shown(&workspace).iter().any(|text| text == "Needle"));
}

#[test]
fn filter_button_restores_the_last_combination_and_today_click_filters() {
    let mut workspace = fixture();
    click(&mut workspace, "filter".into());
    assert!(!shown(&workspace).iter().any(|text| text == "Idle"));
    click(&mut workspace, "filter".into());
    assert!(shown(&workspace).iter().any(|text| text == "Idle"));
    click(&mut workspace, "filter".into());
    assert!(!shown(&workspace).iter().any(|text| text == "Idle"));
    // Default selection is working + blocked. Add idle, then suspend it.
    click(
        &mut workspace,
        Data::map([("status_filter", "idle".into())]),
    );
    assert!(shown(&workspace).iter().any(|text| text == "Idle"));
    click(&mut workspace, "filter".into());
    assert!(shown(&workspace).iter().any(|text| text == "Idle"));
    click(&mut workspace, "filter".into());
    assert!(shown(&workspace).iter().any(|text| text == "Idle"));
    click(&mut workspace, Data::map([("today", true.into())]));
    let strings = shown(&workspace);
    assert!(strings.iter().any(|text| text == "Working"));
    assert!(
        !strings
            .iter()
            .any(|text| text == "Blocked" || text == "Idle")
    );
    click(&mut workspace, "filter".into());
    assert!(shown(&workspace).iter().any(|text| text == "Blocked"));
    click(&mut workspace, "filter".into());
    assert!(!shown(&workspace).iter().any(|text| text == "Blocked"));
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
fn status_chips_share_one_non_wrapping_row() {
    fn find(node: &Node) -> bool {
        let Node::Stack(stack) = node else {
            return false;
        };
        let chips: Vec<_> = stack
            .children
            .iter()
            .filter_map(|child| {
                let Node::Stack(child) = child else {
                    return None;
                };
                child.action.as_ref().and_then(|action| match action {
                    Action::Send { msg, .. }
                        if msg.get("status_filter").is_some() || msg.get("today").is_some() =>
                    {
                        Some(child)
                    }
                    _ => None,
                })
            })
            .collect();
        if chips.len() == 7 {
            assert!(!stack.wrap);
            assert!(chips.iter().all(|chip| chip.frame.width == Some(22.)));
            return true;
        }
        stack.children.iter().any(find)
    }
    let mut workspace = fixture();
    click(&mut workspace, "filter".into());
    assert!(find(workspace.slot("worktrees").unwrap().view().unwrap()));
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
