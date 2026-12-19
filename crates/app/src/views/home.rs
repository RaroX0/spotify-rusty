//! Home: a calm welcome with the search bar when nothing is playing, and a
//! "now playing" view (big cover, song, what's next) once music is on.

mod welcome;

use gpui::{
    Context, ElementId, FontWeight, IntoElement, ObjectFit, SharedString, Window, div,
    linear_color_stop, linear_gradient, prelude::*, px,
};
use rusty_models::{PlaybackContext, RepeatMode};

use super::foundry::{ICON_FONT, glyph};
use super::now_playing::{clock, control, slider, valve_button, volume_dial};
use super::search::search_field;
use super::track_list::artist_links;
use super::{MainPanel, RootView, Slider, art, foundry};
use crate::theme::{MONO, SERIF, Theme};

pub(super) fn render(
    view: &RootView,
    theme: &Theme,
    window: &Window,
    cx: &mut Context<RootView>,
) -> impl IntoElement {
    let panel = div()
        .id("home")
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .p_5()
        .gap_4();
    match view.playback.current.is_some() {
        true => now_playing(view, theme, window, panel, cx).into_any_element(),
        false => welcome::render(view, theme, window, panel, cx).into_any_element(),
    }
}

/// Subtract the sidebar, window gutters and Home's panel padding.
fn main_width(view: &RootView, theme: &Theme, width: f32) -> f32 {
    let sidebar = if view.compact {
        200.
    } else {
        f32::from(theme.sidebar_width)
    };
    width - sidebar - 82.
}

/// Width of the queue column beside the now-playing card, at most.
const QUEUE_W: f32 = 372.;
/// Below this main-panel width the queue moves under the card.
const SIDE_BY_SIDE: f32 = 860.;
/// Most songs listed per queue section on Home.
const SECTION_MAX: usize = 8;

/// Home while music plays: the song on a riveted card with its own controls
/// (the player bar is hidden here), more by the artist, and the queue.
fn now_playing(
    view: &RootView,
    theme: &Theme,
    window: &Window,
    panel: gpui::Stateful<gpui::Div>,
    cx: &mut Context<RootView>,
) -> impl IntoElement {
    let Some(track) = view.playback.current.clone() else {
        return panel.into_any_element();
    };
    // Lay out for the room there is.
    let viewport = window.viewport_size();
    let (vw, vh) = (f32::from(viewport.width), f32::from(viewport.height));
    let main_w = main_width(view, theme, vw);
    let beside = main_w >= SIDE_BY_SIDE;
    let queue_w = (main_w * 0.33).clamp(280., QUEUE_W);
    let card_w = if beside {
        main_w - queue_w - 16.
    } else {
        main_w
    };
    // Cover: as big as fits beside the song details and above the controls.
    let art = (card_w * 0.5)
        .min(vh - 330.)
        .min(card_w - 48. - 24. - 210.)
        .clamp(120., 360.);

    let card = div()
        .id("home-card")
        .flex_1()
        .min_w_0()
        .min_h_0()
        .relative()
        .child(foundry::plate(theme, (0., 0.)))
        .child(
            div()
                .absolute()
                .bottom_2()
                .left_2()
                .right_2()
                .top_2()
                .child(
                    art::layer(&art::FOUNDRY)
                        .object_fit(ObjectFit::Cover)
                        .opacity(0.24 + 0.06 * view.motion.glow),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .bg(linear_gradient(
                            180.,
                            linear_color_stop(theme.surface, 0.45),
                            linear_color_stop(theme.surface.opacity(0.), 1.),
                        )),
                ),
        )
        .child(
            div()
                .id("home-card-scroll")
                .size_full()
                .overflow_y_scroll()
                .px_6()
                .pt_6()
                .pb_4()
                .flex()
                .flex_col()
                .gap_5()
                .when(vh < 560., |d| d.pt_4().gap_3())
                .child(song(view, &track, art, theme, cx))
                .child(controls(view, card_w - 48., theme, cx))
                .children(more_by(view, &track, card_w - 48., theme, cx))
                .when(!beside, |d| d.child(queue_sections(view, theme, cx))),
        );

    panel
        .child(search_field(view, false, true, theme, window, cx))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .gap_4()
                .child(card)
                .when(beside, |d| {
                    d.child(
                        div()
                            .w(px(queue_w))
                            .flex_shrink_0()
                            .relative()
                            .child(foundry::plate(theme, (0., 0.)))
                            .child(
                                div()
                                    .size_full()
                                    .flex()
                                    .flex_col()
                                    .pt_4()
                                    .px_2()
                                    .pb_3()
                                    .child(
                                        div()
                                            .mx_2p5()
                                            .pb_3()
                                            .mb_1()
                                            .border_b_1()
                                            .border_color(theme.border)
                                            .font_family(SERIF)
                                            .font_weight(FontWeight::BOLD)
                                            .text_xl()
                                            .child("Up next"),
                                    )
                                    .child(
                                        div()
                                            .id("home-queue-scroll")
                                            .flex_1()
                                            .min_h_0()
                                            .overflow_y_scroll()
                                            .child(queue_sections(view, theme, cx)),
                                    )
                                    .child(full_queue_link(theme, cx)),
                            ),
                    )
                }),
        )
        .into_any_element()
}

/// Where the music is coming from, e.g. a playlist's name.
fn context_name(view: &RootView, track: &rusty_models::Track) -> Option<String> {
    match view.playback.context.as_ref()? {
        PlaybackContext::Playlist(id) => view
            .playlists
            .iter()
            .find(|p| &p.id == id)
            .map(|p| p.name.clone()),
        PlaybackContext::Album(_) => Some(track.album.name.clone()),
        PlaybackContext::Artist(_) => track.artists.first().map(|a| a.name.clone()),
        PlaybackContext::Adhoc => None,
    }
}

/// A small uppercase label in brass or grey.
fn kicker(text: impl Into<SharedString>, color: gpui::Hsla) -> gpui::Div {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color)
        .child(text.into().to_uppercase())
}

/// The cover in its brass frame with a gear behind, then the song details.
fn song(
    view: &RootView,
    track: &rusty_models::Track,
    art: f32,
    theme: &Theme,
    cx: &mut Context<RootView>,
) -> impl IntoElement {
    let k = art / 300.;
    let (sx, sy) = view.motion.parts[foundry::part::BEZEL];
    let inset = art * 0.032;
    let cover_box = div()
        .relative()
        .flex_shrink_0()
        .size(px(art))
        // The gear peeks out from behind the top-left corner.
        .child(
            div()
                .absolute()
                .left(px(-56. * k))
                .top(px(-54. * k))
                .size(px(180. * k))
                .child(foundry::gear(view.motion.gear * 0.75)),
        )
        .child(
            div()
                .absolute()
                .left(px(sx))
                .top(px(sy))
                .size_full()
                .shadow_lg()
                .child(art::layer(&art::FRAME))
                .child(div().absolute().left(px(inset)).top(px(inset)).child(
                    art::cover(Some(&track.album), px(art - inset * 2.), theme).rounded_sm(),
                )),
        );

    let kick = if view.playback.is_playing {
        "Now playing"
    } else {
        "Paused"
    };
    let title_size = (36. * k).clamp(24., 36.);
    let album_id = track.album.id.clone();
    let liked = view.liked.contains(&track.id);
    let like_id = track.id.clone();
    let byline = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_1()
        .text_base()
        .text_color(theme.text_muted)
        .child(
            artist_links("home-artists", &track.artists, theme, cx)
                .text_base()
                .text_color(theme.text),
        )
        .child("·")
        .child(
            div()
                .id("home-album")
                .text_color(theme.text)
                .truncate()
                .cursor_pointer()
                .hover(|d| d.underline())
                .child(track.album.name.clone())
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.open_album(album_id.clone(), cx);
                })),
        )
        .when_some(track.album.year, |d, year| {
            d.child("·").child(year.to_string())
        });

    let duration = track.duration;
    let position = match view.drag {
        Some((Slider::Progress, fraction)) => clock(duration.mul_f32(fraction)),
        _ => view.playback.position_label(),
    };
    let progress = div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().flex().child(slider(
            Slider::Progress,
            view.playback.progress(),
            true,
            view,
            theme,
            cx,
        )))
        .child(
            div()
                .flex()
                .justify_between()
                .font_family(MONO)
                .text_xs()
                .text_color(theme.text_muted)
                .child(position)
                .child(track.duration_label()),
        );

    let details = div()
        .flex_1()
        .min_w_0()
        // At least the cover's height (progress lines up with its bottom),
        // taller when a long title wraps.
        .min_h(px(art))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().size(px(7.)).rounded_full().bg(theme.accent))
                .child(kicker(kick, theme.brass)),
        )
        .child(
            div()
                .font_family(SERIF)
                .font_weight(FontWeight::BOLD)
                .text_size(px(title_size))
                .line_height(px(title_size * 1.12))
                .line_clamp(3)
                .child(track.name.clone()),
        )
        .child(byline)
        .child(
            div().flex().child(
                div()
                    .id("home-like")
                    .flex()
                    .items_center()
                    .gap_1()
                    .cursor_pointer()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if liked {
                        theme.accent
                    } else {
                        theme.text_muted
                    })
                    .hover(|d| d.text_color(theme.text))
                    .child(foundry::icon(foundry::heart(liked), 13.))
                    .child(if liked { "Liked" } else { "Like" })
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.toggle_like(like_id.clone(), cx);
                    })),
            ),
        )
        .child(div().flex_1())
        .when_some(
            context_name(view, track).filter(|_| art >= 230.),
            |d, name| {
                d.child(
                    div()
                        .truncate()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(format!("From {name}")),
                )
            },
        )
        .child(progress);

    div()
        .flex()
        .flex_shrink_0()
        .gap_6()
        .child(cover_box)
        .child(details)
}

/// Shuffle, previous, the valve, next, repeat, mini player, and the dial.
fn controls(
    view: &RootView,
    width: f32,
    theme: &Theme,
    cx: &mut Context<RootView>,
) -> impl IntoElement {
    // Narrow cards drop the "Volume" label and use smaller instruments.
    let roomy = width >= 520.;
    let (valve, dial) = if roomy { (64., 64.) } else { (52., 44.) };
    let state = &view.playback;
    let repeat = match state.repeat {
        RepeatMode::One => "\u{E8ED}",
        _ => "\u{E8EE}",
    };
    let volume = match view.drag {
        Some((Slider::Volume, value)) => value,
        _ => state.volume,
    };
    let big = |el: gpui::Stateful<gpui::Div>| el.text_size(px(17.)).px_2p5().py_1p5();
    div()
        .flex()
        .items_center()
        .when(roomy, |d| d.gap_3())
        .when(!roomy, |d| d.gap_1())
        .pt_4()
        .border_t_1()
        .border_color(theme.border)
        .child(big(control(
            "home-shuffle",
            "\u{E8B1}",
            state.shuffle,
            false,
            theme,
            cx,
            |api| api.toggle_shuffle(),
        )))
        .child(big(control(
            "home-prev",
            glyph::PREVIOUS,
            false,
            true,
            theme,
            cx,
            |api| api.previous(),
        )))
        .child(valve_button("home-play", valve, view, theme, cx))
        .child(big(control(
            "home-next",
            glyph::NEXT,
            false,
            true,
            theme,
            cx,
            |api| api.next(),
        )))
        .child(big(control(
            "home-repeat",
            repeat,
            state.repeat != RepeatMode::Off,
            false,
            theme,
            cx,
            |api| api.cycle_repeat(),
        )))
        .child(
            div()
                .id("home-mini")
                .px_2p5()
                .py_1p5()
                .rounded_md()
                .cursor_pointer()
                .font_family(ICON_FONT)
                .text_size(px(15.))
                .text_color(if view.mini.is_some() {
                    theme.accent
                } else {
                    theme.text
                })
                .hover(|d| d.bg(theme.hover))
                .child(glyph::OPEN)
                .on_click(cx.listener(|view, _, window, cx| view.toggle_mini_player(window, cx))),
        )
        .child(div().flex_1())
        .when(roomy, |d| {
            d.child(div().text_color(theme.text_muted).child("Volume"))
        })
        .child(volume_dial("home-volume", dial, volume, view, theme, cx))
        .child(
            div()
                .w(px(28.))
                .font_family(MONO)
                .text_color(theme.text_muted)
                .child(format!("{}", (volume * 100.0).round() as i32)),
        )
}

/// "More by" the artist: a row of their releases (not the one playing).
fn more_by(
    view: &RootView,
    track: &rusty_models::Track,
    width: f32,
    theme: &Theme,
    cx: &mut Context<RootView>,
) -> Option<gpui::AnyElement> {
    let artist = track.artists.first()?;
    let (id, releases) = view.artist_releases.as_ref()?;
    if id != &artist.id {
        return None;
    }
    let count = ((width + 12.) / (100. + 12.)).floor().clamp(2., 6.) as usize;
    let tile = ((width + 12.) / count as f32 - 12.).min(120.);
    let tiles: Vec<_> = releases
        .iter()
        .filter(|(album, _)| album.id != track.album.id)
        .take(count)
        .enumerate()
        .map(|(n, (album, kind))| {
            let album_id = album.id.clone();
            let meta = match album.year {
                Some(year) => format!("{kind} · {year}"),
                None => (*kind).to_owned(),
            };
            div()
                .id(("home-release", n))
                .w(px(tile))
                .flex()
                .flex_col()
                .gap_1()
                .cursor_pointer()
                .hover(|d| d.opacity(0.85))
                .child(art::cover(Some(album), px(tile), theme))
                .child(div().truncate().child(album.name.clone()))
                .child(
                    div()
                        .truncate()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(meta),
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.open_album(album_id.clone(), cx);
                }))
        })
        .collect();
    if tiles.is_empty() {
        return None;
    }
    let artist_id = artist.id.clone();
    Some(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .pt_3()
            .border_t_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(kicker(format!("More by {}", artist.name), theme.text_muted).truncate())
                    .child(
                        div()
                            .id("home-open-artist")
                            .flex_shrink_0()
                            .text_color(theme.brass)
                            .cursor_pointer()
                            .hover(|d| d.text_color(theme.text))
                            .child("Open artist →")
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.open_artist(artist_id.clone(), cx);
                            })),
                    ),
            )
            .child(div().flex().gap_3().children(tiles))
            .into_any_element(),
    )
}

/// One song in Home's queue list: number, cover, name and artist, length.
fn queue_row(
    id: impl Into<ElementId>,
    n: usize,
    track: &rusty_models::Track,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .gap_2p5()
        .px_2p5()
        .py_1p5()
        .rounded_md()
        .hover(|d| d.bg(theme.hover))
        .child(
            div()
                .w(px(20.))
                .flex_shrink_0()
                .font_family(MONO)
                .text_xs()
                .text_color(theme.text_muted)
                .child(n.to_string()),
        )
        .child(art::cover(Some(&track.album), px(40.), theme).rounded_sm())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().truncate().child(track.name.clone()))
                .child(
                    div()
                        .truncate()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(track.artist_line()),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .font_family(MONO)
                .text_xs()
                .text_color(theme.text_muted)
                .child(track.duration_label()),
        )
}

/// A queue section's heading: a label and a count or note on the right.
fn section_head(left: String, right: String, theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_2p5()
        .pt_2()
        .pb_1()
        .child(kicker(left, theme.brass).truncate())
        .child(
            div()
                .flex_shrink_0()
                .font_family(MONO)
                .text_xs()
                .text_color(theme.text_muted)
                .child(right),
        )
}

/// What plays next, in sections: queued by hand, the rest of the list, and
/// Spotify's autoplay picks.
fn queue_sections(view: &RootView, theme: &Theme, cx: &mut Context<RootView>) -> impl IntoElement {
    let column = div().flex().flex_col().gap_1();
    let Some(Ok(queue)) = &view.queue else {
        return column;
    };
    let mut column = column;
    let mut n = 1;
    if !queue.up_next.is_empty() {
        column = column.child(section_head(
            "Your queue".into(),
            queue.up_next.len().to_string(),
            theme,
        ));
        for (i, track) in queue.up_next.iter().take(SECTION_MAX).enumerate() {
            column = column.child(
                queue_row(("home-q", i), n, track, theme)
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.change_track(cx, move |api| api.skip_to_queued(i));
                    })),
            );
            n += 1;
        }
    }
    if !queue.upcoming.is_empty() {
        let from = view
            .playback
            .current
            .as_ref()
            .and_then(|t| context_name(view, t));
        let head = match from {
            Some(name) => format!("Next from {name}"),
            None => "Next up".to_owned(),
        };
        column = column.child(section_head(head, queue.upcoming.len().to_string(), theme));
        for (row, (index, track)) in queue.upcoming.iter().take(SECTION_MAX).enumerate() {
            let index = *index;
            column = column.child(
                queue_row(("home-up", row), n, track, theme)
                    .cursor_pointer()
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.change_track(cx, move |api| api.skip_to_upcoming(index));
                    })),
            );
            n += 1;
        }
    }
    if !queue.autoplay.is_empty() {
        column = column.child(section_head(
            "Autoplay".into(),
            "Spotify picks".into(),
            theme,
        ));
        for (row, track) in queue.autoplay.iter().take(SECTION_MAX).enumerate() {
            column = column.child(queue_row(("home-auto", row), n, track, theme).opacity(0.75));
            n += 1;
        }
    }
    if n == 1 {
        column = column.child(
            div()
                .px_2p5()
                .py_2()
                .text_color(theme.text_muted)
                .child("Nothing lined up. Spotify's autoplay picks up when the song ends."),
        );
    }
    column
}

fn full_queue_link(theme: &Theme, cx: &mut Context<RootView>) -> impl IntoElement {
    div().flex().justify_end().px_2p5().pt_2().child(
        div()
            .id("open-queue")
            .text_color(theme.brass)
            .cursor_pointer()
            .hover(|d| d.text_color(theme.text))
            .child("Full queue →")
            .on_click(cx.listener(|view, _, _, cx| view.navigate_to_queue(cx))),
    )
}

impl RootView {
    fn navigate_to_queue(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.panel, MainPanel::Queue) {
            self.navigate(MainPanel::Queue);
        }
        cx.notify();
    }
}
