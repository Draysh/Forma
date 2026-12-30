//! The fold is part of the track. Only its shoulders trail a drag, so the
//! seam stays under the pointer at reversals and at both endpoints.
use super::*;
use crate::{rgb, Continuous};
use tiny_skia::{
    FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Point, SpreadMode, Transform,
};

#[derive(Clone, Copy)]
pub(crate) enum Ribbon {
    Plain,
    Stops(usize),
    Ratio,
    Gradient,
    Ruler,
    Fader,
}

impl Controls {
    /// A continuous, full-width Ribbon slider. The value is not rounded during
    /// a drag. Use the range's key step for keyboard and assistive actions.
    pub fn ribbon_slider(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        name: &str,
        range: Continuous,
    ) {
        if self.register_continuous(id, r, name, range) {
            let f = (range.value - range.min) / (range.max - range.min);
            self.ribbon_track(p, id, r, f, Ribbon::Plain);
        }
    }

    pub(crate) fn ribbon_track(
        &mut self,
        p: &mut Canvas,
        id: Id,
        track: Rect,
        f: f32,
        style: Ribbon,
    ) {
        let t = self.theme;
        let f = f.clamp(0., 1.);
        let scale = (track.h / 34.).clamp(0.42, 1.);
        let space = if self.continuous.contains_key(&id) {
            1.
        } else {
            6.
        };
        let half = 13. * scale;
        let y = track.cy();
        self.moonrise_focus(
            id,
            rect(track.x - space, y - half, track.w + 2. * space, half * 2.),
            half,
        );
        let held = self.dragging(id);
        let press = self
            .animate(id, 1, held as u8 as f32, Spring::new(560., 35.))
            .clamp(0., 1.);
        let hover = self.hover_amount(id).clamp(0., 1.);
        let follow = self.animate(id, 19, f, Spring::new(620., 40.));
        let drag = if self.playful() {
            let lag = ((f - follow) * track.w / 30.).clamp(-1., 1.);
            let speed = (self.motion[&(id, 19)].velocity * 0.52).clamp(-1., 1.);
            speed * 0.6 + lag * 0.4
        } else {
            0.
        };
        let pull = if self.reduced {
            0.
        } else {
            press + (1. - press) * hover * 0.13
        };
        let x = track.x + f * track.w;
        let lift = (4. + 4.5 * pull + drag.abs() * 2.) * scale;
        let thickness = (6. + 1.8 * pull) * scale;
        let top = y - lift - thickness;
        let bottom = y - lift + thickness;
        let radius = match style {
            Ribbon::Ratio => 3.2,
            Ribbon::Gradient => 3.,
            Ribbon::Fader => 1.5,
            _ => 2.,
        } * scale;
        let unused = mix(t.rail, t.secondary, 0.38 + hover * 0.07);
        let accent = crate::tokens::readable(t.accent, t.paper, crate::tokens::CONTROL_CONTRAST);

        // Keep the ruler's units and the discrete stops readable. The ticks
        // yield to the fold without crossing its leading edge.
        let marks = match style {
            Ribbon::Stops(n) => n - 1,
            Ribbon::Ruler => {
                if track.w < 280. {
                    25
                } else {
                    50
                }
            }
            Ribbon::Fader if self.couture() => 0,
            Ribbon::Fader => ((track.w / 40.).round().max(1.) as usize) * 10,
            _ => 0,
        };
        if marks > 0 {
            let count = marks.min((track.w / 3.).max(1.) as usize);
            for i in 0..=count {
                let u = track.x + track.w * i as f32 / count as f32;
                let tick = match style {
                    Ribbon::Stops(_) => 6.,
                    Ribbon::Fader if i * 2 == count => 9.,
                    _ if i % 5 == 0 => 7.,
                    _ => 3.8,
                } * scale;
                let h = tick * ((u - x).abs() / (12. * scale)).min(1.);
                let width = if matches!(style, Ribbon::Stops(_)) {
                    2.3
                } else {
                    1.6
                };
                p.round(
                    rect(u - width * 0.5, y - h, width, h * 2.),
                    width * 0.5,
                    if u <= x { accent } else { t.secondary },
                );
            }
        }
        let gradient = if matches!(style, Ribbon::Gradient) {
            LinearGradient::new(
                Point::from_xy(track.x, y),
                Point::from_xy(track.right(), y),
                vec![
                    GradientStop::new(0., rgb(mix(t.well, t.secondary, 0.32))),
                    GradientStop::new(1., rgb(t.accent)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            )
        } else {
            None
        };

        if self.couture() {
            if let Some(shader) = gradient {
                let paint = Paint {
                    shader,
                    ..Default::default()
                };
                if let Some(bar) = tiny_skia::Rect::from_xywh(track.x, y - 2., track.w, 4.) {
                    p.pixels
                        .fill_rect(bar, &paint, Transform::from_scale(p.scale, p.scale), None);
                }
            } else {
                p.round(
                    rect(track.x, y - 1.5, track.w, 3.),
                    1.5,
                    if matches!(style, Ribbon::Ratio) {
                        accent
                    } else {
                        unused
                    },
                );
                p.round(rect(track.x, y - 1.5, x - track.x, 3.), 1.5, t.ink);
            }
            let r = (9. + 3. * pull) * scale.sqrt();
            p.dot(x, y, r + 3. * scale, t.paper);
            p.dot(x, y, r, t.ink);
            if pull > 0.01 {
                p.dot(x, y, r * 0.49 * pull, t.paper);
            }
            return;
        }
        for (side, end, ink) in [(-1., track.x, accent), (1., track.right(), unused)] {
            let distance = (end - x).abs();
            if distance <= 0.5 * scale {
                continue;
            }
            let radius = radius.min(distance * 0.3);
            let run = distance - radius;
            let reach = ((30. + 8. * pull - side * drag * 17.) * scale).min(run);
            let u = |k: f32| x + side * reach * k;
            let tip = x + side * run;
            let mut path = PathBuilder::new();
            path.move_to(x, top);
            path.cubic_to(u(0.38), top, u(0.48), y - radius, u(1.), y - radius);
            path.line_to(tip, y - radius);
            path.cubic_to(
                tip + side * radius * 1.333,
                y - radius,
                tip + side * radius * 1.333,
                y + radius,
                tip,
                y + radius,
            );
            path.line_to(u(1.), y + radius);
            path.cubic_to(u(0.48), y + radius, u(0.38), bottom, x, bottom);
            path.close();
            if let Some(path) = path.finish() {
                let mut paint = Paint::default();
                if let Some(shader) = &gradient {
                    paint.shader = shader.clone();
                } else {
                    paint.set_color(rgb(ink));
                }
                p.pixels.fill_path(
                    &path,
                    &paint,
                    FillRule::Winding,
                    Transform::from_scale(p.scale, p.scale),
                    None,
                );
            }
        }
        let width = (3.4 + 0.8 * pull) * scale.sqrt();
        let marker = rect(
            x - width / 2.,
            top - scale,
            width,
            bottom - top + 2. * scale,
        );
        // Pale or neutral custom accents can be extremely close to the seam.
        let under = if gradient.is_some() {
            mix(mix(t.well, t.secondary, 0.32), t.accent, f)
        } else {
            accent
        };
        if crate::contrast(t.ink, under) < crate::tokens::CONTROL_CONTRAST {
            p.round(marker.inset(-scale), width / 2. + scale, t.paper);
        }
        p.round(marker, width / 2., t.ink);
    }
}
