//! The steampunk "Foundry" look: cut-corner plates, the pipes and gears
//! behind everything, and the brass instruments (valve, gauge, dial).
//!
//! Only decorations move. Text never shakes.

use std::f32::consts::TAU;
use std::time::Instant;

use gpui::{
    Bounds, BoxShadow, Hsla, IntoElement, PathBuilder, Pixels, Point, Window, canvas, div, fill,
    linear_color_stop, linear_gradient, point, prelude::*, px,
};

use super::art;
use crate::theme::Theme;

/// The Windows 11 icon font. Its glyphs sit centered in their box, unlike
/// text symbols such as ▶ or ⌕ whose position depends on the text font.
pub(super) const ICON_FONT: &str = "Segoe Fluent Icons";

/// Icon glyphs in [`ICON_FONT`].
pub(super) mod glyph {
    pub(in crate::views) const HOME: &str = "\u{E80F}";
    pub(in crate::views) const SEARCH: &str = "\u{E721}";
    pub(in crate::views) const PLAY: &str = "\u{E768}";
    pub(in crate::views) const PAUSE: &str = "\u{E769}";
    pub(in crate::views) const HEART: &str = "\u{EB51}";
    pub(in crate::views) const HEART_FILLED: &str = "\u{EB52}";
    pub(in crate::views) const PIN: &str = "\u{E840}";
    pub(in crate::views) const BACK: &str = "\u{E72B}";
    pub(in crate::views) const PREVIOUS: &str = "\u{E892}";
    pub(in crate::views) const NEXT: &str = "\u{E893}";
    pub(in crate::views) const OPEN: &str = "\u{E8A7}";
    pub(in crate::views) const CLOSE: &str = "\u{E8BB}";
}

/// An icon centered in a square box `size` wide.
pub(super) fn icon(glyph: &'static str, size: f32) -> gpui::Div {
    div()
        .flex_shrink_0()
        .size(px(size + 6.))
        .flex()
        .items_center()
        .justify_center()
        .font_family(ICON_FONT)
        .text_size(px(size))
        .line_height(px(size + 6.))
        .child(glyph)
}

/// The heart for liked (filled) or not-liked songs.
pub(super) fn heart(liked: bool) -> &'static str {
    if liked {
        glyph::HEART_FILLED
    } else {
        glyph::HEART
    }
}

/// How hard the boiler works while music plays (0 to 1). Drives the
/// tremble and the gears.
const PRESSURE: f32 = 0.30;
/// The simulated beat. Nothing listens to the audio.
const BPM: f32 = 112.0;
/// One breath of the cover glow on Home, in seconds.
const GLOW_PERIOD: f32 = 1.6;

/// Parts that tremble on their own: see the `part` module.
const PARTS: usize = 4;

/// Which tremble in [`Motion::parts`] each part uses.
pub(super) mod part {
    pub(in crate::views) const SIDEBAR: usize = 0;
    pub(in crate::views) const MAIN: usize = 1;
    pub(in crate::views) const PLAYER: usize = 2;
    pub(in crate::views) const BEZEL: usize = 3;
}

/// Decoration motion, advanced once per drawn frame.
pub(super) struct Motion {
    epoch: Instant,
    last: Option<Instant>,
    seed: u32,
    /// Gear rotation, in degrees.
    pub(super) gear: f32,
    /// Valve wheel rotation, in degrees, and its spin speed.
    pub(super) valve: f32,
    spin: f32,
    /// Shake of the whole window while steam rolls in.
    shake: f32,
    /// This frame's tremble of the pipes and gears, in pixels.
    pub(super) jitter: (f32, f32),
    /// This frame's tremble of each plate and the cover bezel, in pixels.
    pub(super) parts: [(f32, f32); PARTS],
    /// This frame's shake of the content, in pixels.
    pub(super) offset: (f32, f32),
    /// The cover glow on Home: breathes while playing (0 to 1).
    pub(super) glow: f32,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            epoch: Instant::now(),
            last: None,
            seed: 0x9e37_79b9,
            gear: 0.0,
            valve: 0.0,
            spin: 0.0,
            shake: 0.0,
            jitter: (0.0, 0.0),
            parts: [(0.0, 0.0); PARTS],
            offset: (0.0, 0.0),
            glow: 0.2,
        }
    }
}

impl Motion {
    /// A random number from -1 to 1 (xorshift; looks are all that matter).
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Whether the valve wheel is still turning from a press.
    pub(super) fn valve_spinning(&self) -> bool {
        self.spin > 2.0
    }

    /// Spins the valve wheel (on play or pause).
    pub(super) fn kick_valve(&mut self) {
        self.spin = 900.0;
    }

    /// Advances everything by the time since the last frame.
    pub(super) fn advance(
        &mut self,
        playing: bool,
        steam_rising: Option<f32>,
        busy: bool,
        reduce: bool,
    ) {
        let now = Instant::now();
        let dt = self
            .last
            .map_or(0.016, |last| (now - last).as_secs_f32().min(0.05));
        self.last = Some(now);
        let pressure = PRESSURE * if playing { 1.0 } else { 0.15 };
        let seconds = (now - self.epoch).as_secs_f32();
        let beat = if playing {
            (1.0 - (seconds * BPM / 60.0).fract()).powi(3)
        } else {
            0.0
        };
        self.glow = if playing && !reduce {
            0.5 - 0.5 * (seconds * TAU / GLOW_PERIOD).cos()
        } else {
            0.2
        };

        let amp = if reduce {
            0.0
        } else {
            // The prototype's tremble: about 0.5 to 1.4 px while playing.
            (0.3 + 2.4 * pressure) * (0.45 + 0.9 * beat)
        };
        self.jitter = (self.random() * amp, self.random() * amp);
        // Each plate and the cover bezel rattle on their own (text inside
        // them stays still; only the iron moves).
        for part in 0..PARTS {
            self.parts[part] = (self.random() * amp * 0.6, self.random() * amp * 0.6);
        }

        if let Some(cover) = steam_rising {
            self.shake = self.shake.max(1.6 * cover);
        }
        self.shake *= 0.05_f32.powf(dt);
        self.offset = if reduce || self.shake < 0.15 {
            (0.0, 0.0)
        } else {
            (self.random() * self.shake, self.random() * self.shake)
        };

        if playing && !reduce {
            self.gear = (self.gear + dt * (6.0 + 20.0 * pressure)) % 360.0;
        }
        self.spin *= 0.05_f32.powf(dt);
        if busy {
            // Keep turning until the engine answers, so a slow start looks
            // like the valve opening rather than a stuck button.
            self.spin = self.spin.max(420.0);
        }
        if !reduce {
            self.valve = (self.valve + self.spin * dt) % 360.0;
        }
    }
}

fn polygon(points: &[Point<Pixels>]) -> PathBuilder {
    let mut path = PathBuilder::fill();
    if let Some(first) = points.first() {
        path.move_to(*first);
        for p in &points[1..] {
            path.line_to(*p);
        }
        path.close();
    }
    path
}

fn polyline(points: &[Point<Pixels>], width: f32, closed: bool) -> PathBuilder {
    let mut path = PathBuilder::stroke(px(width));
    if let Some(first) = points.first() {
        path.move_to(*first);
        for p in &points[1..] {
            path.line_to(*p);
        }
        if closed {
            path.close();
        }
    }
    path
}

fn paint(window: &mut Window, path: PathBuilder, color: Hsla) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn dot(window: &mut Window, center: Point<Pixels>, radius: f32, color: Hsla) {
    let r = px(radius);
    window.paint_quad(
        fill(
            Bounds::new(
                point(center.x - r, center.y - r),
                gpui::size(r * 2., r * 2.),
            ),
            color,
        )
        .corner_radii(r),
    );
}

/// The outline of a plate: cut top-left and bottom-right corners and a
/// shallow notch in the top edge.
fn plate_points(b: Bounds<Pixels>) -> Vec<Point<Pixels>> {
    let (x0, y0) = (b.origin.x, b.origin.y);
    let (x1, y1) = (x0 + b.size.width, y0 + b.size.height);
    let cut = px(12.);
    let mut points = vec![point(x0 + cut, y0)];
    if b.size.width > px(260.) {
        points.extend([
            point(x1 - px(96.), y0),
            point(x1 - px(90.), y0 + px(4.)),
            point(x1 - px(52.), y0 + px(4.)),
            point(x1 - px(46.), y0),
        ]);
    }
    points.extend([
        point(x1, y0),
        point(x1, y1 - cut),
        point(x1 - cut, y1),
        point(x0, y1),
        point(x0, y0 + cut),
    ]);
    points
}

/// A riveted iron plate behind a panel. Put it first in a `relative()` div.
pub(super) fn plate(theme: &Theme, shake: (f32, f32)) -> impl IntoElement {
    let body = theme.surface.opacity(0.79);
    let edge = theme.brass.opacity(0.39);
    let rivet = theme.brass_dark;
    let glint = theme.brass_light.opacity(0.8);
    let recess = theme.background;
    let plate = canvas(
        |_, _, _| {},
        move |b, (), window, _| {
            let points = plate_points(b);
            paint(window, polygon(&points), body);
            paint(window, polyline(&points, 1.0, true), edge);
            let (x0, y0) = (b.origin.x, b.origin.y);
            let (x1, y1) = (x0 + b.size.width, y0 + b.size.height);
            for c in [
                point(x0 + px(20.), y0 + px(6.)),
                point(x1 - px(6.), y0 + px(6.)),
                point(x0 + px(6.), y1 - px(6.)),
                point(x1 - px(20.), y1 - px(6.)),
            ] {
                dot(window, c, 3., recess);
                dot(window, c, 2.2, rivet);
                dot(window, point(c.x - px(0.6), c.y - px(0.7)), 1., glint);
            }
        },
    )
    .size_full();
    div()
        .absolute()
        .left(px(shake.0))
        .top(px(shake.1))
        .size_full()
        .child(plate)
        .child(
            div()
                .absolute()
                .top_2()
                .bottom_2()
                .left_2()
                .right_2()
                .child(art::layer(&art::IRON).opacity(0.24)),
        )
        // Fixed-size patches keep the bare centers aligned with the rivets
        // even on very wide plates like the transport bar.
        .child(
            gpui::img(art::SEEP.clone())
                .absolute()
                .top(px(1.))
                .right(px(1.))
                .w(px(152.))
                .h(px(43.)),
        )
        .child(
            gpui::img(art::SCALE.clone())
                .absolute()
                .bottom(px(1.))
                .left(px(1.))
                .w(px(152.))
                .h(px(43.)),
        )
}

// The cog has eight identical sectors. One 45° turn under fixed lighting
// loops seamlessly. All gears share the same decoded 8 × 10 sprite sheet.
const COLUMNS: usize = 8;
const ROWS: usize = 10;

fn cog_frame(degrees: f32) -> usize {
    let frames = COLUMNS * ROWS;
    (degrees.rem_euclid(45.) * frames as f32 / 45.).round() as usize % frames
}

pub(super) fn gear(degrees: f32) -> impl IntoElement {
    let frame = cog_frame(degrees);
    canvas(
        |_, window, cx| art::COG.clone().use_render_image(window, cx),
        move |b, image, window, _| {
            let Some(image) = image else { return };
            let (w, h) = (b.size.width, b.size.height);
            // GPUI clips the full image to `b` before drawing the selected tile.
            let sheet = Bounds::new(
                point(
                    b.origin.x - w * (frame % COLUMNS) as f32,
                    b.origin.y - h * (frame / COLUMNS) as f32,
                ),
                gpui::size(w * COLUMNS as f32, h * ROWS as f32),
            );
            let _ = window.paint_image(b, sheet, Default::default(), image, 0, false);
        },
    )
    .size_full()
}

/// Everything behind the panels: a lamp glow, slowly turning gears, and the
/// pipes along the bottom and right edges. Trembles with the pressure.
pub(super) fn backdrop(theme: &Theme, motion: &Motion) -> impl IntoElement {
    let (jx, jy) = motion.jitter;
    let angle = motion.gear;
    let pipe_light = theme.iron_light;
    let pipe_dark = theme.iron;
    let flange = theme.brass.opacity(0.55);
    let bolt = theme.brass.opacity(0.9);
    let pipes = canvas(
        |_, _, _| {},
        move |b, (), window, _| {
            let o = point(b.origin.x + px(jx), b.origin.y + px(jy));
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            let at = |x: f32, y: f32| point(o.x + px(x), o.y + px(y));
            // Pipes: a lit top edge fading to dark iron.
            let thick = 10.;
            let bottom = Bounds::new(at(0., h - 12.), gpui::size(px(w - 6.), px(thick)));
            window.paint_quad(fill(
                bottom,
                linear_gradient(
                    180.,
                    linear_color_stop(pipe_light, 0.),
                    linear_color_stop(pipe_dark, 1.),
                ),
            ));
            let right = Bounds::new(at(w - 12., 30.), gpui::size(px(thick), px(h - 36.)));
            window.paint_quad(fill(
                right,
                linear_gradient(
                    90.,
                    linear_color_stop(pipe_light, 0.),
                    linear_color_stop(pipe_dark, 1.),
                ),
            ));
            // Flanges with bolts where pipe sections join.
            for x in [w * 0.27, w * 0.71] {
                let f = Bounds::new(at(x - 4., h - 15.), gpui::size(px(8.), px(16.)));
                window.paint_quad(fill(f, flange).corner_radii(px(1.5)));
                dot(window, at(x, h - 12.5), 1.2, bolt);
                dot(window, at(x, h - 3.5), 1.2, bolt);
            }
            for y in [h * 0.36, h * 0.70] {
                let f = Bounds::new(at(w - 15., y - 4.), gpui::size(px(16.), px(8.)));
                window.paint_quad(fill(f, flange).corner_radii(px(1.5)));
                dot(window, at(w - 12.5, y), 1.2, bolt);
                dot(window, at(w - 3.5, y), 1.2, bolt);
            }
            // The corner elbow.
            let elbow = Bounds::new(at(w - 15., h - 15.), gpui::size(px(15.), px(15.)));
            window.paint_quad(fill(elbow, pipe_light).corner_radii(px(4.)));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();

    let glow = |color: Hsla, blur: f32, spread: f32| BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    };
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .overflow_hidden()
        // A warm lamp at the top left and rust light from the furnace below.
        .child(
            div()
                .absolute()
                .top(px(40.))
                .left(px(60.))
                .size(px(20.))
                .rounded_full()
                .shadow(vec![glow(theme.brass.opacity(0.10), 320., 160.)]),
        )
        .child(
            div()
                .absolute()
                .bottom(px(-40.))
                .right(px(260.))
                .size(px(20.))
                .rounded_full()
                .shadow(vec![glow(theme.accent.opacity(0.08), 300., 120.)]),
        )
        // Each speed makes a whole number of sectors per turn of the
        // driving gear, so even the counter-rotating cog wraps cleanly.
        .child(
            div()
                .absolute()
                .left(px(jx - 74.))
                .top(px(jy + 46.))
                .size(px(288.))
                .child(gear(angle)),
        )
        .child(
            div()
                .absolute()
                .left(px(jx + 158.))
                .top(px(jy + 22.))
                .size(px(148.))
                .child(gear(-angle * 2. + 9.)),
        )
        .child(
            div()
                .absolute()
                .right(px(42. - jx))
                .bottom(px(82. - jy))
                .size(px(216.))
                .child(gear(angle * 1.375)),
        )
        .child(pipes)
        // Move both oxide washes with the underlying pipework.
        .child(
            div()
                .absolute()
                .left(px(jx))
                .bottom(px(2. - jy))
                .w_full()
                .h(px(10.))
                .child(art::layer(&art::PIPE)),
        )
        .child(
            div()
                .absolute()
                .right(px(2. - jx))
                .top(px(jy))
                .h_full()
                .w(px(10.))
                .child(art::layer(&art::RISER)),
        )
}

/// The play button's valve wheel: a brass rim, five spokes and a hub.
pub(super) fn valve(degrees: f32, playing: bool, theme: &Theme) -> impl IntoElement {
    let spoke = theme.brass;
    let mark = theme.text;
    let moving = canvas(
        |_, _, _| {},
        move |b, (), window, _| {
            let c = b.center();
            let r = f32::from(b.size.width.min(b.size.height)) / 2.;
            let start = degrees.to_radians();
            for i in 0..5 {
                let a = start + i as f32 * TAU / 5.0;
                let at = |s: f32| point(c.x + px(r * s * a.cos()), c.y + px(r * s * a.sin()));
                paint(
                    window,
                    polyline(&[at(0.58), at(0.77)], r * 0.12, false),
                    spoke,
                );
            }
            // Play or pause, centered on the hub (a triangle's visual centre
            // is right of its box's centre, so it is shifted back a little).
            let s = r * 0.25;
            if playing {
                for dx in [-s * 0.45, s * 0.45] {
                    let bar = Bounds::new(
                        point(c.x + px(dx - s * 0.18), c.y - px(s * 0.8)),
                        gpui::size(px(s * 0.36), px(s * 1.6)),
                    );
                    window.paint_quad(fill(bar, mark).corner_radii(px(0.8)));
                }
            } else {
                let x = c.x;
                let tri = [
                    point(x - px(s * 0.55), c.y - px(s * 0.85)),
                    point(x + px(s * 1.0), c.y),
                    point(x - px(s * 0.55), c.y + px(s * 0.85)),
                ];
                paint(window, polygon(&tri), mark);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    div()
        .size_full()
        .relative()
        .child(art::layer(&art::VALVE))
        .child(moving)
}

/// Points along an arc; angles in degrees, 0 pointing up, clockwise.
fn arc(c: Point<Pixels>, r: f32, from: f32, to: f32, steps: usize) -> Vec<Point<Pixels>> {
    let steps = steps.max(1);
    (0..=steps)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / steps as f32).to_radians();
            point(c.x + px(r * a.sin()), c.y - px(r * a.cos()))
        })
        .collect()
}

/// A pressure gauge: a 240° dial with ticks, a red zone and a needle.
pub(super) fn gauge(value: f32, theme: &Theme) -> impl IntoElement {
    let needle = theme.iron;
    let pin = theme.brass;
    let hand = canvas(
        |_, _, _| {},
        move |b, (), window, _| {
            let c = b.center();
            let r = f32::from(b.size.width.min(b.size.height)) / 2.;
            let a = -120. + 240. * value.clamp(0., 1.);
            let tip = arc(c, r * 0.58, a, a, 0)[0];
            let tail = arc(c, -r * 0.17, a, a, 0)[0];
            paint(window, polyline(&[tail, tip], 1.8, false), needle);
            dot(window, c, r * 0.12, needle);
            dot(window, c, r * 0.055, pin);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    div()
        .size_full()
        .relative()
        .child(art::layer(&art::GAUGE))
        .child(hand)
}

/// The volume dial: an iron knob with a brass rim, a ring of ticks lit up
/// to the level, and a pointer.
pub(super) fn dial(value: f32, theme: &Theme) -> impl IntoElement {
    let lit = theme.accent;
    let unlit = theme.iron_light;
    let pointer = theme.text;
    let markings = canvas(
        |_, _, _| {},
        move |b, (), window, _| {
            let c = b.center();
            let r = f32::from(b.size.width.min(b.size.height)) / 2.;
            let value = value.clamp(0., 1.);
            for i in 0..=12 {
                let t = i as f32 / 12.;
                let a = -135. + 270. * t;
                let outer = arc(c, r, a, a, 0)[0];
                let inner = arc(c, r * 0.84, a, a, 0)[0];
                let color = if t <= value + 1e-3 { lit } else { unlit };
                paint(window, polyline(&[inner, outer], 1.5, false), color);
            }
            let a = -135. + 270. * value;
            let from = arc(c, r * 0.16, a, a, 0)[0];
            let to = arc(c, r * 0.53, a, a, 0)[0];
            paint(window, polyline(&[from, to], 2.0, false), pointer);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    div()
        .size_full()
        .relative()
        .child(art::layer(&art::DIAL))
        .child(markings)
}

/// The progress track as a row of segments, lit up to `value`.
pub(super) fn segments(value: f32, theme: &Theme) -> impl IntoElement {
    let lit = theme.accent;
    let head = theme.brass;
    let unlit = theme.selected;
    canvas(
        |_, _, _| {},
        move |b, (), window, _| {
            let (seg, gap) = (4., 2.);
            let width = f32::from(b.size.width);
            let count = ((width + gap) / (seg + gap)).floor().max(1.) as usize;
            let filled = (value.clamp(0., 1.) * count as f32).round() as usize;
            let h = px(6.);
            let y = b.origin.y + (b.size.height - h) / 2.;
            for i in 0..count {
                let x = b.origin.x + px(i as f32 * (seg + gap));
                let color = if i + 1 == filled {
                    head
                } else if i < filled {
                    lit
                } else {
                    unlit
                };
                window.paint_quad(
                    fill(Bounds::new(point(x, y), gpui::size(px(seg), h)), color)
                        .corner_radii(px(1.)),
                );
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cog_frames_loop_in_both_directions() {
        assert_eq!(cog_frame(0.), cog_frame(45.));
        assert_eq!(cog_frame(-0.5625), COLUMNS * ROWS - 1);
        for speed in [1., -2., 1.375, 0.75] {
            assert_eq!(cog_frame(360. * speed), 0);
        }
    }

    #[test]
    fn arc_points_are_finite_even_for_a_single_point() {
        let c = point(px(10.), px(10.));
        for p in arc(c, 5., 30., 30., 0)
            .into_iter()
            .chain(arc(c, 5., -120., 120., 8))
        {
            assert!(f32::from(p.x).is_finite() && f32::from(p.y).is_finite());
        }
    }
}
