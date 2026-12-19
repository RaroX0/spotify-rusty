//! Embedded Foundry artwork. Share the same image across every size and window
//! so GPUI can cache each decoded texture, including in the portable build.

use std::sync::{Arc, LazyLock};

use gpui::{
    Div, Image, ImageFormat, Img, ObjectFit, Pixels, SharedUri, div, img, linear_color_stop,
    linear_gradient, prelude::*, relative,
};
use rusty_models::{Album, PlaylistId};

use crate::theme::Theme;

type Raster = LazyLock<Arc<Image>>;

macro_rules! raster {
    ($name:ident, $format:ident, $file:literal) => {
        pub(super) static $name: Raster = LazyLock::new(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::$format,
                include_bytes!(concat!("../../assets/foundry/", $file)).to_vec(),
            ))
        });
    };
}

raster!(FOUNDRY, Jpeg, "foundry.jpg");
raster!(COG, Webp, "cog.webp");
raster!(IRON, Jpeg, "iron.jpg");
raster!(SEEP, Png, "seep.png");
raster!(SCALE, Png, "scale.png");
raster!(PIPE, Png, "pipe.png");
raster!(RISER, Png, "riser.png");
raster!(GAUGE, Png, "gauge.png");
raster!(DIAL, Png, "dial.png");
raster!(VALVE, Png, "valve.png");
raster!(FRAME, Png, "frame.png");
raster!(RECORD, Png, "record.png");
raster!(RAIL, Jpeg, "rail.jpg");
raster!(AIRSHIP, Jpeg, "airship.jpg");
raster!(GARDEN, Jpeg, "garden.jpg");
raster!(RAVEN, Jpeg, "raven.jpg");
raster!(ROBOT, Jpeg, "robot.jpg");
raster!(HEART, Jpeg, "heart.jpg");
raster!(TOWER, Jpeg, "tower.jpg");
raster!(RAIN, Jpeg, "rain.jpg");
raster!(HORN, Jpeg, "horn.jpg");

pub(super) fn layer(asset: &Raster) -> Img {
    img(Arc::clone(asset))
        .absolute()
        .left_0()
        .top_0()
        .size_full()
        .object_fit(ObjectFit::Fill)
}

/// Fade the engraving into the panel so titles can sit to its left.
pub(super) fn panorama(theme: &Theme) -> Div {
    div()
        .absolute()
        .right_0()
        .top_0()
        .h_full()
        .w(relative(0.72))
        .child(layer(&FOUNDRY).object_fit(ObjectFit::Cover))
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .size_full()
                .bg(linear_gradient(
                    90.,
                    linear_color_stop(theme.iron, 0.),
                    linear_color_stop(theme.iron.opacity(0.), 0.70),
                )),
        )
}

/// The sample catalog uses slugs instead of Spotify IDs.
fn sleeve(id: &str) -> &'static Raster {
    match id {
        "zero-cost" => &RAIL,
        "futures" => &AIRSHIP,
        "interior" => &GARDEN,
        "impl-display" => &RAVEN,
        "pedantic" => &ROBOT,
        _ => &RECORD,
    }
}

/// Real covers always take precedence. A vinyl disc stands in for missing art.
pub(super) fn cover(album: Option<&Album>, size: Pixels, theme: &Theme) -> Div {
    let frame = div()
        .size(size)
        .flex_shrink_0()
        .rounded_md()
        .overflow_hidden()
        .bg(theme.iron);
    let image = match album.and_then(|album| album.cover.as_ref()) {
        Some(url) => img(SharedUri::from(url.clone()))
            .with_fallback(|| img(Arc::clone(&RECORD)).size_full().into_any_element()),
        None => img(Arc::clone(album.map_or(&RECORD, |a| sleeve(a.id.as_str())))),
    };
    frame.child(image.size_full().object_fit(ObjectFit::Cover))
}

/// Playlists don't supply covers. Give each a consistent print across the
/// library, quick access and playlist header, even when renamed or pinned.
pub(super) fn playlist(id: &PlaylistId, size: Pixels) -> Img {
    let print = match id.as_str() {
        _ if id.is_liked_songs() => &HEART,
        "late-night-coding" => &TOWER,
        "chill-monsoon" => &RAIN,
        "daily-mix-1" => &HORN,
        key => {
            let prints = [
                &TOWER, &RAIN, &HORN, &RAIL, &AIRSHIP, &GARDEN, &RAVEN, &ROBOT,
            ];
            let hash = key
                .bytes()
                .fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize));
            prints[hash % prints.len()]
        }
    };
    img(Arc::clone(print))
        .size(size)
        .flex_shrink_0()
        .rounded_md()
}
