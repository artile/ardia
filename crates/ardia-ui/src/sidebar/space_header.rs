use ardia_state::ProfileId;
use ardia_state::windows::WindowKind;
use ardia_theme::layout::sidebar;
use gpui::{AnyElement, FontWeight, MouseButton, SharedString, div, prelude::*};

use crate::msg::{MenuTarget, Msg};
use crate::primitives::a11y::Accessible;
use crate::primitives::icons::{Icon, icon};
use crate::scale::px;
use crate::sidebar::{clear_divider, row_look, tab_row};
use crate::window::chrome::Chrome;

pub const GROUP: &str = "space-header";
pub const NAME_SIZE: f32 = 13.0;
pub const CHEVRON: f32 = 16.0;
pub const CHEVRON_INK: f32 = 0.6;
pub const QUIET: f32 = 0.45;

pub fn shown(c: &Chrome) -> bool {
    ardia_theme::theme_look::arc_style()
        && c.window.kind != WindowKind::Incognito
        && !row_look::quiet(c)
}

pub fn space_header(c: &Chrome, profile: &ProfileId) -> AnyElement {
    let p = *c.p;
    let collapsed = clear_divider::pinned_collapsed(c, profile);
    let name = c
        .state
        .profile(profile.as_str())
        .map_or_else(SharedString::default, |shown| {
            SharedString::from(shown.name.clone())
        });
    let label = if collapsed {
        clear_divider::FOLD_TITLES.1
    } else {
        clear_divider::FOLD_TITLES.0
    };
    let glyph = if collapsed {
        Icon::ChevronRight
    } else {
        Icon::ChevronDown
    };
    let side = row_look::icon_size(c);
    let rest = p.text.opacity(QUIET);
    let emit = c.emit.clone();
    let target = profile.clone();
    div()
        .id(SharedString::from(format!("space-header:{profile}")))
        .a11y_button(SharedString::from(format!("{name}, {label}")))
        .aria_expanded(!collapsed)
        .debug_selector(|| "space-header".into())
        .group(GROUP)
        .flex_none()
        .h(px(sidebar::row_height()))
        .pl(px(sidebar::ROW_CONTENT_LEFT))
        .pr(px(sidebar::ROW_TRAILING))
        .rounded(px(row_look::chrome_radius()))
        .flex()
        .items_center()
        .gap(px(tab_row::title_gap()))
        .cursor_pointer()
        .text_color(rest)
        .hover(move |style| style.bg(p.tab_hover).text_color(p.text_tab))
        .active(move |style| style.bg(p.tab_pressed))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            cx.stop_propagation();
            emit.send(
                Msg::Menu(Some((
                    MenuTarget::ProfileItem(target.clone()),
                    event.position,
                ))),
                window,
                cx,
            );
        })
        .on_click(c.emit.click(Msg::command("togglePinnedFold")))
        .child(
            div()
                .flex_none()
                .size(px(side))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(glyph, c.points(CHEVRON), p.text.opacity(CHEVRON_INK))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(c.points(NAME_SIZE)))
                .font_weight(FontWeight::SEMIBOLD)
                .child(name),
        )
        .into_any_element()
}
