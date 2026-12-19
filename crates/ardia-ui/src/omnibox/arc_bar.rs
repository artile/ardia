use ardia_state::omnibox::site_search::{ScopeKind, ScopeSources, SearchScope, find_scope};
use ardia_state::omnibox::suggest::Suggestion;
use ardia_theme::RgbaColor;
use gpui::{
    AnyElement, FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled, div, prelude::*,
};

use crate::omnibox::frame::Variant;
use crate::omnibox::pulse::scope_brand_color;
use crate::primitives::controls::shadow;
use crate::primitives::icons::{Icon, icon};
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::window::chrome::Chrome;

pub const WIDTH: f32 = 765.0;
pub const RADIUS: f32 = 12.0;
pub const FIELD_ROW: f32 = 63.0;
pub const FIELD_FONT: f32 = 18.0;
pub const LEADING_ICON: f32 = 14.5;
pub const ROW_ICON: f32 = 14.5;
pub const FIELD_GAP: f32 = 10.0;
pub const DIVIDER_X: f32 = 10.5;
pub const LIST_X: f32 = 8.5;
pub const LIST_ABOVE: f32 = 4.5;
pub const LIST_BELOW: f32 = 9.0;
pub const ROW_HEIGHT: f32 = 46.0;
pub const ROW_RADIUS: f32 = 7.0;
pub const ROW_PAD_X: f32 = 14.0;
pub const ROW_GAP: f32 = 12.0;
pub const PILL_HEIGHT: f32 = 24.0;
pub const PILL_PAD_X: f32 = 10.0;
pub const PILL_LEFT: f32 = 4.0;
pub const ARROW_BOX: f32 = 24.0;
pub const ARROW_RADIUS: f32 = 5.0;
pub const DARK_INK_ABOVE: f32 = 0.68;
pub const PREFIX_MIN: usize = 2;

const SITES: &[(&str, &str)] = &[
    ("drive.google.com", "#0F9D58"),
    ("mail.google.com", "#D44638"),
    ("maps.google.com", "#FBBC05"),
    ("calendar.google.com", "#9C27B0"),
    ("docs.google.com", "#4285F4"),
    ("dropbox.com", "#007EE5"),
    ("amazon.com", "#FF9900"),
    ("github.com", "#743FC7"),
    ("figma.com", "#F24E1E"),
    ("x.com", "#000000"),
    ("twitter.com", "#000000"),
    ("youtube.com", "#FF0000"),
    ("wikipedia.org", "#FFA500"),
    ("reddit.com", "#FF4500"),
    ("soundcloud.com", "#F85216"),
    ("asana.com", "#F06A6A"),
    ("linkedin.com", "#0B66C2"),
    ("music.apple.com", "#FA2A44"),
    ("open.spotify.com", "#1DB954"),
];

pub fn on(variant: Variant) -> bool {
    variant == Variant::Floating && ardia_theme::theme_look::arc_style()
}

pub fn site_color(scope: &SearchScope) -> Option<RgbaColor> {
    if scope.brand_color.is_none() {
        let host = scope.host.strip_prefix("www.").unwrap_or(&scope.host);
        if let Some((_, color)) = SITES
            .iter()
            .find(|(site, _)| host == *site || host.ends_with(&format!(".{site}")))
        {
            return RgbaColor::parse(color);
        }
    }
    scope_brand_color(scope)
}

pub fn offered_by_prefix(typed: &str, sources: &ScopeSources<'_>) -> Option<SearchScope> {
    let typed = typed.trim().to_lowercase();
    if typed.chars().count() < PREFIX_MIN || typed.contains(|c: char| c.is_whitespace() || c == '/')
    {
        return None;
    }
    SITES
        .iter()
        .filter(|(site, _)| site.starts_with(&typed))
        .find_map(|(site, _)| {
            find_scope(site, sources).filter(|scope| scope.kind != ScopeKind::History)
        })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub fill: Hsla,
    pub ink: Hsla,
}

pub fn tone(c: &Chrome, scope: Option<&SearchScope>) -> Tone {
    let fill = scope
        .and_then(site_color)
        .unwrap_or(c.look.theme.roles.command_bar_selected);
    Tone {
        fill: hsla(fill),
        ink: if fill.luminance() > DARK_INK_ABOVE {
            gpui::black().opacity(0.9)
        } else {
            gpui::white()
        },
    }
}

pub fn pill(c: &Chrome, scope: &SearchScope) -> AnyElement {
    let tone = tone(c, Some(scope));
    let edge = if c.look.dark {
        gpui::white().opacity(0.18)
    } else {
        gpui::black().opacity(0.12)
    };
    let hidden = site_color(scope).is_some_and(|color| color.luminance() < 0.02);
    div()
        .debug_selector(|| "arc-scope-pill".into())
        .flex_none()
        .h(px(PILL_HEIGHT))
        .ml(px(PILL_LEFT))
        .mr(px(-2.0))
        .px(px(PILL_PAD_X))
        .rounded(px(PILL_HEIGHT / 2.0))
        .flex()
        .items_center()
        .bg(tone.fill)
        .when(hidden, |this| this.border(px(0.5)).border_color(edge))
        .shadow(vec![shadow(tone.fill.opacity(0.35), 0.0, 10.0)])
        .child(
            div()
                .max_w(px(crate::omnibox::view::SCOPE_MAX_WIDTH))
                .truncate()
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tone.ink)
                .child(SharedString::from(scope.name.clone())),
        )
        .into_any_element()
}

pub fn offer(c: &Chrome, hint: &str) -> AnyElement {
    let label = hint.trim_end_matches('\u{21e5}').trim_end().to_owned();
    div()
        .debug_selector(|| "arc-scope-offer".into())
        .flex_none()
        .flex()
        .items_center()
        .gap(px(7.0))
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(c.p.text_tertiary)
        .child(SharedString::from(label))
        .child(
            div()
                .h(px(20.0))
                .px(px(6.0))
                .rounded(px(ARROW_RADIUS))
                .flex()
                .items_center()
                .bg(c.p.text.opacity(0.08))
                .text_size(px(11.0))
                .child(SharedString::new_static("Tab")),
        )
        .into_any_element()
}

pub fn switch_hint(c: &Chrome, s: &Suggestion, selected: bool, tone: Tone) -> Option<AnyElement> {
    let Suggestion::Page {
        tab_id: Some(_), ..
    } = s
    else {
        return None;
    };
    Some(
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.5))
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if selected {
                tone.ink
            } else {
                c.p.text_tertiary
            })
            .child(SharedString::new_static("Switch to Tab"))
            .child(
                div()
                    .size(px(ARROW_BOX))
                    .rounded(px(ARROW_RADIUS))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if selected {
                        tone.ink
                    } else {
                        c.p.text.opacity(0.05)
                    })
                    .child(icon(
                        Icon::ArrowRight,
                        13.0,
                        if selected {
                            tone.fill
                        } else {
                            c.p.text_secondary
                        },
                    )),
            )
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ardia_state::omnibox::engines::built_in_engines;

    fn offered(typed: &str) -> Option<String> {
        let engines = built_in_engines();
        offered_by_prefix(
            typed,
            &ScopeSources {
                engines: &engines,
                custom_sites: &[],
                hosts: &[],
                providers: &[],
                hosts_sorted: true,
            },
        )
        .map(|scope| scope.name)
    }

    #[test]
    fn a_site_is_offered_from_the_start_of_its_host() {
        assert_eq!(offered("you").as_deref(), Some("YouTube"));
        assert_eq!(offered("gith").as_deref(), Some("GitHub"));
        assert_eq!(offered("y"), None);
        assert_eq!(offered("you tube"), None);
        assert_eq!(offered("zzz"), None);
    }
}
