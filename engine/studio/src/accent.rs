//! Portable color controls paired with a studio-only pixel illustration.
use super::*;
use FontStyle::*;
mod bottle;
pub const OPEN: Id = 37;
pub const CATALOG: Id = 357;
const MOON: Id = 358;
const LIGHTS: Id = 359;
pub const PRESETS: Id = 360;
pub const SLIDERS: Id = 350;
pub const HEX: Id = 353;
pub const EXPORT: Id = 354;
pub const REMIX: Id = 355;
pub const BROWSE: Id = 356;
pub const VIAL: Glyph = Glyph::Vial;
pub struct Accent {
    pub(super) moon: f32,
    pub(super) lit: bool,
    pub visible: bool,
    pub(super) back_to_theme: bool,
    pub picker: ColorPicker,
    pub field: TextField,
    last_text: String,
    age: f32,
    response_demo: bool,
    tilt: Motion,
    last_ink: Ink,
    source: Ink,
}
impl Default for Accent {
    fn default() -> Self {
        let picker = ColorPicker::new(PALETTE[0].1);
        Self {
            visible: false,
            moon: 64.,
            lit: true,
            back_to_theme: false,
            picker,
            field: TextField::new(&picker.hex(), 12),
            last_text: picker.hex(),
            age: 0.,
            response_demo: false,
            tilt: Motion::default(),
            last_ink: picker.rgb(),
            source: picker.rgb(),
        }
    }
}
impl Accent {
    /// Replay the selected springs without remixing the current color.
    pub fn preview_response(&mut self) {
        self.source = self.picker.rgb();
        self.last_ink = self.source;
        self.response_demo = true;
        self.age = 0.;
    }
    fn reflect(&mut self) {
        self.response_demo = false;
        self.last_text = self.picker.hex();
        self.field = TextField::new(&self.last_text, 12);
        self.age = 0.;
    }
    fn stir(&mut self, delta: f32) {
        self.response_demo = false;
        self.tilt.value = (self.tilt.value + delta).clamp(-1., 1.);
        self.age = 0.;
    }
    fn vial(&mut self, ui: &mut Controls, p: &mut Canvas, well: Rect, extra: f32, dt: f32) -> f32 {
        let t = ui.theme;
        let art = rect(well.x, well.y, well.w, well.h + extra);
        ui.register(REMIX, art, "Remix hue", Role::Button);
        let hover = ui.hover_amount(REMIX);
        let press = ui.animate(
            REMIX,
            2,
            ui.pressed(REMIX) as u8 as f32,
            Spring::new(700., 41.),
        );
        let ink = self.picker.rgb();
        if self.last_ink != ink {
            self.source = self.last_ink;
            self.last_ink = ink;
        }
        if self.age > 0.38 {
            self.source = ink;
        }
        self.age = if ui.playful() { self.age + dt } else { 3. };
        self.response_demo &= self.age < 1.08;
        ui.moving |= self
            .tilt
            .advance(0., Spring::new(125., 12.), dt, !ui.playful())
            || self.age < 1.08;
        bottle::paint(
            p,
            well.shift(0., press * 3.),
            t,
            (self.source, ink),
            bottle::Gesture {
                age: self.age,
                tilt: self.tilt.value,
                hover: if ui.playful() { hover } else { 0. },
                hop: if self.response_demo {
                    bottle::hop(ui.feel, self.age)
                } else {
                    0.
                },
            },
        );
        hover
    }
    pub(super) fn bottle(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout, dt: f32) {
        self.vial(ui, p, rect(0., 0., l.width, l.height), 0., dt);
    }
    pub(super) fn shore(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout, dt: f32) {
        let t = ui.theme;
        let w = l.width;
        let stacked = w < 675.;
        let mid = l.height * 0.5;
        let y = if stacked { 36. } else { mid };
        let track = if stacked {
            w.min(380.) - 66.
        } else {
            w * 0.36 - 58.
        };
        let x = if stacked {
            (w - track + 42.) * 0.5
        } else {
            49.
        };
        p.glyph(Glyph::Moon, x - 31., y, 28., t.accent);
        p.text("Moon height", x, y - 14., 16., Body, t.ink);
        p.text(
            &format!("{}%", self.moon.round() as i32),
            x + track - 40.,
            y - 14.,
            16.,
            Body,
            t.ink,
        );
        ui.precise_slider(
            p,
            MOON,
            rect(x, y - 5., track, 40.),
            "Moon height",
            (0., 100.),
            self.moon,
        );
        let y = if stacked { 98. } else { mid };
        let x = if stacked { w * 0.5 - 106. } else { w * 0.387 };
        p.glyph(
            Glyph::Cabin,
            x + 14.,
            y,
            32.,
            if self.lit { 0xffce98 } else { t.accent },
        );
        ui.toggle(
            p,
            LIGHTS,
            rect(
                x + 43.,
                y - 24.,
                if stacked {
                    171.
                } else {
                    (w * 0.2).clamp(151., 181.)
                },
                48.,
            ),
            "Cabin lights",
            self.lit,
        );
        let y = if stacked { 158. } else { mid };
        let size = if stacked { 234. } else { (w * 0.285).min(264.) };
        let x = if stacked {
            (w - size) * 0.5
        } else {
            w * 0.85 - size * 0.5
        };
        self.vial(ui, p, rect(x, y - 32., 60., 64.), 0., dt);
        let colors = PALETTE.map(|(name, d, light)| (name, if t.dark() { d } else { light }));
        let picked = colors
            .iter()
            .position(|v| v.1 == self.picker.rgb())
            .unwrap_or(colors.len());
        ui.swatches(
            p,
            PRESETS,
            rect(x + 64., y - 22., size - 64., 44.),
            &colors[..4],
            picked,
        );
    }
    pub(super) fn preview(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout, dt: f32) {
        let t = ui.theme;
        let size = (l.height - 44.).min(180.);
        self.vial(ui, p, rect(l.left, 0., l.inner, size), 0., dt);
        let colors = PALETTE.map(|(name, d, light)| (name, if t.dark() { d } else { light }));
        let picked = colors
            .iter()
            .position(|v| v.1 == self.picker.rgb())
            .unwrap_or(colors.len());
        let w = l.inner.min(272.);
        ui.swatches(
            p,
            PRESETS,
            rect((l.width - w) / 2., size - 4., w, 44.),
            &colors,
            picked,
        );
    }
    pub(super) fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        notice: Option<(Id, bool, f32)>,
        dt: f32,
    ) {
        let t = ui.theme;
        let small = l.mobile;
        let x = l.left;
        let width = l.inner;
        let w = if small { width } else { width * 0.46 };
        let col = x + width - w;
        let extra = if small {
            ((l.height - 844.) * 0.52)
                .clamp(0., 172.)
                .min((width - 240.).max(0.))
        } else {
            0.
        };
        let top = if small {
            101. + (l.height - 792. - extra) * 0.40
        } else {
            145. + (l.height - 662.) * 0.46
        };
        let size = if small {
            (w * 0.115).min(40.)
        } else {
            (w * 0.126).min(54.)
        };
        let end = p.text("Accent mixer", col, top, size, Display, t.ink);
        p.round(
            rect(
                end + size * 0.12,
                top + size * 0.19,
                size * 0.16,
                size * 0.16,
            ),
            0.7,
            t.accent,
        );

        let well = if small {
            rect(x, top + 28., width, 204. + extra)
        } else {
            rect(x, top - 5., width * 0.48, 402.)
        };
        let hover = self.vial(ui, p, well, 40., dt);
        let remix_y = well.bottom() + 15.;
        let c = mix(t.secondary, t.accent, hover);
        p.glyph(focus::RESET_ICON, well.cx() - 32., remix_y, 18., c);
        p.text("Remix", well.cx() - 12., remix_y, 16., Label, c);

        let y = top + if small { 285. + extra } else { 62. };
        let copy_width = if w < 304. { 104. } else { 131. };
        let field = rect(col, y, w - copy_width - 12., 50.);
        ui.text_input(
            p,
            HEX,
            field,
            Item::new("Hex color", VIAL),
            &mut self.field,
            false,
        );
        let (label, glyph) = match notice {
            Some((EXPORT, true, _)) => ("Copied", Glyph::Done),
            Some((EXPORT, false, a)) if a > 0. => ("Retry", Glyph::Copy),
            _ => ("Copy hex", Glyph::Copy),
        };
        let invalid = ColorPicker::parse_hex(self.field.value()).is_none();
        let copy = rect(col + w - copy_width, y, copy_width, 50.);
        if invalid {
            p.center("Invalid hex", copy, 15., Label, t.secondary);
        } else {
            ui.action_button(p, EXPORT, copy, Item::new(label, glyph), true, None);
        }
        let colors = PALETTE.map(|(name, d, l)| (name, if t.dark() { d } else { l }));
        let picked = colors
            .iter()
            .position(|v| v.1 == self.picker.rgb())
            .unwrap_or(colors.len());
        ui.swatches(p, PRESETS, rect(col, y + 69., w, 44.), &colors, picked);
        let start = y + if small { 132. } else { 143. };
        let height = if small { 217. } else { 246. };
        ui.color_sliders(p, SLIDERS, rect(col, start, w, height), &self.picker);
        let bottom = start + height + 23.;
        let text = if invalid {
            "Use 3 or 6 hex digits".to_string()
        } else if ColorPicker::parse_hex(self.field.value()) != Some(self.picker.rgb()) {
            "Enter to apply".to_string()
        } else if t.accent != self.picker.rgb() {
            format!("UI tint  #{:06X}", t.accent)
        } else {
            format!("{:.1}:1 contrast", contrast(t.accent, t.paper))
        };
        p.text(
            &text,
            col,
            bottom,
            if w < 310. { 13. } else { 15. },
            Body,
            t.secondary,
        );
        let a = rect(col + w - 105., bottom - 21., 105., 42.);
        ui.register(
            BROWSE,
            a,
            if self.back_to_theme {
                "Theme studio"
            } else {
                "View controls"
            },
            Role::Button,
        );
        let c = mix(t.ink, t.accent, ui.hover_amount(BROWSE));
        let label = if self.back_to_theme {
            if w < 310. {
                "Theme"
            } else {
                "Theme studio"
            }
        } else if w < 310. {
            "Library"
        } else {
            "View controls"
        };
        p.text(
            label,
            a.right() - 18. - p.width(label, 15., Label),
            bottom,
            15.,
            Label,
            c,
        );
        let x = a.right() - 3.;
        p.line(
            &[(x - 5., bottom - 5.), (x, bottom), (x - 5., bottom + 5.)],
            1.7,
            c,
        );
    }
}
impl Studio {
    /// Set a custom sRGB seed in any studio view, retaining its exact value for export.
    pub fn set_ink(&mut self, ink: Ink) {
        self.custom = Some(ink & 0xffffff);
        self.dirty = true;
        if self.components.accent.visible {
            self.sync_accent()
        }
    }
    pub fn show_accent(&mut self) {
        self.components.accent.back_to_theme = self.designer.visible;
        self.change_view(false, false, false, false);
        self.ui.cancel();
        self.ui.focus = None;
        self.ui.hover = None;
        self.picker = false;
        self.playing = false;
        self.dirty = true;
        self.scroll = Some(0.);
        self.notice = None;
        self.components.accent.visible = true;
        self.sync_accent();
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }
    fn selected_ink(&self) -> Ink {
        let (_, d, l) = PALETTE[self.color];
        self.custom.unwrap_or(if self.light { l } else { d })
    }
    pub(super) fn sync_accent(&mut self) {
        let ink = self.selected_ink();
        let a = &mut self.components.accent;
        a.picker.set_rgb(ink);
        a.reflect();
    }
    pub(super) fn choose_preset(&mut self, i: usize) {
        self.custom = None;
        self.color = i;
        self.picker = false;
        self.dirty = true;
        if self.components.accent.visible {
            self.sync_accent();
            self.notice = None;
        }
    }
    pub(super) fn read_hex(&mut self, commit: bool) {
        let a = &mut self.components.accent;
        if !a.visible || a.field.is_composing() || (!commit && a.field.value() == a.last_text) {
            return;
        }
        self.notice = None;
        a.last_text = a.field.value().into();
        if let Some(ink) = ColorPicker::parse_hex(&a.last_text) {
            if commit || a.last_text.trim().trim_start_matches('#').len() == 6 {
                if a.picker.rgb() != ink {
                    a.picker.set_rgb(ink);
                    a.stir(0.9);
                    self.custom = Some(ink);
                    self.dirty = true;
                }
                if commit {
                    a.reflect()
                }
            }
        }
    }
    pub(super) fn accent_action(&mut self, action: Action) -> bool {
        if matches!(action, Action::Activate(EXPORT | BROWSE | HOME)) {
            self.read_hex(true);
        }
        let a = &mut self.components.accent;
        let old = a.picker.hsl();
        match action {
            Action::Set(MOON, v) => {
                a.moon = v.clamp(0., 100.);
                return true;
            }
            Action::Activate(LIGHTS) => {
                a.lit = !a.lit;
                return true;
            }
            Action::Activate(BROWSE) if a.back_to_theme && !self.designer.visible => {
                self.show_designer();
                return true;
            }
            Action::Activate(HOME | BROWSE) => {
                self.show_library(4);
                return true;
            }
            Action::Activate(EXPORT) => {
                if ColorPicker::parse_hex(a.field.value()).is_some() {
                    self.copy = Some(a.picker.hex());
                    self.notice = Some((EXPORT, false, 0.));
                }
                return true;
            }
            Action::Activate(id @ 360..=366) => {
                self.choose_preset((id - PRESETS) as usize);
                return true;
            }
            Action::Activate(REMIX) => {
                for (i, v) in [
                    (0, (old[0] + 137.508) % 360.),
                    (1, old[1].max(64.)),
                    (2, old[2].clamp(45., 78.)),
                ] {
                    a.picker.apply(SLIDERS, Action::Set(SLIDERS + i, v));
                }
                a.stir(1.);
            }
            Action::Set(id, v) if a.picker.apply(SLIDERS, action) => {
                let j = (id - SLIDERS) as usize;
                a.stir((v - old[j]) * 0.035);
                if let Some(Hit {
                    role: Role::Slider { value, .. },
                    ..
                }) = self.ui.hits.iter_mut().find(|h| h.id == id)
                {
                    *value = a.picker.hsl()[j].round();
                }
            }
            _ => return false,
        }
        a.reflect();
        self.custom = Some(a.picker.rgb());
        self.dirty = true;
        self.notice = None;
        true
    }
}
