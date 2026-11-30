// SPDX-License-Identifier: GPL-3.0-only

//! Fun, artistic, semi-transparent background audio visualizers rendered behind the Album Art.
//!
//! Includes seven soft atmospheric modes beyond plain bars/waveforms:
//! - **Aurora Orbit**: Layered organic radial aurora ribbons, beat-reactive halo ripples,
//!   and orbiting firefly starlight particles.
//! - **Nebula**: Soft drifting translucent plasma clouds connected by luminous constellations.
//! - **Silk Waves**: Layered horizontal flowing silk ribbons modulated gently by the spectrum.
//! - **Starlight**: Out-of-focus drifting bokeh orbs, twinkling stars, and faint shooting stars.
//! - **Prism Halo**: Large, kinetic liquid-light halos sweeping across the window with bold chromatic dispersion.
//! - **Tide Pool**: Soft drifting caustic pools emitting concentric water droplet ripples.
//! - **Lyric Drift**: Smooth kinetic typography that pops in words from the current track's lyrics to the music.

use crate::app::Message;
use crate::audio::visualizer::{NUM_VIZ_BANDS, VizFrameState, VizMode};
use crate::library::lyrics::ParsedLyrics;
use cosmic::iced::alignment::Horizontal;
use cosmic::iced::font::{Family, Stretch, Style, Weight};
use cosmic::iced::{Alignment, Color, Font, Length, Point, Rectangle, Renderer, mouse};
use cosmic::prelude::*;
use cosmic::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use cosmic::widget::{self, canvas as canvas_widget};
use std::f32::consts::{PI, TAU};

/// Renders the semi-transparent visualizer canvas filling the open background behind Album Art.
pub fn background_canvas<'a>(
    mode: VizMode,
    state: &'a VizFrameState,
    lyrics: Option<&ParsedLyrics>,
    position_ms: u64,
    fallback_title: Option<&str>,
) -> Element<'a, Message> {
    if mode == VizMode::Off {
        return widget::space::horizontal()
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
    }

    let lyric_words = if mode == VizMode::LyricDrift {
        extract_lyric_words(lyrics, position_ms, fallback_title)
    } else {
        Vec::new()
    };

    canvas_widget(VisualizerProgram {
        mode,
        viz: state.clone(),
        lyric_words,
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Subtle top-right pill to cycle stage / visualizer styles
/// (`Aurora` / `Nebula` / `Silk Waves` / `Starlight` / `Prism Halo` / `Tide Pool` / `Lyric Drift` / `Lyrics` / `Viz Off`).
pub fn mode_pill<'a>(mode: VizMode) -> Element<'a, Message> {
    let icon_name = match mode {
        VizMode::Off => "display-brightness-off-symbolic",
        VizMode::Lyrics => "format-justify-center-symbolic",
        _ => "insert-star-symbolic",
    };

    let viz_content = widget::row::with_capacity(2)
        .push(widget::icon::from_name(icon_name).size(14))
        .push(widget::text::caption_heading(mode.label()).size(12.0))
        .spacing(5)
        .align_y(Alignment::Center);

    let viz_btn = widget::button::custom(viz_content)
        .padding([7, 12, 7, 12])
        .class(stage_pill_style(
            mode == VizMode::Lyrics,
            [12.0, 0.0, 0.0, 12.0],
        ))
        .on_press(Message::CycleVizMode);

    widget::container(widget::tooltip(
        viz_btn,
        widget::text::caption("Switch Visualizer / Lyrics Mode (V)"),
        widget::tooltip::Position::Bottom,
    ))
    .width(Length::Fill)
    .align_x(Horizontal::Right)
    .padding([14, 0, 0, 0])
    .into()
}

fn stage_pill_style(active: bool, radius: [f32; 4]) -> cosmic::theme::Button {
    cosmic::theme::Button::Custom {
        active: Box::new(move |_, theme| {
            let cosmic = theme.cosmic();
            let bg: Color = cosmic.primary_container_color().into();
            let accent: Color = cosmic.accent_color().into();
            widget::button::Style {
                background: Some(
                    if active {
                        Color { a: 0.28, ..accent }
                    } else {
                        Color { a: 0.72, ..bg }
                    }
                    .into(),
                ),
                border_radius: radius.into(),
                border_width: 1.0,
                border_color: Color {
                    a: if active { 0.80 } else { 0.32 },
                    ..accent
                },
                text_color: Some(cosmic.on_bg_color().into()),
                icon_color: Some(accent),
                ..Default::default()
            }
        }),
        disabled: Box::new(|_| widget::button::Style::default()),
        hovered: Box::new(move |_, theme| {
            let cosmic = theme.cosmic();
            let bg: Color = cosmic.secondary_container_color().into();
            let accent: Color = cosmic.accent_color().into();
            widget::button::Style {
                background: Some(Color { a: 0.90, ..bg }.into()),
                border_radius: radius.into(),
                border_width: 1.5,
                border_color: accent,
                text_color: Some(cosmic.on_bg_color().into()),
                icon_color: Some(accent),
                ..Default::default()
            }
        }),
        pressed: Box::new(move |_, theme| {
            let cosmic = theme.cosmic();
            let accent: Color = cosmic.accent_color().into();
            widget::button::Style {
                background: Some(Color { a: 0.30, ..accent }.into()),
                border_radius: radius.into(),
                border_width: 1.5,
                border_color: accent,
                text_color: Some(cosmic.on_bg_color().into()),
                icon_color: Some(accent),
                ..Default::default()
            }
        }),
    }
}

struct VisualizerProgram {
    mode: VizMode,
    viz: VizFrameState,
    lyric_words: Vec<String>,
}

impl canvas::Program<Message, cosmic::Theme, Renderer> for VisualizerProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());
        if bounds.width <= 1.0 || bounds.height <= 1.0 {
            return vec![frame.into_geometry()];
        }

        let accent: Color = theme.cosmic().accent_color().into();
        let palette = build_palette(accent);

        match self.mode {
            VizMode::AuroraOrbit => draw_aurora_orbit(&mut frame, bounds, &self.viz, &palette),
            VizMode::Nebula => draw_nebula(&mut frame, bounds, &self.viz, &palette),
            VizMode::SilkWaves => draw_silk_waves(&mut frame, bounds, &self.viz, &palette),
            VizMode::Starlight => draw_starlight(&mut frame, bounds, &self.viz, &palette),
            VizMode::PrismHalo => draw_prism_halo(&mut frame, bounds, &self.viz, &palette),
            VizMode::TidePool => draw_tide_pool(&mut frame, bounds, &self.viz, &palette),
            VizMode::LyricDrift => draw_lyric_drift(
                &mut frame,
                bounds,
                &self.viz,
                &palette,
                &self.lyric_words,
            ),
            VizMode::Lyrics => draw_lyrics_ambient(&mut frame, bounds, &self.viz, &palette),
            VizMode::Off => {}
        }

        vec![frame.into_geometry()]
    }
}

/// Harmonious 4-color palette anchored on the user's COSMIC accent + fresh mint/coral/violet tones.
struct VizPalette {
    c0: Color, // COSMIC accent
    c1: Color, // Peppermint teal
    c2: Color, // Warm coral / magenta
    c3: Color, // Soft sky / lavender
}

fn build_palette(accent: Color) -> VizPalette {
    let mint = Color::from_rgb(0.20, 0.85, 0.65);
    let coral = Color::from_rgb(0.95, 0.42, 0.56);
    let violet = Color::from_rgb(0.54, 0.46, 0.96);
    VizPalette {
        c0: accent,
        c1: mix_color(accent, mint, 0.62),
        c2: mix_color(accent, coral, 0.68),
        c3: mix_color(accent, violet, 0.60),
    }
}

impl VizPalette {
    fn sample(&self, t: f32, alpha: f32) -> Color {
        let t = t.rem_euclid(1.0) * 4.0;
        let base = if t < 1.0 {
            mix_color(self.c0, self.c1, t)
        } else if t < 2.0 {
            mix_color(self.c1, self.c2, t - 1.0)
        } else if t < 3.0 {
            mix_color(self.c2, self.c3, t - 2.0)
        } else {
            mix_color(self.c3, self.c0, t - 3.0)
        };
        Color {
            a: alpha.clamp(0.0, 1.0),
            ..base
        }
    }
}

fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.0,
    }
}

/// Subtle breathing ambient color wash rendered softly behind the main-window Lyrics mode.
fn draw_lyrics_ambient(
    frame: &mut Frame,
    bounds: Rectangle,
    viz: &VizFrameState,
    pal: &VizPalette,
) {
    let t = viz.time;
    let w = bounds.width;
    let h = bounds.height;
    let min_dim = w.min(h);

    let centers = [
        Point::new(
            w * (0.32 + 0.08 * (t * 0.25).sin()),
            h * (0.36 + 0.06 * (t * 0.19).cos()),
        ),
        Point::new(
            w * (0.68 + 0.08 * (t * 0.21 + 2.1).cos()),
            h * (0.62 + 0.07 * (t * 0.17 + 1.0).sin()),
        ),
    ];

    for (i, c) in centers.iter().enumerate() {
        let base_r = min_dim * (0.36 + viz.bass * 0.10 + (i as f32) * 0.06);
        for layer in (0..4).rev() {
            let frac = (layer as f32 + 1.0) / 4.0;
            let r = base_r * (0.55 + frac * 0.65);
            let alpha = (0.022 + viz.energy * 0.024) * (1.15 - frac * 0.78);
            let color = pal.sample(t * 0.03 + (i as f32) * 0.42 + frac * 0.15, alpha);
            frame.fill(&Path::circle(*c, r), color);
        }
    }
}

/// Mode 1: **Aurora Orbit** — Layered translucent organic aurora ribbons radiating from behind
/// the album art, beat-triggered shockwave ripples, and orbiting firefly particles.
fn draw_aurora_orbit(frame: &mut Frame, bounds: Rectangle, viz: &VizFrameState, pal: &VizPalette) {
    let center = Point::new(bounds.width * 0.5, bounds.height * 0.48);
    let scale = bounds.width.min(bounds.height) * 0.5;
    let t = viz.time;

    // 1. Soft breathing core glow behind the Album Art
    let glow_r = scale * (0.48 + viz.bass * 0.24 + viz.beat_flash * 0.08);
    for layer in (0..4).rev() {
        let frac = (layer as f32 + 1.0) / 4.0;
        let r = glow_r * (0.62 + frac * 0.52);
        let alpha = (0.045 + viz.energy * 0.055) * (1.15 - frac * 0.75);
        let c = pal.sample(t * 0.05 + frac * 0.25, alpha);
        frame.fill(&Path::circle(center, r), c);
    }

    // 2. Three layered organic translucent aurora ribbons
    let points_count = 72usize;
    for layer in 0..3 {
        let lf = layer as f32;
        let base_r = scale * (0.42 + lf * 0.13 + viz.bass * (0.14 - lf * 0.02));
        let rot = t * (0.18 + lf * 0.09) * if layer % 2 == 0 { 1.0 } else { -0.8 };
        let lobe_freq = 3.0 + lf * 2.0;

        let mut pts = Vec::with_capacity(points_count);
        for i in 0..points_count {
            let frac = i as f32 / points_count as f32;
            let ang = frac * TAU + rot;
            // Symmetrical frequency lookup so the closed loop meets seamlessly
            let sym = if frac <= 0.5 { frac * 2.0 } else { (1.0 - frac) * 2.0 };
            let band_idx = ((sym * (NUM_VIZ_BANDS - 1) as f32) as usize).min(NUM_VIZ_BANDS - 1);
            let band = viz.bands[band_idx];

            let wave = (ang * lobe_freq + t * (1.1 + lf * 0.4)).sin() * (0.045 + viz.mid * 0.09)
                + (ang * (lobe_freq + 3.0) - t * 1.6).cos() * (0.025 + viz.treble * 0.07);
            let r = base_r * (1.0 + wave + band * (0.26 - lf * 0.04));
            pts.push(Point::new(center.x + ang.cos() * r, center.y + ang.sin() * r));
        }

        let ribbon = smooth_closed_path(&pts);
        let fill_alpha = (0.07 + viz.energy * 0.09 - lf * 0.015).max(0.03);
        let stroke_alpha = (0.20 + viz.energy * 0.30 - lf * 0.04).max(0.08);
        let hue = (t * 0.04 + lf * 0.31) % 1.0;

        frame.fill(&ribbon, pal.sample(hue, fill_alpha));
        frame.stroke(
            &ribbon,
            Stroke::default()
                .with_color(pal.sample(hue + 0.12, stroke_alpha))
                .with_width(1.6 + viz.bass * 1.4),
        );
    }

    // 3. Beat-triggered expanding halo ripples
    for ring in &viz.rings {
        let r = scale * ring.radius;
        let c = pal.sample(ring.hue_shift, ring.alpha * 0.65);
        frame.stroke(
            &Path::circle(center, r),
            Stroke::default().with_color(c).with_width(ring.thickness),
        );
    }

    // 4. Orbiting luminous firefly particles + soft sparkle trails
    for (i, p) in viz.particles.iter().enumerate() {
        let band = viz.bands[i % NUM_VIZ_BANDS];
        let wobble = (p.phase * 1.4).sin() * 0.05;
        let r = scale * (p.radius + wobble + band * 0.14);
        let pos = Point::new(center.x + p.angle.cos() * r, center.y + p.angle.sin() * r);
        let size = p.size * (0.75 + band * 1.1 + viz.treble * 0.5);
        let alpha = (0.18 + band * 0.45 + viz.treble * 0.2).min(0.68);

        // Soft outer halo
        frame.fill(
            &Path::circle(pos, size * 2.2),
            pal.sample(p.hue_shift + t * 0.03, alpha * 0.24),
        );
        // Bright core spark
        frame.fill(
            &Path::circle(pos, size),
            pal.sample(p.hue_shift + t * 0.03, alpha),
        );
    }
}

/// Mode 3: **Silk Waves** — Layered horizontal aurora-silk curtains drifting smoothly across
/// the frosted stage, gently rising and glowing with the spectrum.
fn draw_silk_waves(frame: &mut Frame, bounds: Rectangle, viz: &VizFrameState, pal: &VizPalette) {
    let w = bounds.width;
    let h = bounds.height;
    let t = viz.time;
    let bottom_y = h + 24.0;
    let samples = 40usize;

    let mut ribbon_crests = Vec::with_capacity(4);

    for layer in 0..4 {
        let lf = layer as f32;
        let base_y = h * (0.36 + lf * 0.12);
        let amp = h * (0.045 + viz.bass * 0.045 + viz.mid * 0.035);
        let speed = 0.55 + lf * 0.16;
        let phase = lf * 1.35;

        let mut pts = Vec::with_capacity(samples);
        for i in 0..samples {
            let frac = i as f32 / (samples - 1) as f32;
            let x = -20.0 + frac * (w + 40.0);
            let sym = 1.0 - (frac - 0.5).abs() * 2.0;
            let band_idx = ((sym * (NUM_VIZ_BANDS - 1) as f32) as usize).min(NUM_VIZ_BANDS - 1);
            let band = viz.bands[band_idx];

            let swell = (frac * TAU * (1.2 + lf * 0.35) + t * speed + phase).sin()
                + 0.48 * (frac * TAU * (2.6 + lf * 0.4) - t * speed * 0.72 + phase * 1.7).cos();
            let y = base_y + swell * amp - band * h * (0.055 + viz.energy * 0.04);
            pts.push(Point::new(x, y));
        }

        let hue = (t * 0.035 + lf * 0.24) % 1.0;
        let fill_alpha = (0.045 + viz.energy * 0.055 - lf * 0.006).max(0.03);
        let stroke_alpha = (0.20 + viz.energy * 0.22 - lf * 0.02).min(0.45);
        let stroke_w = 1.6 + viz.bass * 1.2 + if layer == 0 { 0.4 } else { 0.0 };

        let veil = smooth_ribbon_fill_path(&pts, bottom_y);
        frame.fill(&veil, pal.sample(hue, fill_alpha));

        let crest = smooth_open_path(&pts);
        frame.stroke(
            &crest,
            Stroke::default()
                .with_color(pal.sample(hue + 0.10, stroke_alpha))
                .with_width(stroke_w),
        );

        ribbon_crests.push(pts);
    }

    // Soft floating sparks drifting near the silk crests
    for (i, p) in viz.particles.iter().take(24).enumerate() {
        let band = viz.bands[i % NUM_VIZ_BANDS];
        let layer_pts = &ribbon_crests[i % ribbon_crests.len()];
        let drift_x = ((p.angle / TAU) + t * 0.025 * p.speed.signum()).rem_euclid(1.0);
        let sample_idx = ((drift_x * (layer_pts.len() - 1) as f32) as usize).min(layer_pts.len() - 1);
        let anchor = layer_pts[sample_idx];
        let y_offset = (p.phase * 1.3).sin() * (h * 0.045) - band * (h * 0.04);
        let pos = Point::new(anchor.x, anchor.y + y_offset);
        let size = (1.6 + p.size * 0.48) * (0.75 + band * 0.9);
        let alpha = (0.14 + band * 0.30 + viz.treble * 0.16).min(0.48);

        frame.fill(
            &Path::circle(pos, size * 2.2),
            pal.sample(p.hue_shift + t * 0.03, alpha * 0.24),
        );
        frame.fill(
            &Path::circle(pos, size),
            pal.sample(p.hue_shift + t * 0.03, alpha),
        );
    }
}

/// Mode 4: **Starlight** — Tranquil drifting bokeh orbs, twinkling treble stars,
/// and occasional faint shooting-star light trails across frosted glass.
fn draw_starlight(frame: &mut Frame, bounds: Rectangle, viz: &VizFrameState, pal: &VizPalette) {
    let w = bounds.width;
    let h = bounds.height;
    let scale = w.min(h) * 0.5;
    let t = viz.time;

    // 5 ultra-soft out-of-focus bokeh orbs drifting lazily
    for i in 0..5 {
        let fi = i as f32;
        let band = viz.bands[(i * 6) % NUM_VIZ_BANDS];
        let x = w * (0.5 + 0.36 * (t * (0.18 + fi * 0.04) + fi * 1.7).sin());
        let y = h * (0.48 + 0.32 * (t * (0.14 + fi * 0.035) + fi * 2.3).cos());
        let r = scale * (0.24 + (fi % 3.0) * 0.08 + viz.bass * 0.08 + band * 0.08);
        let alpha = (0.022 + band * 0.032 + viz.energy * 0.015).min(0.06);
        let hue = (fi * 0.21 + t * 0.025) % 1.0;

        draw_soft_glow(frame, Point::new(x, y), r, 3, hue, alpha, pal);
    }

    // 42 twinkling stars distributed smoothly across the stage
    for (i, p) in viz.particles.iter().take(42).enumerate() {
        let fi = i as f32;
        let band = viz.bands[i % NUM_VIZ_BANDS];
        let bx = ((fi * 0.618_034 + t * 0.008 * p.speed).rem_euclid(1.0)) * w;
        let by = ((fi * 0.381_966 + t * 0.005 * (p.hue_shift - 0.5)).rem_euclid(1.0)) * h;
        let pos = Point::new(bx, by);

        let twinkle = 0.45 + 0.55 * (p.phase * 1.6 + fi * 0.7).sin();
        let size = (1.3 + p.size * 0.42) * (0.7 + twinkle * 0.45 + band * 0.75);
        let alpha = (0.12 + twinkle * 0.20 + band * 0.24 + viz.treble * 0.16).min(0.48);
        let hue = p.hue_shift + t * 0.03;

        frame.fill(&Path::circle(pos, size * 2.4), pal.sample(hue, alpha * 0.20));
        frame.fill(&Path::circle(pos, size), pal.sample(hue, alpha));

        // Delicate 4-point cross-glint on the brightest 8 stars
        if i % 5 == 0 && i < 40 {
            let arm = size * (2.6 + viz.treble * 2.2 + twinkle * 1.4);
            let glint_color = pal.sample(hue + 0.08, alpha * 0.55);
            let glint_stroke = Stroke::default().with_color(glint_color).with_width(1.0);
            frame.stroke(
                &Path::line(Point::new(pos.x - arm, pos.y), Point::new(pos.x + arm, pos.y)),
                glint_stroke,
            );
            frame.stroke(
                &Path::line(Point::new(pos.x, pos.y - arm), Point::new(pos.x, pos.y + arm)),
                glint_stroke,
            );
        }
    }

    // 2 occasional faint shooting-star light trails
    for s in 0..2 {
        let sf = s as f32;
        let cycle = (t * 0.22 + sf * 0.53).rem_euclid(1.0);
        if cycle < 0.38 {
            let p = cycle / 0.38;
            let fade = (p * PI).sin();
            let start_x = w * (0.18 + sf * 0.35);
            let start_y = h * (0.14 + sf * 0.18);
            let dx = w * 0.32;
            let dy = h * 0.16;
            let head = Point::new(start_x + dx * p, start_y + dy * p);
            let tail = Point::new(
                start_x + dx * (p - 0.12).max(0.0),
                start_y + dy * (p - 0.12).max(0.0),
            );
            let hue = t * 0.04 + sf * 0.42;
            let trail_alpha = fade * (0.18 + viz.treble * 0.20).min(0.42);

            frame.stroke(
                &Path::line(tail, head),
                Stroke::default()
                    .with_color(pal.sample(hue, trail_alpha))
                    .with_width(1.6),
            );
            frame.fill(
                &Path::circle(head, 2.4 + viz.treble * 1.5),
                pal.sample(hue + 0.06, trail_alpha * 1.15),
            );
        }
    }
}

/// Mode 5: **Prism Halo** — Huge, sweeping liquid-light halos gliding around the window
/// with bold frosted-glass chromatic dispersion strokes and dramatic beat expansion.
fn draw_prism_halo(frame: &mut Frame, bounds: Rectangle, viz: &VizFrameState, pal: &VizPalette) {
    let center = Point::new(bounds.width * 0.5, bounds.height * 0.48);
    let scale = bounds.width.min(bounds.height) * 0.5;
    let t = viz.time;

    // Soft breathing core glow behind the Album Art
    let glow_r = scale * (0.55 + viz.bass * 0.25 + viz.beat_flash * 0.12);
    draw_soft_glow(
        frame,
        center,
        glow_r,
        4,
        t * 0.05,
        0.045 + viz.energy * 0.055,
        pal,
    );

    // 5 huge kinetic halos gliding smoothly along wide orbital paths
    let points_count = 64usize;
    for ring_idx in 0..5 {
        let rf = ring_idx as f32;
        let base_r = scale * (0.48 + rf * 0.20 + viz.bass * (0.26 - rf * 0.02) + viz.beat_flash * 0.14);
        let rot = t * (0.42 + rf * 0.16) * if ring_idx % 2 == 0 { 1.0 } else { -0.9 };

        // Exaggerated orbital/Lissajous center drift so rings sweep and overlap like refracting lenses
        let ring_center = Point::new(
            center.x + scale * 0.16 * (t * 0.65 + rf * 1.15).sin(),
            center.y + scale * 0.12 * (t * 0.52 + rf * 1.65).cos(),
        );

        let disp = 9.0 + rf * 4.0 + viz.bass * 20.0 + viz.beat_flash * 16.0;
        let disp_ang = t * 0.85 + rf * 1.1;
        let offset = Point::new(disp_ang.cos() * disp, disp_ang.sin() * disp);

        let mut pts = Vec::with_capacity(points_count);
        let mut pts_shift_a = Vec::with_capacity(points_count);
        let mut pts_shift_b = Vec::with_capacity(points_count);

        for i in 0..points_count {
            let frac = i as f32 / points_count as f32;
            let ang = frac * TAU + rot;
            let sym = if frac <= 0.5 { frac * 2.0 } else { (1.0 - frac) * 2.0 };
            let band_idx = ((sym * (NUM_VIZ_BANDS - 1) as f32) as usize).min(NUM_VIZ_BANDS - 1);
            let band = viz.bands[band_idx];

            // Bold elastic harmonic swell (still velvety smooth via smooth_closed_path)
            let swell = (ang * (2.0 + rf) + t * 1.45).sin() * (0.075 + viz.mid * 0.16)
                + (ang * (3.0 + rf) - t * 1.15).cos() * (0.045 + viz.treble * 0.11);
            let r = base_r * (1.0 + swell + band * (0.24 - rf * 0.02));
            let pt = Point::new(ring_center.x + ang.cos() * r, ring_center.y + ang.sin() * r);
            pts.push(pt);
            pts_shift_a.push(Point::new(pt.x + offset.x, pt.y + offset.y));
            pts_shift_b.push(Point::new(pt.x - offset.x, pt.y - offset.y));
        }

        let hue = (t * 0.05 + rf * 0.19) % 1.0;
        let halo_path = smooth_closed_path(&pts);
        let fill_alpha = (0.04 + viz.energy * 0.05 - rf * 0.005).max(0.02);
        let ghost_alpha = (0.18 + viz.energy * 0.24 - rf * 0.015).clamp(0.10, 0.48);
        let rim_alpha = (0.24 + viz.energy * 0.28 + viz.beat_flash * 0.10 - rf * 0.02).clamp(0.14, 0.58);

        frame.fill(&halo_path, pal.sample(hue, fill_alpha));
        frame.stroke(
            &smooth_closed_path(&pts_shift_a),
            Stroke::default()
                .with_color(pal.sample(hue + 0.18, ghost_alpha))
                .with_width(1.8 + viz.bass * 1.4),
        );
        frame.stroke(
            &smooth_closed_path(&pts_shift_b),
            Stroke::default()
                .with_color(pal.sample(hue + 0.50, ghost_alpha))
                .with_width(1.8 + viz.bass * 1.4),
        );
        frame.stroke(
            &halo_path,
            Stroke::default()
                .with_color(pal.sample(hue + 0.06, rim_alpha))
                .with_width(2.2 + viz.bass * 1.8),
        );
    }

    // Bright expanding beat ripples
    for ring in &viz.rings {
        frame.stroke(
            &Path::circle(center, scale * ring.radius * 1.25),
            Stroke::default()
                .with_color(pal.sample(ring.hue_shift, ring.alpha * 0.65))
                .with_width(ring.thickness * 1.15),
        );
    }
}

/// Mode 6: **Tide Pool** — Soft drifting bioluminescent water-caustic pools emitting
/// peaceful concentric droplet ripples and surface shimmer.
fn draw_tide_pool(frame: &mut Frame, bounds: Rectangle, viz: &VizFrameState, pal: &VizPalette) {
    let w = bounds.width;
    let h = bounds.height;
    let scale = w.min(h) * 0.5;
    let center = Point::new(w * 0.5, h * 0.48);
    let t = viz.time * 0.72;

    // 4 slowly drifting caustic pools with cyclical droplet rings
    for i in 0..4 {
        let fi = i as f32;
        let band = viz.bands[(i * 7 + 2) % NUM_VIZ_BANDS];
        let pool_pos = Point::new(
            w * (0.5 + 0.30 * (t * (0.28 + fi * 0.06) + fi * 1.55).sin()),
            h * (0.48 + 0.26 * (t * (0.24 + fi * 0.05) + fi * 2.15).cos()),
        );
        let pool_hue = (fi * 0.23 + t * 0.03) % 1.0;
        let pool_r = scale * (0.22 + (fi % 2.0) * 0.06 + band * 0.14 + viz.bass * 0.08);

        draw_soft_glow(
            frame,
            pool_pos,
            pool_r,
            3,
            pool_hue,
            (0.025 + band * 0.035).min(0.06),
            pal,
        );

        for r_idx in 0..3 {
            let phase = (t * (0.22 + viz.mid * 0.10) + fi * 0.27 + (r_idx as f32) / 3.0).rem_euclid(1.0);
            let ring_r = scale * (0.06 + phase * (0.58 + band * 0.22 + viz.bass * 0.12));
            let fade = (phase * PI).sin();
            let ring_alpha = fade * (0.12 + band * 0.20 + viz.energy * 0.10).min(0.38);

            frame.stroke(
                &Path::circle(pool_pos, ring_r),
                Stroke::default()
                    .with_color(pal.sample(pool_hue + phase * 0.18, ring_alpha))
                    .with_width(1.2 + (1.0 - phase) * 1.4),
            );
        }
    }

    // Center beat-triggered droplet ripples
    for ring in &viz.rings {
        frame.stroke(
            &Path::circle(center, scale * ring.radius),
            Stroke::default()
                .with_color(pal.sample(ring.hue_shift + 0.08, ring.alpha * 0.58))
                .with_width(ring.thickness),
        );
    }

    // Faint shimmering water-surface motes
    for (i, p) in viz.particles.iter().take(24).enumerate() {
        let band = viz.bands[i % NUM_VIZ_BANDS];
        let x = w * (0.5 + 0.42 * p.radius * (p.angle * 0.7 + t * 0.18).cos());
        let y = h * (0.48 + 0.38 * p.radius * (p.angle * 0.7 + t * 0.14).sin());
        let shimmer = 0.4 + 0.6 * (p.phase * 1.5).sin();
        let size = (1.5 + p.size * 0.42) * (0.7 + band * 0.8);
        let alpha = (0.10 + shimmer * 0.18 + viz.treble * 0.16).min(0.42);
        frame.fill(
            &Path::circle(Point::new(x, y), size),
            pal.sample(p.hue_shift + t * 0.03, alpha),
        );
    }
}

/// Mode 7: **Lyric Drift** — Smooth kinetic typography that floats words from the track's
/// lyrics across frosted glass, popping them in and pulsing gently to the music.
fn draw_lyric_drift(
    frame: &mut Frame,
    bounds: Rectangle,
    viz: &VizFrameState,
    pal: &VizPalette,
    words: &[String],
) {
    let w = bounds.width;
    let h = bounds.height;
    let scale = w.min(h) * 0.5;
    let center = Point::new(w * 0.5, h * 0.48);
    let t = viz.time;

    // 3 soft drifting ambient glows matching Aurora / Nebula cohesion
    for i in 0..3 {
        let fi = i as f32;
        let band = viz.bands[(i * 8 + 2) % NUM_VIZ_BANDS];
        let pos = Point::new(
            w * (0.5 + 0.28 * (t * (0.20 + fi * 0.05) + fi * 1.9).sin()),
            h * (0.48 + 0.24 * (t * (0.17 + fi * 0.04) + fi * 2.4).cos()),
        );
        let r = scale * (0.34 + fi * 0.06 + viz.bass * 0.12 + band * 0.10);
        draw_soft_glow(
            frame,
            pos,
            r,
            3,
            (t * 0.03 + fi * 0.28) % 1.0,
            (0.025 + band * 0.03 + viz.energy * 0.015).min(0.065),
            pal,
        );
    }

    // Gentle beat ripples
    for ring in &viz.rings {
        frame.stroke(
            &Path::circle(center, scale * ring.radius),
            Stroke::default()
                .with_color(pal.sample(ring.hue_shift, ring.alpha * 0.42))
                .with_width(ring.thickness),
        );
    }

    if words.is_empty() {
        return;
    }

    // 8 balanced flank lanes framing the album art (4 left, 4 right), clear of pills & footer
    const LANES: [(f32, f32); 8] = [
        (0.15, 0.28),
        (0.84, 0.25),
        (0.21, 0.44),
        (0.79, 0.41),
        (0.13, 0.57),
        (0.86, 0.56),
        (0.20, 0.69),
        (0.80, 0.68),
    ];

    const FONTS: [Font; 8] = [
        Font {
            family: Family::SansSerif,
            weight: Weight::ExtraBold,
            stretch: Stretch::Normal,
            style: Style::Normal,
        },
        Font {
            family: Family::Serif,
            weight: Weight::Normal,
            stretch: Stretch::Normal,
            style: Style::Italic,
        },
        Font {
            family: Family::SansSerif,
            weight: Weight::Light,
            stretch: Stretch::Normal,
            style: Style::Normal,
        },
        Font {
            family: Family::Serif,
            weight: Weight::Bold,
            stretch: Stretch::Normal,
            style: Style::Normal,
        },
        Font {
            family: Family::Monospace,
            weight: Weight::Medium,
            stretch: Stretch::Normal,
            style: Style::Normal,
        },
        Font {
            family: Family::SansSerif,
            weight: Weight::Semibold,
            stretch: Stretch::Normal,
            style: Style::Italic,
        },
        Font {
            family: Family::Serif,
            weight: Weight::Light,
            stretch: Stretch::Normal,
            style: Style::Italic,
        },
        Font {
            family: Family::SansSerif,
            weight: Weight::Bold,
            stretch: Stretch::Normal,
            style: Style::Normal,
        },
    ];

    const BASE_SIZES: [f32; 8] = [36.0, 22.0, 17.0, 31.0, 20.0, 27.0, 24.0, 38.0];

    for (i, &(lx, ly)) in LANES.iter().enumerate() {
        let fi = i as f32;
        let band = viz.bands[(i * 4) % NUM_VIZ_BANDS];
        let raw_progress = t * (0.13 + (i % 4) as f32 * 0.022) + fi * 0.137;
        let phase = raw_progress.rem_euclid(1.0);
        let generation = raw_progress.floor().max(0.0) as usize;
        let word = &words[(i + generation * 3) % words.len()];
        let style_idx = (i + generation * 5) % FONTS.len();
        let font = FONTS[style_idx];
        let base_size = BASE_SIZES[style_idx];

        // Smooth pop-in (0..0.18), calm float (0.18..0.78), smooth fade-out (0.78..1.0)
        let (alpha_env, pop_scale) = if phase < 0.18 {
            let p = phase / 0.18;
            let ease = 1.0 - (1.0 - p).powi(3);
            (ease, 0.62 + 0.38 * ease)
        } else if phase > 0.78 {
            let p = (phase - 0.78) / 0.22;
            ((1.0 - p).powi(2), 1.0 + p * 0.08)
        } else {
            (1.0, 1.0)
        };

        if alpha_env <= 0.01 {
            continue;
        }

        let sway =
            (t * (0.65 + (i % 3) as f32 * 0.18) + fi * 1.3).sin() * (14.0 + viz.mid * 18.0);
        let y_drift = -phase * h * 0.085 - band * 10.0;
        let pos_x = w * lx + sway;
        let pos_y = h * ly + y_drift;

        let font_size =
            base_size * pop_scale * (1.0 + band * 0.28 + viz.bass * 0.14 + viz.beat_flash * 0.10);
        let est_w = word.chars().count() as f32 * font_size * 0.56;
        let draw_x = (pos_x - est_w * 0.5).clamp(18.0, (w - est_w - 18.0).max(18.0));
        let draw_y = pos_y.clamp(64.0, (h * 0.72 - font_size).max(64.0));

        let alpha = (alpha_env * (0.28 + band * 0.32 + viz.energy * 0.18)).clamp(0.0, 0.78);
        let hue = (t * 0.035 + fi * 0.11 + phase * 0.12) % 1.0;

        // Subtle multi-ring soft halo so there are no hard circle edges
        let halo_center = Point::new(draw_x + est_w * 0.5, draw_y + font_size * 0.55);
        draw_soft_glow(frame, halo_center, font_size * 1.35, 3, hue, alpha * 0.045, pal);

        let base_col = pal.sample(hue + 0.05, 1.0);
        let crisp = mix_color(base_col, Color::WHITE, 0.35);
        let color = Color { a: alpha, ..crisp };

        frame.fill_text(canvas::Text {
            content: word.clone(),
            position: Point::new(draw_x, draw_y),
            color,
            size: font_size.into(),
            font,
            ..Default::default()
        });
    }
}

fn clean_lyric_word(raw: &str) -> &str {
    raw.trim_matches(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '.' | ',' | '!' | '?' | ';' | ':' | '"' | '\'' | '(' | ')' | '[' | ']' | '—' | '–' | '-'
            )
    })
}

/// Extracts up to 16 clean lyric words near `position_ms`, falling back cleanly to title tokens
/// or musical symbols when a track has no lyrics.
fn extract_lyric_words(
    lyrics: Option<&ParsedLyrics>,
    position_ms: u64,
    fallback_title: Option<&str>,
) -> Vec<String> {
    let mut words = Vec::new();

    if let Some(parsed) = lyrics
        && !parsed.lines.is_empty()
    {
        if parsed.is_synced {
            let active = parsed.active_line_index(position_ms).unwrap_or(0);
            let start = active.saturating_sub(1);
            let end = (active + 2).min(parsed.lines.len() - 1);
            for line in &parsed.lines[start..=end] {
                for tok in line.text.split_whitespace() {
                    let clean = clean_lyric_word(tok);
                    if !clean.is_empty() {
                        words.push(clean.to_string());
                        if words.len() >= 16 {
                            return words;
                        }
                    }
                }
            }
            // If nearby lines yielded fewer than 4 words, scan outward for more context
            if words.len() < 4 {
                let mut dist = 3usize;
                while words.len() < 16 && (active >= dist || active + dist < parsed.lines.len()) {
                    if let Some(line) = parsed.lines.get(active + dist) {
                        for tok in line.text.split_whitespace() {
                            let clean = clean_lyric_word(tok);
                            if !clean.is_empty() {
                                words.push(clean.to_string());
                                if words.len() >= 16 {
                                    return words;
                                }
                            }
                        }
                    }
                    if active >= dist
                        && let Some(line) = parsed.lines.get(active - dist)
                    {
                        for tok in line.text.split_whitespace() {
                            let clean = clean_lyric_word(tok);
                            if !clean.is_empty() {
                                words.push(clean.to_string());
                                if words.len() >= 16 {
                                    return words;
                                }
                            }
                        }
                    }
                    dist += 1;
                }
            }
        } else {
            let all: Vec<String> = parsed
                .lines
                .iter()
                .flat_map(|l| l.text.split_whitespace())
                .map(clean_lyric_word)
                .filter(|w| !w.is_empty())
                .map(str::to_string)
                .collect();
            if !all.is_empty() {
                let offset = ((position_ms / 2_500) as usize) % all.len();
                let count = all.len().min(16);
                for idx in 0..count {
                    words.push(all[(offset + idx) % all.len()].clone());
                }
            }
        }
    }

    if words.is_empty()
        && let Some(title) = fallback_title
    {
        for tok in title.split_whitespace() {
            let clean = clean_lyric_word(tok);
            if !clean.is_empty() {
                words.push(clean.to_string());
                if words.len() >= 16 {
                    break;
                }
            }
        }
    }

    if words.is_empty() {
        return vec![
            "♪".to_string(),
            "♫".to_string(),
            "✦".to_string(),
            "◦".to_string(),
        ];
    }

    words
}

/// Mode 3: **Cosmic Nebula** — Chill lava-lamp translucent plasma blobs drifting lazily across
/// the open window, connected by delicate shimmering constellation threads.
fn draw_nebula(frame: &mut Frame, bounds: Rectangle, viz: &VizFrameState, pal: &VizPalette) {
    let w = bounds.width;
    let h = bounds.height;
    let scale = w.min(h) * 0.5;
    let t = viz.time * 0.65;

    // 7 drifting translucent nebula clouds
    let mut blob_centers = Vec::with_capacity(7);
    for i in 0..7 {
        let fi = i as f32;
        let band = viz.bands[(i * 4) % NUM_VIZ_BANDS];
        let x = w * (0.5 + 0.34 * (t * (0.42 + fi * 0.09) + fi * 1.4).sin());
        let y = h * (0.48 + 0.30 * (t * (0.35 + fi * 0.07) + fi * 2.1).cos());
        let pos = Point::new(x, y);
        blob_centers.push((pos, band, fi));

        let base_r = scale * (0.28 + (fi % 3.0) * 0.08 + band * 0.20 + viz.bass * 0.12);
        let hue = (fi * 0.17 + t * 0.04) % 1.0;

        // Soft multi-ring radial cloud falloff
        for step in (0..4).rev() {
            let sf = (step as f32 + 1.0) / 4.0;
            let r = base_r * (0.45 + sf * 0.65);
            let alpha = (0.04 + band * 0.065) * (1.2 - sf * 0.78);
            frame.fill(&Path::circle(pos, r), pal.sample(hue, alpha));
        }
    }

    // Delicate constellation threads linking nearby clouds & particles
    let max_dist = scale * 0.95;
    for i in 0..blob_centers.len() {
        for j in (i + 1)..blob_centers.len() {
            let (a, ba, _) = blob_centers[i];
            let (b, bb, _) = blob_centers[j];
            let dist = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
            if dist < max_dist {
                let proximity = 1.0 - dist / max_dist;
                let alpha = proximity * (0.10 + (ba + bb) * 0.18 + viz.treble * 0.15);
                frame.stroke(
                    &Path::line(a, b),
                    Stroke::default()
                        .with_color(pal.sample((i + j) as f32 * 0.13 + t * 0.05, alpha))
                        .with_width(1.2),
                );
            }
        }
    }

    // Subtle twinkling stars reacting to treble
    let center = Point::new(w * 0.5, h * 0.48);
    for (i, p) in viz.particles.iter().take(28).enumerate() {
        let band = viz.bands[i % NUM_VIZ_BANDS];
        let rx = w * 0.45 * p.radius;
        let ry = h * 0.44 * p.radius;
        let pos = Point::new(center.x + p.angle.cos() * rx, center.y + p.angle.sin() * ry);
        let twinkle = 0.5 + 0.5 * (p.phase * 1.8).sin();
        let size = (1.6 + p.size * 0.55) * (0.7 + band * 0.9);
        let alpha = (0.12 + twinkle * 0.25 + viz.treble * 0.32).min(0.65);
        frame.fill(
            &Path::circle(pos, size),
            pal.sample(p.hue_shift + t * 0.04, alpha),
        );
    }
}

/// Draws `rings` concentric translucent radial falloff circles around `center`.
fn draw_soft_glow(
    frame: &mut Frame,
    center: Point,
    base_r: f32,
    rings: usize,
    hue: f32,
    base_alpha: f32,
    pal: &VizPalette,
) {
    let steps = rings.max(1);
    for step in (0..steps).rev() {
        let frac = (step as f32 + 1.0) / steps as f32;
        let r = base_r * (0.45 + frac * 0.65);
        let alpha = base_alpha * (1.2 - frac * 0.78);
        frame.fill(&Path::circle(center, r), pal.sample(hue + frac * 0.06, alpha));
    }
}

/// Builds a smooth open quadratic spline passing cleanly from `pts[0]` to the last point.
fn smooth_open_path(pts: &[Point]) -> Path {
    Path::new(|b| {
        if pts.len() < 2 {
            return;
        }
        b.move_to(pts[0]);
        if pts.len() == 2 {
            b.line_to(pts[1]);
            return;
        }
        for i in 1..(pts.len() - 1) {
            let mid = midpoint(pts[i], pts[i + 1]);
            b.quadratic_curve_to(pts[i], mid);
        }
        if let Some(&last) = pts.last() {
            b.line_to(last);
        }
    })
}

/// Builds a closed silk-curtain veil bounded at the top by `smooth_open_path(pts)` down to `bottom_y`.
fn smooth_ribbon_fill_path(pts: &[Point], bottom_y: f32) -> Path {
    Path::new(|b| {
        if pts.len() < 2 {
            return;
        }
        b.move_to(pts[0]);
        for i in 1..(pts.len() - 1) {
            let mid = midpoint(pts[i], pts[i + 1]);
            b.quadratic_curve_to(pts[i], mid);
        }
        if let Some(&last) = pts.last() {
            b.line_to(last);
            b.line_to(Point::new(last.x, bottom_y));
        }
        b.line_to(Point::new(pts[0].x, bottom_y));
        b.close();
    })
}

/// Builds a smooth closed Catmull-Rom-like quadratic spline through `pts`.
fn smooth_closed_path(pts: &[Point]) -> Path {
    Path::new(|b| {
        if pts.len() < 3 {
            return;
        }
        let n = pts.len();
        let first_mid = midpoint(pts[n - 1], pts[0]);
        b.move_to(first_mid);
        for i in 0..n {
            let next = pts[(i + 1) % n];
            let mid = midpoint(pts[i], next);
            b.quadratic_curve_to(pts[i], mid);
        }
        b.close();
    })
}

#[inline]
fn midpoint(a: Point, b: Point) -> Point {
    Point::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5)
}
