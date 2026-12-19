//! The idle Home page: illustrated search banner and playlist shortcuts.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, FontWeight, IntoElement, Window, div, prelude::*, px,
    relative,
};

use super::{RootView, art, kicker, main_width, search_field};
use crate::theme::{SERIF, Theme};

pub(super) fn render(
    view: &RootView,
    theme: &Theme,
    window: &Window,
    panel: gpui::Stateful<gpui::Div>,
    cx: &mut Context<RootView>,
) -> impl IntoElement {
    let first_name = view
        .account
        .as_deref()
        .and_then(|name| name.split_whitespace().next());
    let greeting = match first_name {
        Some(name) => format!("Welcome, {name}"),
        None => "Welcome back".to_owned(),
    };
    let viewport = window.viewport_size();
    let width = main_width(view, theme, f32::from(viewport.width));
    let height = f32::from(viewport.height);
    let layout = Shelf::fit(width, height, view.playlists.len());
    let small = width < 620. || layout.compact;
    let hero = div()
        .relative()
        .flex_shrink_0()
        .h(px(layout.banner))
        .rounded_lg()
        .overflow_hidden()
        .bg(theme.iron)
        .border_1()
        .border_color(theme.border)
        .flex()
        .flex_col()
        .justify_center()
        .when(small, |d| d.px_5())
        .when(!small, |d| d.px_8())
        // Keep the gramophone bell in frame even in a wide, short window.
        .child(art::panorama(theme).max_w(px(layout.banner * 1.95)))
        .child(
            div()
                .w(relative(if small { 0.78 } else { 0.56 }))
                .max_w(px(500.))
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(28.)).h(px(1.)).bg(theme.brass))
                        .child(kicker("The Foundry", theme.brass)),
                )
                .child(
                    div()
                        .font_family(SERIF)
                        .text_size(px((width * 0.05).clamp(28., 48.)))
                        .line_height(px((width * 0.06).clamp(36., 58.)))
                        .font_weight(FontWeight::BOLD)
                        .truncate()
                        .child(greeting),
                )
                .child(search_field(view, !small, false, theme, window, cx))
                .when(!small, |d| {
                    d.child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child("Start typing to search   ·   F1 for shortcuts"),
                    )
                }),
        );

    let prints = view
        .playlists
        .iter()
        .take(layout.count)
        .enumerate()
        .map(|(i, playlist)| {
            let id = playlist.id.clone();
            div()
                .id(("quick-access", i))
                .flex()
                .when(!layout.compact, |d| d.flex_col())
                .when(layout.compact, |d| {
                    d.items_center().bg(theme.iron).rounded_md().pr_2()
                })
                .w(px(layout.tile))
                .gap_2()
                .cursor_pointer()
                .hover(|d| d.text_color(theme.brass_light).opacity(0.88))
                .child(art::playlist(&id, px(layout.print)).shadow_md())
                .child(
                    div()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(playlist.name.clone()),
                )
                .on_click(cx.listener(move |view, _, _, cx| view.open_playlist(id.clone(), cx)))
        });
    panel
        .gap_3()
        .overflow_y_scroll()
        .child(hero)
        .when(!view.playlists.is_empty(), |d| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .flex_shrink_0()
                    .child(
                        div()
                            .font_family(SERIF)
                            .font_weight(FontWeight::BOLD)
                            .text_xl()
                            .child("Quick access"),
                    )
                    .child(div().flex_1().h(px(1.)).bg(theme.border)),
            )
            .child(div().flex().gap_4().flex_shrink_0().children(prints))
        })
        .with_animation(
            "home-in",
            Animation::new(Duration::from_millis(250)),
            |el, delta| el.opacity(delta),
        )
}

/// Keep the first row within reach above the player. Short windows use
/// horizontal tiles instead of cutting off the large sleeves and their labels.
struct Shelf {
    compact: bool,
    count: usize,
    tile: f32,
    print: f32,
    banner: f32,
}

impl Shelf {
    fn fit(width: f32, height: f32, playlists: usize) -> Self {
        let compact = height < 680.;
        let minimum = if compact { 2 } else { 3 };
        let capacity = ((width + 16.) / 184.).floor() as usize;
        let count = capacity.min(playlists).clamp(minimum, 6);
        let max_tile = if compact {
            224.
        } else {
            (height - 502.).min(224.)
        };
        let tile = ((width + 16.) / count as f32 - 16.).min(max_tile);
        let print = if compact { 48. } else { tile };
        // Allow for window chrome, panel padding, heading, gaps and caption.
        let overhead = if compact { 268. } else { 296. };
        let banner = (height - print - overhead)
            .min(width * 0.44)
            .clamp(if compact { 160. } else { 206. }, 410.);
        Self {
            compact,
            count,
            tile,
            print,
            banner,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Shelf;

    #[test]
    fn shortcuts_fit_above_transport_at_window_breakpoints() {
        for width in [438., 658., 878., 1280.] {
            for height in [500., 679., 680., 760., 1080.] {
                for playlists in [0, 1, 4, 100] {
                    let shelf = Shelf::fit(width, height, playlists);
                    assert!(shelf.print > 0. && shelf.print <= shelf.tile);
                    let row = (shelf.tile + 16.) * shelf.count as f32 - 16.;
                    assert!(row <= width + 0.01);
                    let available = height - if shelf.compact { 268. } else { 296. };
                    assert!(shelf.banner + shelf.print <= available + 0.01);
                }
            }
        }
    }
}
