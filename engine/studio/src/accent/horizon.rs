//! A continuous, accent-derived backdrop. The ridges cross the bottom dock
//! so the lens has real edges to displace, even for neutral selections.
use super::*;

pub(super) fn paint(p: &mut Canvas, r: Rect, ink: Ink, shift: f32) {
    let scale = p.scale;
    let left = (r.x * scale).round() as usize;
    let top = (r.y * scale).round() as usize;
    let width = ((r.right() * scale).round() as usize).saturating_sub(left);
    let height = ((r.bottom() * scale).round() as usize).saturating_sub(top);
    let stride = p.pixels.width() as usize;
    if width == 0
        || height == 0
        || left + width > stride
        || top + height > p.pixels.height() as usize
    {
        return;
    }
    let w = width as f32;
    let h = height as f32;
    let radius = (23. * scale).min(0.18 * w.min(h));
    let sun = w.min(h) * 0.182;
    let sun_y = (0.36 - shift * 0.036) * h;
    // Keep detail in both black and white palettes. Limit saturation for
    // near-neutrals so a one-code-value tint can't turn a white sky blue.
    let mut tint = ColorPicker::new(ink);
    let [_, saturation, lightness] = tint.hsl();
    let [_, r, g, b] = ink.to_be_bytes();
    let chroma = r.max(g).max(b) - r.min(g).min(b);
    tint.apply(
        SLIDERS,
        Action::Set(SLIDERS + 1, saturation.min(chroma as f32 * 3.)),
    );
    tint.apply(SLIDERS, Action::Set(SLIDERS + 2, lightness.clamp(40., 72.)));
    let seed = tint.rgb();
    let deep = mix(0x040407, seed, 0.09);
    let glow = mix(seed, 0xffffff, 0.80);
    let dark = mix(0x09090c, seed, 0.25);

    // Keep trig out of the scanlines. The four horizons move by different
    // amounts on a press. Their resting positions depend only on the viewport.
    let color = |ink: Ink| {
        let [_, r, g, b] = ink.to_be_bytes();
        [r as f32, g as f32, b as f32]
    };
    let [deep, seed, glow, dark] = [deep, seed, glow, dark].map(color);
    let blend = |a: [f32; 3], b: [f32; 3], k: f32| {
        let k = k.clamp(0., 1.);
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
    };
    let columns: Vec<_> = (0..width)
        .map(|i| {
            let u = (i as f32 + 0.5) / w;
            let x = u - shift * 0.023;
            let y = [
                0.47 - 0.10 * (6.2 * x + 1.0).cos(),
                0.56 - 0.12 * (7.5 * x - 1.6).cos(),
                0.70 - 0.16 * (5.8 * x + 1.3).cos(),
                0.92 - 0.14 * (7.3 * u - 1.6 + shift * 0.32).cos(),
            ]
            .map(|v| v * h);
            let sun_x = (u - 0.68) * w;
            let edge = (radius - u.min(1. - u) * w).max(0.);
            let layers = [
                blend(seed, glow, u * 0.53),
                blend(seed, dark, u * 0.85),
                blend(dark, seed, u * 0.99),
                blend(deep, seed, (u - 0.22).abs() * 0.74),
            ];
            (y, layers, sun_x * sun_x, edge * edge)
        })
        .collect();
    for (j, row) in p
        .pixels
        .data_mut()
        .chunks_exact_mut(stride * 4)
        .skip(top)
        .take(height)
        .enumerate()
    {
        let y = j as f32 + 0.5;
        let v = y / h;
        let edge = (radius - y.min(h - y)).max(0.);
        let dy2 = (y - sun_y).powi(2);
        let disc = blend(glow, seed, (y - sun_y + sun) / (sun * 2.7));
        let pixels = &mut row.as_chunks_mut::<4>().0[left..left + width];
        for (i, (dst, &(bounds, layers, dx2, corner))) in
            pixels.iter_mut().zip(&columns).enumerate()
        {
            let alpha = if edge > 0. && corner > 0. {
                (radius + 0.5 - (edge * edge + corner).sqrt()).clamp(0., 1.)
            } else {
                1.
            };
            if alpha == 0. {
                continue;
            }
            let n = ((i * 1877 + j * 913 + i * j * 7) % 101) as f32 * 0.01;
            // Start at the nearest opaque layer. Only edge pixels need
            // to combine two ridges or sample the sky under the sun.
            let mut first = 4;
            while first != 0 && y < bounds[first - 1] + 0.5 {
                first -= 1;
            }
            let mut pixel = if first != 0 {
                layers[first - 1]
            } else {
                let ray = (dx2 + dy2).sqrt();
                let sky = 1. / (1. + (ray / sun).powi(2) * 0.28);
                let rim = (0.5 + 0.45 * scale - (ray - sun * 1.14).abs()).clamp(0., 1.) * 0.50;
                blend(
                    blend(deep, seed, sky * (0.55 + v)),
                    disc,
                    (sun - ray + 0.5).max(rim),
                )
            };
            for i in first..4 {
                if y > bounds[i] - 0.5 {
                    pixel = blend(pixel, layers[i], y - bounds[i] + 0.5);
                }
            }
            let [r, g, b] = pixel.map(|v| (v + n) as u8);
            let px = [r, g, b, 255];
            if alpha == 1. {
                *dst = px;
            } else {
                // Source-over, including the alpha channel in transparent embeds.
                for (v, c) in dst.iter_mut().zip(px) {
                    *v = (*v as f32 * (1. - alpha) + c as f32 * alpha).round() as u8;
                }
            }
        }
    }
}
