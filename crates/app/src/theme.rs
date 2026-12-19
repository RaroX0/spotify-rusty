//! Colors and sizes. Views read these instead of hardcoding values so themes
//! can later be loaded from a user config file.

use gpui::{Global, Hsla, Pixels, px, rgb};

/// Display lettering for the engraved headings.
pub const SERIF: &str = "Georgia";
/// Fixed-width figures for counters and clocks.
pub const MONO: &str = "Consolas";

/// The active theme, stored as a GPUI global.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Window background.
    pub background: Hsla,
    /// Sidebar and now-playing bar background.
    pub surface: Hsla,
    /// Hovered row background.
    pub hover: Hsla,
    /// Selected row background.
    pub selected: Hsla,
    /// Primary text.
    pub text: Hsla,
    /// Secondary text (artists, durations).
    pub text_muted: Hsla,
    /// Accent for active controls and the progress bar.
    pub accent: Hsla,
    /// Dividers between regions.
    pub border: Hsla,
    /// Brass: rims, rivets, gauges and the volume dial.
    pub brass: Hsla,
    /// Polished highlight of brass parts.
    pub brass_light: Hsla,
    /// Shadowed brass.
    pub brass_dark: Hsla,
    /// Dark iron: the title bar and pipes.
    pub iron: Hsla,
    /// Lit edge of iron parts.
    pub iron_light: Hsla,
    /// Sidebar width.
    pub sidebar_width: Pixels,
    /// Now-playing bar height.
    pub player_height: Pixels,
}

impl Global for Theme {}

impl Theme {
    /// "Foundry": warm iron browns, rust and brass (the steampunk design).
    pub fn dark() -> Self {
        Self {
            background: rgb(0x0f0c0b).into(),
            surface: rgb(0x191613).into(),
            hover: rgb(0x36291f).into(),
            selected: rgb(0x493220).into(),
            text: rgb(0xfff0d9).into(),
            text_muted: rgb(0xc2ac91).into(),
            accent: rgb(0xff874b).into(),
            border: rgb(0x503c28).into(),
            brass: rgb(0xe3ad61).into(),
            brass_light: rgb(0xffdda0).into(),
            brass_dark: rgb(0x896032).into(),
            iron: rgb(0x120f0d).into(),
            iron_light: rgb(0x635140).into(),
            sidebar_width: px(240.),
            player_height: px(92.),
        }
    }
}
