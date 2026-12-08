//! Load the real shell and check the ancestors of its native page region.
use moonframe::{
    Data,
    moonframe_core::{Node, Pane, Roots, Workspace},
};
use std::path::PathBuf;

fn contains_body(node: &Node) -> bool {
    let (found, background) = match node {
        Node::View(view) => (
            view.name == "sheprd" && view.id == "body",
            view.look.style.background,
        ),
        Node::Stack(stack) => (
            stack.children.iter().any(contains_body),
            stack.look.style.background,
        ),
        Node::Split(split) => {
            return split.panes.iter().any(|pane| {
                let found = pane.children.iter().any(contains_body);
                if found {
                    assert!(
                        pane.look.style.background.is_none(),
                        "pane covers native page"
                    );
                }
                found
            });
        }
        _ => return false,
    };
    if found {
        assert!(
            background.is_none(),
            "shell ancestor covers native page: {node:?}"
        );
    }
    found
}

#[test]
fn shell_leaves_native_pages_unpainted() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    for dark in [false, true] {
        let mut workspace = Workspace::open(Roots::new([root.clone()]), dark);
        // Supply an actual opaque color so an accidental shell background
        // cannot disappear merely because its provider has not started.
        workspace.set_host(
            "sheprd_theme",
            Data::map([("background", "#101419".into())]),
        );
        assert!(
            workspace.shell().error().is_none(),
            "{:?}",
            workspace.shell().error()
        );
        assert!(workspace.shell().view().is_some_and(contains_body));
    }
}

fn holds_details(node: &Node) -> bool {
    match node {
        Node::Mount(name) => name == "details",
        Node::Stack(stack) => stack.children.iter().any(holds_details),
        Node::Split(split) => split
            .panes
            .iter()
            .any(|pane| pane.children.iter().any(holds_details)),
        _ => false,
    }
}

fn details_pane(node: &Node) -> Option<&Pane> {
    match node {
        Node::Split(split) => split.panes.iter().find_map(|pane| {
            if pane.children.iter().any(holds_details) {
                Some(pane)
            } else {
                pane.children.iter().find_map(details_pane)
            }
        }),
        Node::Stack(stack) => stack.children.iter().find_map(details_pane),
        Node::Panel(panel) => panel.children.iter().find_map(details_pane),
        Node::List(list) => list.rows.iter().find_map(details_pane),
        _ => None,
    }
}

/// The Details column resizes from its inner edge like the sidebar: it keeps
/// its width when the window resizes, and its bounds leave room to drag.
#[test]
fn details_pane_is_resizable_on_either_side() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("moonframe/app");
    for left in [false, true] {
        let mut workspace = Workspace::open(Roots::new([root.clone()]), true);
        workspace.set_host(
            "sheprd",
            Data::map([
                ("agents", Data::List(Vec::new())),
                ("details_left", left.into()),
                ("details_visible", true.into()),
                ("moonframe_tools", true.into()),
                ("workspaces", Data::List(Vec::new())),
            ]),
        );
        workspace.set_host(
            "sheprd_theme",
            Data::map([("background", "#101419".into())]),
        );
        workspace.flush();
        let slot = workspace.shell();
        assert!(slot.error().is_none(), "{:?}", slot.error());
        let pane = details_pane(slot.view().expect("shell view")).expect("details pane");
        assert_eq!(pane.size, Some(300.));
        assert_eq!(pane.min, Some(240.));
        assert_eq!(pane.max, Some(640.));
        assert!(pane.fixed);
        assert!(pane.min < pane.max, "the Details pane must be resizable");
    }
}
