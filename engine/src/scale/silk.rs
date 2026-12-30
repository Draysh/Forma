//! A fitted satin edge. Only the light below it has inertia.
use super::*;
use crate::{rgb, tokens, Spring};
use tiny_skia::{
    FillRule, GradientStop, LineCap, LinearGradient, Paint, PathBuilder, Point, SpreadMode, Stroke,
    Transform,
};

pub(super) fn paint(
    ui: &mut Controls,
    p: &mut Canvas,
    id: Id,
    track: Rect,
    samples: &[f32],
    bin: usize,
) {
    let t = ui.theme;
    let end = samples.len() - 1;
    let pitch = track.w / end as f32;
    let bottom = track.bottom() - 12.;
    let height = (track.h - 24.).max(0.);
    let x = |i: usize| track.x + pitch * i as f32;
    let y = |i: usize| {
        let v = samples[i];
        bottom - height * if v.is_finite() { v.clamp(0., 1.) } else { 0. }
    };

    // Harmonic-mean tangents preserve extrema. No spline overshoot at a peak,
    // a flat run or a zero-valued bin. All control points are in data space.
    let tangent = |i: usize| {
        if i == 0 {
            return y(1) - y(0);
        }
        if i == end {
            return y(end) - y(end - 1);
        }
        let a = y(i) - y(i - 1);
        let b = y(i + 1) - y(i);
        if a * b > 0. {
            2. * a * b / (a + b)
        } else {
            0.
        }
    };
    let mut edge = PathBuilder::new();
    edge.move_to(x(0), y(0));
    for i in 1..=end {
        edge.cubic_to(
            x(i - 1) + pitch / 3.,
            y(i - 1) + tangent(i - 1) / 3.,
            x(i) - pitch / 3.,
            y(i) - tangent(i) / 3.,
            x(i),
            y(i),
        );
    }
    let mut area = edge.clone();
    let Some(edge) = edge.finish() else { return };
    let (cx, cy) = (x(bin), y(bin));
    let (pull, lag, pulse) = if ui.playful() {
        let held = ui.dragging(id);
        let pull = ui
            .animate(id, 1, u8::from(held) as f32, Spring::new(740., 46.))
            .clamp(0., 1.);
        let follow = ui.animate(id, 19, bin as f32, Spring::new(400., 34.));
        let pulse = (1. - ui.change_age(id, bin as f32) / 0.26).max(0.).powi(3);
        (
            pull,
            ((follow - bin as f32) * pitch).clamp(-height, height),
            pulse,
        )
    } else {
        (0., 0., 0.)
    };

    // Rotate the cut of light into each reversal. The selection itself is
    // pinned to the current sample even on a large keyboard jump.
    let accent = tokens::readable(t.accent, t.paper, tokens::CONTROL_CONTRAST);
    let shadow = mix(t.paper, accent, 0.16);
    let shine = mix(accent, t.ink, 0.07 + 0.22 * pulse);
    let span = track.w * (0.28 + pull * 0.07);
    // Keep the highlight inside the fill at either edge.
    let u = bin as f32 / end as f32;
    let tilt = (0.26 - 0.82 * lag / height.max(1.))
        .min(-0.44 + 6. * u)
        .max(0.33 - 6. * (1. - u));
    let stops = [
        (0., shadow),
        (0.29, mix(t.paper, accent, 0.44)),
        (0.44, mix(t.paper, accent, 0.88)),
        (0.50, shine),
        (0.58, mix(t.paper, accent, 0.42)),
        (0.78, mix(t.paper, accent, 0.26)),
        (1., shadow),
    ];
    let transform = Transform::from_scale(p.scale, p.scale);
    if let Some(shader) = LinearGradient::new(
        Point::from_xy(cx - span, cy - tilt * span),
        Point::from_xy(cx + span, cy + tilt * span),
        stops
            .into_iter()
            .map(|(pos, c)| GradientStop::new(pos, rgb(c)))
            .collect(),
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        area.line_to(x(end), bottom);
        area.line_to(x(0), bottom);
        area.close();
        if let Some(area) = area.finish() {
            let fill = Paint {
                shader,
                ..Paint::default()
            };
            p.pixels
                .fill_path(&area, &fill, FillRule::Winding, transform, None);
        }
    }
    let mut thread = Paint::default();
    thread.set_color(rgb(accent));
    p.pixels.stroke_path(
        &edge,
        &thread,
        &Stroke {
            width: 1.75,
            line_cap: LineCap::Round,
            ..Stroke::default()
        },
        transform,
        None,
    );
    // Reveal the available detents when the hand approaches the curve.
    let reveal = ui.hover_amount(id).max(pull).clamp(0., 1.);
    if pitch > 9. && reveal > 0.01 {
        let ink = mix(accent, t.ink, 0.72 * reveal);
        for i in 0..=end {
            if i != bin {
                p.dot(x(i), y(i), 0.85 + 1.15 * reveal, ink);
            }
        }
    }
    let pearl = 6.5 + 2. * pull + pulse;
    p.dot(cx, cy, pearl + 2.25, t.paper);
    p.dot(cx, cy, pearl, t.ink);
}
