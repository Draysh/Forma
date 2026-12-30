use super::*;
use forma_engine::tokens::{readable, CONTROL_CONTRAST};

impl Example {
    pub(super) fn notice(&mut self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect) {
        let t = ui.theme;
        let accent = readable(t.accent, t.paper, CONTROL_CONTRAST);
        let row = |y, h| rect(r.x, r.y + y, r.w, h);
        match self.kind {
            Toast => {
                let show = ui
                    .animate(id, 32, self.active as u8 as f32, Spring::new(950., 55.))
                    .clamp(0., 1.);
                let area = row(13., 48.);
                if !self.active {
                    let item = if self.value == 2 {
                        Item::new("Restore file", Glyph::Undo)
                    } else {
                        Item::new("Archive file", Glyph::Folder)
                    };
                    ui.action_button(p, id, area, item, false, None);
                    return;
                }
                // The clock belongs to the archive action. Never derive the time
                // remaining from the opening spring, which also runs while paused.
                let paused = ui.hover == Some(id + 1) || ui.focus == Some(id + 1);
                let remaining = (4. - self.clock).clamp(0., 4.);
                let timer = rect(r.x + 2., area.cy() - 15., 30., 30.);
                p.moonrise_progress_ring(timer, remaining / 4., 3., t);
                let status = if paused {
                    p.moonrise_glyph(Glyph::Pause, timer.cx(), timer.cy(), 12., t.ink);
                    "Timer paused".to_owned()
                } else {
                    p.moonrise_check(timer.cx(), timer.cy(), 15., show, t.ink);
                    format!("{}s remaining", remaining.ceil() as u32)
                };
                let undo = rect(r.right() - 72., area.cy() - 21., 72., 42.);
                let x = timer.right() + 12.;
                let w = undo.x - x - 6.;
                let size = 16_f32.min(16. * w / p.width("File archived", 16., Label));
                p.text(
                    "File archived",
                    x,
                    area.cy() - 10.,
                    size,
                    Label,
                    mix(accent, t.ink, show),
                );
                fit(
                    p,
                    rect(x, area.cy() + 1., w, 20.),
                    &status,
                    14.,
                    t.secondary,
                );
                secondary(ui, p, id + 1, undo, "Undo");
                ui.describe(
                    id + 1,
                    "File archived. Undo timer pauses on hover or focus.",
                );
            }
            Banner => {
                let visible = self.value == 0;
                let show = ui
                    .animate(id, 32, visible as u8 as f32, Spring::new(850., 54.))
                    .clamp(0., 1.);
                let area = row(9., 54.);
                if visible {
                    p.round(area, 12., mix(t.paper, t.well, show));
                    let ink = readable(t.accent, t.well, CONTROL_CONTRAST);
                    p.moonrise_glyph(
                        Glyph::Download,
                        r.x + 23.,
                        area.cy() - 5. * (1. - show),
                        19.,
                        ink,
                    );
                    let size =
                        16_f32.min(16. * (r.w - 90.) / p.width("Update available", 16., Label));
                    p.text("Update available", r.x + 42., area.cy(), size, Label, t.ink);
                    ui.icon_button(
                        p,
                        id,
                        rect(r.right() - 47., area.cy() - 21., 42., 42.),
                        Item::new("Dismiss", Glyph::Close),
                    );
                    ui.describe(id, "Update available");
                } else {
                    ui.action_button(
                        p,
                        id,
                        row(13., 46.),
                        Item::new("Show update", Glyph::Undo),
                        false,
                        None,
                    );
                    ui.describe(id, "Update dismissed");
                }
            }
            Empty => {
                // A crescent fills into a seal. Reverse from the current aperture
                // when a second activation interrupts the save.
                let saved = self.value != 0;
                let full = ui
                    .animate(id, 32, saved as u8 as f32, Spring::new(670., 46.))
                    .clamp(0., 1.);
                let (x, y) = (r.x + 16., r.y + 19.);
                p.dot(x, y, 13., accent);
                if full < 1. {
                    p.dot(x + 5., y - 4., 11.5 * (1. - full), t.paper);
                }
                p.moonrise_check(
                    x,
                    y,
                    17.,
                    (full - 0.58) / 0.42,
                    readable(t.paper, accent, CONTROL_CONTRAST),
                );
                let title = rect(r.x + 42., y - 11., r.w - 42., 22.);
                if saved {
                    p.couture_reveal(title, "Moonrise", t.ink, accent, self.pulse * 1.6);
                    ui.action_button(
                        p,
                        id,
                        row(53., 44.),
                        Item::new("Remove preset", Glyph::Remove),
                        false,
                        None,
                    );
                    ui.describe(id, "Moonrise saved");
                } else {
                    fit(p, title, "No saved presets", 17., t.ink);
                    ui.action_button(
                        p,
                        id,
                        row(53., 44.),
                        Item::new("Save first preset", Glyph::Save),
                        true,
                        None,
                    );
                    ui.describe(id, "No saved presets");
                }
            }
            _ => unreachable!(),
        }
    }
}
