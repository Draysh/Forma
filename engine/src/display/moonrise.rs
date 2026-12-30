//! Continuous silhouettes for small optical displays. All positions are
//! measured in logical units so the same path holds up at fractional DPI.
use super::*;
use tiny_skia::{
    FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Point, SpreadMode, Transform,
};

mod silk;

impl Canvas<'_> {
    fn silhouette(&mut self, shape: PathBuilder, ink: Ink) {
        let Some(path) = shape.finish() else { return };
        let mut paint = Paint::default();
        paint.set_color(crate::rgb(ink));
        self.pixels.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::from_scale(self.scale, self.scale),
            None,
        );
    }

    // Flat ends leave the angular extent exact, even on very small dials.
    // The supplied box describes the outside edge of the band.
    fn moonrise_band(&mut self, r: Rect, start: f32, turns: f32, width: f32, ink: Ink) {
        let steps = (96. * turns).ceil().max(1.) as usize;
        let mut path = PathBuilder::new();
        for i in 0..=steps {
            let (s, c) = (TAU * (start + turns * i as f32 / steps as f32)).sin_cos();
            let x = r.cx() + c * 0.5 * (r.w - width);
            let y = r.cy() + s * 0.5 * (r.h - width);
            if i == 0 {
                path.move_to(x, y);
            } else {
                path.line_to(x, y);
            }
        }
        if turns == 1. {
            path.close();
        }
        let Some(path) = path.finish() else { return };
        let mut paint = Paint::default();
        paint.set_color(crate::rgb(ink));
        self.pixels.stroke_path(
            &path,
            &paint,
            &tiny_skia::Stroke {
                width,
                line_cap: tiny_skia::LineCap::Butt,
                line_join: tiny_skia::LineJoin::Round,
                ..Default::default()
            },
            Transform::from_scale(self.scale, self.scale),
            None,
        );
    }

    /// Two opposing arcs close in, accelerate and open out in one turn.
    /// Pass elapsed seconds, or keep the phase fixed for reduced motion.
    pub fn moonrise_spinner(&mut self, r: Rect, phase: f32, t: Theme) {
        let size = r.w.min(r.h);
        if size < 1. || !phase.is_finite() {
            return;
        }
        let cycle = TAU * phase.rem_euclid(1.);
        let gather = 0.5 - 0.5 * cycle.cos();
        let angle = (cycle - 0.73 * cycle.sin()) / TAU;
        let radius = size * (0.46 - 0.045 * gather);
        let disk = rect(r.cx() - radius, r.cy() - radius, 2. * radius, 2. * radius);
        let span = 0.32 + 0.13 * gather;
        let start = angle - 0.15 - span * 0.5;
        let width = size * (0.112 + 0.036 * gather);
        // Status buttons may supply a monochrome foreground over a solid face.
        let (accent, light) = if t.accent == t.paper {
            (t.accent, t.accent)
        } else {
            (
                crate::tokens::readable(t.accent, t.paper, crate::tokens::CONTROL_CONTRAST),
                t.ink,
            )
        };
        self.moonrise_band(disk, start, span, width, accent);
        self.moonrise_band(disk, start + 0.5, span, width, light);
    }

    /// A single oblique reflection passes across all rows together.
    /// Hold at zero for reduced motion.
    pub fn moonrise_skeleton(&mut self, r: Rect, rows: usize, phase: f32, t: Theme) {
        if rows == 0 || !phase.is_finite() || r.h <= 0. || r.w <= 0. {
            return;
        }
        let pitch = r.h / rows as f32;
        let h = pitch * 0.42;
        let base = mix(t.well, t.secondary, 0.16);
        let crest = mix(base, t.ink, 0.19);
        let half = (0.27 * r.w).min(90.);
        let u = phase.rem_euclid(1.);
        let tilt = (0.22 * r.h).min(half);
        let x = r.x - half - tilt + (r.w + 2. * (half + tilt)) * u * (1.45 - 0.45 * u);
        let slope = tilt / r.h;
        let shader = LinearGradient::new(
            Point::from_xy(x - half, r.cy() + half * slope),
            Point::from_xy(x + half, r.cy() - half * slope),
            vec![
                GradientStop::new(0., crate::rgb(base)),
                GradientStop::new(0.44, crate::rgb(mix(base, t.accent, 0.10))),
                GradientStop::new(0.68, crate::rgb(crest)),
                GradientStop::new(1., crate::rgb(base)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        );
        let mut paint = Paint::default();
        if let Some(shader) = shader {
            paint.shader = shader;
        } else {
            paint.set_color(crate::rgb(base));
        }
        for i in 0..rows {
            let width = r.w * if i + 1 == rows { 0.58 } else { 1. };
            let row = rect(r.x, r.y + i as f32 * pitch, width, h);
            self.pixels.fill_path(
                &crate::paint::path(row, h * 0.45),
                &paint,
                FillRule::Winding,
                Transform::from_scale(self.scale, self.scale),
                None,
            );
        }
    }

    /// Three fixed points pass one pulse of ink from left to right.
    pub fn moonrise_pulse(&mut self, r: Rect, phase: f32, t: Theme) {
        if r.w <= 0. || r.h <= 0. || !phase.is_finite() {
            return;
        }
        let pitch = (r.w / 3.).min(16.);
        for i in 0..3 {
            let u = ((phase.rem_euclid(1.) - i as f32 * 0.16) / 0.68).clamp(0., 1.);
            let pressure = (u / 0.2) * ((1. - u) / 0.8).powi(4);
            let x = r.cx() + pitch * (i as f32 - 1.);
            self.dot(
                x,
                r.cy(),
                (pitch * 0.18).min(r.h / 2.),
                mix(t.rail, t.ink, 0.18 + 0.82 * pressure),
            );
        }
    }

    /// The occupied arc has even weight and a short highlight inside the
    /// reported endpoint. The highlight disappears at completion.
    pub fn moonrise_progress_ring(&mut self, r: Rect, value: f32, width: f32, t: Theme) {
        if !width.is_finite() || width <= 0. || r.w.min(r.h) <= 0. {
            return;
        }
        let width = width.min(r.w.min(r.h) * 0.45);
        let rail = width * 0.35;
        self.moonrise_band(r.inset((width - rail) * 0.5), -0.25, 1., rail, t.rail);
        if !value.is_finite() || value <= 0. {
            return;
        }
        let turns = value.min(1.);
        let accent = crate::tokens::readable(t.accent, t.paper, crate::tokens::CONTROL_CONTRAST);
        self.moonrise_band(r, -0.25, turns, width, accent);
        if turns < 1. {
            let tip = (width / (TAU * (r.w.min(r.h) - width) * 0.5)).min(turns * 0.32);
            self.moonrise_band(r, turns - 0.25 - tip, tip, width, mix(accent, t.ink, 0.88));
        }
    }

    /// A monochrome astronomical miniature for the carousel and tint
    /// comparison. The disk is one antialiased path before tinting.
    pub fn moonrise_scene(&mut self, r: Rect, t: Theme, variant: usize, pulse: f32) {
        if r.w < 8. || r.h < 8. {
            return;
        }
        let view = variant % 5;
        let h = r.h.min(r.w / 2.5);
        let x = |u: f32| r.x + u * r.w;
        let y = |u: f32| r.cy() + (u - 0.5) * h;
        let color = |k: f32| mix(t.paper, t.accent, k);
        let settle = (1. - pulse.clamp(0., 1.)).powi(3);
        let mx = x([0.665, 0.575, 0.32, 0.71, 0.44][view]);
        let my = y(0.36 + 0.18 * settle);
        let radius = h * [0.236, 0.268, 0.215, 0.19, 0.29][view];
        // An offset celestial arc surrounds the disk like an engraved halo.
        self.arc(
            rect(mx - radius, my - radius, radius * 2., radius * 2.).inset(-0.049 * h),
            -0.61,
            0.64,
            h * 0.012,
            color(0.62),
        );
        self.dot(mx, my, radius, t.accent);
        for (u, v, size) in [
            (0.117, 0.28, 0.087),
            (0.216, 0.138, 0.037),
            (0.431, 0.34, 0.055),
            (0.826, 0.205, 0.073),
            (0.925, 0.39, 0.033),
        ] {
            if (x(u) - mx).abs() > radius + h * 0.14 {
                self.dot(
                    x(u),
                    y(v),
                    (h * size * 0.21).clamp(0.65, 1.65),
                    mix(t.accent, t.ink, 0.43),
                );
            }
        }

        // Two distant ridges and a darker foreground headland. Draw each
        // silhouette in one pass so neighboring edges cannot admit seams.
        for layer in 0..3 {
            let mut ridge = PathBuilder::new();
            ridge.move_to(x(0.), y(0.8));
            for i in 0..=96 {
                let u = i as f32 / 96.;
                let seed = layer as f32 * 4.3 + view as f32 * 2.7;
                let rise = (u * 12. + seed).sin() * 0.1
                    + (u * 27. + seed).cos() * 0.047
                    + (u * 81. - seed).sin() * 0.024
                    + (u * 165. + seed).cos() * 0.014;
                let edge = (4. * u * (1. - u)).sqrt();
                let depth = [0.255, 0.177, 0.081][layer];
                let relief = (depth + rise * (1. - layer as f32 * 0.27)).max(0.);
                ridge.line_to(x(u), y(0.8 - edge * relief));
            }
            ridge.close();
            self.silhouette(ridge, color([0.51, 0.29, 0.12][layer]));
        }
        // Break the reflection into thin glints below the horizon.
        for (i, (dx, width)) in [(0., 0.93), (-0.11, 0.49), (0.08, 0.68), (-0.05, 0.34)]
            .into_iter()
            .enumerate()
        {
            let yy = y(0.828 + i as f32 * 0.043);
            let mid = mx + dx * radius;
            self.line(
                &[(mid - radius * width, yy), (mid + radius * width, yy)],
                h * 0.017,
                color(0.8 - i as f32 * 0.15),
            );
        }
    }
}

#[test]
fn continuous_disk_at_fractional_zoom_and_tint_boundary() {
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(700, 156).unwrap();
    let r = rect(2.25, 4., 340., 68.);
    for scale in [1., 1.25, 1.5, 2.] {
        for t in [Theme::new(false, 0xff1744), Theme::new(true, 0x5638ec)] {
            let mut canvas = Canvas {
                pixels: &mut image,
                scale,
                fonts: &fonts,
            };
            canvas.pixels.fill(crate::rgb(t.paper));
            canvas.moonrise_scene(r, t, 1, 1.);
            let center = r.x + r.w * 0.575;
            canvas.tint_right(r, center, t);
            let cut = (center * scale).round() as u32;
            let y = ((r.y + 0.29 * r.h) * scale) as u32;
            // A single, gapless color change across the middle of the moon.
            for x in cut - 12..=cut + 12 {
                let v = canvas.pixels.pixel(x, y).unwrap();
                let expected = if x < cut { t.accent } else { t.ink };
                assert_eq!([0, v.red(), v.green(), v.blue()], expected.to_be_bytes());
            }
        }
    }
}

#[test]
fn bubble_size_is_independent_of_the_next_observation() {
    let fonts = crate::Fonts::default();
    let t = Theme::default();
    let render_first = |next| {
        let mut image = crate::Surface::new(80, 40).unwrap();
        image.fill(crate::rgb(t.paper));
        let mut p = Canvas {
            pixels: &mut image,
            scale: 1.,
            fonts: &fonts,
        };
        p.moonrise_plot(rect(0., 0., 80., 40.), Plot::Bubbles, &[0.5, next], t);
        image
            .data()
            .chunks_exact(80 * 4)
            .flat_map(|row| row[..40 * 4].iter().copied())
            .collect::<Vec<_>>()
    };
    assert_eq!(render_first(0.), render_first(1.));
}

#[test]
fn loader_strokes_loop_cleanly_and_stay_inside_their_rows() {
    let fonts = crate::Fonts::default();
    let t = Theme::new(true, 0x5640c0);
    let render = |phase| {
        let mut pixels = crate::Surface::new(420, 100).unwrap();
        let mut canvas = Canvas {
            pixels: &mut pixels,
            scale: 2.,
            fonts: &fonts,
        };
        canvas.moonrise_spinner(rect(5., 5., 40., 40.), phase, t);
        canvas.moonrise_skeleton(rect(50., 5., 150., 20.), 3, phase, t);
        canvas.moonrise_pulse(rect(50., 27., 150., 18.), phase, t);
        for (index, px) in pixels.pixels().iter().enumerate() {
            if px.alpha() > 0 {
                let x = index % 420;
                let y = index / 420;
                assert!((10..90).contains(&y));
                assert!((10..90).contains(&x) || (100..400).contains(&x));
            }
        }
        pixels
    };
    let rest = render(0.);
    assert!(rest.data() == render(1.).data());
    for i in 1..16 {
        let phase = i as f32 / 16.;
        assert!(rest.data() != render(phase).data());
        assert!(render(phase).data() == render(phase + 3.).data());
    }
}

#[test]
fn measured_quarter_turn_never_paints_ahead_of_its_endpoint() {
    let fonts = crate::Fonts::default();
    let t = Theme::new(false, 0xff1744);
    for scale in [1., 1.25, 2.] {
        let render = |value| {
            let mut pixels = crate::Surface::new(128, 128).unwrap();
            let mut p = Canvas {
                pixels: &mut pixels,
                scale,
                fonts: &fonts,
            };
            p.moonrise_progress_ring(rect(8., 8., 48., 48.), value, 6., t);
            pixels
        };
        let empty = render(0.);
        let quarter = render(0.25);
        assert!(empty.data() == render(f32::NAN).data());
        assert!(quarter.data() != empty.data());
        assert!(render(1.).data() == render(2.).data());
        let center = (32. * scale) as usize;
        for (i, pixel) in quarter.pixels().iter().enumerate() {
            let (x, y) = (i % 128, i / 128);
            if x + 1 < center || y > center {
                assert_eq!(*pixel, empty.pixels()[i]);
            }
        }
    }
}
