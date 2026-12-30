use super::*;

impl Reel {
    /// Keep a small monitor and the live output above the full set of stems.
    pub(super) fn mixer_header(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout) -> f32 {
        let t = ui.theme;
        let y = 80.;
        let small = l.mobile;
        let h = (l.height - y - if small { 576. } else { 552. }).clamp(164., 395.);
        let w = l.inner;
        let gap = (w * 0.04).min(55.);
        let preview = if small {
            let width = (w * 0.39).min(180.);
            rect(l.left, y, width, width * 0.62)
        } else {
            let width = (h * 1.78).min(w * 0.52);
            rect(l.left, y, width, h)
        };
        let x = if small { l.left } else { preview.right() + gap };
        let space = l.left + w - x;
        let name = title(self.current);
        ui.register(VIDEO, preview, "Toggle playback", Role::Button);
        ui.describe(VIDEO, &name);
        self.frames.draw_player(
            p,
            preview,
            self.current,
            self.transport.frame(),
            t.design.radius(15.),
        );
        let tx = if small { preview.right() + 16. } else { x };
        let max_width = if small {
            w - preview.w - 25.
        } else {
            space - 126.
        };
        let size = if small { 22. } else { 30. };
        let size = size * (max_width / p.width(&name, size, Display)).min(1.);
        let baseline = y + 16.;
        if ui.couture() {
            clip_heading(
                p,
                &name,
                tx,
                baseline,
                if small { 21. } else { 27. },
                max_width,
                t.ink,
            );
        } else {
            let end = p.text(&name, tx, baseline, size, Display, t.ink);
            p.pixel(end + 6., baseline + size * 0.24, size * 0.15, t.accent);
        }
        ui.compact_button(
            p,
            MIXER,
            rect(
                if small { tx } else { x + space - 107. },
                if small { y + 40. } else { y },
                107.,
                34.,
            ),
            "Editor",
            Some(Glyph::ArrowLeft),
            ButtonStyle::Secondary,
        );
        let at = if small {
            preview.bottom().max(y + 74.) + 13.
        } else if space >= 380. {
            y + (h - 36.) * 0.5
        } else {
            y + 40. + (h - 164.) * 0.5
        };
        self.transport
            .controls(ui, p, PLAY, rect(x, at, space, 36.), self.sequence(), FPS);
        let bottom = if small {
            at + if space >= 380. { 90. } else { 132. }
        } else {
            y + h
        };
        self.mix_output(ui, p, rect(x, bottom - 82., space, 82.), true);
        bottom + 22.
    }
}
