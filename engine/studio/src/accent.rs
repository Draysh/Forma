//! Portable color controls and a refractive dock over the selected hue.
use super::*;
use FontStyle::*;
mod horizon;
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
/// Keep the existing public name used by command and catalog links.
pub const VIAL: Glyph = Glyph::Swatches;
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
        }
    }
}
impl Accent {
    /// Replay the selected springs without remixing the current color.
    pub fn preview_response(&mut self) {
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
    fn response(&mut self, ui: &mut Controls, dt: f32) -> f32 {
        let over = ui.hover_amount(REMIX);
        let press = ui.animate(REMIX, 2, ui.pressed(REMIX) as u8 as f32, ui.feel.release);
        ui.moving |= self
            .tilt
            .advance(0., Spring::new(150., 20.), dt, !ui.playful());
        if !ui.playful() {
            self.age = 1.;
            self.response_demo = false;
            return 0.;
        }
        let mut shift = over * 0.32 - press + self.tilt.value;
        if self.response_demo {
            self.age += dt;
            self.response_demo = self.age < 0.86;
            if self.response_demo {
                let down = ui.feel.contact.sample(self.age * 0.55);
                let up = ui.feel.release.sample((self.age - 0.10).max(0.) * 0.55);
                shift -= down - up;
                ui.moving = true;
            }
        }
        shift
    }

    fn landscape(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        r: Rect,
        edit: bool,
        dt: f32,
    ) -> Rect {
        let t = ui.theme;
        let inset = if r.w < 360. { 10. } else { 16. };
        let dock = rect(r.x + inset, r.bottom() - inset - 70., r.w - 2. * inset, 70.);
        // The dock is independently editable in Studio. In a website tile
        // the whole image is a single button with the same remix action.
        let hit = if edit {
            rect(r.x, r.y, r.w, dock.y - r.y - 6.)
        } else {
            r
        };
        ui.register(REMIX, hit, "Remix hue", Role::Button);
        let shift = self.response(ui, dt);
        horizon::paint(p, r, self.picker.rgb(), shift);
        if edit {
            let y = r.y + 30.;
            ui.animated_glyph(p, REMIX, focus::RESET_ICON, r.x + 28., y, 17., 0xffffff);
            p.text("Remix", r.x + 47., y, 15., Label, 0xffffff);
        }
        if r.h >= 128. && r.w >= 200. {
            p.artwork_surface(dock, t.design.radius(19.), t.well, t);
            if !edit {
                self.sample(p, dock.x + 34., dock.cy(), 30.);
                p.text(
                    &self.picker.hex(),
                    dock.x + 62.,
                    dock.cy(),
                    16.,
                    Label,
                    t.ink,
                );
                let x = dock.right() - if dock.w > 245. { 92. } else { 32. };
                ui.animated_glyph(p, REMIX, focus::RESET_ICON, x, dock.cy(), 18., t.ink);
                if dock.w > 245. {
                    p.text("Remix", x + 19., dock.cy(), 16., Label, t.ink);
                }
            }
        }
        dock
    }

    fn sample(&self, p: &mut Canvas, x: f32, y: f32, size: f32) {
        let ink = self.picker.rgb();
        let chip = rect(x - size * 0.5, y - size * 0.5, size, size);
        let edge = if contrast(ink, 0xffffff) >= 3. {
            0xffffff
        } else {
            0x16161b
        };
        p.round(chip, size * 0.29, ink);
        p.ring(chip, size * 0.29, 1.25, edge);
    }

    pub(super) fn mixer(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout, dt: f32) {
        use std::f32::consts::TAU;
        let t = ui.theme;
        let hit = rect(4., 4., l.width - 8., l.height - 8.);
        let hex = self.picker.hex();
        ui.register(REMIX, hit, "Remix hue", Role::Button);
        ui.describe(REMIX, hex.clone());
        let shift = self.response(ui, dt).clamp(-1., 1.);
        let radius = ((l.height - 60.) * 0.49).min(l.width * 0.46);
        let y = (l.height - 50.) * 0.5;
        // Nested lobes share one spring. Twist the inner folds further than
        // the silhouette and keep the label and the hit target stationary.
        let mut points = [(0., 0.); 145];
        for i in 0..44 {
            let u = i as f32 / 43.;
            let twist = u * (1.45 + shift * 0.64) + shift * 0.16;
            for (j, point) in points.iter_mut().enumerate() {
                let a = TAU * j as f32 / 144.;
                let fold = (5. * a + twist * 5.).cos() * 0.13 + (3. * a - twist * 2.).sin() * 0.07;
                let r = radius * (0.84 - 0.64 * u) * (1. + fold) * (1. + 0.065 * shift);
                *point = (hit.cx() + r * a.cos(), y + r * a.sin());
            }
            let sheen = (u * 10. - shift).cos().powi(8);
            p.line(
                &points,
                1.35,
                mix(mix(t.paper, t.accent, 0.88 - 0.56 * u), t.ink, 0.24 * sheen),
            );
        }
        let baseline = l.height - 27.;
        p.text(&hex, hit.cx() - 101., baseline, 16., Label, t.ink);
        ui.animated_glyph(
            p,
            REMIX,
            focus::RESET_ICON,
            hit.cx() + 32.,
            baseline,
            18.,
            t.accent,
        );
        p.text("Remix", hit.cx() + 50., baseline, 16., Label, t.ink);
    }
    pub(super) fn shore(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout, dt: f32) {
        let t = ui.theme;
        let w = l.width;
        let stacked = w < 568.;
        let mid = l.height * 0.5;
        let y = if stacked { mid - 32. } else { mid };
        let x = if stacked {
            (w - w.min(360.)) * 0.5 + 44.
        } else {
            42.
        };
        let track = if stacked { w.min(360.) - 58. } else { w - 386. };
        p.glyph(Glyph::Moon, x - 27., y, 23., t.accent);
        p.text("Moon height", x, y - 14., 16., Body, t.ink);
        let value = format!("{}%", self.moon.round() as i32);
        p.text(
            &value,
            x + track - p.width(&value, 15., Label),
            y - 14.,
            15.,
            Label,
            t.secondary,
        );
        ui.precise_slider(
            p,
            MOON,
            rect(x, y - 5., track, 40.),
            "Moon height",
            (0., 100.),
            self.moon,
        );
        let y = if stacked { mid + 32. } else { mid };
        let x = if stacked {
            (w - w.min(360.)) * 0.5 + 8.
        } else {
            w - 302.
        };
        let width = if stacked {
            (w - 142.).clamp(112., 160.)
        } else {
            158.
        };
        ui.toggle(
            p,
            LIGHTS,
            rect(x, y - 24., width, 48.),
            "Rim light",
            self.lit,
        );
        let end = if stacked {
            w - (w - w.min(360.)) * 0.5
        } else {
            w
        };
        let hit = rect(end - 118., y - 22., 116., 44.);
        ui.register(REMIX, hit, "Remix hue", Role::Button);
        let shift = self.response(ui, dt);
        p.dot(hit.x + 20., y, 14. + shift, mix(t.paper, t.ink, 0.12));
        ui.animated_glyph(p, REMIX, focus::RESET_ICON, hit.x + 20., y, 16., t.ink);
        p.text("Remix", hit.x + 45., y, 16., Body, t.ink);
    }
    pub(super) fn preview(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout, dt: f32) {
        let t = ui.theme;
        let size = (l.height - 44.).min(180.);
        self.landscape(ui, p, rect(l.left, 0., l.inner, size - 6.), false, dt);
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
        let w = if small { width } else { width * 0.40 };
        let col = x + width - w;
        let extra = if small {
            (l.height - 808.).clamp(0., 138.)
        } else {
            0.
        };
        let top = if small {
            108. + (l.height - 808. - extra) * 0.42
        } else {
            144. + (l.height - 680.) * 0.46
        };
        let size = (w * 0.12).min(if small { 40. } else { 47. });
        let end = p.text("Accent mixer", col, top, size, Display, t.ink);
        p.dot(
            end + size * 0.145,
            top + size * 0.26,
            size * 0.083,
            t.accent,
        );

        let well = if small {
            rect(x, top + 34., width, 294. + extra)
        } else {
            rect(x, top - 26., width * 0.54, 444.)
        };
        let dock = self.landscape(ui, p, well, true, dt);
        let buttons = dock.inset(12.);
        let icon_only = buttons.w < 294.;
        let copy_width = if icon_only { buttons.h } else { 122. };
        let show_rgb = buttons.w >= 444.;
        let field_width = if show_rgb {
            162.
        } else {
            buttons.w - copy_width - 8.
        };
        let field = rect(buttons.x, buttons.y, field_width, buttons.h);
        let copy = rect(
            buttons.right() - copy_width,
            buttons.y,
            copy_width,
            buttons.h,
        );
        // Keep the text directly on the lens at rest. The shared input
        // still updates its caret stops before the first pointer press.
        ui.theme.glass = false;
        ui.theme.liquid = false;
        ui.theme.edge = if t.dark() { t.well } else { t.face };
        ui.inline_input(
            p,
            HEX,
            field,
            Item::new("Hex color", Glyph::Square),
            &mut self.field,
        );
        self.sample(p, field.x + 25., field.cy(), 26.);
        if show_rgb {
            let [_, r, g, b] = self.picker.rgb().to_be_bytes();
            let readout = rect(field.right(), field.y, copy.x - field.right(), field.h);
            p.center(&format!("RGB   {r}  {g}  {b}"), readout, 14., Label, t.ink);
        }
        let (label, glyph) = match notice {
            Some((EXPORT, true, _)) => ("Copied", Glyph::Done),
            Some((EXPORT, false, a)) if a > 0. => ("Retry", Glyph::Copy),
            _ => ("Copy hex", Glyph::Copy),
        };
        let invalid = ColorPicker::parse_hex(self.field.value()).is_none();
        if invalid {
            p.center(
                if icon_only { "!" } else { "Invalid hex" },
                copy,
                15.,
                Label,
                t.ink,
            );
        } else if icon_only {
            let face = ui.keycap(p, EXPORT, copy, label, true, ui.feel.release);
            ui.animated_glyph(p, EXPORT, glyph, face.cx(), face.cy(), 19., t.on_accent());
        } else {
            ui.action_button(p, EXPORT, copy, Item::new(label, glyph), true, None);
        }
        ui.theme = t;
        let y = if small {
            well.bottom() + 18.
        } else {
            top + 49.
        };
        let colors = PALETTE.map(|(name, d, l)| (name, if t.dark() { d } else { l }));
        let picked = colors
            .iter()
            .position(|v| v.1 == self.picker.rgb())
            .unwrap_or(colors.len());
        ui.swatches(p, PRESETS, rect(col, y, w, 44.), &colors, picked);
        let start = y + if small { 66. } else { 86. };
        let height = if small { 213. } else { 246. };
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
            Action::Activate(id) if (PRESETS..PRESETS + PALETTE.len() as Id).contains(&id) => {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_keeps_the_selected_rgb_and_independent_targets() {
        let mut s = Studio::default();
        s.show_accent();
        s.set_liquid(true);
        for (width, height, scale, ink) in [
            (300., 808., 1.25, 0x001122),
            (390., 844., 1., 0xff1744),
            (1080., 720., 1., 0xfefeff),
        ] {
            s.set_ink(ink);
            s.resize_viewport(width, height, scale);
            s.render(2.);
            let field = s.ui.hit(HEX).unwrap().rect;
            let remix = s.ui.hit(REMIX).unwrap().rect;
            let copy = s.ui.hit(EXPORT).unwrap().rect;
            assert!(remix.bottom() < field.y && field.right() < copy.x);
            let x = ((field.x + 25.) * scale) as u32;
            let y = (field.cy() * scale) as u32;
            let pixel = s.image.pixel(x, y).unwrap();
            let [_, r, g, b] = ink.to_be_bytes();
            assert_eq!(
                [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()],
                [r, g, b, 255]
            );
            let stop = s.components.accent.field.caret_stops()[4];
            for phase in [1, 2] {
                s.pointer(phase, field.x + stop, field.cy());
            }
            assert_eq!(s.ui.focus, Some(HEX));
            assert_eq!(s.components.accent.field.selection(), (4, 4));
            s.ui.focus = None;
            s.apply(Action::Activate(EXPORT));
            assert_eq!(s.copy.take(), Some(format!("#{ink:06X}")));
        }
        let last = PRESETS + PALETTE.len() as Id - 1;
        s.apply(Action::Activate(last));
        s.render(2.);
        assert_eq!(s.components.accent.picker.rgb(), PALETTE.last().unwrap().1);
        assert!(matches!(s.ui.hit(last).unwrap().role, Role::Choice(true)));
    }
}
