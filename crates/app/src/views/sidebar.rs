//! Left column: Home, Search and the user's playlists.

use std::time::Duration;

use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};
use rusty_models::RepeatMode;

use super::{MainPanel, RootView, art, attribution, foundry};
use crate::theme::{MONO, Theme};

fn nav_row(
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    active: bool,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px_3()
        .py_2()
        .rounded_md()
        .cursor_pointer()
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .gap_3()
        .border_l_2()
        .border_color(if active {
            theme.accent
        } else {
            theme.accent.opacity(0.)
        })
        .when(active, |d| {
            d.bg(theme.selected).text_color(theme.brass_light)
        })
        .when(!active, |d| d.text_color(theme.text_muted))
        .hover(|d| d.bg(theme.hover).text_color(theme.text))
        .child(foundry::icon(icon, 16.))
        .child(label)
}

pub(super) fn render(
    view: &RootView,
    theme: &Theme,
    cx: &mut Context<RootView>,
) -> impl IntoElement {
    // No playlist is highlighted while search results are showing.
    let selected_id = match view.panel {
        MainPanel::Playlist => view.selected.as_ref().map(|s| s.playlist.id.clone()),
        _ => None,
    };

    let rows = view.playlists.iter().enumerate().map(|(i, playlist)| {
        let id = playlist.id.clone();
        let is_selected = selected_id.as_ref() == Some(&playlist.id);
        let is_pinned = view.pinned.contains(&playlist.id);
        div()
            .id(("playlist", i))
            .px_2()
            .py_1p5()
            .rounded_md()
            .cursor_pointer()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_3()
            .when(is_selected, |row| {
                row.bg(theme.selected).text_color(theme.text)
            })
            .when(!is_selected, |row| row.text_color(theme.text_muted))
            .hover(|row| row.bg(theme.hover).text_color(theme.text))
            .child(art::playlist(&id, px(if view.compact { 28. } else { 36. })))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(playlist.name.clone()),
            )
            .when(is_pinned, |row| {
                row.child(foundry::icon(foundry::glyph::PIN, 11.).text_color(theme.accent))
            })
            .on_click(cx.listener(move |this, _, _, cx| this.open_playlist(id.clone(), cx)))
    });
    // Built up front: the search box below needs `cx` too.
    let rows: Vec<_> = rows.collect();

    div()
        .w(if view.compact {
            px(200.)
        } else {
            theme.sidebar_width
        })
        .flex_shrink_0()
        .h_full()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .relative()
        .child(foundry::plate(
            theme,
            view.motion.parts[foundry::part::SIDEBAR],
        ))
        .when_some(view.account.clone(), |d, account| {
            // Attribution for the Spotify content below.
            d.child(attribution::spotify_logo(view.scale)).child(
                div()
                    .px_3()
                    .pb_2()
                    .text_xs()
                    .truncate()
                    .text_color(theme.text_muted)
                    .child(format!("Signed in as {account}")),
            )
        })
        .child(
            nav_row(
                "nav-home",
                foundry::glyph::HOME,
                "Home",
                matches!(view.panel, MainPanel::Home),
                theme,
            )
            .on_click(cx.listener(|view, _, _, cx| view.go_home(cx))),
        )
        .child(
            nav_row(
                "nav-search",
                foundry::glyph::SEARCH,
                "Search",
                matches!(view.panel, MainPanel::Search(_)),
                theme,
            )
            .mb_2()
            .on_click(cx.listener(|view, _, window, cx| view.focus_search(window, cx))),
        )
        .child(
            div()
                .border_t_1()
                .border_color(theme.border)
                .pt_3()
                .pl_3()
                .pb_1()
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(theme.brass)
                .child("YOUR LIBRARY")
                .child(
                    div()
                        .id("new-playlist")
                        .px_2()
                        .rounded_md()
                        .cursor_pointer()
                        .text_sm()
                        .hover(|d| d.bg(theme.hover).text_color(theme.text))
                        .child("+ New")
                        .on_click(cx.listener(|view, _, window, cx| view.new_playlist(window, cx))),
                ),
        )
        .when(view.playlists.is_empty(), |d| {
            d.child(
                div()
                    .px_3()
                    .text_color(theme.text_muted)
                    .child(if view.loading {
                        "Loading playlists…"
                    } else {
                        "No playlists"
                    }),
            )
        })
        .child(
            div()
                .id("playlist-scroll")
                .flex()
                .flex_col()
                .gap_0p5()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(rows),
        )
        .child(queue_gauge(view, theme, cx))
}

/// Half pressure at 30 minutes. A long playlist won't pin the needle at full.
fn pressure(remaining: Duration) -> f32 {
    let seconds = remaining.as_secs_f32();
    seconds / (seconds + 30. * 60.)
}

fn countdown(remaining: Duration) -> String {
    // Don't display zero while part of the last second is still playing.
    let secs = remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0);
    if secs >= 3600 {
        format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
    } else {
        format!("{}:{:02}", secs / 60, secs % 60)
    }
}

/// The instrument doubles as a shortcut to the full queue, even on narrow Home.
fn queue_gauge(view: &RootView, theme: &Theme, cx: &mut Context<RootView>) -> impl IntoElement {
    let state = &view.playback;
    let open = matches!(view.panel, MainPanel::Queue);
    let empty = state.current.is_none() && state.tracks_ahead == 0;
    let time = if empty {
        "Empty".to_owned()
    } else {
        format!("{} left", countdown(state.queue_remaining))
    };
    let detail = if state.tracks_ahead > 0 {
        format!("{} up next", state.tracks_ahead)
    } else if state.current.is_some() && state.repeat == RepeatMode::One {
        "Repeating song".into()
    } else if state.current.is_some() && state.repeat == RepeatMode::All {
        "Repeating list".into()
    } else if state.autoplay {
        "Autoplay on".into()
    } else {
        "Autoplay off".into()
    };
    div()
        .id("queue-gauge")
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .px_2()
        .py_1()
        .border_t_1()
        .border_color(theme.border)
        .cursor_pointer()
        .hover(|d| d.bg(theme.hover))
        .on_click(cx.listener(|view, _, _, cx| view.toggle_queue(cx)))
        .child(
            div()
                .relative()
                .size(px(if view.compact { 44. } else { 54. }))
                .flex_shrink_0()
                .child(foundry::gauge(pressure(state.queue_remaining), theme)),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .flex_col()
                .text_xs()
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.brass)
                        .child(if open { "← BACK" } else { "QUEUE →" }),
                )
                .child(div().font_family(MONO).text_sm().truncate().child(time))
                .child(div().text_color(theme.text_muted).truncate().child(detail)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressure_distinguishes_short_and_long_queues() {
        assert_eq!(pressure(Duration::ZERO), 0.);
        assert_eq!(pressure(Duration::from_secs(1800)), 0.5);
        assert!(pressure(Duration::from_secs(7200)) > pressure(Duration::from_secs(3600)));
    }

    #[test]
    fn countdown_rounds_up_and_includes_hours() {
        assert_eq!(countdown(Duration::ZERO), "0:00");
        assert_eq!(countdown(Duration::from_millis(1)), "0:01");
        assert_eq!(countdown(Duration::from_millis(3_599_990)), "1:00:00");
        assert_eq!(countdown(Duration::from_secs(7384)), "2:03:04");
    }
}
