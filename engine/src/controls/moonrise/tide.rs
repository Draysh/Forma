//! A moving meniscus confined to the switch. Paint the flat capsule first
//! so the normal rasterizer owns its outline, even on a transparent host.
use super::*;

pub(super) fn paint(p: &mut Canvas, well: Rect, rail: Ink, accent: Ink, u: f32, wake: f32) {
    let level = u - 0.76 * wake;
    let base = mix(rail, accent, level);
    let radius = well.h * 0.5;
    p.round(well, radius, base);
    let energy = (wake.abs() * 1.7).min(1.);
    if energy < 0.003 {
        return;
    }

    let scale = p.scale;
    let width = p.pixels.width() as usize;
    let right = ((well.right() * scale).ceil() as usize).min(width);
    let bottom = ((well.bottom() * scale).ceil() as usize).min(p.pixels.height() as usize);
    let pixels = p.pixels.data_mut();
    let top = (well.y * scale).floor() as usize;
    let thumb = radius + 24. * u;
    // The crest starts against the pearl, then sweeps along its trailing
    // shoulder as the pool fills. Mirror the sweep when the pool drains.
    let direction = wake.signum();
    let crest = thumb - direction * radius * (0.55 + 0.51 * energy);
    for x in (well.x * scale).floor() as usize..right {
        let local = (x as f32 + 0.5) / scale - well.x;
        let edge = ((local - well.w * 0.5).abs() - 12.).max(0.);
        let phase = (direction * (local - crest) / radius * 1.58).clamp(-2.62, 3.66);
        // A second harmonic steepens the advancing face and curls its tip.
        let (sin, cos) = phase.sin_cos();
        let wave = cos * (0.65 - 0.66 * sin);
        let lip = radius * (1. - 2. * level - energy * wave);
        let slope = energy * 1.58 * (0.65 * sin + 0.66 * (cos * cos - sin * sin));
        let normal = (1. + slope * slope).sqrt().recip();
        let shine = 0.12 + 0.88 * (1. - (phase + 0.95).abs() * 0.61).max(0.);
        for y in top..bottom {
            let dy = (y as f32 + 0.5) / scale - well.cy();
            let inset = radius - (edge * edge + dy * dy).sqrt();
            if inset <= 0. {
                continue;
            }
            let depth = (dy - lip) * normal;
            let fill = (depth * scale + 0.5).clamp(0., 1.);
            let mut color = mix(rail, accent, fill);
            // A hairline reflection, dark fold and soft light in the foot
            // of the wave all move with the same surface.
            let fold = (1. - (depth - 2.2).abs() * 0.32).max(0.);
            let core = (1. - (depth - 0.64).abs() / (0.42 + 1.22 * shine)).max(0.);
            let foot = (1. - (inset - 1.2).abs() * 0.35).max(0.) * (dy / radius).max(0.);
            color = mix(color, 0x08030c, 0.42 * fold * fill);
            color = mix(color, 0xfffaf3, 0.94 * core * shine + 0.22 * foot * fill);
            let weight = (energy * 2.5).min(1.) * (inset * scale).min(1.);
            let rgb = mix(base, color, weight).to_be_bytes();
            let i = (y * width + x) * 4;
            if pixels[i + 3] == 255 {
                pixels[i..i + 3].copy_from_slice(&rgb[1..]);
            }
        }
    }
}

#[test]
fn tide_follows_drag_and_settles_after_cancel_or_reduced_motion() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let mut image = crate::Surface::new(120, 44).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &crate::Fonts::default(),
        scale: 1.,
    };
    let mut draw = |ui: &mut Controls, on, dt| {
        ui.begin(dt);
        p.pixels.fill(crate::rgb(ui.theme.paper));
        ui.toggle(&mut p, 5, rect(0., 0., 120., 44.), "Audio", on);
        ui.finish(&mut p);
        p.pixels.data().to_vec()
    };

    let rest = draw(&mut ui, false, 1.);
    assert_eq!(draw(&mut ui, true, 0.), rest);
    let halfway = draw(&mut ui, true, 0.06);
    assert_ne!(halfway, rest);
    assert_eq!(draw(&mut ui, false, 0.), halfway);
    assert_eq!(draw(&mut ui, false, 1.), rest);

    ui.pointer(1, 85., 22.);
    ui.pointer(0, 109., 22.);
    draw(&mut ui, false, 0.04);
    assert_eq!(ui.motion[&(5, 1)].value, 1.);
    assert!(ui.motion[&(5, 3)].value < 0.5);
    ui.pointer(0, 85., 22.);
    draw(&mut ui, false, 0.02);
    assert_eq!(ui.motion[&(5, 1)].value, 0.);
    assert!(ui.motion[&(5, 3)].value > 0.);
    assert_eq!(ui.pointer(2, 109., 120.), None);
    assert_eq!(draw(&mut ui, false, 1.), rest);
    assert!(!ui.moving);

    let settled = draw(&mut ui, true, 1.);
    draw(&mut ui, false, 0.05);
    ui.reduced = true;
    assert_eq!(draw(&mut ui, true, 0.), settled);
    assert!(!ui.moving);
}
