//! Each stone stays at the exact sample position. Tension travels through
//! the fine strand between stones, never through the values themselves.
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
    let size = (pitch / 17.).min(track.h / 38.).min(1.);
    let pad = 13. * size;
    let stone = |i: usize| {
        let v = samples[i];
        let fraction = if v.is_finite() { v.clamp(0., 1.) } else { 0. };
        (
            track.x + pitch * i as f32,
            track.bottom() - pad - fraction * (track.h - pad * 2.),
        )
    };
    let accent = tokens::readable(t.accent, t.paper, tokens::CONTROL_CONTRAST);
    let held = ui.dragging(id);
    let (tension, sweep, light) = if ui.playful() {
        let pressure = ui.animate(id, 1, u8::from(held) as f32, Spring::new(700., 44.));
        let follow = ui.animate(id, 19, bin as f32, Spring::new(540., 39.));
        let age = ui.fader_age(id, bin as f32);
        (pressure.clamp(0., 1.), follow, (1. - age / 0.32).max(0.))
    } else {
        (0., bin as f32, 0.)
    };
    // Tighten the strand under the finger. A narrow reflection catches
    // each pearl as the finger passes, including abrupt reversals.
    let gleam = |position: f32| {
        let d = (position - sweep).abs();
        tension * (1. - d / 2.4).max(0.).powi(2)
    };
    let strand = mix(t.paper, t.secondary, 0.44);
    if pitch >= 6. {
        for i in 1..samples.len() {
            let (ax, ay) = stone(i - 1);
            let (bx, by) = stone(i);
            let catch = gleam(i as f32 - 0.5);
            let sag = pitch.min(26.) * 0.16 * (1. - catch);
            let mut curve = [(0., 0.); 7];
            for (j, point) in curve.iter_mut().enumerate() {
                let u = j as f32 / 6.;
                *point = (
                    ax + (bx - ax) * u,
                    ay + (by - ay) * u + 4. * sag * u * (1. - u),
                );
            }
            p.line(&curve, 1.15, mix(strand, accent, catch));
        }
    }
    for i in 0..samples.len() {
        if i == bin {
            continue;
        }
        let (x, y) = stone(i);
        let catch = gleam(i as f32);
        let radius = (3.4 + 1.7 * catch) * size;
        p.dot(x, y, radius + 1.5 * size, t.paper);
        p.dot(x, y, radius, mix(t.secondary, t.ink, 0.1 + 0.9 * catch));
    }
    // A single, sharply cut red setting closes around the ivory centre.
    let (x, y) = stone(bin);
    let flare = 4. * light * (1. - light) * light;
    let outer = (9. + 1.8 * tension + 3. * flare) * size;
    p.dot(x, y, outer + 1.8 * size, t.paper);
    p.dot(x, y, outer, accent);
    p.dot(x, y, outer - 2. * size, t.paper);
    p.dot(x, y, (4.9 + 1.1 * tension + flare) * size, t.ink);
}
