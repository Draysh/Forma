//! A small motion preset built entirely from reusable controls.
use super::*;
use std::f32::consts::TAU;
use FontStyle::*;

pub const START: Id = 200;
pub const CLONE: Id = 201;
pub const LOVE: Id = 202;
pub const NAME: Id = 203;
pub const TAG: Id = 204;
pub const SHAPE: Id = 205;
pub const SPEED: Id = 206;
pub const CHECK: Id = 207;
pub const AMP: Id = 210;
pub const RESTORE: Id = 211;
pub const PET: Id = 212;
pub const OPTIONS: Id = 220;

const SHAPES: [Item; 3] = [
    Item::new("Sine wave", Glyph::Sine),
    Item::new("Triangle wave", Glyph::Triangle),
    Item::new("Square wave", Glyph::Square),
];
const SPEEDS: [Item; 3] = [
    Item::new("Slow", Glyph::Feather),
    Item::new("Steady", Glyph::Bolt),
    Item::new("Fast", Glyph::Bounce),
];
pub struct Components {
    pub gallery_filter: TextField,
    pub file_filter: TextField,
    pub postcards: postcards::Postcards,
    pub accent: accent::Accent,
    pub launcher: Option<commands::Launcher>,
    pub library: library::Library,
    kitten: Kitten,
    pub name: TextField,
    pub tag: TextField,
    pub menu: Option<Id>,
    pub shape: usize,
    speed: usize,
    flags: [bool; 3],
    favorite: bool,
    amplitude: f32,
    phase: f32,
    pub running: bool,
    pub visible: bool,
}
impl Default for Components {
    fn default() -> Self {
        Self {
            gallery_filter: TextField::new("", 48),
            file_filter: TextField::new("", 48),
            postcards: Default::default(),
            accent: accent::Accent::default(),
            launcher: None,
            library: library::Library::default(),
            kitten: Kitten::default(),
            name: TextField::new("Moonrise", 24),
            tag: TextField::new("", 18),
            menu: None,
            shape: 0,
            speed: 1,
            flags: [true, true, false],
            favorite: false,
            amplitude: 68.,
            phase: 0.,
            running: false,
            visible: false,
        }
    }
}
impl Components {
    pub fn field(&mut self, id: Id) -> Option<&mut TextField> {
        if id == reel::cutroom::SEARCH_CLIPS {
            return Some(&mut self.gallery_filter);
        }
        if id == reel::cutroom::FIND {
            return Some(&mut self.file_filter);
        }
        if id == accent::HEX && self.accent.visible {
            return Some(&mut self.accent.field);
        }
        if id == commands::QUERY {
            return self.launcher.as_mut().map(|cmd| &mut cmd.menu.query);
        }
        if self.postcards.visible {
            return self.postcards.field(id);
        }
        if self.library.visible {
            return self.library.field(id);
        }
        match id {
            NAME => Some(&mut self.name),
            TAG => Some(&mut self.tag),
            _ => None,
        }
    }
    pub fn choice(&self, id: Id) -> usize {
        if id == SHAPE {
            self.shape
        } else {
            self.speed
        }
    }
    pub fn apply(&mut self, action: Action) {
        match action {
            Action::Activate(START) => self.running = !self.running,
            Action::Activate(LOVE) => {
                self.favorite = !self.favorite;
                if self.favorite {
                    self.kitten.pet()
                }
            }
            Action::Activate(PET) => self.kitten.pet(),
            Action::Activate(RESTORE) => {
                *self = Self {
                    visible: true,
                    ..Self::default()
                }
            }
            Action::Activate(id @ (SHAPE | SPEED)) => {
                self.menu = if self.menu == Some(id) {
                    None
                } else {
                    Some(id)
                };
                return;
            }
            Action::Activate(id @ 207..=209) => {
                self.flags[(id - CHECK) as usize] ^= true;
                self.kitten.chase(id);
            }
            Action::Activate(id @ (220..=222 | 230..=232)) => match self.menu {
                Some(SHAPE) if id < OPTIONS + 3 => self.shape = (id - OPTIONS) as usize,
                Some(SPEED) if id >= OPTIONS + 10 => self.speed = (id - OPTIONS - 10) as usize,
                _ => {}
            },
            Action::Set(AMP, v) => self.amplitude = v.round().clamp(0., 100.),
            _ => {}
        }
        self.menu = None;
    }
    pub fn preset(&self) -> String {
        let escape = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        format!("{{\n  \"name\": \"{}\",\n  \"tag\": \"{}\",\n  \"favorite\": {},\n  \"shape\": \"{}\",\n  \"speed\": \"{}\",\n  \"amplitude\": {},\n  \"mirror\": {},\n  \"fade\": {},\n  \"trail\": {}\n}}",escape(self.name.value()),escape(self.tag.value()),self.favorite,SHAPES[self.shape].label,SPEEDS[self.speed].label,self.amplitude,self.flags[0],self.flags[1],self.flags[2])
    }
    pub fn advance(&mut self, dt: f32) {
        if self.running {
            self.phase = (self.phase + dt * [0.22, 0.52, 1.05][self.speed]) % 1.;
        }
    }
    fn wave(&self, p: &mut Canvas, ui: &mut Controls, r: Rect) {
        let t = ui.theme;
        let targets = self.flags.map(|b| if b { 1. } else { 0. });
        let [mirror, fade, trail] = [0, 1, 2].map(|i| {
            ui.animate(CHECK + i as u32, 7, targets[i], Spring::new(230., 26.))
                .clamp(0., 1.)
        });
        let mode = ui
            .animate(SHAPE, 7, self.shape as f32, Spring::new(240., 26.))
            .clamp(0., 2.);
        let pitch = ((if r.w < 200. { 4. } else { 5. }) * p.scale).round() / p.scale;
        let half = ((r.w - pitch) / (2. * pitch)).floor().max(1.) as i32;
        for i in -half..=half {
            let u = i as f32 / (2 * half) as f32;
            let x = r.cx() + i as f32 * pitch;
            let envelope = (u * std::f32::consts::PI).cos().max(0.);
            let gain = 1. - fade * (1. - envelope.powf(1.25));
            let opacity = 1. - fade * (1. - envelope);
            for j in (0..=2).rev() {
                if j != 0 && trail < 0.01 {
                    continue;
                }
                let cycles = if half < 22 { 1.5 } else { 2.35 };
                let wave = ((u * cycles - self.phase + j as f32 * 0.045) * TAU).cos();
                let shapes = [wave, wave.asin() * 4. / TAU, wave.signum()];
                let v = shapes
                    .into_iter()
                    .enumerate()
                    .map(|(i, f)| f * (1. - (mode - i as f32).abs()).max(0.))
                    .sum::<f32>();
                let dy = v * gain * r.h * 0.49 * self.amplitude / 100.;
                let c = mix(
                    t.paper,
                    t.accent,
                    opacity * if j == 0 { 1. } else { trail * 0.42 / j as f32 },
                );
                let side = ((if j == 0 { 0.64 } else { 0.4 }) * pitch * p.scale).round() / p.scale;
                if mirror > 0.01 {
                    p.round(
                        rect(x - side / 2., r.cy() - dy * mirror - side / 2., side, side),
                        0.45,
                        mix(t.paper, c, 0.57 * mirror),
                    );
                }
                p.round(
                    rect(x - side / 2., r.cy() + dy - side / 2., side, side),
                    0.45,
                    c,
                );
            }
        }
    }
    pub(super) fn checks(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        right: f32,
        top: f32,
        w: f32,
    ) {
        let space = (w * 0.36).min(124.);
        for (i, label) in ["Mirror wave", "Fade edges", "Show trail"]
            .iter()
            .enumerate()
        {
            ui.checkbox(
                p,
                CHECK + i as Id,
                rect(right, top + i as f32 * 45., w - space - 6., 44.),
                label,
                self.flags[i],
            );
        }
        self.kitten.draw(
            ui,
            p,
            PET,
            rect(right + w - space, top, space, 136.),
            "Pet the cat",
        );
    }
    #[cfg(target_arch = "wasm32")]
    pub(super) fn effects(&self) -> u8 {
        self.flags[0] as u8 | ((self.flags[1] as u8) << 1)
    }
    pub(super) fn shore_checks(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout) {
        let w = l.inner.min(310.);
        let left = (l.width - w) * 0.5;
        let space = (w - 155.).min(112.);
        let y = (l.height - 88.) * 0.5;
        for (i, label) in ["Show fireflies", "Show reflection"].iter().enumerate() {
            ui.checkbox(
                p,
                CHECK + i as Id,
                rect(left, y + 44. * i as f32, w - space, 44.),
                label,
                self.flags[i],
            );
        }
        self.kitten.draw(
            ui,
            p,
            PET,
            rect(left + w - space, 0., space, l.height),
            "Pet the cat",
        );
    }
    pub fn paint(
        &mut self,
        p: &mut Canvas,
        ui: &mut Controls,
        l: Layout,
        notice: Option<(Id, bool, f32)>,
    ) {
        let t = ui.theme;
        let small = l.mobile;
        let x = l.left;
        let w = if small { l.inner } else { l.inner * 0.44 };
        let right = x + l.inner - w;
        let top = if small { 113. } else { 153. };
        let size = if small {
            if w < 310. {
                31.
            } else {
                36.
            }
        } else {
            52.
        };
        let end = p.text("Balanced", x - 1., top, size, Display, t.ink);
        p.round(
            rect(
                end + size * 0.14,
                top + size * 0.18,
                size * 0.16,
                size * 0.16,
            ),
            1.,
            t.accent,
        );
        let wave_x = if small { end + size * 0.7 } else { right };
        let height = if small { 64. } else { 108. };
        self.wave(
            p,
            ui,
            rect(wave_x, top - height / 2., x + l.inner - wave_x, height),
        );
        let by = if small { 190. } else { 275. };
        let ty = if small { by + 222. } else { by };
        let dy = if small { ty + 222. } else { by + 237. };
        let cy = if small { dy + 222. } else { dy };
        let heading = |p: &mut Canvas, x, y, text: &str| {
            p.text(
                text,
                x - 0.7,
                y,
                if small { 24. } else { 28. },
                Display,
                t.ink,
            );
        };
        heading(p, x, by, "Buttons");
        let gap = if w < 330. { 8. } else { 12. };
        let h = 48.;
        let width = (w - 2. * gap - h) * 0.45;
        let start = if self.running {
            Item::new("Pause", Glyph::Pause)
        } else {
            Item::new("Play", Glyph::Play)
        };
        ui.action_button(p, START, rect(x, by + 34., width, h), start, true, None);
        let copy = match notice {
            Some((CLONE, true, _)) => Item::new("Copied", Glyph::Done),
            Some((CLONE, false, age)) if age > 0. => Item::new("Retry", Glyph::Copy),
            _ => Item::new(if w < 330. { "Copy" } else { "Copy preset" }, Glyph::Copy),
        };
        ui.action_button(
            p,
            CLONE,
            rect(x + width + gap, by + 34., w - width - h - 2. * gap, h),
            copy,
            false,
            None,
        );
        ui.action_button(
            p,
            LOVE,
            rect(x + w - h, by + 34., h, h),
            Item::new(
                "Favorite",
                if self.favorite {
                    Glyph::Heart
                } else {
                    Glyph::HeartOutline
                },
            ),
            false,
            Some(self.favorite),
        );
        let y = by + 121.;
        p.text("Amplitude", x, y, 17., Body, t.ink);
        let val = format!("{}%", self.amplitude);
        p.text(
            &val,
            x + w - p.width(&val, 17., Body),
            y,
            17.,
            Body,
            if ui.dragging(AMP) {
                t.accent
            } else {
                t.secondary
            },
        );
        ui.precise_slider(
            p,
            AMP,
            rect(x - 11., y + 9., w + 22., 44.),
            "Amplitude",
            (0., 100.),
            self.amplitude,
        );
        heading(p, right, ty, "Text inputs");
        ui.text_input(
            p,
            NAME,
            rect(right, ty + 34., w, 50.),
            Item::new("Preset name", Glyph::Pencil),
            &mut self.name,
            true,
        );
        ui.text_input(
            p,
            TAG,
            rect(right, ty + 99., w, 50.),
            Item::new("Add a tag", Glyph::Hash),
            &mut self.tag,
            false,
        );
        heading(p, x, dy, "Dropdowns");
        let shapes = rect(x, dy + 34., w, 50.);
        let speeds = rect(x, dy + 99., w, 50.);
        ui.dropdown(
            p,
            SHAPE,
            shapes,
            "Waveform",
            SHAPES[self.shape],
            self.menu == Some(SHAPE),
        );
        ui.dropdown(
            p,
            SPEED,
            speeds,
            "Playback speed",
            SPEEDS[self.speed],
            self.menu == Some(SPEED),
        );
        heading(p, right, cy, "Checkboxes");
        self.checks(ui, p, right, cy + 24., w);
        let b = if small {
            let link = rect(x + w - 146., cy + 199., 146., 42.);
            ui.register(COMPONENTS, link, "Component library", Role::Button);
            p.center("Component library", link, 16., Label, t.accent);
            rect(x, cy + 199., 98., 42.)
        } else {
            rect(x + l.inner / 2. - 54., cy + 199., 108., 42.)
        };
        ui.register(RESTORE, b, "Reset preset", Role::Button);
        let c = mix(t.secondary, t.accent, ui.hover_amount(RESTORE));
        p.center("Reset", b.shift(11., 0.), 16., Label, c);
        let angle = ui.animate(
            RESTORE,
            1,
            if ui.pressed(RESTORE) && !ui.reduced {
                -1.6
            } else {
                0.
            },
            ui.feel.glide,
        );
        let point = |a: f32| {
            (
                b.cx() - 24. + 7. * (a + angle).cos(),
                b.cy() + 7. * (a + angle).sin(),
            )
        };
        let points: Vec<_> = (0..=24).map(|i| point(-2.2 + i as f32 * 0.219)).collect();
        p.line(&points, 1.7, c);
        let (ax, ay) = points[0];
        p.line(
            &[
                (ax + angle.sin() * 5., ay - angle.cos() * 5.),
                (ax, ay),
                (ax + angle.cos() * 5., ay + angle.sin() * 5.),
            ],
            1.7,
            c,
        );
        for (id, r, items) in [(SHAPE, shapes, &SHAPES), (SPEED, speeds, &SPEEDS)] {
            let first = if id == SHAPE { OPTIONS } else { OPTIONS + 10 };
            ui.dropdown_menu(p, first, r, items, self.choice(id), self.menu == Some(id));
        }
    }
}
