//! A single ivory column holds the selection. Only light travels between bins.
use super::*;
use crate::{tokens, Spring};

pub(super) fn paint(
    ui: &mut Controls,
    p: &mut Canvas,
    id: Id,
    track: Rect,
    samples: &[f32],
    bin: usize,
) {
    let t = ui.theme;
    let pitch = track.w / (samples.len() - 1) as f32;
    let width = (pitch * 0.69).min(16.);
    let base = track.bottom() - 13.;
    let extent = (base - track.y - 6.).max(0.);
    let neutral = mix(t.rail, t.secondary, if t.dark() { 0.57 } else { 0.74 });
    let accent = tokens::readable(t.accent, t.paper, tokens::CONTROL_CONTRAST);

    // Sample one trailing spring for the entire chart. Clamp its influence to
    // nearby bins so an end-to-end keyboard jump never scans unrelated values.
    let (press, trail, age) = if ui.playful() {
        let pressure = ui.animate(id, 1, ui.dragging(id) as u8 as f32, Spring::new(920., 58.));
        let follow = ui.animate(id, 22, bin as f32, Spring::new(830., 55.));
        (
            pressure.clamp(0., 1.),
            (follow - bin as f32).clamp(-2.5, 2.5),
            ui.fader_age(id, bin as f32),
        )
    } else {
        (0., 0., 1.)
    };

    let center = |i: usize| track.x + pitch * i as f32;
    let height = |sample: f32| {
        if sample.is_finite() {
            extent * sample.clamp(0., 1.)
        } else {
            0.
        }
    };
    p.round_bars(
        (width * 0.16).min(2.5),
        samples.iter().enumerate().map(|(i, &sample)| {
            let h = height(sample);
            let (w, ink) = if i == bin {
                (width * (1.14 + 0.11 * press), t.ink)
            } else {
                let d = i as f32 - bin as f32;
                let wake = (1. - (d - trail).abs() / 2.2).max(0.).powi(2)
                    * (0.23 * press + 0.49 * trail.abs().min(1.));
                // After lift, a short crimson reflection fans out either side.
                let a = ((age - 0.042 * (d.abs() - 1.)) / 0.14).clamp(0., 1.);
                let crest = 6.75 * a * (1. - a).powi(2) * (1. - d.abs() / 4.5).max(0.);
                (width, mix(neutral, accent, wake.max(crest)))
            };
            (rect(center(i) - w * 0.5, base - h, w, h), ink)
        }),
    );
    // A truly empty column cannot carry the highlight. Keep its sample
    // height intact and show the position in the margin instead.
    if height(samples[bin]) < 4. {
        p.dot(center(bin), base + 6., 3., t.ink);
    }
}
