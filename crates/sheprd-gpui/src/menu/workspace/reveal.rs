use super::{Label, WorkspaceMenuAction};
use crate::SheprdWindow;
use gpui::{prelude::*, *};

impl SheprdWindow {
    /// The reveal action and its platform-specific wording, for local paths.
    pub(super) fn reveal_item(&self) -> Option<(WorkspaceMenuAction, Label)> {
        if self.selected_is_remote() {
            return None;
        }
        #[cfg(target_os = "macos")]
        {
            Some((
                WorkspaceMenuAction::RevealInFileManager,
                Label::REVEAL_IN_FINDER,
            ))
        }
        #[cfg(target_os = "linux")]
        {
            Some((
                WorkspaceMenuAction::RevealInFileManager,
                Label::REVEAL_IN_FILE_MANAGER,
            ))
        }
    }

    /// Reveals the menu target's folder in Finder or the system file manager.
    pub(super) fn reveal_workspace_target(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(target) = &self.menu.target {
            crate::settings_window::reveal_path(std::path::PathBuf::from(&target.cwd), cx);
        }
        self.dismiss_menu(window, cx);
    }
}
