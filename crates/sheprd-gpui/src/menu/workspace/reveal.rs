use super::{Label, WorkspaceMenuAction};
use crate::SheprdWindow;
use gpui::Context;

impl SheprdWindow {
    /// The reveal action and its platform-specific wording, for local paths.
    pub(super) fn reveal_item(&self) -> Option<(WorkspaceMenuAction, Label)> {
        if self.selected_is_remote()
            || self
                .menu
                .target
                .as_ref()
                .is_none_or(|target| target.cwd.trim().is_empty())
        {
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
    pub(super) fn reveal_workspace_target(&mut self, cx: &mut Context<Self>) {
        if let Some(target) = &self.menu.target
            && !target.cwd.trim().is_empty()
        {
            crate::settings_window::pages::reveal_path(std::path::PathBuf::from(&target.cwd), cx);
        }
    }
}
