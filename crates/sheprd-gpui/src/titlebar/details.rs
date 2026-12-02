//! The details pane's fixed trailing titlebar toggle. Its slot stays at the
//! upper-right as the pane moves between hidden, right and left.

use super::SIDEBAR_TOGGLE_SIZE;
use crate::{direction::Logical, i18n::fl, preferences::DetailsPosition, window::SheprdWindow};
use gpui::{prelude::*, *};

/// The glyph's size, as the icons before it on the bar draw theirs.
const GLYPH_WIDTH: f32 = 16.;
const GLYPH_HEIGHT: f32 = 12.;
/// Room after the toggle, so its glyph clears the window's rounded corner
/// as far as the account avatar before it clears its slot's end.
const TRAILING: f32 = 4.;

impl SheprdWindow {
    pub(crate) fn details_toggle(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("toggle-details")
            .debug_selector(|| "toggle-details".into())
            .role(Role::Button)
            .aria_label(fl!("titlebar-details"))
            .aria_expanded(self.details_position.visible())
            .map(|control| self.chrome_stop(crate::window::chrome_focus::Region::TitleBar, control))
            .flex_none()
            .self_center()
            .me(px(TRAILING))
            .size(px(SIDEBAR_TOGGLE_SIZE))
            .row()
            .items_center()
            .justify_center()
            .rounded(px(crate::config::corners::CONTROL))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(self.theme.active)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.details_position = this.details_position.next();
                this.save_chrome();
                cx.notify();
            }))
            .child(details_glyph(self.details_position, &self.theme))
            .into_any_element()
    }
}

/// A constant-size outline: the panel's position changes inside the glyph,
/// never the button's titlebar slot.
fn details_glyph(position: DetailsPosition, theme: &crate::config::Theme) -> Div {
    let visible = position.visible();
    let ink = rgb(if visible {
        theme.foreground
    } else {
        theme.muted
    });
    div()
        .debug_selector(|| "toggle-details-glyph".into())
        .w(px(GLYPH_WIDTH))
        .h(px(GLYPH_HEIGHT))
        .flex_none()
        .border_1()
        .border_color(ink)
        .rounded(px(2.))
        .row()
        .when(position == DetailsPosition::Left, |frame| {
            frame.justify_start()
        })
        .when(position != DetailsPosition::Left, |frame| {
            frame.justify_end()
        })
        .when(visible, |frame| {
            frame.child(
                div()
                    .debug_selector(|| "toggle-details-glyph-panel".into())
                    .w(px(5.))
                    .h_full()
                    .border_s(px(1.))
                    .border_color(ink)
                    .bg(ink),
            )
        })
}
