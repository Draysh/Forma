//! A standalone appearance editor shared by Studio's native and WASM hosts.
use super::*;
use serde::{Deserialize, Serialize};
pub(crate) mod header;
mod lens;
mod panel;
pub(crate) mod serif;

pub const COPY: Id = 3800;
pub const EXPORT: Id = 3801;
pub const RESET: Id = 3802;
pub const NAME: Id = 3803;
pub const ACCENT: Id = 3804;
pub const GLASS: Id = 3805;
pub const CONTRAST: Id = 3806;
pub const MODE: Id = 3807;
pub const SIZE: Id = 3810;
pub const DEFAULT: Id = 3811;
pub const APPLY: Id = 3812;
pub const OPTION: Id = 3820;
const MODES: [&str; 3] = ["Light", "Dark", "System"];
const MIN: f32 = 12.;
const MAX: f32 = 18.;

#[derive(Serialize, Deserialize)]
struct Profile {
    name: String,
    accent: String,
    mode: String,
    text_px: u8,
    translucency: bool,
    high_contrast: bool,
}

pub struct Moonrise {
    pub visible: bool,
    pub system_light: bool,
    pub menu: bool,
    pub save: Option<String>,
    pub export: Option<String>,
    pub name: TextField,
    accent: usize,
    mode: usize,
    size: f32,
    glass: bool,
    contrast: bool,
    remember: bool,
    opener: Option<(f32, f32)>,
}

impl Default for Moonrise {
    fn default() -> Self {
        Self {
            visible: false,
            system_light: false,
            menu: false,
            save: None,
            export: None,
            name: TextField::new("Moonrise", 24),
            accent: 0,
            mode: 1,
            size: 16.,
            glass: true,
            contrast: false,
            remember: true,
            opener: None,
        }
    }
}

pub(super) fn layout(l: &mut Layout, viewport: f32) {
    l.inner = (l.width - if l.width < 440. { 40. } else { 72. }).min(490.);
    l.left = (l.width - l.inner) / 2.;
    l.mobile = l.inner < 360.;
    l.height = viewport.max(if l.mobile { 728. } else { 650. });
}

impl Moonrise {
    fn light(&self) -> bool {
        self.mode == 0 || self.mode == 2 && self.system_light
    }

    fn label(&self) -> &str {
        match self.name.value().trim() {
            "" => "Moonrise",
            s => s,
        }
    }

    fn json(&self) -> String {
        serde_json::to_string_pretty(&Profile {
            name: self.label().into(),
            accent: PALETTE[self.accent].0.into(),
            mode: MODES[self.mode].into(),
            text_px: self.size.round() as u8,
            translucency: self.glass,
            high_contrast: self.contrast,
        })
        .unwrap()
    }

    pub fn restore(&mut self, data: &str) -> bool {
        let Ok(profile) = serde_json::from_str::<Profile>(data) else {
            return false;
        };
        let Some(accent) = PALETTE.iter().position(|a| a.0 == profile.accent) else {
            return false;
        };
        let Some(mode) = MODES.iter().position(|m| *m == profile.mode) else {
            return false;
        };
        if !(MIN..=MAX).contains(&(profile.text_px as f32)) || profile.name.chars().count() > 24 {
            return false;
        }
        self.name = TextField::new(&profile.name, 24);
        self.mode = mode;
        self.accent = accent;
        self.glass = profile.translucency;
        self.contrast = profile.high_contrast;
        self.size = profile.text_px as f32;
        self.remember = true;
        true
    }

    pub(super) fn menu_key(&mut self, ui: &mut Controls, dir: i32) -> Option<Id> {
        if ui.focus != Some(ACCENT) && !self.menu {
            return None;
        }
        let current = ui.focus.filter(|id| (OPTION..OPTION + 8).contains(id));
        let next = if let Some(id) = current {
            ((id - OPTION) as i32 + dir).rem_euclid(PALETTE.len() as i32) as Id
        } else {
            self.accent as Id
        };
        self.menu = true;
        ui.focus = Some(OPTION + next);
        ui.focus
    }
}

impl Studio {
    /// Open the catalog with Couture controls and the saved Moonrise profile.
    pub fn show_couture_library(&mut self, section: usize) {
        self.show_moonrise_library(section);
        self.ui.set_couture(true);
    }
    /// Open the full component catalog with the current Moonrise profile.
    pub fn show_moonrise_library(&mut self, section: usize) {
        self.ui.set_couture(false);
        self.ui.set_moonrise(true);
        self.apply_profile();
        self.show_library(section);
    }

    /// Update the catalog only when the saved profile follows the OS.
    pub fn moonrise_system_light(&mut self, light: bool) {
        self.components.moonrise.system_light = light;
        if self.ui.moonrise() && self.components.moonrise.mode == 2 && self.light != light {
            self.light = light;
            self.dirty = true;
        }
    }

    pub(crate) fn apply_profile(&mut self) {
        let m = &self.components.moonrise;
        self.color = m.accent;
        self.custom = None;
        self.light = m.light();
        self.ui.theme.glass = m.glass;
        self.ui.theme.liquid = m.glass;
        self.ui.theme.design.text = match m.size.round() as u8 {
            0..=14 => TypeSize::Small,
            17.. => TypeSize::Large,
            _ => TypeSize::Regular,
        };
        self.dirty = true;
    }

    pub(crate) fn profile_colors(&self, mut t: Theme) -> Theme {
        let high = self.components.moonrise.contrast;
        let dark = t.dark();
        let (paper, ink) = match (dark, high) {
            (true, false) => (0x050506, 0xfffaf3),
            (false, false) => (0xf8f5ef, 0x141216),
            (true, true) => (0, 0xffffff),
            (false, true) => (0xffffff, 0),
        };
        t.paper = paper;
        t.ink = ink;
        t.secondary = mix(paper, ink, if high { 0.86 } else { 0.64 });
        t.well = mix(paper, ink, 0.055);
        t.rail = mix(paper, ink, if high { 0.43 } else { 0.19 });
        t.edge = mix(paper, ink, if high { 0.66 } else { 0.22 });
        t.face = mix(paper, ink, 0.118);
        t
    }

    pub fn show_moonrise(&mut self) {
        self.change_view(false, false, false, false);
        self.components.moonrise.visible = true;
        self.playing = false;
        self.dirty = true;
        self.ui.cancel();
        self.ui.focus = None;
        self.ui.hits.clear();
        self.scroll = Some(0.);
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale);
        }
    }

    pub(super) fn moon_pointer(&mut self, phase: u8, x: f32, y: f32) {
        let m = &mut self.components.moonrise;
        let editing = self.ui.focus == Some(NAME);
        let action = self.ui.pointer(phase, x, y);
        // Opening a menu under the cursor should not preview a different
        // swatch until the pointer actually moves.
        if phase == 2 && action == Some(Action::Activate(ACCENT)) {
            m.opener = Some((x, y));
        } else if phase == 0 && m.menu && m.opener.is_some_and(|(a, b)| (a - x).hypot(b - y) < 4.) {
            self.ui.hover = None;
        } else {
            m.opener = None;
        }
        if phase == 1 && m.menu && !matches!(self.ui.hover, Some(ACCENT | 3820..=3827)) {
            m.menu = false;
            self.ui.cancel_pointer();
            return;
        }
        if phase == 3 {
            m.size = m.size.round();
        }
        if phase <= 1 && self.ui.dragging(NAME) {
            self.ui.focus = Some(NAME);
            if phase == 1 && !editing {
                m.name.select(0, usize::MAX);
            } else if let Some(hit) = self.ui.hit(NAME) {
                m.name.select_at(x - hit.rect.x, phase == 0);
            }
        }
        if let Some(a) = action {
            self.apply_pointer(a);
        }
    }

    pub(super) fn moon_action(&mut self, action: Action) -> bool {
        let m = &mut self.components.moonrise;
        match action {
            Action::Set(SIZE, value) if value.is_finite() => {
                let v = value.clamp(MIN, MAX);
                m.size = if self.ui.dragging(SIZE) { v } else { v.round() };
            }
            Action::Activate(id @ (COPY | EXPORT | RESET | APPLY)) => {
                match id {
                    COPY => self.copy = Some(m.json()),
                    EXPORT => m.export = Some(m.json()),
                    RESET => {
                        let defaults = Moonrise::default();
                        m.restore(&defaults.json());
                    }
                    _ => {
                        m.save = Some(if m.remember { m.json() } else { String::new() });
                        self.apply_profile();
                    }
                }
                self.notice = Some((id, true, 1.45));
                return true;
            }
            Action::Activate(GLASS) => m.glass = !m.glass,
            Action::Activate(CONTRAST) => m.contrast = !m.contrast,
            Action::Activate(DEFAULT) => m.remember = !m.remember,
            Action::Activate(id @ MODE..=3809) => m.mode = (id - MODE) as usize,
            Action::Activate(ACCENT) => {
                if self.ui.focus == Some(ACCENT) && !m.menu {
                    m.menu_key(&mut self.ui, 1);
                } else {
                    m.menu = !m.menu;
                }
            }
            Action::Activate(id @ OPTION..=3827) if m.menu => {
                m.accent = (id - OPTION) as usize;
                m.menu = false;
                if self.ui.focus.is_some() {
                    self.ui.focus = Some(ACCENT);
                }
            }
            _ => return false,
        }
        self.notice = None;
        true
    }
}
