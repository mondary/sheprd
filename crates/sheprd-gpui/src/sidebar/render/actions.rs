use super::*;

impl SheprdWindow {
    pub(crate) fn sidebar_actions(&self, cx: &mut Context<Self>) -> Div {
        let font = &self.config.sidebar;
        let theme = &self.theme;
        let look = layout::for_config(&self.config, self.fill());
        let size = line_height(font) + 2. * look.density.footer_padding();
        let icon = (font.size * 0.8).clamp(12., 18.);
        let (foreground, surface) = (theme.foreground, theme.surface);
        div()
            .text_font(font)
            .text_size(px(font.size))
            .line_height(px(line_height(font)))
            .flex_none()
            .h(px(size))
            .px(px(look.content_x()))
            .row()
            .items_center()
            .justify_end()
            .text_color(rgb(theme.muted))
            .gap(px(20.))
            .child(
                div()
                    .id("new-workspace")
                    .debug_selector(|| "new-workspace".into())
                    .map(|button| self.sidebar_button(button, fl!("sidebar-new-workspace")))
                    .size(px(size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(crate::config::corners::SMALL))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(theme.active)))
                    .tooltip(move |_, cx| {
                        cx.new(|_| crate::menu::SettingsHint {
                            text: fl!("sidebar-new-workspace").into(),
                            foreground,
                            surface,
                        })
                        .into()
                    })
                    .child(svg().path("icons/terminal.svg").size(px(icon)))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.command(Command::Workspace, window, cx)
                    })),
            )
            .child(
                div()
                    .id("sidebar-menu")
                    .debug_selector(|| "sidebar-menu".into())
                    .map(|button| self.sidebar_button(button, fl!("sidebar-menu-label")))
                    .size(px(size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(crate::config::corners::SMALL))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(theme.active)))
                    .tooltip(move |_, cx| {
                        cx.new(|_| crate::menu::SettingsHint {
                            text: fl!("sidebar-menu-label").into(),
                            foreground,
                            surface,
                        })
                        .into()
                    })
                    .child(svg().path("icons/more.svg").size(px(icon)))
                    .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                        this.menu.anchor = event.position();
                        this.open_menu(window, cx);
                    })),
            )
    }
}
