//! A small motion preset built entirely from reusable controls.
use super::*;
use std::f32::consts::TAU;
use FontStyle::*;

mod editor;

const PREVIEW_DURATION: f32 = 0.76;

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
pub const PREVIEW: Id = 212;
/// Retained for hosts that already target the optional effects preview.
pub const PET: Id = PREVIEW;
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
    pub moonrise: moonrise::Moonrise,
    pub gallery_filter: TextField,
    pub file_filter: TextField,
    pub postcards: postcards::Postcards,
    pub accent: accent::Accent,
    pub launcher: Option<commands::Launcher>,
    pub library: library::Library,
    preview_age: f32,
    preview_offset: f32,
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
            moonrise: Default::default(),
            gallery_filter: TextField::new("", 48),
            file_filter: TextField::new("", 48),
            postcards: Default::default(),
            accent: accent::Accent::default(),
            launcher: None,
            library: library::Library::default(),
            preview_age: 1.,
            preview_offset: 0.,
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
        if id == moonrise::NAME && self.moonrise.visible {
            return Some(&mut self.moonrise.name);
        }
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
            Action::Activate(START) => {
                // Pick playback up at the visible sample if a preview is interrupted.
                if self.preview_offset != 0. {
                    self.phase = (self.phase + self.preview_offset) % 1.;
                    self.preview_offset = 0.;
                    self.preview_age = 1.;
                }
                self.running = !self.running;
            }
            Action::Activate(LOVE) => self.favorite = !self.favorite,
            Action::Activate(PREVIEW) if self.preview_offset == 0. => self.preview_age = 0.,
            Action::Activate(RESTORE) => {
                *self = Self {
                    visible: true,
                    moonrise: std::mem::take(&mut self.moonrise),
                    library: std::mem::take(&mut self.library),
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
                if self.preview_offset == 0. {
                    self.preview_age = 0.;
                }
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
        self.preview_age = (self.preview_age + dt).min(1.);
        if self.running {
            self.phase = (self.phase + dt * [0.22, 0.52, 1.05][self.speed]) % 1.;
        }
    }
    fn wave(&mut self, p: &mut Canvas, ui: &mut Controls, r: Rect) {
        let t = ui.theme;
        let targets = self.flags.map(|b| if b { 1. } else { 0. });
        let [mirror, fade, trail] = [0, 1, 2].map(|i| {
            ui.animate(CHECK + i as u32, 7, targets[i], Spring::new(230., 26.))
                .clamp(0., 1.)
        });
        if ui.moonrise() {
            self.editor_wave(p, ui, r, mirror, fade, trail);
            return;
        }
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
                        side * 0.5,
                        mix(t.paper, c, 0.57 * mirror),
                    );
                }
                p.round(
                    rect(x - side / 2., r.cy() + dy - side / 2., side, side),
                    side * 0.5,
                    c,
                );
            }
        }
    }
    /// Trace the preset as connected strokes. Mirroring and delayed copies
    /// share exactly the same samples as the foreground, including the
    /// discontinuities of a square wave.
    fn editor_wave(
        &mut self,
        p: &mut Canvas,
        ui: &mut Controls,
        r: Rect,
        mirror: f32,
        fade: f32,
        trail: f32,
    ) {
        let t = ui.theme;
        // Interpolate the three weights independently. A change from sine to
        // square should not pass through the triangle preset.
        let weights = [0, 1, 2].map(|i| {
            ui.animate(
                SHAPE,
                8 + i,
                u8::from(self.shape == i as usize) as f32,
                Spring::new(280., 34.),
            )
            .clamp(0., 1.)
        });
        // Preview a single cycle and land on the exact paused phase.
        // Never disturb continuous playback or force motion when reduced.
        self.preview_offset = if !self.running && !ui.reduced && self.preview_age < PREVIEW_DURATION
        {
            let f = self.preview_age / PREVIEW_DURATION;
            f * f * (3. - 2. * f)
        } else {
            0.
        };
        Self::trace(
            p,
            t,
            r,
            weights,
            [mirror, fade, trail],
            self.phase + self.preview_offset,
            self.amplitude,
        );
    }

    fn trace(
        p: &mut Canvas,
        t: Theme,
        r: Rect,
        weights: [f32; 3],
        [mirror, fade, trail]: [f32; 3],
        phase: f32,
        amplitude: f32,
    ) {
        let height = (r.h * 0.5 - 2.) * amplitude / 100.;
        let cycles = if r.w < 300. { 1.65 } else { 2.25 };
        let count = (r.w / 1.5).ceil() as usize;
        let mut line = Vec::with_capacity(count + 8);
        let mut reflected = Vec::new();
        for layer in (0..=2).rev() {
            if layer > 0 && trail < 0.01 {
                continue;
            }
            line.clear();
            let phase = phase - layer as f32 * 0.04;
            let strength = if layer == 0 {
                1.
            } else {
                trail * 0.47 / layer as f32
            };
            let mut last = 0.;
            for i in 0..=count {
                let u = i as f32 / count as f32;
                let x = r.x + r.w * u;
                let envelope = (std::f32::consts::PI * u).sin().max(0.).powf(1.6);
                let gain = height * (1. - fade * (1. - envelope));
                let sine = (((u - 0.5) * cycles - phase) * TAU).cos();
                let square = sine.signum();
                let smooth = weights[0] * sine + weights[1] * sine.asin() * 4. / TAU;
                if i > 0 && weights[2] > 0. && square != last {
                    line.push((x, r.cy() - gain * (smooth + weights[2] * last)));
                }
                line.push((x, r.cy() - gain * (smooth + weights[2] * square)));
                last = square;
            }
            if mirror > 0.01 {
                reflected.clear();
                reflected.extend(
                    line.iter()
                        .map(|&(x, y)| (x, r.cy() + (r.cy() - y) * mirror)),
                );
                p.line(
                    &reflected,
                    1.3,
                    mix(t.paper, t.accent, strength * 0.65 * mirror),
                );
            }
            let width = if layer > 0 {
                1.1
            } else if r.w > 150. {
                2.35
            } else {
                1.85
            };
            p.line(&line, width, mix(t.paper, t.accent, strength));
        }
    }

    // One sweep shows the current effects without changing the preset or
    // starting continuous playback. Keep the hit rectangle fixed throughout.
    fn effect_progress(&mut self, ui: &mut Controls) -> f32 {
        if ui.reduced {
            self.preview_age = 1.;
        }
        let progress = (self.preview_age / PREVIEW_DURATION).min(1.);
        ui.moving |= progress < 1.;
        progress
    }
    fn preview(&mut self, ui: &mut Controls, p: &mut Canvas, r: Rect) -> (Rect, f32) {
        let progress = self.effect_progress(ui);
        let w = r.w.min(96.);
        let face = ui.keycap(
            p,
            PREVIEW,
            rect(r.cx() - w / 2., r.cy() - 24., w, 48.),
            "Preview effects",
            false,
            ui.feel.release,
        );
        (face, progress)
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
        let t = ui.theme;
        let (face, progress) = self.preview(ui, p, rect(right + w - space, top, space, 136.));
        if ui.moonrise() {
            let width = face.w * 0.61;
            Self::trace(
                p,
                t,
                rect(face.cx() - width / 2., face.cy() - 13., width, 26.),
                [0, 1, 2].map(|i| u8::from(self.shape == i) as f32),
                self.flags.map(|on| u8::from(on) as f32),
                progress,
                100.,
            );
            return;
        }
        let step = (face.w / 14.).min(5.);
        let sweep = progress * 3.2 - 1.6;
        for i in -5..=5 {
            let f = i as f32 / 5.;
            let wave = (f * TAU - progress * TAU).cos();
            let envelope = if self.flags[1] {
                1. - 0.8 * f.abs()
            } else {
                1.
            };
            let peak = 2. + (wave + 1.) * 4.5 * envelope;
            let x = face.cx() + i as f32 * step;
            let bottom = if self.flags[0] {
                face.cy() + peak
            } else {
                face.cy() + 4.
            };
            let top = face.cy() - peak;
            let front = (f - sweep).abs();
            let trail = if self.flags[2] && f < sweep {
                0.55
            } else {
                0.32
            };
            let ink = mix(t.accent, t.ink, (1. - front / trail).max(0.));
            p.round(rect(x - 1.3, top, 2.6, bottom - top), 1.3, ink);
        }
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
        for (i, label) in ["Show stars", "Show reflection"].iter().enumerate() {
            ui.checkbox(
                p,
                CHECK + i as Id,
                rect(left, y + 44. * i as f32, w - space, 44.),
                label,
                self.flags[i],
            );
        }
        let t = ui.theme;
        let (face, progress) = self.preview(ui, p, rect(left + w - space, 0., space, l.height));
        let lift = progress * (1. - progress) * 4.;
        let (x, y) = (face.cx(), face.cy());
        p.glyph(Glyph::Moon, x, y - 3. - lift * 3., 20., t.accent);
        if self.flags[0] {
            for (dx, dy) in [(-18., -1.), (14., -10.), (20., 2.)] {
                p.dot(x + dx, y + dy - lift * 4., 1.4, t.ink);
            }
        }
        if self.flags[1] {
            for (dy, width) in [(8., 21.), (12., 12.)] {
                let w = width + lift * 6.;
                p.round(rect(x - w / 2., y + dy, w, 1.6), 0.8, t.accent);
            }
        }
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
        if ui.moonrise() {
            let h = if small { 45. } else { 76. };
            let text = self.name.value().trim();
            moonrise::serif::title(
                p,
                rect(x, top - h / 2., w, h),
                if text.is_empty() { "Moonrise" } else { text },
                t.accent,
            );
            let wave = if small {
                rect(x, top + 36., w, 62.)
            } else {
                rect(right, top - 54., w, 108.)
            };
            self.wave(p, ui, wave);
            self.editor(p, ui, l, notice);
            return;
        }
        let end = p.text("Balanced", x - 1., top, size, Display, t.ink);
        p.round(
            rect(
                end + size * 0.14,
                top + size * 0.18,
                size * 0.16,
                size * 0.16,
            ),
            size * 0.08,
            t.accent,
        );
        let wave_x = if small { end + size * 0.7 } else { right };
        let height = if small { 64. } else { 108. };
        self.wave(
            p,
            ui,
            rect(wave_x, top - height / 2., x + l.inner - wave_x, height),
        );
        let (by, stride) = if small { (190., 222.) } else { (275., 237.) };
        let ty = if small { by + stride } else { by };
        let dy = ty + stride;
        let cy = if small { dy + stride } else { dy };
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
        self.play(p, ui, rect(x, by + 34., width, h));
        self.copy_button(
            p,
            ui,
            rect(x + width + gap, by + 34., w - width - h - 2. * gap, h),
            notice,
            w < 330.,
        );
        self.favorite_button(p, ui, rect(x + w - h, by + 34., h, h));
        self.amplitude(p, ui, x, by + 121., w);
        heading(p, right, ty, "Text inputs");
        self.details(
            p,
            ui,
            rect(right, ty + 34., w, 50.),
            rect(right, ty + 99., w, 50.),
        );
        heading(p, x, dy, "Dropdowns");
        let shapes = rect(x, dy + 34., w, 50.);
        let speeds = rect(x, dy + 99., w, 50.);
        self.selectors(p, ui, shapes, speeds);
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
        Self::reset(p, ui, b);
        self.menus(p, ui, shapes, speeds);
    }

    fn play(&self, p: &mut Canvas, ui: &mut Controls, r: Rect) {
        let start = if self.running {
            Item::new("Pause", Glyph::Pause)
        } else {
            Item::new("Play", Glyph::Play)
        };
        ui.action_button(p, START, r, start, !ui.couture(), None);
    }
    fn copy_button(
        &self,
        p: &mut Canvas,
        ui: &mut Controls,
        r: Rect,
        notice: Option<(Id, bool, f32)>,
        short: bool,
    ) {
        let saved = matches!(notice, Some((CLONE, true, _)));
        let label = match notice {
            Some((CLONE, false, age)) if age > 0. => "Retry",
            _ if short => "Copy",
            _ => "Copy preset",
        };
        let item = if saved {
            Item::new("Copied", Glyph::Done)
        } else {
            Item::new(label, Glyph::Copy)
        };
        ui.action_button(p, CLONE, r, item, ui.couture(), None);
    }
    fn favorite_button(&self, p: &mut Canvas, ui: &mut Controls, r: Rect) {
        ui.action_button(
            p,
            LOVE,
            r,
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
    }
    fn amplitude(&self, p: &mut Canvas, ui: &mut Controls, x: f32, y: f32, w: f32) {
        let t = ui.theme;
        if ui.couture() {
            Self::caption(p, x, y, "Amplitude", t.secondary);
            ui.couture_intensity(
                p,
                AMP,
                rect(x, y - 17., w, 80.),
                "Amplitude",
                self.amplitude,
            );
            return;
        }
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
            rect(
                x - 11.,
                y + if ui.moonrise() { 19. } else { 9. },
                w + 22.,
                44.,
            ),
            "Amplitude",
            (0., 100.),
            self.amplitude,
        );
    }
    fn details(&mut self, p: &mut Canvas, ui: &mut Controls, name: Rect, tag: Rect) {
        ui.text_input(
            p,
            NAME,
            name,
            Item::new("Preset name", Glyph::Pencil),
            &mut self.name,
            true,
        );
        ui.text_input(
            p,
            TAG,
            tag,
            Item::new("Add a tag", Glyph::Hash),
            &mut self.tag,
            false,
        );
    }
    fn selectors(&self, p: &mut Canvas, ui: &mut Controls, shapes: Rect, speeds: Rect) {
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
    }
    fn reset(p: &mut Canvas, ui: &mut Controls, b: Rect) {
        let t = ui.theme;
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
    }
    fn menus(&self, p: &mut Canvas, ui: &mut Controls, shapes: Rect, speeds: Rect) {
        for (id, r, items) in [(SHAPE, shapes, &SHAPES), (SPEED, speeds, &SPEEDS)] {
            let first = if id == SHAPE { OPTIONS } else { OPTIONS + 10 };
            ui.dropdown_menu(p, first, r, items, self.choice(id), self.menu == Some(id));
        }
    }
}

#[test]
fn narrow_moonrise_wave_responds_without_moving_targets() {
    let mut scene = Studio::default();
    scene.show_moonrise_library(0);
    scene.show_components();
    scene.set_os_reduce(true);
    for width in [300., 390.] {
        scene.resize_viewport(width, 720., 1.);
        scene.apply(Action::Set(AMP, 0.));
        scene.render(1.);
        let wave = |scene: &Studio| {
            let w = scene.image.width() as usize;
            scene.image.data()[149 * w * 4..211 * w * 4].to_vec()
        };
        let flat = wave(&scene);
        let hit = scene.ui.hit(AMP).unwrap().rect;
        scene.apply(Action::Set(AMP, 95.));
        scene.render(1.);
        assert_ne!(flat, wave(&scene));
        assert_eq!(hit, scene.ui.hit(AMP).unwrap().rect);
        let full = wave(&scene);
        scene.apply(Action::Activate(PREVIEW));
        scene.render(1.);
        assert_eq!(full, wave(&scene));
    }
}
