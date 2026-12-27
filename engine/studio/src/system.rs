//! Live design editor. The receiver is an illustration, independent of the exported style.
use super::*;
use FontStyle::*;
pub const OPEN: Id = 700;
pub const DENSITY: Id = 701;
pub const TEXT: Id = 704;
pub const CORNERS: Id = 707;
pub const OPTICS: Id = 710;
pub const PLAYFUL: Id = 713;
pub const POWER: Id = 714;
pub const TUNE: Id = 715;
pub const SCAN: Id = 716;
pub const RESET: Id = 717;

const DENSITIES: [Density; 3] = [Density::Compact, Density::Standard, Density::Spacious];
const SIZES: [TypeSize; 3] = [TypeSize::Small, TypeSize::Regular, TypeSize::Large];
const SHAPES: [Corners; 3] = [Corners::Crisp, Corners::Natural, Corners::Round];
const GLASS: [Optics; 3] = [Optics::Clear, Optics::Balanced, Optics::Frosted];

pub(crate) struct Receiver {
    on: bool,
    frequency: f32,
    age: f32,
}
impl Default for Receiver {
    fn default() -> Self {
        Self {
            on: true,
            frequency: 68.,
            age: 0.,
        }
    }
}
impl Studio {
    pub fn show_system(&mut self) {
        self.show_designer();
        self.designer.system = true;
        self.designer.receiver.age = 0.;
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }
    pub fn design_choice(&self, group: Id) -> u32 {
        let d = self.ui.theme.design;
        match group {
            0 => DENSITIES.iter().position(|v| *v == d.density).unwrap() as u32,
            1 => SIZES.iter().position(|v| *v == d.text).unwrap() as u32,
            2 => SHAPES.iter().position(|v| *v == d.corners).unwrap() as u32,
            3 => GLASS.iter().position(|v| *v == d.optics).unwrap() as u32,
            4 => d.playful as u32,
            _ => 1,
        }
    }
    pub fn set_design_choice(&mut self, group: Id, index: u32) {
        if index > 2 {
            return;
        }
        let d = &mut self.ui.theme.design;
        let i = index as usize;
        match group {
            0 => d.density = DENSITIES[i],
            1 => d.text = SIZES[i],
            2 => d.corners = SHAPES[i],
            3 => d.optics = GLASS[i],
            4 if i < 2 => d.playful = i == 1,
            _ => return,
        }
        self.dirty = true;
        self.notice = None;
    }
    pub(super) fn system_action(&mut self, a: Action) -> bool {
        if a == Action::Activate(OPEN) {
            self.read_hex(true);
            self.show_system();
            return true;
        }
        if !self.designer.system {
            return false;
        }
        let r = &mut self.designer.receiver;
        match a {
            Action::Activate(id @ DENSITY..=712) => {
                self.set_design_choice((id - DENSITY) / 3, (id - DENSITY) % 3)
            }
            Action::Activate(PLAYFUL) => self.set_design_choice(4, 1 - self.design_choice(4)),
            Action::Activate(RESET) => {
                self.ui.theme.design = Design::default();
                self.dirty = true;
            }
            Action::Activate(POWER) => r.on = !r.on,
            Action::Activate(SCAN) => {
                r.on = true;
                r.frequency = match r.frequency as u32 {
                    0..=23 => 45.,
                    24..=45 => 68.,
                    46..=68 => 89.,
                    _ => 23.,
                };
            }
            Action::Set(TUNE, v) if v.is_finite() => {
                r.frequency = v.round().clamp(0., 100.);
            }
            _ => return false,
        }
        if matches!(
            a,
            Action::Activate(SCAN | POWER | PLAYFUL | RESET) | Action::Set(TUNE, _)
        ) {
            self.designer.receiver.age = 0.;
        }
        self.notice = None;
        true
    }
}
pub(crate) fn link(ui: &mut Controls, p: &mut Canvas, id: Id, b: Rect, label: &str) {
    ui.register(id, b, label, Role::Button);
    let t = ui.theme;
    let h = ui.hover_amount(id);
    let c = mix(t.secondary, t.accent, h);
    let x = b.right() - 9.;
    let y = b.cy();
    p.text(
        label,
        x - 15. - p.width(label, 15., Label),
        y,
        15.,
        Label,
        c,
    );
    let x = x + 2. * h;
    p.line(&[(x - 3., y - 5.), (x + 2., y), (x - 3., y + 5.)], 1.7, c)
}
pub(super) fn height(width: f32, small: bool) -> f32 {
    if small {
        width * 2. / 3. * 0.8 + 743.
    } else {
        668.
    }
}
impl Receiver {
    pub(super) fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        notice: Option<(Id, bool, f32)>,
        dt: f32,
    ) {
        let t = ui.theme;
        let d = t.design;
        let small = l.mobile;
        let extra = l.height - height(l.inner, small);
        let x = l.left;
        let top = if small {
            99. + (extra * 0.25).min(60.)
        } else {
            117. + extra * 0.45
        };
        let scene_w = if small { l.inner } else { l.inner * 0.506 };
        let w = if small { l.inner } else { l.inner * 0.406 };
        let col = x + l.inner - w;
        let size = if small {
            (w / 7.9).min(38.)
        } else {
            (w / 7.85).min(52.)
        };
        let title = if small { x } else { col };
        let end = p.text("Design system", title, top, size, Display, t.ink);
        p.round(
            rect(
                end + size * 0.11,
                top + size * 0.19,
                size * 0.16,
                size * 0.16,
            ),
            0.7,
            t.accent,
        );
        let scene_h = scene_w * 2. / 3.;
        let scene_y = if small {
            top + 34.
        } else {
            top + (497. - scene_h - 82.) * 0.5
        };
        let scene = rect(x, scene_y, scene_w, scene_h);
        ui.register(
            SCAN,
            rect(x, scene_y, scene_w, scene_h * 0.8),
            "Scan for the next signal",
            Role::Button,
        );
        if ui.playful() {
            self.age = (self.age + dt).min(2.4);
            ui.moving |= self.age < 2.4;
        } else {
            self.age = 2.4;
        }
        let power = ui
            .animate(POWER, 13, self.on as u8 as f32, ui.feel.glide)
            .clamp(0., 1.);
        let position = ui
            .animate(TUNE, 13, self.frequency, ui.feel.glide)
            .clamp(0., 100.);
        lake::signal::draw(p, scene, t, position, power, self.age);
        let inset = if small {
            (w * 0.04).min(16.)
        } else {
            scene_w * 0.055
        };
        let row = ui.animate(DENSITY, 13, d.row(), Spring::new(610., 47.));
        let pad = (row - 24.) / 2. + 8.;
        let h = 2. * row + pad + 25.;
        let b = rect(
            x + inset,
            scene.bottom() - scene_h * 0.20,
            scene_w - 2. * inset,
            h,
        );
        let inner = b.inset(pad);
        p.surface(b, d.radius(23.), t.well, t, Layer::Popup);
        ui.toggle(
            p,
            POWER,
            rect(inner.x, b.y + pad / 2., inner.w, row),
            "Receiver",
            self.on,
        );
        let state = if !self.on {
            ("Off", t.secondary)
        } else if [23., 45., 68., 89.]
            .iter()
            .any(|&v| (position - v).abs() < 2.5)
        {
            ("Locked", t.status.success)
        } else {
            ("Seeking", t.status.warning)
        };
        let y = b.bottom() - pad / 2. - row - 8.;
        let color = state.1;
        for i in 0..4 {
            let height = 4. + i as f32 * 3.;
            let active = self.on && (i < 2 || state.0 == "Locked");
            p.round(
                rect(inner.x + i as f32 * 5., y + 6. - height, 3., height),
                0.7,
                if active { color } else { t.rail },
            );
        }
        p.text(state.0, inner.x + 26., y, d.caption(), Label, color);
        let text = format!("{:.1} MHz", 88. + self.frequency * 0.2);
        p.text(
            &text,
            inner.right() - p.width(&text, d.label(), Label),
            y,
            d.label(),
            Label,
            t.ink,
        );
        ui.precise_slider(
            p,
            TUNE,
            rect(inner.x, b.bottom() - pad / 2. - row, inner.w, row),
            "Tuning",
            (0., 100.),
            self.frequency,
        );
        let start = if small {
            scene.y + scene_h * 0.8 + 185.
        } else {
            top + 62.
        };
        let stride = if small { 78. } else { 90. };
        let option_h = if small { 43. } else { 50. };
        let idx = |i: usize| match i {
            0 => DENSITIES.iter().position(|&a| a == d.density),
            1 => SIZES.iter().position(|&a| a == d.text),
            2 => SHAPES.iter().position(|&a| a == d.corners),
            _ => GLASS.iter().position(|&a| a == d.optics),
        };
        for (i, (id, name, choices)) in [
            (DENSITY, "Density", ["Compact", "Standard", "Spacious"]),
            (TEXT, "Text size", ["Small", "Regular", "Large"]),
            (CORNERS, "Corners", ["Crisp", "Natural", "Round"]),
            (OPTICS, "Glass", ["Clear", "Balanced", "Frosted"]),
        ]
        .into_iter()
        .enumerate()
        {
            let y = start + i as f32 * stride;
            p.text(name, col, y, 16., Label, t.ink);
            if i == 0 || (id == OPTICS && !t.glass) {
                let s = if i == 0 {
                    format!("{} px", d.row())
                } else {
                    "Solid theme".to_string()
                };
                p.text(
                    &s,
                    col + w - p.width(&s, 14., Body),
                    y,
                    14.,
                    Body,
                    t.secondary,
                );
            }
            ui.with_state(
                if id == OPTICS && !t.glass {
                    ControlState::Disabled
                } else {
                    ControlState::Ready
                },
                |ui| ui.segments(p, id, rect(col, y + 16., w, option_h), &choices, idx(i)),
            );
        }
        let y = start + stride * 4. - 7.;
        ui.toggle_with_icon(
            p,
            PLAYFUL,
            rect(col, y, w, 42.),
            "Playful details",
            d.playful,
            Some(Glyph::Cat),
        );
        let y = y + if small { 53. } else { 65. };
        let (label, glyph) = match notice {
            Some((designer::EXPORT, true, _)) => ("Copied", Glyph::Done),
            Some((designer::EXPORT, false, a)) if a > 0. => ("Retry", Glyph::Copy),
            _ => ("Copy Rust", Glyph::Copy),
        };
        let width = (w - 154.).clamp(116., 174.);
        ui.action_button(
            p,
            designer::EXPORT,
            rect(col, y, width, 46.),
            Item::new(label, glyph),
            true,
            None,
        );
        ui.icon_button(
            p,
            RESET,
            rect(col + width + 8., y, 42., 46.),
            Item::new(
                "Reset design settings",
                Glyph::Custom([0, 156, 162, 193, 225, 1, 66, 60, 0]),
            ),
        );
        link(
            ui,
            p,
            designer::OPEN,
            rect(col + w - 90., y, 90., 46.),
            "Theme",
        );
    }
}
