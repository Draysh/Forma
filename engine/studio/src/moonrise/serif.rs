use forma_engine::{Canvas, Ink, Rect, Theme};
pub(crate) fn title(p: &mut Canvas, r: Rect, text: &str, ink: Ink) {
    p.couture_text(r, text, ink);
}
pub(crate) fn chapter(p: &mut Canvas, r: Rect, text: &str, t: Theme, progress: f32) {
    if progress >= 1. {
        title(p, r, text, t.accent);
    } else {
        p.couture_reveal(r, text, t.accent, t.ink, progress);
    }
}
