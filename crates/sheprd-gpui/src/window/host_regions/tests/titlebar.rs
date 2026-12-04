use super::*;
use gpui::{Entity, Render};

/// Draws the main window's `titlebar` region, as a host's view does.
struct TitleBarRegion {
    view: Entity<SheprdWindow>,
}

struct DetailsToggleRegion {
    view: Entity<SheprdWindow>,
}

impl Render for DetailsToggleRegion {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.view.update(cx, |view, cx| {
            view.render_region(Region::DetailsToggle, window, cx)
        })
    }
}

#[gpui::test]
fn the_right_pane_toggle_stays_at_the_end_and_changes_position(cx: &mut TestAppContext) {
    let (region, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| {
            let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
            view.hosted = true;
            view.details_position = crate::preferences::DetailsPosition::Right;
            view
        });
        DetailsToggleRegion { view }
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let toggle = cx
        .debug_bounds("toggle-details")
        .expect("right pane toggle");
    let width = cx.update(|window, _| window.viewport_size().width);
    assert!(width - toggle.right() <= px(6.));
    cx.simulate_click(toggle.center(), Default::default());
    let position = region.read_with(cx, |region, cx| region.view.read(cx).details_position);
    assert_eq!(position, crate::preferences::DetailsPosition::Hidden);
}

impl Render for TitleBarRegion {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.view.update(cx, |view, cx| {
            view.render_region(Region::TitleBar, window, cx)
        })
    }
}

#[gpui::test]
fn the_title_bar_region_ends_with_the_details_toggle_and_reports_its_width(
    cx: &mut TestAppContext,
) {
    let (region, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| {
            let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
            view.hosted = true;
            view
        });
        TitleBarRegion { view }
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // Measured as it was drawn, so the strip can leave it free.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let view = region.read_with(cx, |region, _| region.view.clone());
    assert!(view.read_with(cx, |view, _| view.titlebar_width) > 0.);

    // Legacy layouts keep the toggle. The stock layout follows Moonframe tools.
    assert!(cx.debug_bounds("toggle-details").is_some());
    for enabled in [false, true] {
        view.update(cx, |view, cx| {
            view.hosted_full_header = Some(false);
            view.config.features.moonframe_tools = enabled;
            view.details_position = crate::preferences::DetailsPosition::Left;
            cx.notify();
        });
        region.update(cx, |_, cx| cx.notify());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(cx.debug_bounds("toggle-details").is_some(), enabled);
    }
    view.update(cx, |view, cx| {
        view.details_position = crate::preferences::DetailsPosition::Right;
        cx.notify();
    });
    region.update(cx, |_, cx| cx.notify());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("toggle-details").is_none(),
        "the right-hand pane owns the toggle"
    );
    view.update(cx, |view, cx| {
        view.hosted_full_header = None;
        view.details_position = crate::preferences::DetailsPosition::Right;
        cx.notify();
    });
    region.update(cx, |_, cx| cx.notify());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let toggle = cx.debug_bounds("toggle-details").unwrap();
    let toggle_slot = toggle.clone();
    // The glyph clears the bar's end, and the window's rounded corner, as
    // far as the account avatar before it clears its own slot's end, and is
    // no taller than the bar's other icons.
    let glyph = cx.debug_bounds("toggle-details-glyph").unwrap();
    let avatar = cx.debug_bounds("titlebar-avatar-circle").unwrap();
    let slot = cx.debug_bounds("titlebar-account-slot").unwrap();
    let end = cx.update(|window, _| window.viewport_size().width);
    assert!(end - glyph.right() >= slot.right() - avatar.right());
    assert!(glyph.size.height <= px(14.));
    for expected in [(false, false), (true, true), (true, false), (false, false)] {
        cx.simulate_click(toggle.center(), Default::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(cx.debug_bounds("toggle-details"), Some(toggle_slot));
        let shown = view.update(cx, |view, cx| {
            let state = view.hosted_state(cx).main;
            (
                state["details_visible"].as_bool().unwrap(),
                state["details_left"].as_bool().unwrap(),
            )
        });
        assert_eq!(shown, expected);
        let panel = cx.debug_bounds("toggle-details-glyph-panel");
        match expected {
            (false, false) => assert!(panel.is_none(), "hidden pane has no panel mark"),
            (true, true) => {
                let panel = panel.expect("left pane icon");
                assert!(panel.left() <= glyph.left() + px(1.));
            }
            (true, false) => {
                let panel = panel.expect("right pane icon");
                assert!(panel.left() > glyph.left());
            }
            (false, true) => unreachable!("no hidden-left state"),
        }
    }
}
