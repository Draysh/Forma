//! A clear moving lens and a frosted reading surface share the same light.
//! Paint over the track/background, before the value marks or foreground text.
use crate::{mix, Canvas, Ink, Layer, Optics, Rect, Theme};

/// Blend the complete moving lens, including refraction and reflected light,
/// over an already painted control. Persistent glass uses `moonrise_surface`.
pub fn contact(p: &mut Canvas, r: Rect, radius: f32, t: Theme, energy: f32, frost: f32) {
    if !t.glass || energy <= 0. {
        return;
    }
    let f = energy.clamp(0., 1.);
    let opacity = f * f * (3. - 2. * f);
    if opacity < 0.5 / 256. {
        return;
    }
    let pad = if frost > 0.5 {
        crate::glass::POPUP_PAD
    } else {
        crate::glass::ARTWORK_PAD
    };
    p.reveal(crate::glass::paint_bounds(r, pad), opacity, |p| {
        surface(p, r, radius, t, f, frost)
    });
}

impl Canvas<'_> {
    /// Fade a complete popup including its shadow, optics and labels. Keep
    /// hit registration inside the closure so even the first frame accepts input.
    pub fn reveal_popup(&mut self, r: Rect, opacity: f32, paint: impl FnOnce(&mut Self)) {
        self.reveal(
            crate::glass::paint_bounds(r, crate::glass::POPUP_PAD),
            opacity,
            paint,
        );
    }

    fn reveal(&mut self, bounds: Rect, opacity: f32, paint: impl FnOnce(&mut Self)) {
        let amount = (opacity.clamp(0., 1.) * 256.).round() as u16;
        // Always run paint so controls can register input on the first frame.
        if amount == 256 {
            return paint(self);
        }
        let width = self.pixels.width() as usize;
        let height = self.pixels.height() as usize;
        let x = (bounds.x * self.scale).floor() as usize;
        let y = (bounds.y * self.scale).floor() as usize;
        let right = ((bounds.right() * self.scale).ceil() as usize).min(width);
        let bottom = ((bounds.bottom() * self.scale).ceil() as usize).min(height);
        if x >= right || y >= bottom {
            return paint(self);
        }
        // Take the scratch buffer out before invoking paint so nested reveals
        // are safe. Keep at most one small tile between interactions.
        thread_local! {
            static TILE: std::cell::Cell<Vec<u8>> = const { std::cell::Cell::new(Vec::new()) };
        }
        let mut tile = TILE.with(|t| t.take());
        let row = 4 * (right - x);
        tile.reserve(row * (bottom - y));
        let range = |i| 4 * (width * i + x)..4 * (width * i + right);
        for i in y..bottom {
            tile.extend_from_slice(&self.pixels.data()[range(i)]);
        }
        paint(self);
        // Interpolate premultiplied RGBA. Source-over would accumulate alpha
        // when embedding Forma over a transparent host.
        for (i, old) in (y..bottom).zip(tile.chunks_exact(row)) {
            for (dst, &src) in self.pixels.data_mut()[range(i)].iter_mut().zip(old) {
                *dst =
                    ((u16::from(*dst) * amount + u16::from(src) * (256 - amount) + 128) >> 8) as u8;
            }
        }
        if tile.capacity() <= 1024 * 1024 {
            tile.clear();
            TILE.with(|t| t.set(tile));
        }
    }
}

/// Draw a Moonrise surface on the live canvas, before painting its label.
/// Use frost 0 for a moving thumb, 0.16 for a dock or 0.95 for reading
/// surfaces. Energy follows the control spring, never a wall clock.
pub fn surface(p: &mut Canvas, r: Rect, radius: f32, t: Theme, energy: f32, frost: f32) {
    if !(r.w > 0. && r.h > 0.) {
        return;
    }
    if !t.glass || !t.liquid || p.fonts.isolated_surfaces() || t.design.optics == Optics::Frosted {
        let (base, layer) = if frost > 0.5 {
            (t.well, Layer::Popup)
        } else if frost > 0.1 {
            (t.well, Layer::Button)
        } else {
            (t.ink, Layer::Solid)
        };
        p.surface(r, radius, base, t, layer);
        if !t.glass && frost > 0.1 {
            p.ring(r, radius, 1., t.edge);
        }
        return;
    }
    lens(p, r, radius, t.accent, energy, !t.dark(), frost);
}

fn lens(p: &mut Canvas, r: Rect, radius: f32, accent: Ink, energy: f32, light: bool, frost: f32) {
    if r.w <= 0. || r.h <= 0. {
        return;
    }
    let energy = energy.clamp(0., 1.);
    let frost = frost.clamp(0., 1.);
    let rad = radius.clamp(0., r.w.min(r.h) * 0.5);
    let mut t = Theme::new(light, accent);
    t.glass = true;
    t.liquid = true;

    if frost > 0.5 {
        // The popup pass diffuses the controls below the menu before lensing.
        t.design.optics = Optics::Frosted;
        p.surface(r, rad, t.well, t, Layer::Popup);
    } else {
        // Sample the opaque canvas at full resolution. The transparent thumb
        // needs a light transmission color so the fine track remains legible
        // under the contrast protection built into Forma's artwork pass.
        t.design.optics = Optics::Clear;
        let lift = energy * (1. - 6. * frost).max(0.);
        let transmission = mix(
            t.paper,
            t.ink,
            if light { 0.54 * lift } else { 0.79 * lift },
        );
        p.artwork_surface(r, rad, transmission, t);
    }
    if rad < 1. {
        return;
    }

    // Two softbox reflections travel along opposing shoulders as the lens
    // compresses. Their bright cores hug the lip, with a far softer bloom on
    // either side. Use the same pose for contact and release, never idle time.
    let s = p.scale;
    let width = p.pixels.width() as usize;
    let height = p.pixels.height() as usize;
    let pixels = p.pixels.data_mut();
    let tint = accent.to_be_bytes();
    // Keep the resting toolbar translucent over near-black. The shared
    // artwork pass lifts very dark backgrounds for legibility by default.
    let smoke = if !light && frost <= 0.5 {
        0.64 * (6. * frost).min(1.) * (1. - energy * 0.65)
    } else {
        0.
    };
    let reach = (rad * 0.94).clamp(5., 23.);
    let spot_x = r.w * 0.5 - rad + rad * (0.32 - 0.53 * energy);
    let spot_y = r.h * 0.5 - rad * 0.055;
    let x0 = ((r.x - 6.) * s).floor() as usize;
    let x1 = (((r.right() + 6.) * s).ceil() as usize).min(width);
    let y0 = ((r.y - 6.) * s).floor() as usize;
    let y1 = (((r.bottom() + 6.) * s).ceil() as usize).min(height);
    for y in y0..y1 {
        let dy = (y as f32 + 0.5) / s - r.cy();
        let qy = dy.abs() + rad - r.h * 0.5;
        let bottom = (0.5 + dy / r.h).clamp(0., 1.);
        for x in x0..x1 {
            let dx = (x as f32 + 0.5) / s - r.cx();
            let qx = dx.abs() + rad - r.w * 0.5;
            let dist = if qx > 0. && qy > 0. {
                (qx * qx + qy * qy).sqrt()
            } else {
                qx.max(qy)
            };
            let depth = rad - dist;
            if depth <= -6. || (depth > 8. && smoke == 0.) {
                continue;
            }
            let light_at = |x: f32, y: f32| {
                let d2 = (x * x + y * y) / reach.powi(2);
                ((1. + d2).recip().powi(2), (1. + 2.4 * d2).recip().powi(2))
            };
            let (top_lobe, top_core) = light_at(dx + spot_x, dy + spot_y);
            let (low_lobe, low_core) = light_at(dx - spot_x, dy - spot_y);
            let core = top_core + 0.85 * low_core;
            let broad = top_lobe + 0.85 * low_lobe;
            let edge = (1. - ((depth - 0.44) / 1.1).abs()).max(0.);
            let haze = (1. - depth.abs() / 6.).max(0.).powi(3);
            let shine = ((1.38 + 0.29 * energy) * core * edge + 0.23 * broad * haze).min(1.);
            let spill = (1. - ((depth - 1.) / 7.).abs()).max(0.).powi(3)
                * (0.08 + 0.21 * energy)
                * (1. - frost)
                * (0.22 * bottom + 0.78 * low_lobe + 0.25 * top_lobe);
            let offset = 4 * (y * width + x);
            let density = smoke * (0.5 + depth * s).clamp(0., 1.);
            let alpha = pixels[offset + 3];
            if alpha == 0 {
                continue;
            }
            for (pixel, channel) in pixels[offset..offset + 3].iter_mut().zip(&tint[1..]) {
                let c = *pixel as f32;
                let base = c * (1. - density * (1. - c / 255.).powi(3));
                let lit = base + (*channel as f32 - base) * spill;
                *pixel = ((lit + (255. - lit) * shine + 0.5) as u8).min(alpha);
            }
        }
    }
}

/// An eight-pointed printer's ornament. At display sizes the four lancets
/// are pierced and flanked by finials. At control sizes the same silhouette
/// stays solid. Energy (0–1) opens the secondary rays on a selection.
pub fn star(p: &mut Canvas, x: f32, y: f32, radius: f32, ink: Ink, energy: f32) {
    use tiny_skia::{FillRule, Paint, PathBuilder, Transform};
    if !radius.is_finite() || radius <= 0. {
        return;
    }
    let e = energy.clamp(0., 1.);
    // Let counters open continuously even when a selection grows across this size.
    let detail = ((radius - 13.) / 4.).clamp(0., 1.);
    let mut path = PathBuilder::new();
    let shoulder = 0.13 - 0.036 * detail;
    let d = if radius < 6. { 0.21 } else { 0.41 + 0.12 * e };
    // Draw the same quarter four times, keeping opposite points aligned at
    // fractional display scales. The alternating spikes share one contour.
    path.move_to(0., -1.);
    for i in 0..4 {
        let q = |a: f32, b: f32| match i {
            0 => (a, b),
            1 => (-b, a),
            2 => (-a, -b),
            _ => (b, -a),
        };
        let (a, b) = q(0.06, -0.41);
        let (c, f) = q(shoulder, -0.29);
        let (g, h) = q(0.16, -0.23);
        path.cubic_to(a, b, c, f, g, h);
        let (a, b) = q(d, -d);
        path.line_to(a, b);
        let (a, b) = q(0.23, -0.16);
        path.line_to(a, b);
        let (a, b) = q(0.29, -shoulder);
        let (c, f) = q(0.41, -0.06);
        let (g, h) = q(1., 0.);
        path.cubic_to(a, b, c, f, g, h);
    }
    path.close();
    if detail > 0.01 {
        for sign in [-1., 1.] {
            for axis in [false, true] {
                let mut line = |along: f32, across: f32, start: bool| {
                    let (u, v) = if axis {
                        (across, sign * along)
                    } else {
                        (sign * along, across)
                    };
                    if start {
                        path.move_to(u, v)
                    } else {
                        path.line_to(u, v)
                    }
                };
                line(0.075, 0., true);
                line(0.21, 0.048 * detail, false);
                line(0.52, 0., false);
                line(0.21, -0.048 * detail, false);
                path.close();
            }
        }
        for a in [-1., 1.] {
            for b in [-1., 1.] {
                let k = d + 0.105;
                path.push_circle(a * k, b * k, 0.037 * detail);
            }
        }
    }
    let mut paint = Paint::default();
    paint.set_color(crate::rgb(ink));
    let s = p.scale;
    let tr = Transform::from_row(radius * s * 0.94, 0., 0., radius * s, x * s, y * s);
    if let Some(shape) = path.finish() {
        p.pixels
            .fill_path(&shape, &paint, FillRule::EvenOdd, tr, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rect, Fonts, Surface};

    #[test]
    fn lens_enters_from_the_exact_matte_face_without_a_flash() {
        let fonts = Fonts::default();
        let mut pixels = Surface::new(156, 80).unwrap();
        let mut p = Canvas {
            pixels: &mut pixels,
            scale: 1.5,
            fonts: &fonts,
        };
        let face = rect(8., 10., 84., 32.);
        for light in [false, true] {
            let t = Theme {
                glass: true,
                liquid: true,
                ..Theme::new(light, 0xff003a)
            };
            let mut draw = |f| {
                p.pixels.fill(crate::rgb(t.paper));
                p.round(face, 16., t.well);
                contact(&mut p, face, 16., t, f, 0.16);
                p.pixels.data().to_vec()
            };
            let rest = draw(0.);
            let delta = |frame: Vec<u8>| {
                frame
                    .iter()
                    .zip(&rest)
                    .map(|(x, y)| x.abs_diff(*y))
                    .max()
                    .unwrap()
            };
            assert!(delta(draw(0.05)) <= 2);
            assert!(delta(draw(1.)) > 20);
            assert_eq!(draw(0.), rest);
        }
    }

    #[test]
    fn nested_reveals_blend_alpha_and_clip_at_canvas_edges() {
        let fonts = Fonts::default();
        let mut pixels = Surface::new(2, 1).unwrap();
        let mut p = Canvas {
            pixels: &mut pixels,
            scale: 1.,
            fonts: &fonts,
        };
        let bounds = rect(-4., -3., 12., 10.);
        p.reveal(bounds, 0.5, |p| {
            p.reveal(bounds, 0.5, |p| p.pixels.fill(crate::rgb(0xff0000)));
        });
        assert_eq!(p.pixels.data(), &[64, 0, 0, 64, 64, 0, 0, 64]);
    }
}
