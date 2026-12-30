//! A hard crop of a circle against a field of solid colour. All the
//! action stays in the frame that owns it, including on rapid reversals.
use super::*;
use tiny_skia::PathBuilder;

const BLACK: Ink = 0x080708;
const WHITE: Ink = 0xfff8ee;
const GREY: Ink = 0x29272b;

fn block(p: &mut Canvas, r: Rect, c: Ink) {
    p.round(r, 0., c)
}

// Tight, condensed capitals. Fit to the real contours so a big word can
// change inside the lockup while its baseline and left edge stay put.
fn caps(p: &mut Canvas, r: Rect, text: &str, ink: Ink) {
    use ab_glyph::{point, Font, FontRef, OutlinedGlyph, PxScale, PxScaleFactor};
    let font =
        FontRef::try_from_slice(include_bytes!("../../../assets/Outfit-SemiBold.ttf")).unwrap();
    let mut x = 0.;
    let mut lo = f32::MAX;
    let mut hi = f32::MIN;
    let outlines: Vec<_> = text
        .chars()
        .filter_map(|ch| {
            let id = font.glyph_id(ch);
            let pen = x;
            x += font.h_advance_unscaled(id) - font.units_per_em().unwrap() * 0.023;
            let outline = font.outline(id)?;
            lo = lo.min(pen + outline.bounds.min.x);
            hi = hi.max(pen + outline.bounds.max.x);
            Some((pen, id, outline))
        })
        .collect();
    let cap = font.outline(font.glyph_id('H')).unwrap().bounds.min.y;
    let factors = PxScaleFactor {
        horizontal: p.scale * r.w / (hi - lo),
        vertical: p.scale * r.h / cap,
    };
    let scale = PxScale {
        x: factors.horizontal * font.height_unscaled(),
        y: factors.vertical * font.height_unscaled(),
    };
    let w = p.pixels.width() as usize;
    let h = p.pixels.height() as usize;
    let dst = p.pixels.data_mut();
    let [_, red, green, blue] = ink.to_be_bytes();
    for (pen, id, outline) in outlines {
        let origin = point(
            r.x * p.scale + (pen - lo) * factors.horizontal,
            r.bottom() * p.scale,
        );
        let shape = OutlinedGlyph::new(id.with_scale_and_position(scale, origin), outline, factors);
        let pos = shape.px_bounds().min;
        shape.draw(|i, j, f| {
            let x = (pos.x as i32 + i as i32) as usize;
            let y = (pos.y as i32 + j as i32) as usize;
            if x < w && y < h {
                let k = (y * w + x) * 4;
                for (d, v) in dst[k..k + 3].iter_mut().zip([red, green, blue]) {
                    *d = (*d as f32 + (v as f32 - *d as f32) * f.min(1.)).round() as u8;
                }
            }
        });
    }
}

// Shutter edges sweep towards and away from the equator of the disc.
fn disc(p: &mut Canvas, x: f32, y: f32, r: f32, open: f32, ink: Ink) {
    if open <= 0. {
        return;
    }
    if open >= 1. {
        p.dot(x, y, r, ink);
        return;
    }
    let mut b = PathBuilder::new();
    let angle = open.asin();
    for side in [0., PI] {
        for i in 0..=48 {
            let a = side + angle * (i as f32 / 24. - 1.);
            let u = x + a.cos() * r;
            let v = y + a.sin() * r;
            if side == 0. && i == 0 {
                b.move_to(u, v)
            } else {
                b.line_to(u, v)
            }
        }
    }
    b.close();
    path(p, b, ink);
}

fn glint(p: &mut Canvas, x: f32, y: f32, r: f32, angle: f32, ink: Ink) {
    let mut b = PathBuilder::new();
    let (sn, cs) = angle.sin_cos();
    let at = |a: f32, b: f32| (x + r * (a * cs - b * sn), y + r * (a * sn + b * cs));
    let (a, c) = at(1., 0.);
    b.move_to(a, c);
    for (i, j) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
        let (a, c) = at(i * 0.25, j * 0.25);
        let (d, e) = at(-j * 0.25, i * 0.25);
        let (u, v) = at(-j, i);
        b.cubic_to(a, c, d, e, u, v);
    }
    b.close();
    path(p, b, ink);
}
pub(super) fn draw(p: &mut Canvas, s: &State) {
    let red = s.accent;
    let accent_text = if forma_engine::contrast(red, BLACK) > 4.5 {
        BLACK
    } else {
        WHITE
    };
    let pulse = |i: usize| if s.reduced { 0. } else { s.pulse[i] };
    let pressure = |i: usize| if s.reduced { 0. } else { s.press[i] };
    for (i, (name, glyph)) in [
        ("SOFT", Glyph::Fluid),
        ("SNAP", Glyph::Bolt),
        ("BOUNCE", Glyph::Bounce),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 28. + 344. * (i as f32 + 0.5) / 3.;
        let on = s.chosen == i;
        let open = if on { 1. - pulse(0).powi(8) } else { 0. };
        if on {
            disc(p, x, 92., 52. - pressure(0) * 4., open, red);
        }
        let ink = if on && open > 0.56 {
            accent_text
        } else {
            WHITE
        };
        p.moonrise_glyph(glyph, x, 78., 30., ink);
        p.center(name, rect(x - 56., 100., 112., 21.), 16., Label, ink);
    }

    caps(p, rect(28., 202., 111., 17.), "INTENSITY", WHITE);
    let readout = format!("{:.0}%", 100. * s.amount);
    let width = 23. * readout.len() as f32;
    caps(p, rect(372. - width, 184., width, 35.), &readout, WHITE);
    let seam = 42. + 316. * s.amount;
    let spread = 3. * pressure(1);
    let bar = rect(28., 239. - spread, 344., 36. + 2. * spread);
    block(p, bar, GREY);
    block(p, rect(28., bar.y, seam - 28., bar.h), red);
    let flash = pulse(1).powi(4);
    let thumb = 16. + 4. * pressure(1) + 6. * flash;
    block(
        p,
        rect(seam - thumb / 2., bar.y - 6., thumb, bar.h + 12.),
        WHITE,
    );

    caps(p, rect(28., 344., 85., 17.), "MIRROR", WHITE);
    let switch = s.on.clamp(0., 1.);
    // The white shutter covers the outgoing word at the exact moment
    // the opposite one becomes legible. The thumb never leaves the frame.
    let base = mix(GREY, red, switch);
    let bounds = rect(274., 328., 98., 48.);
    block(p, bounds, base);
    let on = switch >= 0.5;
    let reveal = (2. * switch - 1.).abs();
    if on {
        caps(
            p,
            rect(287., 344., 29., 16.),
            "ON",
            mix(base, accent_text, reveal),
        );
    } else {
        caps(
            p,
            rect(322., 344., 36., 16.),
            "OFF",
            mix(base, WHITE, reveal),
        );
    }
    let width = 36. + 8. * pressure(2) + 21. * (1. - reveal);
    let x = bounds.x + 5. + (bounds.w - 10. - width) * switch;
    block(p, rect(x, 333., width, 38.), WHITE);

    let down = pressure(3);
    let key = rect(28., 440., 344., 100.).inset(down * 3.);
    let saved = s.saved >= 0.5 || pulse(3) > 0.91;
    let progress = 1. - pulse(3).powi(4);
    let from = WHITE;
    let to = if saved { red } else { WHITE };
    block(p, key, from);
    let covered = key.w * progress;
    block(p, rect(key.right() - covered, key.y, covered, key.h), to);
    let ink = if saved && progress > 0.44 {
        accent_text
    } else {
        BLACK
    };
    if saved {
        caps(p, rect(48., 469., 126., 42.), "SAVED", ink);
    } else {
        caps(p, rect(48., 469., 219., 42.), "SAVE PRESET", ink);
    }
    let cx = 326.;
    let r = 31. - down * 5.;
    if saved {
        p.dot(cx, 490., r, ink);
        p.moonrise_check(cx, 490., 35., progress, red);
    } else {
        p.dot(cx, 490., r, red);
        glint(
            p,
            cx,
            490.,
            r * 0.91,
            down * PI * 0.25 + progress * PI * 0.5,
            accent_text,
        );
    }
}
