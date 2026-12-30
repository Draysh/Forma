//! The selected command uses the same outline as its row. Color commands
//! instead show an exact swatch and the value that activating them applies.
use super::*;

pub(super) const SETTLE: f32 = 0.19;

pub(super) fn paint(p: &mut Canvas, t: Theme, r: Rect, selection: Option<(Id, Glyph)>, age: f32) {
    let (key, glyph) = selection.unwrap_or((0, Glyph::Search));
    let entry = (1. - age / SETTLE).clamp(0., 1.).powi(3);
    let extent = r.w.min(r.h).min(206.);
    let side = extent * (0.50 - 0.04 * entry);
    let y = r.cy() + 5. * entry;
    if let Some(i) = ACCENTS.iter().position(|&id| id == key) {
        let (_, dark, light) = PALETTE[i];
        let value = if t.dark() { dark } else { light };
        let face = rect(r.cx() - side * 0.5, y - side * 0.5, side, side);
        p.round(face, t.design.radius(side * 0.25), value);
        if side >= 84. {
            p.center(
                &format!("#{value:06X}"),
                face,
                15.,
                FontStyle::Label,
                Theme { accent: value, ..t }.on_accent(),
            );
        }
    } else {
        p.glyph(
            glyph,
            r.cx(),
            y,
            side,
            if key == 0 { t.secondary } else { t.accent },
        );
    }
}
