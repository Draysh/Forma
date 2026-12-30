//! A study in concentrated colour. The edge of the lacquer bends the reflection
//! of the same two studio lights on each face.
use super::*;

const IVORY: Ink = 0xfff6f1;
const MUTED: Ink = 0xc3b9bc;
const BLACK: Ink = 0x0d090b;

fn bell(d: f32) -> f32 {
    let v = 1. / (1. + d * d);
    v * v
}

// Sample the reflected light in surface coordinates. Keep the rim curved
// around the ends, with the brightest reflection away from the type.
fn lacquer(p: &mut Canvas, r: Rect, tint: Ink, energy: f32, pressure: f32) {
    if r.w < 1. || r.h < 1. {
        return;
    }
    let scale = p.scale;
    let stride = p.pixels.width() as usize;
    let end_x = ((r.right() * scale + 1.) as usize).min(stride);
    let end_y = ((r.bottom() * scale + 1.) as usize).min(p.pixels.height() as usize);
    let pixels = p.pixels.data_mut();
    let radius = r.h.min(r.w) * 0.5;
    let pulse = (energy * PI).sin().max(0.);
    let band = 1.23 - 1.46 * energy * energy;
    let base = mix(BLACK, tint, 0.14);
    for xi in (r.x * scale - 1.) as usize..end_x {
        let x = (xi as f32 + 0.5) / scale - r.x;
        let u = x / r.w;
        let shoulder = (radius - x).max(x + radius - r.w).max(0.);
        let nx = shoulder / radius;
        let cap = (1. - nx * nx).max(0.).sqrt();
        let key = bell((u - 0.22) / 0.28);
        let rim = bell((u - 0.82) / 0.22);
        for yi in (r.y * scale - 1.) as usize..end_y {
            let y = (yi as f32 + 0.5) / scale - r.cy();
            let d = radius - (shoulder * shoulder + y * y).sqrt();
            let a = (0.5 + d * scale).clamp(0., 1.);
            if a == 0. {
                continue;
            }
            let v = y / (r.h * 0.5);
            let strip = v + 0.81 * cap + 0.17 * (u - 0.24);
            let flare = bell((u - band + 0.12 * v + 0.12 * nx * nx) / 0.13) * pulse;
            let caustic = bell((v - 0.74 * cap + 0.07 * (u - 0.5)) / 0.42);
            let strength =
                0.38 + 0.54 * caustic + 0.18 * key - 0.18 * rim + 0.22 * nx + 0.11 * flare
                    - 0.23 * pressure;
            let mut ink = mix(base, tint, strength);
            let shine = 0.61 * bell(strip / 0.046) * key
                + 0.21 * bell(strip / 0.26) * (0.28 + key)
                + bell((d - 0.76) / 0.98)
                    * (0.15 + 0.52 * key * (-v).max(0.) + 0.45 * rim * v.max(0.))
                + flare * (0.08 + 0.67 * v * v);
            ink = mix(ink, IVORY, shine * (1. - 0.45 * pressure));
            let i = (yi * stride + xi) * 4;
            for (dst, src) in pixels[i..i + 3].iter_mut().zip(&ink.to_be_bytes()[1..]) {
                *dst = (*dst as f32 + a * (*src as f32 - *dst as f32)).round() as u8;
            }
        }
    }
}

fn caption(p: &mut Canvas, label: &str, y: f32) {
    p.text(label, 28., y, 21., Label, IVORY);
}

pub(super) fn draw(p: &mut Canvas, s: &State) {
    let red = s.accent;
    caption(p, "Motion", 50.);
    let tray = rect(28., 80., 344., 64.);
    p.round(tray, 32., 0x1b1719);
    let pitch = tray.w / 3.;
    let dx = (s.chosen as f32 - s.mode).clamp(-1., 1.);
    let moving = dx.abs();
    let squash = s.press[0] * 2.;
    let face = rect(
        28. + pitch * s.chosen as f32 + 4. + moving * 4.,
        84.,
        pitch - 8. - moving * 8.,
        56.,
    )
    .inset(squash);
    lacquer(p, face, red, s.pulse[0], s.press[0]);
    for (i, (label, g)) in [
        ("Soft", Glyph::Fluid),
        ("Snap", Glyph::Bolt),
        ("Bounce", Glyph::Bounce),
    ]
    .iter()
    .enumerate()
    {
        let pos = tray.x + pitch * (i as f32 + 0.5);
        let weight = u8::from(i == s.chosen) as f32;
        let ink = mix(MUTED, IVORY, weight);
        let size = 16.;
        let left = pos - (p.width(label, size, Label) + 23.) * 0.5;
        p.moonrise_glyph(*g, left + 8., tray.cy(), 16., ink);
        p.text(label, left + 23., tray.cy(), size, Label, ink);
    }

    caption(p, "Intensity", 201.);
    let value = format!("{:.0}%", s.amount * 100.);
    p.text(
        &value,
        372. - p.width(&value, 24., Label),
        201.,
        24.,
        Label,
        IVORY,
    );
    let x = 42. + 316. * s.amount;
    let press = s.press[1];
    let h = 14. + 4. * press;
    p.round(rect(35., 257. - h * 0.5, 330., h), h * 0.5, 0x30292d);
    lacquer(
        p,
        rect(35., 257. - h * 0.5, x - 35. + h * 0.5, h),
        red,
        s.pulse[1],
        0.,
    );
    let radius = 14. + 2.5 * press;
    p.dot(x, 257., radius + 3., BLACK);
    p.dot(x, 257., radius, IVORY);

    caption(p, "Mirror", 352.);
    let on = s.on;
    let squeeze = s.press[2];
    let rail = rect(300., 331., 72., 42.).inset(squeeze);
    p.round(rail, 21., 0x30292d);
    if on > 0.001 {
        lacquer(
            p,
            rect(rail.x, rail.y, rail.h + (rail.w - rail.h) * on, rail.h),
            mix(0x30292d, red, on),
            s.pulse[2],
            squeeze,
        );
    }
    let width = 32. + 18. * on * (1. - on);
    p.round(
        rect(321. + 30. * on - width / 2., 336., width, 32.).inset(squeeze),
        16.,
        IVORY,
    );

    let size = 21.;
    let f = s.saved;
    let button = rect(28., 450., 344., 76.).inset(s.press[3] * 3.);
    lacquer(p, button, red, s.pulse[3], s.press[3]);
    let label = if f > 0.48 { "Saved" } else { "Save preset" };
    let start = 200. - (p.width(label, size, Label) + 32.) / 2.;
    let ink = IVORY;
    p.moonrise_glyph(
        if f > 0.48 { Glyph::Done } else { Glyph::Save },
        start + 11.,
        button.cy(),
        22.,
        ink,
    );
    p.text(label, start + 32., button.cy(), size, Label, ink);
}
