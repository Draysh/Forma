//! An editable theme and a small functional two-control preview.
use super::*;
use FontStyle::*;
pub const OPEN: Id = 370;
pub const MATERIAL: Id = 371;
pub const RESPONSE: Id = 374;
pub const EXPORT: Id = 377;
pub const LIGHTS: Id = 378;
pub const SKY: Id = 379;
pub const SCENE: Id = 380;
pub const MIX: Id = 381;
pub const ICON: Glyph = Glyph::Custom([
    0x038, 0x054, 0x092, 0x111, 0x0aa, 0x044, 0x0aa, 0x111, 0x0ee,
]);
pub struct Designer {
    pub visible: bool,
    pub system: bool,
    pub(crate) receiver: system::Receiver,
    lights: bool,
    sky: f32,
    age: f32,
    time: f32,
    puff: f32,
}
impl Default for Designer {
    fn default() -> Self {
        Self {
            visible: false,
            system: false,
            receiver: Default::default(),
            lights: true,
            sky: 72.,
            age: 0.,
            time: 0.,
            puff: 2.,
        }
    }
}
impl Studio {
    pub fn show_designer(&mut self) {
        self.show_accent();
        self.designer.visible = true;
        self.designer.system = false;
        self.designer.age = 0.;
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale);
        }
    }
    pub fn appearance(&self) -> Appearance {
        let material = self.ui.theme.material();
        let finish = self.ui.finish;
        if let Some(ink) = self.custom {
            Appearance::from_ink(ink, material, finish)
        } else {
            let (_, dark_accent, light_accent) = PALETTE[self.color];
            Appearance {
                dark_accent,
                light_accent,
                material,
                finish,
            }
        }
    }
    pub fn theme_source(&self) -> String {
        let a = self.appearance();
        let source = if let Some(seed) = self.custom {
            format!(
                "Appearance::from_ink(0x{seed:06X}, Material::{:?}, Finish::{:?})",
                a.material, a.finish
            )
        } else {
            format!("Appearance {{\n        dark_accent: 0x{:06X},\n        light_accent: 0x{:06X},\n        material: Material::{:?},\n        finish: Finish::{:?},\n    }}",a.dark_accent,a.light_accent,a.material,a.finish)
        };
        let d = self.ui.theme.design;
        let design=format!("Design {{\n        density: Density::{:?},\n        text: TypeSize::{:?},\n        corners: Corners::{:?},\n        optics: Optics::{:?},\n        playful: {},\n    }}",d.density,d.text,d.corners,d.optics,d.playful);
        format!("pub fn configure_forma(ui: &mut forma_engine::Controls) {{\n    use forma_engine::{{Appearance, Finish, Material, Design, Density, TypeSize, Corners, Optics}};\n    let theme = {source};\n    let light = {};\n    let design = {design};\n    design.apply(ui, theme, light);\n}}\n",self.light)
    }
    pub(super) fn design_action(&mut self, action: Action) -> bool {
        if self.system_action(action) {
            return true;
        }
        match action {
            Action::Activate(id @ 371..=373) => match id - MATERIAL {
                0 => self.set_glass(false),
                1 => self.set_liquid(false),
                _ => self.set_liquid(true),
            },
            Action::Activate(id @ 374..=376) => self
                .ui
                .finish_as(materials::FINISHES[(id - RESPONSE) as usize]),
            Action::Activate(LIGHTS | SCENE) => {
                self.designer.lights = !self.designer.lights;
                self.designer.puff = if self.designer.lights { 0. } else { 2. };
            }
            Action::Set(SKY, v) if v.is_finite() => {
                self.designer.sky = v.clamp(0., 100.).round();
                if let Some(Hit {
                    role: Role::Slider { value, .. },
                    ..
                }) = self.ui.hits.iter_mut().find(|h| h.id == SKY)
                {
                    *value = self.designer.sky
                }
            }
            Action::Activate(MIX) => {
                self.read_hex(true);
                self.show_accent();
                self.components.accent.back_to_theme = true;
                return true;
            }
            Action::Activate(EXPORT) => {
                self.read_hex(true);
                if ColorPicker::parse_hex(self.components.accent.field.value()).is_some() {
                    self.copy = Some(self.theme_source());
                    self.notice = Some((EXPORT, false, 0.));
                }
                return true;
            }
            _ => return false,
        }
        self.notice = None;
        self.designer.age = 0.;
        true
    }
}
impl Designer {
    pub fn height(width: f32) -> f32 {
        if width < 858. {
            (width - 44.).min(460.) * 2. / 3. * 0.82 + 650.
        } else {
            668.
        }
    }
    pub(super) fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        accent: &mut accent::Accent,
        notice: Option<(Id, bool, f32)>,
        dt: f32,
    ) {
        if self.system {
            return self.receiver.paint(ui, p, l, notice, dt);
        }
        let t = ui.theme;
        let small = l.mobile;
        let x = l.left;
        let width = l.inner;
        let w = if small { width } else { width * 0.41 };
        let col = x + width - w;
        let scene_w = if small { width } else { width * 0.50 };
        let h = scene_w * 2. / 3.;
        let extra = l.height - Self::height(l.width);
        let room = if small { (extra / 6.).min(15.) } else { 0. };
        let top = (extra - room * 4.) * 0.46 + if small { 98. } else { 144. };
        let size = if small {
            (w * 0.117).min(40.)
        } else {
            (w * 0.119).min(56.)
        };
        let size = size.min((w - 85.) / 6.55);
        let end = p.text("Theme studio", col, top, size, Display, t.ink);
        system::link(
            ui,
            p,
            system::OPEN,
            rect(col + w - 81., top - 20., 81., 40.),
            "System",
        );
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
        let y = if small {
            top + 39. + room
        } else {
            top + (441. - h - 51.) * 0.5
        };
        let scene = rect(x, y, scene_w, h);
        let inset = if small { (width * 0.045).min(18.) } else { 23. };
        let tray = rect(
            x + inset,
            scene.bottom() - h * 0.18,
            scene_w - 2. * inset,
            if small { 128. } else { 141. },
        );
        ui.register(
            SCENE,
            rect(x, y, scene_w, tray.y - y),
            "Toggle cabin lights",
            Role::Button,
        );
        let power = ui
            .animate(SCENE, 2, self.lights as u8 as f32, ui.feel.glide)
            .clamp(0., 1.);
        let sky = ui
            .animate(SCENE, 3, self.sky / 100., ui.feel.glide)
            .clamp(0., 1.);
        // Waking up the preview extends the water animation without rewinding it.
        if ui.reduced {
            self.age = 2.;
            self.puff = 2.;
        } else {
            let elapsed = dt.min(2. - self.age);
            self.time += elapsed;
            self.puff = (self.puff + elapsed).min(2.);
            self.age += elapsed;
        }
        ui.moving |= self.age < 2.;
        lake::cabin::draw(p, scene, t, sky, power, self.time, self.puff);
        p.surface(tray, t.design.radius(22.), t.well, t, Layer::Button);
        let pad = if small { 16. } else { 23. };
        let inside = tray.inset(pad);
        ui.toggle(
            p,
            LIGHTS,
            rect(inside.x, tray.y + 8., inside.w, 44.),
            "Cabin lights",
            self.lights,
        );
        let sy = tray.bottom() - 59.;
        p.text("Sky brightness", inside.x, sy, 15., Label, t.secondary);
        let v = format!("{}%", self.sky as u32);
        p.text(
            &v,
            inside.right() - p.width(&v, 15., Label),
            sy,
            15.,
            Label,
            t.ink,
        );
        ui.precise_slider(
            p,
            SKY,
            rect(inside.x, sy + 8., inside.w, 44.),
            "Sky brightness",
            (0., 100.),
            self.sky,
        );
        let y = if small {
            tray.bottom() + 33.
        } else {
            top + 71.
        };
        let stride = if small { 91. + room } else { 112. };
        let field_w = w - if w < 312. { 106. } else { 144. };
        p.text("Accent", col, y, 16., Label, t.ink);
        let valid = ColorPicker::parse_hex(accent.field.value());
        let hint = if valid.is_none() {
            "Use 3 or 6 hex digits".to_string()
        } else if valid != Some(accent.picker.rgb()) {
            "Enter to apply".to_string()
        } else if t.accent != accent.picker.rgb() {
            format!("UI tint  #{:06X}", t.accent)
        } else {
            String::new()
        };
        p.text(
            &hint,
            col + w - p.width(&hint, 14., Body),
            y,
            14.,
            Body,
            t.secondary,
        );
        let color = rect(col, y + 21., field_w, 50.);
        ui.text_input(
            p,
            accent::HEX,
            color,
            Item::new("Hex color", Glyph::Square),
            &mut accent.field,
            false,
        );
        p.dot(color.x + 25., color.cy(), 11., t.well);
        p.dot(color.x + 25., color.cy(), 8., accent.picker.rgb());
        p.ring(
            rect(color.x + 17., color.cy() - 8., 16., 16.),
            8.,
            1.,
            mix(t.ink, accent.picker.rgb(), 0.74),
        );
        ui.action_button(
            p,
            MIX,
            rect(color.right() + 10., color.y, w - field_w - 10., 50.),
            Item::new(if w < 312. { "Mix" } else { "Mix color" }, accent::VIAL),
            false,
            None,
        );
        let mat = match t.material() {
            Material::Solid => 0,
            Material::Glass => 1,
            Material::Liquid => 2,
        };
        let response = materials::FINISHES
            .iter()
            .position(|f| *f == ui.finish)
            .unwrap();
        for (i, (id, label, options, selected)) in [
            (MATERIAL, "Material", ["Solid", "Glass", "Liquid"], mat),
            (
                RESPONSE,
                "Response",
                ["Fluid", "Balanced", "Precise"],
                response,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = y + (i + 1) as f32 * stride;
            p.text(label, col, y, 16., Label, t.ink);
            ui.segments(p, id, rect(col, y + 21., w, 52.), &options, Some(selected));
        }
        let bottom = y + 3. * stride + if small { 3. } else { 8. };
        let (label, glyph) = match notice {
            Some((EXPORT, true, _)) => ("Copied", Glyph::Done),
            Some((EXPORT, false, a)) if a > 0. => ("Retry", Glyph::Copy),
            _ => ("Copy Rust", Glyph::Copy),
        };
        let a = rect(col, bottom, (w * 0.46).clamp(132., 183.), 51.);
        if valid.is_some() {
            ui.action_button(p, EXPORT, a, Item::new(label, glyph), true, None);
        } else {
            p.center("Copy Rust", a, 16., Label, t.rail)
        }
        let next = rect(col + w - 109., bottom, 109., 51.);
        ui.register(accent::BROWSE, next, "View library", Role::Button);
        let ink = mix(t.ink, t.accent, ui.hover_amount(accent::BROWSE));
        let end = p.text("View library", next.x, next.cy(), 15., Label, ink);
        let x = end + 11.;
        let mid = next.cy();
        p.line(
            &[(x - 4., mid - 5.), (x + 1., mid), (x - 4., mid + 5.)],
            1.7,
            ink,
        );
    }
}
