use super::{ClipGrid, Sequence, Transport};
use crate::{
    mix, rect, Canvas, Controls, FontStyle::*, Glyph, Id, Item, Layer, Rect, Role, Spring,
};

const PREVIOUS: Glyph = Glyph::Custom([0, 130, 134, 142, 158, 142, 134, 130, 0]);
const FOLLOW: Glyph = Glyph::Custom([0, 130, 194, 226, 242, 226, 194, 130, 0]);
const REPEAT: Glyph = Glyph::Custom([4, 126, 133, 257, 257, 257, 322, 252, 64]);
/// Format a source or output frame as minutes, seconds and frames.
pub fn timecode(frame: u32, fps: u32) -> String {
    let fps = fps.max(1);
    format!(
        "{:02}:{:02}:{:02}",
        frame / fps / 60,
        frame / fps % 60,
        frame % fps
    )
}
/// A compact pixel action, optionally with a selected state.
pub fn media_action(
    ui: &mut Controls,
    p: &mut Canvas,
    id: Id,
    r: Rect,
    item: Item,
    active: Option<bool>,
) {
    let t = ui.theme;
    ui.register(id, r, item.label, active.map_or(Role::Button, Role::Choice));
    let h = ui.hover_amount(id);
    let press = ui.animate(
        id,
        9,
        if ui.pressed(id) { 1. } else { 0. },
        Spring::new(580., 33.),
    );
    let color = if active == Some(true) {
        t.accent
    } else {
        mix(t.secondary, t.ink, h)
    };
    p.glyph(item.glyph, r.cx(), r.cy() + press * 2., 18., color)
}

impl Transport {
    /// Register play, previous frame, next frame and loop at base through
    /// base + 3. Dispatch their actions to toggle, step and looping. Both
    /// timecodes count only the frames retained in the output.
    pub fn controls(
        &self,
        ui: &mut Controls,
        p: &mut Canvas,
        base: Id,
        b: Rect,
        seq: &Sequence,
        fps: u32,
    ) {
        let fps = fps.max(1);
        let t = ui.theme;
        p.surface(b, t.design.radius(18.), t.well, t, Layer::Popup);
        let f = seq.output(self.frame());
        let tight = b.w < 386.;
        let short = if tight {
            format!("{:02}:{:02}", f / fps, f % fps)
        } else {
            timecode(f, fps)
        };
        let unit = if tight { 32. } else { 42. };
        let cx = b.cx() - unit * 0.48;
        p.text(
            &short,
            b.x + if tight { 10. } else { 17. },
            b.cy(),
            if tight { 13. } else { 15. },
            Label,
            t.ink,
        );
        let total = if tight {
            format!("{:.1}s", seq.len() as f32 / fps as f32)
        } else {
            timecode(seq.len(), fps)
        };
        let size = if tight { 13. } else { 15. };
        p.text(
            &total,
            b.right() - p.width(&total, size, Body) - if tight { 10. } else { 17. },
            b.cy(),
            size,
            Body,
            t.secondary,
        );
        let slot = |i: f32| rect(cx + unit * (i - 0.5), b.cy() - 18., unit, 36.);
        media_action(
            ui,
            p,
            base + 1,
            slot(-1.),
            Item::new("Previous frame", PREVIOUS),
            None,
        );
        let face = slot(0.);
        let playing = self.playing;
        ui.register(
            base,
            face,
            if playing { "Pause" } else { "Play" },
            Role::Button,
        );
        let h = ui.hover_amount(base);
        let press = ui.animate(
            base,
            9,
            if ui.pressed(base) { 1. } else { 0. },
            Spring::new(580., 33.),
        );
        p.dot(cx, b.cy(), 15. + h - 1.5 * press, t.ink);
        p.glyph(
            if playing { Glyph::Pause } else { Glyph::Play },
            cx,
            b.cy(),
            15. - press,
            t.paper,
        );
        media_action(
            ui,
            p,
            base + 2,
            slot(1.),
            Item::new("Next frame", FOLLOW),
            None,
        );
        media_action(
            ui,
            p,
            base + 3,
            slot(2.),
            Item::new("Loop playback", REPEAT),
            Some(self.looping),
        );
    }
}

/// A visible entry in a virtual clip grid.
pub struct ClipTile<'a> {
    pub id: Id,
    pub name: &'a str,
    pub starred: bool,
}
impl ClipGrid {
    /// Register a card at base + clip ID. The caller supplies the requested
    /// thumbnail at the given bounds and corner radius.
    pub fn tile(
        &self,
        ui: &mut Controls,
        p: &mut Canvas,
        base: Id,
        card: Rect,
        clip: ClipTile<'_>,
        draw: impl FnOnce(&mut Canvas, Rect, f32),
    ) {
        let ClipTile { id, name, starred } = clip;
        let (x, y, width, height) = (card.x, card.y, card.w, card.h);
        let t = ui.theme;
        let yes = self.selected().contains(&id);
        ui.register(base + id, card, name, Role::Choice(yes));
        let hover = ui.hover_amount(base + id);
        let thumb = rect(x, y - hover * 2., width, height - 23.);
        let radius = t.design.radius(11.);
        draw(p, thumb, radius);
        if yes || hover > 0.01 {
            p.ring(
                thumb.inset(-2.),
                radius + 2.,
                if yes { 2. } else { 1. },
                if yes {
                    t.accent
                } else {
                    mix(t.well, t.secondary, hover)
                },
            )
        }
        if starred {
            p.glyph(Glyph::Star, x + 15., y + 14., 16., 0xffea9e)
        }
        if self.selected().len() > 1 && yes {
            p.dot(thumb.right() - 15., thumb.y + 15., 9., t.accent);
            p.glyph(
                Glyph::Done,
                thumb.right() - 15.,
                thumb.y + 15.,
                10.,
                t.paper,
            )
        }
        p.text(
            name,
            x + 1.,
            card.bottom() - 7.,
            t.design.size(if width < 145. { 12. } else { 14. }),
            Label,
            if yes { t.ink } else { t.secondary },
        );
    }
}
