use super::*;

pub const INSPECT: Id = 822;
pub const BITS: Id = 823;
pub const LEVEL: Id = 825;
pub const LEVEL_MENU: Id = 826;
pub const FIRST_LEVEL: Id = 827;
pub const DEFAULTS: Id = 830;

const LEVELS: [SettingRow; 3] = [
    SettingRow {
        label: "As mixed",
        detail: "Keep the level heard in the editor",
        value: "",
        error: None,
    },
    SettingRow {
        label: "Normalize",
        detail: "Bring the loudest sample near full scale",
        value: "−1 dBFS",
        error: None,
    },
    SettingRow {
        label: "Leave headroom",
        detail: "Allow space for further processing",
        value: "−6 dBFS",
        error: None,
    },
];

#[derive(Default)]
pub(crate) struct Export {
    pub(super) depth: usize,
    pub(super) level: usize,
}
impl Export {
    pub(crate) fn bits(&self) -> u16 {
        if self.depth == 0 {
            16
        } else {
            24
        }
    }
    pub(crate) fn target(&self) -> Option<f32> {
        [None, Some(-1.), Some(-6.)][self.level]
    }
}
impl Cutroom {
    pub(super) fn output_action(&mut self, ui: &mut Controls, id: Id) -> bool {
        if self.overlay.top() == Some(LEVEL_MENU) {
            if (FIRST_LEVEL..FIRST_LEVEL + 3).contains(&id) {
                self.export.level = (id - FIRST_LEVEL) as usize;
                self.overlay.close(ui);
            }
            return true;
        }
        match id {
            BITS..=824 => self.export.depth = (id - BITS) as usize,
            LEVEL => {
                if let Some(h) = ui.hit(id) {
                    self.anchor = h.rect
                }
                ui.focus = Some(LEVEL);
                self.overlay
                    .open(ui, LEVEL_MENU, FIRST_LEVEL + self.export.level as Id);
            }
            DEFAULTS => self.export = Export::default(),
            _ => return false,
        }
        true
    }
    pub(super) fn level_list(&mut self, ui: &mut Controls, p: &mut Canvas, view: Rect) {
        if let Some(h) = ui.hit(LEVEL) {
            self.anchor = h.rect
        }
        self.overlay.isolate(ui);
        let width = self.anchor.w.clamp(264., 420.);
        let anchor = rect(
            self.anchor.right() - width,
            self.anchor.y,
            width,
            self.anchor.h,
        );
        let r = Overlays::place(view, anchor, width, 168., 5.);
        self.bounds = r;
        ui.compact_choices(p, FIRST_LEVEL, r, &LEVELS, self.export.level)
    }
}

impl Reel {
    pub(super) fn export_header(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout) -> f32 {
        let t = ui.theme;
        let y = 80.;
        let small = l.mobile;
        let gap = (l.inner * 0.04).min(55.);
        let h = if small {
            (l.inner * 0.48).clamp(128., 220.) + 48.
        } else {
            (l.height - 632.).clamp(240., 390.)
        };
        let w = if small {
            l.inner
        } else {
            (l.inner * 0.48).min(535.)
        };
        let x = if small { l.left } else { l.left + l.inner - w };
        let top = if small {
            y + h + 18.
        } else {
            y + (h - 240.) / 2.
        };
        let preview = rect(
            l.left,
            y,
            if small { l.inner } else { x - l.left - gap },
            h - 48.,
        );
        ui.register(VIDEO, preview, "Toggle playback", Role::Button);
        ui.describe(VIDEO, title(self.current));
        self.frames.draw_player(
            p,
            preview,
            self.current,
            self.transport.frame(),
            t.design.radius(15.),
        );
        self.transport.controls(
            ui,
            p,
            PLAY,
            rect(l.left, preview.bottom() + 12., preview.w, 36.),
            self.sequence(),
            FPS,
        );

        ui.compact_button(
            p,
            INSPECT,
            rect(x, top, 32., 32.),
            "Back to mixer",
            Some(Glyph::ArrowLeft),
            ButtonStyle::Icon,
        );
        let end = p.text("Export audio", x + 44., top + 16., 23., Display, t.ink);
        p.pixel(end + 5., top + 21., 3.5, t.accent);
        ui.compact_button(
            p,
            DEFAULTS,
            rect(x + w - 32., top, 32., 32.),
            "Reset export settings",
            Some(Glyph::Reset),
            ButtonStyle::Icon,
        );

        let label = if w < 324. { 75. } else { 96. };
        let right = x + label;
        let control_w = w - label;
        p.text("Depth", x, top + 69., 13., Label, t.secondary);
        ui.segments(
            p,
            BITS,
            rect(right, top + 51., control_w, 36.),
            &["16-bit", "24-bit"],
            Some(self.room.export.depth),
        );
        p.text("Level", x, top + 115., 13., Label, t.secondary);
        ui.compact_dropdown(
            p,
            LEVEL,
            rect(right, top + 97., control_w, 36.),
            LEVELS[self.room.export.level],
            self.room.overlay.top() == Some(LEVEL_MENU),
        );
        let n = self.sequence().len() as usize * sound::BLOCK;
        let bytes = 44 + n * (self.room.export.bits() / 8) as usize;
        let size = format!("{:.2} MB", bytes as f32 / 1e6);
        let filename = format!("{} mix.wav", title(self.current));
        let info = format!("Mono · 24 kHz · {:.2} s", n as f32 / sound::RATE as f32);
        let silent = self.room.export.target().is_some() && self.pcm().iter().all(|v| *v == 0.);
        let error = silent.then_some("Silent mix. Unmute a track or use As mixed.");
        p.setting_row(
            rect(x, top + 145., w, 44.),
            SettingRow {
                label: &filename,
                detail: &info,
                value: &size,
                error,
            },
            t,
        );
        let button = rect(x, top + 204., w, 36.);
        ui.with_state(view::state(!silent), |ui| {
            ui.compact_button(
                p,
                EXPORT,
                button,
                "Export WAV",
                Some(Glyph::Download),
                ButtonStyle::Primary,
            )
        });
        ui.describe(
            EXPORT,
            error.map_or_else(|| format!("{filename}, {info}, {size}"), str::to_owned),
        );
        if small {
            top + 262.
        } else {
            y + h + 22.
        }
    }
}
