//! Moonrise Display is an OFL adaptation of Bodoni Moda Italic from Google Fonts.
//! The static instance uses optical size 12, weight 535 and an extra 0.14 shear.
use crate::{mix, Canvas, FontStyle, Ink, Rect};
use ab_glyph::{point, Font, FontRef, OutlinedGlyph, PxScale, PxScaleFactor};

fn draw(p: &mut Canvas, r: Rect, text: &str, ink: Ink, start: Ink, progress: f32) {
    let text = text.trim();
    if text.is_empty() || r.w <= 0. || r.h <= 0. {
        return;
    }
    let font = FontRef::try_from_slice(include_bytes!("../assets/MoonriseDisplay-Italic.ttf"))
        .expect("bundled Moonrise Display");
    if text.chars().any(|c| font.glyph_id(c).0 == 0) {
        // Keep the host's fallback shaping for scripts outside the display face.
        let width = p.width(text, r.h, FontStyle::Body);
        p.text(
            text,
            r.x,
            r.cy(),
            r.h * (r.w / width).min(1.),
            FontStyle::Body,
            ink,
        );
        return;
    }
    let tracking = -0.029 * font.units_per_em().unwrap();
    let mut pen = 0.;
    let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut bottom, mut top) = (f32::INFINITY, f32::NEG_INFINITY);
    let glyphs: Vec<_> = text
        .chars()
        .filter_map(|ch| {
            let id = font.glyph_id(ch);
            let x = pen;
            pen += font.h_advance_unscaled(id) + tracking;
            let outline = font.outline(id)?;
            let b = outline.bounds;
            left = left.min(x + b.min.x);
            right = right.max(x + b.max.x);
            bottom = bottom.min(b.max.y);
            top = top.max(b.min.y);
            Some((x, id, outline))
        })
        .collect();
    if glyphs.is_empty() {
        return;
    }
    let fit = r.w * p.scale / (right - left);
    let vertical = (r.h * p.scale / (top - bottom)).min(fit / 0.87);
    let horizontal = fit.min(vertical);
    let factors = PxScaleFactor {
        horizontal,
        vertical,
    };
    let scale = PxScale {
        x: horizontal * font.height_unscaled(),
        y: vertical * font.height_unscaled(),
    };
    let baseline = r.cy() * p.scale + (top + bottom) * vertical * 0.5;
    let (w, h) = (p.pixels.width() as i32, p.pixels.height() as i32);
    let pixels = p.pixels.data_mut();
    for (x, id, outline) in glyphs {
        // A single left-to-right attack along the italic angle. Keep layout,
        // shaping, and the final baseline independent of presentation time.
        let delay = ((x - left) / (right - left)).clamp(0., 1.) * 0.44;
        let u = ((progress - delay) / 0.56).clamp(0., 1.);
        let travel = (1. - u).powi(3) * r.h * p.scale * 0.14;
        let color = mix(start, ink, u * (2. - u));
        let [_, red, green, blue] = color.to_be_bytes();
        let pos = point(
            r.x * p.scale + (x - left) * horizontal - travel * 0.32,
            baseline + travel,
        );
        let shape = OutlinedGlyph::new(id.with_scale_and_position(scale, pos), outline, factors);
        let origin = shape.px_bounds().min;
        shape.draw(|i, j, coverage| {
            let coverage = coverage.min(1.); // Variable typefaces may contain overlapping contours.
            let x = origin.x as i32 + i as i32;
            let y = origin.y as i32 + j as i32;
            if (0..w).contains(&x) && (0..h).contains(&y) {
                let offset = ((y * w + x) * 4) as usize;
                for (dst, src) in pixels[offset..offset + 4]
                    .iter_mut()
                    .zip([red, green, blue, 255])
                {
                    *dst = (*dst as f32 + (src as f32 - *dst as f32) * coverage).round() as u8;
                }
            }
        });
    }
}

impl Canvas<'_> {
    /// Draw Moonrise Display aligned to the left ink edge, fitted to the box.
    pub fn couture_text(&mut self, r: Rect, text: &str, ink: Ink) {
        draw(self, r, text, ink, ink, 1.)
    }
    /// Staggered reveal for editorial titles. Supply progress from zero to one.
    pub fn couture_reveal(&mut self, r: Rect, text: &str, ink: Ink, start: Ink, progress: f32) {
        draw(self, r, text, ink, start, progress.clamp(0., 1.))
    }
    /// Width of the display text at the requested ink height.
    pub fn couture_width(&self, text: &str, height: f32) -> f32 {
        let Some((width, top, bottom, _)) = display_metrics(text) else {
            return 0.;
        };
        height * width / (top - bottom)
    }

    // Centre the capitals on the row, leaving descenders below the baseline.
    pub(crate) fn selection_box(&self, cell: Rect, text: &str, cap_height: f32) -> Option<Rect> {
        let (width, top, bottom, cap) = display_metrics(text)?;
        let scale = (cap_height / cap)
            .min(cell.w / width)
            .min(cell.h / (top - bottom));
        if scale * cap < 13. {
            return None;
        }
        let w = width * scale;
        Some(crate::rect(
            cell.cx() - w * 0.5,
            cell.cy() + (cap * 0.5 - top) * scale,
            w,
            (top - bottom) * scale,
        ))
    }
}
fn display_metrics(text: &str) -> Option<(f32, f32, f32, f32)> {
    let f =
        FontRef::try_from_slice(include_bytes!("../assets/MoonriseDisplay-Italic.ttf")).unwrap();
    let (mut l, mut r, mut b, mut t) = (
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
    );
    let mut x = 0.;
    for ch in text.chars() {
        let id = f.glyph_id(ch);
        if let Some(q) = f.outline(id) {
            l = l.min(q.bounds.min.x + x);
            r = r.max(q.bounds.max.x + x);
            b = b.min(q.bounds.max.y);
            t = t.max(q.bounds.min.y);
        }
        x += f.h_advance_unscaled(id) - 0.029 * f.units_per_em().unwrap();
    }
    if !l.is_finite() || t <= b {
        return None;
    }
    let cap = f.outline(f.glyph_id('H'))?.bounds.min.y;
    Some((r - l, t, b, cap))
}
