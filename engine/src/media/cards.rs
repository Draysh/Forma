//! Clip affordances stay legible on light and dark footage. The host owns the
//! pixels underneath, hit targets never move with the animation.
use crate::{mix, rect, Canvas, Controls, Glyph, Id, Rect, Role, Spring, Theme};

pub const FAVORITE_STAR: Glyph = Glyph::Favorite;

impl Controls {
    pub fn clip_favorite(&mut self, p: &mut Canvas, id: Id, r: Rect, on: bool) {
        self.register(
            id,
            r,
            if on { "Unstar clip" } else { "Star clip" },
            Role::Choice(on),
        );
        let h = self.hover_amount(id);
        let k = self.stroke(id, self.feel.release);
        let target = if on { 1. } else { 0. };
        let a = self.animate(id, 5, target, Spring::new(285., 23.));
        let x = r.cx();
        let y = r.cy() + k * 1.5;
        let size = (r.w.min(r.h) - 2.).min(30.);
        // Resolve ink against the actual face throughout the transition.
        let face = mix(mix(0x171719, 0x343438, h), self.theme.accent, a);
        let ink = crate::tokens::readable(0xffffff, face, crate::tokens::CONTROL_CONTRAST);
        p.dot(x, y, size * 0.5, face);
        p.glyph(FAVORITE_STAR, x, y, 17. + a, ink);
    }

    pub fn clip_pick(&mut self, p: &mut Canvas, id: Id, r: Rect, on: bool) {
        self.register(
            id,
            r,
            if on { "Deselect clip" } else { "Select clip" },
            Role::Choice(on),
        );
        let h = self.hover_amount(id);
        let k = self.stroke(id, self.feel.release);
        let a = self.animate(id, 12, if on { 1. } else { 0. }, Spring::new(400., 26.));
        let t = self.theme;
        let d = r.w.min(r.h).min(22.) - 2. * k;
        let b = rect(r.cx() - d / 2., r.cy() - d / 2., d, d);
        let bg = mix(0x171820, t.accent, a);
        p.round(b, 6., bg);
        p.ring(b, 6., 1.5, mix(mix(0xbdbec8, 0xffffff, h), t.accent, a));
        let ink = if crate::contrast(t.accent, 0) > crate::contrast(t.accent, 0xffffff) {
            0
        } else {
            0xffffff
        };
        if a > 0.02 {
            p.glyph(
                Glyph::Done,
                b.cx(),
                b.cy() + 2. * (1. - a),
                14.,
                mix(bg, ink, a),
            );
        }
    }
}

impl Canvas<'_> {
    /// Paint inside a strip at least 8 logical pixels high.
    pub fn clip_progress(&mut self, r: Rect, fraction: f32, t: Theme) {
        let w = (r.w - 8.).max(0.);
        let played = w * fraction.clamp(0., 1.);
        let y = r.cy();
        self.round(rect(r.x, y - 3., r.w, 6.), 3., 0x191922);
        self.round(rect(r.x + 2., y - 1.5, played + 2., 3.), 1.5, t.accent);
        self.round(rect(r.x + played, y - 4., 8., 8.), 2., 0xffffff);
    }

    /// A stack of blank film frames centered in the empty view.
    pub fn empty_clips(&mut self, r: Rect, t: Theme) {
        let (x, y) = (r.cx().round(), r.cy().round());
        for i in [2, 1, 0] {
            let a = i as f32;
            let b = rect(x - 34. + a * 5., y - 16. - a * 5., 68. - a * 10., 42.);
            self.round(b, 7., mix(t.paper, t.ink, 0.16 - a * 0.035));
            self.ring(b, 7., 1., mix(t.paper, t.ink, 0.32 - a * 0.06));
        }
        for dx in [-1., 1.] {
            for j in 0..4 {
                self.round(
                    rect(x + dx * 27. - 2., y - 9. + 8. * j as f32, 4., 4.),
                    1.,
                    t.paper,
                );
            }
        }
        self.glyph(Glyph::Play, x, y + 5., 20., t.accent);
    }
}
