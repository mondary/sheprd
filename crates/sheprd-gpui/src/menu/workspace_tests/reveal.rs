use super::*;

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_local_workspace_menu_reveals_its_folder(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = sidebar::layout_tests::fixture_window(window, cx);
        view.live.status = crate::state::ConnectionStatus::Connected;
        view
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_workspace_menu("w3", Default::default(), window, cx);
            assert!(
                view.workspace_items()
                    .iter()
                    .any(|(action, _)| *action == WorkspaceMenuAction::RevealInFileManager)
            );
            view.menu.target.as_mut().unwrap().cwd.clear();
            assert!(
                !view
                    .workspace_items()
                    .iter()
                    .any(|(action, _)| *action == WorkspaceMenuAction::RevealInFileManager)
            );
        })
    });
}
